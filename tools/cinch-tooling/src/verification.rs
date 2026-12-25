//! Freeze every input, isolate Cargo targets, then run gates serially with immutable-input audits.
use crate::*;
use cinch_bootstrap::{bootstrap::{self,BootstrapContext},sha256,sys};
use std::{collections::{BTreeMap,BTreeSet},fs,path::{Path,PathBuf},process::Stdio};
pub const PARTS:&[&str]=&["compiler","seed","tooling","examples","specifications","design","experiments","tools"];
pub const SKIP:&[&str]=&["target","__pycache__","node_modules",".DS_Store",".generated"];
const TOP:&[&str]=&["README.md","overview.md","manifest.json","SHA256SUMS"];
fn walk(root:&Path,directory:&Path,ancestors:&mut BTreeSet<PathBuf>,found:&mut BTreeMap<String,String>)->Result<()>{if !directory.exists(){return Ok(());}let resolved=io(fs::canonicalize(directory))?;if !resolved.starts_with(root){return Err(format!("source directory link leaves the source tree: {}",directory.display()));}if !ancestors.insert(resolved.clone()){return Err(format!("source directory link forms a cycle: {}",directory.display()));}let mut entries=io(fs::read_dir(directory))?.collect::<std::io::Result<Vec<_>>>().map_err(|e|e.to_string())?;entries.sort_by_key(|e|e.file_name());for entry in entries{let p=entry.path();let name=entry.file_name().to_string_lossy().into_owned();if SKIP.contains(&name.as_str()){continue;}if p.is_dir(){if directory==root.join("design")&&name=="brand"{continue;}if directory==root.join("experiments/malleable-syntax/editor")&&name.starts_with("tree-sitter-"){continue;}walk(root,&p,ancestors,found)?;}else{let target=io(fs::canonicalize(&p))?;if !target.starts_with(root){return Err(format!("source file link leaves the source tree: {}",p.display()));}found.insert(path(p.strip_prefix(root).unwrap()),io(sha256::file_hash(&p))?);}}ancestors.remove(&resolved);Ok(())}
pub fn inputs(root:&Path)->Result<BTreeMap<String,String>>{let root=io(fs::canonicalize(root))?;let mut found=BTreeMap::new();for part in PARTS{walk(&root,&root.join(part),&mut BTreeSet::from([root.clone()]),&mut found)?;}for name in TOP{let p=root.join(name);if p.is_file(){let target=io(fs::canonicalize(&p))?;if !target.starts_with(&root){return Err(format!("source file link leaves the source tree: {}",p.display()));}found.insert((*name).into(),io(sha256::file_hash(&p))?);}}Ok(found)}
fn hashes(files:&BTreeMap<String,String>)->Json{Json::Object(files.iter().map(|(k,v)|(k.clone(),s(v))).collect())}
pub fn capture(source:&Path,evidence:&Path)->Result<(PathBuf,Json)>{let before=inputs(source)?;let identity=sha256::digest(hashes(&before).to_python_default().as_bytes());let snapshot=evidence.join("source");io(fs::create_dir_all(evidence))?;io(fs::create_dir(&snapshot))?;for part in PARTS{io(fs::create_dir(snapshot.join(part)))?;}for relative in before.keys(){let destination=snapshot.join(relative);io(fs::create_dir_all(destination.parent().unwrap()))?;io(sys::copy_preserving_meta(&source.join(relative),&destination))?;}if inputs(&snapshot)?!=before||inputs(source)?!=before{return Err("source inputs changed while capturing the snapshot".into());}let manifest=json::obj([("source",s(path(source))),("path",s(path(&snapshot))),("sha256",s(identity)),("files",hashes(&before))]);write(&evidence.join("source-snapshot.json"),&manifest)?;Ok((snapshot,manifest))}
pub fn audit(snapshot:&Path,manifest:&Json)->Result<()>{let actual=hashes(&inputs(snapshot)?);let expected=field(manifest,"files")?;if actual!=*expected{let old=map(expected)?;let new=map(&actual)?;let changed:BTreeSet<_>=old.keys().chain(new.keys()).filter(|k|old.get(*k)!=new.get(*k)).cloned().collect();return Err(format!("frozen inputs changed: {}",changed.into_iter().collect::<Vec<_>>().join(", ")));}Ok(())}
#[derive(Debug)]
pub struct Gate{pub name:String,pub cwd:PathBuf,pub command:Vec<String>}
pub fn gates(snapshot:&Path,evidence:&Path)->Vec<Gate>{
 let compiler=evidence.join("cargo/compiler");
 let mut gates=Vec::new();
 let cargo=|args:&[&str],target:&Path|{
  let mut command=vec!["cargo".into(),args[0].into(),"--target-dir".into(),path(target)];
  command.extend(args[1..].iter().map(|x|(*x).into()));
  command
 };
 for(name,args)in [
  ("source-paths",vec!["test","--test","bootstrap_source_paths","--","--include-ignored"]),
  ("compiler",vec!["test","--no-fail-fast","--","--include-ignored"]),
  ("compiler-bin-build",vec!["build","--bin","cinch"]),
 ]{gates.push(Gate{name:name.into(),cwd:snapshot.join("seed"),command:cargo(&args,&compiler)});}
 gates.push(Gate{name:"malleable-syntax".into(),cwd:snapshot.into(),command:vec![
  path(&snapshot.join("tooling/verify-malleable.sh")),"--source".into(),path(snapshot),
  "--evidence".into(),path(&evidence.join("malleable-syntax")),
  "--compiler".into(),path(&compiler.join("debug/cinch")),
 ]});
 gates.push(Gate{name:"runtime".into(),cwd:snapshot.join("seed/runtime"),command:cargo(&["test","--no-fail-fast","--","--include-ignored"],&evidence.join("cargo/runtime"))});
 for(name,args)in [
  ("stage0-smoke",vec!["smoke","--stage","0"]),
  ("stage1-smoke",vec!["smoke","--stage","1"]),
  ("self-hosting",vec!["check"]),
 ]{
  let mut command=vec![path(&snapshot.join("tooling/bootstrap.sh"))];
  command.extend(args.into_iter().map(str::to_owned));
  gates.push(Gate{name:name.into(),cwd:snapshot.into(),command});
 }
 // Native tooling tests include real Stage 3 consumers, so they follow the fixed point.
 // Gates are serial and share only their own frozen tooling target, not compiler/runtime targets.
 for entry in ["cinch-bootstrap","cinch-tooling","cinch-malleable","cinch-stdlib-bench","cinch-gates-bench","cinch-unicode-tools","cinch-base32-bench"]{
  gates.push(Gate{
   name:if entry=="cinch-bootstrap"{"tooling".into()}else{format!("tooling-{entry}")},
   cwd:snapshot.into(),
   command:vec!["cargo".into(),"test".into(),"--manifest-path".into(),path(&snapshot.join("tools").join(entry).join("Cargo.toml")),"--target-dir".into(),path(&evidence.join("cargo/tooling")),"--offline".into(),"--locked".into()],
  });
 }
 // This is the maintained semantic/codegen gate, not a scan of inline-LLVM spelling.
 gates.push(Gate{name:"formal-primitives-and-codegen".into(),cwd:snapshot.into(),command:vec![
  "cargo".into(),"run".into(),"--offline".into(),"--locked".into(),
  "--manifest-path".into(),path(&snapshot.join("tools/cinch-gates-bench/Cargo.toml")),
  "--target-dir".into(),path(&evidence.join("cargo/tooling")),
  "--bin".into(),"cinch-formal-gates".into(),"--".into(),
  "--cinch".into(),path(&compiler.join("debug/cinch")),
  "--repo-root".into(),path(snapshot),"--wave-sweep".into(),
  "--json-out".into(),path(&evidence.join("formal-gates.json")),
 ]});
 gates.push(Gate{name:"stage3-frontend".into(),cwd:snapshot.into(),command:vec![
  path(&snapshot.join("tooling/verify-stage3.sh")),"--evidence".into(),path(&evidence.join("stage3")),
  "--cargo-target".into(),path(&compiler),
 ]});
 gates.push(Gate{name:"run-stage3-lsp".into(),cwd:snapshot.into(),command:vec!["sh".into(),path(&snapshot.join("tooling/tests/run_stage3_lsp.sh"))]});
 gates
}

pub fn git_directory(source:&Path)->Result<String>{
 let mut context=BootstrapContext::from_env();
 context.root=source.to_owned();
 let(code,git)=crate::capture(&["git".into(),"-c".into(),"core.fsmonitor=false".into(),"rev-parse".into(),"--absolute-git-dir".into()],&context.git_root(),None)?;
 if code!=0||git.trim().is_empty(){return Err(format!("git rev-parse failed: {git}"));}
 Ok(git.trim().into())
}

pub fn verify(source:&Path,evidence:&Path)->Result<i32>{
 if evidence.exists()&&io(fs::read_dir(evidence))?.next().is_some(){return Err("evidence already exists; choose a new directory".into());}
 for part in PARTS{if evidence.starts_with(source.join(part)){return Err("evidence must be outside the source input directories".into());}}
 io(fs::create_dir_all(evidence))?;
 let(snapshot,manifest)=capture(source,evidence)?;
 let mut env=bootstrap::environment()?;
 env.insert("GIT_DIR".into(),git_directory(source)?);
 env.remove("CARGO_TARGET_DIR");
 env.retain(|key,_|!key.starts_with("CINCH_TEST_")&&!(key.starts_with("CINCH_")&&key.ends_with("_BIN")));
 env.insert("CINCH_ROOT".into(),path(&snapshot));
 env.insert("CINCH_BOOTSTRAP_BUILD".into(),path(&evidence.join("bootstrap")));
 let mut results=Vec::new();
 for gate in gates(&snapshot,evidence){
  audit(&snapshot,&manifest)?;
  let log=evidence.join(format!("{}.log",gate.name));
  let mut row=json::obj([("name",s(&gate.name)),("command",array(gate.command.iter().map(s))),("log",s(path(&log))),("status",s("running")),("started",s(now()))]);
  results.push(row.clone());
  write(&evidence.join("results.json"),&array(results.clone()))?;
  println!("{}: started; log {}",gate.name,log.display());
  let mut gate_env=env.clone();
  gate_env.insert("CINCH_TEST_SOURCE_ROOT".into(),path(&gate.cwd));
  let output=io(fs::File::create(&log))?;
  let code=io(command(&gate.command,&gate.cwd,Some(&gate_env)).stdout(Stdio::from(io(output.try_clone())?)).stderr(Stdio::from(output)).status())?.code().unwrap_or(1);
  set(&mut row,"exit_code",Json::Int(code.into()));
  set(&mut row,"status",s(if code==0{"passed"}else{"failed"}));
  set(&mut row,"finished",s(now()));
  *results.last_mut().unwrap()=row;
  write(&evidence.join("results.json"),&array(results.clone()))?;
  println!("{}: {} (exit {code})",gate.name,if code==0{"passed"}else{"failed"});
  if ["source-paths","self-hosting"].contains(&gate.name.as_str())&&code!=0{audit(&snapshot,&manifest)?;return Ok(1);}
 }
 audit(&snapshot,&manifest)?;
 write(&evidence.join("source-audit.json"),&json::obj([("status",s("unchanged")),("sha256",field(&manifest,"sha256")?.clone()),("files",n(map(field(&manifest,"files")?)?.len())),("finished",s(now()))]))?;
 Ok(i32::from(results.iter().any(|r|r.get_str("status")!=Some("passed"))))
}
#[cfg(unix)]
fn lower_priority(){extern "C"{fn getpriority(which:i32,who:u32)->i32;fn setpriority(which:i32,who:u32,priority:i32)->i32;}unsafe{if getpriority(0,0)<10{setpriority(0,0,10);}}}
pub fn main(argv:&[String])->Result<i32>{let mut args=Args::new(argv);if args.flag("--help"){println!("verify-bootstrap [--source ROOT] [--evidence DIR]");return Ok(0);}let source=abs(args.value("--source")?.map(PathBuf::from).unwrap_or_else(sys::find_repo_root));let evidence=abs(args.value("--evidence")?.map(PathBuf::from).unwrap_or_else(||source.join("build/verification").join(format!("{}-{}",now().replace(':',""),std::process::id()))));args.finish()?;lower_priority();io(fs::create_dir_all(source.join("build")))?;let lock=io(fs::OpenOptions::new().create(true).append(true).open(source.join("build/verification.lock")))?;io(sys::flock_file(&lock,sys::LOCK_EX))?;verify(&source,&evidence)}
pub fn check_sources(argv:&[String])->Result<i32>{let mut args=Args::new(argv);if args.flag("--help"){println!("check-bootstrap-sources [--compiler PATH] [--stage N]");return Ok(0);}let ctx=BootstrapContext::from_env();let stage=args.usize("--stage",3)?;let compiler=abs(args.value("--compiler")?.map(PathBuf::from).unwrap_or_else(||ctx.build.join(format!("stage{stage}/cinch"))));args.finish()?;if !compiler.is_file(){return Err(format!("no compiler at {}",compiler.display()));}let temp=io(sys::TempDir::new("cinch-bootstrap-sources-"))?;let directory=temp.path().to_path_buf();std::mem::forget(temp);let files=ctx.compiler_sources(None)?;let entry=directory.join("compiler.cinch");io(fs::write(&entry,bootstrap::bundle(&files)))?;let mut env:BTreeMap<_,_>=std::env::vars().filter(|(k,_)|!k.starts_with("CINCH_")).collect();env.entry("CINCH_HEAP_LIMIT".into()).or_insert_with(||"2G".into());let mut argv=vec![path(&compiler)];let manifest=compiler.parent().unwrap().join("base.cpk");if manifest.is_file(){argv.extend(["--interfaces".into(),path(&manifest)]);}argv.extend(["--check".into(),path(&entry),path(&directory.join("diagnostics.txt"))]);let out=io(command(&argv,&directory,Some(&env)).output())?;if let Ok(diag)=fs::read_to_string(directory.join("diagnostics.txt")){if !diag.trim().is_empty(){print!("{diag}");}}if !out.status.success(){print!("{}",String::from_utf8_lossy(&out.stdout));eprint!("{}",String::from_utf8_lossy(&out.stderr));return Err(format!("check-bootstrap-sources: FAIL (exit {}); bundle kept at {}",out.status.code().unwrap_or(1),directory.display()));}println!("check-bootstrap-sources: every bootstrap module checks ({} modules, {})",files.len(),compiler.display());Ok(0)}
