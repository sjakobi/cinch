use crate::*;
use cinch_bootstrap::sys;
use std::{collections::{BTreeMap,BTreeSet},fs,path::Path};
const TOP_DIRS:&[&str]=&["cinch","evidence","notes","pins","programs","selfhost"];
const TOP_FILES:&[&str]=&["AGENTS.md","README.md","CHECKPOINT.md","CONFORMANCE.md"];
const CATEGORIES:&[&str]=&["stdlib","current","native","runtime","other"];
const SKIP:&[&str]=&[".git",".jj","node_modules","target","build","dist",".astro",".devenv",".direnv","result"];
pub const DEFAULT_MODULE_MAX_LOC:usize=2000;
const SPECIAL_MODULE_MAX_LOC:&[(&str,usize)]=&[
 // Irreducible mutual-recursion cores & pre-existing monoliths ratcheted at post-`cinch fmt` 100-col wrapped LOC:
 ("cinch/core/reduce",4390),
 ("cinch/infer/expr",2130),
 ("cinch/type/subst",2045),
 ("cinch/parse/decl",2035),
 ("cinch/load",2005),
];
pub fn category_of(name:&str)->&'static str{for prefix in ["stdlib","current","native","runtime"]{if name.starts_with(&format!("{prefix}-")){return prefix;}}"other"}
fn entries(path:&Path)->Result<Vec<std::path::PathBuf>>{let mut entries=io(fs::read_dir(path))?.map(|e|e.map(|e|e.path())).collect::<std::io::Result<Vec<_>>>().map_err(|e|e.to_string())?;entries.sort();Ok(entries)}
fn module_max_loc(module:&str)->usize{SPECIAL_MODULE_MAX_LOC.iter().find(|(m,_)|*m==module).map(|(_,n)|*n).unwrap_or(DEFAULT_MODULE_MAX_LOC)}
fn module_name_of_file(compiler:&Path,file:&Path)->Option<String>{
 let rel=file.strip_prefix(compiler).ok()?;
 let stem=rel.to_str()?.strip_suffix(".cinch")?;
 Some(stem.replace('\\',"/"))
}
fn parse_cinch_imports_and_facade(text:&str)->(BTreeSet<String>,bool){
 let mut imports=BTreeSet::new();
 let mut is_facade=false;
 for line in text.lines(){
  let trimmed=line.trim_start();
  if trimmed.starts_with("export module "){is_facade=true;}
  let Some(rest)=trimmed.strip_prefix("import ")else{continue};
  let mut w=rest.split_whitespace();
  let mut dep=w.next();
  if dep==Some("qualified"){dep=w.next();}
  if let Some(d)=dep{
   let d=d.trim_end_matches(|c:char|!c.is_alphanumeric()&&c!='_'&&c!='/');
   if d.starts_with("cinch/"){imports.insert(d.to_string());}
  }
 }
 (imports,is_facade)
}
fn cinch_sources(compiler:&Path)->Result<Vec<std::path::PathBuf>>{
 let mut found=Vec::new();
 let mut pending=vec![compiler.join("cinch"),compiler.join("selfhost")];
 while let Some(directory)=pending.pop(){
  if !directory.is_dir(){continue;}
  for entry in entries(&directory)?{
   if entry.is_dir(){pending.push(entry);}
   else if entry.extension().and_then(|e|e.to_str())==Some("cinch"){found.push(entry);}
  }
 }
 found.sort();
 Ok(found)
}
pub fn check_compiler_architecture(root:&Path)->Result<Vec<String>>{
 let compiler=root.join("compiler");
 if !compiler.is_dir(){return Ok(Vec::new());}
 let mut errors=Vec::new();
 let mut mod_imports:BTreeMap<String,BTreeSet<String>>=BTreeMap::new();
 let mut facades:BTreeSet<String>=BTreeSet::new();
 for entry in cinch_sources(&compiler)?{
  let Some(module)=module_name_of_file(&compiler,&entry)else{continue};
  let text=io(fs::read_to_string(&entry))?;
  let loc=text.lines().count();
  let limit=module_max_loc(&module);
  if loc>limit{
   errors.push(format!("compiler/{module}.cinch: {loc} LOC exceeds ceiling of {limit} LOC (split a cohesive submodule per compiler/AGENTS.md)"));
  }
  let (imports,is_facade)=parse_cinch_imports_and_facade(&text);
  if is_facade&&!module.starts_with("cinch/library"){facades.insert(module.clone());}
  mod_imports.insert(module,imports);
 }
 for (module,imports) in &mod_imports{
  let is_backend=module.starts_with("cinch/runtime-ir/")||module.starts_with("cinch/export/")||matches!(module.as_str(),"cinch/object"|"cinch/mutate"|"cinch/ir");
  let is_type_or_core=module.starts_with("cinch/type/")||module.starts_with("cinch/core/")||module=="cinch/nominal";
  let is_infer_or_foreign=module.starts_with("cinch/foreign/")||module=="cinch/layout"||module.starts_with("cinch/infer/");
  let is_pipeline=module=="cinch/pipeline"||module.starts_with("cinch/pipeline/");
  let is_library=module=="cinch/library"||module.starts_with("cinch/library/");
  let is_refactor=module=="cinch/refactor"||module.starts_with("cinch/refactor/");
  let is_l5=is_library||is_refactor||is_pipeline||module.starts_with("cinch/cli/")||module.starts_with("cinch/fmt/")||module.starts_with("cinch/lint/")||module.starts_with("cinch/lsp")||module.starts_with("cinch/repl/")||module.starts_with("cinch/pkg/")||module.starts_with("cinch/watch/")||module.starts_with("cinch/cxx/")||module.starts_with("cinch/doc/")||module=="cinch/bench-runner"||module=="cinch/test-runner"||module=="cinch/core/cli"||module=="cinch/meta/cli"||module=="cinch/meta/fix";
  for dep in imports{
   if (dep=="cinch/library"||dep.starts_with("cinch/library/"))&&!is_l5{
    errors.push(format!("compiler/{module}.cinch: layer inversion: L0-L4 module must not import public library module {dep}"));
   }
   if is_refactor&&dep.starts_with("cinch/")&&dep!="cinch/library"&&!dep.starts_with("cinch/library/")&&dep!="cinch/refactor"&&!dep.starts_with("cinch/refactor/"){
    errors.push(format!("compiler/{module}.cinch: refactor module must import compiler functionality only through cinch/library, not {dep}"));
   }
   if facades.contains(dep){
    errors.push(format!("compiler/{module}.cinch: imports legacy facade {dep} (import the exact submodule instead; see compiler/AGENTS.md)"));
   }
   if is_backend&&(dep.starts_with("cinch/infer/")||dep.starts_with("cinch/check/")){
    errors.push(format!("compiler/{module}.cinch: layer inversion: backend/export module must not import {dep} (depend on cinch/elaboration instead)"));
   }
   if is_type_or_core&&(dep=="cinch/parse/decl"||dep=="cinch/parse/expr"){
    errors.push(format!("compiler/{module}.cinch: layer inversion: type/core/nominal module must not import {dep} (use cinch/parse/type or cinch/builtin/names)"));
   }
   if is_infer_or_foreign&&dep.starts_with("cinch/tv/"){
    errors.push(format!("compiler/{module}.cinch: layer inversion: {module} must not import verify-codegen module {dep}"));
   }
   if !is_pipeline&&(dep=="cinch/pipeline"||dep.starts_with("cinch/pipeline/")){
    errors.push(format!("compiler/{module}.cinch: layer inversion: L0-L4 module must not import orchestration module {dep}"));
   }
  }
 }
 Ok(errors)
}
pub fn check_layout(root:&Path)->Result<Vec<String>>{let mut errors=Vec::new();let compiler=root.join("compiler");for entry in entries(&compiler)?{let name=entry.file_name().unwrap().to_string_lossy();if entry.is_dir(){if !TOP_DIRS.contains(&name.as_ref()){errors.push(format!("compiler/{name}: unexpected top-level directory"));}}else if !TOP_FILES.contains(&name.as_ref()){errors.push(format!("compiler/{name}: unexpected top-level file (put module sources under cinch/ and regression cases under seed/tests/cinch/)"));}}for entry in entries(&compiler.join("evidence"))?{let name=entry.file_name().unwrap().to_string_lossy();if entry.is_file(){errors.push(format!("compiler/evidence/{name}: file belongs in a category directory"));}else if CATEGORIES.contains(&name.as_ref()){for file in entries(&entry)?{let relative=file.strip_prefix(root).unwrap().display();if !file.is_file(){errors.push(format!("{relative}: unexpected directory inside a category"));}else{let filename=file.file_name().unwrap().to_string_lossy();let expected=category_of(&filename);if name!=expected{errors.push(format!("{relative}: belongs in evidence/{expected}/"));}}}}else if !name.ends_with("-evidence"){errors.push(format!("compiler/evidence/{name}: category or topic-evidence directory expected"));}}Ok(errors)}
pub fn live_text(rel:&str)->bool{let suffix=Path::new(rel).extension().and_then(|s|s.to_str()).unwrap_or("");if suffix=="json"{["compiler/pins/","design/","tooling/data/"].iter().any(|p|rel.starts_with(p))}else{["md","py","sh","nix","yml","yaml","toml","html","css","js","mjs","cinch","rs"].contains(&suffix)}}
fn token_start(line:&str,at:usize)->usize{let mut start=at;for(i,c)in line[..at].char_indices().rev(){if " \t`'\"()[]<>,;".contains(c){break;}start=i;}start}
fn path_byte(b:u8)->bool{b.is_ascii_alphanumeric()||b"_./-".contains(&b)}
pub fn reference_errors(rel:&str,text:&str,root:&Path,organized:&BTreeMap<String,Vec<String>>)->Vec<String>{let mut errors=Vec::new();for(index,line)in text.lines().enumerate(){for(at,_)in line.match_indices("bootstrap/"){let start=token_start(line,at);if line[start..at].starts_with('/') {continue;}let mut end=at+10;while end<line.len()&&path_byte(line.as_bytes()[end]){end+=1;}let target=&line[at..end];let mut prefix=at;while line[..prefix].ends_with("../"){prefix-=3;}if line[..prefix].ends_with("./"){prefix-=2;}let boundary=prefix==0||!line[..prefix].chars().next_back().is_some_and(|c|c.is_alphanumeric()||"_./-".contains(c));if rel!="tools/cinch-tooling/src/layout.rs"&&boundary{errors.push(format!("{rel}:{}: {} names the compiler tree's old directory",index+1,&line[prefix..end]));}if [".json",".patch",".md"].iter().any(|suffix|target.ends_with(suffix))&&!root.join(target).exists(){if let Some(paths)=organized.get(target.rsplit('/').next().unwrap()){errors.push(format!("{rel}:{}: {target} moved to {}",index+1,paths[0]));}}}}errors}
fn visit(root:&Path,directory:&Path,organized:&BTreeMap<String,Vec<String>>,errors:&mut Vec<String>)->Result<()>{for entry in entries(directory)?{let name=entry.file_name().unwrap().to_string_lossy();if entry.is_dir(){if !SKIP.contains(&name.as_ref())&&!name.starts_with("result")&&!io(fs::symlink_metadata(&entry))?.file_type().is_symlink(){visit(root,&entry,organized,errors)?;}}else{let rel=path(entry.strip_prefix(root).unwrap());if ["compiler/evidence/","seed/evidence/","benchmarks/","experiments/"].iter().any(|p|rel.starts_with(p))||!live_text(&rel){continue;}if let Ok(bytes)=fs::read(&entry){errors.extend(reference_errors(&rel,&String::from_utf8_lossy(&bytes),root,organized));}}}Ok(())}
pub fn check_references(root:&Path)->Result<Vec<String>>{let mut organized:BTreeMap<String,Vec<String>>=BTreeMap::new();for directory in ["evidence","notes","pins"]{for file in io(sys::walk_files(&root.join("compiler").join(directory)))?{organized.entry(file.file_name().unwrap().to_string_lossy().into_owned()).or_default().push(path(file.strip_prefix(root).unwrap()));}}let mut errors=Vec::new();visit(root,root,&organized,&mut errors)?;Ok(errors)}
pub fn main(argv:&[String])->Result<i32>{let mut args=Args::new(argv);if args.flag("--help"){println!("check-compiler-layout");return Ok(0);}args.finish()?;let root=sys::find_repo_root();let mut errors=check_layout(&root)?;errors.extend(check_compiler_architecture(&root)?);errors.extend(check_references(&root)?);for error in &errors{eprintln!("{error}");}println!("compiler layout: {} problem(s)",errors.len());Ok(i32::from(!errors.is_empty()))}
