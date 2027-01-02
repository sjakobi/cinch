//! Command driver: source file in, diagnostics or native binary out.

use crate::parser::{FixityTable, ParsedModules};
use crate::{check, codegen, layout, lexer, Error, Result};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

pub(crate) mod installed_base;

/// P29: Blaze-style incremental recompilation (the REAPER item graph,
/// the INCR persistent session, and the LINK object cache). Declared
/// here, as a child of the driver, so the session reaches the driver's
/// internals (`load_project`, `write_artifacts`) through `super::`
/// without widening their visibility.
#[path = "incremental.rs"]
pub mod incremental;

/// The query graph (design/compilation-speed.md section 3): demand-driven
/// queries with recorded dependencies, early cutoff by fingerprint,
/// negative lookups as dependencies, and interface-first pipelining.
#[path = "query.rs"]
pub mod query;

include!("runtime_artifact.rs");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Check,
    EmitIr,
    EmitObject,
    Build,
    Run,
}

/// Locate the base prelude directory on disk (the directory containing
/// `package.toml` and the prelude `.cinch` module tree).
///
/// Search order:
/// 1. `CINCH_BASE` environment variable when set and containing a non-empty `package.toml`.
/// 2. `CINCH_STDLIB` environment variable when set and containing a non-empty `package.toml`.
/// 3. Toolchain-adjacent sysroot (`<exe>/../share/cinch/base`, `<exe>/../share/cinch/stdlib`,
///    `<exe>/base`, `<exe>/stdlib`).
/// 4. Ancestor search from `current_exe()` and `current_dir()` for `packages/stdlib/package.toml`.
/// 5. Source-tree fallback (`<CARGO_MANIFEST_DIR>/../packages/stdlib`) for development builds.
pub fn base_dir() -> Option<PathBuf> {
    fn has_base_manifest(dir: &Path) -> bool {
        let manifest_path = dir.join(crate::manifest::PACKAGE_MANIFEST);
        if !manifest_path.is_file() {
            return false;
        }
        if dir.join("prelude.cinch").is_file() {
            return true;
        }
        let Ok(text) = std::fs::read_to_string(&manifest_path) else {
            return false;
        };
        Package::parse(&text)
            .map(|pkg| !pkg.modules.is_empty())
            .unwrap_or(false)
    }
    for var in ["CINCH_BASE", "CINCH_STDLIB"] {
        if let Some(env_dir) = std::env::var_os(var) {
            let path = PathBuf::from(env_dir);
            if has_base_manifest(&path) {
                return Some(path);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            for candidate in [
                exe_dir.join("../share/cinch/base"),
                exe_dir.join("../share/cinch/stdlib"),
                exe_dir.join("base"),
                exe_dir.join("stdlib"),
            ] {
                if has_base_manifest(&candidate) {
                    return Some(candidate);
                }
            }
            for ancestor in exe_dir.ancestors() {
                for rel in ["packages/stdlib", "src/packages/stdlib"] {
                    let candidate = ancestor.join(rel);
                    if has_base_manifest(&candidate) {
                        return Some(candidate);
                    }
                }
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors() {
            let candidate = ancestor.join("packages/stdlib");
            if has_base_manifest(&candidate) {
                return Some(candidate);
            }
        }
    }
    let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib");
    if has_base_manifest(&dev) {
        return Some(dev);
    }
    None
}

struct LoadedBase {
    manifest_text: &'static str,
    package: Package,
    sources: Vec<(&'static str, &'static str)>,
    by_path: HashMap<&'static str, &'static str>,
    facade: &'static str,
}

fn leak_str(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn loaded_base() -> &'static LoadedBase {
    static LOADED: std::sync::LazyLock<LoadedBase> = std::sync::LazyLock::new(|| {
        let dir = base_dir().unwrap_or_else(|| {
            panic!(
                "could not locate {} on disk; set CINCH_BASE to the prelude directory",
                crate::manifest::PACKAGE_MANIFEST
            )
        });
        let manifest_path = dir.join(crate::manifest::PACKAGE_MANIFEST);
        let manifest_text = leak_str(std::fs::read_to_string(&manifest_path).unwrap_or_else(|e| {
            panic!("failed to read {}: {e}", manifest_path.display())
        }));
        let mut package = Package::parse(manifest_text).unwrap_or_else(|e| {
            panic!("failed to parse {}: {e}", manifest_path.display())
        });
        let facade_name = package
            .modules
            .iter()
            .find(|m| m.facade)
            .or_else(|| package.modules.iter().find(|m| m.name == "prelude"))
            .or_else(|| (package.modules.len() == 1).then(|| &package.modules[0]))
            .map(|m| m.name.clone())
            .unwrap_or_else(|| {
                panic!(
                    "base package manifest {} has no facade or prelude module",
                    manifest_path.display()
                )
            });
        let by_name: HashMap<String, PackageModule> = package
            .modules
            .iter()
            .map(|m| (m.name.clone(), m.clone()))
            .collect();

        let mut visiting: HashSet<String> = HashSet::new();
        let mut visited: HashSet<String> = HashSet::new();
        let mut ordered_modules: Vec<PackageModule> = Vec::new();
        let mut sources: Vec<(&'static str, &'static str)> = Vec::new();
        let mut by_path: HashMap<&'static str, &'static str> = HashMap::new();
        let mut facade: Option<&'static str> = None;

        #[allow(clippy::too_many_arguments)]
        fn visit_base(
            name: &str,
            facade_name: &str,
            dir: &Path,
            by_name: &HashMap<String, PackageModule>,
            visiting: &mut HashSet<String>,
            visited: &mut HashSet<String>,
            ordered_modules: &mut Vec<PackageModule>,
            sources: &mut Vec<(&'static str, &'static str)>,
            by_path: &mut HashMap<&'static str, &'static str>,
            facade: &mut Option<&'static str>,
        ) {
            if visited.contains(name) || visiting.contains(name) {
                return;
            }
            let Some(m) = by_name.get(name) else {
                return;
            };
            visiting.insert(name.to_string());
            let file_path = dir.join(&m.path);
            let contents = leak_str(std::fs::read_to_string(&file_path).unwrap_or_else(|e| {
                panic!(
                    "base package module `{}` missing at {}: {e}",
                    m.name,
                    file_path.display()
                )
            }));
            let scanned = scan_file_all_imports_with_root(contents, &m.path, &m.name)
                .unwrap_or_else(|e| {
                    panic!(
                        "failed to scan base package module `{}` at {}: {e}",
                        m.name,
                        file_path.display()
                    )
                });
            for (_, imps) in &scanned.modules {
                for (imp, _) in imps {
                    if imp == "prelude/generated" {
                        continue;
                    }
                    if by_name.contains_key(imp.as_str()) {
                        visit_base(
                            imp,
                            facade_name,
                            dir,
                            by_name,
                            visiting,
                            visited,
                            ordered_modules,
                            sources,
                            by_path,
                            facade,
                        );
                    }
                }
            }
            visiting.remove(name);
            visited.insert(name.to_string());
            let rel = leak_str(m.path.clone());
            let mut module_entry = m.clone();
            if name == facade_name {
                module_entry.facade = true;
                *facade = Some(contents);
            }
            ordered_modules.push(module_entry);
            sources.push((rel, contents));
            by_path.entry(rel).or_insert(contents);
        }

        visit_base(
            &facade_name,
            &facade_name,
            &dir,
            &by_name,
            &mut visiting,
            &mut visited,
            &mut ordered_modules,
            &mut sources,
            &mut by_path,
            &mut facade,
        );

        let facade = facade.unwrap_or_else(|| {
            panic!(
                "base package facade `{facade_name}` was not loaded from {}",
                manifest_path.display()
            )
        });
        package.modules = ordered_modules;
        LoadedBase {
            manifest_text,
            package,
            sources,
            by_path,
            facade,
        }
    });
    &LOADED
}

/// The base package manifest TOML loaded from `package.toml` on disk.
pub fn base_package_manifest() -> &'static str {
    loaded_base().manifest_text
}

/// The prelude facade source loaded from disk (`prelude.cinch`).
pub fn prelude_facade() -> &'static str {
    loaded_base().facade
}

/// All base package `(path, source)` entries loaded from disk.
pub fn base_sources() -> &'static [(&'static str, &'static str)] {
    &loaded_base().sources
}

/// One module of a package manifest: the name, the source path, and
/// whether it is the re-export facade. The module's IMPORTS are not
/// recorded here on purpose: the compiler reads them from the source
/// (`scan_file`), and a copy in the manifest is a second truth that
/// drifts the moment an import is added.
#[derive(Debug, Clone)]
pub struct PackageModule {
    pub name: String,
    pub path: String,
    pub facade: bool,
    /// Whether another package may import this module
    /// (design/base-as-a-package.md section 4.2). A module without the
    /// flag is compiled as part of its package and is invisible to
    /// consumers; a manifest that predates the field means every module it
    /// lists is exposed.
    pub exposed: bool,
}

/// Every embedded family module's `(name, source hash)`, so a produced
/// interface records the bytes it came from. Without this the family's
/// interfaces carry an empty `source_hash`, which leaves a stored
/// artifact with no witness for which sources produced it.
pub fn family_source_hashes() -> Vec<(String, String)> {
    static HASHES: std::sync::LazyLock<Vec<(String, String)>> = std::sync::LazyLock::new(|| {
        base_package()
            .modules
            .iter()
            .filter_map(|m| {
                base_source(&m.path)
                    .map(|(_, src)| (m.name.clone(), crate::interface::content_hash(src)))
            })
            .collect()
    });
    HASHES.clone()
}

/// How a diagnostic names a base module's file: `<package>/<path>`, the
/// same form as every other dependency module's.
pub fn base_module_display(name: &str) -> String {
    let base = base_package();
    match base.modules.iter().find(|m| m.name == name) {
        Some(m) => format!("{}/{}", base.name, m.path),
        None => format!("{}/{name}.cinch", base.name),
    }
}

/// A parsed package manifest (`package.toml`): the module list and
/// package metadata a package ships as data, instead of the compiler
/// holding them in code (design/base-library.md, "Packages and the
/// manifest").
#[derive(Debug, crate::StackClone)]
pub struct Package {
    pub name: String,
    pub version: String,
    /// The manifest's schema number: 1 for a fixed module list, 2 when
    /// the manifest carries `select` conditions, a `prelude` setting, or
    /// a `link` block.
    pub schema: u64,
    pub modules: Vec<PackageModule>,
    /// The package's prelude setting (design/base-as-a-package.md
    /// section 3): the compiler's default, no prelude, or a named module
    /// injected as an implicit import into every module of this package.
    pub prelude: PreludeSpec,
    /// Conditional entries: modules and link words that apply only when a
    /// condition on the target holds (sections 4.1 and 4.2).
    pub select: Vec<SelectEntry>,
    /// Link requirements that apply on every target.
    pub link: LinkSpec,
    /// The packages whose raw link words this project consents to
    /// (design/base-as-a-package.md section 4.3). Only a root project's
    /// list is consulted, so a transitive dependency cannot smuggle raw
    /// words in behind a package the consumer trusted.
    pub raw_link: Vec<String>,
    /// Machine-specific link words: project configuration, never package
    /// metadata. Applied last, excluded from the lock, and recorded in
    /// the build so a reproducibility check can refuse the artifact.
    pub local_link: LinkSpec,
    /// The `[dependencies]` entries whose source is a path: the declared
    /// package name and the directory holding it. The project loader
    /// follows them, so a dependent's manifest is found where its package
    /// lives, not only under a `vendor/` directory
    /// (`design/package-management.md`, "Sources"), and the package found
    /// there must be the one the entry names.
    pub path_dependencies: Vec<(String, PathBuf)>,
    /// The manifest bytes' content hash, recorded by [`Package::parse`].
    /// The package store keys on it (see `crate::store::package_key`), so
    /// an edit to the manifest that changes the module set or paths moves
    /// the key even when every source is unchanged.
    pub manifest_hash: String,
    /// Explicit compile-time plugin capability grants (`"meta_plugins"`).
    pub meta_plugins: Vec<crate::pkg::MetaPluginGrant>,
}

impl Package {
    /// Parse a TOML package manifest (`package.toml`) into the compiler's
    /// `Package` model.
    #[crate::grows_stack]
    pub fn parse(text: &str) -> Result<Package> {
        use crate::interface::JsonValue;
        let wrap = |e: crate::interface::ParseError| Error::plain(format!("package manifest: {e}"));
        let doc = crate::manifest::parse_manifest_interface_json(text)?;
        let obj = doc.as_object().map_err(wrap)?;
        let field = |k: &str| -> Result<&JsonValue> {
            obj.get(k)
                .ok_or_else(|| Error::plain(format!("package manifest: missing `{k}`")))
        };
        let name = str_of(field("name")?, "name")?;
        let version = str_of(field("version")?, "version")?;
        let mut modules: Vec<PackageModule> = Vec::new();
        for m in field("modules")?.as_array().map_err(wrap)? {
            modules.push(parse_module(m)?);
        }
        let schema = match obj.get("schema") {
            None => 1,
            Some(v) => v.as_num().unwrap_or(1),
        };
        let prelude = match obj.get("prelude") {
            None => PreludeSpec::Default,
            Some(v) => match v.as_str() {
                Ok("none") => PreludeSpec::None,
                Ok("default") => PreludeSpec::Default,
                Ok(name) if !name.is_empty() => PreludeSpec::Module(name.to_string()),
                _ => {
                    return Err(Error::plain(
                        "package manifest: `prelude` takes a module name, `default`, or `none`",
                    ))
                }
            },
        };
        let link = match obj.get("link") {
            None => LinkSpec::default(),
            Some(v) => LinkSpec::parse(v)?,
        };
        let mut raw_link: Vec<String> = Vec::new();
        if let Some(v) = obj.get("raw_link") {
            for item in v.as_array().map_err(wrap)? {
                raw_link.push(str_of(item, "a raw_link entry")?);
            }
        }
        let local_link = match obj.get("local_link") {
            None => LinkSpec::default(),
            Some(v) => LinkSpec::parse(v)?,
        };
        let mut select: Vec<SelectEntry> = Vec::new();
        match obj.get("select") {
            None => {}
            Some(v) => {
                for (i, entry) in v.as_array().map_err(wrap)?.iter().enumerate() {
                    let o = entry.as_object().map_err(wrap)?;
                    let when = match o.get("when") {
                        None => When::default(),
                        Some(w) => When::parse(w)?,
                    };
                    let mut mods: Vec<PackageModule> = Vec::new();
                    if let Some(ms) = o.get("modules") {
                        for m in ms.as_array().map_err(wrap)? {
                            mods.push(parse_module(m)?);
                        }
                    }
                    let link = match o.get("link") {
                        None => LinkSpec::default(),
                        Some(v) => LinkSpec::parse(v)?,
                    };
                    if mods.is_empty() && link.is_empty() {
                        return Err(Error::plain(format!(
                            "package manifest: `select` entry {i} changes nothing (no modules, no link words)"
                        )));
                    }
                    select.push(SelectEntry { when, modules: mods, link });
                }
            }
        }
        let mut path_dependencies: Vec<(String, PathBuf)> = Vec::new();
        if let Some(deps) = obj.get("dependencies") {
            for dep in deps.as_array().map_err(wrap)? {
                let dep = dep.as_object().map_err(wrap)?;
                if dep.get("source").and_then(|s| s.as_str().ok()) != Some("path") {
                    continue;
                }
                let declared = str_of(dep.get("name").ok_or_else(|| {
                    Error::plain("package manifest: a dependency has no name")
                })?, "a dependency `name`")?;
                let path = dep
                    .get("path")
                    .and_then(|p| p.as_str().ok())
                    .ok_or_else(|| {
                        Error::plain("package manifest: a path dependency needs `path`")
                    })?;
                path_dependencies.push((declared, PathBuf::from(path)));
            }
        }
        let mut meta_plugins: Vec<crate::pkg::MetaPluginGrant> = Vec::new();
        if let Some(raw_plugins) = obj.get("meta_plugins") {
            for (i, entry) in raw_plugins.as_array().map_err(wrap)?.iter().enumerate() {
                let po = entry.as_object().map_err(wrap)?;
                crate::pkg::validate_meta_plugin_keys(i, po.keys().map(String::as_str))?;
                let module = match po.get("module") {
                    Some(v) => str_of(v, "`meta_plugins` entry needs string `module`")?,
                    None => {
                        return Err(Error::plain(format!(
                            "package manifest: `meta_plugins[{i}]` is missing `module`"
                        )))
                    }
                };
                let allow_arr = po.get("allow").ok_or_else(|| {
                    Error::plain(format!(
                        "package manifest: `meta_plugins[{i}]` is missing `allow`"
                    ))
                })?;
                let mut allow_tokens = Vec::new();
                for item in allow_arr.as_array().map_err(wrap)? {
                    allow_tokens.push(str_of(item, "`meta_plugins` `allow` entries must be strings")?);
                }
                let allow_refs: Vec<&str> = allow_tokens.iter().map(String::as_str).collect();
                meta_plugins.push(crate::pkg::build_meta_plugin_grant(i, &module, &allow_refs)?);
            }
        }
        Ok(Package {
            name,
            version,
            schema,
            modules,
            prelude,
            select,
            link,
            raw_link,
            local_link,
            path_dependencies,
            manifest_hash: crate::interface::content_hash(text),
            meta_plugins,
        })
    }

    /// The facade's position in the module list: the split between the
    /// early homes (checked before it) and the late ones.
    pub fn facade_index(&self) -> usize {
        self.modules
            .iter()
            .position(|module| module.facade)
            .unwrap_or(self.modules.len())
    }

    /// `(&PackageModule, path, source)` for every base module, in module order.
    pub fn ordered_module_entries(&self) -> Result<Vec<(&PackageModule, &'static str, &'static str)>> {
        self.modules
            .iter()
            .map(|m| {
                let (path, src) = base_source(&m.path).ok_or_else(|| {
                    Error::plain(format!(
                        "package manifest: no base source for `{}`",
                        m.path
                    ))
                })?;
                Ok((m, path, src))
            })
            .collect()
    }

    /// `(path, source)` for every base module, in module order.
    pub fn ordered_sources(&self) -> Result<Vec<(&'static str, &'static str)>> {
        self.ordered_module_entries().map(|entries| {
            entries
                .into_iter()
                .map(|(_, path, src)| (path, src))
                .collect()
        })
    }

    /// Every module name, in module order.
    pub fn module_names(&self) -> Vec<String> {
        self.modules.iter().map(|m| m.name.clone()).collect()
    }
}

/// A package's prelude setting (design/base-as-a-package.md section 3).
#[derive(Debug, crate::StackClone, PartialEq, Eq)]
pub enum PreludeSpec {
    /// No `prelude` field: the compiler's built-in prelude, which is the
    /// embedded facade today and `cinch/base`'s facade after the cut.
    Default,
    /// `"prelude": "none"`: nothing is injected. The preregistered type
    /// names remain in scope, because a signature needs them.
    None,
    /// `"prelude": "Some.Module"`: that module is imported implicitly at
    /// the top of every module in this package.
    Module(String),
}

/// A condition on the target (section 4.1). Inside one `When`, keys are
/// ANDed; a list value is ORed; a missing key matches anything.
#[derive(Debug, Clone, Default)]
pub struct When {
    pub os: Vec<String>,
    pub arch: Vec<String>,
    pub os_version: Option<String>,
    pub libc: Vec<String>,
    pub compiler: Option<String>,
    pub runtime_abi: Option<String>,
    pub target: Vec<String>,
}

/// The facts a condition is evaluated against: the compile TARGET, never
/// the build host.
#[derive(Debug, Clone)]
pub struct TargetFacts {
    pub triple: String,
    pub os: String,
    pub arch: String,
    pub libc: String,
    /// `None` when the caller stated no platform version. A condition on
    /// `os_version` then refuses instead of guessing, because a
    /// host-derived version makes the lock machine-specific.
    pub os_version: Option<String>,
    pub compiler: String,
    pub runtime_abi: String,
}

impl TargetFacts {
    /// The facts of a target profile, with the compiler's own version and
    /// runtime ABI.
    pub fn of(profile: &crate::core::TargetProfile) -> TargetFacts {
        TargetFacts {
            triple: profile.triple.clone(),
            os: profile.os.clone(),
            arch: profile.arch.clone(),
            libc: profile.libc.clone(),
            os_version: profile.os_version.clone(),
            compiler: env!("CARGO_PKG_VERSION").to_string(),
            runtime_abi: crate::interface::RUNTIME_ABI_VERSION.to_string(),
        }
    }
}

/// One `select` entry: the modules and link words that apply when
/// `when` holds.
#[derive(Debug, Clone)]
pub struct SelectEntry {
    pub when: When,
    pub modules: Vec<PackageModule>,
    pub link: LinkSpec,
}

/// One `pkgconfig` requirement: the module name and an optional minimum
/// version. Resolution runs `pkg-config` once at install time and the
/// resolved words are recorded in the lock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PkgConfigReq {
    pub name: String,
    pub min: Option<String>,
}

/// What a package needs from the final link, in semantic fields
/// (section 4.3) plus the raw escape hatch.
#[derive(Debug, Clone, Default)]
pub struct LinkSpec {
    pub libs: Vec<String>,
    pub frameworks: Vec<String>,
    pub rpaths: Vec<String>,
    pub libdirs: Vec<String>,
    pub dll_dirs: Vec<String>,
    pub soname: Option<String>,
    pub whole_archive: Vec<String>,
    pub import_libs: Vec<String>,
    pub system_libs: Vec<String>,
    pub pkgconfig: Vec<PkgConfigReq>,
    /// The escape hatch: words recorded verbatim, refused unless the
    /// consuming root consents, and reported by `cinch pkg verify`.
    pub raw_ldflags: Vec<String>,
    pub raw_cflags: Vec<String>,
}

/// A package resolved for one target: the module list the compiler
/// builds, the link requirements that apply, and the prelude setting.
#[derive(Debug, Clone)]
pub struct ResolvedPackage {
    pub name: String,
    pub version: String,
    pub modules: Vec<PackageModule>,
    pub link: LinkSpec,
    pub prelude: PreludeSpec,
    /// The indices of the `select` entries that applied, so a report can
    /// name what the target chose.
    pub matched: Vec<usize>,
    pub meta_plugins: Vec<crate::pkg::MetaPluginGrant>,
}

impl LinkSpec {
    /// Parse a `link` object. Unknown keys are refused: a typo in a link
    /// field would otherwise silently drop a requirement.
    pub(crate) fn parse(v: &crate::interface::JsonValue) -> Result<LinkSpec> {
        let wrap = |e: crate::interface::ParseError| Error::plain(format!("package manifest: link: {e}"));
        let obj = v.as_object().map_err(wrap)?;
        let mut none = LinkSpec::default();
        let strings = |key: &str| -> Result<Vec<String>> {
            match obj.get(key) {
                None => Ok(Vec::new()),
                Some(v) => {
                    let mut out = Vec::new();
                    for item in v.as_array().map_err(wrap)? {
                        out.push(str_of(item, key)?);
                    }
                    Ok(out)
                }
            }
        };
        none.libs = strings("libs")?;
        none.frameworks = strings("frameworks")?;
        none.rpaths = strings("rpaths")?;
        none.libdirs = strings("libdirs")?;
        none.dll_dirs = strings("dll_dirs")?;
        none.whole_archive = strings("whole_archive")?;
        none.import_libs = strings("import_libs")?;
        none.system_libs = strings("system_libs")?;
        none.soname = match obj.get("soname") {
            None => None,
            Some(v) => Some(str_of(v, "soname")?),
        };
        if let Some(pc) = obj.get("pkgconfig") {
            for entry in pc.as_array().map_err(wrap)? {
                let o = entry.as_object().map_err(wrap)?;
                let name = match o.get("name") {
                    Some(v) => str_of(v, "a pkgconfig entry needs `name`")?,
                    None => {
                        return Err(Error::plain(
                            "package manifest: a pkgconfig entry needs `name`",
                        ))
                    }
                };
                let min = match o.get("min") {
                    None => None,
                    Some(v) => Some(str_of(v, "pkgconfig min")?),
                };
                none.pkgconfig.push(PkgConfigReq { name, min });
            }
        }
        if let Some(raw) = obj.get("raw") {
            let raw = raw.as_object().map_err(wrap)?;
            for (key, slot) in [
                ("ldflags", &mut none.raw_ldflags),
                ("cflags", &mut none.raw_cflags),
            ] {
                if let Some(v) = raw.get(key) {
                    for item in v.as_array().map_err(wrap)? {
                        slot.push(str_of(item, key)?);
                    }
                }
            }
            for key in raw.keys() {
                if key != "ldflags" && key != "cflags" {
                    return Err(Error::plain(format!(
                        "package manifest: link.raw: unknown key `{key}` (allowed: ldflags, cflags)"
                    )));
                }
            }
        }
        for key in obj.keys() {
            if !matches!(
                key.as_str(),
                "libs"
                    | "frameworks"
                    | "rpaths"
                    | "libdirs"
                    | "dll_dirs"
                    | "soname"
                    | "whole_archive"
                    | "import_libs"
                    | "system_libs"
                    | "pkgconfig"
                    | "raw"
            ) {
                return Err(Error::plain(format!(
                    "package manifest: link: unknown key `{key}` (allowed: libs, frameworks, rpaths, \
                     libdirs, dll_dirs, soname, whole_archive, import_libs, system_libs, pkgconfig, raw)"
                )));
            }
        }
        Ok(none)
    }

    /// Whether this contribution is empty in every tier.
    #[crate::grows_stack]
    pub fn is_empty(&self) -> bool {
        self.libs.is_empty()
            && self.frameworks.is_empty()
            && self.rpaths.is_empty()
            && self.libdirs.is_empty()
            && self.dll_dirs.is_empty()
            && self.soname.is_none()
            && self.whole_archive.is_empty()
            && self.import_libs.is_empty()
            && self.system_libs.is_empty()
            && self.pkgconfig.is_empty()
            && self.raw_ldflags.is_empty()
            && self.raw_cflags.is_empty()
    }

    /// Union another contribution into this one, keeping order and
    /// dropping exact duplicates so a base entry plus a version override
    /// does not link the same library twice.
    pub fn merge(&mut self, other: &LinkSpec) {
        fn add(dst: &mut Vec<String>, src: &[String]) {
            for s in src {
                if !dst.contains(s) {
                    dst.push(s.clone());
                }
            }
        }
        add(&mut self.libs, &other.libs);
        add(&mut self.frameworks, &other.frameworks);
        add(&mut self.rpaths, &other.rpaths);
        add(&mut self.libdirs, &other.libdirs);
        add(&mut self.dll_dirs, &other.dll_dirs);
        add(&mut self.whole_archive, &other.whole_archive);
        add(&mut self.import_libs, &other.import_libs);
        add(&mut self.system_libs, &other.system_libs);
        add(&mut self.raw_ldflags, &other.raw_ldflags);
        add(&mut self.raw_cflags, &other.raw_cflags);
        for pc in &other.pkgconfig {
            if !self.pkgconfig.contains(pc) {
                self.pkgconfig.push(pc.clone());
            }
        }
        if self.soname.is_none() {
            self.soname = other.soname.clone();
        }
    }

    /// Whether any contribution is the raw escape hatch.
    pub fn has_raw(&self) -> bool {
        !self.raw_ldflags.is_empty() || !self.raw_cflags.is_empty()
    }
}

impl When {
    /// Parse a `when` object. An unknown key is an error: a misspelled
    /// condition would otherwise match everything and silently select a
    /// platform branch.
    pub(crate) fn parse(v: &crate::interface::JsonValue) -> Result<When> {
        let wrap = |e: crate::interface::ParseError| Error::plain(format!("package manifest: when: {e}"));
        let obj = v.as_object().map_err(wrap)?;
        let mut when = When::default();
        for (key, value) in obj {
            let list = |value: &crate::interface::JsonValue| -> Result<Vec<String>> {
                match value.as_str() {
                    Ok(s) => Ok(vec![s.to_string()]),
                    Err(_) => {
                        let mut out = Vec::new();
                        for item in value.as_array().map_err(wrap)? {
                            out.push(str_of(item, key)?);
                        }
                        Ok(out)
                    }
                }
            };
            match key.as_str() {
                "os" => when.os = list(value)?,
                "arch" => when.arch = list(value)?,
                "libc" => when.libc = list(value)?,
                "target" => when.target = list(value)?,
                "os_version" => when.os_version = Some(str_of(value, "os_version")?),
                "compiler" => when.compiler = Some(str_of(value, "compiler")?),
                "runtime_abi" => when.runtime_abi = Some(str_of(value, "runtime_abi")?),
                other => {
                    return Err(Error::plain(format!(
                        "package manifest: when: unknown condition `{other}` (allowed: os, arch, \
                         os_version, libc, compiler, runtime_abi, target)"
                    )))
                }
            }
        }
        Ok(when)
    }

    /// Whether this condition holds for `facts`. `os_version` refuses when
    /// the target states no version rather than guessing.
    pub fn matches(&self, facts: &TargetFacts, pkg: &str) -> Result<bool> {
        fn any_of(list: &[String], value: &str, normalise: fn(&str) -> String) -> bool {
            list.is_empty() || list.iter().any(|v| normalise(v) == normalise(value))
        }
        if !any_of(&self.os, &facts.os, normalise_os) {
            return Ok(false);
        }
        if !any_of(&self.arch, &facts.arch, normalise_arch) {
            return Ok(false);
        }
        if !any_of(&self.libc, &facts.libc, |s| s.to_ascii_lowercase()) {
            return Ok(false);
        }
        if !self.target.is_empty()
            && !self
                .target
                .iter()
                .any(|t| normalise_arch(t) == normalise_arch(&facts.triple))
        {
            return Ok(false);
        }
        if let Some(want) = &self.runtime_abi {
            if want != &facts.runtime_abi {
                return Ok(false);
            }
        }
        if let Some(want) = &self.compiler {
            if !version_matches(&facts.compiler, want) {
                return Ok(false);
            }
        }
        if let Some(want) = &self.os_version {
            let Some(have) = facts.os_version.as_deref() else {
                return Err(Error::plain(format!(
                    "{pkg}: the manifest selects on `os_version {want}`, and the target states no \
                     platform version; pass --target-version (for example --target-version 14.0)"
                )));
            };
            if !version_matches(have, want) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The condition as its author wrote it, for a refusal that has to say
    /// which condition would make a module available: one space-separated
    /// conjunction, a list in parentheses, `always` when it selects
    /// unconditionally.
    pub fn describe(&self) -> String {
        let list = |values: &[String]| -> Option<String> {
            match values {
                [] => None,
                [one] => Some(one.clone()),
                many => Some(format!("({})", many.join(", "))),
            }
        };
        let mut parts: Vec<String> = Vec::new();
        for (key, value) in [
            ("os", list(&self.os)),
            ("arch", list(&self.arch)),
            ("libc", list(&self.libc)),
            ("target", list(&self.target)),
        ] {
            if let Some(value) = value {
                parts.push(format!("{key} {value}"));
            }
        }
        for (key, value) in [
            ("os_version", &self.os_version),
            ("compiler", &self.compiler),
            ("runtime_abi", &self.runtime_abi),
        ] {
            if let Some(value) = value {
                parts.push(format!("{key} {value}"));
            }
        }
        if parts.is_empty() {
            "always".to_string()
        } else {
            parts.join(" ")
        }
    }
}

/// `darwin` is the manifest's spelling; a caller may write `macos`.
fn normalise_os(s: &str) -> String {
    match s.to_ascii_lowercase().as_str() {
        "macos" | "osx" | "darwin" => "darwin".to_string(),
        other => other.to_string(),
    }
}

/// A triple writes `aarch64`, a manifest may write `arm64`.
fn normalise_arch(s: &str) -> String {
    match s.to_ascii_lowercase().as_str() {
        "arm64" | "aarch64" => "aarch64".to_string(),
        "amd64" | "x86_64" | "x64" => "x86_64".to_string(),
        other => other.to_string(),
    }
}

/// Compare a dotted version against a constraint such as `>=14.0`,
/// `=13.4`, `<12`, or a bare `14.0` (exact).
pub fn version_matches(have: &str, want: &str) -> bool {
    let want = want.trim();
    let (op, rest) = if let Some(r) = want.strip_prefix(">=") {
        (">=", r)
    } else if let Some(r) = want.strip_prefix("<=") {
        ("<=", r)
    } else if let Some(r) = want.strip_prefix("==") {
        ("=", r)
    } else if let Some(r) = want.strip_prefix('>') {
        (">", r)
    } else if let Some(r) = want.strip_prefix('<') {
        ("<", r)
    } else if let Some(r) = want.strip_prefix('=') {
        ("=", r)
    } else {
        ("=", want)
    };
    let order = compare_versions(have, rest.trim());
    match op {
        ">=" => order != std::cmp::Ordering::Less,
        ">" => order == std::cmp::Ordering::Greater,
        "<=" => order != std::cmp::Ordering::Greater,
        "<" => order == std::cmp::Ordering::Less,
        _ => order == std::cmp::Ordering::Equal,
    }
}

/// Numeric segment comparison of two dotted versions, so `14.10` is
/// greater than `14.9` (a string compare gets that wrong).
fn compare_versions(a: &str, b: &str) -> std::cmp::Ordering {
    let mut left = a.split(['.', '-', '+']);
    let mut right = b.split(['.', '-', '+']);
    loop {
        match (left.next(), right.next()) {
            (None, None) => return std::cmp::Ordering::Equal,
            (None, Some(r)) => {
                return if r.parse::<u64>().unwrap_or(0) == 0 {
                    std::cmp::Ordering::Equal
                } else {
                    std::cmp::Ordering::Less
                }
            }
            (Some(l), None) => {
                return if l.parse::<u64>().unwrap_or(0) == 0 {
                    std::cmp::Ordering::Equal
                } else {
                    std::cmp::Ordering::Greater
                }
            }
            (Some(l), Some(r)) => {
                let (Ok(l), Ok(r)) = (l.parse::<u64>(), r.parse::<u64>()) else {
                    return l.cmp(r);
                };
                match l.cmp(&r) {
                    std::cmp::Ordering::Equal => continue,
                    other => return other,
                }
            }
        }
    }
}

/// One module entry of a manifest, shared by the unconditional list and
/// the `select` entries.
fn parse_module(m: &crate::interface::JsonValue) -> Result<PackageModule> {
    let wrap = |e: crate::interface::ParseError| Error::plain(format!("package manifest: {e}"));
    let o = m.as_object().map_err(wrap)?;
    let path = match o.get("path") {
        Some(v) => str_of(v, "a module entry needs `path`")?,
        None => return Err(Error::plain("package manifest: a module entry needs `path`")),
    };
    let explicit_name = match o.get("name") {
        Some(v) => Some(str_of(v, "a module entry `name` must be a string")?),
        None => None,
    };
    let name = crate::pkg::resolve_module_entry_name(explicit_name.as_deref(), &path)?;
    let facade = matches!(o.get("facade"), Some(crate::interface::JsonValue::Bool(true)));
    let exposed = match o.get("exposed") {
        None => true,
        Some(v) => v
            .as_bool()
            .map_err(|_| Error::plain("package manifest: `exposed` takes true or false"))?,
    };
    for key in o.keys() {
        if !matches!(key.as_str(), "name" | "path" | "facade" | "exposed") {
            return Err(Error::plain(format!(
                "package manifest: unknown module key `{key}` (allowed: name, path, facade, exposed)"
            )));
        }
    }
    Ok(PackageModule {
        name,
        path,
        facade,
        exposed,
    })
}

impl Package {
    /// Resolve this package for one target: the module list the compiler
    /// builds, the link requirements that apply, and the prelude setting
    /// (design/base-as-a-package.md sections 4.1 to 4.4).
    pub fn resolve(&self, facts: &TargetFacts) -> Result<ResolvedPackage> {
        let mut modules = self.modules.clone();
        let mut link = self.link.clone();
        let mut matched: Vec<usize> = Vec::new();
        for (i, entry) in self.select.iter().enumerate() {
            if !entry.when.matches(facts, &self.name)? {
                continue;
            }
            matched.push(i);
            for m in &entry.modules {
                match modules.iter().find(|existing| existing.name == m.name) {
                    None => modules.push(m.clone()),
                    Some(existing) if existing.path == m.path => {
                        // The same module named twice with one path is
                        // additive, so a base set plus an override works.
                    }
                    Some(existing) => {
                        return Err(Error::plain(format!(
                            "{}: module `{}` is selected twice with different paths (`{}` and `{}`) \
                             for target {}",
                            self.name, m.name, existing.path, m.path, facts.triple
                        )))
                    }
                }
            }
            link.merge(&entry.link);
        }
        Ok(ResolvedPackage {
            name: self.name.clone(),
            version: self.version.clone(),
            modules,
            link,
            prelude: self.prelude.clone(),
            matched,
            meta_plugins: self.meta_plugins.clone(),
        })
    }
}

impl ResolvedPackage {
    /// Every resolved module name, in module order.
    pub fn module_names(&self) -> Vec<String> {
        self.modules.iter().map(|m| m.name.clone()).collect()
    }

    /// The module names another package may import.
    pub fn exposed_names(&self) -> Vec<String> {
        self.modules
            .iter()
            .filter(|m| m.exposed)
            .map(|m| m.name.clone())
            .collect()
    }

    /// Whether a module is part of the resolution at all.
    pub fn owns(&self, module: &str) -> bool {
        self.modules.iter().any(|m| m.name == module)
    }
}

/// Which modules one project resolves for each profile of a build
/// (design/base-as-a-package.md, "Host and target are different
/// questions"): availability is a per-profile fact, and one build computes
/// both answers from the same manifests. A module no manifest declares (a
/// source file beside the entry, a prelude family member) is available for
/// both profiles, because no condition governs it.
#[derive(Clone, Debug, Default)]
pub struct ModuleAvailability {
    host: std::collections::BTreeSet<String>,
    target: std::collections::BTreeSet<String>,
    /// Every module a manifest declares, with the package that declares
    /// it and the `select` conditions that name it. A module two
    /// conditions select keeps both, so the refusal can show the one that
    /// would apply.
    declared: std::collections::BTreeMap<String, (String, Vec<String>)>,
    /// Why the host resolution could not be computed. Absent normally;
    /// when present, the host side is not evidence for a refusal, and the
    /// artifact manifest records the reason instead of pretending.
    pub host_unresolved: Option<String>,
    /// Whether the host resolution used the target's stated platform
    /// version, because the compiler cannot ask the host for its own. The
    /// artifact manifest records it: a module selected only by that
    /// version is then a fact about the target, not about the host.
    pub host_os_version_from_target: bool,
}

impl ModuleAvailability {
    /// The availability facts of a compile that resolves no package and
    /// reads no host: the incremental session and the single-source check
    /// entries. Nothing is declared, so no module's availability is a
    /// separate fact, and the artifact manifest says so rather than
    /// claiming a resolution that never ran.
    pub fn untracked(reason: &str) -> ModuleAvailability {
        ModuleAvailability {
            host_unresolved: Some(reason.to_string()),
            ..ModuleAvailability::default()
        }
    }
    /// Build the availability facts from the two resolutions of a
    /// project's manifests. `declared` is every manifest the project
    /// contains, for the packages a resolution may leave a module out of.
    fn from_resolutions(
        host: &[(PathBuf, Package, ResolvedPackage)],
        target: &[(PathBuf, Package, ResolvedPackage)],
        declared: &[(PathBuf, Package)],
    ) -> ModuleAvailability {
        let mut facts = ModuleAvailability::default();
        for (_, _, package) in target {
            for m in &package.modules {
                facts.target.insert(m.name.clone());
            }
        }
        for (_, _, package) in host {
            for m in &package.modules {
                facts.host.insert(m.name.clone());
            }
        }
        for (_, package) in declared {
            for m in &package.modules {
                facts
                    .declared
                    .entry(m.name.clone())
                    .or_insert_with(|| (package.name.clone(), Vec::new()));
            }
            for entry in &package.select {
                for m in &entry.modules {
                    let (_, conditions) = facts
                        .declared
                        .entry(m.name.clone())
                        .or_insert_with(|| (package.name.clone(), Vec::new()));
                    let condition = entry.when.describe();
                    if !conditions.contains(&condition) {
                        conditions.push(condition);
                    }
                }
            }
        }
        facts
    }

    /// Every module this project resolves for `context`'s profile.
    pub fn modules(&self, context: crate::core::BuildContext) -> &std::collections::BTreeSet<String> {
        match context {
            crate::core::BuildContext::Emitted => &self.target,
            crate::core::BuildContext::CompileTime => &self.host,
        }
    }

    /// Is this module part of the resolution for `context`'s profile?
    /// `None` when the host resolution could not be computed, which is the
    /// one answer the compiler does not have and does not invent.
    pub fn available_for(&self, context: crate::core::BuildContext, module: &str) -> Option<bool> {
        if context == crate::core::BuildContext::CompileTime && self.host_unresolved.is_some() {
            return None;
        }
        Some(self.modules(context).contains(module))
    }

    /// The package whose manifest declares this module, if one does.
    pub fn owner(&self, module: &str) -> Option<&str> {
        self.declared.get(module).map(|(package, _)| package.as_str())
    }

    /// The `select` conditions that name this module, in manifest order.
    /// Empty when its manifest lists it unconditionally.
    pub fn conditions(&self, module: &str) -> Vec<String> {
        self.declared
            .get(module)
            .map(|(_, conditions)| conditions.clone())
            .unwrap_or_default()
    }

    /// Every module a manifest in this project declares, sorted, for the
    /// artifact manifest's availability rows.
    pub fn declared_modules(&self) -> Vec<String> {
        self.declared.keys().cloned().collect()
    }

    /// One module's availability for one profile, spelled for the artifact
    /// manifest. `undecided` is the honest answer when the compiler has no
    /// host resolution to read.
    pub fn availability_spelling(
        &self,
        context: crate::core::BuildContext,
        module: &str,
    ) -> &'static str {
        match self.available_for(context, module) {
            Some(true) => "available",
            Some(false) => "unavailable",
            None => "undecided",
        }
    }

    /// The condition sentence a refusal quotes, phrased so it reads after
    /// the package name: "selects it `when os darwin`".
    fn condition_account(&self, module: &str) -> String {
        let conditions = self.conditions(module);
        match conditions.as_slice() {
            [] => "lists it unconditionally, so the resolution left it out for another reason"
                .to_string(),
            [one] => format!("selects it `when {one}`"),
            many => format!(
                "selects it `when {}`",
                many.iter()
                    .map(|c| format!("({c})"))
                    .collect::<Vec<_>>()
                    .join(" or `when ")
            ),
        }
    }
}

fn str_of(v: &crate::interface::JsonValue, what: &str) -> Result<String> {
    v.as_str()
        .map(|s| s.to_string())
        .map_err(|e| Error::plain(format!("package manifest: {what}: {e}")))
}

/// The disk-loaded `(path, source)` entry for a base package manifest path.
pub fn base_source(path: &str) -> Option<(&'static str, &'static str)> {
    loaded_base()
        .by_path
        .get_key_value(path)
        .map(|(&path, &source)| (path, source))
}

/// The base package, parsed once from `package.toml` on disk with its
/// `modules` topologically ordered from the prelude facade's imports.
pub fn base_package() -> &'static Package {
    match installed_base::selected() {
        Ok(Some(base)) => &base.package,
        Ok(None) => &loaded_base().package,
        Err(e) => panic!("{e}"),
    }
}

/// The base prelude family's sources in derived dependency order.
pub fn prelude_sources() -> Vec<(&'static str, &'static str)> {
    base_package()
        .ordered_sources()
        .unwrap_or_else(|e| panic!("the base package manifest is inconsistent: {e}"))
}

/// Every base prelude module name (the facade's transitive dependencies and
/// the facade), in derived dependency order: imports of these resolve to the
/// loaded prelude sources, never to a file beside the entry unless an
/// explicit source module shadows the copy.
pub fn prelude_module_names() -> Vec<String> {
    base_package().module_names()
}

/// Whether `name` is a module of the base prelude family.
pub fn is_prelude_module(name: &str) -> bool {
    base_package().modules.iter().any(|m| m.name == name)
}

/// Locate the installed `cinch/stdlib` package root (the directory containing
/// its `package.toml` manifest and module tree).
///
/// Search order:
/// 1. `CINCH_STDLIB` environment variable when set and containing `package.toml`.
/// 2. `CINCH_BASE` environment variable when set and containing `package.toml`.
/// 3. Toolchain-adjacent sysroot (`<exe>/../share/cinch/stdlib`, `<exe>/../share/cinch/base`,
///    `<exe>/stdlib`, `<exe>/base`).
/// 4. Ancestor search from `current_exe()` and `current_dir()` for `packages/stdlib/package.toml`.
/// 5. Source-tree fallback (`<CARGO_MANIFEST_DIR>/../packages/stdlib`) for development builds.
pub fn stdlib_dir() -> Option<PathBuf> {
    // An installed base is not an invitation to discover a second
    // prelude beside the compiler executable.
    if let Some(object) = installed_base::requested() {
        let explicit = PathBuf::from(std::env::var_os("CINCH_STDLIB")?);
        return (Some(explicit.as_path()) != object.parent() && has_pkg_manifest(&explicit))
            .then_some(explicit);
    }
    fn has_pkg_manifest(dir: &Path) -> bool {
        dir.join(crate::manifest::PACKAGE_MANIFEST).is_file()
    }
    for var in ["CINCH_STDLIB", "CINCH_BASE"] {
        if let Some(env_dir) = std::env::var_os(var) {
            let path = PathBuf::from(env_dir);
            if has_pkg_manifest(&path) {
                return Some(path);
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            for candidate in [
                exe_dir.join("../share/cinch/stdlib"),
                exe_dir.join("../share/cinch/base"),
                exe_dir.join("stdlib"),
                exe_dir.join("base"),
            ] {
                if has_pkg_manifest(&candidate) {
                    return Some(candidate);
                }
            }
            for ancestor in exe_dir.ancestors() {
                for rel in ["packages/stdlib", "src/packages/stdlib"] {
                    let candidate = ancestor.join(rel);
                    if has_pkg_manifest(&candidate) {
                        return Some(candidate);
                    }
                }
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        for ancestor in cwd.ancestors() {
            let candidate = ancestor.join("packages/stdlib");
            if has_pkg_manifest(&candidate) {
                return Some(candidate);
            }
        }
    }
    let dev = Path::new(env!("CARGO_MANIFEST_DIR")).join("../packages/stdlib");
    if has_pkg_manifest(&dev) {
        return Some(dev);
    }
    None
}

/// The default `cinch/stdlib` package manifest, parsed once from disk when
/// `CINCH_STDLIB` and `CINCH_BASE` are not overriding the sysroot.
fn default_stdlib_package() -> &'static Option<(PathBuf, Package)> {
    static STDLIB: std::sync::LazyLock<Option<(PathBuf, Package)>> =
        std::sync::LazyLock::new(|| {
            let dir = stdlib_dir()?;
            let text =
                std::fs::read_to_string(dir.join(crate::manifest::PACKAGE_MANIFEST)).ok()?;
            let pkg = Package::parse(&text).ok()?;
            Some((dir, pkg))
        });
    &STDLIB
}

/// The active `cinch/stdlib` package root and parsed `package.toml` manifest, if
/// present in the toolchain sysroot or `CINCH_STDLIB` / `CINCH_BASE`.
pub fn stdlib_package() -> Result<Option<(PathBuf, Package)>> {
    if std::env::var_os("CINCH_STDLIB").is_some() || std::env::var_os("CINCH_BASE").is_some() {
        let Some(dir) = stdlib_dir() else {
            return Ok(None);
        };
        let manifest_path = dir.join(crate::manifest::PACKAGE_MANIFEST);
        let text = std::fs::read_to_string(&manifest_path)
            .map_err(|e| Error::plain(format!("{}: {e}", manifest_path.display())))?;
        let pkg = Package::parse(&text)
            .map_err(|e| Error::plain(format!("{}: {e}", manifest_path.display())))?;
        return Ok(Some((dir, pkg)));
    }
    Ok(default_stdlib_package().clone())
}

/// Resolve every exposed module declared by the toolchain's `cinch/stdlib`
/// package for `facts`, returning a map from module name to source path.
pub fn stdlib_module_map(facts: &TargetFacts) -> Result<HashMap<String, PathBuf>> {
    let Some((dir, pkg)) = stdlib_package()? else {
        return Ok(HashMap::new());
    };
    let resolved = pkg.resolve(facts).map_err(|e| {
        Error::plain(format!(
            "{}: {e}",
            dir.join(crate::manifest::PACKAGE_MANIFEST).display()
        ))
    })?;
    let mut map = HashMap::with_capacity(resolved.modules.len());
    for m in resolved.modules {
        if m.exposed {
            let path = dir.join(&m.path);
            if path.is_file() {
                map.insert(m.name, path);
            }
        }
    }
    Ok(map)
}

/// The parsed prelude family: the scheme homes in dependency order
/// with the `Prelude` facade last, every module's fixity table, and
/// the facade's fixity table (the base table all parsing uses).
pub struct PreludeSources {
    pub modules: Vec<crate::ast::Module>,
    pub fixities: HashMap<String, FixityTable>,
    pub exported_fixities: HashMap<String, FixityTable>,
    pub base: FixityTable,
}

/// Parse the embedded family with the WIT adapters' generated
/// vocabulary appended to the facade's source file (the vocabulary
/// declares inside the facade and joins its export list).
pub fn parse_prelude(adapters: &[crate::interface::WitAdapter]) -> Result<PreludeSources> {
    if installed_base::selected()?.is_some() {
        return Err(Error::plain("the installed base has no source prelude; use the package driver"));
    }
    let pkg = base_package();
    let facade_src = prelude_source_with(adapters);
    parse_prelude_package(pkg, |path| base_source(path).map(|(_, s)| s), Some(facade_src.as_str()))
}

fn parse_prelude_package<'a>(
    pkg: &Package,
    source_lookup: impl Fn(&str) -> Option<&'a str>,
    facade_override: Option<&str>,
) -> Result<PreludeSources> {
    let facade_at = pkg.facade_index();
    let facade_mod = pkg.modules.get(facade_at).filter(|m| m.facade);
    let facade_name = facade_mod.map(|m| m.name.as_str()).unwrap_or("prelude");
    let facade_path = facade_mod.map(|m| m.path.as_str()).unwrap_or("prelude.cinch");
    let mut files = Vec::with_capacity(pkg.modules.len());
    for (i, m) in pkg.modules.iter().enumerate() {
        let source = if i == facade_at {
            if let Some(ov) = facade_override {
                ov
            } else {
                source_lookup(&m.path).ok_or_else(|| {
                    Error::plain(format!("package manifest: no base source for `{}`", m.path))
                })?
            }
        } else {
            source_lookup(&m.path).ok_or_else(|| {
                Error::plain(format!("package manifest: no base source for `{}`", m.path))
            })?
        };
        let toks = layout::layout(lexer::lex(source)?)?;
        let headers = crate::parser::fixity_headers_with_root_opts(&toks, &m.name, false)
            .map_err(|e| Error::plain(format!("{}: {e}", m.path)))?;
        files.push((m.path.as_str(), headers));
    }
    let mut exported_fixities = crate::parser::export_fixity_headers(
        files.iter().flat_map(|(_, headers)| headers),
        &HashMap::new(),
    )?;
    let base = exported_fixities
        .get(facade_name)
        .cloned()
        .unwrap_or_default();
    let facade = files
        .get_mut(facade_at)
        .map(|entry| std::mem::take(&mut entry.1))
        .ok_or_else(|| {
            Error::plain(format!(
                "package manifest: prelude facade `{facade_name}` is missing from resolved modules"
            ))
        })?;
    let facade_parsed = crate::parser::resolve_fixity_headers(facade, &base, &exported_fixities)
        .map_err(|e| Error::plain(format!("{facade_path}: {e}")))?;
    let mut fixities = facade_parsed.fixities.clone();
    let mut early: Vec<crate::ast::Module> = Vec::new();
    let mut late: Vec<crate::ast::Module> = Vec::new();
    let mut tables = exported_fixities.clone();
    // The manifest's order decides everything. Every module listed
    // before the facade is an early home (checked before it, so the
    // facade's `export` items can read its surface); the facade itself
    // is parsed above, because ITS fixity table is the base table every
    // module parses against; every module after the facade is a late
    // home (checked after it, resolving old-surface names through it).
    for (i, (path, headers)) in files.into_iter().enumerate() {
        if i == facade_at {
            continue;
        }
        let out = if i < facade_at { &mut early } else { &mut late };
        let parsed = crate::parser::resolve_fixity_headers(headers, &base, &tables)
            .map_err(|e| Error::plain(format!("{path}: {e}")))?;
        fixities.extend(parsed.fixities);
        for (module, table) in parsed.exported_fixities {
            tables.insert(module.clone(), table.clone());
            exported_fixities.insert(module, table);
        }
        out.extend(parsed.modules);
    }
    // Check order: the facade's export targets first (the facade reads
    // their surfaces), the facade (the implicit base layer the late
    // homes resolve old-surface names through), then the late homes.
    let mut modules = early;
    modules.extend(
        facade_parsed
            .modules
            .into_iter()
            .filter(|m| m.name.text == facade_name),
    );
    modules.append(&mut late);
    Ok(PreludeSources {
        modules,
        fixities,
        exported_fixities,
        base,
    })
}

pub use crate::check::{StageInput, StageMode, StageReport, StagingCx};

/// Lex, lay out and parse one source file: any number of `module` blocks
/// (the staging slice supersedes the one-module-per-file rule). `base` is
/// the fixity table every module sees (the prelude); `tables` maps imported
/// module names to their tables.
/// Derive a default root module name from a source file path relative to
/// `source_root` (or from the filename stem when outside `source_root`).
pub(crate) fn derive_root_module_name(
    file_path: &Path,
    source_root: Option<&Path>,
    manifest_paths: Option<&HashMap<PathBuf, String>>,
) -> String {
    if let Some(map) = manifest_paths {
        if let Some(name) = map.get(file_path) {
            return name.clone();
        }
        if let Ok(canon) = std::fs::canonicalize(file_path) {
            if let Some(name) = map.get(&canon) {
                return name.clone();
            }
        }
    }
    let rel = source_root
        .and_then(|root| file_path.strip_prefix(root).ok())
        .filter(|r| !r.as_os_str().is_empty())
        .or_else(|| file_path.file_name().map(Path::new))
        .unwrap_or(file_path);
    let mut parts: Vec<String> = rel
        .components()
        .filter_map(|c| match c {
            std::path::Component::Normal(os) => Some(os.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();
    if let Some(last) = parts.last_mut() {
        if let Some(stripped) = last.strip_suffix(".cinch") {
            *last = stripped.trim_start_matches('.').to_string();
        } else {
            *last = last.trim_start_matches('.').to_string();
        }
        if last.is_empty() {
            *last = "main".to_string();
        }
    }
    let joined = parts.join("/");
    if joined.is_empty() || joined.starts_with('<') {
        "main".to_string()
    } else {
        joined
    }
}

fn default_root_from_file_str(file: &str) -> String {
    if file.is_empty() || file.starts_with('<') {
        return "main".to_string();
    }
    let p = Path::new(file);
    let stem = p
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("main")
        .trim_start_matches('.');
    if stem.is_empty() {
        "main".to_string()
    } else {
        stem.to_string()
    }
}

pub fn parse_source(
    src: &str,
    file: &str,
    base: &FixityTable,
    tables: &HashMap<String, FixityTable>,
) -> Result<ParsedModules> {
    let tokens = source_tokens(src, file)?;
    let root = default_root_from_file_str(file);
    parse_source_tokens_with_root(&tokens, file, &root, base, tables)
}

fn source_tokens(src: &str, file: &str) -> Result<Vec<lexer::Token>> {
    let expanded = crate::syntax_island::expand_source(src, file)?;
    let src = expanded.as_ref();
    let ctx = |e: Error| Error::plain(format!("{file}: {e}"));
    let tokens = lexer::lex(src).map_err(ctx)?;
    layout::layout(tokens).map_err(ctx)
}

fn parse_source_tokens_with_root(
    tokens: &[lexer::Token],
    file: &str,
    default_root: &str,
    base: &FixityTable,
    tables: &HashMap<String, FixityTable>,
) -> Result<ParsedModules> {
    parse_source_tokens_with_root_opts(tokens, file, default_root, true, base, tables)
}

fn parse_source_tokens_with_root_opts(
    tokens: &[lexer::Token],
    file: &str,
    default_root: &str,
    allow_multi_wrapper: bool,
    base: &FixityTable,
    tables: &HashMap<String, FixityTable>,
) -> Result<ParsedModules> {
    crate::parser::parse_modules_with_root_opts(
        tokens,
        default_root,
        allow_multi_wrapper,
        base,
        tables,
    )
    .map_err(|e| Error::plain(format!("{file}: {e}")))
}

/// The module a deriving clause for the class named `class` (its last
/// path segment) loads: the deriver the base declares for it, the module
/// `meta/derive/` and the class name in kebab case (`ToJSON` is
/// `meta/derive/to-json`). A class with no deriver in the base (a user's
/// own class, derived by the user's rule) loads nothing.
fn deriver_module(class: &str) -> Option<String> {
    let module = format!("meta/derive/{}", kebab_case(class));
    base_declares_module(&module).then_some(module)
}

/// Whether `module` is a deriver the base declares (`meta/derive/eq`).
/// It loads only for a deriving clause, written or generated, so its
/// scoped rules run wherever it is loaded.
pub(crate) fn is_base_deriver_module(module: &str) -> bool {
    module.starts_with("meta/derive/") && base_declares_module(module)
}

/// `HttpServer_v2` as `http-server-v2`: words split at every character
/// that is not an ASCII letter or digit and before an upper-case letter
/// that follows a lower-case letter or digit, lowered, joined by `-`
/// (`kebab-case` in `meta/compiler`).
fn kebab_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 4);
    let mut prev_lower_or_digit = false;
    for c in s.chars() {
        if !c.is_ascii_alphanumeric() {
            if !out.is_empty() && !out.ends_with('-') {
                out.push('-');
            }
            prev_lower_or_digit = false;
            continue;
        }
        if c.is_ascii_uppercase() && prev_lower_or_digit && !out.ends_with('-') {
            out.push('-');
        }
        prev_lower_or_digit = c.is_ascii_lowercase() || c.is_ascii_digit();
        out.push(c.to_ascii_lowercase());
    }
    if out.ends_with('-') {
        out.pop();
    }
    out
}

/// Whether the base library's manifest declares the module `name`. The
/// manifest is read once per base directory.
fn base_declares_module(name: &str) -> bool {
    static DECLARED: std::sync::Mutex<Option<(PathBuf, HashSet<String>)>> = std::sync::Mutex::new(None);
    let Some(dir) = stdlib_dir() else {
        return false;
    };
    let mut cache = DECLARED.lock().unwrap_or_else(|e| e.into_inner());
    if cache.as_ref().is_none_or(|(cached, _)| *cached != dir) {
        let names = std::fs::read_to_string(dir.join(crate::manifest::PACKAGE_MANIFEST))
            .ok()
            .and_then(|text| Package::parse(&text).ok())
            .map(|pkg| pkg.modules.into_iter().map(|m| m.name).collect())
            .unwrap_or_default();
        *cache = Some((dir, names));
    }
    cache.as_ref().is_some_and(|(_, names)| names.contains(name))
}

/// A source file's module headers and their imports, without full parsing.
pub struct ScannedFile {
    /// `(module name, imports)` in declaration order; an import is
    /// `(imported name, stage)`.
    pub modules: Vec<(String, Vec<(String, bool)>)>,
    /// Modules declared via nested `module <child>` inside an enclosing module:
    /// maps `full_name` -> `(enclosing_parent, relative_child_path)`.
    pub nested: HashMap<String, (String, String)>,
}

/// Scan a source's `module` and `import` declarations: the module graph
/// must be known before parsing (imports need their modules' fixities).
/// Conditions are read against the build host's target, which is what an
/// editor asking about this source alone sees.
pub fn scan_file(src: &str, file: &str) -> Result<ScannedFile> {
    scan_file_for(src, file, &crate::core::TargetProfile::native())
}

/// [`scan_file`] for one compile target: an import whose `when` condition
/// does not hold in the profile is not part of the graph, so it loads no
/// module, contributes no dependency and cannot affect the check order
/// (modules specification section 11). The condition is read here, before
/// parsing, because the file set to load is what the graph decides; the
/// parser reads the same clause into the import's abstract syntax, and the
/// checker prunes from that syntax so names and interfaces agree.
pub fn scan_file_for(
    src: &str,
    file: &str,
    profile: &crate::core::TargetProfile,
) -> Result<ScannedFile> {
    let tokens = source_tokens(src, file)?;
    let root = default_root_from_file_str(file);
    Ok(scan_source_tokens(&tokens, &root, profile))
}

pub fn scan_file_with_root(
    src: &str,
    file: &str,
    default_root: &str,
    profile: &crate::core::TargetProfile,
) -> Result<ScannedFile> {
    scan_file_with_root_opts(src, file, default_root, true, profile)
}

pub fn scan_file_with_root_opts(
    src: &str,
    file: &str,
    default_root: &str,
    allow_multi_wrapper: bool,
    profile: &crate::core::TargetProfile,
) -> Result<ScannedFile> {
    let tokens = source_tokens(src, file)?;
    Ok(scan_source_tokens_opts(
        &tokens,
        default_root,
        allow_multi_wrapper,
        profile,
    ))
}

/// Scan every import in a manifest-declared module regardless of `#[when(...)]`
/// target predicates, used to build the target-independent prelude closure.
fn scan_file_all_imports_with_root(
    src: &str,
    file: &str,
    default_root: &str,
) -> Result<ScannedFile> {
    let tokens = source_tokens(src, file)?;
    Ok(scan_source_tokens_inner(&tokens, default_root, false, None))
}

fn scan_source_tokens(
    tokens: &[lexer::Token],
    default_root: &str,
    profile: &crate::core::TargetProfile,
) -> ScannedFile {
    scan_source_tokens_opts(tokens, default_root, true, profile)
}

fn scan_source_tokens_opts(
    tokens: &[lexer::Token],
    default_root: &str,
    allow_multi_wrapper: bool,
    profile: &crate::core::TargetProfile,
) -> ScannedFile {
    scan_source_tokens_inner(tokens, default_root, allow_multi_wrapper, Some(profile))
}

fn scan_source_tokens_inner(
    tokens: &[lexer::Token],
    default_root: &str,
    allow_multi_wrapper: bool,
    profile: Option<&crate::core::TargetProfile>,
) -> ScannedFile {
    struct ScannedBlock {
        local_path: String,
        parent_block: Option<usize>,
        imports: Vec<(String, bool)>,
        /// The deriver and attribute modules its deriving clauses and
        /// attributes load.
        derive_imports: Vec<String>,
    }

    let path_at = |i: &mut usize| -> Option<String> {
        let mut segments = Vec::new();
        while let Some(t) = tokens.get(*i) {
            let seg = match &t.tok {
                lexer::Tok::ConId(s) => Some(s.clone()),
                lexer::Tok::VarId(s) if s != "_" => Some(s.clone()),
                _ if !segments.is_empty()
                    || matches!(tokens.get(*i + 1).map(|n| &n.tok), Some(lexer::Tok::QualSlash)) =>
                {
                    crate::parser::token_as_ident_segment(&t.tok)
                }
                _ => None,
            };
            if let Some(s) = seg {
                segments.push(s);
                *i += 1;
                if matches!(tokens.get(*i).map(|t| &t.tok), Some(lexer::Tok::QualSlash)) {
                    *i += 1;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        if segments.is_empty() {
            None
        } else {
            Some(segments.join("/"))
        }
    };

    let skip_parens = |i: &mut usize| {
        if matches!(tokens.get(*i).map(|t| &t.tok), Some(lexer::Tok::LParen)) {
            let mut depth = 0usize;
            while *i < tokens.len() {
                match tokens[*i].tok {
                    lexer::Tok::LParen => depth += 1,
                    lexer::Tok::RParen => {
                        depth = depth.saturating_sub(1);
                        *i += 1;
                        if depth == 0 {
                            break;
                        }
                        continue;
                    }
                    _ => {}
                }
                *i += 1;
            }
        }
    };

    let mut brace_depth = 0usize;
    let mut in_export: Option<usize> = None;
    let mut has_root_params = false;
    let mut has_top_level_non_module = false;
    let mut root_imports: Vec<(String, bool)> = Vec::new();
    let mut root_derive_imports: Vec<String> = Vec::new();
    let mut module_blocks: Vec<ScannedBlock> = Vec::new();
    let mut block_stack: Vec<(usize, usize)> = Vec::new();
    // The `#[when(...)]` conditions of the attributes immediately
    // preceding the declaration at the cursor. A false one means the
    // declaration is not part of this target's module, so an import it
    // wraps loads no module and contributes no dependency (modules
    // specification section 11; surface syntax v2 section 14 spells the
    // condition as an attribute).
    let has_query_fn_sig = tokens.windows(2).any(|w| {
        matches!(
            (&w[0].tok, &w[1].tok),
            (lexer::Tok::VarId(q), lexer::Tok::Colon) if q == "query"
        )
    });
    let mut pending_when: Option<bool> = None;
    let mut i = 0usize;

    while i < tokens.len() {
        let at_decl_boundary = i == 0
            || matches!(
                tokens[i - 1].tok,
                lexer::Tok::LBrace
                    | lexer::Tok::Semicolon
                    | lexer::Tok::Attr { .. }
                    | lexer::Tok::InnerAttr { .. }
            );
        match &tokens[i].tok {
            lexer::Tok::LBrace => {
                brace_depth += 1;
                i += 1;
            }
            lexer::Tok::RBrace => {
                brace_depth = brace_depth.saturating_sub(1);
                if in_export.is_some_and(|d| brace_depth < d) {
                    in_export = None;
                }
                while block_stack.last().is_some_and(|&(_, open_d)| brace_depth == open_d) {
                    block_stack.pop();
                }
                i += 1;
            }
            lexer::Tok::Export => {
                if at_decl_boundary && in_export.is_none() {
                    in_export = Some(brace_depth);
                }
                if brace_depth == 1 && block_stack.is_empty() {
                    has_top_level_non_module = true;
                }
                i += 1;
            }
            lexer::Tok::Module => {
                if in_export.is_some() {
                    i += 1;
                    let _ = path_at(&mut i);
                    continue;
                }
                if !at_decl_boundary {
                    i += 1;
                    continue;
                }
                i += 1;
                if brace_depth == 1
                    && block_stack.is_empty()
                    && matches!(tokens.get(i).map(|t| &t.tok), Some(lexer::Tok::LParen))
                {
                    has_root_params = true;
                    skip_parens(&mut i);
                    continue;
                }
                let open_depth = brace_depth;
                let Some(local_path) = path_at(&mut i) else {
                    continue;
                };
                skip_parens(&mut i);
                if matches!(tokens.get(i).map(|t| &t.tok), Some(lexer::Tok::Where)) {
                    i += 1;
                }
                let parent_block = block_stack.last().map(|&(idx, _)| idx);
                let block_idx = module_blocks.len();
                module_blocks.push(ScannedBlock {
                    local_path,
                    parent_block,
                    imports: Vec::new(),
                    derive_imports: Vec::new(),
                });
                if matches!(tokens.get(i).map(|t| &t.tok), Some(lexer::Tok::LBrace)) {
                    block_stack.push((block_idx, open_depth));
                    brace_depth += 1;
                    i += 1;
                }
            }
            lexer::Tok::VarId(s)
                if s == "use"
                    && at_decl_boundary
                    && matches!(tokens.get(i + 1).map(|t| &t.tok), Some(lexer::Tok::Meta)) =>
            {
                if brace_depth == 1 && block_stack.is_empty() {
                    has_top_level_non_module = true;
                }
                i += 2;
                let Some(name) = path_at(&mut i) else {
                    continue;
                };
                let target_imps = if let Some(&(block_idx, _)) = block_stack.last() {
                    &mut module_blocks[block_idx].imports
                } else {
                    &mut root_imports
                };
                if !target_imps.iter().any(|(n, _)| *n == name) {
                    target_imps.push((name, true));
                }
            }
            // Keep the lightweight dependency scan in sync with the
            // witness helpers added by the full parser.
            tok if (matches!(tok, lexer::Tok::Meta) || matches!(tok, lexer::Tok::VarId(s) if s == "throw"))
                && matches!(tokens.get(i + 1).map(|t| &t.tok), Some(lexer::Tok::At))
                && matches!(tokens.get(i + 2).map(|t| &t.tok), Some(lexer::Tok::LBrace))
                && (matches!(tokens.get(i + 3).map(|t| &t.tok), Some(lexer::Tok::ConId(_)))
                    || matches!(tokens.get(i + 4).map(|t| &t.tok), Some(lexer::Tok::QualSlash))) =>
            {
                let target = if let Some(&(block_idx, _)) = block_stack.last() {
                    &mut module_blocks[block_idx].derive_imports
                } else {
                    &mut root_derive_imports
                };
                for name in ["effect/throw", "data/trace", "data/option", "data/list"] {
                    if !target.iter().any(|m| m == name) {
                        target.push(name.to_owned());
                    }
                }
                i += 1;
            }
            tok if ((matches!(tok, lexer::Tok::Meta)
                && matches!(tokens.get(i + 1).map(|t| &t.tok), Some(lexer::Tok::VarId(w)) if w == "insert"))
                || (at_decl_boundary
                    && !has_query_fn_sig
                    && matches!(tok, lexer::Tok::VarId(q) if q == "query")
                    && matches!(tokens.get(i + 1).map(|t| &t.tok), Some(lexer::Tok::VarId(_))))) =>
            {
                if brace_depth == 1 && block_stack.is_empty() {
                    has_top_level_non_module = true;
                }
                if base_declares_module("data/query") {
                    let target = if let Some(&(block_idx, _)) = block_stack.last() {
                        &mut module_blocks[block_idx].derive_imports
                    } else {
                        &mut root_derive_imports
                    };
                    if !target.iter().any(|m| m == "data/query") {
                        target.push("data/query".to_owned());
                    }
                }
                i += 1;
            }
            lexer::Tok::Import => {
                if brace_depth == 1 && block_stack.is_empty() {
                    has_top_level_non_module = true;
                }
                let condition = pending_when.take().unwrap_or(true);
                i += 1;
                if !condition {
                    let _ = path_at(&mut i);
                    continue;
                }
                let Some(name) = path_at(&mut i) else {
                    continue;
                };
                let target_imps = if let Some(&(block_idx, _)) = block_stack.last() {
                    &mut module_blocks[block_idx].imports
                } else {
                    &mut root_imports
                };
                if !target_imps.iter().any(|(n, _)| *n == name) {
                    target_imps.push((name, false));
                }
            }
            // A deriving clause loads the deriver module the base declares
            // for its class (`meta/derive/to-json` for `ToJSON`), like the
            // module's own imports, so its rule runs.
            lexer::Tok::VarId(s) if s == "deriving" => {
                if brace_depth == 1 && block_stack.is_empty() {
                    has_top_level_non_module = true;
                }
                i += 1;
                let mut classes: Vec<String> = Vec::new();
                if matches!(tokens.get(i).map(|t| &t.tok), Some(lexer::Tok::LParen)) {
                    let mut depth = 0usize;
                    while let Some(t) = tokens.get(i) {
                        i += 1;
                        match &t.tok {
                            lexer::Tok::LParen => depth += 1,
                            lexer::Tok::RParen => {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            lexer::Tok::ConId(c)
                                if !matches!(tokens.get(i).map(|n| &n.tok), Some(lexer::Tok::QualSlash)) =>
                            {
                                classes.push(c.clone());
                            }
                            _ => {}
                        }
                    }
                } else if let Some(path) = path_at(&mut i) {
                    classes.push(path.rsplit('/').next().unwrap_or_default().to_string());
                }
                let target = if let Some(&(block_idx, _)) = block_stack.last() {
                    &mut module_blocks[block_idx].derive_imports
                } else {
                    &mut root_derive_imports
                };
                for module in classes.iter().filter_map(|c| deriver_module(c)) {
                    if !target.contains(&module) {
                        target.push(module);
                    }
                }
            }
            lexer::Tok::Attr { name, args } if name == "derive" => {
                let target = if let Some(&(block_idx, _)) = block_stack.last() {
                    &mut module_blocks[block_idx].derive_imports
                } else {
                    &mut root_derive_imports
                };
                let classes = args.as_deref().unwrap_or_default().split(|c: char| !c.is_alphanumeric());
                for module in classes.filter_map(deriver_module) {
                    if !target.contains(&module) {
                        target.push(module);
                    }
                }
                i += 1;
            }
            lexer::Tok::Semicolon => {
                if in_export.is_some_and(|d| brace_depth == d) {
                    in_export = None;
                }
                i += 1;
            }
            lexer::Tok::Attr { name, args } if name == "when" => {
                let holds = match profile {
                    Some(p) => args
                        .as_deref()
                        .map(|text| crate::core::when_clause_holds(text, p).unwrap_or(true))
                        .unwrap_or(false),
                    None => true,
                };
                pending_when = Some(pending_when.unwrap_or(true) && holds);
                i += 1;
            }
            // An attribute the base declares with `meta attr` (in the module
            // `meta/attr/` and its name) loads that module, like a deriving
            // clause loads its deriver, so the attribute's rules run.
            lexer::Tok::Attr { name, .. } | lexer::Tok::InnerAttr { name, .. } => {
                let module = format!("meta/attr/{name}");
                if base_declares_module(&module) {
                    let target = if let Some(&(block_idx, _)) = block_stack.last() {
                        &mut module_blocks[block_idx].derive_imports
                    } else {
                        &mut root_derive_imports
                    };
                    if !target.contains(&module) {
                        target.push(module);
                    }
                }
                i += 1;
            }
            lexer::Tok::Eof => {
                i += 1;
            }
            _ => {
                if brace_depth == 1 && block_stack.is_empty() {
                    has_top_level_non_module = true;
                }
                i += 1;
            }
        }
    }

    let is_multi_wrapper = allow_multi_wrapper
        && !has_root_params
        && !has_top_level_non_module
        && !module_blocks.is_empty();
    let mut modules: Vec<(String, Vec<(String, bool)>)> = Vec::new();
    let mut nested: HashMap<String, (String, String)> = HashMap::new();
    let mut full_names: Vec<String> = Vec::with_capacity(module_blocks.len());
    let mut local_rels: Vec<String> = Vec::with_capacity(module_blocks.len());
    let with_derived = |module: &str, mut imports: Vec<(String, bool)>, derived: Vec<String>| {
        for name in derived {
            if name != module && !imports.iter().any(|(n, _)| *n == name) {
                imports.push((name, false));
            }
        }
        imports
    };

    if is_multi_wrapper {
        for block in module_blocks {
            let (full, rel) = match block.parent_block {
                None => (block.local_path.clone(), block.local_path),
                Some(p) => {
                    let parent_full = &full_names[p];
                    let full = format!("{parent_full}/{}", block.local_path);
                    let rel = if local_rels[p].is_empty() {
                        block.local_path.clone()
                    } else {
                        format!("{}/{}", local_rels[p], block.local_path)
                    };
                    nested.insert(full.clone(), (parent_full.clone(), block.local_path));
                    (full, rel)
                }
            };
            full_names.push(full.clone());
            local_rels.push(rel);
            let imports = with_derived(&full, block.imports, block.derive_imports);
            modules.push((full, imports));
        }
    } else {
        if !default_root.is_empty() {
            modules.push((default_root.to_string(), with_derived(default_root, root_imports, root_derive_imports)));
        }
        for block in module_blocks {
            let (parent_full, rel) = match block.parent_block {
                None => (default_root.to_string(), block.local_path.clone()),
                Some(p) => {
                    let parent_full = full_names[p].clone();
                    let rel = format!("{}/{}", local_rels[p], block.local_path);
                    (parent_full, rel)
                }
            };
            let full = if parent_full.is_empty() {
                block.local_path.clone()
            } else {
                format!("{parent_full}/{}", block.local_path)
            };
            if !parent_full.is_empty() {
                nested.insert(full.clone(), (parent_full, rel.clone()));
            }
            full_names.push(full.clone());
            local_rels.push(rel);
            let imports = with_derived(&full, block.imports, block.derive_imports);
            modules.push((full, imports));
        }
    }

    ScannedFile { modules, nested }
}

/// The dependency modules a build checks against their packages' compiled
/// interfaces: each module's interface and the header module it describes.
#[derive(Default)]
struct ImportedPackages {
    /// Objects selected by an import rather than a command-line flag.
    discovered: Vec<PathBuf>,
    ifaces: HashMap<String, crate::interface::Iface>,
    headers: HashMap<String, crate::ast::Module>,
    // Link-only metadata in the archive, never a second copy of an
    // admitted module. Even an empty entry means the archive was read.
    companions: HashMap<PathBuf, Vec<crate::interface::Iface>>,
    templates: HashMap<PathBuf, Vec<crate::core::FnDef>>,
}

impl ImportedPackages {
    /// Admit the whole package at its first reachable module. A bad
    /// installation is an error even if its sources remain on disk.
    fn discover(
        &mut self,
        object: &Path,
        package: &ResolvedPackage,
        profile: &crate::core::TargetProfile,
    ) -> Result<HashMap<String, (Vec<String>, Option<String>)>> {
        let loaded = import_package_interfaces(&[object.to_owned()], profile)?;
        if loaded.headers.len() != package.modules.len()
            || !package.modules.iter().all(|m| loaded.headers.contains_key(&m.name))
        {
            return Err(Error::plain(format!(
                "{}: installed object does not provide the modules of {}; run `cinch pkg install`",
                object.display(), package.name
            )));
        }
        if let Some(name) = loaded.headers.keys().find(|n| self.headers.contains_key(*n)) {
            return Err(Error::plain(format!("multiple package objects provide module {name}")));
        }
        let imports = loaded.module_imports();
        self.discovered.push(object.to_owned());
        self.headers.extend(loaded.headers);
        self.ifaces.extend(loaded.ifaces);
        self.templates.extend(loaded.templates);
        self.companions.extend(loaded.companions);
        Ok(imports)
    }

    /// Each imported module's imports and enclosing module, as its
    /// interface records them, with the deriver and `meta attr` modules
    /// its deriving clauses and attributes load, as the source scan adds
    /// them (`deriver_module`), so their rules run for it.
    fn module_imports(&self) -> HashMap<String, (Vec<String>, Option<String>)> {
        self.headers
            .iter()
            .map(|(name, module)| {
                let mut imports: Vec<String> = module
                    .imports
                    .iter()
                    .map(|import| import.path.segments.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("/"))
                    .collect();
                let mut implicit = Vec::new();
                for decl in &module.decls {
                    implicit_rule_imports(decl, &mut implicit);
                }
                for derived in implicit {
                    if derived != *name && !imports.contains(&derived) {
                        imports.push(derived);
                    }
                }
                (name.clone(), (imports, module.parent_module.clone()))
            })
            .collect()
    }
}

/// The modules a declaration loads without an `import`, as the source scan
/// finds them: the deriver of each class its deriving clause or
/// `#[derive(..)]` names, and the `meta/attr/<name>` module of each
/// attribute the base declares.
#[crate::grows_stack]
fn implicit_rule_imports(decl: &crate::ast::Decl, out: &mut Vec<String>) {
    use crate::ast::Decl;
    fn class_name(path: &crate::ast::ConPath) -> String {
        let last = path.segments.last().map(|s| s.text.as_str()).unwrap_or_default();
        last.rsplit(['/', '.']).next().unwrap_or_default().to_string()
    }
    let mut push = |module: Option<String>| {
        if let Some(module) = module.filter(|m| !out.contains(m)) {
            out.push(module);
        }
    };
    match decl {
        Decl::Data(data) => data.deriving.iter().for_each(|item| push(deriver_module(&class_name(&item.class)))),
        Decl::Codata(codata) => codata.deriving.iter().for_each(|item| push(deriver_module(&class_name(&item.class)))),
        Decl::OpenData(open) => open.deriving.iter().for_each(|item| push(deriver_module(&class_name(&item.class)))),
        Decl::Attributed { attrs, inner } => {
            for attr in attrs {
                let name = attr.name();
                if name == "derive" {
                    for class in attr.args.as_deref().unwrap_or_default().split(|c: char| !c.is_alphanumeric()) {
                        push(deriver_module(class));
                    }
                }
                let module = format!("meta/attr/{name}");
                push(base_declares_module(&module).then_some(module));
            }
            implicit_rule_imports(inner, out);
        }
        Decl::Meta(crate::ast::MetaDecl::Insert { .. }) => {
            push(base_declares_module("data/query").then(|| "data/query".to_string()));
        }
        Decl::ValueSig { modifier: Some(m), .. } if m.text == "query" => {
            push(base_declares_module("data/query").then(|| "data/query".to_string()));
        }
        Decl::Equation { modifier, eq } => {
            if modifier.as_ref().is_some_and(|m| m.text == "query")
                || crate::rel_engine::equation_has_local_query(eq)
            {
                push(base_declares_module("data/query").then(|| "data/query".to_string()));
            }
        }
        _ => {}
    }
}

fn decode_imported_header(iface: &crate::interface::Iface) -> std::result::Result<Option<crate::ast::Module>, String> {
    let (Some(table), Some(provenance)) = (iface.exports.extra.get("native_module"), iface.provenance.as_ref()) else {
        return Ok(None);
    };
    let parent = match iface.exports.extra.get("parent_module") {
        Some(crate::interface::JsonValue::Str(parent)) => Some(parent.clone()),
        _ => None,
    };
    crate::native_wire::decode_module(table, provenance, parent).map(|header| Some(header.module))
}

/// Admit the package objects' interfaces for checking (design/
/// interface-checking.md section 4.2) and rebuild each module's headers.
/// A package this compiler did not build, one built for another target
/// profile, or a module whose contract the importer cannot validate in
/// full is refused: the build never falls back to the dependency's source.
fn import_package_interfaces(objects: &[PathBuf], profile: &crate::core::TargetProfile) -> Result<ImportedPackages> {
    let mut imported = ImportedPackages::default();
    let expected_profile = checking_profile(profile);
    for object in objects {
        let cpk = package_execution_path(object);
        let provided: HashSet<String> = package_object_modules(object)?.into_iter().collect();
        let refuse = |message: String| Error::plain(format!("{}: cannot check against this package: {message}", cpk.display()));
        let execution = read_package_execution(object)?;
        if execution.get("checking_profile").and_then(serde_json::Value::as_str) != Some(expected_profile.as_str()) {
            return Err(refuse(format!(
                "it was built for another target profile than this build's {} ({}); rebuild it for this target",
                profile.name, profile.triple
            )));
        }
        let (interfaces, abi) = crate::package_interfaces::read_interfaces_with_abi(&cpk)?;
        let table = crate::ifaceopt::from_verified_package(&cpk, &interfaces, abi.as_ref())?;
        imported.templates.insert(cpk.clone(), table.templates);
        let companions = imported.companions.entry(cpk.clone()).or_default();
        for (iface, _) in interfaces {
            if !provided.contains(&iface.module) {
                companions.push(iface);
                continue;
            }
            let compiler = env!("CARGO_PKG_VERSION");
            if iface.compiler != compiler {
                return Err(refuse(format!("module {} was built by cinch {}, and this is cinch {compiler}", iface.module, iface.compiler)));
            }
            // Every value's contract must carry its resolved scheme, or the
            // replayed header could not be validated against it. The values
            // without one are proofs (propositions as types), refinement-typed
            // signatures and numeric preconditions, named evidence and
            // value-indexed quantifiers: later slices of the importer.
            if let Some(value) = iface.exports.values.iter().find(|value| value.resolved.is_none()) {
                return Err(refuse(format!(
                    "{}.{} : {} has no resolved scheme in its interface, and checking against interfaces \
                     does not yet import proofs, refinements, named evidence or value-indexed types",
                    iface.module, value.name, value.scheme
                )));
            }
            let header = decode_imported_header(&iface).map_err(refuse)?.ok_or_else(|| {
                refuse(format!("module {} carries no declaration table", iface.module))
            })?;
            iface.admit_seals().map_err(refuse)?;
            imported.headers.insert(iface.module.clone(), header);
            if let Some(first) = imported.ifaces.insert(iface.module.clone(), iface) {
                return Err(refuse(format!("multiple package objects provide module {}", first.module)));
            }
        }
    }
    Ok(imported)
}

/// What a package's checked contracts depend on besides its sources and
/// the compiler: the target profile and the build profiles derived from
/// it, which select conditional declarations, `prim` bodies and the word
/// size. A package records it, and checking against the package's
/// interface requires the consumer's to be the same.
pub(crate) fn checking_profile(profile: &crate::core::TargetProfile) -> String {
    format!("target={profile:?}\nbuild={:?}", crate::core::BuildProfiles::of_target(profile))
}

/// The build's lowering scope. Linking package objects defaults to a
/// whole-program build, which unfolds and specializes their templates and
/// bodies; a narrower scope keeps the packages' exports opaque. Anything else
/// is module-scoped unless `--lowering-scope` says otherwise.
fn effective_lowering_scope(opts: &DriverOptions) -> Result<crate::interface::LoweringScope> {
    use crate::interface::LoweringScope;
    match opts.lowering_scope {
        None if !opts.package_objects.is_empty() => Ok(LoweringScope::Whole),
        None => Ok(LoweringScope::Module),
        Some(scope) => Ok(scope),
    }
}

/// The fixity table a module exports, as its interface records it.
fn exported_fixity_table(iface: &crate::interface::Iface) -> Result<FixityTable> {
    let mut table = FixityTable::default();
    for fixity in &iface.exports.fixities {
        let assoc = match fixity.assoc.as_str() {
            "left" => crate::ast::Assoc::Left,
            "right" => crate::ast::Assoc::Right,
            _ => crate::ast::Assoc::None,
        };
        let prec = u8::try_from(fixity.prec).map_err(|_| Error::plain(format!("{}: invalid precedence for {}", iface.module, fixity.op)))?;
        table.insert(&fixity.op, assoc, prec)?;
    }
    Ok(table)
}

/// The file each module's interface records as its provenance: the
/// package name and the module's manifest path, so an artifact never
/// carries a machine-local path. A module outside every manifest keeps the
/// path the driver discovered.
fn provenance_files(project: &Project) -> HashMap<String, String> {
    let mut files = project.display.clone();
    for (_, _, package) in &project.packages {
        for m in &package.modules {
            files.entry(m.name.clone()).or_insert_with(|| format!("{}/{}", package.name, m.path));
        }
    }
    files
}

/// A resolved multi-file project: modules in dependency order (imports
/// first), with each module's source file and imports.
struct Project {
    /// Module name to the file declaring it (a file may declare several).
    module_file: HashMap<String, PathBuf>,
    /// Source file path (`key`) to its derived default root module name.
    file_root: HashMap<String, String>,
    /// Whether a file allows standalone multi-module wrapper collapsing.
    file_allow_multi: HashMap<String, bool>,
    /// Every resolved package the project contains: the root project's
    /// own `package.toml` (or workspace `packages.toml`) and each vendored dependency, resolved for the
    /// target (design/base-as-a-package.md sections 4.1 to 4.4).
    packages: Vec<(PathBuf, Package, ResolvedPackage)>,
    /// Module to the package that declares it. A module outside every
    /// manifest has no owner, which keeps single-file projects working.
    owner: HashMap<String, String>,
    /// Per-package preludes: a module whose package names one sees that
    /// module injected instead of the default facade (section 3).
    module_preludes: HashMap<String, String>,
    /// File to source text.
    sources: HashMap<String, String>,
    /// Module to its import names.
    imports: HashMap<String, Vec<String>>,
    /// The entry file's modules, in declaration order.
    entry_modules: Vec<String>,
    /// Module names in dependency order.
    order: Vec<String>,
    /// Condensed intra-package module SCCs in dependency-first order.
    sccs: Vec<Vec<String>>,
    /// What each profile of the build resolves for this project
    /// (design/base-as-a-package.md, "Host and target are different
    /// questions"). The compilation uses the target's answer; the host's
    /// is the fact a compile-time reachability refusal quotes.
    availability: ModuleAvailability,
    /// Imports that resolve for the host and not for the target, with the
    /// module that wrote them. The load drops them from the target's
    /// module graph, so which refusal they deserve is decided once the
    /// build knows which modules are compile-time code.
    host_only: Vec<HostOnlyImport>,
    /// Dependency module to the file name diagnostics print for it
    /// (`<package>/<package-relative path>`).
    display: HashMap<String, String>,
}

/// An `import M` that names a module the host resolution contains and the
/// target's does not (design/base-as-a-package.md, "Host and target are
/// different questions"). It has no place in the target's module graph,
/// and the context that reached it decides what the refusal says: code that
/// runs during the build on the host, or code emitted for the target.
struct HostOnlyImport {
    /// The module that wrote the import.
    importer: String,
    /// The module it named.
    module: String,
    /// `import stage M`: compile-time visibility, wherever it is written.
    stage: bool,
}

/// Every `module X` declaration beside `dir`, for import resolution when
/// `X.cinch` does not exist (decision D42).
fn index_dir_modules(
    dir: &Path,
    loaded: &HashMap<String, String>,
    edits: Option<&BTreeMap<String, String>>,
    manifest_paths: &HashMap<PathBuf, String>,
    artifact_dirs: &HashSet<PathBuf>,
    artifact_files: &HashSet<PathBuf>,
    profile: &crate::core::TargetProfile,
) -> HashMap<String, Vec<PathBuf>> {
    let mut index: HashMap<String, Vec<PathBuf>> = HashMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        let entries = match std::fs::read_dir(&current) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let skip = matches!(
                    path.file_name().and_then(|n| n.to_str()),
                    Some(".git" | "target" | "build" | "node_modules")
                );
                if !skip && !artifact_dirs.contains(&path) {
                    stack.push(path);
                }
                continue;
            }
            if path.extension().and_then(|s| s.to_str()) != Some("cinch")
                || artifact_files.contains(&path)
                || loaded.contains_key(path.to_string_lossy().as_ref())
            {
                continue;
            }
            let Ok(src) = read_project_source(&path, edits) else {
                continue;
            };
            let default_root = derive_root_module_name(&path, Some(dir), Some(manifest_paths));
            let is_manifest = manifest_paths.contains_key(&path)
                || std::fs::canonicalize(&path).is_ok_and(|c| manifest_paths.contains_key(&c));
            let Ok(scanned) = scan_file_with_root_opts(
                &src,
                &path.display().to_string(),
                &default_root,
                !is_manifest,
                profile,
            ) else {
                continue;
            };
            for (m, _) in &scanned.modules {
                index.entry(m.clone()).or_default().push(path.clone());
            }
        }
    }
    index
}

/// One contribution to the final link, tagged with where it came from so
/// a report can name it (design/base-as-a-package.md section 4.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkEntry {
    /// The package that asked for it, or `project-local` for an override.
    pub origin: String,
    pub tier: LinkTier,
    /// The words this contribution adds, in order.
    pub words: Vec<String>,
}

/// Which tier of section 4.3 a contribution belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkTier {
    /// A semantic field: validated, ordered, and reported per package.
    Semantic,
    /// The escape hatch: recorded verbatim, refused without consent.
    Raw,
    /// Machine-local configuration: applied last, never locked.
    Local,
}

/// The final link's arguments, built from the resolved package closure
/// plus the root project's consent list and local overrides.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LinkPlan {
    pub entries: Vec<LinkEntry>,
    /// Whether any local override took part, which the build records so a
    /// reproducibility check can refuse the artifact.
    pub local: bool,
}

impl LinkPlan {
    /// Build the plan for a closure. Raw words are refused unless the
    /// root project consented to that package by name, and the words that
    /// change what the binary *is* are refused even then: a package that
    /// needs those needs a different mechanism.
    pub fn build(
        packages: &[(PathBuf, ResolvedPackage)],
        consent: &[String],
        local: &LinkSpec,
        lock_native: &std::collections::BTreeMap<String, Vec<String>>,
        facts: &TargetFacts,
    ) -> Result<LinkPlan> {
        let mut plan = LinkPlan::default();
        for (_, package) in packages {
            // A field that belongs to one platform's linker is a manifest
            // bug on another: `-framework` is ld64's and `-soname` is
            // GNU ld's, and silently dropping either would link without
            // what the package asked for.
            if !package.link.frameworks.is_empty() && facts.os != "darwin" {
                return Err(Error::plain(format!(
                    "{}: asks for the framework(s) {}, and frameworks belong to the Darwin \
                     linker; select that entry on `os: [\"darwin\"]`",
                    package.name,
                    package.link.frameworks.join(", ")
                )));
            }
            if package.link.soname.is_some() && facts.os != "linux" {
                return Err(Error::plain(format!(
                    "{}: asks for soname {}, which belongs to the GNU linker; select that \
                     entry on `os: [\"linux\"]`",
                    package.name,
                    package.link.soname.as_deref().unwrap_or("")
                )));
            }
            // A package that asked for a system library through
            // pkg-config gets its words from the lock, resolved once at
            // install time, so a build never re-reads the ambient system
            // (section 4.4). A missing record is a refusal, not a silent
            // link without the library.
            if !package.link.pkgconfig.is_empty() {
                match lock_native.get(&package.name) {
                    Some(words) => plan.entries.push(LinkEntry {
                        origin: package.name.clone(),
                        tier: LinkTier::Semantic,
                        words: words.clone(),
                    }),
                    None => {
                        return Err(Error::plain(format!(
                            "{} needs native libraries recorded in .cinchlock ({}), and this \
                             project has no record for it; run `cinch pkg install`",
                            package.name,
                            package
                                .link
                                .pkgconfig
                                .iter()
                                .map(|p| p.name.as_str())
                                .collect::<Vec<_>>()
                                .join(", ")
                        )))
                    }
                }
            }
            let mut semantic = package.link.words_for(LinkTier::Semantic, &facts.os);
            semantic.retain(|w| !w.is_empty());
            if !semantic.is_empty() {
                plan.entries.push(LinkEntry {
                    origin: package.name.clone(),
                    tier: LinkTier::Semantic,
                    words: semantic,
                });
            }
            if package.link.has_raw() {
                if let Some(bad) = package.link.forbidden_raw().first() {
                    return Err(Error::plain(format!(
                        "{}: raw link word `{bad}` is refused even with consent; \
                         it changes what the produced binary is, not how a library is found",
                        package.name
                    )));
                }
                if !consent.iter().any(|c| c == &package.name) {
                    return Err(Error::plain(format!(
                        "{}: the manifest asks for raw link words ({}); this project has not \
                         consented. Add raw_link = [\"{}\"] to the root package.toml, or pass \
                         --allow-raw-link {}",
                        package.name,
                        package.link.raw_ldflags.join(" "),
                        package.name,
                        package.name
                    )));
                }
                let mut words = package.link.words_for(LinkTier::Raw, &facts.os);
                words.retain(|w| !w.is_empty());
                if !words.is_empty() {
                    plan.entries.push(LinkEntry {
                        origin: package.name.clone(),
                        tier: LinkTier::Raw,
                        words,
                    });
                }
            }
        }
        let local_words = local.words_for(LinkTier::Local, &facts.os);
        if !local_words.is_empty() {
            plan.local = true;
            plan.entries.push(LinkEntry {
                origin: "project-local".to_string(),
                tier: LinkTier::Local,
                words: local_words,
            });
        }
        Ok(plan)
    }

    /// The words the linker receives, in dependency order.
    pub fn words(&self) -> Vec<String> {
        self.entries.iter().flat_map(|e| e.words.clone()).collect()
    }

    /// One line per contribution, for `--print-link-plan` and the build
    /// log: the origin, the tier, and the words.
    pub fn describe(&self) -> String {
        let mut out = String::new();
        if self.entries.is_empty() {
            out.push_str("link plan: no package asked for anything\n");
            return out;
        }
        for entry in &self.entries {
            let tier = match entry.tier {
                LinkTier::Semantic => "semantic",
                LinkTier::Raw => "raw",
                LinkTier::Local => "local",
            };
            out.push_str(&format!(
                "link plan: {:<12} {:<24} {}\n",
                tier,
                entry.origin,
                entry.words.join(" ")
            ));
        }
        out
    }

    /// The packages that contributed raw words, for the build record.
    pub fn raw_origins(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|e| e.tier == LinkTier::Raw)
            .map(|e| e.origin.clone())
            .collect()
    }
}

impl LinkSpec {
    /// The linker words this spec contributes at one tier. `Semantic`
    /// turns the fields into clang arguments; `Local` passes raw words
    /// through; `Raw` is the escape hatch, whose consent gate lives in
    /// [`LinkPlan::build`]. `os` is the compile target's operating
    /// system, because `-framework` and `-soname` belong to one linker
    /// each.
    pub fn words_for(&self, tier: LinkTier, os: &str) -> Vec<String> {
        let mut words: Vec<String> = Vec::new();
        match tier {
            LinkTier::Semantic => {
                for dir in &self.libdirs {
                    words.push(format!("-L{dir}"));
                }
                for path in &self.rpaths {
                    words.push(format!("-Wl,-rpath,{path}"));
                }
                if let Some(soname) = &self.soname {
                    if os == "linux" {
                        words.push(format!("-Wl,-soname,{soname}"));
                    }
                }
                for lib in self.libs.iter().chain(&self.system_libs).chain(&self.import_libs) {
                    words.push(format!("-l{lib}"));
                }
                if os == "darwin" {
                    for framework in &self.frameworks {
                        words.push("-framework".to_string());
                        words.push(framework.clone());
                    }
                }
                for lib in &self.whole_archive {
                    words.push("-Wl,-whole-archive".to_string());
                    words.push(format!("-l{lib}"));
                    words.push("-Wl,-no-whole-archive".to_string());
                }
            }
            LinkTier::Raw => {
                words.extend(self.raw_ldflags.iter().cloned());
            }
            LinkTier::Local => {
                for dir in &self.libdirs {
                    words.push(format!("-L{dir}"));
                }
                words.extend(self.raw_ldflags.iter().cloned());
            }
        }
        words
    }

    /// Raw words that are refused even under consent, because they change
    /// what the produced binary is rather than how a library is found.
    pub fn forbidden_raw(&self) -> Vec<String> {
        self.raw_ldflags
            .iter()
            .filter(|word| {
                let w = word.as_str();
                w.starts_with("-Wl,--script")
                    || w.starts_with("--script")
                    || w == "-nostdlib"
                    || w == "-nostartfiles"
                    || w.starts_with("-Wl,-e")
                    || w == "-Xlinker"
                    || w.starts_with('@')
            })
            .cloned()
            .collect()
    }
}

/// The native words each locked package recorded at install time
/// (`.cinchlock`'s `native.words`), so a build links exactly what the
/// install resolved instead of re-reading the ambient system.
fn lock_native_words(
    project_dir: &Path,
) -> std::collections::BTreeMap<String, Vec<String>> {
    let mut out = std::collections::BTreeMap::new();
    let text = match std::fs::read_to_string(project_dir.join(".cinchlock")) {
        Ok(text) => text,
        Err(_) => return out,
    };
    let Ok(lock) = serde_json::from_str::<serde_json::Value>(&text) else {
        return out;
    };
    let Some(rows) = lock.get("packages").and_then(|p| p.as_array()) else {
        return out;
    };
    for row in rows {
        let Some(name) = row.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        let Some(words) = row
            .get("native")
            .and_then(|n| n.get("words"))
            .and_then(|w| w.as_array())
        else {
            continue;
        };
        out.insert(
            name.to_string(),
            words
                .iter()
                .filter_map(|w| w.as_str().map(str::to_string))
                .collect(),
        );
    }
    out
}

struct DiscoveredManifest {
    package_dir: PathBuf,
    manifest_path: PathBuf,
    text: String,
    is_vendor: bool,
}

fn scan_vendor_manifests(vendor: &Path, out: &mut Vec<DiscoveredManifest>) -> Result<()> {
    if !vendor.is_dir() {
        return Ok(());
    }
    let mut stack = vec![vendor.to_path_buf()];
    while let Some(current) = stack.pop() {
        let entries = match std::fs::read_dir(&current) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.file_name().and_then(|n| n.to_str())
                == Some(crate::manifest::PACKAGE_MANIFEST)
            {
                let text = std::fs::read_to_string(&path)
                    .map_err(|e| Error::plain(format!("{}: {e}", path.display())))?;
                let package_dir = path
                    .parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| current.clone());
                out.push(DiscoveredManifest {
                    package_dir,
                    manifest_path: path,
                    text,
                    is_vendor: true,
                });
            }
        }
    }
    Ok(())
}

fn same_dir(left: &Path, right: &Path) -> bool {
    match (std::fs::canonicalize(left), std::fs::canonicalize(right)) {
        (Ok(a), Ok(b)) => a == b,
        _ => left == right,
    }
}

/// Every package manifest a project contains: the project's own
/// `package.toml` (or workspace `packages.toml` members and inline packages),
/// then each vendored dependency's `package.toml`. A manifest that sits
/// under `vendor/` is a dependency; anything else is the project or workspace.
fn discover_manifests(dir: &Path) -> Result<Vec<DiscoveredManifest>> {
    let mut non_vendor: Vec<DiscoveredManifest> = Vec::new();
    let mut vendor_found: Vec<DiscoveredManifest> = Vec::new();
    let mut seen_non_vendor: Vec<PathBuf> = Vec::new();

    let root = dir.join(crate::manifest::PACKAGE_MANIFEST);
    if root.is_file() {
        let text = std::fs::read_to_string(&root)
            .map_err(|e| Error::plain(format!("{}: {e}", root.display())))?;
        non_vendor.push(DiscoveredManifest {
            package_dir: dir.to_path_buf(),
            manifest_path: root,
            text,
            is_vendor: false,
        });
        seen_non_vendor.push(dir.to_path_buf());
    }

    let ws_path = dir.join(crate::manifest::WORKSPACE_MANIFEST);
    if ws_path.is_file() {
        let ws_text = std::fs::read_to_string(&ws_path)
            .map_err(|e| Error::plain(format!("{}: {e}", ws_path.display())))?;
        let ws = crate::manifest::WorkspaceManifest::parse(&ws_text)
            .map_err(|e| Error::plain(format!("{}: {e}", ws_path.display())))?;
        for member_dir in ws.expand_members(dir)? {
            let member_manifest = member_dir.join(crate::manifest::PACKAGE_MANIFEST);
            if member_manifest.is_file()
                && !seen_non_vendor.iter().any(|prev| same_dir(prev, &member_dir))
            {
                let text = std::fs::read_to_string(&member_manifest)
                    .map_err(|e| Error::plain(format!("{}: {e}", member_manifest.display())))?;
                non_vendor.push(DiscoveredManifest {
                    package_dir: member_dir.clone(),
                    manifest_path: member_manifest,
                    text,
                    is_vendor: false,
                });
                seen_non_vendor.push(member_dir.clone());
            }
            scan_vendor_manifests(&member_dir.join("vendor"), &mut vendor_found)?;
        }
        for (rel_dir, inline_json) in &ws.inline_packages {
            let pkg_dir = if rel_dir == Path::new(".") {
                dir.to_path_buf()
            } else {
                dir.join(rel_dir)
            };
            let toml_text = crate::manifest::manifest_to_toml(inline_json)
                .map_err(|e| Error::plain(format!("{}: {e}", ws_path.display())))?;
            non_vendor.push(DiscoveredManifest {
                package_dir: pkg_dir,
                manifest_path: ws_path.clone(),
                text: toml_text,
                is_vendor: false,
            });
        }
    }

    scan_vendor_manifests(&dir.join("vendor"), &mut vendor_found)?;

    non_vendor.sort_by(|a, b| a.package_dir.cmp(&b.package_dir));
    vendor_found.sort_by(|a, b| a.package_dir.cmp(&b.package_dir));
    non_vendor.extend(vendor_found);
    Ok(non_vendor)
}

/// Every manifest a project contains, parsed once. Both profiles of the
/// build resolve these, and a refusal reads the declarations they carry,
/// so the discovery and the parse happen here rather than per profile.
/// Also returns the directories of the dependency manifests: the project's
/// dependencies, as opposed to its own packages.
///
/// A `[dependencies]` entry with a path source names a package wherever it
/// lives, so the loader follows it from the manifest that declares it, the
/// way the source path does (`design/package-management.md`, "Sources"),
/// instead of requiring the package to be vendored under the project. A
/// followed package is a dependency of the whole project, so it joins the
/// vendored set: its modules are dependency modules, and its sources are
/// checked the way a vendored dependency's are.
fn project_manifests(dir: &Path) -> Result<(Vec<(PathBuf, Package)>, HashSet<PathBuf>)> {
    let mut out: Vec<(PathBuf, Package)> = Vec::new();
    let mut vendored: HashSet<PathBuf> = HashSet::new();
    let mut local_names: HashSet<String> = HashSet::new();
    // Every package name the project already has, from its own manifests or
    // an installed `vendor/` copy: a path dependency that names one of these
    // is the copy already loaded, not a second one. Names reached by path
    // are kept apart (`followed`) so that a second path for the same name is
    // compared with the first instead of being taken for the installed copy.
    let mut names: HashSet<String> = HashSet::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut pending: Vec<PathDependency> = Vec::new();
    for entry in discover_manifests(dir)? {
        let canonical = std::fs::canonicalize(&entry.package_dir)
            .unwrap_or_else(|_| entry.package_dir.clone());
        if !seen.insert(canonical) {
            continue;
        }
        let pkg = Package::parse(&entry.text).map_err(|e| {
            Error::plain(format!("{}: {e}", entry.manifest_path.display()))
        })?;
        if entry.is_vendor {
            if local_names.contains(&pkg.name) {
                continue;
            }
            vendored.insert(entry.package_dir.clone());
        } else {
            local_names.insert(pkg.name.clone());
        }
        names.insert(pkg.name.clone());
        // The project's own manifests are the ones a build resolves from:
        // their path dependencies must exist. A vendored manifest's paths
        // describe the project it was installed from, so it contributes no
        // directory of its own; the packages it names are reached from the
        // project's manifests.
        if !entry.is_vendor {
            queue_path_dependencies(&entry, &pkg, true, &mut pending)?;
        }
        out.push((entry.package_dir, pkg));
    }
    // Then the packages those manifests reach by path, in directory order,
    // so discovery does not depend on the order the declarations appear in.
    let mut dependencies: Vec<(PathBuf, Package)> = Vec::new();
    let mut pending = pending;
    // The directory each followed name resolved to: one version per package
    // name, as `pkg::LocalPlanner` enforces, so two paths that disagree are
    // refused instead of the first one silently winning.
    let mut followed: HashMap<String, PathBuf> = HashMap::new();
    while let Some(dependency) = pending.pop() {
        let declared = &dependency.declared;
        let canonical = std::fs::canonicalize(&dependency.dir)
            .unwrap_or_else(|_| dependency.dir.clone());
        // The same name reached twice by path: one directory is one package,
        // two are two contents for one name, which `pkg::LocalPlanner`
        // refuses and so does this.
        if let Some(previous) = followed.get(declared) {
            if *previous == canonical {
                continue;
            }
            return Err(Error::plain(format!(
                "one version per package name: {declared} resolves to two different directories ({} and {}); keep one release of a package name in a closure",
                previous.display(),
                canonical.display()
            )));
        }
        // An installed copy of the same package is already loaded: its
        // manifest is the one `cinch pkg install` wrote, and the origin
        // path it was installed from may not exist here any more. The name
        // decides, before the path is touched.
        if names.contains(declared) {
            continue;
        }
        let manifest_path = dependency.dir.join(crate::manifest::PACKAGE_MANIFEST);
        if !manifest_path.is_file() {
            if dependency.strict {
                return Err(Error::plain(format!(
                    "{}: package {} declares path dependency `{}`, and {} has no {}",
                    dependency.declared_by.0.display(),
                    dependency.declared_by.1,
                    dependency.path.display(),
                    dependency.dir.display(),
                    crate::manifest::PACKAGE_MANIFEST
                )));
            }
            continue;
        }
        if !seen.insert(canonical.clone()) {
            continue;
        }
        let text = std::fs::read_to_string(&manifest_path)
            .map_err(|e| Error::plain(format!("{}: {e}", manifest_path.display())))?;
        let pkg = Package::parse(&text).map_err(|e| {
            Error::plain(format!("{}: {e}", manifest_path.display()))
        })?;
        // The package found at the path must be the one the entry names,
        // which is the check the source resolver makes too
        // (`pkg::Planner::check_dependency`).
        if &pkg.name != declared {
            return Err(Error::plain(format!(
                "{}: declares a dependency on {declared}, but {} provides package {}",
                manifest_path.display(),
                dependency.dir.display(),
                pkg.name
            )));
        }
        let entry = DiscoveredManifest {
            package_dir: dependency.dir,
            manifest_path,
            text,
            is_vendor: true,
        };
        queue_path_dependencies(&entry, &pkg, false, &mut pending)?;
        followed.insert(pkg.name.clone(), canonical);
        vendored.insert(entry.package_dir.clone());
        dependencies.push((entry.package_dir, pkg));
    }
    dependencies.sort_by(|a, b| a.0.cmp(&b.0));
    out.extend(dependencies);
    Ok((out, vendored))
}

/// A `[dependencies]` path entry the loader has yet to resolve: the name it
/// declares, the directory the declaring manifest points at, the path as
/// written (for a diagnostic), whether the declaring manifest is one of the
/// project's own, and the manifest that declared it.
struct PathDependency {
    declared: String,
    dir: PathBuf,
    path: PathBuf,
    strict: bool,
    declared_by: (PathBuf, String),
}

/// Queue the package directories `pkg` names as path dependencies, resolved
/// from the manifest that declares them. With `strict` a declared path that
/// is not a package is an error; otherwise a dependency this project already
/// has another way is simply not followed from here.
fn queue_path_dependencies(
    entry: &DiscoveredManifest,
    pkg: &Package,
    strict: bool,
    pending: &mut Vec<PathDependency>,
) -> Result<()> {
    for (declared, path) in &pkg.path_dependencies {
        let dir = crate::pkg::resolve_dependency_dir(
            &entry.package_dir,
            &path.to_string_lossy(),
        );
        pending.push(PathDependency {
            declared: declared.clone(),
            dir,
            path: path.clone(),
            strict,
            declared_by: (entry.manifest_path.clone(), pkg.name.clone()),
        });
    }
    Ok(())
}

/// Resolve every package in a project for one profile, and refuse two
/// packages that claim one module name (the duplicate-module rule the
/// registry also enforces).
fn resolve_project_packages(
    manifests: &[(PathBuf, Package)],
    facts: &TargetFacts,
) -> Result<Vec<(PathBuf, Package, ResolvedPackage)>> {
    let mut resolved: Vec<(PathBuf, Package, ResolvedPackage)> = Vec::new();
    for (package_dir, pkg) in manifests {
        let package = pkg.resolve(facts).map_err(|e| {
            Error::plain(format!(
                "{}: {e}",
                package_dir.join(crate::manifest::PACKAGE_MANIFEST).display()
            ))
        })?;
        for m in &package.modules {
            if let Some((other_dir, _, other)) = resolved
                .iter()
                .find(|(_, _, r)| r.owns(&m.name))
            {
                return Err(Error::plain(format!(
                    "module {} is declared by both package {} ({}) and package {} ({})",
                    m.name,
                    other.name,
                    other_dir.display(),
                    package.name,
                    package_dir.display()
                )));
            }
        }
        resolved.push((package_dir.clone(), pkg.clone(), package));
    }
    Ok(resolved)
}

/// The facts the host side of a build resolves against: the machine's own
/// os, arch and libc. The compiler cannot ask a host for its platform
/// version, so a manifest condition on `os_version` uses the target's
/// stated version when the host states none, and the artifact manifest
/// records that substitution, because a module selected only by that
/// version is then a fact about the target rather than about the host.
fn host_facts(build: &crate::core::BuildProfiles) -> (TargetFacts, bool) {
    let mut facts = TargetFacts::of(&build.host);
    let mut borrowed = false;
    if facts.os_version.is_none() {
        if let Some(version) = &build.target.os_version {
            facts.os_version = Some(version.clone());
            borrowed = true;
        }
    }
    (facts, borrowed)
}

/// Load the entry file and every module it imports, transitively. A source
/// file may declare any number of modules (the staging slice supersedes the
/// one-module-per-file rule); `import X` resolves to a module of an already
/// loaded file, then to `X.cinch`, then to a unique `module X` beside the
/// entry (decision D42).
fn load_project(entry_path: &Path) -> Result<Project> {
    load_project_for(entry_path, &crate::core::BuildProfiles::native(), None, None, false)
}

fn read_project_source(
    path: &Path,
    edits: Option<&BTreeMap<String, String>>,
) -> std::io::Result<String> {
    match edits.and_then(|sources| sources.get(path.to_string_lossy().as_ref())) {
        Some(text) => Ok(text.clone()),
        None => std::fs::read_to_string(path),
    }
}

/// [`load_project`] for one build: the target's profile decides which
/// modules the artifact compiles (a package's `select` conditions and
/// every import's `when` clause resolve against it), and the host's
/// profile decides which modules the build *could* compile, so a module
/// available for one profile and not the other is a fact the build knows
/// rather than a failure the resolver invents (design/base-as-a-package.md,
/// "Host and target are different questions"; modules specification
/// section 11).
fn load_project_for(
    entry_path: &Path,
    build: &crate::core::BuildProfiles,
    parse_tokens: Option<&mut HashMap<String, Vec<lexer::Token>>>,
    edits: Option<&BTreeMap<String, String>>,
    no_stdlib_discovery: bool,
) -> Result<Project> {
    load_project_importing(entry_path, build, parse_tokens, edits, no_stdlib_discovery, None, &[])
}

/// In interface mode the manifest identifies installed modules. Only
/// packages reached from the entry join the build and its cache keys.
/// `building` names the modules being produced by a package install.
fn load_project_importing(
    entry_path: &Path,
    build: &crate::core::BuildProfiles,
    mut parse_tokens: Option<&mut HashMap<String, Vec<lexer::Token>>>,
    edits: Option<&BTreeMap<String, String>>,
    no_stdlib_discovery: bool,
    mut artifacts: Option<&mut ImportedPackages>,
    building: &[String],
) -> Result<Project> {
    // Emitted code and its modules are the target: the compilation this
    // project describes is the target's.
    let profile = crate::core::condition_context(build, crate::core::BuildContext::Emitted);
    let target_facts = TargetFacts::of(profile);
    let entry_dir = entry_path
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_default();
    let dir = crate::manifest::find_project_root(&entry_dir)
        .unwrap_or_else(|| entry_dir.clone());
    let manifest_root = crate::manifest::find_enclosing_workspace(&dir)
        .unwrap_or_else(|| dir.clone());
    let mut sources: HashMap<String, String> = HashMap::new();
    let mut module_file: HashMap<String, PathBuf> = HashMap::new();
    let mut file_root: HashMap<String, String> = HashMap::new();
    let mut file_allow_multi: HashMap<String, bool> = HashMap::new();
    let mut parent_of_all: HashMap<String, String> = HashMap::new();
    let mut nested_ancestor_targets: HashSet<PathBuf> = HashSet::new();
    let mut imports: HashMap<String, Vec<String>> = HashMap::new();
    let mut entry_modules: Vec<String> = Vec::new();
    let mut host_only: Vec<HostOnlyImport> = Vec::new();
    let mut queue: Vec<PathBuf> = vec![entry_path.to_path_buf()];
    let mut dir_index = None;
    let prelude_names: HashSet<_> = prelude_module_names().into_iter().collect();
    let stdlib_modules = if no_stdlib_discovery {
        HashMap::new()
    } else {
        stdlib_module_map(&target_facts)?
    };
    let (manifests, vendored_dirs) = project_manifests(&manifest_root)?;
    let packages = resolve_project_packages(&manifests, &target_facts)?;
    let (host, host_os_version_from_target) = host_facts(build);
    let (host_packages, host_unresolved) = match resolve_project_packages(&manifests, &host) {
        Ok(packages) => (packages, None),
        Err(e) => (Vec::new(), Some(e.to_string())),
    };
    let mut availability = ModuleAvailability::from_resolutions(&host_packages, &packages, &manifests);
    availability.host_unresolved = host_unresolved;
    availability.host_os_version_from_target = host_os_version_from_target;
    let mut owner: HashMap<String, String> = HashMap::new();
    let mut exposed: HashMap<String, bool> = HashMap::new();
    let mut module_preludes: HashMap<String, String> = HashMap::new();
    let mut manifest_paths: HashMap<PathBuf, String> = HashMap::new();
    let mut manifest_mod_paths: HashMap<String, PathBuf> = HashMap::new();
    for (m_name, stdlib_path) in &stdlib_modules {
        manifest_paths.insert(stdlib_path.clone(), m_name.clone());
        if let Ok(canon) = std::fs::canonicalize(stdlib_path) {
            manifest_paths.insert(canon, m_name.clone());
        }
    }
    for (package_dir, _declared, package) in &packages {
        for m in &package.modules {
            let mod_path = package_dir.join(&m.path);
            manifest_paths.insert(mod_path.clone(), m.name.clone());
            if let Ok(canon) = std::fs::canonicalize(&mod_path) {
                manifest_paths.insert(canon, m.name.clone());
            }
            manifest_mod_paths.entry(m.name.clone()).or_insert(mod_path);
            owner.insert(m.name.clone(), package.name.clone());
            exposed.insert(m.name.clone(), m.exposed);
        }
        if matches!(package.prelude, PreludeSpec::None) {
            for m in &package.modules {
                module_preludes.insert(m.name.clone(), String::new());
            }
        }
        if let PreludeSpec::Module(prelude) = &package.prelude {
            let declared_here = package.modules.iter().any(|m| &m.name == prelude);
            if !declared_here {
                let elsewhere = packages
                    .iter()
                    .any(|(_, _, other)| other.owns(prelude));
                if !elsewhere {
                    return Err(Error::plain(format!(
                        "{}: the manifest names prelude `{prelude}`, and no package in this \
                         project declares that module",
                        package.name
                    )));
                }
            }
            for m in &package.modules {
                module_preludes.insert(m.name.clone(), prelude.clone());
            }
            if let Some(m) = package.modules.iter().find(|m| &m.name == prelude) {
                let path = package_dir.join(&m.path);
                if path.exists() {
                    queue.push(path);
                }
            }
        }
    }
    // How a diagnostic names a dependency module's file:
    // `<package>/<package-relative path>`, whichever directory the package
    // was installed in, so a check from source and a check from the
    // package's interface print the same location.
    let mut display: HashMap<String, String> = HashMap::new();
    for (package_dir, _, package) in &packages {
        if vendored_dirs.contains(package_dir) {
            for m in &package.modules {
                display.insert(m.name.clone(), format!("{}/{}", package.name, m.path));
            }
        }
    }
    if !stdlib_modules.is_empty() {
        if let Some((dir, stdlib)) = stdlib_package()? {
            for (name, path) in &stdlib_modules {
                if let Ok(relative) = path.strip_prefix(&dir) {
                    display
                        .entry(name.clone())
                        .or_insert_with(|| format!("{}/{}", stdlib.name, relative.display()));
                }
            }
        }
    }
    let mut imported = artifacts.as_deref().map(ImportedPackages::module_imports).unwrap_or_default();
    let mut installed = HashMap::new();
    let mut artifact_dirs = HashSet::new();
    let mut artifact_files = HashSet::new();
    if artifacts.is_some() {
        // A loose object can also supply a sibling module outside a manifest.
        for (name, (_, parent)) in &imported {
            if parent.is_some() { continue; }
            let file = manifest_mod_paths.entry(name.clone()).or_insert_with(|| dir.join(format!("{name}.cinch")));
            if file == entry_path {
                return Err(Error::plain(format!("package object also provides entry module {name}")));
            }
            manifest_paths.insert(file.clone(), name.clone());
            artifact_files.insert(file.clone());
        }
        let mut locks = HashMap::new();
        for (package_dir, _, package) in &packages {
            if !vendored_dirs.contains(package_dir) { continue; }
            let provided = package.modules.iter().filter(|m| imported.contains_key(&m.name)).count();
            if provided != 0 {
                if provided != package.modules.len() {
                    return Err(Error::plain(format!("package objects provide only part of {}", package.name)));
                }
                artifact_dirs.insert(package_dir.clone());
                continue;
            }
            if package.modules.iter().all(|m| building.contains(&m.name)) { continue; }
            let Some(root) = package_dir.ancestors().find(|dir| dir.ends_with("vendor")).and_then(Path::parent) else {
                continue;
            };
            if !locks.contains_key(root) {
                locks.insert(root, crate::pkg::read_lock(root)?);
            }
            let mut object = package_dir.join("package.o");
            if let Some(row) = locks[root].get(&package.name) {
                let matches = |field: &str, expected: &Path| row.get(field)
                    .and_then(serde_json::Value::as_str).is_some_and(|rel| root.join(rel) == expected);
                if row.get("version").and_then(serde_json::Value::as_str) != Some(package.version.as_str())
                    || !matches("source_dir", package_dir) || !matches("object", &object)
                {
                    return Err(Error::plain(format!("{}: installed package disagrees with .cinchlock", package.name)));
                }
            } else if !object.is_file() && !package_execution_path(&object).is_file() {
                // Editable source dependencies have no installed artifact.
                continue;
            } else if !object.is_file() {
                if let Ok(abi) = crate::package_interfaces::read_abi(&package_execution_path(&object)) {
                    if let Some(file_name) = abi.as_object().ok()
                        .and_then(|map| map.get("object"))
                        .and_then(|val| val.as_str().ok())
                    {
                        if Path::new(file_name).file_name().and_then(|s| s.to_str()) == Some(file_name) {
                            let candidate = package_dir.join(file_name);
                            if candidate.is_file() {
                                object = candidate;
                            }
                        }
                    }
                }
            }
            artifact_dirs.insert(package_dir.clone());
            for m in &package.modules {
                installed.insert(m.name.as_str(), (package, object.clone()));
            }
        }
    }
    let source_exists = |p: &Path| -> bool {
        p.exists() || edits.is_some_and(|e| e.contains_key(p.to_string_lossy().as_ref()))
    };
    let mut loaded: HashSet<String> = HashSet::new();
    while let Some(path) = queue.pop() {
        let key = path.display().to_string();
        if !loaded.insert(key.clone()) {
            continue;
        }
        if let Some(name) = manifest_paths.get(&path) {
            if let Some((package, object)) = installed.get(name.as_str()) {
                if !imported.contains_key(name) {
                    let importer = artifacts.as_deref_mut().expect("installed packages require interface checking");
                    imported.extend(importer.discover(object, package, profile)?);
                }
            }
        }
        let imported_module = manifest_paths.get(&path).filter(|m| imported.contains_key(*m)).cloned();
        let (scanned, src, tokens, default_root) = if let Some(name) = imported_module {
            // The file's root module and the modules nested in it, in
            // declaration order, each with its interface's imports.
            let mut modules = Vec::new();
            let mut nested = HashMap::new();
            let mut stack = vec![name.clone()];
            while let Some(module) = stack.pop() {
                let (imports, _) = &imported[&module];
                modules.push((module.clone(), imports.iter().map(|m| (m.clone(), false)).collect()));
                let mut children: Vec<&String> = imported
                    .iter()
                    .filter(|(_, (_, parent))| parent.as_deref() == Some(module.as_str()))
                    .map(|(child, _)| child)
                    .collect();
                children.sort();
                for child in children.into_iter().rev() {
                    let relative = child.strip_prefix(&format!("{module}/")).unwrap_or(child).to_string();
                    nested.insert(child.clone(), (module.clone(), relative));
                    stack.push(child.clone());
                }
            }
            (ScannedFile { modules, nested }, None, None, name)
        } else {
            let src = read_project_source(&path, edits)
                .map_err(|e| Error::plain(format!("{}: {e}", path.display())))?;
            let tokens = source_tokens(&src, &key)?;
            let default_root = derive_root_module_name(&path, Some(&dir), Some(&manifest_paths));
            let is_manifest = manifest_paths.contains_key(&path)
                || std::fs::canonicalize(&path).is_ok_and(|c| manifest_paths.contains_key(&c));
            let allow_multi_wrapper = !is_manifest && !nested_ancestor_targets.contains(&path);
            let scanned = scan_source_tokens_opts(&tokens, &default_root, allow_multi_wrapper, profile);
            file_root.insert(key.clone(), default_root.clone());
            file_allow_multi.insert(key.clone(), allow_multi_wrapper);
            (scanned, Some(src), Some(tokens), default_root)
        };
        if scanned.modules.is_empty() {
            return Err(Error::plain(format!("{key}: no `module` declaration")));
        }
        // Sibling collision checks for nested modules (`parent.cinch` defining
        // `module child` when `parent/child.cinch` exists, and vice versa).
        for (nested_full, (_parent_full, local_rel)) in &scanned.nested {
            let sibling_at_root = dir.join(format!("{nested_full}.cinch"));
            let sibling_beside = path.with_extension("").join(format!("{local_rel}.cinch"));
            for sibling in [&sibling_at_root, &sibling_beside] {
                if source_exists(sibling) && sibling != &path {
                    return Err(Error::plain(format!(
                        "module `{nested_full}` is defined both as a nested module in {} and as a sibling file at {}",
                        path.display(),
                        sibling.display()
                    )));
                }
            }
        }
        for (idx, _) in default_root.match_indices('/').filter(|_| src.is_some()) {
            let parent_prefix = &default_root[..idx];
            let child_leaf = &default_root[idx + 1..];
            let parent_file = dir.join(format!("{parent_prefix}.cinch"));
            if !artifact_files.contains(&parent_file) && source_exists(&parent_file) && parent_file != path {
                if let Ok(parent_src) = read_project_source(&parent_file, edits) {
                    let parent_root = derive_root_module_name(&parent_file, Some(&dir), Some(&manifest_paths));
                    if let Ok(parent_scan) = scan_file_with_root_opts(
                        &parent_src,
                        &parent_file.display().to_string(),
                        &parent_root,
                        false,
                        profile,
                    ) {
                        if parent_scan.nested.contains_key(&default_root) {
                            return Err(Error::plain(format!(
                                "module `{default_root}` is defined both as a nested module `{child_leaf}` in {} and as a sibling file at {}",
                                parent_file.display(),
                                path.display()
                            )));
                        }
                    }
                }
            }
        }
        if path == entry_path {
            entry_modules = scanned.modules.iter().map(|(m, _)| m.clone()).collect();
        }
        let mut parent_of_in_file: HashMap<String, String> = HashMap::new();
        for (full, (parent_full, _)) in &scanned.nested {
            parent_of_in_file.insert(full.clone(), parent_full.clone());
            parent_of_all.insert(full.clone(), parent_full.clone());
        }
        let file_module_set: HashSet<&str> =
            scanned.modules.iter().map(|(m, _)| m.as_str()).collect();
        for (m, imps) in &scanned.modules {
            if m.is_empty() {
                return Err(Error::plain(format!("{key}: a module needs a name")));
            }
            if let Some(prev) = module_file.get(m) {
                if prev != &path {
                    return Err(Error::plain(format!(
                        "module {m} is declared in both {} and {key}",
                        prev.display()
                    )));
                }
            }
            module_file.insert(m.clone(), path.clone());
            let mut resolved_imps = Vec::with_capacity(imps.len());
            for (imp, _) in imps {
                if matches!(imp.as_str(), "meta/taint" | "meta/dataflow") {
                    continue;
                }
                let mut cur = Some(m.as_str());
                let mut resolved = imp.clone();
                while let Some(anc) = cur {
                    let cand = format!("{anc}/{imp}");
                    if file_module_set.contains(cand.as_str()) || module_file.contains_key(&cand) {
                        resolved = cand;
                        break;
                    }
                    cur = parent_of_in_file.get(anc).map(String::as_str);
                }
                resolved_imps.push(resolved);
            }
            imports.insert(m.clone(), resolved_imps);
        }
        if let (Some(retained), Some(tokens)) = (parse_tokens.as_deref_mut(), tokens) {
            retained.insert(key.clone(), tokens);
        }
        if let Some(src) = src {
            sources.insert(key, src);
        }
        for (owner_module, imps) in &scanned.modules {
            for (raw_imp, stage) in imps {
                if matches!(raw_imp.as_str(), "meta/taint" | "meta/dataflow") {
                    continue;
                }
                let imp = imports
                    .get(owner_module)
                    .and_then(|list| {
                        let mut cur = Some(owner_module.as_str());
                        while let Some(anc) = cur {
                            let cand = format!("{anc}/{raw_imp}");
                            if list.iter().any(|x| x == &cand) {
                                return Some(cand);
                            }
                            cur = parent_of_in_file.get(anc).map(String::as_str);
                        }
                        None
                    })
                    .unwrap_or_else(|| raw_imp.clone());
                let imp = &imp;
                if let (Some(declarer), Some(package_is_exposed)) =
                    (owner.get(imp), exposed.get(imp))
                {
                    let importer_package = owner.get(owner_module);
                    let crosses = importer_package != Some(declarer);
                    if crosses && !*package_is_exposed {
                        return Err(Error::plain(format!(
                            "module {imp} is declared by package {declarer} and is not exposed; \
                             the package's internal module cannot be imported from {owner_module}"
                        )));
                    }
                }
                if module_file.contains_key(imp) {
                    continue;
                }
                if let Some(declarer) = availability.owner(imp) {
                    let emittable = availability
                        .modules(crate::core::BuildContext::Emitted)
                        .contains(imp);
                    if !emittable {
                        let host_answer = availability
                            .available_for(crate::core::BuildContext::CompileTime, imp);
                        if host_answer == Some(true) {
                            host_only.push(HostOnlyImport {
                                importer: owner_module.clone(),
                                module: imp.clone(),
                                stage: *stage,
                            });
                            continue;
                        }
                        let host_note = match host_answer {
                            Some(false) => format!(
                                " nor for the build host {} ({})",
                                build.host.triple, build.host.os
                            ),
                            _ => String::new(),
                        };
                        return Err(Error::plain(format!(
                            "module {imp} is not available for target {} ({}){host_note}: \
                             package {declarer} {}; either build for a target the condition \
                             selects, or widen the package's conditions so {imp} resolves for {}",
                            build.target.triple,
                            build.target.os,
                            availability.condition_account(imp),
                            build.target.triple
                        )));
                    }
                }
                if let Some(mpath) = manifest_mod_paths.get(imp) {
                    if imported.contains_key(imp) || installed.contains_key(imp.as_str()) || source_exists(mpath) {
                        queue.push(mpath.clone());
                        continue;
                    }
                }
                let direct = dir.join(format!("{imp}.cinch"));
                if source_exists(&direct) {
                    queue.push(direct);
                    continue;
                }
                if entry_dir != dir {
                    let entry_direct = entry_dir.join(format!("{imp}.cinch"));
                    if source_exists(&entry_direct) {
                        queue.push(entry_direct);
                        continue;
                    }
                }
                // Check if `imp` names a nested submodule inside an ancestor `.cinch` file.
                let mut found_in_ancestor = None;
                let mut prefix_scan = imp.as_str();
                while let Some((anc, _)) = prefix_scan.rsplit_once('/') {
                    let cand = dir.join(format!("{anc}.cinch"));
                    if source_exists(&cand) {
                        found_in_ancestor = Some(cand);
                        break;
                    }
                    prefix_scan = anc;
                }
                if let Some(anc_file) = found_in_ancestor {
                    nested_ancestor_targets.insert(anc_file.clone());
                    queue.push(anc_file);
                    continue;
                }
                let index = dir_index.get_or_insert_with(|| {
                    index_dir_modules(&dir, &sources, edits, &manifest_paths, &artifact_dirs, &artifact_files, profile)
                });
                let candidates = index.get(imp).cloned().unwrap_or_default();
                let not_loaded: Vec<PathBuf> = candidates
                    .into_iter()
                    .filter(|p| !sources.contains_key(&p.display().to_string()))
                    .collect();
                match not_loaded.len() {
                    1 => queue.push(not_loaded.into_iter().next().expect("one")),
                    0 => {
                        if prelude_names.contains(imp) {
                            continue;
                        }
                        if let Some(stdlib_path) = stdlib_modules.get(imp) {
                            owner
                                .entry(imp.clone())
                                .or_insert_with(|| "cinch/stdlib".to_string());
                            exposed.entry(imp.clone()).or_insert(true);
                            queue.push(stdlib_path.clone());
                            continue;
                        }
                        return Err(Error::plain(format!(
                            "module {imp} is imported, but {} does not exist and no other source file beside the entry declares `module {imp}`",
                            direct.display()
                        )))
                    }
                    _ => {
                        return Err(Error::plain(format!(
                            "module {imp} is imported, but several source files declare it ({}); imports resolve to a unique module",
                            not_loaded
                                .iter()
                                .map(|p| p.display().to_string())
                                .collect::<Vec<_>>()
                                .join(", ")
                        )))
                    }
                }
            }
        }
    }
    for (owner_module, imps) in &imports {
        for imp in imps {
            if !module_file.contains_key(imp)
                && !prelude_names.contains(imp)
                && !host_only
                    .iter()
                    .any(|h| &h.importer == owner_module && &h.module == imp)
            {
                let expected = dir.join(format!("{imp}.cinch"));
                return Err(Error::plain(format!(
                    "module {imp} is imported by {owner_module}, but {} does not exist and no loaded source file declares `module {imp}`",
                    expected.display()
                )));
            }
        }
    }
    // The injected prelude is a real dependency (design/base-as-a-package.md
    // section 3): it belongs in the module's import set, so the check
    // order and the interface closure see it. Without the edge a module
    // would name things it never imported and the coherence check would
    // reject the result.
    for (module, prelude) in &module_preludes {
        if module == prelude {
            continue;
        }
        if let Some(list) = imports.get_mut(module) {
            if !list.iter().any(|i| i == prelude) {
                list.push(prelude.clone());
            }
        }
    }
    fn family_root_of<'a>(parent_of_all: &'a HashMap<String, String>, mut m: &'a str) -> String {
        let mut steps = 0usize;
        while let Some(p) = parent_of_all.get(m) {
            m = p.as_str();
            steps += 1;
            if steps > parent_of_all.len() {
                break;
            }
        }
        m.to_string()
    }
    // Keep dependency order across distinct files and distinct top-level
    // modules; intra-family mutual parent<->child dependencies are ordered
    // as a single unit inside `check_decls`.
    let graph: std::collections::BTreeMap<String, Vec<crate::interface::IfaceRef>> = imports
        .iter()
        .map(|(m, imps)| {
            let m_root = family_root_of(&parent_of_all, m);
            (
                m.clone(),
                imps.iter()
                    .filter(|i| {
                        *i != m
                            && module_file.contains_key(*i)
                            && family_root_of(&parent_of_all, i) != m_root
                    })
                    .map(|i| crate::interface::IfaceRef {
                        module: i.clone(),
                        in_scc: false,
                        iface_hash: String::new(),
                    })
                    .collect(),
            )
        })
        .collect();
    let mut owners_for_scc: HashMap<String, String> = HashMap::new();
    for m in module_file.keys() {
        let pkg_owner = owner
            .get(m)
            .cloned()
            .unwrap_or_else(|| "__root__".to_string());
        owners_for_scc.insert(m.clone(), pkg_owner);
    }
    let scc_list = crate::interface::scc_order(&graph, &owners_for_scc, |a, b| {
        family_root_of(&parent_of_all, a) == family_root_of(&parent_of_all, b)
    })
    .map_err(|e| Error::plain(e.to_string()))?;
    let mut order = Vec::new();
    let mut sccs = Vec::new();
    for scc in scc_list {
        let mods: Vec<String> = scc
            .modules
            .into_iter()
            .filter(|m| module_file.contains_key(m))
            .collect();
        if !mods.is_empty() {
            order.extend(mods.iter().cloned());
            sccs.push(mods);
        }
    }
    Ok(Project {
        module_file,
        file_root,
        file_allow_multi,
        sources,
        imports,
        entry_modules,
        order,
        sccs,
        packages,
        owner,
        module_preludes,
        availability,
        host_only,
        display,
    })
}

/// The modules whose definitions run during the build: a `stage` or
/// `macro` declaration is compile-time code, and so is every module such a
/// module imports (design/base-as-a-package.md, "Host and target are
/// different questions"). A conditional definition counts where its
/// condition holds for the target, because that is the program the build
/// actually compiles; the `when` clause is read against the emitted
/// context, the same decision the scanner and the checker make.
fn compile_time_roots(
    modules: &[crate::ast::Module],
    imports: &HashMap<String, Vec<String>>,
    build: &crate::core::BuildProfiles,
) -> Vec<String> {
    let profile = crate::core::condition_context(build, crate::core::BuildContext::Emitted);
    // A `stage` or `macro` definition, wherever conditions wrap it. A
    // conditional definition counts where its condition holds for the
    // target, because that is the program this build compiles.
    #[crate::grows_stack]
    fn staged(d: &crate::ast::Decl, _profile: &crate::core::TargetProfile) -> bool {
        match d {
            crate::ast::Decl::Attributed { inner, .. } => staged(inner, _profile),
            crate::ast::Decl::ValueSig { modifier: Some(m), .. }
            | crate::ast::Decl::Equation { modifier: Some(m), .. } => {
                matches!(m.text.as_str(), "stage" | "macro")
            }
            _ => false,
        }
    }
    let mut roots: Vec<String> = Vec::new();
    for m in modules {
        let name = m.name.text.clone();
        if m.decls.iter().any(|d| staged(d, profile)) {
            roots.push(name);
            continue;
        }
    }
    let _ = imports;
    roots
}

/// Refuse a module the compile-time path reaches that the build cannot
/// compile (design/base-as-a-package.md, "Host and target are different
/// questions"). Two shapes exist, and the refusal says which: a module the
/// host resolves and the target does not (the build writes the target's
/// module set, so there is nothing to compile), and a module the target
/// resolves and the host does not (compile-time code runs on the host).
///
/// Ordinary code reaching a host-only module is the same fact without the
/// compile-time context, and it is refused as unavailable for the target,
/// naming the condition that would select it.
/// The family modules that only a target-false `when` imports: another
/// target's backend (`Prim.Sys.Darwin` on a Linux target, which
/// `Prim.Sys` imports `when os darwin`). A standalone library object for
/// this target must not root them: their units name that target's
/// symbols (Darwin's `__error`), which this target's linker cannot
/// resolve, and no code this target runs can reach them.
fn unselected_backends<'a>(
    modules: impl Iterator<Item = &'a crate::ast::Module>,
    build: &crate::core::BuildProfiles,
) -> Result<HashSet<String>> {
    let profile = crate::core::condition_context(build, crate::core::BuildContext::Emitted);
    #[crate::grows_stack]
    fn imports(d: &crate::ast::Decl, out: &mut HashSet<String>) {
        match d {
            crate::ast::Decl::Attributed { inner, .. } => imports(inner, out),
            crate::ast::Decl::Import(i) => {
                out.insert(i.path.parts().join("/"));
            }
            _ => {}
        }
    }
    let (mut selected, mut gated) = (HashSet::new(), HashSet::new());
    for m in modules {
        if !crate::check::module_has_conditions(m) {
            for d in &m.decls {
                imports(d, &mut selected);
            }
            continue;
        }
        for d in &m.decls {
            imports(d, &mut gated);
        }
        // The target's view keeps exactly the imports whose `when` holds.
        for d in &crate::check::target_view(m, profile)?.decls {
            imports(d, &mut selected);
        }
    }
    gated.retain(|module| !selected.contains(module));
    Ok(gated)
}

fn refuse_unavailable_modules(
    project: &Project,
    modules: &[crate::ast::Module],
    build: &crate::core::BuildProfiles,
) -> Result<()> {
    let availability = &project.availability;
    if availability.host_unresolved.is_some() {
        // The host resolution could not be computed, so claiming a module
        // is unavailable for the host would be a refusal on no evidence.
        // The manifest records the reason instead.
        return Ok(());
    }
    let roots = compile_time_roots(modules, &project.imports, build);
    // The compile-time closure: every module a staged module reaches
    // through the target's import graph, with the staged module that
    // reaches it.
    let mut closure: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    let mut queue: std::collections::VecDeque<(String, String)> = std::collections::VecDeque::new();
    for root in &roots {
        if closure.insert(root.clone(), root.clone()).is_none() {
            queue.push_back((root.clone(), root.clone()));
        }
    }
    // A host-only import written with `import stage` is compile-time code
    // wherever it lives, so its importer joins the closure too.
    for edge in &project.host_only {
        if edge.stage && closure.insert(edge.importer.clone(), edge.importer.clone()).is_none() {
            queue.push_back((edge.importer.clone(), edge.importer.clone()));
        }
    }
    while let Some((module, root)) = queue.pop_front() {
        for next in project.imports.get(&module).into_iter().flatten() {
            if closure.contains_key(next) {
                continue;
            }
            closure.insert(next.clone(), root.clone());
            queue.push_back((next.clone(), root.clone()));
        }
    }
    let emittable = |module: &str| -> bool {
        availability
            .modules(crate::core::BuildContext::Emitted)
            .contains(module)
    };
    let host_answer = |module: &str| -> Option<bool> {
        availability.available_for(crate::core::BuildContext::CompileTime, module)
    };
    // A module reached only from ordinary code that the target cannot
    // compile: refused as unavailable for the target.
    for edge in &project.host_only {
        if edge.stage || closure.contains_key(&edge.importer) {
            continue;
        }
        return Err(Error::plain(format!(
            "module {} is not available for target {} ({}): package {} {}; the build host \
             {} ({}) resolves it, so the import works for a host build and not for this \
             target. Either build for a target the condition selects, or widen the \
             package's conditions so {} resolves for {}. Ordinary code is compiled for the \
             target, so it cannot import a module the target's resolution leaves out \
             (design/base-as-a-package.md section 4.2)",
            edge.module,
            build.target.triple,
            build.target.os,
            availability.owner(&edge.module).unwrap_or("(no manifest)"),
            availability.condition_account(&edge.module),
            build.host.triple,
            build.host.os,
            edge.module,
            build.target.triple
        )));
    }
    // The compile-time path: a module it reaches must resolve for the
    // host, because that is where the code runs, and must resolve for the
    // target, because the build compiles the target's module set.
    let compile_time_refusal = |module: &str, reached_by: &str| -> String {
        let owner = availability.owner(module).unwrap_or("(no manifest)");
        let condition = availability.condition_account(module);
        if host_answer(module) == Some(true) && !emittable(module) {
            format!(
                "module {module} is reached from compile-time code ({reached_by}) and is not \
                 available for both profiles of this build: it resolves for the host {} ({}) \
                 and not for the target {} ({}). Package {owner} {condition}, and the build \
                 compiles the target's module set, so compile-time code can only reach a \
                 module that resolves for both. Fix it one of two ways: move the code that \
                 needs {module} out of the build-time path, or widen {owner}'s conditions so \
                 {module} also resolves for the target {} \
                 (design/base-as-a-package.md, host and target are different questions)",
                build.host.triple,
                build.host.os,
                build.target.triple,
                build.target.os,
                build.target.triple
            )
        } else {
            format!(
                "module {module} is reached from compile-time code ({reached_by}) and is not \
                 available for both profiles of this build: it resolves for the target {} ({}) \
                 and not for the host {} ({}). Compile-time code runs during the build, on the \
                 host, so a module it reaches must be host-available. Package {owner} \
                 {condition}. Fix it one of two ways: move the code that needs {module} out of \
                 the build-time path, or widen {owner}'s conditions so {module} also resolves \
                 for the host {} (design/base-as-a-package.md, host and target are different \
                 questions)",
                build.target.triple,
                build.target.os,
                build.host.triple,
                build.host.os,
                build.host.triple
            )
        }
    };
    for edge in &project.host_only {
        if !(edge.stage || closure.contains_key(&edge.importer)) {
            continue;
        }
        let root = closure.get(&edge.importer).cloned().unwrap_or_default();
        let reached_by = if edge.stage {
            format!("{} imports it `stage`", edge.importer)
        } else if root != edge.importer {
            format!(
                "{} reaches it through the module graph from the compile-time code in {}",
                edge.importer, root
            )
        } else {
            edge.importer.clone()
        };
        return Err(Error::plain(compile_time_refusal(&edge.module, &reached_by)));
    }
    for (module, root) in &closure {
        if host_answer(module) == Some(true) {
            continue;
        }
        if !emittable(module) {
            continue;
        }
        let reached_by = if root == module {
            format!("{root} holds the definition that uses it")
        } else {
            format!("{root}'s compile-time code reaches it through the module graph")
        };
        return Err(Error::plain(compile_time_refusal(module, &reached_by)));
    }
    Ok(())
}

/// One escaped snapshot line: `kind \t snapshot \t name \t hash \t live \t
/// captured`, with the captured content escaped for one line.
fn escape_field(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

fn unescape_field(s: &str) -> String {
    let mut out = String::new();
    let mut cs = s.chars();
    while let Some(c) = cs.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match cs.next() {
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

/// The captured inputs of a previous build (replay mode), from the
/// snapshot file beside the manifest.
fn read_stage_snap(path: &Path) -> Vec<StageInput> {
    let mut inputs = Vec::new();
    let Ok(text) = std::fs::read_to_string(path) else {
        return inputs;
    };
    for line in text.lines() {
        let parts: Vec<&str> = line.splitn(6, '\t').collect();
        if parts.len() < 5 {
            continue;
        }
        inputs.push(StageInput {
            kind: parts[0].to_string(),
            snapshot: parts[1].to_string(),
            name: unescape_field(parts[2]),
            hash: parts[3].to_string(),
            live: parts[4] == "live",
            captured: parts.get(5).map(|s| unescape_field(s)).unwrap_or_default(),
        });
    }
    inputs
}

/// Write the per-module interfaces, the artifact manifest, the stage
/// snapshot, and the package store entry (design note sections 2 and 5;
/// modules specification section 10: the build identity includes
/// generator versions and input hashes; supercompilation and JIT
/// specification sections 5, 8 and 9: the specialization configuration
/// and trust level; platform proofs and SIMD specification sections 1
/// and 8: the target conditions and which lowering was checked).
#[allow(clippy::too_many_arguments)]
fn write_artifacts<'a>(
    out_dir: &Path,
    entry: &str,
    ifaces: &'a [crate::interface::Iface],
    manifest_path: &Path,
    report: &StageReport,
    program: &crate::core::Program,
    checked_templates: Option<&crate::core::Program>,
    opt: &crate::core::OptReport,
    profile: &crate::core::TargetProfile,
    build: &crate::core::BuildProfiles,
    availability: &ModuleAvailability,
    wit: &[crate::interface::WitAdapter],
    opts: &DriverOptions,
    link_plan: &LinkPlan,
    mode: Mode,
    contract_hashes: &std::collections::BTreeMap<&str, String>,
    early_iface_assumptions: Option<(Vec<String>, Vec<String>, Vec<String>)>,
    lowered_against: &[(String, String, Option<String>)],
) -> Result<std::collections::BTreeMap<&'a str, crate::interface::JsonValue>> {
    use crate::interface::JsonValue as J;

    std::fs::create_dir_all(out_dir)
        .map_err(|e| Error::plain(format!("{}: {e}", out_dir.display())))?;
    // The optimisation artifact (`crate::ifaceopt`): the unfoldable bodies
    // of this module's small units, keyed by the interface identity written
    // below. The class pass and the encoding are only paid for when this
    // compile is a library producer (or the caller asked), so a check of a
    // user program does not run them.
    let write_optimisations = mode == Mode::EmitObject;
    let body_index = if write_optimisations && !opts.interface_package_only {
        Some(crate::ifaceopt::ModuleBodyIndex::new_with_templates(
            checked_templates,
            program,
            &crate::simplify::unfoldable_names(program),
        ))
    } else {
        None
    };
    let mut optimisation_metadata = std::collections::BTreeMap::new();
    if let Some(index) = &body_index {
        for iface in ifaces {
            // A package object's own polymorphic units travel as templates,
            // or a consumer could not use them at a class vector the object
            // does not define (design/interface-checking.md section 4.9).
            if mode == Mode::EmitObject && opts.emit_modules.iter().any(|m| *m == iface.module) {
                if let Some((unit, reason)) = index.template_refusals(&iface.module).into_iter().next() {
                    return Err(Error::plain(format!(
                        "{unit} is polymorphic and its package must carry its body as a template, but {reason}"
                    )));
                }
            }
            // Unfoldings are bodies: the artifact is pinned to the
            // implementation, not the contract alone.
            let pin = iface.implementation_key(&contract_hashes[iface.module.as_str()]);
            let optimisation = index.for_contract(&iface.module, pin);
            if !optimisation.bodies.is_empty() || !optimisation.templates.is_empty() {
                optimisation_metadata.insert(iface.module.as_str(), optimisation.document());
            }
        }
    }
    if mode != Mode::EmitObject && early_iface_assumptions.is_none() {
        let path = out_dir.join(format!("{entry}.cpk"));
        let rows: Vec<_> = ifaces.iter().map(|iface| (iface, contract_hashes[iface.module.as_str()].as_str())).collect();
        if optimisation_metadata.is_empty() {
            crate::package_interfaces::publish_interfaces(&path, &rows)?;
        } else {
            let optimisations = J::Obj(std::mem::take(&mut optimisation_metadata).into_iter()
                .map(|(module, doc)| (module.to_owned(), doc)).collect());
            crate::package_interfaces::publish(&path, &rows, &J::obj([("optimisations", optimisations)]))?;
        }
    }
    let (mut prims, mut foreign, mut declared) = match early_iface_assumptions {
        Some(assumptions) => assumptions,
        None => {
            let mut prims: Vec<String> = Vec::new();
            let mut foreign: Vec<String> = Vec::new();
            let mut declared: Vec<String> = Vec::new();
            for i in ifaces {
                prims.extend(i.assumptions.primitives.iter().cloned());
                foreign.extend(i.assumptions.foreign.iter().cloned());
                declared.extend(i.assumptions.declared.iter().cloned());
            }
            (prims, foreign, declared)
        }
    };
    // A rewrite's justification identities are declared assumptions when
    // no instance discharges them (decision D55).
    for r in &program.rewrites {
        for a in &r.assumptions {
            declared.push(a.clone());
        }
    }
    declared.extend(program.repr_assumptions.iter().cloned());
    prims.sort();
    prims.dedup();
    foreign.sort();
    foreign.dedup();
    declared.sort();
    declared.dedup();
    // `prim` declarations (primitive operations and inline target IR
    // specification section 8): per prim the selected body's family and
    // condition, its tier, its `uses` list and its validation result.
    // Selection is manifest-only: it never enters the contract
    // projection (section 6).
    let prims_rows = J::arr(&program.prims, |p| {
        let body = &p.bodies[p.selected];
        let uses: Vec<String> = body
            .uses
            .iter()
            .map(|u| format!("{} :: {}", u.symbol, u.ty))
            .collect();
        let validations: Vec<String> = p
            .bodies
            .iter()
            .map(|b| format!("{}: {}", b.family, b.validation))
            .collect();
        // The manifest trust rows (primitive operations and inline
        // target IR specification section 12): each `unsafe` body's
        // declared row is trusted, not verified, with its per-body
        // assumption identity.
        let trust: Vec<String> = p
            .bodies
            .iter()
            .filter(|b| b.trusted)
            .map(|b| {
                format!(
                    "{}: declared under `unsafe`, trusted not verified ({})",
                    b.family, b.trust_id
                )
            })
            .collect();
        let receipts = J::arr(
            &p.bodies
                .iter()
                .flat_map(|b| b.receipts.iter())
                .cloned()
                .collect::<Vec<_>>(),
            |r| {
                J::obj([
                    ("goal_hash", (&r.goal_hash).into()),
                    ("semantics_id", (&r.semantics_id).into()),
                    ("evidence_format", (&r.evidence_format).into()),
                    ("checker_id", (&r.checker_id).into()),
                    ("tier", r.tier.to_string().into()),
                    ("tcb", (&r.tcb).into()),
                    ("details", (&r.details).into()),
                ])
            },
        );
        J::obj([
            ("name", (&p.name).into()),
            ("module", (&p.module).into()),
            (
                "tier",
                match p.tier {
                    crate::core::PrimTier::Verified => "verified",
                    crate::core::PrimTier::Justified => "justified",
                    crate::core::PrimTier::Assumed => "assumed",
                }
                .into(),
            ),
            ("spec", p.spec.as_ref().into()),
            ("family", (&body.family).into()),
            ("condition", body.when.as_ref().into()),
            ("why", (&p.selected_why).into()),
            ("uses", uses.into()),
            ("immarg", (&body.immarg).into()),
            ("validation", validations.into()),
            ("receipts", receipts),
            ("trust", trust.into()),
            ("identity", (&p.identity).into()),
        ])
    });
    // The class law check rows (section 5): what the sample-wise check
    // decided, honestly (`checked` over its samples or `not checked` at
    // the law machinery's boundary).
    let law_rows = J::arr(&program.laws, |l| {
        J::obj([
            ("instance", (&l.instance).into()),
            ("class", (&l.class).into()),
            ("law", (&l.law).into()),
            ("status", (&l.status).into()),
        ])
    });
    let fired = |name: &str| {
        opt.sites
            .iter()
            .any(|s| s.kind == format!("rewrite:{name}") && s.stop.is_none())
    };
    // The target profile and the conditions the target rules discharged
    // (platform proofs and SIMD specification sections 1-3; modules and
    // compilation specification section 13: target conditions are
    // preserved in the manifest).
    let conditions = J::arr(program.rewrites.iter().filter(|r| r.target), |r| {
        fn fmt_cond(c: &crate::core::RequireCond) -> String {
            match c {
                crate::core::RequireCond::CapabilityInScope { class, .. } => {
                    format!("capability {class} valid in the firing region's validity scope")
                }
                crate::core::RequireCond::All(cs) => cs
                    .iter()
                    .map(fmt_cond)
                    .collect::<Vec<_>>()
                    .join(" && "),
                crate::core::RequireCond::GuardDominated { cond_fn, sense, .. } => {
                    format!("guard `{cond_fn}` ({sense}) dominates match site")
                }
                crate::core::RequireCond::RefinementCmp { op, lhs, rhs } => {
                    format!("refinement `{lhs:?} {op:?} {rhs:?}` holds for literal operands")
                }
                crate::core::RequireCond::EffectDisjoint { .. } => {
                    "effect-disjoint / pure holes".to_string()
                }
                crate::core::RequireCond::Always => "always".to_string(),
                crate::core::RequireCond::Never => "never".to_string(),
                crate::core::RequireCond::Unknown => "decided at the match site".to_string(),
            }
        }
        let condition = fmt_cond(&r.cond);
        J::obj([
            ("rule", (&r.name).into()),
            ("condition", condition.into()),
            ("discharged", fired(&r.name).into()),
        ])
    });
    let target = J::obj([
        ("profile", (&profile.name).into()),
        // The target the artifact was built for, recorded because a
        // package manifest's conditions resolve against it
        // (design/base-as-a-package.md section 4.1) and a consumer has to
        // be able to read which target an artifact answers for.
        ("triple", profile.triple.as_str().into()),
        ("os", profile.os.as_str().into()),
        ("arch", profile.arch.as_str().into()),
        ("libc", profile.libc.as_str().into()),
        (
            "os_version",
            profile
                .os_version
                .as_deref()
                .map(J::from)
                .unwrap_or(J::Null),
        ),
        ("word_size", profile.word_size.into()),
        ("prim_verify", profile.prim_verify.as_str().into()),
        ("endian", (&profile.endian).into()),
        (
            "vector_shape",
            match profile.vector_shape {
                crate::core::VectorShape::Fixed(w) => format!("fixed({w})"),
                crate::core::VectorShape::Scalable => "scalable".to_string(),
            }
            .into(),
        ),
        ("features", (&profile.features).into()),
        (
            "admission",
            "the deployment contract must satisfy the recorded feature assumptions".into(),
        ),
        ("conditions", conditions),
    ]);
    // The build's two profiles (design/base-as-a-package.md, "Host and
    // target are different questions"). The host is where compile-time
    // code runs and the target is what the artifact answers for, so a
    // reader has to be able to tell a cross build from a native one and to
    // see which modules the split separated. The availability rows record
    // each declared module against both profiles, because that is the fact
    // a compile-time reachability refusal quotes.
    let module_rows = availability.declared_modules();
    let host_record = J::obj([
        ("profile", (&build.host.name).into()),
        ("triple", build.host.triple.as_str().into()),
        ("os", build.host.os.as_str().into()),
        ("arch", build.host.arch.as_str().into()),
        ("libc", build.host.libc.as_str().into()),
        (
            "os_version",
            build.host.os_version.as_deref().map(J::from).unwrap_or(J::Null),
        ),
        (
            "os_version_from",
            if availability.host_os_version_from_target {
                "target: the compiler cannot ask the host for its platform version"
            } else if build.host.os_version.is_some() {
                "the host profile"
            } else {
                "none stated"
            }
            .into(),
        ),
        (
            "resolution",
            match &availability.host_unresolved {
                None => "resolved".into(),
                Some(reason) => J::obj([
                    ("state", "unresolved".into()),
                    ("reason", reason.into()),
                    (
                        "consequence",
                        "no module is reported unavailable for the host on this evidence: \
                         its availability for the host is `undecided`, and a refusal needs \
                         evidence"
                            .into(),
                    ),
                ]),
            },
        ),
    ]);
    let profiles = J::obj([
        ("cross", build.cross().into()),
        ("host", host_record),
        (
            "target",
            build.target.triple.as_str().into(),
        ),
        (
            "condition_context",
            "emitted code and its modules resolve against the target; compile-time code \
             (staged units, macros, and the modules they import) resolves against the host. A \
             `prim` body is emitted code and resolves against the target wherever it is reached"
                .into(),
        ),
        (
            "interface_cache",
            "keyed by the profile that selected the entry: an interface compiled for the \
             target is keyed by the target profile (crate::store::package_key_for folds \
             profile_identity(target) into the key), and the host resolution writes no \
             interface and no cache entry, because it compiles nothing"
                .into(),
        ),
        (
            "modules",
            J::arr(&module_rows, |module| {
                J::obj([
                    ("module", module.as_str().into()),
                    (
                        "host",
                        availability
                            .availability_spelling(crate::core::BuildContext::CompileTime, module)
                            .into(),
                    ),
                    (
                        "target",
                        availability
                            .availability_spelling(crate::core::BuildContext::Emitted, module)
                            .into(),
                    ),
                ])
            }),
        ),
    ]);
    // The Wasm and components record (WebAssembly and WASI
    // specification sections 2, 4 and 8): the artifact shape, the
    // required and available capabilities, the loader's selected feature
    // profile, the lowerings the build chose, and each generated
    // component adapter's canonical table.
    let mut required: Vec<String> = profile.required.clone();
    if !wit.is_empty() && profile.artifact != crate::core::ArtifactProfile::Native {
        // A component adapter requires the component model on a Wasm
        // artifact (the requirement is recorded even when the profile's
        // capabilities satisfy it).
        required.push("wasm.component-model".to_string());
    }
    let mut lowerings: Vec<String> = vec![format!(
        "tasks:{}",
        if profile.artifact == crate::core::ArtifactProfile::Native {
            "os-thread"
        } else {
            "cooperative"
        }
    )];
    for r in &program.rewrites {
        if r.target && fired(&r.name) {
            lowerings.push(format!("rewrite:{}", r.name));
        }
    }
    let canon = match wit.first() {
        Some(a) => a.abi.spelling(),
        None => "none",
    };
    let mut adapter_rows: Vec<J> = Vec::new();
    for a in wit {
        for b in &a.bindings {
            let mut row = J::obj([
                ("package", (&a.package).into()),
                ("module", (&a.module).into()),
                ("name", (&b.name).into()),
                ("symbol", (&b.symbol).into()),
                ("export", b.export.into()),
                (
                    "core_params",
                    J::arr(&b.call.core_params, |t| t.spelling().into()),
                ),
                (
                    "core_results",
                    J::arr(&b.call.core_results, |t| t.spelling().into()),
                ),
            ]);
            let J::Obj(fields) = &mut row else {
                unreachable!()
            };
            if let Some(ret) = &b.call.ret {
                fields.insert(
                    "ret_area".to_string(),
                    J::obj([
                        ("size", ret.size.into()),
                        ("align", ret.align.into()),
                        ("cases", (ret.cases.len() as u64).into()),
                    ]),
                );
            }
            if let Some(g) = &b.call.glue_gap {
                fields.insert("glue_gap".to_string(), g.into());
            }
            adapter_rows.push(row);
        }
    }
    let wasm = J::obj([
        ("artifact", profile.artifact.spelling().into()),
        ("canonical_abi", canon.into()),
        ("required", required.into()),
        ("available", (&profile.features).into()),
        (
            "selected",
            J::obj([
                ("profile", (&profile.name).into()),
                ("features", (&profile.features).into()),
            ]),
        ),
        ("lowerings", lowerings.into()),
        ("adapters", J::Arr(adapter_rows)),
    ]);
    // Specialization configuration and report (supercompilation and JIT
    // specification sections 5 and 8).
    let mut all_sites: Vec<&crate::core::OptSite> = opt.sites.iter().collect();
    for s in &program.repr_sites {
        if !all_sites.iter().any(|e| e.fn_id == s.fn_id && e.kind == s.kind && e.stop == s.stop) {
            all_sites.push(s);
        }
    }
    let specialization = J::obj([
        ("ran", true.into()),
        ("fuel", profile.fuel.into()),
        ("measure", profile.measure.into()),
        ("whistle", "repetition-or-measure".into()),
        ("runtime_codegen", false.into()),
        (
            "sites",
            J::arr(&all_sites, |s| {
                J::obj([
                    ("unit", (&s.fn_id).into()),
                    ("kind", (&s.kind).into()),
                    ("stop", s.stop.as_ref().into()),
                ])
            }),
        ),
        ("fused", (&opt.fused).into()),
        ("discarded", (&opt.discarded).into()),
        // Option C's representation copies, one per reached class vector.
        ("representation_versions", (&opt.versions).into()),
        ("representation_unrecorded", (opt.unrecorded as u64).into()),
    ]);
    // The Core simplifier's budget use (design/compilation-speed.md
    // section 10): the cap it was given, the passes it ran, and the tick
    // count per rule, so a change in the pass's work is visible in the
    // artifact rather than inferred from IR size.
    let lss = J::obj([
        ("devirtualized_calls", (opt.simplify.lss.devirtualized_calls as u64).into()),
        ("guarded_devirt_calls", (opt.simplify.lss.guarded_devirt_calls as u64).into()),
        ("poly_clones", (opt.simplify.lss.poly_clones as u64).into()),
        ("factory_clones", (opt.simplify.lss.factory_clones as u64).into()),
        ("dicts_concretized", (opt.simplify.lss.dicts_concretized as u64).into()),
        ("webs_obj", (opt.simplify.lss.webs_obj as u64).into()),
        ("webs_raw", (opt.simplify.lss.webs_raw as u64).into()),
        ("webs_enum", (opt.simplify.lss.webs_enum as u64).into()),
        ("webs_adt", (opt.simplify.lss.webs_adt as u64).into()),
        ("pruned_slots", (opt.simplify.lss.pruned_slots as u64).into()),
        ("deduped_slots", (opt.simplify.lss.deduped_slots as u64).into()),
        ("flattened_slots", (opt.simplify.lss.flattened_slots as u64).into()),
        ("contified_webs", (opt.simplify.lss.contified_webs as u64).into()),
        ("remaining_indirect_apply", (opt.simplify.lss.remaining_indirect_apply as u64).into()),
    ]);
    let simplifier = J::obj([
        ("max_iterations", (opt.simplify.max_iterations as u64).into()),
        ("iterations", (opt.simplify.iterations as u64).into()),
        ("ticks", (opt.simplify.ticks as u64).into()),
        ("case_merge", (opt.simplify.case_merge as u64).into()),
        ("known_constructor", (opt.simplify.known_ctor as u64).into()),
        ("known_constructor_computed", (opt.simplify.known_ctor_once as u64).into()),
        ("projection", (opt.simplify.projection as u64).into()),
        ("join_scope", (opt.simplify.join_scope as u64).into()),
        ("direct_dict_call", (opt.simplify.dict_call as u64).into()),
        ("contify", (opt.simplify.contified as u64).into()),
        ("known_closure_call", (opt.simplify.closure_calls as u64).into()),
        ("specialise_arguments", (opt.simplify.specialised as u64).into()),
        ("specialise_dictionaries", (opt.simplify.dict_specialised as u64).into()),
        ("saturate_partial", (opt.simplify.saturate as u64).into()),
        ("case_of_case", (opt.simplify.case_of_case as u64).into()),
        ("joins", (opt.simplify.joins as u64).into()),
        ("duplicated", (opt.simplify.duplicated as u64).into()),
        ("inlined", (opt.simplify.inlined as u64).into()),
        ("inlined_nodes", (opt.simplify.inlined_nodes as u64).into()),
        ("pruned", (opt.simplify.pruned as u64).into()),
        ("pruned_nodes", (opt.simplify.pruned_nodes as u64).into()),
        ("lss", lss),
    ]);
    // The inlining decision's own verdict (crate::simplify, benefit model):
    // which model ran, the sites it inlined, and the sites it refused per
    // reason. A site lands in exactly one bucket, so the counters say what
    // the rule did rather than leaving it to be inferred from IR size.
    let b = &opt.simplify.benefit;
    let inlining = J::obj([
        ("model", opt.simplify.inline_model.into()),
        ("inlined", (b.inlined as u64).into()),
        ("refused", (b.refused() as u64).into()),
        ("refused_large", (b.refused_large as u64).into()),
        ("refused_size", (b.refused_size as u64).into()),
        ("refused_recursive", (b.refused_recursive as u64).into()),
        ("refused_value", (b.refused_value as u64).into()),
        ("refused_scope", (b.refused_scope as u64).into()),
        ("refused_fold", (b.refused_fold as u64).into()),
        ("refused_chain", (b.refused_chain as u64).into()),
        ("refused_budget", (b.refused_budget as u64).into()),
    ]);
    // Tail-call status of the recursive call-graph groups (surface
    // grammar local amendments section 9; decision D104): "marked" when
    // the group's self and mutual tail calls are jumps or `musttail`
    // calls (constant stack), "fallback (<reason>)" when one is an
    // ordinary call (the reason names the call).
    let tail_calls = J::obj([(
        "groups",
        J::arr(&crate::core::tail_report(program), |g| {
            J::obj([("members", (&g.members).into()), ("mark", (&g.mark).into())])
        }),
    )]);
    // The collection literal fold boundary (surface grammar local
    // amendments section 10; decision D110): each literal's site, its
    // construction's kind, and whether the compile-time fold made it a
    // constant value or it keeps its runtime `from-list`/`from-map` call.
    let literal_folds = J::obj([(
        "sites",
        J::arr(&report.literal_folds, |f| {
            J::obj([
                ("unit", (&f.unit).into()),
                ("site", (&f.site).into()),
                ("kind", (&f.kind).into()),
                ("folded", f.folded.into()),
            ])
        }),
    )]);
    // The `import data` bindings' provenance (surface grammar local
    // amendments section 11): the converter identity and the file's
    // content hash per binding. The import's contract covers the
    // conversion, not the file bytes; the manifest records hashes, never
    // contents.
    let data_imports = J::obj([(
        "bindings",
        J::arr(&report.data_imports, |d| {
            J::obj([
                ("module", (&d.module).into()),
                ("name", (&d.name).into()),
                ("file", (&d.file).into()),
                ("converter", (&d.converter).into()),
                ("hash", (&d.hash).into()),
            ])
        }),
    )]);
    // P20's safety assertion summary (attribute annotations
    // specification section 10): per definition, the assertion, its
    // verification result, and for `bounded(x)` which proof method
    // established the bound (decision D113); plus the `jpl` profile's
    // whole-program summary (decision D114). Definition names, never
    // paths.
    let safety = J::obj([
        (
            "assertions",
            J::arr(&report.safety.assertions, |a| {
                J::obj([
                    ("definition", (&a.definition).into()),
                    ("attribute", (&a.attribute).into()),
                    ("result", (&a.result).into()),
                ])
            }),
        ),
        (
            "jpl",
            match &report.safety.jpl {
                Some(j) => J::obj([
                    ("modules", (&j.modules).into()),
                    ("definitions", j.definitions.into()),
                    ("assertions", j.assertions.into()),
                ]),
                None => J::Null,
            },
        ),
    ]);
    // The verified temporal contracts (core specification section 10):
    // per contract, the definition it names, the kind and formula, the
    // verification result (which argument discharged it), and the stated
    // assumptions (a liveness claim relies on the runtime policies it
    // names). Definition names, never paths.
    let temporal = J::obj([(
        "contracts",
        J::arr(&report.temporal, |t| {
            J::obj([
                ("definition", (&t.definition).into()),
                ("contract", (&t.contract).into()),
                ("kind", (&t.kind).into()),
                ("formula", (&t.formula).into()),
                ("result", (&t.result).into()),
                ("assumptions", (&t.assumptions).into()),
            ])
        }),
    )]);
    // Trust level (supercompilation and JIT specification section 9:
    // full recheck is the default) and the checked-versus-trusted
    // lowering split (platform proofs and SIMD specification section 8).
    let trust = J::obj([
        ("level", 2u64.into()),
        ("name", "full-recheck".into()),
        ("rechecked", (&opt.rechecked).into()),
        (
            "trusted",
            vec![
                "type preservation by construction",
                "effect-order preservation by construction",
            ]
            .into(),
        ),
    ]);
    let lowering = J::obj([
        (
            "checked",
            vec![
                "core structure and scoping",
                "usage of %1/%aff parameters",
                "memo and demand sharing",
                "decision-point weights",
                "contract identity",
            ]
            .into(),
        ),
        (
            "trusted",
            vec![
                "LLVM code generation",
                "the runtime and its instruction model",
            ]
            .into(),
        ),
    ]);
    // Staging build identity (modules specification section 10): the mode,
    // the compiler version, generated declarations, and every captured
    // input with its hash. Secrets record their name only.
    let staging = J::obj([
        (
            "mode",
            match report.mode {
                StageMode::Refresh => "refresh",
                StageMode::Replay => "replay",
                StageMode::Live => "live",
            }
            .into(),
        ),
        ("compiler", env!("CARGO_PKG_VERSION").into()),
        (
            "generated",
            J::Obj(
                report
                    .generated
                    .iter()
                    .map(|(m, names)| (m.clone(), names.into()))
                    .collect(),
            ),
        ),
        (
            "inputs",
            J::arr(&report.inputs, |input| {
                J::obj([
                    ("kind", (&input.kind).into()),
                    ("snapshot", (&input.snapshot).into()),
                    ("name", (&input.name).into()),
                    ("hash", (&input.hash).into()),
                    ("live", input.live.into()),
                ])
            }),
        ),
    ]);
    let native_inputs = opts.native_objects.iter().map(|path| {
        let bytes = std::fs::read(path).map_err(|e| Error::plain(format!("{}: {e}", path.display())))?;
        Ok(J::obj([("path", path.display().to_string().into()), ("hash", crate::interface::content_hash_bytes(&bytes).into())]))
    }).collect::<Result<Vec<_>>>()?;
    let lowering_scope = effective_lowering_scope(opts)?;
    let doc = J::obj([
        ("entry", entry.into()),
        ("runtime_abi", crate::interface::RUNTIME_ABI_VERSION.into()),
        (
            "modules",
            J::arr(contract_hashes, |(m, h)| {
                J::obj([("module", (*m).into()), ("iface_hash", h.into())])
            }),
        ),
        // What a consumer keys on per scope (decision 3): the contract
        // hash of every module, and under `whole` its body hash too.
        ("lowering_scope", format!("{lowering_scope:?}").to_lowercase().into()),
        (
            "lowered_against",
            J::arr(lowered_against, |(module, contract, body)| {
                let mut row = BTreeMap::from([("module".to_string(), J::from(module.as_str())), ("iface_hash".to_string(), J::from(contract.as_str()))]);
                if let Some(body) = body {
                    row.insert("body_hash".to_string(), J::from(body.as_str()));
                }
                J::Obj(row)
            }),
        ),
        (
            "assumptions",
            J::obj([
                ("primitives", prims.into()),
                ("foreign", foreign.into()),
                ("declared", declared.into()),
            ]),
        ),
        ("prims", prims_rows),
        ("laws", law_rows),
        ("target", target),
        ("profiles", profiles),
        ("wasm", wasm),
        ("specialization", specialization),
        ("simplifier", simplifier),
        ("inlining", inlining),
        ("tail_calls", tail_calls),
        ("literal_folds", literal_folds),
        ("data_imports", data_imports),
        ("safety", safety),
        ("temporal", temporal),
        ("trust", trust),
        ("lowering", lowering),
        ("staging", staging),
        (
            "link",
            J::obj([
                ("shared", opts.shared.into()),
                ("native_objects", J::Arr(native_inputs)),
                ("local", link_plan.local.into()),
                (
                    "raw",
                    J::arr(&link_plan.raw_origins(), |origin| origin.as_str().into()),
                ),
                ("words", J::arr(&link_plan.words(), |word| word.as_str().into())),
            ]),
        ),
    ]);
    std::fs::write(manifest_path, doc.to_canonical_string())
        .map_err(|e| Error::plain(format!("{}: {e}", manifest_path.display())))?;
    // The snapshot file carries the captured input contents for replay.
    let snap_path = out_dir.join(format!("{entry}.stage.snap"));
    let mut snap = String::new();
    for input in &report.inputs {
        snap.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            input.kind,
            input.snapshot,
            escape_field(&input.name),
            input.hash,
            if input.live { "live" } else { "recorded" },
            escape_field(&input.captured)
        ));
    }
    std::fs::write(&snap_path, snap)
        .map_err(|e| Error::plain(format!("{}: {e}", snap_path.display())))?;
    // The package artifact store: this compile's interfaces for the
    // embedded base package, cached per user and keyed on the compile's
    // inputs (see `crate::store`). The compile path only writes here, and
    // never fails a build over an entry: a root that cannot be created,
    // or a store that cannot be written (a read-only cache directory, a
    // full disk), degrades to compiling without a store, and an entry
    // that is not this compile's artifact set is rewritten rather than
    // trusted. The hard errors belong to the consuming path
    // (`Store::load`), where a caller is about to rely on the artifacts.
    // A package that cannot be resolved to its sources is the one fault
    // worth reporting: the embedded manifest is pinned against the
    // embedded sources, so it cannot happen, and silently ignoring it
    // would hide a real inconsistency.
    let store = crate::store::Store::user();
    if mode != Mode::EmitObject && installed_base::selected()?.is_none() && store.ensure_root().is_ok() {
        if let Err(e) = store.write_with_hashes(base_package(), profile, wit, ifaces, &[], opts.rebuild_store, contract_hashes) {
            if matches!(&e, crate::store::StoreError::Package { .. }) {
                return Err(Error::plain(e.to_string()));
            }
        }
    }
    Ok(optimisation_metadata)
}

/// One variant of a packaged distribution (WebAssembly and WASI
/// specification section 8): a separate module with its own required
/// capabilities and selected lowerings, chosen by the loader before
/// instantiation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantPackage {
    pub name: String,
    /// Capabilities this variant's artifact requires.
    pub required: Vec<String>,
    /// The lowerings the variant selected (fired target rules and the
    /// task ABI), recorded beside the requirements.
    pub lowerings: Vec<String>,
    /// The artifact identity: the hash of its emitted module text.
    pub ir_hash: String,
}

/// A packaged distribution: the baseline and feature-specific modules of
/// one program (WebAssembly and WASI specification section 8).
#[derive(Clone, Debug, Default)]
pub struct Distribution {
    /// In packaging order: the most preferred variant first.
    pub variants: Vec<VariantPackage>,
}

impl Distribution {
    /// The loader's choice before instantiation: the first variant (in
    /// packaging order) whose requirements the available capabilities
    /// satisfy. A distribution with no satisfiable variant is refused,
    /// never silently downgraded.
    pub fn select<'a>(&'a self, available: &[String]) -> Result<&'a VariantPackage> {
        self.variants
            .iter()
            .find(|v| v.required.iter().all(|r| available.iter().any(|a| a == r)))
            .ok_or_else(|| {
                let needed: Vec<&str> =
                    self.variants.iter().flat_map(|v| v.required.iter().map(|s| s.as_str())).collect();
                Error::plain(format!(
                    "no packaged variant is satisfiable: the loader's capabilities cover none of {needed:?}"
                ))
            })
    }

    /// The loader record (section 8: the loader records the selected
    /// feature profile): the variant table and the selection, as JSON
    /// for the artifact manifest.
    pub fn loader_record(&self, selected: &str, available: &[String]) -> String {
        use crate::interface::JsonValue as J;
        J::obj([
            ("selected", selected.into()),
            ("available", available.into()),
            (
                "variants",
                J::arr(&self.variants, |v| {
                    J::obj([
                        ("name", (&v.name).into()),
                        ("required", (&v.required).into()),
                        ("lowerings", (&v.lowerings).into()),
                        ("ir_hash", (&v.ir_hash).into()),
                    ])
                }),
            ),
        ])
        .to_canonical_string()
    }
}

/// Package one program as the named variants (WebAssembly and WASI
/// specification section 8: separate baseline and feature-specific
/// modules selected before instantiation). Each variant compiles under
/// its own target profile; the artifact identity is the emitted module's
/// content hash. Packaging is deterministic: the same sources and
/// profiles produce the same identities, so a reload reproduces the
/// loader's choice.
pub fn package_variants(
    user_src: &str,
    user_file: &str,
    variants: &[(&str, crate::core::TargetProfile)],
) -> Result<Distribution> {
    let mut out = Vec::new();
    for (name, profile) in variants {
        let program = check_sources_profile(user_src, user_file, profile)?;
        // The variant's residual program: the same specialization path
        // the build takes (supercompilation and JIT specification
        // section 5: the driving bounds are profile parameters).
        let (mut program, _opt) = crate::specialize::optimize(&program, profile)?;
        crate::ad::lower_program(&mut program)?;
        let program = crate::rc::insert(program, profile)?;
        let program = stack_alloc(program, profile, &DriverOptions::default());
        let ir = crate::codegen::emit_for(profile, &program)?;
        let mut required: Vec<String> = profile.required.clone();
        if profile.artifact != crate::core::ArtifactProfile::Native
            && wit_for_source(std::path::Path::new(user_file))?.len() > 0
        {
            // As in the manifest: a component adapter requires the
            // component model on a Wasm artifact.
            required.push("wasm.component-model".to_string());
        }
        let mut lowerings: Vec<String> = Vec::new();
        lowerings.push(format!(
            "tasks:{}",
            if profile.artifact == crate::core::ArtifactProfile::Native {
                "os-thread"
            } else {
                "cooperative"
            }
        ));
        out.push(VariantPackage {
            name: name.to_string(),
            required,
            lowerings,
            ir_hash: crate::interface::content_hash(&ir),
        });
    }
    Ok(Distribution { variants: out })
}

/// Artifact admission (platform proofs and SIMD specification section
/// 3): an assumed deployment baseline is enforced when the artifact is
/// produced, and a generated component adapter requires the component
/// model on a Wasm artifact profile (the native lowering is the FFI
/// shim).
pub fn admit_artifact(
    profile: &crate::core::TargetProfile,
    program: &crate::core::Program,
    adapters: &[crate::interface::WitAdapter],
) -> Result<()> {
    for a in adapters {
        for b in &a.bindings {
            if b.export && !program.fns.iter().any(|f| f.id.symbol() == b.impl_unit) {
                return Err(Error::plain(format!(
                    "the world exports {} but the program defines no implementation `{}` (WebAssembly and WASI specification section 9)",
                    b.symbol, b.impl_unit
                )));
            }
        }
    }
    let mut required: Vec<String> = profile.required.clone();
    if !adapters.is_empty()
        && profile.artifact != crate::core::ArtifactProfile::Native
        && !profile.features.iter().any(|f| f == "wasm.component-model")
        && !required.iter().any(|f| f == "wasm.component-model")
    {
        required.push("wasm.component-model".to_string());
    }
    for f in &required {
        if !profile.features.iter().any(|x| x == f) {
            return Err(Error::plain(format!("missing required capability: {f}")));
        }
    }
    Ok(())
}

/// The generated WIT adapters of the `.wit` files beside a source file
/// (WebAssembly and WASI specification section 10: the toolchain imports
/// and exports WIT). Files parse in sorted order; two packages claiming
/// one vocabulary name are diagnosed when the vocabulary is installed.
pub fn wit_for_source(file: &Path) -> Result<Vec<crate::interface::WitAdapter>> {
    let dir = match file.parent() {
        Some(d) if !d.as_os_str().is_empty() => d.to_path_buf(),
        _ => return Ok(Vec::new()),
    };
    let mut wits: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().map(|x| x == "wit").unwrap_or(false) {
                wits.push(p);
            }
        }
    }
    wits.sort();
    let mut out = Vec::new();
    for w in wits {
        let text = std::fs::read_to_string(&w)
            .map_err(|e| Error::plain(format!("{}: {e}", w.display())))?;
        let pkg = crate::parser::parse_wit(&text)
            .map_err(|e| Error::plain(format!("{}: {e}", w.display())))?;
        out.push(crate::interface::build_wit_adapter(
            &pkg,
            crate::interface::CanonicalAbi::Wasi03,
        )?);
    }
    Ok(out)
}

/// The facade source with the adapters' generated vocabulary appended
/// as top-level declarations of the prelude root module and named in the
/// facade's export list (the WIT adapter vocabulary is the prelude's
/// worked vocabulary, like the sketch types of earlier chapters; the
/// surface rule names every one of its declarations). The facade's
/// declarations sit at column 1, so the vocabulary and its export do too.
fn prelude_source_with(adapters: &[crate::interface::WitAdapter]) -> String {
    let mut src = prelude_facade().to_string();
    for a in adapters {
        src.push('\n');
        src.push_str(&a.vocab);
    }
    if adapters.is_empty() {
        return src;
    }
    let mut names: Vec<String> = Vec::new();
    for a in adapters {
        for n in &a.vocab_names {
            if !names.contains(n) {
                names.push(n.clone());
            }
        }
    }
    src.push_str(&format!("\nexport {}\n", names.join(", ")));
    src
}

/// Check the prelude plus `user_src`, returning the elaborated program.
/// Check a project entry file (resolving `cinch/stdlib` and package imports) and
/// return its checked `Core` program for `cinch verify-codegen --module=...`.
pub fn check_project_for_codegen_verify(
    path: &Path,
    profile: &crate::core::TargetProfile,
) -> Result<crate::core::Program> {
    check_project_with(path, profile, None, |prelude, modules, hashes, scx, adapters, profile, module_preludes|
        check::check_program_with_interface_hashes(prelude, modules, hashes, scx,
            adapters, profile, module_preludes).map(|(program, _, _, _)| program))
}

/// The parsed sources one project checks: the base package family, the
/// project's modules in dependency order, their source hashes, the
/// staging context, the generated WIT adapters, the per-package prelude
/// map, and the target profile the project resolved against.
///
/// `cinch check` and every front end that checks the same program more
/// than once (`cinch mutate` re-checks mutants and schemata, `cinch meta`
/// inspects the checked result) load through [`load_project_sources`], so
/// they resolve imports exactly the way the ordinary driver does: from
/// the project's manifests, the toolchain's `cinch/stdlib` package, and
/// the files beside the entry, never from a second resolution rule.
pub struct LoadedProjectSources {
    pub prelude: PreludeSources,
    pub modules: Vec<crate::ast::Module>,
    pub hashes: HashMap<String, String>,
    pub adapters: Vec<crate::interface::WitAdapter>,
    pub scx: StagingCx,
    pub module_preludes: HashMap<String, String>,
    pub profile: crate::core::TargetProfile,
    /// The entry's own module closure in dependency order: what the project
    /// declares and imports, without the toolchain's `cinch/stdlib` modules
    /// those imports pulled in. A front end that rewrites the user's program
    /// (`cinch mutate`) works on this set; the stdlib closure is checked with
    /// it but is the toolchain's code, not the project's.
    pub project_modules: Vec<String>,
}

/// Resolve and parse `path`'s project for `profile`, without checking it.
pub fn load_project_sources(
    path: &Path,
    profile: &crate::core::TargetProfile,
) -> Result<LoadedProjectSources> {
    let build = crate::core::BuildProfiles::of_target(profile);
    load_project_sources_for(path, &build, None, false)
}

fn load_project_sources_for(
    path: &Path,
    build: &crate::core::BuildProfiles,
    edits: Option<&BTreeMap<String, String>>,
    no_stdlib_discovery: bool,
) -> Result<LoadedProjectSources> {
    let profile = &build.target;
    let mut parse_tokens = HashMap::new();
    let project = load_project_for(path, build, Some(&mut parse_tokens), edits, no_stdlib_discovery)?;
    let adapters = wit_for_source(path)?;
    let prelude = parse_prelude(&adapters)?;
    let prelude_fixities = prelude.base.clone();
    let mut module_fixities: HashMap<String, FixityTable> = prelude.fixities.clone();
    let mut exported_fixities = prelude.exported_fixities.clone();
    let files_using_prelude: HashSet<String> = project
        .module_file
        .iter()
        .filter(|(name, _)| !project.module_preludes.get(*name).is_some_and(String::is_empty))
        .map(|(_, path)| path.display().to_string())
        .collect();
    let mut parsed_by_file: HashMap<String, HashMap<String, crate::ast::Module>> = HashMap::new();
    let empty_fixities = FixityTable::default();
    let mut modules: Vec<crate::ast::Module> = Vec::new();
    for name in &project.order {
        let file = &project.module_file[name];
        let key = file.display().to_string();
        let parsed = match parsed_by_file.entry(key) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let key = entry.key();
                let base = if files_using_prelude.contains(key) {
                    &prelude_fixities
                } else {
                    &empty_fixities
                };
                let tokens = parse_tokens.remove(key).ok_or_else(|| {
                    Error::plain(format!("{key}: missing token stream for loaded source"))
                })?;
                let root_name = project
                    .file_root
                    .get(key.as_str())
                    .map(String::as_str)
                    .unwrap_or("");
                let allow_multi = project
                    .file_allow_multi
                    .get(key.as_str())
                    .copied()
                    .unwrap_or(true);
                let parsed = parse_source_tokens_with_root_opts(
                    &tokens,
                    key,
                    root_name,
                    allow_multi,
                    base,
                    &exported_fixities,
                )?;
                module_fixities.extend(parsed.fixities);
                exported_fixities.extend(parsed.exported_fixities);
                let mut by_name = HashMap::new();
                for module in parsed.modules {
                    by_name.entry(module.name.text.clone()).or_insert(module);
                }
                entry.insert(by_name)
            }
        };
        let m = parsed
            .remove(name)
            .ok_or_else(|| Error::plain(format!("{file:?}: no module {name}")))?;
        modules.push(m);
    }
    let mut hashes: HashMap<String, String> = HashMap::new();
    let mut files: HashMap<String, String> = HashMap::new();
    for name in &project.order {
        let key = project.module_file[name].display().to_string();
        let digest = crate::interface::content_hash(&project.sources[&key]);
        hashes.insert(name.clone(), digest);
        files.insert(name.clone(), key);
    }
    for (name, hash) in family_source_hashes() {
        let file = base_module_display(&name);
        hashes.entry(name.clone()).or_insert(hash);
        files.entry(name).or_insert(file);
    }
    let dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let (meta_plugins, root_package) = project
        .packages
        .first()
        .map(|(_, pkg, _)| (pkg.meta_plugins.clone(), pkg.name.clone()))
        .unwrap_or_default();
    let scx = StagingCx {
        fixities: module_fixities,
        files,
        display_files: project.display.clone(),
        provenance_files: provenance_files(&project),
        imported: HashMap::new(),
        prior_inputs: Vec::new(),
        mode: StageMode::Refresh,
        workdir: dir,
        entry_modules: project.entry_modules.clone(),
        schema_tool: std::env::var("CINCH_SCHEMA_TOOL").ok(),
        machine_inspect_only: false,
        machine_trace_query: None,
        meta_plugins,
        root_package: root_package.clone(),
        module_owners: project.owner.clone(),
        is_root_target: true,
        active_meta_uses: HashMap::new(),
        run_meta_tests: false,
        linked_only: Default::default(),
        captured_meta_diagnostics: None,
        demand_elab_info: false,
        demand_core_tables: Default::default(),
    };
    // The root project's own modules, in the same dependency order: the
    // modules it declares, without the toolchain `cinch/stdlib` and vendored
    // dependency modules its imports pulled in. A module outside every
    // manifest has no owner and is the project's too (single-file projects).
    let project_modules: Vec<String> = project
        .order
        .iter()
        .filter(|name| {
            project
                .owner
                .get(*name)
                .is_none_or(|owner| *owner == root_package)
        })
        .cloned()
        .collect();
    Ok(LoadedProjectSources {
        prelude,
        modules,
        hashes,
        adapters,
        scx,
        module_preludes: project.module_preludes,
        profile: profile.clone(),
        project_modules,
    })
}

/// One original project resolver/parser for ordinary and retained-source checks.
/// The callback selects capture before checking; neither path rechecks a body.
fn check_project_with<T>(
    path: &Path,
    profile: &crate::core::TargetProfile,
    edits: Option<&BTreeMap<String, String>>,
    check: impl FnOnce(&[crate::ast::Module], &[crate::ast::Module],
        &HashMap<String, String>, &StagingCx, &[crate::interface::WitAdapter],
        &crate::core::TargetProfile, &HashMap<String, String>) -> Result<T>,
) -> Result<T> {
    let build = crate::core::BuildProfiles::of_target(profile);
    let LoadedProjectSources {
        prelude, modules, hashes, adapters, scx, module_preludes, profile, ..
    } = load_project_sources_for(path, &build, edits, false)?;
    check(&prelude.modules, &modules, &hashes, &scx, &adapters, &profile, &module_preludes)
}

pub fn check_sources(user_src: &str, user_file: &str) -> Result<crate::core::Program> {
    check_sources_with(user_src, user_file, &mut StagingCx::default())
}

/// Run inline `meta test` declarations in a single source string in-memory.
pub fn run_meta_tests_from_source(
    user_src: &str,
    user_file: &str,
) -> Result<Vec<crate::check::MetaTestResult>> {
    let adapters = wit_for_source(Path::new(user_file))?;
    let mut scx = StagingCx::default();
    scx.run_meta_tests = true;
    let (prelude, user, hashes) = parse_family_and_user(
        &adapters,
        user_src,
        user_file,
        &mut scx,
        &crate::core::TargetProfile::native(),
    )?;
    let (_program, _ifaces, report, _) = check::check_program_multi_full(
        &prelude.modules,
        &user.modules,
        &hashes,
        &scx,
        &adapters,
        &crate::core::TargetProfile::native(),
    )?;
    Ok(report.meta_tests)
}

/// Run inline `meta test` declarations across a project entry file.
pub fn run_meta_tests_for_file(
    path: &Path,
    source_edits: Option<&BTreeMap<String, String>>,
) -> Result<Vec<crate::check::MetaTestResult>> {
    let build = crate::core::BuildProfiles::of_target(&crate::core::TargetProfile::native());
    let profile = &build.target;
    let mut parse_tokens = HashMap::new();
    let project = load_project_for(path, &build, Some(&mut parse_tokens), source_edits, false)?;
    let adapters = wit_for_source(path)?;
    let prelude = parse_prelude(&adapters)?;
    let prelude_fixities = prelude.base.clone();
    let mut module_fixities: HashMap<String, FixityTable> = prelude.fixities.clone();
    let mut exported_fixities = prelude.exported_fixities.clone();
    let files_using_prelude: HashSet<String> = project
        .module_file
        .iter()
        .filter(|(name, _)| !project.module_preludes.get(*name).is_some_and(String::is_empty))
        .map(|(_, path)| path.display().to_string())
        .collect();
    let mut parsed_by_file: HashMap<String, HashMap<String, crate::ast::Module>> = HashMap::new();
    let empty_fixities = FixityTable::default();
    let mut modules: Vec<crate::ast::Module> = Vec::new();
    for name in &project.order {
        let file = &project.module_file[name];
        let key = file.display().to_string();
        let parsed = match parsed_by_file.entry(key) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let key = entry.key();
                let base = if files_using_prelude.contains(key) {
                    &prelude_fixities
                } else {
                    &empty_fixities
                };
                let tokens = parse_tokens.remove(key).ok_or_else(|| {
                    Error::plain(format!("{key}: missing token stream for loaded source"))
                })?;
                let root_name = project
                    .file_root
                    .get(key.as_str())
                    .map(String::as_str)
                    .unwrap_or("");
                let allow_multi = project
                    .file_allow_multi
                    .get(key.as_str())
                    .copied()
                    .unwrap_or(true);
                let parsed = parse_source_tokens_with_root_opts(
                    &tokens,
                    key,
                    root_name,
                    allow_multi,
                    base,
                    &exported_fixities,
                )?;
                module_fixities.extend(parsed.fixities);
                exported_fixities.extend(parsed.exported_fixities);
                let mut by_name = HashMap::new();
                for module in parsed.modules {
                    by_name.entry(module.name.text.clone()).or_insert(module);
                }
                entry.insert(by_name)
            }
        };
        let m = parsed
            .remove(name)
            .ok_or_else(|| Error::plain(format!("{file:?}: no module {name}")))?;
        modules.push(m);
    }
    let mut hashes: HashMap<String, String> = HashMap::new();
    let mut files: HashMap<String, String> = HashMap::new();
    for name in &project.order {
        let key = project.module_file[name].display().to_string();
        let digest = crate::interface::content_hash(&project.sources[&key]);
        hashes.insert(name.clone(), digest);
        files.insert(name.clone(), key);
    }
    for (name, hash) in family_source_hashes() {
        let file = base_module_display(&name);
        hashes.entry(name.clone()).or_insert(hash);
        files.entry(name).or_insert(file);
    }
    let dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let (meta_plugins, root_package) = project
        .packages
        .first()
        .map(|(_, pkg, _)| (pkg.meta_plugins.clone(), pkg.name.clone()))
        .unwrap_or_default();
    let scx = StagingCx {
        fixities: module_fixities,
        files,
        display_files: project.display.clone(),
        provenance_files: provenance_files(&project),
        imported: HashMap::new(),
        prior_inputs: Vec::new(),
        mode: StageMode::Refresh,
        workdir: dir,
        entry_modules: project.entry_modules.clone(),
        schema_tool: std::env::var("CINCH_SCHEMA_TOOL").ok(),
        machine_inspect_only: false,
        machine_trace_query: None,
        meta_plugins,
        root_package,
        module_owners: project.owner.clone(),
        is_root_target: true,
        active_meta_uses: HashMap::new(),
        run_meta_tests: true,
        linked_only: Default::default(),
        captured_meta_diagnostics: None,
        demand_elab_info: false,
        demand_core_tables: Default::default(),
    };
    let (_program, _ifaces, report, _) = check::check_program_multi_full_with_preludes(
        &prelude.modules,
        &modules,
        &hashes,
        &scx,
        &adapters,
        profile,
        &project.module_preludes,
    )?;
    Ok(report.meta_tests)
}

/// The base prelude family and one user source parsed against it:
/// the prelude modules in dependency order (the facade last), any
/// on-demand stdlib modules imported by `user_src`, the user source's
/// modules, and the user modules' staging facts.
fn parse_family_and_user(
    adapters: &[crate::interface::WitAdapter],
    user_src: &str,
    user_file: &str,
    scx: &mut StagingCx,
    profile: &crate::core::TargetProfile,
) -> Result<(
    PreludeSources,
    crate::parser::ParsedModules,
    HashMap<String, String>,
)> {
    let prelude = parse_prelude(adapters)?;
    let mut fixities = prelude.fixities.clone();
    let mut exported_fixities = prelude.exported_fixities.clone();
    let mut hashes = HashMap::new();
    let mut files = HashMap::new();
    let mut extra_stdlib_modules: Vec<crate::ast::Module> = Vec::new();

    // A caller of check_sources_with can supply already checked packages.
    // Reconstruct their headers just as the project driver does. Interface
    // metadata alone cannot supply ordinary import bindings.
    let mut supplied = scx.imported.values().collect::<Vec<_>>();
    supplied.sort_by_key(|iface| &iface.module);
    for iface in supplied {
        let Some(header) = decode_imported_header(iface).map_err(Error::plain)? else { continue };
        let table = exported_fixity_table(iface)?;
        fixities.insert(iface.module.clone(), table.clone());
        exported_fixities.insert(iface.module.clone(), table);
        hashes.insert(iface.module.clone(), iface.source_hash.clone());
        files.insert(iface.module.clone(), iface.module.clone());
        extra_stdlib_modules.push(header);
    }

    // Load any non-prelude `cinch/stdlib` modules imported by `user_src`
    // (and their transitive non-prelude stdlib closure) on demand in
    // deterministic topological order.
    let user_root = derive_root_module_name(Path::new(user_file), None, None);
    if let Ok(scanned) = scan_file_with_root(user_src, user_file, &user_root, profile) {
        let user_declared: HashSet<&str> = scanned
            .modules
            .iter()
            .map(|(m, _)| m.as_str())
            .collect();
        let prelude_names: HashSet<&str> = prelude
            .modules
            .iter()
            .map(|m| m.name.text.as_str())
            .collect();
        let mut needed: Vec<String> = Vec::new();
        for (_, imps) in &scanned.modules {
            for (imp, _) in imps {
                if !prelude_names.contains(imp.as_str())
                    && !user_declared.contains(imp.as_str())
                    && !needed.contains(imp)
                {
                    needed.push(imp.clone());
                }
            }
        }
        if !needed.is_empty() {
            let stdlib_map = stdlib_module_map(&TargetFacts::of(profile))?;
            if !stdlib_map.is_empty() {
                let mut visiting: HashSet<String> = HashSet::new();
                let mut visited: HashSet<String> = HashSet::new();
                let mut ordered: Vec<(String, String, String, Vec<lexer::Token>)> = Vec::new();

                #[allow(clippy::too_many_arguments)]
                fn visit_stdlib(
                    name: &str,
                    stdlib_map: &HashMap<String, PathBuf>,
                    prelude_names: &HashSet<&str>,
                    user_declared: &HashSet<&str>,
                    profile: &crate::core::TargetProfile,
                    visiting: &mut HashSet<String>,
                    visited: &mut HashSet<String>,
                    ordered: &mut Vec<(String, String, String, Vec<lexer::Token>)>,
                ) -> Result<()> {
                    if visited.contains(name)
                        || visiting.contains(name)
                        || prelude_names.contains(name)
                        || user_declared.contains(name)
                    {
                        return Ok(());
                    }
                    let Some(path) = stdlib_map.get(name) else {
                        return Ok(());
                    };
                    visiting.insert(name.to_string());
                    let file_key = path.display().to_string();
                    let src = std::fs::read_to_string(path)
                        .map_err(|e| Error::plain(format!("{file_key}: {e}")))?;
                    let tokens = source_tokens(&src, &file_key)?;
                    let scanned = scan_source_tokens_opts(&tokens, name, false, profile);
                    for (_, imps) in &scanned.modules {
                        for (imp, _) in imps {
                            visit_stdlib(
                                imp,
                                stdlib_map,
                                prelude_names,
                                user_declared,
                                profile,
                                visiting,
                                visited,
                                ordered,
                            )?;
                        }
                    }
                    visiting.remove(name);
                    visited.insert(name.to_string());
                    ordered.push((name.to_string(), file_key, src, tokens));
                    Ok(())
                }

                for imp in &needed {
                    visit_stdlib(
                        imp,
                        &stdlib_map,
                        &prelude_names,
                        &user_declared,
                        profile,
                        &mut visiting,
                        &mut visited,
                        &mut ordered,
                    )?;
                }

                for (mod_name, file_key, src, tokens) in ordered {
                    let parsed = parse_source_tokens_with_root_opts(
                        &tokens,
                        &file_key,
                        &mod_name,
                        false,
                        &prelude.base,
                        &exported_fixities,
                    )?;
                    let digest = crate::interface::content_hash(&src);
                    for (m, f) in parsed.fixities {
                        fixities.insert(m, f);
                    }
                    for (m, f) in parsed.exported_fixities {
                        exported_fixities.insert(m, f);
                    }
                    for m in &parsed.modules {
                        hashes.insert(m.name.text.clone(), digest.clone());
                        files.insert(m.name.text.clone(), file_key.clone());
                        // A toolchain stdlib module is a dependency: its
                        // diagnostics and provenance name its place in the
                        // base package, not this machine's install path.
                        let display = base_module_display(&m.name.text);
                        scx.display_files.insert(m.name.text.clone(), display.clone());
                        scx.provenance_files.insert(m.name.text.clone(), display);
                    }
                    extra_stdlib_modules.extend(parsed.modules);
                }
            }
        }
    }

    // The user source parses against the facade's base table plus every
    // loaded prelude and stdlib module's own fixity table: an operator's
    // fixity is part of the module that declares it, so importing a module
    // supplies its fixities exactly as it supplies its names.
    let mut user = parse_source(
        user_src,
        user_file,
        &prelude.base,
        &exported_fixities,
    )?;
    for (m, f) in &user.fixities {
        fixities.insert(m.clone(), f.clone());
    }
    let user_hash = crate::interface::content_hash(user_src);
    for m in &user.modules {
        hashes.insert(m.name.text.clone(), user_hash.clone());
        files.insert(m.name.text.clone(), user_file.to_string());
    }
    // The base prelude witnesses its own sources as well.
    for (name, hash) in family_source_hashes() {
        let file = base_module_display(&name);
        hashes.entry(name.clone()).or_insert(hash);
        files.entry(name).or_insert(file);
    }
    scx.fixities = fixities;
    scx.files = files;
    scx.entry_modules = user.modules.iter().map(|m| m.name.text.clone()).collect();
    if !extra_stdlib_modules.is_empty() {
        extra_stdlib_modules.append(&mut user.modules);
        user.modules = extra_stdlib_modules;
    }
    Ok((prelude, user, hashes))
}

/// [`check_sources`] under an explicit target profile (the `Usize`
/// width, `eval` admission and feature assumptions key on the target:
/// primitive types specification section 2, supercompilation and JIT
/// specification section 7).
pub fn check_sources_profile(
    user_src: &str,
    user_file: &str,
    profile: &crate::core::TargetProfile,
) -> Result<crate::core::Program> {
    let adapters = wit_for_source(Path::new(user_file))?;
    let mut scx = StagingCx::default();
    let (prelude, user, hashes) = parse_family_and_user(&adapters, user_src, user_file, &mut scx, profile)?;
    let (program, _ifaces, _report, _) = check::check_program_multi_full(
        &prelude.modules,
        &user.modules,
        &hashes,
        &scx,
        &adapters,
        profile,
    )?;
    Ok(program)
}

/// Check the ordinary real source closure once and retain its original typed
/// tables for implementation-attached assertions. Ordinary compilation above
/// does not enable or populate this optional authority.
pub fn check_sources_profile_with_source(
    user_src: &str,
    user_file: &str,
    profile: &crate::core::TargetProfile,
) -> Result<crate::source_carriers::CheckedSourceProgram> {
    let edits = BTreeMap::from([(user_file.to_owned(), user_src.to_owned())]);
    check_project_sources_profile_with_source(Path::new(user_file), &edits, profile)
}

/// Retain the actual checked dependency closure with the ordinary resolver's
/// source-input overrides, including immutable source snapshots used by callers.
pub fn check_project_sources_profile_with_source(
    path: &Path,
    source_edits: &BTreeMap<String, String>,
    profile: &crate::core::TargetProfile,
) -> Result<crate::source_carriers::CheckedSourceProgram> {
    check_project_with(path, profile, Some(source_edits),
        |prelude, modules, hashes, scx, adapters, profile, module_preludes|
            check::check_program_multi_full_with_preludes_source(prelude, modules,
                hashes, scx, adapters, profile, module_preludes)
                .map(|(program, _, _, _)| program))
}

/// Check original source overrides without requesting retained proof metadata.
pub fn check_project_sources_profile(
    path: &Path,
    source_edits: &BTreeMap<String, String>,
    profile: &crate::core::TargetProfile,
) -> Result<crate::core::Program> {
    check_project_with(path, profile, Some(source_edits),
        |prelude, modules, hashes, scx, adapters, profile, module_preludes|
            check::check_program_with_interface_hashes(prelude, modules, hashes, scx,
                adapters, profile, module_preludes).map(|(program, _, _, _)| program))
}

/// Resolve the exact ordinary project input closure, without typechecking or
/// inventing an alternate import graph. The original source buffers move out
/// once so another selected frontend can consume these same input bytes.
pub fn project_source_inputs_profile(
    path: &Path,
    source_edits: &BTreeMap<String, String>,
    profile: &crate::core::TargetProfile,
) -> Result<(PathBuf, HashMap<String, String>)> {
    let project = load_project_for(path, &crate::core::BuildProfiles::of_target(profile),
        None, Some(source_edits), false)?;
    Ok((path.to_owned(), project.sources))
}


/// [`check_sources`] with an explicit staging context (mode, work
/// directory, captured inputs) for compile-time I/O.
pub fn check_sources_with(
    user_src: &str,
    user_file: &str,
    scx: &mut StagingCx,
) -> Result<crate::core::Program> {
    let adapters = wit_for_source(Path::new(user_file))?;
    let (prelude, user, hashes) = parse_family_and_user(
        &adapters,
        user_src,
        user_file,
        scx,
        &crate::core::TargetProfile::native(),
    )?;
    let (program, _ifaces, _report, _) = check::check_program_multi_full(
        &prelude.modules,
        &user.modules,
        &hashes,
        scx,
        &adapters,
        &crate::core::TargetProfile::native(),
    )?;
    Ok(program)
}

/// [`check_sources`] that also returns the per-module interfaces (the
/// `.cinchif` compatibility evidence and contract projection that the
/// "checked against" chain reads; runtime evolution specification
/// section 11).
pub fn check_sources_ifaces(
    user_src: &str,
    user_file: &str,
) -> Result<(crate::core::Program, Vec<crate::interface::Iface>)> {
    let adapters = wit_for_source(Path::new(user_file))?;
    let mut scx = StagingCx::default();
    let (prelude, user, hashes) = parse_family_and_user(
        &adapters,
        user_src,
        user_file,
        &mut scx,
        &crate::core::TargetProfile::native(),
    )?;
    let (program, ifaces, _report, _) = check::check_program_multi_full(
        &prelude.modules,
        &user.modules,
        &hashes,
        &scx,
        &adapters,
        &crate::core::TargetProfile::native(),
    )?;
    Ok((program, ifaces))
}

/// Like [`check_sources_ifaces`] but also returns [`crate::check::StageReport`].
pub fn check_sources_full_report(
    user_src: &str,
    user_file: &str,
) -> Result<(
    crate::core::Program,
    Vec<crate::interface::Iface>,
    crate::check::StageReport,
)> {
    let adapters = wit_for_source(Path::new(user_file))?;
    let mut scx = StagingCx::default();
    let (prelude, user, hashes) = parse_family_and_user(
        &adapters,
        user_src,
        user_file,
        &mut scx,
        &crate::core::TargetProfile::native(),
    )?;
    let (program, ifaces, report, _) = check::check_program_multi_full(
        &prelude.modules,
        &user.modules,
        &hashes,
        &scx,
        &adapters,
        &crate::core::TargetProfile::native(),
    )?;
    Ok((program, ifaces, report))
}

/// Read binary `CINCHPK1` `.cpk` interfaces from disk.
pub fn read_package_interfaces(
    cpk_path: &Path,
) -> Result<Vec<(crate::interface::Iface, String)>> {
    crate::package_interfaces::read_interfaces(cpk_path)
}

/// [`check_sources_ifaces`] for one compile target: the interfaces record
/// the target's view of each module, so a conditional import that the
/// profile does not select is absent from the import list rather than
/// recorded as a dependency (modules specification section 11).
pub fn check_sources_profile_ifaces(
    user_src: &str,
    user_file: &str,
    profile: &crate::core::TargetProfile,
) -> Result<(crate::core::Program, Vec<crate::interface::Iface>)> {
    let adapters = wit_for_source(Path::new(user_file))?;
    let mut scx = StagingCx::default();
    let (prelude, user, hashes) = parse_family_and_user(&adapters, user_src, user_file, &mut scx, profile)?;
    let (program, ifaces, _report, _) = check::check_program_multi_full(
        &prelude.modules,
        &user.modules,
        &hashes,
        &scx,
        &adapters,
        profile,
    )?;
    Ok((program, ifaces))
}

fn clang() -> String {
    std::env::var("CINCH_CLANG").unwrap_or_else(|_| "clang".to_string())
}

/// The advisory lock guarding the runtime staticlib: held exclusively
/// while the archive is rebuilt, shared while a link reads it. Cargo
/// replaces `libcinchruntime.a` in place, so without it two `cinch`
/// processes (parallel test binaries, sibling builds) race a rebuild
/// against a link and clang reads a truncated archive, failing with no
/// diagnostic of its own.
fn runtime_lock(shared: bool) -> Option<std::fs::File> {
    let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("runtime");
    let dir = runtime.join("target");
    std::fs::create_dir_all(&dir).ok()?;
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join(".cinch-runtime.lock"))
        .ok()?;
    let held = if shared {
        file.lock_shared()
    } else {
        file.lock()
    };
    // A filesystem without advisory locking still builds and links, just
    // without the cross-process guarantee.
    held.ok()?;
    Some(file)
}

fn runtime_archive_fresh(runtime: &Path, archive: &Path) -> bool {
    let Ok(built) = std::fs::metadata(archive).and_then(|m| m.modified()) else {
        return false;
    };
    let mut pending = vec![runtime.join("src"), runtime.join("Cargo.toml")];
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            if let Ok(entries) = std::fs::read_dir(path) {
                pending.extend(entries.flatten().map(|entry| entry.path()));
            }
        } else if std::fs::metadata(path).and_then(|m| m.modified()).is_ok_and(|m| m > built) {
            return false;
        }
    }
    true
}

// Active links hold a shared lock. A fresh archive can be used by all of
// them concurrently. Recheck after acquiring a writer lock because another
// process may have finished the rebuild while this process was waiting.
fn runtime_fresh_for_readers(runtime: &Path, archive: &Path) -> bool {
    let _reader = runtime_lock(true);
    runtime_archive_fresh(runtime, archive)
}

#[cfg(feature = "jit")]
pub(crate) fn ensure_runtime_dylib() -> Result<std::path::PathBuf> {
    let archive = ensure_runtime()?;
    let dir = archive
        .parent()
        .ok_or_else(|| Error::plain("runtime archive has no parent directory"))?;
    let dylib = dir.join(format!(
        "libcinchruntime.{}",
        std::env::consts::DLL_EXTENSION
    ));
    if dylib.exists() {
        return Ok(dylib);
    }
    let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("runtime");
    // The same profile as the archive beside it, or the library would land
    // in another directory.
    let status = std::process::Command::new("cargo")
        .args(["build", "--release", "--manifest-path"])
        .arg(runtime.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(runtime.join("target"))
        .status()
        .map_err(|e| Error::plain(format!("failed to build the runtime shared library: {e}")))?;
    if !status.success() || !dylib.exists() {
        return Err(Error::plain(
            "libcinchruntime shared library was not produced",
        ));
    }
    Ok(dylib)
}

/// The host runtime archive every native link uses, rebuilt when a runtime
/// source is newer. It is always the release profile: generated code calls
/// the runtime for every allocation, free and count slow path, and the
/// unoptimised build costs an order of magnitude on each (an allocation was
/// about 1,800 instructions against about 120, design/cps-optimisation.md).
/// The bootstrap ladder links the same profile.
pub(crate) fn ensure_runtime() -> Result<std::path::PathBuf> {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let runtime = manifest_dir.join("runtime");
    let release = runtime.join("target/release/libcinchruntime.a");
    if runtime_fresh_for_readers(&runtime, &release) {
        return Ok(release);
    }
    let _writer = runtime_lock(false);
    if runtime_archive_fresh(&runtime, &release) {
        return Ok(release);
    }
    let repo = manifest_dir.parent().ok_or_else(|| Error::plain("seed package has no repository root"))?;
    let sources = captured_runtime_sources(repo).map_err(Error::plain)?;
    cinch_bootstrap::runtime_build::build_native_runtime(repo, &sources,
        &runtime_build_profile(&crate::core::TargetProfile::native()), &release)
        .map_err(Error::plain)?;
    if release.exists() {
        Ok(release)
    } else {
        Err(Error::plain(
            "libcinchruntime.a not found after building the runtime",
        ))
    }
}

/// How a link reaches a runnable artifact, which is decided by what the
/// target provides underneath the program.
#[derive(Clone, Copy, Default)]
enum LinkFlavor<'a> {
    /// The host's own target: clang's default triple, the runtime archive
    /// built here, and the platform's system libraries.
    #[default]
    Host,
    /// Another target with a C library: clang's driver links it, so it
    /// needs the triple and the runtime archive built for that target.
    Cross(&'a str),
    /// A freestanding target (no C library, no start files). clang's
    /// driver has nothing to find there: it would ask for `crt1.o` and
    /// `-lc`, and `wasm32-unknown-unknown` has neither. clang therefore
    /// only assembles the module and the target's own linker links it.
    Freestanding(&'a str),
}

/// Where a link's two target-dependent inputs come from: the cinch
/// runtime archive, and the triple the assembler and linker build for.
/// The host's own target needs neither spelled out (the archive is built
/// here, and clang's default is the host), and a foreign target needs
/// both. `opt_level` is the `--opt-level` clang optimizes the program at.
#[derive(Clone, Copy, Default)]
struct LinkTarget<'a> {
    /// Which of the three links this is.
    flavor: LinkFlavor<'a>,
    /// `--runtime-archive`: the archive built for the target.
    archive: Option<&'a Path>,
    /// `-O<n>` for clang; 0 is clang's own default and is not spelled.
    opt_level: u8,
    shared: bool,
    /// Drop the unreferenced code of linked objects even when the program
    /// is not optimized: set when the base artifact's object is linked, so
    /// an executable keeps only the base units it reaches.
    dead_strip: bool,
}

/// Does this target have a C library and start files under it? A target
/// without either cannot use clang's driver to link, because the driver's
/// last step is to find the C runtime, and the honest report of that
/// absence is a different link rather than an error about `crt1.o`.
fn is_freestanding(profile: &crate::core::TargetProfile) -> bool {
    matches!(profile.arch.as_str(), "wasm32" | "wasm64") && profile.libc == "none"
}

/// The link inputs one compile needs: a foreign target hands clang its
/// triple and takes its runtime archive from `--runtime-archive`, and the
/// host's own target keeps the archive built here and clang's default.
fn link_target<'a>(
    profile: &'a crate::core::TargetProfile,
    opts: &'a DriverOptions,
) -> LinkTarget<'a> {
    let opt_level = opts.opt_level.unwrap_or(0);
    let flavor = if is_freestanding(profile) {
        LinkFlavor::Freestanding(profile.triple.as_str())
    } else if is_foreign(profile) {
        LinkFlavor::Cross(profile.triple.as_str())
    } else {
        LinkFlavor::Host
    };
    LinkTarget {
        flavor,
        archive: opts.runtime_archive.as_deref(),
        opt_level,
        shared: opts.shared,
        dead_strip: false,
    }
}

/// Check whether this host can run the selected target with the supplied arguments.
pub fn check_execution_target(mode: Mode, profile: &crate::core::TargetProfile, program_args: &[String]) -> Result<()> {
    // `run` builds a binary and executes it here, so a program for
    // another target has nothing to run on: refuse before any work
    // instead of failing later inside the linker or, worse, executing a
    // foreign binary the host cannot start. A freestanding Wasm module is
    // the exception, and only because the host can carry it: Node loads
    // the module and calls its `main`, which is the entry a freestanding
    // module has instead of a process.
    if mode == Mode::Run && is_foreign(profile) && !is_freestanding(profile) {
        let host = crate::core::TargetProfile::native();
        return Err(Error::plain(format!(
            "target `{}`: `run` executes the program on this host, whose target is `{}`, and \
             a binary built for `{}` does not run here; use `cinch build --target {} \
             --runtime-archive <path>` and copy the artifact to the target",
            profile.triple, host.triple, profile.triple, profile.triple
        )));
    }
    // A Wasm module has no command line and no process, so `run` refuses
    // the words it could not deliver rather than dropping them.
    if mode == Mode::Run && is_freestanding(profile) && !program_args.is_empty() {
        return Err(Error::plain(format!(
            "target `{}`: a freestanding Wasm module has no command line, so `run` cannot pass \
             {} program argument{}; pass them to the host that loads the module instead",
            profile.triple,
            program_args.len(),
            if program_args.len() == 1 { "" } else { "s" }
        )));
    }
    Ok(())
}

/// Link an already emitted LLVM module with its selected library object.
/// Both self-hosted and native frontends use the target's normal system linker.
pub fn link_emitted_ir(ir: &Path, out: &Path, library: &str, profile: &crate::core::TargetProfile, opts: &DriverOptions) -> Result<()> {
    link_for(ir, out, &[library], &LinkPlan::default(), &link_target(profile, opts))
}

/// [`link`] for an explicit target: the form `build` uses when
/// `--target` names something other than the host, and `emit-object`
/// uses to assemble the target's own objects.
fn link_for(
    ir_path: &Path,
    out: &Path,
    objects: &[&str],
    plan: &LinkPlan,
    target: &LinkTarget<'_>,
) -> Result<()> {
    if let LinkFlavor::Freestanding(triple) = target.flavor {
        return link_freestanding(ir_path, out, objects, plan, triple, target);
    }
    // Never truncate a library mapped by a running editor or game. Link next
    // to the destination, then replace the directory entry atomically.
    let shared_stage = if target.shared {
        Some(tempfile::Builder::new().prefix(".cinch-link-").tempdir_in(out.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new(".")))
            .map_err(|e| Error::plain(format!("cannot stage shared library: {e}")))?)
    } else { None };
    let staged_out = shared_stage.as_ref().map(|dir| dir.path().join("library"));
    let link_out = staged_out.as_deref().unwrap_or(out);
    let mut cmd = std::process::Command::new(clang());
    cmd.arg(ir_path);
    if target.shared {
        cmd.arg("-fPIC");
        let darwin = match target.flavor {
            LinkFlavor::Cross(triple) => triple.contains("darwin"),
            _ => cfg!(target_os = "macos"),
        };
        cmd.arg(if darwin { "-dynamiclib" } else { "-shared" });
        if darwin {
            let name = out.file_name().ok_or_else(|| Error::plain("a shared library needs a filename"))?.to_string_lossy();
            cmd.arg("-Xlinker").arg("-install_name").arg("-Xlinker").arg(format!("@rpath/{name}"));
        }
        if !darwin {
            // Keep each extension's runtime/layout table private, even when
            // multiple Cinch libraries are loaded into the same host.
            cmd.args(["-Wl,-Bsymbolic", "-Wl,--exclude-libs,ALL", "-Wl,-z,defs"]);
        }
    }

    if target.opt_level > 0 {
        cmd.arg(format!("-O{}", target.opt_level));
    }
    if target.opt_level > 0 || target.dead_strip {
        if !target.shared {
            let darwin = match target.flavor {
                LinkFlavor::Cross(triple) => triple.contains("darwin"),
                _ => cfg!(target_os = "macos"),
            };
            let linux_gc = match target.flavor {
                LinkFlavor::Cross(triple) => triple_components(triple).is_some_and(|(_, os, _)| os == "linux"),
                _ => cfg!(target_os = "linux"),
            };
            if darwin {
                cmd.arg("-Wl,-dead_strip");
            } else if linux_gc {
                cmd.args(["-ffunction-sections", "-fdata-sections", "-Wl,--gc-sections"]);
            }
        }
    }
    for o in objects {
        cmd.arg(o);
    }
    // The archive and, for the host, the shared lock that keeps a rebuild
    // from truncating it under this link. A cross link reads an archive
    // the caller produced, so it takes no lock.
    let _guard;
    match target.flavor {
        LinkFlavor::Host => {
            if let Some(archive) = target.archive {
                cmd.arg(cross_runtime(&crate::core::TargetProfile::native().triple, Some(archive))?);
                _guard = None;
            } else {
                cmd.arg(ensure_runtime()?);
                _guard = runtime_lock(true);
            }
        }
        LinkFlavor::Cross(triple) => {
            cmd.arg(cross_runtime(triple, target.archive)?);
            cmd.arg("-target").arg(triple);
            _guard = None;
        }
        // Returned above: clang's driver is not what links this one.
        LinkFlavor::Freestanding(_) => unreachable!("the freestanding link returns before this"),
    }
    cmd.arg("-o").arg(link_out);
    for word in plan.words() {
        cmd.arg(word);
    }
    // The linked static runtime needs the target's system libraries.
    let linux = match target.flavor {
        LinkFlavor::Cross(triple) => triple_components(triple).is_some_and(|(_, os, _)| os == "linux"),
        _ => cfg!(target_os = "linux"),
    };
    if linux {
        cmd.args(["-ldl", "-lpthread", "-lm"]);
    }
    let output = cmd
        .output()
        .map_err(|e| Error::plain(format!("failed to run {}: {e}", clang())))?;
    if !output.status.success() {
        // clang's own diagnostic is the whole story of a link failure
        // (an undefined symbol, a missing object); without it the error
        // reads as a truncated sentence.
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.trim();
        // A cross link has one more requirement the caller has to
        // supply: an assembler and linker for the target. Naming it here
        // is what turns clang's "unable to create target" or its
        // truncated ELF complaint into an instruction.
        let hint = match target.flavor {
            LinkFlavor::Cross(triple) => format!(
                "\ncross linking for `{triple}` also needs a linker that produces that \
                 target's objects; CINCH_CLANG names a clang that has one (this run used `{}`)",
                clang()
            ),
            _ => String::new(),
        };
        // An old clang fails on the IR's first newer attribute with a
        // parse error that reads like corrupt IR; the version is asked for
        // only now, so a working link never pays for the probe.
        let version = match clang_major() {
            Ok((name, Some(major))) if major < CLANG_MIN_MAJOR => format!(
                "\n`{name}` reports clang {major}, and the emitted IR needs clang {CLANG_MIN_MAJOR} \
                 or newer; CINCH_CLANG names the clang to use"
            ),
            _ => String::new(),
        };
        let hint = format!("{hint}{version}");
        return Err(Error::plain(format!(
            "{} failed to link {}{}{hint}",
            clang(),
            ir_path.display(),
            if detail.is_empty() {
                String::new()
            } else {
                format!(": {detail}")
            }
        )));
    }
    if let Some(staged) = staged_out {
        std::fs::rename(&staged, out).map_err(|e| Error::plain(format!("cannot publish shared library {}: {e}", out.display())))?;
    }
    Ok(())
}

/// The oldest clang whose LLVM reads the IR cinch emits. The floor is set
/// by `range(...)` return attributes on the units whose result is known to
/// be a small integer, which LLVM 19 is the first release to parse: an
/// older clang reports `expected type` on the first one, which reads like
/// corrupt IR rather than an old assembler.
///
/// Every other attribute is spelled so the whole range from this floor to
/// current LLVM reads it. A borrowed pointer is `nocapture`, not
/// `captures(none)`: 19 rejects the newer spelling, 20 reads both, and 21
/// onwards upgrades `nocapture` to `captures(none)` as it parses
/// (`LLParser`'s `kw_nocapture` case), so the one spelling means the same
/// fact on every version.
pub const CLANG_MIN_MAJOR: u32 = 19;

/// The clang the build assembles and links with, and the major version it
/// reported. `CINCH_CLANG` still names the compiler; this only reads the
/// version back so a refusal can name the compiler it found.
pub fn clang_major() -> Result<(String, Option<u32>)> {
    let clang = clang();
    let output = std::process::Command::new(&clang)
        .arg("-dM")
        .arg("-E")
        .arg("-x")
        .arg("c")
        .arg(if cfg!(windows) { "NUL" } else { "/dev/null" })
        .output()
        .map_err(|e| Error::plain(format!(
            "assembling needs clang, and `{clang}` did not run: {e}; \
             CINCH_CLANG names the clang to use"
        )))?;
    let text = String::from_utf8_lossy(&output.stdout);
    let major = text
        .lines()
        .find_map(|line| line.strip_prefix("#define __clang_major__ "))
        .and_then(|value| value.trim().parse().ok());
    Ok((clang, major))
}

/// Link a freestanding target: clang assembles the module, and the
/// target's own linker links the object with the runtime archive.
///
/// The split is forced by what the target has. clang's driver finishes
/// every link by finding the C runtime (`crt1.o`, `-lc`), and a
/// freestanding target has none, so asking the driver to link reports a
/// missing C library that no flag can supply. Assembling is a different
/// question: the module is self-contained, and clang is the only tool
/// that reads it.
///
/// `wasm-ld` is found the way clang's driver finds it: beside clang when
/// the toolchain ships one (`-print-prog-name` answers a path), and
/// otherwise on `PATH`. A missing linker is refused by name with the
/// three ways to supply one, because the alternative is clang's
/// `posix_spawn failed` with no hint of what was missing.
fn link_freestanding(
    ir_path: &Path,
    out: &Path,
    objects: &[&str],
    plan: &LinkPlan,
    triple: &str,
    target: &LinkTarget<'_>,
) -> Result<()> {
    let (clang, major) = clang_major()?;
    if let Some(major) = major {
        if major < CLANG_MIN_MAJOR {
            return Err(Error::plain(format!(
                "target `{triple}`: `{clang}` reports clang {major}, and assembling the emitted \
                 module needs clang {CLANG_MIN_MAJOR} or newer, because the IR carries \
                 `range(...)` attributes that older LLVM rejects as `expected type`; \
                 CINCH_CLANG names a newer clang"
            )));
        }
    }
    let archive = cross_runtime(triple, target.archive)?;
    // The object clang assembles: beside the output, so a build directory
    // keeps the pair and a scratch directory takes both away.
    let object = out.with_extension("o");
    let mut assemble = std::process::Command::new(&clang);
    assemble.arg(ir_path);
    if target.opt_level > 0 {
        assemble.arg(format!("-O{}", target.opt_level));
    }
    assemble
        .arg("-target")
        .arg(triple)
        .arg("-c")
        .arg("-o")
        .arg(&object);
    let output = assemble
        .output()
        .map_err(|e| Error::plain(format!("failed to run {clang}: {e}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(Error::plain(format!(
            "{clang} failed to assemble {} for `{triple}`: {}",
            ir_path.display(),
            stderr.trim()
        )));
    }
    let linker = freestanding_linker(&clang)?;
    let mut link = std::process::Command::new(&linker);
    // A freestanding module has no `_start`, so the linker must not look
    // for one, and nothing else exports the program's entry points, so
    // the module exports them all.
    if triple_components(triple).is_some_and(|(arch, _, _)| arch == "wasm64") {
        link.arg("-mwasm64");
    }
    link.arg("--no-entry").arg("--export-all");
    link.arg(&object);
    for o in objects {
        link.arg(o);
    }
    link.arg(&archive);
    link.arg("-o").arg(out);
    for word in plan.words() {
        link.arg(word);
    }
    let output = link
        .output()
        .map_err(|e| Error::plain(format!("failed to run {}: {e}", linker.display())))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(Error::plain(format!(
            "{} failed to link {} for `{triple}`: {}",
            linker.display(),
            ir_path.display(),
            stderr.trim()
        )));
    }
    // The object is an intermediate of the link, and the IR beside it is
    // the build's own record; a `build` keeps the IR and drops the object.
    let _ = std::fs::remove_file(&object);
    Ok(())
}

/// The JavaScript a freestanding `run` executes the module with: load the
/// bytes, instantiate with no imports satisfied, call the module's `main`,
/// and exit with what it returned.
///
/// The module's imports are its host boundary. A freestanding target
/// answers every operating-system call itself (`ENOSYS`), so a program
/// that runs at all imports nothing, and one that does import something is
/// asking for a host the target does not promise. Naming the import is the
/// honest answer there: a stub that returned a plausible value would run
/// the program against a machine that does not exist.
const WASM_HOST_JS: &str = r#"import fs from 'node:fs';
const module = await WebAssembly.compile(fs.readFileSync(process.argv[2]));
const imports = {};
for (const want of WebAssembly.Module.imports(module)) {
  if (want.kind !== 'function') {
    console.error(`cinch: the module imports ${want.module}.${want.name} (${want.kind}), which a freestanding target does not provide`);
    process.exit(70);
  }
  imports[want.module] ??= {};
  imports[want.module][want.name] = (...args) => {
    console.error(`cinch: the module called ${want.module}.${want.name}(${args.join(', ')}), which a freestanding target does not provide`);
    process.exit(70);
  };
}
const instance = await WebAssembly.instantiate(module, imports);
const main = instance.exports.main;
if (typeof main !== 'function') {
  console.error('cinch: the module exports no main');
  process.exit(70);
}
process.exit(main());
"#;

/// Execute a freestanding Wasm module under Node, which is the host that
/// runs one on this machine. The exit status is the module's `main`
/// result, so a program's exit code means here what it means natively.
pub fn run_wasm_module(module: &Path, profile: &crate::core::TargetProfile) -> Result<i32> {
    let node = std::env::var("CINCH_NODE").unwrap_or_else(|_| "node".to_string());
    let host = module.with_extension("host.mjs");
    std::fs::write(&host, WASM_HOST_JS)
        .map_err(|e| Error::plain(format!("{}: {e}", host.display())))?;
    let output = std::process::Command::new(&node)
        .arg(&host)
        .arg(module)
        .output()
        .map_err(|e| Error::plain(format!(
            "target `{}`: `run` executes a freestanding module under Node, and `{node}` did not \
             run: {e}; CINCH_NODE names the Node executable",
            profile.triple
        )))?;
    // Node's own diagnostics (a trap, a refused import) are the reason the
    // program did not produce a status, so they are the message.
    let stderr = String::from_utf8_lossy(&output.stderr);
    if !stderr.trim().is_empty() {
        eprint!("{stderr}");
    }
    match output.status.code() {
        Some(code) => Ok(code),
        None => Err(Error::plain(format!(
            "target `{}`: `{node}` did not report an exit status for {}",
            profile.triple,
            module.display()
        ))),
    }
}

/// The linker a freestanding link uses, from `CINCH_WASM_LD` or the same
/// search clang's driver performs: the toolchain's own `wasm-ld` when
/// `-print-prog-name` answers a path, else `PATH`.
pub fn freestanding_linker(clang: &str) -> Result<PathBuf> {
    if let Some(named) = std::env::var_os("CINCH_WASM_LD").filter(|p| !p.is_empty()) {
        let named = PathBuf::from(named);
        if named.is_file() {
            return Ok(named);
        }
        return Err(Error::plain(format!(
            "CINCH_WASM_LD names {}, and that is not a file",
            named.display()
        )));
    }
    // A toolchain that ships the linker beside clang answers with a path.
    // One that does not answers the bare name, which is clang's way of
    // saying it expects the linker on `PATH`.
    if let Ok(output) = std::process::Command::new(clang)
        .arg("-print-prog-name=wasm-ld")
        .output()
    {
        if output.status.success() {
            let answer = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !answer.is_empty() && answer != "wasm-ld" && Path::new(&answer).is_file() {
                return Ok(PathBuf::from(answer));
            }
        }
    }
    if let Some(found) = search_path("wasm-ld") {
        return Ok(found);
    }
    Err(Error::plain(format!(
        "target wasm32-unknown-unknown: `{clang}` assembles the module, but no `wasm-ld` links \
         it; install LLVM's binary utilities so `wasm-ld` is on PATH (nixpkgs `llvmPackages.bintools` \
         provides it), or set CINCH_WASM_LD to a `wasm-ld`"
    )))
}

/// The first `name` on `PATH` that is a file, which is the search every
/// tool that execs by bare name performs.
fn search_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| candidate.is_file())
}

/// The runtime archive a freestanding target links, built here when
/// `--runtime-archive` does not name one.
///
/// The host archive is built on demand the same way (`ensure_runtime`),
/// and a freestanding build is a build of this same tree: the runtime
/// crate compiles for the target without a C toolchain under it, so the
/// compiler can produce the archive it is about to link rather than
/// telling the caller to run cargo first. A target whose Rust support is
/// not installed fails that build, and the flag remains the way to
/// supply an archive from elsewhere.
fn ensure_freestanding_runtime(triple: &str) -> Result<PathBuf> {
    let runtime = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("runtime");
    let target_dir = runtime.join("target");
    let archive = target_dir.join(triple).join("release/libcinchruntime.a");
    if runtime_fresh_for_readers(&runtime, &archive) {
        return Ok(archive);
    }
    let _writer = runtime_lock(false);
    if runtime_archive_fresh(&runtime, &archive) {
        return Ok(archive);
    }
    let status = std::process::Command::new("cargo")
        .args(["build", "--release", "--manifest-path"])
        .arg(runtime.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&target_dir)
        .arg("--target")
        .arg(triple)
        .status()
        .map_err(|e| Error::plain(format!(
            "target `{triple}`: building the runtime archive needs cargo, and it did not run: {e}"
        )))?;
    if !status.success() || !archive.exists() {
        return Err(Error::plain(format!(
            "target `{triple}`: building seed/runtime for `{triple}` failed; install that \
             Rust target (rustup target add {triple}) or pass --runtime-archive \
             <path>/libcinchruntime.a built for `{triple}`"
        )));
    }
    Ok(archive)
}

/// The runtime archive a cross link needs, from `--runtime-archive`: the
/// archive is read, required to be a static library, and its first
/// object is required to belong to the target's architecture. The host's
/// archive is the natural mistake here, and linking it would surface as
/// a pile of undefined `cinch_*` symbols instead of the one fact that
/// explains them.
fn cross_runtime(triple: &str, archive: Option<&Path>) -> Result<PathBuf> {
    // A freestanding target's archive is one this tree can build, so a
    // build without the flag produces it rather than refusing.
    let built;
    let path = match archive {
        Some(path) => path,
        None if triple_components(triple).is_some_and(|(arch, _, libc)| matches!(arch, "wasm32" | "wasm64") && libc == "none") => {
            built = ensure_freestanding_runtime(triple)?;
            &built
        }
        None => {
            return Err(Error::plain(format!(
                "target `{triple}`: a cross build links the compiler runtime built for that target, \
                 and none was named; pass --runtime-archive <path>/libcinchruntime.a built for \
                 `{triple}` (cargo build --manifest-path seed/runtime/Cargo.toml \
                 --target {triple} produces one)"
            )));
        }
    };
    let bytes = std::fs::read(path).map_err(|e| {
        Error::plain(format!(
            "--runtime-archive {}: {e}; a cross build for `{triple}` needs the runtime \
             archive built for that target",
            path.display()
        ))
    })?;
    if !bytes.starts_with(b"!<arch>\n") && !bytes.starts_with(b"!<thin>\n") {
        return Err(Error::plain(format!(
            "--runtime-archive {}: not a static library archive; a cross build for `{triple}` \
             needs libcinchruntime.a built for that target",
            path.display()
        )));
    }
    let expected = triple_components(triple).map(|(arch, _, _)| arch);
    if let (Some(expected), Some(found)) = (expected, first_object_arch(&bytes)) {
        let wasm_match = found == "wasm" && matches!(expected, "wasm32" | "wasm64");
        if found != expected && !wasm_match {
            return Err(Error::plain(format!(
                "--runtime-archive {}: its objects are {found}, not {expected}; a cross build \
                 for `{triple}` needs the runtime archive built for that target (cargo build \
                 --manifest-path seed/runtime/Cargo.toml --target {triple})",
                path.display()
            )));
        }
    }
    Ok(path.to_path_buf())
}

/// The architecture of a static archive's first object, spelled as the
/// triple table spells it. `None` when the bytes are not an archive of
/// objects this check understands, which the linker reports instead of
/// this guess.
fn first_object_arch(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"!<thin>\n") {
        // A thin archive holds references, not objects: nothing here to
        // read, and clang's own diagnostic covers it.
        return None;
    }
    if !bytes.starts_with(b"!<arch>\n") {
        return None;
    }
    let mut pos = 8;
    while pos + 60 <= bytes.len() {
        let header = bytes.get(pos..pos + 60)?;
        if &header[58..60] != b"`\n" {
            return None;
        }
        let name = std::str::from_utf8(&header[0..16]).ok()?.trim_end();
        let size: usize = std::str::from_utf8(&header[48..58])
            .ok()?
            .trim()
            .parse()
            .ok()?;
        let start = pos + 60;
        let end = start.checked_add(size)?;
        let member = bytes.get(start..end)?;
        // The two tables ar puts first: the symbol index and the long
        // name table.
        let table = name == "/" || name == "//" || name == "/SYM64/" || name.starts_with("__.SYMDEF");
        if !table {
            return object_arch(member);
        }
        pos = end + (size & 1);
    }
    None
}

/// Read the machine type and byte order from the object header.
fn object_arch(object: &[u8]) -> Option<&'static str> {
    // A Wasm module: the magic, the version, and nothing else that varies
    // by target (`wasm32` and `wasm64` share the `\0asm` header).
    if object.starts_with(b"\0asm") {
        return Some("wasm");
    }
    if object.starts_with(b"\x7fELF") && object.len() >= 20 {
        let class = object[4];
        let data = object[5];
        let machine = if data == 2 {
            u16::from_be_bytes([object[18], object[19]])
        } else {
            u16::from_le_bytes([object[18], object[19]])
        };
        return match (class, data, machine) {
            (2, 1, 62) => Some("x86_64"),
            (2, 1, 183) => Some("aarch64"),
            (2, 2, 21) => Some("powerpc64"),
            (2, 1, 21) => Some("powerpc64le"),
            (2, 1, 243) => Some("riscv64"),
            (2, 2, 22) => Some("s390x"),
            (2, 2, 8) => Some("mips64"),
            (2, 1, 8) => Some("mips64el"),
            (2, 1, 258) => Some("loongarch64"),
            (1, 1, 3) => Some("i386"),
            (1, 1, 40) => Some("arm"),
            (1, 2, 8) => Some("mips"),
            (1, 1, 8) => Some("mipsel"),
            _ => None,
        };
    }
    // MH_MAGIC_64 read on a little-endian host.
    if object.len() >= 8 && object.starts_with(b"\xcf\xfa\xed\xfe") {
        return match u32::from_le_bytes([object[4], object[5], object[6], object[7]]) {
            0x0100_0007 => Some("x86_64"),
            0x0100_000c => Some("aarch64"),
            _ => None,
        };
    }
    // COFF object file header (Windows MSVC): little-endian Machine field at bytes 0..2.
    if object.len() >= 20 {
        match u16::from_le_bytes([object[0], object[1]]) {
            0x8664 => return Some("x86_64"),
            0xaa64 => return Some("aarch64"),
            0x014c => return Some("i686"),
            _ => {}
        }
        // XCOFF64 (AIX powerpc64): big-endian magic 0x01f7.
        if u16::from_be_bytes([object[0], object[1]]) == 0x01f7 {
            return Some("powerpc64");
        }
    }
    None
}

/// [`link`] with extra objects (the C fixtures of the foreign binding
/// tests; foreign function interface specification section 7: the linker
/// checks the compatible symbols).
fn link_with(ir_path: &Path, out: &Path, objects: &[&str], plan: &LinkPlan) -> Result<()> {
    link_for(ir_path, out, objects, plan, &LinkTarget::default())
}

/// Create a fresh directory for one compiled test or run.
pub(crate) fn scratch_dir(tag: &str) -> Result<std::path::PathBuf> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let root = std::env::temp_dir();
    std::fs::create_dir_all(&root).map_err(|e| Error::plain(format!("{}: {e}", root.display())))?;
    let pid = std::process::id();
    loop {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = root.join(format!("cinch-{tag}-{pid}-{n}"));
        match std::fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(Error::plain(format!("{}: {e}", path.display()))),
        }
    }
}

/// The flags a compile takes that are neither a mode nor a profile.
/// Whether `CINCH_MODEL_FAIL_ON_CAPPED` is set to a truthy value (`1`/`true`/`yes`).
pub fn env_model_fail_on_capped() -> bool {
    matches!(
        std::env::var("CINCH_MODEL_FAIL_ON_CAPPED").ok().as_deref(),
        Some("1" | "true" | "TRUE" | "yes" | "YES")
    )
}

/// Diagnostic output format selected via `--format text|sarif`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OutputFormat {
    #[default]
    Text,
    Sarif,
}

/// How a build checks the dependencies it links as package objects
/// (design/interface-checking.md section 5.1). `Source` parses and checks
/// their sources; `Interface` checks the program against the packages'
/// compiled interfaces and never reads the dependencies' source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DependencyChecking {
    Source,
    #[default]
    Interface,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DriverOptions {
    /// Build a native shared library with load-time layout registration.
    pub shared: bool,
    /// Explicit native objects/archives linked into the artifact.
    pub native_objects: Vec<PathBuf>,

    /// Concrete representation variants demanded by a library consumer.
    /// Used only by `EmitObject`; an empty list preserves ordinary roots.
    pub object_roots: Vec<crate::specialize::ObjectRoot>,
    /// Omit standalone optimisation sidecars for the packed object.
    pub interface_package_only: bool,
    /// Omit automatic `cinch/stdlib` discovery during project source loading.
    pub no_stdlib_discovery: bool,
    /// An object-only module, stored in the native package ABI section.
    pub interface_package_private: Option<String>,
    /// `EmitObject` only: modules whose units this object defines. Every
    /// other module is an external dependency and is emitted as declarations,
    /// so separately produced package objects do not duplicate one another.
    /// Nonempty sets also select the installed package execution interface.
    /// Empty preserves the standalone whole-closure object.
    pub emit_modules: Vec<String>,
    /// `Build`/`Run`: separately produced dependency objects to link. Their
    /// recorded modules are excluded from emitted IR and resolved from the
    /// object at link time.
    pub package_objects: Vec<PathBuf>,
    /// Whether `package_objects` are checked from source or from their
    /// compiled interfaces.
    pub dependency_checking: DependencyChecking,
    /// `--lowering-scope`: how far lowering crosses module boundaries.
    /// Unset, a build that links `--package-object` artifacts defaults to
    /// `Whole` and every other build defaults to `Module`.
    pub lowering_scope: Option<crate::interface::LoweringScope>,
    /// Objects this build calls into but does not link (a package object's
    /// already-built dependencies): only their published lent conventions
    /// are read (`package_lent_modes`), and the object records the ones it
    /// used so its final link can check them.
    pub lent_objects: Vec<PathBuf>,
    /// `--rebuild`: rewrite the package-store entry for this compile's
    /// key even when the entry is intact and matches it, instead of
    /// leaving it alone. The compile path never fails over an entry's
    /// contents (it repairs anything that is not this compile's set, see
    /// `crate::store`), so this is the explicit way to force a rewrite,
    /// and the escape for an entry a consumer reported as corrupt.
    pub rebuild_store: bool,
    /// Native words the caller has already resolved for a package it is
    /// installing: merged over the lock's `native` records, so a package
    /// whose `pkgconfig` entries were just resolved can be built before
    /// its lock row exists. Only `cinch pkg` sets it.
    pub native_words: std::collections::BTreeMap<String, Vec<String>>,
    /// `--print-link-plan`: report every contribution to the final link
    /// with the package that asked for it (design/base-as-a-package.md
    /// section 4.3).
    pub print_link_plan: bool,
    /// `--allow-raw-link NAME`: consent to one package's raw link words
    /// for this build, the flag form of the root manifest's `raw_link`.
    pub allow_raw_link: Vec<String>,
    /// `--target <triple>`: the target to compile for. One of
    /// [`SUPPORTED_TARGETS`]; an unrecognised triple is refused with the
    /// list. `check` and `emit-ir` work for any of them on any host, a
    /// cross `build` needs `runtime_archive`, and `run` stays on the
    /// host's own target.
    pub target: Option<String>,
    /// `--runtime-archive <path>`: the compiler runtime archive
    /// (`libcinchruntime.a`) built for a foreign target. A cross build
    /// cannot link the host's archive, so the target's is supplied here;
    /// the archive is checked to be a static archive of the target's
    /// objects before the link starts.
    pub runtime_archive: Option<PathBuf>,
    /// `--opt-level <0..3>`: the optimization level clang assembles the
    /// emitted IR at. `None` takes the mode's default: 0 for `build` and
    /// `run` (fast compiles, as the test suites need), 2 for `emit-object`
    /// (a library object is assembled once and linked many times).
    pub opt_level: Option<u8>,
    /// `--target-version <version>`: the target platform version a
    /// package's `os_version` conditions are evaluated against. It is an
    /// explicit parameter rather than the host's version, because a
    /// host-derived value makes the lock machine-specific.
    pub target_version: Option<String>,
    /// `--dump-core=<stage>`: after the pipeline point that stage names,
    /// write the Core dump beside the artifact (`build/<stem>.core`) and
    /// list it in the artifact manifest. It never changes what the
    /// pipeline does otherwise (design/core-output.md section 2).
    pub dump_core: Option<crate::coretext::Stage>,
    /// `core emit`: write the dump here instead of `build/<stem>.core`.
    pub core_out: Option<PathBuf>,
    /// `core emit`: stop once the dump is written. The command's only job
    /// is the dump, so it emits neither IR nor a binary.
    pub core_only: bool,
    /// `--max-simplifier-iterations <n>`: the Core simplifier's pass cap
    /// (default 4, zero disables the simplifier; design/compilation-speed.md
    /// section 10).
    pub max_simplifier_iterations: Option<u32>,
    /// `--no-direct-dict-calls`: leave a static dictionary projection as a
    /// projection plus `__apply` instead of a direct call
    /// (design/compilation-speed.md section 10).
    pub no_direct_dict_calls: bool,
    /// `--known-ctor-computed`: fold a decision on a computed-argument
    /// constructor application. Off by default (the rule's documentation
    /// carries the measurement that keeps it off).
    pub known_ctor_computed: bool,
    /// `--no-late-known-ctor`: skip the sweep that runs the same fold after
    /// the last inlining decision (on by default; the measurement's other
    /// arm).
    pub no_late_known_ctor: bool,
    /// `--no-projection`: keep a record field projection of a constructor
    /// application instead of replacing it by the field.
    pub no_projection: bool,
    /// `--no-saturate-partial`: keep a one-shot partial application as a
    /// closure and an application (the measurement's other arm).
    pub no_saturate_partial: bool,
    /// `--no-inline`: leave every call in place, so a measurement can be
    /// taken against the same program with the inliner active
    /// (design/stack-allocation.md section 7).
    pub no_inline: bool,
    /// `--no-contify`: keep a tail-only local continuation a closure
    /// instead of a join point (design/cps-optimisation.md).
    pub no_contify: bool,
    /// `--no-specialise-arguments`: keep calls that pass a known unit,
    /// closure or record of functions on the general callee
    /// (design/cps-optimisation.md).
    pub no_specialise_arguments: bool,
    /// `--inline-model <threshold|benefit>`: which site test the inliner
    /// uses (`crate::simplify::InlineModel`). Default `benefit`.
    pub inline_model: Option<String>,
    /// `--case-of-case`: run the case-of-case rule (off by default; the join
    /// node, its introduction and its printing stay on either way).
    pub case_of_case: bool,
    /// `--no-stack-alloc`: keep every allocation on the heap. The emitted
    /// IR is then the one the compiler produced before the stack
    /// allocation pass existed (design/stack-allocation.md).
    pub no_stack_alloc: bool,
    /// `--stack-frame-limit <bytes>`: the most frame bytes one unit may
    /// reserve (default 16 KiB); the rest of its allocations stay on the
    /// heap.
    pub stack_frame_limit: Option<u64>,
    /// `--escape-report` (`CINCH_ESCAPE_REPORT=1`): print the escape
    /// census after frame allocation, one row per class with its count,
    /// its percentage and the payload bytes the refused allocations carry
    /// (design/stack-allocation.md section 8).
    pub escape_report: bool,
    /// `--array-report` (`CINCH_ARRAY_REPORT=1`): print the Typed Array IR
    /// optimization report (fusions, eliminated allocations, schedules,
    /// storage plans, GPU diagnostics).
    pub array_report: bool,
    /// `--array-report-json`: emit the Typed Array IR report as JSON on stderr.
    pub array_report_json: bool,
    /// `--array-target <seq|c|cpu|multicore|ispc|metal|metal-required|opencl|opencl-required|cuda|cuda-required|hip|hip-required|python|pyopencl|wasm|wasm-multicore|webgpu|webgpu-required|wasm-webgpu|wasm-webgpu-required>`:
    /// target execution model for Typed Array IR planning, kernel emission, and compile-time GPU diagnostics.
    pub array_target: Option<String>,
    /// Optional path to write the Array IR JSON report for automated inspection.
    pub array_report_out: Option<PathBuf>,
    /// Optional path to write emitted backend kernel/binding source (MSL, OpenCL C, CUDA, HIP, ISPC, Python, Wasm, WebGPU WGSL / `.webgpu.mjs`).
    pub array_kernels_out: Option<PathBuf>,
    /// `--no-reclaim`: build the leak-everything baseline, the same profile
    /// `CINCH_RECLAIM=0` selects, as a command-line word. Nothing is
    /// counted, so no ownership operation is emitted and every block the
    /// program allocates stays live (design/reclamation.md).
    pub no_reclaim: bool,
    /// `--prim-verify <default|strict|lax|off>` (or `--lax-prim-verify`):
    /// overrides `CINCH_PRIM_VERIFY` for formal verification of `prim` bodies.
    pub prim_verify: Option<crate::prim_verify::PrimVerifyMode>,
    /// `--proof-cache <dir>`: persistent content-addressed LRAT proof cache directory.
    pub proof_cache: Option<PathBuf>,
    /// `--replay-only`: replay cached proofs through checkers only (zero provers).
    pub replay_only: bool,
    /// `--jpl`: enforce the JPL strict safety & verification profile.
    pub jpl: bool,
    /// `--deny-todo`: hard-reject unfinished `by todo` / `Proof.todo` proof holes.
    pub deny_todo: bool,
    /// `--model-fail-on-capped` (`CINCH_MODEL_FAIL_ON_CAPPED=1`): fail checking
    /// if any `machine` state-space exploration hits its `max_states` cap.
    pub model_fail_on_capped: bool,
    /// `--target-cpu=native`: probe live host CPU ISA features into the target
    /// profile (statically specialized, zero runtime dispatch).
    pub target_cpu_native: bool,
    /// `--no-runtime-dispatch`: disable runtime ISA feature detection and Core
    /// multi-versioning (pure static baseline).
    pub no_runtime_dispatch: bool,
    /// `--per-module` (for `emit-ir`): emit one `<Module>.ll` file per Cinch
    /// module plus a `modules.json` index inside `-o <dir>` instead of a single
    /// monolithic `.ll` file.
    pub per_module: bool,
    /// `--no-query-cache`: disable the persisted Salsa-style build query cache
    /// (`<ir>.query-cache.json`) for `cinch build`.
    pub no_query_cache: bool,
    /// `--format text|sarif`: output format for compiler/meta diagnostics.
    pub format: OutputFormat,
    /// The words the CLI forwards to the program `Mode::Run` executes:
    /// every argument after the entry file (`cinch run f.cinch a b`, or
    /// everything after `--` verbatim). They land on the built program's
    /// own command line, so the program reads them with
    /// `effect/process`'s `process-args` (`word 0` of that capture is
    /// the program itself, not one of these). Empty for a library
    /// caller, which is every test: only the CLI has words to forward.
    pub program_args: Vec<String>,
}

impl DriverOptions {
    /// The stack allocation knobs these flags select
    /// (design/stack-allocation.md).
    pub fn stack(&self) -> crate::stack::Options {
        crate::stack::Options {
            enabled: !self.no_stack_alloc,
            frame_limit: self.stack_frame_limit.unwrap_or(crate::stack::DEFAULT_FRAME_LIMIT),
            // The measurement switch for the rule's two extra transfers
            // (`CINCH_STACK_WIDEN`); unset is the shipped rule.
            widen: crate::stack::Widen::from_env(),
        }
    }

    /// Whether the escape census prints: `--escape-report` or
    /// `CINCH_ESCAPE_REPORT=1` (design/stack-allocation.md section 8).
    pub fn escape_report(&self) -> bool {
        self.escape_report || std::env::var_os("CINCH_ESCAPE_REPORT").is_some()
    }

    pub fn array_report(&self) -> bool {
        self.array_report || std::env::var_os("CINCH_ARRAY_REPORT").is_some()
    }

    /// Whether `cinch check` / `cinch model inspect` fails if any `machine`
    /// hits `max_states` (`--model-fail-on-capped` or `CINCH_MODEL_FAIL_ON_CAPPED=1`).
    pub fn model_fail_on_capped(&self) -> bool {
        self.model_fail_on_capped || env_model_fail_on_capped()
    }

    pub fn resolved_array_target(&self) -> crate::array_ir::ArrayTarget {
        let raw = self
            .array_target
            .clone()
            .or_else(|| std::env::var("CINCH_ARRAY_TARGET").ok());
        raw.as_deref()
            .and_then(crate::array_ir::ArrayTarget::from_str)
            .unwrap_or(crate::array_ir::ArrayTarget::Cpu)
    }

    /// The simplifier budget these flags select: the pass cap, whether
    /// static dictionary projections become direct calls, and the defaults
    /// of the rules the flags do not reach (`case-of-case` and the node
    /// count below which it duplicates rather than shares a body).
    pub fn simplifier(&self) -> crate::simplify::SimplifyOptions {
        crate::simplify::SimplifyOptions {
            max_iterations: self.max_simplifier_iterations.unwrap_or(4),
            direct_dict_calls: !self.no_direct_dict_calls,
            known_constructor_computed: self.known_ctor_computed,
            late_known_constructor: !self.no_late_known_ctor,
            projection: !self.no_projection,
            saturate_partial: !self.no_saturate_partial,
            inline: !self.no_inline,
            contify: !self.no_contify,
            specialise_arguments: !self.no_specialise_arguments,
            inline_model: match self.inline_model.as_deref() {
                Some("threshold") => crate::simplify::InlineModel::Threshold,
                Some("benefit") | None => crate::simplify::InlineModel::Benefit,
                Some(_) => crate::simplify::InlineModel::Benefit,
            },
            case_of_case: self.case_of_case,
            ..crate::simplify::SimplifyOptions::default()
        }
    }
}

/// The compile-time I/O mode from `CINCH_STAGE_MODE` (`refresh`,
/// `replay`, or `live`; default `refresh`).
pub(crate) fn stage_mode_from_env() -> StageMode {
    match std::env::var("CINCH_STAGE_MODE").as_deref() {
        Ok("replay") => StageMode::Replay,
        Ok("live") => StageMode::Live,
        _ => StageMode::Refresh,
    }
}

/// Compile `path` according to `mode`. `out` names the output file for
/// `EmitIr` and `Build`; `Run` executes the produced binary and returns its
/// exit code in `Ok`. The compile-time I/O mode comes from
/// `CINCH_STAGE_MODE` (`refresh`, `replay`, or `live`; default
/// `refresh`).
pub fn driver(mode: Mode, path: &Path, out: Option<&Path>) -> Result<i32> {
    driver_opts(mode, path, out, &DriverOptions::default())
}

/// [`driver`] with explicit options: the entry point the `cinch` CLI
/// uses for its flags. `Run` executes the produced binary and returns
/// its exit code in `Ok`, handing the program `opts.program_args` as
/// its command line.
pub fn driver_opts(
    mode: Mode,
    path: &Path,
    out: Option<&Path>,
    opts: &DriverOptions,
) -> Result<i32> {
    let profile = target_profile(opts)?;
    driver_with_profile_opts(mode, stage_mode_from_env(), path, out, &profile, opts)
}

/// Apply the stack allocation pass (design/stack-allocation.md) to a
/// program the count pass just finished. `opts` carries `--no-stack-alloc`
/// and `--stack-frame-limit`; the test entry points take the defaults.
fn stack_alloc(
    mut program: crate::core::Program,
    profile: &crate::core::TargetProfile,
    opts: &DriverOptions,
) -> crate::core::Program {
    crate::stack::allocate(&mut program, profile, &opts.stack());
    program
}

/// The Core dump one compile asked for (`--dump-core=<stage>`, or `cinch
/// core emit`): what to print, where, and the facts the printer needs that
/// the program itself does not carry (unit signatures, the module set, the
/// source identity).
struct CoreDump<'a> {
    stage: Option<crate::coretext::Stage>,
    out: Option<PathBuf>,
    profile: &'a crate::core::TargetProfile,
    modules: std::collections::BTreeSet<String>,
    dir: PathBuf,
    stem: String,
    opt_level: u8,
}

impl<'a> CoreDump<'a> {
    fn new(
        opts: &DriverOptions,
        profile: &'a crate::core::TargetProfile,
        entry_modules: &[String],
        out_dir: &Path,
        stem: &str,
    ) -> CoreDump<'a> {
        CoreDump {
            stage: opts.dump_core,
            out: opts.core_out.clone(),
            profile,
            modules: entry_modules.iter().cloned().collect(),
            dir: out_dir.to_path_buf(),
            stem: stem.to_string(),
            opt_level: opts.opt_level.unwrap_or(0),
        }
    }

    fn stage(&self) -> Option<crate::coretext::Stage> {
        self.stage
    }

    fn wants(&self, stage: crate::coretext::Stage) -> bool {
        self.stage == Some(stage)
    }

    /// The file name for one stage: the last stage keeps the plain name,
    /// every earlier one appends its name (`Main.checked.core`).
    fn file_name(stem: &str, stage: crate::coretext::Stage) -> String {
        if stage == crate::coretext::Stage::Lowered {
            format!("{stem}.core")
        } else {
            format!("{stem}.{}.core", stage.name())
        }
    }

    fn text(
        &self,
        program: &crate::core::Program,
        stage: crate::coretext::Stage,
        rewrites: &std::collections::BTreeMap<String, Vec<String>>,
        ifaces: &[crate::interface::Iface],
        ticks: Option<usize>,
    ) -> String {
        crate::coretext::dump_with_ticks(
            program,
            stage,
            self.profile,
            ifaces,
            &self.modules,
            rewrites,
            self.opt_level,
            ticks,
        )
    }

    #[crate::grows_stack]
    fn write(
        &self,
        program: &crate::core::Program,
        stage: crate::coretext::Stage,
        ifaces: &[crate::interface::Iface],
        rows: &mut Vec<CoreRow>,
    ) -> Result<()> {
        let text = self.text(program, stage, &std::collections::BTreeMap::new(), ifaces, None);
        self.save(&text, stage, rows)
    }

    /// The lowered dump: specialization recorded which rewrite rule fired in
    /// which unit, and that is the one fact the program does not carry.
    fn write_lowered(
        &self,
        program: &crate::core::Program,
        opt: &crate::core::OptReport,
        ifaces: &[crate::interface::Iface],
        rows: &mut Vec<CoreRow>,
    ) -> Result<()> {
        let mut rewrites: std::collections::BTreeMap<String, Vec<String>> =
            std::collections::BTreeMap::new();
        for site in &opt.sites {
            if let Some(rule) = site.kind.strip_prefix("rewrite:") {
                rewrites.entry(site.fn_id.clone()).or_default().push(rule.to_string());
            }
        }
        // The simplifier's tick count rides in the header, so the dump says
        // how much rewriting produced the bodies beside it.
        let text = self.text(
            program,
            crate::coretext::Stage::Lowered,
            &rewrites,
            ifaces,
            Some(opt.simplify.ticks),
        );
        self.save(&text, crate::coretext::Stage::Lowered, rows)
    }

    #[crate::grows_stack]
    fn save(
        &self,
        text: &str,
        stage: crate::coretext::Stage,
        rows: &mut Vec<CoreRow>,
    ) -> Result<()> {
        use sha2::{Digest, Sha256};
        let path = match &self.out {
            Some(path) => path.clone(),
            None => self.dir.join(Self::file_name(&self.stem, stage)),
        };
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| Error::plain(format!("{}: {e}", parent.display())))?;
            }
        }
        std::fs::write(&path, text)
            .map_err(|e| Error::plain(format!("{}: {e}", path.display())))?;
        rows.push(CoreRow {
            stage: stage.name().to_string(),
            target: self.profile.triple.clone(),
            digest: format!("{:x}", Sha256::digest(text.as_bytes())),
            path: path.display().to_string(),
        });
        Ok(())
    }

    /// Add the dumped files to the artifact manifest (design note section
    /// 5). The manifest is already written by the time the lowered stage
    /// exists, so the rows are merged into it here; everything else in the
    /// document is untouched.
    fn record(
        &self,
        manifest_path: &Path,
        rows: &[CoreRow],
        stack: Option<&crate::stack::Report>,
    ) -> Result<()> {
        if rows.is_empty() && stack.is_none() {
            return Ok(());
        }
        use crate::interface::{parse_json, JsonValue as J};
        let text = std::fs::read_to_string(manifest_path)
            .map_err(|e| Error::plain(format!("{}: {e}", manifest_path.display())))?;
        let mut doc = parse_json(&text)
            .map_err(|e| Error::plain(format!("{}: {e}", manifest_path.display())))?;
        let J::Obj(fields) = &mut doc else {
            return Err(Error::plain(format!(
                "{}: the manifest is not a JSON object",
                manifest_path.display()
            )));
        };
        if !rows.is_empty() {
            fields.insert(
                "core".to_string(),
                J::arr(rows, |row| {
                    J::obj([
                        ("stage", row.stage.as_str().into()),
                        ("target", row.target.as_str().into()),
                        ("digest", row.digest.as_str().into()),
                        ("path", row.path.as_str().into()),
                    ])
                }),
            );
        }
        if let Some(stack) = stack {
            // Frame allocation (design/stack-allocation.md section 8): what
            // the pass put in the frames, and why the rest stayed on the
            // heap. `refused` is the rule-level roll-up every earlier
            // reader expects (one `escapes` row); `classes` is the census,
            // one row per class with the count and the payload bytes those
            // allocations carry.
            let mut refused: Vec<(&str, &u64)> =
                stack.refused.iter().map(|(why, n)| (*why, n)).collect();
            refused.sort();
            let classes: Vec<(&str, crate::stack::Tally)> =
                stack.classes.iter().map(|(why, t)| (*why, *t)).collect();
            fields.insert(
                "stack".to_string(),
                J::obj([
                    ("enabled", stack.enabled.into()),
                    ("units", stack.units.into()),
                    ("slots", stack.slots.into()),
                    ("bytes", stack.bytes.into()),
                    ("payload", stack.payload.into()),
                    ("candidates", stack.candidates.into()),
                    (
                        "refused",
                        J::Obj(
                            refused
                                .into_iter()
                                .map(|(why, n)| (why.to_string(), (*n).into()))
                                .collect(),
                        ),
                    ),
                    (
                        "classes",
                        J::Obj(
                            classes
                                .into_iter()
                                .map(|(why, t)| {
                                    (
                                        why.to_string(),
                                        J::obj([
                                            ("count", t.count.into()),
                                            ("bytes", t.bytes.into()),
                                        ]),
                                    )
                                })
                                .collect(),
                        ),
                    ),
                    (
                        "partial",
                        J::obj([
                            ("count", stack.partial.count.into()),
                            ("bytes", stack.partial.bytes.into()),
                        ]),
                    ),
                    ("largest", stack.largest.into()),
                    ("largest_class", stack.largest_class.into()),
                    (
                        "positions",
                        J::Obj(
                            stack
                                .positions
                                .iter()
                                .map(|(why, t)| {
                                    (
                                        why.to_string(),
                                        J::obj([
                                            ("count", t.count.into()),
                                            ("bytes", t.bytes.into()),
                                        ]),
                                    )
                                })
                                .collect(),
                        ),
                    ),
                ]),
            );
        }
        std::fs::write(manifest_path, doc.to_canonical_string())
            .map_err(|e| Error::plain(format!("{}: {e}", manifest_path.display())))?;
        Ok(())
    }
}

/// One Core file the build wrote, as the artifact manifest records it.
#[derive(Clone, Debug)]
struct CoreRow {
    stage: String,
    target: String,
    digest: String,
    path: String,
}

/// The triples this compiler emits for. `check` and `emit-ir` work for
/// every one of them on any host, because the module header, type
/// widths, and `when arch` body selection read the target rather than
/// the host. `build` additionally needs the runtime archive named by
/// `--runtime-archive` and a linker that produces the target's objects;
/// `run` executes only a program built for the host's own target.
pub const SUPPORTED_TARGETS: &[&str] = &[
    // Darwin (macOS)
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    // Linux (12 architectures)
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "i686-unknown-linux-gnu",
    "armv6-unknown-linux-gnueabihf",
    "riscv64-unknown-linux-gnu",
    "powerpc64le-unknown-linux-gnu",
    "powerpc64-unknown-linux-gnu",
    "s390x-unknown-linux-gnu",
    "mips-unknown-linux-gnu",
    "mipsel-unknown-linux-gnu",
    "mips64-unknown-linux-gnuabi64",
    "mips64el-unknown-linux-gnuabi64",
    "loongarch64-unknown-linux-gnu",
    // FreeBSD
    "x86_64-unknown-freebsd",
    "aarch64-unknown-freebsd",
    "i386-unknown-freebsd",
    "armv7-unknown-freebsd-eabihf",
    // OpenBSD
    "x86_64-unknown-openbsd",
    "aarch64-unknown-openbsd",
    "i386-unknown-openbsd",
    "armv7-unknown-openbsd-eabihf",
    "powerpc64-unknown-openbsd",
    "riscv64-unknown-openbsd",
    // NetBSD
    "x86_64-unknown-netbsd",
    "aarch64-unknown-netbsd",
    "i386-unknown-netbsd",
    "armv7-unknown-netbsd-eabihf",
    // DragonFlyBSD
    "x86_64-unknown-dragonfly",
    // illumos & Solaris
    "x86_64-unknown-illumos",
    "x86_64-pc-solaris",
    // Windows
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
    "i686-pc-windows-msvc",
    // AIX
    "powerpc64-ibm-aix",
    // WebAssembly
    "wasm32-unknown-unknown",
    "wasm64-unknown-unknown",
];

/// The components one supported triple names: architecture, operating
/// system, and C library. `None` is a triple this compiler does not emit
/// for, and the caller names the supported set in its message.
fn triple_components(triple: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match triple {
        "aarch64-apple-darwin" => ("aarch64", "darwin", "libSystem"),
        "x86_64-apple-darwin" => ("x86_64", "darwin", "libSystem"),
        "x86_64-unknown-linux-gnu" => ("x86_64", "linux", "glibc"),
        "aarch64-unknown-linux-gnu" => ("aarch64", "linux", "glibc"),
        "i686-unknown-linux-gnu" => ("i686", "linux", "glibc"),
        "armv6-unknown-linux-gnueabihf" => ("armv6", "linux", "glibc"),
        "riscv64-unknown-linux-gnu" => ("riscv64", "linux", "glibc"),
        "powerpc64le-unknown-linux-gnu" => ("powerpc64le", "linux", "glibc"),
        "powerpc64-unknown-linux-gnu" => ("powerpc64", "linux", "glibc"),
        "s390x-unknown-linux-gnu" => ("s390x", "linux", "glibc"),
        "mips-unknown-linux-gnu" => ("mips", "linux", "glibc"),
        "mipsel-unknown-linux-gnu" => ("mipsel", "linux", "glibc"),
        "mips64-unknown-linux-gnuabi64" => ("mips64", "linux", "glibc"),
        "mips64el-unknown-linux-gnuabi64" => ("mips64el", "linux", "glibc"),
        "loongarch64-unknown-linux-gnu" => ("loongarch64", "linux", "glibc"),
        "x86_64-unknown-freebsd" => ("x86_64", "freebsd", "libc"),
        "aarch64-unknown-freebsd" => ("aarch64", "freebsd", "libc"),
        "i386-unknown-freebsd" => ("i386", "freebsd", "libc"),
        "armv7-unknown-freebsd-eabihf" => ("armv7", "freebsd", "libc"),
        "x86_64-unknown-openbsd" => ("x86_64", "openbsd", "libc"),
        "aarch64-unknown-openbsd" => ("aarch64", "openbsd", "libc"),
        "i386-unknown-openbsd" => ("i386", "openbsd", "libc"),
        "armv7-unknown-openbsd-eabihf" => ("armv7", "openbsd", "libc"),
        "powerpc64-unknown-openbsd" => ("powerpc64", "openbsd", "libc"),
        "riscv64-unknown-openbsd" => ("riscv64", "openbsd", "libc"),
        "x86_64-unknown-netbsd" => ("x86_64", "netbsd", "libc"),
        "aarch64-unknown-netbsd" => ("aarch64", "netbsd", "libc"),
        "i386-unknown-netbsd" => ("i386", "netbsd", "libc"),
        "armv7-unknown-netbsd-eabihf" => ("armv7", "netbsd", "libc"),
        "x86_64-unknown-dragonfly" => ("x86_64", "dragonfly", "libc"),
        "x86_64-unknown-illumos" => ("x86_64", "illumos", "libc"),
        "x86_64-pc-solaris" => ("x86_64", "solaris", "libc"),
        "x86_64-pc-windows-msvc" => ("x86_64", "windows", "msvcrt"),
        "aarch64-pc-windows-msvc" => ("aarch64", "windows", "msvcrt"),
        "i686-pc-windows-msvc" => ("i686", "windows", "msvcrt"),
        "powerpc64-ibm-aix" => ("powerpc64", "aix", "libc"),
        "wasm32-unknown-unknown" => ("wasm32", "unknown", "none"),
        "wasm64-unknown-unknown" => ("wasm64", "unknown", "none"),
        _ => return None,
    })
}

/// Word size in bits implied by a target architecture name.
fn arch_word_size(arch: &str) -> u32 {
    match arch {
        "wasm32" | "i386" | "i686" | "arm" | "armv6" | "armv7" | "mips" | "mipsel" => 32,
        _ => 64,
    }
}

/// Byte order implied by a target architecture name.
fn arch_endian(arch: &str) -> &'static str {
    match arch {
        "powerpc64" | "powerpc" | "s390x" | "aarch64_be" | "mips" | "mips64" | "sparc64" => "big",
        _ => "little",
    }
}

/// The profile of one supported triple. The operating system,
/// architecture, C library, word size, and byte order come from the
/// triple, never from the build host, so a cross compile cannot inherit
/// the laptop's conditions. The remaining fields are the bootstrap's
/// target-independent defaults (`TargetProfile::native`), and the name is
/// the triple itself, so the store key and the artifact manifest identify
/// the same target wherever the compile runs.
fn profile_of_triple(triple: &str) -> Result<crate::core::TargetProfile> {
    let Some((arch, os, libc)) = triple_components(triple) else {
        return Err(Error::plain(format!(
            "unknown target `{triple}`: cross compilation supports exactly these triples: {}",
            SUPPORTED_TARGETS.join(", ")
        )));
    };
    if arch == "wasm32" {
        // The freestanding Wasm target: its own constructor already sets
        // the 32-bit word, the Wasm triple and the artifact shape.
        let mut profile = crate::core::TargetProfile::wasm32(crate::core::ArtifactProfile::CoreWasm);
        profile.name = triple.to_string();
        return Ok(profile);
    }
    if arch == "wasm64" {
        let mut profile = crate::core::TargetProfile::wasm64(crate::core::ArtifactProfile::CoreWasm);
        profile.name = triple.to_string();
        return Ok(profile);
    }
    let mut profile = crate::core::TargetProfile::native();
    profile.name = triple.to_string();
    profile.triple = triple.to_string();
    profile.os = os.to_string();
    profile.arch = arch.to_string();
    profile.libc = libc.to_string();
    profile.word_size = arch_word_size(arch);
    profile.endian = arch_endian(arch).into();
    Ok(profile)
}

/// Does this profile name a target other than the one this compiler
/// runs on? A cross compile needs that target's runtime archive, and the
/// program it produces executes only there.
fn is_foreign(profile: &crate::core::TargetProfile) -> bool {
    profile.triple != crate::core::TargetProfile::native().triple
}

/// The target profile a caller asked for: the host's own target, or the
/// profile of one triple from [`SUPPORTED_TARGETS`], with an optional
/// explicit platform version.
pub fn target_profile(opts: &DriverOptions) -> Result<crate::core::TargetProfile> {
    let mut profile = match &opts.target {
        Some(requested) => profile_of_triple(requested)?,
        None => crate::core::TargetProfile::native(),
    };
    if let Some(version) = &opts.target_version {
        if version.trim().is_empty() {
            return Err(Error::plain("--target-version needs a version such as 14.0"));
        }
        profile.os_version = Some(version.trim().to_string());
        profile.name = format!("{}-os{}", profile.name, profile.os_version.as_deref().unwrap_or("-"));
    }
    // `--no-reclaim` is the command-line spelling of `CINCH_RECLAIM=0`: the
    // same profile field, so `crate::rc` inserts nothing, code generation
    // emits no ownership operation, and the artifact manifest records
    // `reclaim: false` for a consumer to refuse (design/reclamation.md).
    if opts.no_reclaim {
        profile.reclaim = false;
    }
    if let Some(pv) = opts.prim_verify {
        profile.prim_verify = pv;
    }
    if let Some(dir) = &opts.proof_cache {
        profile.proof_cache = Some(dir.clone());
    }
    if opts.replay_only {
        profile.replay_only = true;
    }
    if opts.jpl {
        profile.jpl = true;
    }
    if opts.deny_todo {
        profile.deny_todo = true;
    }
    if opts.target_cpu_native {
        if profile.artifact == crate::core::ArtifactProfile::Native
            && !is_foreign(&profile)
        {
            for cap in crate::isa::detect_host_capability_names(&profile.arch) {
                if !profile.features.contains(&cap) {
                    profile.features.push(cap);
                }
            }
            profile.runtime_dispatch = false;
        }
    }
    if opts.no_runtime_dispatch {
        profile.runtime_dispatch = false;
    }
    Ok(profile)
}

/// [`driver`] with an explicit compile-time I/O mode (modules
/// specification section 10).
pub fn driver_with(
    mode: Mode,
    stage_mode: StageMode,
    path: &Path,
    out: Option<&Path>,
) -> Result<i32> {
    driver_with_profile(
        mode,
        stage_mode,
        path,
        out,
        &crate::core::TargetProfile::native(),
    )
}

/// [`driver_with`] with an explicit target profile (the driving bounds
/// and feature assumptions of supercompilation section 5 and platform
/// section 1).
pub fn driver_with_profile(
    mode: Mode,
    stage_mode: StageMode,
    path: &Path,
    out: Option<&Path>,
    profile: &crate::core::TargetProfile,
) -> Result<i32> {
    driver_with_profile_opts(
        mode,
        stage_mode,
        path,
        out,
        profile,
        &DriverOptions::default(),
    )
}

pub(crate) fn package_execution_path(object: &Path) -> PathBuf {
    object.with_file_name("build").join("package.cpk")
}

/// An observation of the actual production ownership phase. Collector origins
/// identify only their input units; they are not source-local maps, checked
/// schemes, allocation witnesses or permissions.
pub struct CountedProgramView<'a> {
    program: &'a crate::core::Program,
    profile: &'a crate::core::TargetProfile,
    origins: &'a crate::specialize::CollectorOrigins,
    boundary: Option<&'a crate::rc::Boundary<'a>>,
    source_header: &'a crate::source_carriers::CheckedSourceHeader,
    emit_modules: &'a [String],
}

impl<'a> CountedProgramView<'a> {
    pub fn program(&self) -> &'a crate::core::Program { self.program }
    pub fn profile(&self) -> &'a crate::core::TargetProfile { self.profile }
    pub fn emit_modules(&self) -> &'a [String] { self.emit_modules }
    pub fn origins(&self) -> &'a crate::specialize::CollectorOrigins { self.origins }
    pub fn source_header(&self) -> &'a crate::source_carriers::CheckedSourceHeader {
        self.source_header
    }
    pub fn definition(&self, identity: &crate::core::GlobalId)
        -> std::result::Result<&'a crate::core::FnDef, String> {
        let mut definitions = self.program.fns.iter().filter(|definition| definition.id == *identity);
        let definition = definitions.next().ok_or("unit is absent from the actual counted Program")?;
        if definitions.next().is_some() {
            return Err("unit has duplicate definitions in the actual counted Program".into());
        }
        Ok(definition)
    }
    /// Map an actual original positional binder to its unique retained ABI slot.
    /// Formal types and coincident slot numbers cannot supply a missing edge.
    #[crate::grows_stack]
    pub fn source_parameter(&self, identity: &crate::core::GlobalId, index: usize)
        -> std::result::Result<Option<(crate::core::LocalId, usize)>, String> {
        let input = self.original_unit(identity)?;
        let Some((original, _)) = self.source_header.source_parameter(input, index)? else {
            return Ok(None);
        };
        let definition = self.definition(identity)?;
        let mut selected = None;
        for slot in 0..definition.arity() {
            let Ok((parameter_input, lowered)) = self.origins.projection().source_parameter(identity, slot) else {
                continue;
            };
            if parameter_input != input { continue; }
            if self.source_header.checked_local_origin(parameter_input, lowered)? != original { continue; }
            if selected.replace(slot).is_some() {
                return Err("original checked source parameter has ambiguous counted ABI slots".into());
            }
        }
        selected.map(|slot| Some((original, slot)))
            .ok_or("original checked source parameter has no retained counted ABI origin".into())
    }
    /// Authenticate this actual literal's canonical native emission, not a
    /// mathematical value or a guessed tagged representation of a parameter.
    pub fn native_literal_immediate(&self, caller: &crate::core::FnDef, site: &crate::core::Core)
        -> std::result::Result<Option<i64>, String> {
        if !std::ptr::eq(self.definition(&caller.id)?, caller) {
            return Err("native literal caller is not the actual counted definition".into());
        }
        crate::runtime_abi::RuntimeAbi::from_counted_program(self)?.physical_runtime()?;
        Ok(crate::codegen::native_big_literal_emission(caller, site, self.profile)?.immediate_word())
    }
    #[crate::grows_stack]
    pub(crate) fn native_primitive_body_emission(&self, primitive: &crate::core::PrimPlan,
        body_index: usize, required_isa: u64, runtime_variant: bool)
        -> std::result::Result<crate::codegen::NativePrimitiveBodyEmission, String> {
        crate::codegen::native_primitive_body_emission(self.program, primitive,
            body_index, required_isa, runtime_variant, self.profile).map_err(|error| error.to_string())
    }
    #[crate::grows_stack]
    pub fn is_dead_scalar_parameter(&self, definition: &crate::core::FnDef, slot: usize)
        -> std::result::Result<bool, String> {
        if !std::ptr::eq(self.definition(&definition.id)?, definition)
            || definition.repr.params.get(slot) != Some(&crate::repr::Class::Raw)
            || !self.origins.projection().is_dead_scalar_parameter(&definition.id, slot) {
            return Ok(false);
        }
        let mut mentioned = false;
        crate::core::walk_locals(&definition.body, &mut |local| mentioned |= local == crate::core::LocalId(slot));
        Ok(!mentioned)
    }
    /// Recover only the real successful checker row of a live counted call.
    /// Target selection and application-prefix custody are checked separately.
    pub(crate) fn checked_call_at(&self, caller: &crate::core::FnDef, site: &crate::core::Core)
        -> std::result::Result<(crate::source_carriers::CheckedOrdinaryCall<'a>, crate::core::LocalId), String> {
        if !std::ptr::eq(self.definition(&caller.id)?, caller) {
            return Err("checked call does not borrow its actual counted caller".into());
        }
        let result = crate::codegen::emitted_application_result(caller, site)?
            .ok_or_else(|| format!("checked call has no retained result identity: caller={} site={site:?}", caller.id.symbol()))?;
        Ok((self.checked_call_result(&caller.id, result)?, result))
    }
    pub(crate) fn checked_call_result(&self, caller: &crate::core::GlobalId, result: crate::core::LocalId)
        -> std::result::Result<crate::source_carriers::CheckedOrdinaryCall<'a>, String> {
        self.definition(caller)?;
        let (input, lowered) = self.origins.projection().source_local(caller, result)?;
        self.source_header.checked_ordinary_call(input, lowered)
    }
    pub(crate) fn call_parameter_slot(&self, callee: &crate::core::FnDef, slot: usize)
        -> std::result::Result<usize, String> {
        if !std::ptr::eq(self.definition(&callee.id)?, callee) {
            return Err("call parameter does not belong to the actual counted definition".into());
        }
        let (input, lowered) = self.origins.projection().source_parameter(&callee.id, slot)?;
        if input != self.original_unit(&callee.id)? {
            return Err("ordinary parameter is a capture, not its selected source formal".into());
        }
        self.source_header.checked_runtime_parameter_slot(input, lowered)
    }
    /// Match two actual original judgements, not an expected formal type.
    /// Original IDs are scoped to this Header; instantiated maps may differ.
    pub(crate) fn check_call_argument(&self, caller: &crate::core::FnDef,
        argument: &crate::core::Core, checked: &crate::source_carriers::CheckedOrdinaryCall<'_>, slot: usize)
        -> std::result::Result<(), String> {
        if !std::ptr::eq(self.definition(&caller.id)?, caller) {
            return Err("call argument does not borrow its actual counted caller".into());
        }
        let crate::core::Core::Var(local) = argument else {
            // Unit's actual constructor has one semantic value. Meet its
            // genuine live producer with this successful call's ARGUMENT Γ,
            // never a callee formal or Raw-zero/class-based coercion.
            if self.source_header.unifier().conv_eq(checked.parameter_type(slot)?, &crate::types::Ty::Unit)
                && crate::codegen::emitted_unit_literal(caller, argument)? {
                return Ok(());
            }
            if matches!(argument, crate::core::Core::Lam { .. }) {
                let worker = crate::codegen::emitted_lambda_creator(caller, argument)?;
                self.definition(worker)?;
                let original_worker = self.original_unit(worker)?;
                let original = self.source_header.checked_closure_value_origin(original_worker)?;
                let expected_origin = checked.canonical_argument_origin(slot)?;
                if original != expected_origin {
                    return Err(format!("actual lambda creator differs from its ordered Source argument: worker={} actual={original:?} expected={expected_origin:?}", worker.symbol()));
                }
                let actual = self.source_header.checked_closure_type(original_worker)?;
                if !self.source_header.unifier().conv_eq(actual, checked.parameter_type(slot)?) {
                    return Err("actual lambda creator Gamma differs from its successful Source argument".into());
                }
                return Ok(());
            }
            return Err(format!("call argument has no retained actual source-local identity: caller={} slot={slot} argument={argument:?}", caller.id.symbol()));
        };
        let (input, lowered) = self.origins.projection().source_local(&caller.id, *local)?;
        let original = self.source_header.checked_local_value_origin(input, lowered)?;
        let expected_origin = checked.canonical_argument_origin(slot)?;
        if expected_origin != original {
            return Err(format!("actual ordered argument origin differs: caller={} runtime-slot={slot} actual={original:?} expected={expected_origin:?}", caller.id.symbol()));
        }
        let actual = self.source_header.checked_local_type(input, lowered)?;
        let expected = checked.parameter_type(slot)?;
        if !self.source_header.unifier().conv_eq(actual, expected) {
            return Err(format!("actual ordered argument Gamma differs at runtime slot {slot}: {actual:?} versus {expected:?}"));
        }
        Ok(())
    }
    /// The successful checker's own call Γ, bound to this live emitted call and
    /// actual selected callee. A generic declaration or class vector is not it.
    pub fn ordinary_call(&self, caller: &crate::core::FnDef, site: &crate::core::Core,
        callee: &crate::core::FnDef)
        -> std::result::Result<crate::source_carriers::CheckedOrdinaryCall<'a>, String> {
        if !std::ptr::eq(self.definition(&caller.id)?, caller)
            || !std::ptr::eq(self.definition(&callee.id)?, callee) {
            return Err("ordinary call does not borrow its actual counted caller/callee".into());
        }
        let result = crate::codegen::emitted_call_result(caller, site)?
            .ok_or("ordinary emitted call has no retained result identity")?;
        let (input, lowered) = self.origins.projection().source_local(&caller.id, result)?;
        let checked = self.source_header.checked_ordinary_call(input, lowered)?;
        checked.require_callee(self.original_unit(&callee.id)?)?;
        let crate::core::Core::App(head, arguments) = site else { unreachable!("authenticated application") };
        if arguments.len() != callee.arity() && arguments.len() != checked.runtime_arity()
            && arguments.len().checked_add(checked.implicit_prefix()) != Some(checked.runtime_arity()) {
            return Err(format!("ordinary emitted argument telescope differs from its actual checked call: caller={} callee={} result={:?} emitted={} callee-arity={} checked-runtime={} implicit-prefix={} original-callee={:?} selected={:?}",
                caller.id.symbol(), callee.id.symbol(), checked.original_result(), arguments.len(), callee.arity(),
                checked.runtime_arity(), checked.implicit_prefix(), checked.original_callee(),
                checked.selected_method()));
        }
        if let crate::core::Core::Var(local) = head.as_ref() {
            let (callee_input, lowered) = self.origins.projection().source_local(&caller.id, *local)?;
            if callee_input != input
                || self.source_header.checked_local_origin(callee_input, lowered)? != checked.original_callee() {
                return Err("ordinary call does not retain its actual checked callee binding".into());
            }
        }
        Ok(checked)
    }
    pub fn call_parameter_type(&self, caller: &crate::core::FnDef, site: &crate::core::Core,
        callee: &crate::core::FnDef, slot: usize)
        -> std::result::Result<&'a crate::types::Ty, String> {
        let checked = self.ordinary_call(caller, site, callee)?;
        checked.parameter_type(self.call_parameter_slot(callee, slot)?)
    }
    pub fn parameter_type(&self, identity: &crate::core::GlobalId, slot: usize)
        -> std::result::Result<&'a crate::types::Ty, String> {
        let definition = self.definition(identity)?;
        if slot >= definition.arity() || definition.repr.params.len() != definition.arity() {
            return Err("actual counted parameter has no complete ABI class vector".into());
        }
        let (input, lowered) = self.origins.projection().source_parameter(identity, slot)?;
        self.source_header.checked_local_type(input, lowered)
    }
    pub fn local_type(&self, identity: &crate::core::GlobalId, local: crate::core::LocalId)
        -> std::result::Result<&'a crate::types::Ty, String> {
        self.definition(identity)?;
        let (input, lowered) = self.origins.projection().source_local(identity, local)?;
        self.source_header.checked_local_type(input, lowered)
    }
    #[crate::grows_stack]
    pub fn original_unit(&self, identity: &crate::core::GlobalId)
        -> std::result::Result<&'a crate::core::GlobalId, String> {
        self.definition(identity)?;
        self.origins.projection().original_unit(identity)
            .ok_or("actual residual unit has no checked input-unit origin".into())
    }
    #[crate::grows_stack]
    pub fn scheme(&self, identity: &crate::core::GlobalId)
        -> std::result::Result<&'a crate::types::Scheme, String> {
        self.source_header.scheme(self.original_unit(identity)?)
    }
    pub fn return_type(&self, identity: &crate::core::GlobalId)
        -> std::result::Result<&'a crate::types::Ty, String> {
        self.source_header.declared_return_type(self.original_unit(identity)?)
    }
    pub fn constructor(&self, identity: &crate::core::GlobalId)
        -> std::result::Result<crate::check::CheckedConstructor<'a>, String> {
        self.source_header.constructor_for_definition(self.original_unit(identity)?,
            self.definition(identity)?)
    }
    /// `None` is the actual closed-executable branch of `count_program`.
    pub fn boundary(&self) -> Option<&'a crate::rc::Boundary<'a>> { self.boundary }
    pub fn borrowed_parameters(&self, unit: &crate::core::GlobalId) -> Option<&'a [bool]> {
        self.program.borrowed.get(unit.as_str()).map(Vec::as_slice)
    }
    pub fn lent_entry(&self, unit: &crate::core::GlobalId) -> Option<&'a crate::core::LentEntry> {
        self.program.lent_entries.get(unit.as_str())
    }
}

pub trait ProductionProofAttachment {
    /// Borrow the actual just-checked unit to bind a genuine selected runtime.
    /// `None` deliberately leaves physical queries unavailable.
    fn runtime_artifact(
        &mut self,
        source: &crate::source_carriers::CheckedCoreAssertionContext<'_>,
    ) -> Result<Option<crate::runtime_abi::SelectedRuntimeArtifact>>;
    fn after_count(&mut self, view: CountedProgramView<'_>) -> Result<()>;
}

/// Whether this compile links the base library from its artifact
/// (`crate::base_artifact`) instead of emitting the base units it reaches.
/// That is a native build or run of an ordinary program, with or without
/// package objects, that installs no WIT adapters into the prelude,
/// shadows no base module, and asks for no inspection output (core dumps,
/// per-module IR, proof attachments) that reads
/// the whole closed program. `CINCH_BASE_ARTIFACT=0` (or `no`, `off`,
/// `false`) switches it off.
#[allow(clippy::too_many_arguments)]
fn base_artifact_eligible(
    mode: Mode,
    opts: &DriverOptions,
    profile: &crate::core::TargetProfile,
    adapters: &[crate::interface::WitAdapter],
    order: &[String],
    module_preludes: &HashMap<String, String>,
    proof_attachment: bool,
) -> bool {
    let switched_off = std::env::var("CINCH_BASE_ARTIFACT").is_ok_and(|v| {
        matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "no" | "off" | "false")
    });
    if switched_off
        || !matches!(mode, Mode::Check | Mode::EmitIr | Mode::Build | Mode::Run)
        || proof_attachment
        || opts.shared
        || !opts.emit_modules.is_empty()
        || !opts.lent_objects.is_empty()
        || opts.dump_core.is_some()
        || opts.per_module
        || !adapters.is_empty()
        || profile.artifact != crate::core::ArtifactProfile::Native
        || is_foreign(profile)
    {
        return false;
    }
    let base: HashSet<&str> = base_package().modules.iter().map(|m| m.name.as_str()).collect();
    !order.iter().any(|m| base.contains(m.as_str()))
        && !module_preludes.keys().any(|m| base.contains(m.as_str()))
}

/// The units a program linking objects defines itself, as private copies
/// (`Program::private_modules` takes symbols as well as modules): every
/// unit `foreign` claims that no linked object defines. Those are the
/// program's own specialisations (by type, `name@OO`, or by value,
/// `name.sp121`) and representations of the linked code, the units
/// whole-program passes generate (lambda-set constructors such as
/// `#Defunc$0$0`), and the compiler's own `Tuple.N` and `<builtin>`
/// units. A copy keeps its dependency-derived name with internal linkage,
/// so every pass that decides how it is called (ownership's lent entries,
/// code generation's emission) sees one program-owned unit, and nothing
/// refers to an entry point only the dependency could define.
fn linked_private_units(program: &crate::core::Program, foreign: impl Fn(&str) -> bool) -> Vec<String> {
    let provided = |symbol: &str| program.imported_units.contains_key(symbol);
    let owned = |symbol: &str| foreign(symbol) && !provided(symbol);
    let mut private = vec!["Tuple".to_string(), "<builtin>".to_string()];
    for f in &program.fns {
        if owned(&f.id.symbol()) {
            private.push(f.id.to_string());
        }
    }
    for instance in &program.instances {
        if foreign(&instance.id.symbol()) && !provided(&format!("{}.mk", instance.id.symbol())) {
            private.push(instance.id.to_string());
        }
    }
    for plan in &program.prims {
        if owned(&plan.unit) {
            private.push(plan.unit.clone());
        }
    }
    private.extend(statically_named_units(program, &foreign, &private));
    private
}

/// The provided units this module must still define itself, because its
/// constant data names their static storage, which is local to the object
/// that defines it (`U.clo#h`, `U.blk#h` and a static dictionary's block
/// are `internal`): an object exports a unit's entries and its
/// `object-closure` accessor, never its storage. Two places name storage
/// in constant data rather than through an accessor or a call:
///
/// - a quotation's reified body (`eval [| .. |]`) holds the closure of
///   every unit it names, including an instance's `.mk` factory;
/// - a dictionary factory defined here (the program's own, or a private
///   copy) builds its methods' closures from their static storage.
///
/// Calls, `#tail` workers and first-class values in code reach a provided
/// unit through its symbol or its accessor and need no copy.
fn statically_named_units(
    program: &crate::core::Program,
    foreign: &impl Fn(&str) -> bool,
    private: &[String],
) -> Vec<String> {
    let defined: HashSet<&str> = program.fns.iter().map(|f| f.id.as_str()).collect();
    let mut quoted = Vec::new();
    for f in &program.fns {
        crate::simplify::units_quoted(&f.body, &mut quoted);
    }
    let mut out: Vec<String> = quoted
        .into_iter()
        .filter(|unit| foreign(unit) && defined.contains(unit.as_str()))
        .collect();
    let copied: HashSet<&str> = private.iter().chain(out.iter()).map(String::as_str).collect();
    let mut methods = Vec::new();
    for instance in &program.instances {
        let local_copy = !foreign(&instance.id.symbol()) || crate::core::symbol_in_modules(&instance.id.symbol(), &copied);
        if local_copy
            && instance
                .methods
                .iter()
                .all(|m| !foreign(&m.symbol()) || defined.contains(m.as_str()))
        {
            methods.extend(
                instance
                    .methods
                    .iter()
                    .filter(|m| foreign(&m.symbol()))
                    .map(|m| m.to_string()),
            );
        }
    }
    out.extend(methods);
    out.sort();
    out.dedup();
    out
}

/// Apply the same ownership boundary to dumps and code generation.
fn count_program(
    program: crate::core::Program,
    profile: &crate::core::TargetProfile,
    opts: &DriverOptions,
    mode: Mode,
    modules: &[String],
) -> Result<crate::core::Program> {
    count_program_impl(program, profile, opts, mode, modules, None)
}

fn count_program_impl(
    program: crate::core::Program,
    profile: &crate::core::TargetProfile,
    opts: &DriverOptions,
    mode: Mode,
    modules: &[String],
    attachment: Option<(&mut crate::specialize::CollectorOrigins,
        &crate::source_carriers::CheckedSourceHeader, &mut dyn ProductionProofAttachment)>,
) -> Result<crate::core::Program> {
    let closed = !opts.shared && mode != Mode::EmitObject && modules.is_empty() && opts.package_objects.is_empty();
    if closed {
        match attachment {
            Some((origins, source_header, attachment)) => {
                let program = crate::rc::insert_closed_with_projection(
                    program, profile, origins.projection_mut())?;
                attachment.after_count(CountedProgramView {
                    program: &program, profile, origins, boundary: None, source_header, emit_modules: &opts.emit_modules,
                })?;
                Ok(program)
            }
            None => crate::rc::insert_closed(program, profile),
        }
    } else {
        let sources: Vec<PathBuf> = opts.package_objects.iter().chain(&opts.lent_objects).cloned().collect();
        let imported = package_lent_modes(&sources)?;
        let imported_non_escape = package_non_escape_modes(&sources)?;
        check_lent_imports(&opts.package_objects, &imported)?;
        let boundary = crate::rc::Boundary { modules, imported: &imported, closed: false };
        match attachment {
            Some((origins, source_header, attachment)) => {
                let mut program = crate::rc::insert_open_with_projection(
                    program, profile, &boundary, origins.projection_mut())?;
                program.imported_non_escape = imported_non_escape;
                attachment.after_count(CountedProgramView {
                    program: &program, profile, origins, boundary: Some(&boundary), source_header, emit_modules: &opts.emit_modules,
                })?;
                Ok(program)
            }
            None => {
                let mut program = crate::rc::insert_open(program, profile, &boundary)?;
                program.imported_non_escape = imported_non_escape;
                Ok(program)
            }
        }
    }
}

/// Optional per-unit non-escape parameter summaries published by package objects
/// (`"non_escape": [bool, ...]`). Missing summaries default to absent so older/
/// pinned prebuilt base `.cpk` artifacts remain readable without lockfile churn.
fn package_non_escape_modes(objects: &[PathBuf]) -> Result<std::collections::BTreeMap<String, Vec<bool>>> {
    let mut out = std::collections::BTreeMap::new();
    for object in objects {
        let abi = read_package_execution_shared(object)?;
        for unit in abi.get("units").and_then(serde_json::Value::as_array).into_iter().flatten() {
            let (Some(symbol), Some(non_esc)) = (
                unit.get("symbol").and_then(serde_json::Value::as_str),
                unit.get("non_escape").and_then(serde_json::Value::as_array),
            ) else {
                continue;
            };
            let modes: Option<Vec<bool>> = non_esc.iter().map(serde_json::Value::as_bool).collect();
            let Some(modes) = modes else {
                return Err(Error::plain(format!("{}: malformed non_escape modes for {symbol}", object.display())));
            };
            out.insert(symbol.to_string(), modes);
        }
    }
    Ok(out)
}

fn parse_abi_class(val: &serde_json::Value) -> Option<crate::core::Class> {
    let classes = crate::repr::parse_classes(val.as_str()?, false)?;
    (classes.len() == 1).then(|| classes[0])
}

/// Optional per-unit higher-order / lambda-set summaries (`"lss"`) and
/// physical unit signatures published by `.cpk` package objects.
fn package_lss_and_units(
    objects: &[PathBuf],
) -> Result<(
    std::collections::BTreeMap<String, crate::core::ImportedLssSummary>,
    std::collections::BTreeMap<String, crate::core::ImportedUnitAbi>,
)> {
    let mut lss_out = std::collections::BTreeMap::new();
    let mut unit_out = std::collections::BTreeMap::new();
    for object in objects {
        let abi = read_package_execution_shared(object)?;
        for unit in abi.get("units").and_then(serde_json::Value::as_array).into_iter().flatten() {
            let Some(symbol) = unit.get("symbol").and_then(serde_json::Value::as_str) else {
                continue;
            };
            if let Some(params_arr) = unit.get("params").and_then(serde_json::Value::as_array) {
                let params = params_arr
                    .iter()
                    .map(parse_abi_class)
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| Error::plain(format!("{}: malformed params class for {symbol}", object.display())))?;
                let result = match unit.get("result") {
                    None | Some(serde_json::Value::Null) => None,
                    Some(v) => Some(parse_abi_class(v).ok_or_else(|| {
                        Error::plain(format!("{}: malformed result class for {symbol}", object.display()))
                    })?),
                };
                let result_niche = unit.get("result_niche").and_then(|row| {
                    let [empty, payload, tag, negative, magnitude] = row.as_array()?.as_slice() else { return None };
                    let tag = tag.as_u64()?;
                    if tag > 1 || result != Some(crate::repr::Class::Obj)
                        || !params.iter().all(|c| matches!(c, crate::repr::Class::Raw | crate::repr::Class::Obj | crate::repr::Class::TObj))
                    {
                        return None;
                    }
                    let n = i128::from(magnitude.as_u64()?);
                    let word = i64::try_from(if negative.as_bool()? { -n } else { n }).ok()?;
                    Some((empty.as_str()?.to_owned(), payload.as_str()?.to_owned(), tag as usize, word))
                });
                unit_out.insert(symbol.to_string(), crate::core::ImportedUnitAbi { params, result, result_niche });
            }
            let Some(lss) = unit.get("lss").and_then(serde_json::Value::as_object) else {
                continue;
            };
            let ret_closed = lss
                .get("ret_closed")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false);
            let ret_params = lss
                .get("ret_params")
                .and_then(serde_json::Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .map(|v| v.as_u64().map(|n| n as usize))
                        .collect::<Option<Vec<_>>>()
                        .ok_or_else(|| Error::plain(format!("{}: malformed lss.ret_params for {symbol}", object.display())))
                })
                .transpose()?
                .unwrap_or_default();
            let ret_targets = lss
                .get("ret_targets")
                .and_then(serde_json::Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .map(|row| {
                            let items = row.as_array()?;
                            let sym = items.first()?.as_str()?.to_string();
                            let env_len = items.get(1)?.as_u64()? as usize;
                            let arity = items.get(2)?.as_u64()? as usize;
                            Some((sym, env_len, arity))
                        })
                        .collect::<Option<Vec<_>>>()
                        .ok_or_else(|| Error::plain(format!("{}: malformed lss.ret_targets for {symbol}", object.display())))
                })
                .transpose()?
                .unwrap_or_default();
            let called_params = lss
                .get("called_params")
                .and_then(serde_json::Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .map(serde_json::Value::as_bool)
                        .collect::<Option<Vec<_>>>()
                        .ok_or_else(|| Error::plain(format!("{}: malformed lss.called_params for {symbol}", object.display())))
                })
                .transpose()?
                .unwrap_or_default();
            lss_out.insert(
                symbol.to_string(),
                crate::core::ImportedLssSummary {
                    ret_closed,
                    ret_params,
                    ret_targets,
                    called_params,
                },
            );
        }
    }
    Ok((lss_out, unit_out))
}

/// The instance dictionaries the package objects define (`"dictionaries"`
/// in each ABI): for an instance a program checked against a package's
/// interface, code generation has its header but not its method units.
fn package_dictionaries(
    objects: &[PathBuf],
) -> Result<std::collections::BTreeMap<String, crate::core::ImportedDictionaryAbi>> {
    let mut out = std::collections::BTreeMap::new();
    for object in objects {
        let abi = read_package_execution_shared(object)?;
        let Some(rows) = abi.get("dictionaries").and_then(serde_json::Value::as_object) else { continue };
        for (symbol, row) in rows {
            let malformed = || Error::plain(format!("{}: malformed dictionary row for {symbol}", object.display()));
            let numbers = |value: &serde_json::Value| -> Option<Vec<usize>> {
                value.as_array()?.iter().map(|n| n.as_u64().map(|n| n as usize)).collect()
            };
            let names = row.get("methods").and_then(serde_json::Value::as_array).ok_or_else(malformed)?;
            let arities = row.get("arities").and_then(numbers).ok_or_else(malformed)?;
            let fields = row.get("fields").and_then(serde_json::Value::as_array)
                .and_then(|fields| fields.iter().map(parse_abi_class).collect::<Option<Vec<_>>>())
                .ok_or_else(malformed)?;
            let values = row.get("values").and_then(serde_json::Value::as_array)
                .and_then(|values| values.iter().map(numbers).collect::<Option<Vec<_>>>())
                .ok_or_else(malformed)?;
            let context_arity = row.get("context_arity").and_then(serde_json::Value::as_u64).ok_or_else(malformed)? as usize;
            if names.len() != arities.len() || values.len() != arities.len() || fields.len() != arities.len() {
                return Err(malformed());
            }
            let methods = names.iter().zip(arities)
                .map(|(name, arity)| name.as_str().map(|name| (name.to_string(), arity)))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(malformed)?;
            out.insert(symbol.clone(), crate::core::ImportedDictionaryAbi { context_arity, methods, fields, values });
        }
    }
    Ok(out)
}

/// The lent conventions the package objects publish: each unit row with a
/// `lent` vector (its worker only borrows those parameters) and the width
/// of the worker that takes them (`lent_width`). A row without them is a
/// unit whose symbol is owned, which is every unit of an older object.
fn package_lent_modes(objects: &[PathBuf]) -> Result<std::collections::BTreeMap<String, (Vec<bool>, usize)>> {
    let mut out = std::collections::BTreeMap::new();
    for object in objects {
        let abi = read_package_execution_shared(object)?;
        for unit in abi.get("units").and_then(serde_json::Value::as_array).into_iter().flatten() {
            let (Some(symbol), Some(lent), Some(width)) = (
                unit.get("symbol").and_then(serde_json::Value::as_str),
                unit.get("lent").and_then(serde_json::Value::as_array),
                unit.get("lent_width").and_then(serde_json::Value::as_u64),
            ) else {
                continue;
            };
            let modes: Option<Vec<bool>> = lent.iter().map(serde_json::Value::as_bool).collect();
            let Some(modes) = modes else {
                return Err(Error::plain(format!("{}: malformed lent modes for {symbol}", object.display())));
            };
            out.insert(symbol.to_string(), (modes, width as usize));
        }
    }
    Ok(out)
}

/// Refuse a link whose objects disagree about a lent convention: every
/// `lent_imports` row an object recorded (what its calls into another
/// object assumed) must be exactly what the linked objects publish.
/// Modes follow from bodies, so a dependency rebuilt from changed source
/// can move them while its contract stays put; this is the check that
/// turns that into "rebuild the dependent" rather than a count imbalance.
fn check_lent_imports(
    objects: &[PathBuf],
    published: &std::collections::BTreeMap<String, (Vec<bool>, usize)>,
) -> Result<()> {
    for object in objects {
        let abi = read_package_execution_shared(object)?;
        for row in abi.get("lent_imports").and_then(serde_json::Value::as_array).into_iter().flatten() {
            let symbol = row.get("symbol").and_then(serde_json::Value::as_str).unwrap_or("");
            let modes: Option<Vec<bool>> = row
                .get("lent")
                .and_then(serde_json::Value::as_array)
                .and_then(|m| m.iter().map(serde_json::Value::as_bool).collect());
            let width = row.get("lent_width").and_then(serde_json::Value::as_u64).map(|w| w as usize);
            let agrees = match (modes, width, published.get(symbol)) {
                (Some(m), Some(w), Some((pm, pw))) => &m == pm && w == *pw,
                _ => false,
            };
            if !agrees {
                return Err(Error::plain(format!(
                    "{}: compiled against a lent convention for {symbol} that the linked objects do not publish; rebuild it against the current dependency objects",
                    object.display()
                )));
            }
        }
    }
    Ok(())
}

pub(crate) fn read_package_execution(path: &Path) -> Result<serde_json::Value> {
    read_package_execution_shared(path).map(|abi| (*abi).clone())
}

/// [`read_package_execution`], read once per process: one build consults a
/// package object's execution interface several times (unit ABI, lent
/// modes, escape summaries, lent imports), and the base artifact's is large.
/// An entry is reused while the interface file keeps its length and
/// modification time.
fn read_package_execution_shared(path: &Path) -> Result<std::sync::Arc<serde_json::Value>> {
    type Memo = HashMap<PathBuf, (u64, Option<std::time::SystemTime>, std::sync::Arc<serde_json::Value>)>;
    static MEMO: std::sync::LazyLock<std::sync::Mutex<Memo>> = std::sync::LazyLock::new(Default::default);
    let abi_path = package_execution_path(path);
    let stamp = std::fs::metadata(&abi_path).ok().map(|meta| (meta.len(), meta.modified().ok()));
    if let Some((len, modified)) = stamp {
        if let Some((l, m, abi)) = MEMO.lock().unwrap_or_else(|e| e.into_inner()).get(path) {
            if *l == len && *m == modified {
                return Ok(abi.clone());
            }
        }
    }
    let document = crate::package_interfaces::read_abi(&abi_path)?;
    let abi = std::sync::Arc::new(checked_package_execution(path, &abi_path, document)?);
    if let Some((len, modified)) = stamp {
        MEMO.lock().unwrap_or_else(|e| e.into_inner()).insert(path.to_path_buf(), (len, modified, abi.clone()));
    }
    Ok(abi)
}

fn checked_package_execution(
    path: &Path,
    abi_path: &Path,
    document: crate::interface::JsonValue,
) -> Result<serde_json::Value> {
    use crate::interface::JsonValue as Contract;
    use serde_json::Value;

    #[crate::grows_stack]
    fn metadata(value: Contract) -> Result<Value> {
        Ok(match value {
            Contract::Null => Value::Null,
            Contract::Bool(value) => Value::Bool(value),
            Contract::Num(value) => value.into(),
            Contract::Str(value) => value.into(),
            Contract::Arr(items) => Value::Array(items.into_iter().map(metadata).collect::<Result<_>>()?),
            Contract::Obj(fields) => Value::Object(fields.into_iter().map(|(key, value)| {
                Ok((key, metadata(value)?))
            }).collect::<Result<_>>()?),
            _ => return Err(Error::plain("unexpected packed value in package execution metadata")),
        })
    }

    // The optimisation templates are read by `ifaceopt::load_package`; no
    // reader of this form uses them, and they are most of a large package.
    let document = match document {
        Contract::Obj(mut fields) => {
            fields.remove("optimisations");
            Contract::Obj(fields)
        }
        other => other,
    };
    let abi = metadata(document)?;
    let object = path.file_name().and_then(|name| name.to_str());
    if abi.get("schema").and_then(serde_json::Value::as_u64) != Some(1)
        || abi.get("kind").and_then(serde_json::Value::as_str) != Some("package-execution")
        || object.is_none()
        || abi.get("object").and_then(serde_json::Value::as_str) != object
    {
        return Err(Error::plain(format!(
            "{}: invalid package execution interface for {}",
            abi_path.display(),
            path.display()
        )));
    }
    let runtime_abi = abi.get("runtime_abi").and_then(serde_json::Value::as_u64);
    let expected_runtime_abi = crate::interface::RUNTIME_ABI_VERSION;
    if runtime_abi != Some(u64::from(expected_runtime_abi)) {
        let found = runtime_abi.map_or_else(|| "missing".into(), |version| version.to_string());
        return Err(Error::plain(format!(
            "{}: package object runtime ABI {found} does not match this compiler's {expected_runtime_abi}",
            abi_path.display()
        )));
    }
    Ok(abi)
}

pub(crate) fn package_object_modules(path: &Path) -> Result<Vec<String>> {
    let abi_path = package_execution_path(path);
    let (document, mut packed) = crate::package_interfaces::read_abi_and_identities(&abi_path)?;
    let abi = checked_package_execution(path, &abi_path, document)?;
    let expected_runtime_abi = crate::interface::RUNTIME_ABI_VERSION;
    let object_bytes =
        std::fs::read(path).map_err(|e| Error::plain(format!("{}: {e}", path.display())))?;
    let expected = abi
        .get("object_content_hash")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| {
            Error::plain(format!(
                "{}: package object ABI has no object_content_hash",
                abi_path.display()
            ))
        })?;
    let actual = crate::interface::content_hash_bytes(&object_bytes);
    if expected != actual {
        return Err(Error::plain(format!(
            "{}: object content hash does not match the package execution interface",
            path.display()
        )));
    }
    let modules = abi.get("modules").and_then(serde_json::Value::as_array)
        .ok_or_else(|| Error::plain(format!("{}: package object ABI has no modules array", path.display())))?
        .iter().map(|value| {
            let module = value.as_str().ok_or_else(|| Error::plain("package module entry is not a string"))?;
            if !packed.contains_key(module) {
                return Err(Error::plain(format!("{}: no interface for object module {module}", abi_path.display())));
            }
            Ok(module.to_owned())
        }).collect::<Result<Vec<_>>>()?;
    let interfaces = abi.get("interface_refs").and_then(serde_json::Value::as_array)
        .ok_or_else(|| Error::plain("package execution metadata is missing interface references"))?;
    for interface in interfaces {
        let row = interface.get("module").and_then(serde_json::Value::as_str)
            .zip(interface.get("iface_hash").and_then(serde_json::Value::as_str));
        let Some((module, expected_hash)) = row else {
            return Err(Error::plain("invalid interface row in package execution metadata"));
        };
        let (runtime_abi, actual_hash) = packed.remove(module).ok_or_else(|| Error::plain(format!(
            "{}: no interface for object module {module}", abi_path.display())))?;
        if runtime_abi != expected_runtime_abi {
            return Err(Error::plain(format!(
                "{}: package interface runtime ABI {} does not match this compiler's {expected_runtime_abi}",
                abi_path.display(), runtime_abi
            )));
        }
        if actual_hash != expected_hash {
            return Err(Error::plain(format!(
                "{}: interface hash does not match the package execution interface",
                abi_path.display()
            )));
        }
    }
    if !packed.is_empty() {
        return Err(Error::plain(format!("{}: object does not declare every packed interface", abi_path.display())));
    }
    Ok(modules)
}

fn object_paths(objects: &[PathBuf]) -> Vec<String> {
    objects
        .iter()
        .map(|path| path.display().to_string())
        .collect()
}

/// Write an optional monotonic driver-phase timestamp without changing compilation results.
///
pub(crate) fn read_proc_mem_mib() -> Option<(f64, f64)> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let mut rss = None;
    let mut hwm = None;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            rss = rest.split_whitespace().next()?.parse::<f64>().ok().map(|kb| kb / 1024.0);
        } else if let Some(rest) = line.strip_prefix("VmHWM:") {
            hwm = rest.split_whitespace().next()?.parse::<f64>().ok().map(|kb| kb / 1024.0);
        }
    }
    Some((rss?, hwm?))
}

/// Ask the system allocator to return unused free heap pages to the OS.
/// On Linux glibc, dropping gigabytes of AST/checker data structures otherwise
/// leaves pages resident in allocator arenas and inflates peak RSS across phases.
pub(crate) fn trim_allocator() {
    #[cfg(not(target_os = "wasi"))]
    unsafe {
        let _ = mimalloc::MiMalloc;
        extern "C" {
            fn mi_collect(force: bool);
        }
        mi_collect(true);
    }
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    unsafe {
        extern "C" {
            fn malloc_trim(pad: libc::size_t) -> libc::c_int;
        }
        let _ = malloc_trim(0);
    }
}

/// A caller creates the clock only when `CINCH_TRACE_DRIVER_PHASES` is present.
/// Trace output uses stderr and ignores write errors; no timestamp enters an artifact.
fn trace_driver_phase(started: Option<std::time::Instant>, phase: &str) {
    let mem_profile = std::env::var_os("CINCH_MEM_PROFILE").is_some();
    if started.is_some() || mem_profile {
        use std::io::Write;
        static MEM_START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        let elapsed = started
            .unwrap_or_else(|| *MEM_START.get_or_init(std::time::Instant::now))
            .elapsed()
            .as_secs_f64();
        if let Some((rss, hwm)) = mem_profile.then(read_proc_mem_mib).flatten() {
            let _ = writeln!(
                std::io::stderr().lock(),
                "cinch.driver.phase {phase} elapsed_seconds={elapsed:.6} rss_mib={rss:.1} hwm_mib={hwm:.1}"
            );
        } else if started.is_some() {
            let _ = writeln!(
                std::io::stderr().lock(),
                "cinch.driver.phase {phase} elapsed_seconds={elapsed:.6}"
            );
        }
    }
}

/// [`driver_with_profile`] with explicit options: the whole compile,
/// with the flags that are neither a mode nor a profile.
#[allow(clippy::too_many_arguments)]
pub fn driver_with_profile_opts(
    mode: Mode,
    stage_mode: StageMode,
    path: &Path,
    out: Option<&Path>,
    profile: &crate::core::TargetProfile,
    opts: &DriverOptions,
) -> Result<i32> {
    driver_with_profile_opts_impl(mode, stage_mode, path, out, profile, opts, None)
}

/// Run the ordinary production pipeline once, observing its actual counted
/// program before later coalescing and stack allocation. No CLI flag or second
/// compiler pipeline is introduced.
#[allow(clippy::too_many_arguments)]
pub fn driver_with_profile_opts_and_proof(
    mode: Mode,
    stage_mode: StageMode,
    path: &Path,
    out: Option<&Path>,
    profile: &crate::core::TargetProfile,
    opts: &DriverOptions,
    attachment: &mut dyn ProductionProofAttachment,
) -> Result<i32> {
    driver_with_profile_opts_impl(mode, stage_mode, path, out, profile, opts, Some(attachment))
}

#[allow(clippy::too_many_arguments)]
fn driver_with_profile_opts_impl(
    mode: Mode,
    stage_mode: StageMode,
    path: &Path,
    out: Option<&Path>,
    profile: &crate::core::TargetProfile,
    opts: &DriverOptions,
    mut proof_attachment: Option<&mut dyn ProductionProofAttachment>,
) -> Result<i32> {
    if proof_attachment.is_some() && mode == Mode::Check {
        return Err(Error::plain("a production proof attachment requires the actual ownership phase"));
    }
    let phase_trace =
        std::env::var_os("CINCH_TRACE_DRIVER_PHASES").map(|_| std::time::Instant::now());
    trace_driver_phase(phase_trace, "driver.begin");
    if mode != Mode::EmitObject && !opts.object_roots.is_empty() {
        return Err(Error::plain(
            "explicit object roots require emit-object mode",
        ));
    }
    if opts.interface_package_private.is_some() && mode != Mode::EmitObject {
        return Err(Error::plain("--interface-package-private requires emit-object mode"));
    }
    if opts.interface_package_only
        && (mode != Mode::EmitObject || !opts.emit_modules.is_empty() || !opts.package_objects.is_empty())
    {
        return Err(Error::plain("--interface-package-only requires a packed standalone object"));
    }
    check_execution_target(mode, profile, &opts.program_args)?;
    let mut emit_modules = opts.emit_modules.clone();
    // One build, two profiles (design/base-as-a-package.md, "Host and
    // target are different questions"): the host is this machine, and the
    // target is that machine unless the caller named a triple. Nothing
    // derives one from the other.
    let build = crate::core::BuildProfiles::of_target(profile);
    let profile = &build.target;
    if opts.shared && !opts.package_objects.is_empty() {
        return Err(Error::plain("shared libraries compile their full source closure; package objects are not supported"));
    }
    for native in &opts.native_objects {
        if native.to_string_lossy().starts_with('-') || !native.is_file() {
            return Err(Error::plain(format!("--native-object requires an existing file, not a linker option: {}", native.display())));
        }
    }
    if opts.shared && (mode != Mode::Build || profile.artifact != crate::core::ArtifactProfile::Native || !matches!(profile.os.as_str(), "linux" | "darwin")) {
        return Err(Error::plain("--shared applies to native build only"));
    }
    if !opts.native_objects.is_empty() && !matches!(mode, Mode::Build | Mode::Run) {
        return Err(Error::plain("--native-object applies to build and run"));
    }
    let mut parse_tokens = HashMap::new();
    // Interface checking admits the linked packages before the project
    // loads, so their modules' files are never opened.
    let mut imported = match opts.dependency_checking {
        DependencyChecking::Interface => import_package_interfaces(&opts.package_objects, profile)?,
        DependencyChecking::Source => ImportedPackages::default(),
    };
    let installed = installed_base::selected()?;
    if installed.is_some() && (proof_attachment.is_some() || opts.shared || opts.per_module) {
        return Err(Error::plain("the requested output requires a source base, not a compiled base"));
    }
    // Refuse a lowering scope the build's inputs contradict before any work.
    effective_lowering_scope(opts)?;
    let project = load_project_importing(
        path,
        &build,
        Some(&mut parse_tokens),
        None,
        opts.no_stdlib_discovery,
        (opts.dependency_checking == DependencyChecking::Interface).then_some(&mut imported),
        &opts.emit_modules,
    )?;
    // Pass precisely the objects that provided the checked headers to
    // lowering, cache lookup, relinking and execution.
    let discovered_opts;
    let opts = if imported.discovered.is_empty() {
        opts
    } else {
        if opts.shared || opts.interface_package_only {
            return Err(Error::plain("this output mode does not support installed package objects"));
        }
        let mut selected = opts.clone();
        selected.package_objects.append(&mut imported.discovered);
        discovered_opts = selected;
        &discovered_opts
    };
    // The final link is built from the closure, not from a string: every
    // contribution is tagged with the package that asked for it, raw
    // words need the root project's consent, and machine-local overrides
    // are applied last and recorded (section 4.3).
    let root_dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let project_root = crate::manifest::find_project_root(&root_dir)
        .unwrap_or_else(|| root_dir.clone());
    let workspace_root = crate::manifest::find_enclosing_workspace(&project_root)
        .unwrap_or_else(|| project_root.clone());
    let root_manifest = project
        .packages
        .iter()
        .find(|(dir, _, _)| dir == &project_root || dir == &root_dir)
        .map(|(_, declared, _)| declared);
    let mut consent: Vec<String> = root_manifest
        .map(|declared| declared.raw_link.clone())
        .unwrap_or_default();
    for name in &opts.allow_raw_link {
        if !consent.contains(name) {
            consent.push(name.clone());
        }
    }
    let local_link = root_manifest
        .map(|declared| declared.local_link.clone())
        .unwrap_or_default();
    let resolved_packages: Vec<(PathBuf, ResolvedPackage)> = project
        .packages
        .iter()
        .map(|(dir, _, resolved)| (dir.clone(), resolved.clone()))
        .collect();
    let link_plan = LinkPlan::build(
        &resolved_packages,
        &consent,
        &local_link,
        &{
            let mut words = lock_native_words(&workspace_root);
            if words.is_empty() && project_root != workspace_root {
                words = lock_native_words(&project_root);
            }
            if words.is_empty() && root_dir != project_root {
                words = lock_native_words(&root_dir);
            }
            for (name, resolved) in &opts.native_words {
                words.insert(name.clone(), resolved.clone());
            }
            words
        },
        &TargetFacts::of(profile),
    )?;
    if opts.print_link_plan {
        eprint!("{}", link_plan.describe());
    }
    if !opts.package_objects.is_empty() && emit_modules.is_empty() {
        let mut excluded = HashSet::new();
        for object in &opts.package_objects {
            excluded.extend(package_object_modules(object)?);
        }
        emit_modules = project
            .order
            .iter()
            .filter(|module| !excluded.contains(module.as_str()))
            .cloned()
            .collect();
    }
    let adapters = wit_for_source(path)?;
    // A native build or run links the base library from its artifact
    // (`crate::base_artifact`): the program's own modules are the ones this
    // compile defines, and the base units the artifact's object defines are
    // declared and linked from it instead of being emitted again.
    if let Some(base) = installed {
        base.check_inputs(profile, &project.order, &adapters)?;
    }
    let use_base_artifact = installed.is_some() || base_artifact_eligible(
        mode,
        opts,
        profile,
        &adapters,
        &project.order,
        &project.module_preludes,
        proof_attachment.is_some(),
    );
    if use_base_artifact && opts.package_objects.is_empty() && emit_modules.is_empty() {
        // Package selection above has already excluded linked modules.
        emit_modules = project.order.clone();
    }
    let query_cache_eligible = matches!(mode, Mode::Build | Mode::EmitIr)
        && (mode == Mode::Build || (out.is_some() && !opts.per_module))
        && !opts.no_query_cache
        && !opts.rebuild_store
        && std::env::var_os("CINCH_NO_QUERY_CACHE").is_none()
        && proof_attachment.is_none()
        && opts.dump_core.is_none()
        && !opts.array_report
        && !opts.array_report_json
        && opts.array_report_out.is_none()
        && opts.array_kernels_out.is_none()
        && !opts.escape_report
        && !opts
            .array_target
            .as_deref()
            .is_some_and(|t| t.contains("webgpu"));
    let query_cache_ctx: Option<(PathBuf, String, String, String)> = if query_cache_eligible {
        let (build_out, ir_path) = if mode == Mode::EmitIr {
            let p = out.expect("checked above").to_path_buf();
            (p.clone(), p)
        } else {
            let build_out = out.map(|p| p.to_path_buf()).unwrap_or_else(|| {
                path.with_extension(if opts.shared {
                    if profile.os == "darwin" { "dylib" } else { "so" }
                } else {
                    ""
                })
            });
            let ir_path = build_out.with_extension("ll");
            (build_out, ir_path)
        };
        let cache_path = crate::query_cache::cache_path_for_ir(&ir_path);
        // A module checked against its package's interface has no source
        // tokens here; the package's bytes key it instead (the epoch key
        // hashes every linked object and its interface package).
        let source_order: Vec<String> = project.order.iter().filter(|m| !imported.ifaces.contains_key(*m)).cloned().collect();
        if let Some(tokens_hash) = crate::query_cache::compute_tokens_hash(
            &source_order,
            &project.module_file,
            &project.module_preludes,
            &parse_tokens,
        ) {
            let mut epoch_key = crate::query_cache::compute_epoch_key(
                profile,
                stage_mode,
                opts,
                &emit_modules,
                &adapters,
            );
            // With package objects the module selection alone no longer
            // distinguishes IR which references the base from inline IR.
            if use_base_artifact {
                epoch_key.push_str(":base:");
                epoch_key.push_str(&crate::base_artifact::key(profile));
            }
            let link_plan_desc = link_plan.describe();
            if mode == Mode::EmitIr {
                if crate::query_cache::lookup_emit_ir(
                    &cache_path,
                    &ir_path,
                    &epoch_key,
                    &tokens_hash,
                ) {
                    if std::env::var_os("CINCH_DEBUG_QUERY_CACHE").is_some() {
                        eprintln!("cinch: query-cache hit (emit-ir)");
                    }
                    return Ok(0);
                }
                if std::env::var_os("CINCH_DEBUG_QUERY_CACHE").is_some() {
                    eprintln!("cinch: query-cache miss (emit-ir)");
                }
                Some((cache_path, epoch_key, tokens_hash, link_plan_desc))
            } else {
                // A build that linked instantiation objects records them
                // beside its entry; reusing its IR links them again, and
                // one gone from the cache sends the build back to source.
                let instantiated = crate::instantiate::recorded_for_cache(&cache_path);
                match crate::query_cache::lookup_build(
                    &cache_path,
                    &ir_path,
                    &build_out,
                    &epoch_key,
                    &tokens_hash,
                    &link_plan_desc,
                    profile,
                    opts,
                ) {
                    crate::query_cache::CacheLookup::UpToDate => {
                        if std::env::var_os("CINCH_DEBUG_QUERY_CACHE").is_some() {
                            eprintln!("cinch: query-cache hit (up-to-date)");
                        }
                        // The recorded objects are this build's inputs, and
                        // a reused build is a use of them: `cache gc` keeps
                        // them as long as a consumer keeps building.
                        crate::instantiate::touch_objects(&instantiated.unwrap_or_default());
                        return Ok(0);
                    }
                    crate::query_cache::CacheLookup::IrHit { ir_sha256 } if instantiated.is_some() => {
                        if std::env::var_os("CINCH_DEBUG_QUERY_CACHE").is_some() {
                            eprintln!("cinch: query-cache hit (ir-only)");
                        }
                        // The build reuses objects it linked before: that
                        // is a use of them, so `cache gc` does not age out
                        // an instantiation a consumer keeps asking for.
                        let instantiated = instantiated.unwrap_or_default();
                        crate::instantiate::touch_objects(&instantiated);
                        let mut objects = object_paths(&opts.package_objects);
                        objects.extend(object_paths(&instantiated));
                        if use_base_artifact {
                            let artifact = installed_base::artifact(profile)?;
                            objects.push(artifact.object.display().to_string());
                        }
                        objects.extend(
                            opts.native_objects
                                .iter()
                                .map(|p| p.to_string_lossy().into_owned()),
                        );
                        let refs: Vec<&str> = objects.iter().map(String::as_str).collect();
                        link_for(
                            &ir_path,
                            &build_out,
                            &refs,
                            &link_plan,
                            &LinkTarget { dead_strip: use_base_artifact, ..link_target(profile, opts) },
                        )?;
                        let link_key = crate::query_cache::compute_link_key(
                            &ir_sha256,
                            &link_plan_desc,
                            profile,
                            opts,
                        );
                        let out_sha256 = std::fs::read(&build_out)
                            .map(|b| crate::query_cache::sha256_bytes(&b))
                            .unwrap_or_default();
                        crate::query_cache::save_build(
                            &cache_path,
                            &crate::query_cache::BuildCacheEntry {
                                epoch: epoch_key,
                                tokens_hash,
                                ir_sha256,
                                link_key,
                                out_sha256,
                            },
                        );
                        return Ok(0);
                    }
                    crate::query_cache::CacheLookup::Miss | crate::query_cache::CacheLookup::IrHit { .. } => {
                        if std::env::var_os("CINCH_DEBUG_QUERY_CACHE").is_some() {
                            eprintln!("cinch: query-cache miss");
                        }
                        Some((cache_path, epoch_key, tokens_hash, link_plan_desc))
                    }
                }
            }
        } else {
            None
        }
    } else {
        None
    };
    let base_artifact = if use_base_artifact {
        Some(installed_base::artifact(profile)?)
    } else {
        None
    };
    let artifact_base = match (installed, &base_artifact, opts.dependency_checking) {
        (None, Some(artifact), DependencyChecking::Interface) => {
            Some(installed_base::from_artifact(artifact)?)
        }
        _ => None,
    };
    let active_base = installed.or(artifact_base.as_ref());
    let prelude = match active_base {
        Some(base) => base.import(&mut imported, profile)?,
        None => parse_prelude(&adapters)?,
    };
    let prelude_fixities = prelude.base.clone();
    let mut module_fixities: HashMap<String, FixityTable> = prelude.fixities.clone();
    let mut exported_fixities = prelude.exported_fixities.clone();
    let files_using_prelude: HashSet<String> = project
        .module_file
        .iter()
        .filter(|(name, _)| !project.module_preludes.get(*name).is_some_and(String::is_empty))
        .map(|(_, path)| path.display().to_string())
        .collect();
    let mut parsed_by_file: HashMap<String, HashMap<String, crate::ast::Module>> = HashMap::new();
    let empty_fixities = FixityTable::default();
    let mut modules: Vec<crate::ast::Module> = Vec::new();
    // Interface checking (design/interface-checking.md section 4.6): a
    // module a linked package provides is the header module its interface
    // describes, and its exported fixities come from that interface.
    // Each file parses once, at the position of its last module in
    // dependency order: every module of the file has its dependencies'
    // fixity tables by then.
    for name in &project.order {
        if let Some(header) = imported.headers.remove(name) {
            let table = exported_fixity_table(&imported.ifaces[name])?;
            module_fixities.insert(name.clone(), table.clone());
            exported_fixities.insert(name.clone(), table);
            modules.push(header);
            continue;
        }
        let file = &project.module_file[name];
        let key = file.display().to_string();
        let parsed = match parsed_by_file.entry(key) {
            std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::hash_map::Entry::Vacant(entry) => {
                let key = entry.key();
                // A `prelude: none` file sees only imported and local fixities.
                let base = if files_using_prelude.contains(key) {
                    &prelude_fixities
                } else {
                    &empty_fixities
                };
                let tokens = parse_tokens.remove(key).ok_or_else(|| {
                    Error::plain(format!("{key}: missing token stream for loaded source"))
                })?;
                let root_name = project
                    .file_root
                    .get(key.as_str())
                    .map(String::as_str)
                    .unwrap_or("");
                let allow_multi = project
                    .file_allow_multi
                    .get(key.as_str())
                    .copied()
                    .unwrap_or(true);
                let parsed = parse_source_tokens_with_root_opts(
                    &tokens,
                    key,
                    root_name,
                    allow_multi,
                    base,
                    &exported_fixities,
                )?;
                module_fixities.extend(parsed.fixities);
                exported_fixities.extend(parsed.exported_fixities);
                let mut by_name = HashMap::new();
                for module in parsed.modules {
                    by_name.entry(module.name.text.clone()).or_insert(module);
                }
                entry.insert(by_name)
            }
        };
        // The dependency order visits each module name once.
        let m = parsed
            .remove(name)
            .ok_or_else(|| Error::plain(format!("{file:?}: no module {name}")))?;
        modules.push(m);
    }
    drop(parse_tokens);
    drop(parsed_by_file);
    drop(exported_fixities);
    drop(prelude_fixities);
    drop(files_using_prelude);
    // Compile-time reachability (design/base-as-a-package.md, "Host and
    // target are different questions"): a module the build-time path
    // reaches has to resolve for the host, and the build compiles the
    // target's module set, so it has to resolve for the target too.
    // Ordinary code that reaches a module only the host resolves is
    // refused as unavailable for the target. Both decisions need the
    // parsed declarations, which is why they run here rather than in the
    // loader.
    refuse_unavailable_modules(&project, &modules, &build)?;
    // The embedded family is parsed apart from the project's modules, and
    // its `Prim.Sys` facade is where the target-conditional imports live.
    let unselected = if mode == Mode::EmitObject {
        unselected_backends(prelude.modules.iter().chain(modules.iter()), &build)?
    } else {
        HashSet::new()
    };
    let mut hashes: HashMap<String, String> = HashMap::new();
    let mut files: HashMap<String, String> = HashMap::new();
    let mut source_hashes = HashMap::new();
    for name in &project.order {
        let key = project.module_file[name].display().to_string();
        let digest = match imported.ifaces.get(name) {
            Some(iface) => iface.source_hash.clone(),
            None => source_hashes
                .entry(key.clone())
                .or_insert_with(|| crate::interface::content_hash(&project.sources[&key]))
                .clone(),
        };
        hashes.insert(name.clone(), digest);
        files.insert(name.clone(), key);
    }
    drop(source_hashes);
    // A source module beside the entry can shadow a source family copy.
    // Installed modules already carry the producer's source witnesses.
    if let Some(base) = active_base {
        for module in &base.package.modules {
            let name = &module.name;
            hashes.insert(name.clone(), imported.ifaces[name].source_hash.clone());
            files.insert(name.clone(), base_module_display(name));
        }
    } else {
        for (name, hash) in family_source_hashes() {
            let file = base_module_display(&name);
            hashes.entry(name.clone()).or_insert(hash);
            files.entry(name).or_insert(file);
        }
    }
    let dir = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let entry_stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let out_dir = dir.join("build");
    let manifest_path = out_dir.join(format!("{entry_stem}.manifest.json"));
    let prior_inputs = read_stage_snap(&out_dir.join(format!("{entry_stem}.stage.snap")));
    let (meta_plugins, root_package) = project
        .packages
        .first()
        .map(|(_, pkg, _)| (pkg.meta_plugins.clone(), pkg.name.clone()))
        .unwrap_or_default();
    let mut linked_only = std::collections::BTreeMap::new();
    let mut push_world_cpk = |cpk_path: &Path| {
        let loaded = if let Some(ifaces) = imported.companions.remove(cpk_path) {
            ifaces
        } else if cpk_path.is_file() {
            let Ok(rows) = crate::package_interfaces::read_interfaces(cpk_path) else { return };
            rows.into_iter().map(|(iface, _)| iface).collect()
        } else {
            return;
        };
        for iface in loaded {
            if !imported.ifaces.contains_key(&iface.module) {
                linked_only.entry(iface.module.clone()).or_insert(iface);
            }
        }
    };
    for obj in opts.package_objects.iter().chain(opts.lent_objects.iter()) {
        push_world_cpk(&package_execution_path(obj));
        push_world_cpk(&obj.with_extension("cpk"));
    }
    // A source-checked base only lends its ABI. An installed base supplies
    // instantiation templates and dictionaries like any other package.
    // Neither is a second copy of the program's world meta facts.
    // Query lookup used the caller's options. The epoch already includes
    // the base artifact key; its derived lent object is not a second input.
    let query_opts = opts;
    let base_object_opts;
    let opts = match &base_artifact {
        Some(artifact) => {
            let mut with_base = opts.clone();
            if active_base.is_some() {
                with_base.package_objects.push(artifact.object.clone());
                with_base.lowering_scope = Some(effective_lowering_scope(opts)?);
            } else {
                with_base.lent_objects.push(artifact.object.clone());
            }
            base_object_opts = with_base;
            &base_object_opts
        }
        None => opts,
    };
    let sarif_files = files.clone();
    let sarif_cap = Some(std::sync::Arc::new(std::sync::Mutex::new(Vec::<
        crate::meta_driver::MetaDiagnosticRecord,
    >::new())));
    let scx = StagingCx {
        fixities: module_fixities,
        files,
        display_files: project.display.clone(),
        provenance_files: provenance_files(&project),
        imported: imported.ifaces,
        prior_inputs,
        mode: stage_mode,
        workdir: dir.clone(),
        entry_modules: project.entry_modules.clone(),
        schema_tool: std::env::var("CINCH_SCHEMA_TOOL").ok(),
        machine_inspect_only: false,
        machine_trace_query: None,
        meta_plugins,
        root_package,
        module_owners: project.owner.clone(),
        is_root_target: mode != Mode::EmitObject && !opts.shared,
        active_meta_uses: HashMap::new(),
        run_meta_tests: false,
        linked_only,
        captured_meta_diagnostics: sarif_cap.clone(),
        demand_elab_info: false,
        demand_core_tables: Default::default(),
    };
    let prelude_module_names: Vec<String> = prelude
        .modules
        .iter()
        .map(|m| m.name.text.clone())
        .collect();
    let mut query_engine = query::Engine::<query::Value>::new();
    for pname in &prelude_module_names {
        let h = hashes.get(pname).cloned().unwrap_or_default();
        query_engine.set_input_with_durability(
            &format!("source:{pname}"),
            query::Value::Text(h),
            query::Durability::High,
        );
    }
    for name in &project.order {
        let h = hashes.get(name).cloned().unwrap_or_default();
        query_engine.set_input_with_durability(
            &format!("source:{name}"),
            query::Value::Text(h),
            query::Durability::Low,
        );
    }
    trace_driver_phase(phase_trace, "check.begin");
    let check_res = if let Some(attachment) = proof_attachment.as_deref_mut() {
        check::check_program_with_interface_hashes_source(
            &prelude.modules,
            &modules,
            &hashes,
            &scx,
            &adapters,
            profile,
            &project.module_preludes,
        )
        .and_then(|(mut checked, ifaces, hashes, report)| {
            if let Some(artifact) = attachment.runtime_artifact(&checked.context())? {
                checked = checked.with_runtime_artifact(artifact).map_err(Error::plain)?;
            }
            let (program, header) = checked.into_production_parts();
            Ok((program, ifaces, hashes, report, Some(header)))
        })
    } else {
        let prelude_modules = prelude.modules;
        check::with_compact_native_tables(|| {
            check::check_program_with_interface_hashes_owned(
                prelude_modules,
                modules,
                &hashes,
                &scx,
                &adapters,
                profile,
                &project.module_preludes,
            )
        })
        .map(|(program, ifaces, hashes, report)| (program, ifaces, hashes, report, None))
    };
    let (program, ifaces, iface_hashes, report, source_header) = match check_res {
        Ok(ok) => ok,
        Err(err) => {
            if opts.format == OutputFormat::Sarif {
                let mut diags = sarif_cap
                    .as_ref()
                    .and_then(|c| c.lock().ok())
                    .map(|g| g.clone())
                    .unwrap_or_default();
                if diags.is_empty() {
                    let code = err
                        .message
                        .split(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_')
                        .find(|tok| tok.starts_with("E-"))
                        .unwrap_or("E-CHECK")
                        .to_string();
                    diags.push(crate::meta_driver::MetaDiagnosticRecord {
                        severity: "Error".into(),
                        code,
                        module: project.entry_modules.first().cloned().unwrap_or_default(),
                        span: err.span.unwrap_or_else(|| crate::lexer::Span::new(1, 1)),
                        message: err.message.clone(),
                        notes: Vec::new(),
                        target: None,
                        derivation: None,
                        code_flow: Vec::new(),
                        suggest_edit: None,
                    });
                }
                let sarif = crate::sarif::render_sarif_report(&diags, &sarif_files);
                println!("{sarif}");
                let _ = std::io::Write::flush(&mut std::io::stdout());
            } else if let Some(diags) = sarif_cap
                .as_ref()
                .and_then(|c| c.lock().ok())
                .map(|g| g.clone())
            {
                let mut skipped_primary = false;
                for rec in &diags {
                    if !skipped_primary
                        && rec.severity == "Error"
                        && err
                            .message
                            .contains(&format!("E-META-DIAGNOSTIC [{}]: {}", rec.code, rec.message))
                    {
                        skipped_primary = true;
                        continue;
                    }
                    eprintln!(
                        "cinch: {}:{}: {} [{}]: {}",
                        rec.module,
                        rec.span.line(),
                        rec.severity.to_lowercase(),
                        rec.code,
                        rec.message
                    );
                }
            }
            return Err(err);
        }
    };
    let project_entry_modules = project.entry_modules;
    let project_order = project.order;
    let project_sccs = project.sccs;
    let project_availability = project.availability;
    let workdir = scx.workdir.clone();
    let source_hashes_for_query = hashes;
    drop(project.sources);
    drop(project.module_file);
    drop(project.module_preludes);
    drop(project.packages);
    // Keep only the names needed to enforce the lowering boundary. The
    // checked world documents can be released with the staging context.
    let mut package_exports = HashSet::new();
    if !opts.package_objects.is_empty() && effective_lowering_scope(opts)? != crate::interface::LoweringScope::Whole {
        let mut packages = HashSet::new();
        for object in &opts.package_objects {
            packages.extend(package_object_modules(object)?);
        }
        for iface in scx.world_interfaces().filter(|i| packages.contains(&i.module)) {
            package_exports.extend(iface.exports.values.iter().map(|value| value.symbol.clone()));
            for class in &iface.exports.signatures {
                package_exports.extend(class.methods.iter().map(|method| format!("{}.{}.{}.default", iface.module, class.name, method.name)));
            }
        }
    }
    drop(scx);
    trim_allocator();
    let hashes = iface_hashes;
    for (iface, h) in ifaces.iter().zip(hashes.iter()) {
        if let Some(scc_h) = &iface.scc_hash {
            query_engine.set_input_with_durability(
                &format!("scc_hash:{}", iface.module),
                query::Value::Text(scc_h.clone()),
                query::Durability::Low,
            );
        }
        query_engine.set_input_with_durability(
            &format!("iface_hash:{}", iface.module),
            query::Value::Text(h.clone()),
            query::Durability::Low,
        );
    }
    {
        let mut qmodules: std::collections::BTreeMap<String, query::ModuleView<'_>> =
            std::collections::BTreeMap::new();
        for iface in &ifaces {
            let sh = source_hashes_for_query
                .get(&iface.module)
                .map(String::as_str)
                .unwrap_or("");
            qmodules.insert(
                iface.module.clone(),
                query::ModuleView {
                    source_hash: sh,
                    iface,
                    fns: &[],
                },
            );
        }
        let mut qstate = query::QueryState::of(
            qmodules,
            &program,
            std::collections::BTreeMap::new(),
            std::collections::BTreeMap::new(),
        );
        qstate.high_durability_modules = prelude_module_names.iter().cloned().collect();
        for iface in &ifaces {
            qstate
                .items
                .insert(iface.module.clone(), vec![format!("m:{}.", iface.module)]);
            if !iface.call_summary.summary_digest.is_empty() {
                qstate.core_analysis_facts.insert(
                    (iface.module.clone(), query::CoreFactKind::CallSummary),
                    iface.call_summary.summary_digest.clone(),
                );
            }
        }
        let reg = crate::meta_tables::TableRegistry::with_builtins();
        for (tname, rows) in &report.meta_tables {
            if rows.is_empty() {
                continue;
            }
            if let Some(schema) = reg.lookup(tname) {
                let scope = match schema.step {
                    crate::meta_tables::TableStep::Step4World => crate::meta_tables::MetaScope::World,
                    _ => crate::meta_tables::MetaScope::Package,
                };
                qstate.meta_tables.insert(
                    (scope, schema.id),
                    crate::meta_tables::CanonicalRows::from_meta_rows(
                        schema.id,
                        scope,
                        schema.lattice.is_some(),
                        schema.columns.len() as u16,
                        rows.clone(),
                    ),
                );
                qstate.demanded_tables.insert((scope, schema.id));
            }
        }
        for (m, names) in &report.generated {
            if !names.is_empty() {
                qstate.generated_decls.insert(m.clone(), names.join("\n"));
            }
        }
        for f in &program.fns {
            qstate.core_analysis_facts.insert(
                (f.id.to_string(), query::CoreFactKind::Usage),
                format!("params={}", f.params.len()),
            );
        }
        let _ = query::analyze(&mut query_engine, &mut qstate);
    }
    drop(source_hashes_for_query);
    if opts.format == OutputFormat::Sarif {
        let sarif = crate::sarif::render_sarif_report(&report.meta_diagnostics, &sarif_files);
        println!("{sarif}");
        let _ = std::io::Write::flush(&mut std::io::stdout());
    } else if !report.meta_diagnostics.is_empty() {
        for rec in &report.meta_diagnostics {
            eprintln!(
                "cinch: {}:{}: {} [{}]: {}",
                rec.module,
                rec.span.line(),
                rec.severity.to_lowercase(),
                rec.code,
                rec.message
            );
        }
    }
    if !report.meta_artifacts.is_empty() {
        for art in &report.meta_artifacts {
            crate::pkg::write_confined_artifact(&workdir, &art.rel_path, art.content.as_bytes())?;
        }
    }
    if opts.model_fail_on_capped() {
        if let Some(m) = report.machines.iter().find(|m| m.capped) {
            return Err(Error::at(
                m.span,
                format!(
                    "machine `{}.{}` hit state exploration cap (`max_states = {}`, explored {} states); raise `max_states` or remove `--model-fail-on-capped`",
                    m.module,
                    m.name,
                    m.max_states,
                    m.states.len()
                ),
            ));
        }
    }
    trace_driver_phase(phase_trace, "check.end");
    trace_driver_phase(phase_trace, "contracts.begin");
    // Metadata boundary checks (design note, section 3).
    // Each interface's contract hash, rendered once for this compile: the
    // chain check and the artifacts written below both read it.
    let dump = CoreDump::new(opts, profile, &project_entry_modules, &out_dir, &entry_stem);
    // What this build lowered against (design/interface-checking.md
    // decision 3): each module's contract hash, and in a whole-program
    // build its body hash too. Recorded before the interfaces are released.
    let lowering_scope = effective_lowering_scope(opts)?;
    let lowered_against: Vec<(String, String, Option<String>)> = ifaces
        .iter()
        .zip(&hashes)
        .map(|(iface, hash)| {
            let body = (lowering_scope == crate::interface::LoweringScope::Whole).then(|| iface.body_hash());
            (iface.module.clone(), hash.clone(), body)
        })
        .collect();
    // Key by the module names retained for lowering. Executable builds
    // release their interfaces before the manifest is written.
    let contract_hashes: std::collections::BTreeMap<&str, String> =
        lowered_against.iter().map(|(name, _, _)| name.as_str()).zip(hashes).collect();
    let (ifaces, early_iface_assumptions) = {
        crate::interface::verify_chain_with(&ifaces, &contract_hashes)
            .map_err(|e| Error::plain(e.to_string()))?;
        crate::interface::check_coherence(&ifaces)
            .map_err(|e| Error::plain(e.to_string()))?;
        if mode != Mode::Check
            && mode != Mode::EmitObject
            && dump.stage().is_none()
        {
            std::fs::create_dir_all(&out_dir)
                .map_err(|e| Error::plain(format!("{}: {e}", out_dir.display())))?;
            let path = out_dir.join(format!("{entry_stem}.cpk"));
            let rows: Vec<_> = ifaces
                .iter()
                .map(|iface| (iface, contract_hashes[iface.module.as_str()].as_str()))
                .collect();
            crate::package_interfaces::publish_interfaces(&path, &rows)?;
            let mut prims: Vec<String> = Vec::new();
            let mut foreign: Vec<String> = Vec::new();
            let mut declared: Vec<String> = Vec::new();
            for i in &ifaces {
                prims.extend(i.assumptions.primitives.iter().cloned());
                foreign.extend(i.assumptions.foreign.iter().cloned());
                declared.extend(i.assumptions.declared.iter().cloned());
            }
            drop(ifaces);
            trim_allocator();
            (Vec::new(), Some((prims, foreign, declared)))
        } else {
            (ifaces, None)
        }
    };
    trace_driver_phase(phase_trace, "contracts.end");
    trace_driver_phase(phase_trace, "interface_bodies.begin");
    // Interface optimisations (design/inline-unfolding-policy.md section
    // 12, mechanism A): the unfoldings a library artifact carries join the
    // inliner as foreign bodies, and the units they describe are external
    // to this compilation. The checked program still holds those bodies
    // (the embedded family is checked first), so they are removed here,
    // which is exactly the separate-compilation shape the artifact exists
    // for. A unit of a module this compilation defines keeps its own body:
    // a source module shadows the external one.
    let mut program = program;
    // The templates the linked packages carry for their polymorphic units.
    // A reference to one at a class vector no linked object defines is
    // instantiated from them into an instantiation object, never copied
    // into this program (design/interface-checking.md section 4.9). Only a
    // dependency checked from source at `whole` scope has its own bodies in
    // this program, and copies them itself.
    let package_templates: Vec<crate::core::FnDef> = if opts.package_objects.is_empty() {
        Vec::new()
    } else {
        let mut packages = HashSet::new();
        for object in &opts.package_objects {
            packages.extend(package_object_modules(object)?);
        }
        let mut seen = HashSet::new();
        let mut templates = Vec::new();
        for object in &opts.package_objects {
            let path = package_execution_path(object);
            let units = match imported.templates.remove(&path) {
                Some(units) => units,
                None => crate::ifaceopt::load_package(&path)?.templates,
            };
            templates.extend(units.into_iter().filter(|t| {
                crate::core::symbol_has_module_prefix(&t.id.symbol(), &packages) && seen.insert(t.id.to_string())
            }));
        }
        templates
    };
    if !opts.package_objects.is_empty() && lowering_scope != crate::interface::LoweringScope::Whole {
        // At `local` and `module` scope a linked package's exports are
        // opaque: no body of its crosses into this program, and a
        // dependency checked from source gives up the checked bodies of its
        // own definitions here, after every check has run: every unit its
        // object defines, every value it exports and every class default it
        // declares, with their lifted parts. A copy made for this program
        // under the package's name stays: the object cannot define it, and
        // it is the program's private unit. The program then lowers against
        // the package's object, and its instantiation objects, exactly as it
        // does checked from the interface.
        let (_, provided) = package_lss_and_units(&opts.package_objects)?;
        let mut packages = HashSet::new();
        let mut own = package_exports;
        own.extend(provided.into_keys());
        for object in &opts.package_objects {
            packages.extend(package_object_modules(object)?);
        }
        program.fns.retain(|f| {
            // Constructor rows describe layout even when the linked
            // object owns the callable entry. A string literal, for
            // example, needs its descriptor without calling the unit.
            let unit = f.id.as_str();
            f.ctor.is_some() || !crate::core::symbol_in_modules(unit, &packages)
                || !crate::core::symbol_in_modules(unit.strip_suffix("#tail").unwrap_or(unit), &own)
        });
    }
    let mut foreign: Vec<crate::core::FnDef> = Vec::new();
    trace_driver_phase(phase_trace, "interface_bodies.end");
    if !opts.package_objects.is_empty() || !opts.lent_objects.is_empty() {
        let sources: Vec<PathBuf> = opts
            .package_objects
            .iter()
            .chain(&opts.lent_objects)
            .cloned()
            .collect();
        let (imported_lss, imported_units) = package_lss_and_units(&sources)?;
        let mut ext_mods = HashSet::new();
        for object in &opts.package_objects {
            ext_mods.extend(package_object_modules(object)?);
        }
        let mut ext_list: Vec<String> = ext_mods.into_iter().collect();
        ext_list.sort();
        program.imported_lss = imported_lss;
        program.imported_units = imported_units;
        program.imported_dictionaries = package_dictionaries(&opts.package_objects)?;
        for object in &opts.package_objects {
            let abi = read_package_execution_shared(object)?;
            if let Some(rows) = abi.get("method_families") {
                crate::specialize::import_families(&mut program, rows)?;
            }
        }
        program.external_modules = ext_list;
        if lowering_scope == crate::interface::LoweringScope::Whole
            && mode != Mode::EmitObject
        {
            let mut present_fns: HashSet<String> = program
                .fns
                .iter()
                .chain(&foreign)
                .map(|f| f.id.to_string())
                .collect();
            let mut present_prims: HashSet<String> = program
                .prims
                .iter()
                .chain(&program.imported_prims)
                .map(|p| p.unit.clone())
                .collect();
            for object in &opts.package_objects {
                let cpk_path = package_execution_path(object);
                if cpk_path.exists() {
                    if let Ok(table) = crate::ifaceopt::load_package(&cpk_path) {
                        for b in table.bodies {
                            if present_fns.insert(b.id.to_string()) {
                                foreign.push(b);
                            }
                        }
                        for p in table.prims {
                            if present_prims.insert(p.unit.clone()) {
                                program.imported_prims.push(p);
                            }
                        }
                    }
                }
            }
        }
    }
    // The instantiations the linked package objects demand: copies of
    // another package's polymorphic units they call at a class vector no
    // object defines. A package records them and never embeds them; the
    // final link instantiates each once, with the program's own.
    let mut package_demands: std::collections::BTreeSet<crate::instantiate::Demand> = std::collections::BTreeSet::new();
    if matches!(mode, Mode::Build | Mode::Run) {
        for object in &opts.package_objects {
            let abi = read_package_execution_shared(object)?;
            for row in abi.get("instantiation_demands").and_then(serde_json::Value::as_array).into_iter().flatten() {
                let demand = row.as_array().and_then(|row| {
                    let unit = row.first()?.as_str()?.to_string();
                    let classes = crate::repr::parse_classes(row.get(1)?.as_str()?, false)?;
                    Some((unit, classes))
                });
                package_demands.insert(demand.ok_or_else(|| {
                    Error::plain(format!("{}: malformed instantiation demand", object.display()))
                })?);
            }
        }
    }
    // What this build instantiates from: its checked program without its
    // own modules, and the packages' templates and contracts. Only a build
    // that can demand an instantiation keeps it: one checking dependencies
    // from their interfaces, one lowering below `whole` scope, and a final
    // link whose packages demand some.
    let mut instantiator = (!package_templates.is_empty()
        && mode != Mode::Check
        && (active_base.is_some() || opts.dependency_checking == DependencyChecking::Interface
            || lowering_scope != crate::interface::LoweringScope::Whole
            || !package_demands.is_empty()))
    .then(|| -> Result<crate::instantiate::Instantiator> {
        let own: HashSet<&str> = emit_modules.iter().map(String::as_str).collect();
        let mut source = program.clone();
        source.fns.retain(|f| !crate::core::symbol_in_modules(&f.id.symbol(), &own));
        source.instances.retain(|i| !crate::core::symbol_in_modules(&i.id.symbol(), &own));
        source.main = None;
        let mut contracts = Vec::new();
        for object in &opts.package_objects {
            let abi = read_package_execution_shared(object)?;
            for row in abi.get("interface_refs").and_then(serde_json::Value::as_array).into_iter().flatten() {
                if let (Some(module), Some(hash)) = (
                    row.get("module").and_then(serde_json::Value::as_str),
                    row.get("iface_hash").and_then(serde_json::Value::as_str),
                ) {
                    contracts.push((module.to_string(), hash.to_string()));
                }
            }
        }
        contracts.sort();
        contracts.dedup();
        Ok(crate::instantiate::Instantiator::new(source, package_templates, contracts))
    })
    .transpose()?;
    if let Some(inst) = &mut instantiator {
        crate::specialize::plan_linked_families(&mut program, &inst.templates, &package_demands);
        inst.source.imported_families = program.imported_families.clone();
        if lowering_scope == crate::interface::LoweringScope::Whole
            && matches!(mode, Mode::Build | Mode::Run | Mode::EmitIr)
            && proof_attachment.is_none()
        {
            inst.expose_callbacks(&mut program);
        }
        crate::instantiate::bind_dictionary_slots(&mut program, &inst.templates);
    }
    // Core dumps (design/core-output.md section 2): the checked program
    // prints here, and the ownership stage prints the count pass applied to
    // that same program, which is why the two are target independent.
    let mut core_rows: Vec<CoreRow> = Vec::new();
    if dump.wants(crate::coretext::Stage::Checked)
        || (mode == Mode::Check && dump.stage().is_some())
    {
        dump.write(&program, crate::coretext::Stage::Checked, &ifaces, &mut core_rows)?;
    }
    // The dump prints what the pipeline's counting would produce, so it
    // routes through the same entry: `rc::insert` is the all-owned
    // convention and runs no borrow inference at all, which made every
    // `--dump-core owned` show owned parameters and hid the analysis's
    // result from the one artifact a reader debugs ownership with.
    let owned_program = if dump.wants(crate::coretext::Stage::Owned) && mode != Mode::Check {
        Some(count_program(program.clone(), profile, opts, mode, &emit_modules)?)
    } else {
        None
    };
    if let Some(owned) = &owned_program {
        dump.write(owned, crate::coretext::Stage::Owned, &ifaces, &mut core_rows)?;
    }
    drop(owned_program);
    // A closed program is pruned by reach before it is optimised: the
    // embedded prelude is checked whole, but driving, specialisation, the
    // simplifier and code generation only see what the program reaches, so
    // a two-line program no longer optimises the whole base library to
    // emit a few hundred lines. The prelude's constructors, instances and
    // primitives are not roots of their own here (an instance lives when a
    // live body builds its dictionary); a rewrite rule's template is a
    // root, since driving may introduce what it names. The sweep after
    // inlining still runs, with the full rules.
    let closed_build = matches!(mode, Mode::Build | Mode::Run | Mode::EmitIr)
        && (emit_modules.is_empty() || base_artifact.is_some())
        && opts.package_objects.is_empty();
    let whole_latch_build = lowering_scope == crate::interface::LoweringScope::Whole
        && matches!(mode, Mode::Build | Mode::Run | Mode::EmitIr)
        && (emit_modules.is_empty() || base_artifact.is_some());
    if (closed_build && std::env::var_os("CINCH_NO_PRUNE").is_none()) || whole_latch_build {
        let mut roots: Vec<String> = Vec::new();
        let mut mentioned: Vec<String> = Vec::new();
        for rule in &program.rewrites {
            crate::simplify::units_mentioned(&rule.template, &mut mentioned);
            if let Some(require) = &rule.require {
                crate::simplify::units_mentioned(require, &mut mentioned);
            }
        }
        roots.extend(mentioned);
        for a in &adapters {
            for b in &a.bindings {
                if b.export {
                    roots.push(b.impl_unit.clone());
                }
            }
        }
        let prelude_modules: std::collections::HashSet<String> = prelude_module_names
            .iter()
            .filter(|m| !project_order.contains(m))
            .cloned()
            .collect();
        if closed_build && std::env::var_os("CINCH_NO_PRUNE").is_none() {
            crate::simplify::prune_excluding(&mut program, &roots, &prelude_modules);
        }
        if whole_latch_build {
            crate::simplify::fold_inactive_runtime_latch(
                &mut program,
                &mut foreign,
                &roots,
                &prelude_modules,
            );
            if closed_build && std::env::var_os("CINCH_NO_PRUNE").is_none() {
                crate::simplify::prune_excluding(&mut program, &roots, &prelude_modules);
            }
        }
        trim_allocator();
    }
    drop(project_order);
    // Specialization (supercompilation and JIT specification sections
    // 2-5): every residual program is rechecked before installation, and
    // the report records where specialization stopped.
    trace_driver_phase(phase_trace, "optimization.begin");
    if std::env::var_os("CINCH_MEM_PROFILE").is_some() {
        let mut core_nodes = 0usize;
        let mut app_args = 0usize;
        let mut calts = 0usize;
        let mut cpat_fields = 0usize;
        let mut str_bytes = 0usize;
        #[crate::grows_stack]
        fn walk_stats(e: &crate::core::Core, cn: &mut usize, aa: &mut usize, ca: &mut usize, cf: &mut usize, sb: &mut usize) {
            *cn += 1;
            match e {
                crate::core::Core::App(h, args) => {
                    *aa += args.capacity();
                    walk_stats(h, cn, aa, ca, cf, sb);
                    for a in args { walk_stats(a, cn, aa, ca, cf, sb); }
                }
                crate::core::Core::Case { scrut, alts } => {
                    *ca += alts.capacity();
                    walk_stats(scrut, cn, aa, ca, cf, sb);
                    for a in alts {
                        if let crate::core::CPat::Con { fields, classes, .. } = &a.pat {
                            *cf += fields.len() + classes.len();
                        }
                        walk_stats(&a.body, cn, aa, ca, cf, sb);
                    }
                }
                crate::core::Core::Let(_, _, v, b) => {
                    walk_stats(v, cn, aa, ca, cf, sb);
                    walk_stats(b, cn, aa, ca, cf, sb);
                }
                crate::core::Core::If(c, t, f) => {
                    walk_stats(c, cn, aa, ca, cf, sb);
                    walk_stats(&t.body, cn, aa, ca, cf, sb);
                    walk_stats(&f.body, cn, aa, ca, cf, sb);
                }
                crate::core::Core::Join { body, rest, .. } => {
                    walk_stats(body, cn, aa, ca, cf, sb);
                    walk_stats(rest, cn, aa, ca, cf, sb);
                }
                crate::core::Core::Jump { args, .. } => {
                    *aa += args.capacity();
                    for a in args { walk_stats(a, cn, aa, ca, cf, sb); }
                }
                crate::core::Core::ConstString { bytes, .. } | crate::core::Core::ConstBytes(bytes) => {
                    *sb += bytes.capacity();
                }
                crate::core::Core::DictProj(x, ..) | crate::core::Core::Proj(x, _)
                | crate::core::Core::ClosureIs { closure: x, .. } | crate::core::Core::ClosureEnv { closure: x, .. }
                | crate::core::Core::Demand(x, _) | crate::core::Core::LazyInit(_, x)
                | crate::core::Core::BoxInit(_, x, _) | crate::core::Core::BoxGet(x, _)
                | crate::core::Core::BoxClear(x, _) | crate::core::Core::RefSet(_, x, _)
                | crate::core::Core::Dup(_, _, x) | crate::core::Core::Drop(_, _, x) => {
                    walk_stats(x, cn, aa, ca, cf, sb);
                }
                crate::core::Core::Release(r) => walk_stats(&r.body, cn, aa, ca, cf, sb),
                crate::core::Core::InstDict(_, args, _) | crate::core::Core::Lam { env: args, .. }
                | crate::core::Core::Reuse { args, .. } => {
                    for a in args { walk_stats(a, cn, aa, ca, cf, sb); }
                }
                crate::core::Core::Quote { holes, body, .. } => {
                    for h in holes { walk_stats(h, cn, aa, ca, cf, sb); }
                    if let Some(b) = body { walk_stats(b, cn, aa, ca, cf, sb); }
                }
                _ => {}
            }
        }
        for f in &program.fns {
            walk_stats(&f.body, &mut core_nodes, &mut app_args, &mut calts, &mut cpat_fields, &mut str_bytes);
        }
        eprintln!(
            "cinch.mem.program fns={} core_nodes={} app_args={} calts={} cpat_fields={} str_kib={} rewrites={} prims={} laws={} plans={} foreigns={} sizeof_core={} sizeof_calt={}",
            program.fns.len(),
            core_nodes,
            app_args,
            calts,
            cpat_fields,
            str_bytes / 1024,
            program.rewrites.len(),
            program.prims.len(),
            program.laws.len(),
            program.plans.len(),
            program.foreigns.len(),
            std::mem::size_of::<crate::core::Core>(),
            std::mem::size_of::<crate::core::CAlt<crate::core::Core>>(),
        );
    }
    let checked_templates = if mode == Mode::EmitObject && !opts.interface_package_only {
        Some(program.clone())
    } else {
        None
    };
    let mut collector_origins = None;
    let (mut program, mut opt, method_families) = if mode == Mode::Check {
        // Contract and checked-Core output use the checked program.
        (program, crate::core::OptReport::default(), Vec::new())
    } else if mode == Mode::EmitObject {
        if proof_attachment.is_some() {
            let (program, report, families, origins) =
                crate::specialize::optimize_object_with_foreign_and_origins(
                    &program, profile, &opts.object_roots, &foreign, &opts.simplifier())?;
            collector_origins = Some(origins);
            (program, report, families)
        } else {
        crate::specialize::optimize_object_with_foreign(
            &program,
            profile,
            &opts.object_roots,
            &foreign,
            &opts.simplifier(),
        )?
        }
    } else {
        if proof_attachment.is_some() {
            let (program, report, origins) =
                crate::specialize::optimize_with_foreign_and_origins(
                    &program, profile, &foreign, &opts.simplifier())?;
            collector_origins = Some(origins);
            (program, report, Vec::new())
        } else {
            let (program, opt) =
                crate::specialize::optimize_with_foreign_owned(program, profile, &foreign, &opts.simplifier())?;
            (program, opt, Vec::new())
        }
    };
    trim_allocator();
    trace_driver_phase(phase_trace, "optimization.end");
    // A linked package's polymorphic unit called at a class vector no
    // linked object defines is instantiated from its package's template
    // into an instantiation object (design/interface-checking.md section
    // 4.9): this program only references the copy by name, and the final
    // link instantiates each copy once, its packages' demands with its own.
    // A unit whose package carries no template is refused, naming it,
    // rather than left for the linker to report as a missing symbol. A
    // check has not specialised the program, so its references still name
    // the polymorphic units themselves.
    let unbound = if mode == Mode::Check { Vec::new() } else { crate::specialize::unbound_imported_copies(&program) };
    let mut demands: std::collections::BTreeSet<crate::instantiate::Demand> = std::collections::BTreeSet::new();
    for (unit, classes) in unbound {
        if !instantiator.as_ref().is_some_and(|inst| inst.has_template(&unit)) {
            return Err(Error::plain(format!(
                "{unit} is called at representation classes `{}`; its package object defines no copy at those classes \
                 and its package carries no template to instantiate it from",
                crate::repr::spec_name("", &classes).trim_start_matches('@'),
            )));
        }
        demands.insert((unit, classes));
    }
    let mut instantiations: Vec<PathBuf> = Vec::new();
    if let Some(inst) = &instantiator {
        // A copy a linked object defines is canonical for its key: a package
        // that demanded it before that object was built is not served twice.
        let linked: std::collections::BTreeSet<&crate::instantiate::Demand> = demands
            .iter()
            .chain(package_demands.iter().filter(|(unit, classes)| {
                !program.imported_units.contains_key(&crate::repr::spec_name(unit, classes))
            }))
            .collect();
        for demand in linked {
            instantiations.push(inst.ensure(demand, profile, opts)?);
        }
        if !instantiations.is_empty() {
            let (lss, units) = package_lss_and_units(&instantiations)?;
            program.imported_lss.extend(lss);
            program.imported_units.extend(units);
            crate::specialize::bind_imported_copies(&mut program);
            if let Some((unit, classes)) = crate::specialize::unbound_imported_copies(&program).into_iter().next() {
                return Err(Error::plain(format!(
                    "the instantiation object of {} does not define it",
                    crate::repr::spec_name(&unit, &classes)
                )));
            }
        }
    }
    drop(instantiator);
    // Reference counting reads the lent conventions of every object this
    // program calls into, its instantiation objects among them.
    let instantiation_opts;
    let count_opts = if instantiations.is_empty() {
        opts
    } else {
        instantiation_opts = DriverOptions {
            lent_objects: opts.lent_objects.iter().chain(&instantiations).cloned().collect(),
            ..opts.clone()
        };
        &instantiation_opts
    };
    // Core-IR forward-mode (JVP) and reverse-mode (VJP) automatic differentiation
    // (`seed/src/ad.rs`). Runs before Typed Array IR optimization so differentiated
    // array programs participate in fusion, scheduling, and storage planning.
    let ad_lowered = crate::ad::lower_program_observed(&mut program)?;
    if ad_lowered {
        if let Some(origins) = collector_origins.as_mut() {
            // AD's wrapper/beta rewrites are interprocedural. Existing formal
            // identities stay fixed, but no surviving body-local ID is an
            // origin witness. Generated units have no checked input mapping.
            for definition in &program.fns {
                if origins.projection().original_unit(&definition.id).is_some() {
                    origins.projection_mut().invalidate_body_locals(
                        &definition.id, definition.arity());
                } else {
                    origins.projection_mut().unavailable(definition);
                }
            }
        }
    }
    // Typed Array IR optimization, schedule planning, storage planning, and
    // compile-time GPU target diagnostics (`seed/src/array_ir.rs`).
    let array_target = opts.resolved_array_target();
    let array_report = crate::array_ir::optimize_program(&mut program, array_target)?;
    if let Some(origins) = collector_origins.as_mut() {
        // These are the array producer's actual fusion records, not a body
        // diff or a name-based inference that an unchanged ID preserved locals.
        for fusion in &array_report.fusions {
            let identity = crate::core::GlobalId::from_interned(fusion.unit.clone().into());
            let definition = program.fns.iter().find(|definition| definition.id == identity)
                .ok_or_else(|| Error::plain("array fusion report lost its actual rewritten unit"))?;
            origins.projection_mut().invalidate_body_locals(&identity, definition.arity());
        }
        origins.projection_mut().retain_program(&program);
    }
    if let Some(ref report_path) = opts.array_report_out {
        let _ = std::fs::write(report_path, array_report.format_json());
    }
    if let Some(ref kernels_path) = opts.array_kernels_out {
        let is_js_bridge = array_target.is_webgpu()
            && matches!(
                kernels_path.extension().and_then(|e| e.to_str()),
                Some("mjs" | "js")
            );
        let content = if is_js_bridge {
            array_report.format_webgpu_js_bridge()
        } else {
            array_report.format_kernels_source()
        };
        let _ = std::fs::write(kernels_path, content);
    }
    if opts.array_report_json && !array_report.is_empty() {
        eprintln!("{}", array_report.format_json());
    } else if opts.array_report() && !array_report.is_empty() {
        eprint!("{}", array_report.format_text());
    }
    // Dead-unit elimination (design/stack-allocation.md section 7.4): after
    // inlining, whose copies leave a callee with no call site, and before
    // reference counting, so the removal is not paid for. `check` prunes
    // nothing: it emits no artifact.
    // `CINCH_NO_PRUNE=1` takes the measurement the other way: the same
    // program with every unit the sweep would remove still in it.
    // A module subset (a package object, or a program linking package
    // objects) carries the embedded prelude as private copies: whatever its
    // own units reach is defined here with internal linkage, so the
    // artifact needs nothing from another one for it, and two artifacts'
    // copies never meet at link time (`Program::private_modules`). A
    // prelude module this project shadows with its own source is an
    // ordinary emitted module. The compiler's own units (`Tuple.N`
    // constructors and `<builtin>` helpers, in each representation this
    // artifact uses) are private copies too: no package defines them, so
    // an object that only declared them would need every consumer to reach
    // the same representations.
    //
    // A program linking the base artifact keeps the closed program's
    // shape and splits the base by unit instead: a unit the artifact's
    // object defines is declared and linked from it, and any other base
    // unit (a specialisation or representation this program made) is a
    // private copy.
    let base_modules: HashSet<String> = if base_artifact.is_some() {
        prelude_module_names.iter().cloned().collect()
    } else {
        HashSet::new()
    };
    program.private_modules = if emit_modules.is_empty() {
        Vec::new()
    } else if base_artifact.is_some() {
        let shipped: HashSet<&str> = emit_modules.iter().map(String::as_str).collect();
        linked_private_units(&program, |symbol| !crate::core::symbol_in_modules(symbol, &shipped))
    } else {
        let mut private: Vec<String> = prelude_module_names
            .into_iter()
            .filter(|m| !emit_modules.contains(m))
            .chain(["Tuple".to_string(), "<builtin>".to_string()])
            .collect();
        // A linked package's units the program copied (a specialisation by
        // type or value) are the program's own, as with the base artifact.
        let packages: HashSet<&str> = program.external_modules.iter().map(String::as_str).collect();
        if !packages.is_empty() {
            private.extend(linked_private_units(&program, |symbol| crate::core::symbol_in_modules(symbol, &packages)));
        }
        private
    };
    if mode != Mode::Check && std::env::var_os("CINCH_NO_PRUNE").is_none() {
        let mut roots: Vec<String> = if mode == Mode::EmitObject {
            emit_modules.clone()
        } else {
            Vec::new()
        };
        // An object build also names its entry points, and a Wasm world's
        // exported bindings are called from the component side.
        for root in &opts.object_roots {
            if let crate::specialize::ObjectRoot::Unit { symbol, .. }
            | crate::specialize::ObjectRoot::Dictionary { symbol, .. } = root
            {
                roots.push(symbol.clone());
            }
        }
        for a in &adapters {
            for b in &a.bindings {
                if b.export {
                    roots.push(b.impl_unit.clone());
                }
            }
        }
        // Every unit an exported interface names. A consumer resolves a
        // unit through the identity its interface publishes, so a package
        // object that declares the value must define it even when no root
        // demands it in this build; `prune` drops names no unit carries.
        // A whole-program artifact has no consumer to resolve against, and
        // keeping its interface names would only add unreachable units.
        if mode == Mode::EmitObject {
            for iface in ifaces.iter().filter(|iface| !unselected.contains(&iface.module)) {
                for value in &iface.exports.values {
                    roots.push(value.symbol.clone());
                    if let Some(graph) = &value.total_body {
                        for definition in graph.definitions() {
                            roots.push(definition.identity.clone());
                        }
                    }
                }
                for signature in &iface.exports.signatures {
                    for method in &signature.methods {
                        roots.extend(method.exports.iter().cloned());
                    }
                }
                for instance in &iface.exports.instances {
                    roots.push(instance.id.clone());
                    for body in &instance.method_bodies {
                        roots.push(body.implementation.clone());
                    }
                }
                for unit in &iface.units {
                    roots.push(unit.name.clone());
                }
            }
        }
        // Private modules are kept only as far as this artifact reaches
        // them: none of their constructors, instances or primitives is a
        // root of its own.
        let pruned = if mode == Mode::EmitObject || !program.private_modules.is_empty() {
            let mut excluded = unselected.clone();
            excluded.extend(program.private_modules.iter().cloned());
            // The base artifact's and the linked packages' own units are no
            // roots here either: their objects define what they export. A
            // dependency checked from source otherwise keeps its instances,
            // constructors and the primitives their bodies use, which its
            // interface leaves out.
            excluded.extend(base_modules.iter().cloned());
            excluded.extend(program.external_modules.iter().cloned());
            crate::simplify::prune_excluding(&mut program, &roots, &excluded)
        } else {
            crate::simplify::prune(&mut program, &roots)
        };
        opt.simplify.pruned = pruned.removed;
        opt.simplify.pruned_nodes = pruned.removed_nodes;
        // Foreign binding contracts are emitted whether or not a unit is
        // reachable, so another target's backend keeps none: its symbols
        // do not exist on this target, and nothing here can call them.
        if !unselected.is_empty() {
            let owned_by_unselected = |unit: &str| crate::core::symbol_has_module_prefix(unit, &unselected);
            program.foreigns.retain(|unit, _| !owned_by_unselected(unit));
            program.fns.retain(|f| !owned_by_unselected(&f.id.symbol()));
        }
    }
    // The base object's ABI rows the pruned program still names. The rest
    // would only become declarations of units nothing here calls.
    if base_artifact.is_some() {
        let mut present: HashSet<String> = program.fns.iter().map(|f| f.id.to_string()).collect();
        present.extend(program.instances.iter().map(|i| format!("{}.mk", i.id.symbol())));
        present.extend(program.prims.iter().map(|p| p.unit.clone()));
        // A package or instantiation can be referenced without a local
        // definition. Only prune base declarations by local reachability.
        let external: HashSet<&str> = program.external_modules.iter().map(String::as_str).collect();
        program.imported_units.retain(|symbol, _| present.contains(symbol)
            || crate::core::symbol_in_modules(symbol, &external));
    }
    trace_driver_phase(phase_trace, "artifacts.begin");
    let optimisation_metadata = write_artifacts(
        &out_dir,
        &entry_stem,
        &ifaces,
        &manifest_path,
        &report,
        &program,
        checked_templates.as_ref(),
        &opt,
        profile,
        &build,
        &project_availability,
        &adapters,
        opts,
        &link_plan,
        mode,
        &contract_hashes,
        early_iface_assumptions,
        &lowered_against,
    )?;
    drop(report);
    drop(checked_templates);
    drop(project_availability);
    trace_driver_phase(phase_trace, "artifacts.end");
    if mode == Mode::Check {
        // A check reaches no later stage, so `--dump-core=owned` and
        // `--dump-core=lowered` dump the checked program and say so in
        // `@stage(checked)`: the dump never claims a stage the mode did not
        // reach.
        dump.record(&manifest_path, &core_rows, None)?;
        trace_driver_phase(phase_trace, "check.return");
        return Ok(0);
    }
    // Artifact admission (platform proofs and SIMD specification
    // section 3): `check` is not admission. Producing or running the
    // artifact enforces the assumed deployment baseline and the world's
    // implementation obligations.
    admit_artifact(profile, &program, &adapters)?;
    // Reference counting goes in after specialization (design/reclamation.md
    // section 4): driving duplicates and discards subterms, which would
    // unbalance inserted count operations.
    // An executable emitted whole calls its units only from itself, so
    // parameters may be inferred borrowed; an object, a module subset or
    // a link against package objects keeps every parameter owned.
    // Open objects and libraries infer modes too, keeping an owned public
    // symbol over each lent worker (`insert_open`, `package_lent_modes`).
    trace_driver_phase(phase_trace, "rc.begin");
    let program = if let Some(attachment) = proof_attachment {
        let origins = collector_origins.as_mut()
            .ok_or_else(|| Error::plain("the actual collector did not produce proof provenance"))?;
        let header = source_header.as_ref()
            .ok_or_else(|| Error::plain("the ordinary check did not retain its original source header"))?;
        count_program_impl(program, profile, count_opts, mode, &emit_modules,
            Some((origins, header, attachment)))?
    } else {
        count_program(program, profile, count_opts, mode, &emit_modules)?
    };
    trace_driver_phase(phase_trace, "rc.end");
    // Coalescing comes after counting and after the reuse insertion inside
    // it, which reads the dups where counting put them (Lean's order:
    // `expandResetReuse` then `coalesceRC`, `CoalesceRC.lean`). It moves
    // each value's dups to its first use in a run and its drops after its
    // last, which shortens the live ranges the backend carries.
    let mut program = program;
    crate::coalesce::coalesce(&mut program, profile)?;
    trace_driver_phase(phase_trace, "coalesce.end");
    // Frame allocation comes after counting, where every allocation and
    // every reference is explicit (design/stack-allocation.md): the pass
    // turns a block whose references all die in its activation into a
    // 16-byte-aligned stack slot and elides its count operations.
    let program = stack_alloc(program, profile, opts);
    trace_driver_phase(phase_trace, "stack.end");
    // The lowered stage is the exact code-generation input, so it prints
    // here, after specialization, reference counting and frame allocation.
    if dump.wants(crate::coretext::Stage::Lowered) && mode != Mode::Check {
        dump.write_lowered(&program, &opt, &ifaces, &mut core_rows)?;
    }
    // The escape census (design/stack-allocation.md section 8): the table
    // is the deliverable of the pass's measurement, so it prints whenever
    // the caller asked, at the one point the program's own decision is
    // final and before any later stage can change it.
    if opts.escape_report() {
        let what = format!("{} ({mode:?})", path.display());
        eprint!("{}", program.stack.table(&what));
    }
    if opts.core_only {
        dump.record(&manifest_path, &core_rows, Some(&program.stack))?;
        return Ok(0);
    }
    dump.record(&manifest_path, &core_rows, Some(&program.stack))?;
    if mode == Mode::EmitObject {
        if opts.per_module && !project_sccs.is_empty() {
            if let Some(out_path) = out {
                let obj_dir = if out_path.is_dir() || out_path.extension().is_none() {
                    out_path.to_path_buf()
                } else {
                    out_path
                        .parent()
                        .unwrap_or_else(|| Path::new("."))
                        .to_path_buf()
                };
                let _ = emit_scc_objects_parallel(
                    profile,
                    std::sync::Arc::new(program.clone()),
                    &project_sccs,
                    &obj_dir,
                    opts.opt_level.unwrap_or(2),
                )?;
            }
        }
        let code = write_object(
            profile,
            &program,
            &ifaces,
            &method_families,
            path,
            out,
            &emit_modules,
            opts,
            &contract_hashes,
            optimisation_metadata,
            &demands,
        )?;
        query_engine.reclaim_core_analysis_after_emit();
        return Ok(code);
    }
    query_engine.reclaim_core_analysis_after_emit();
    drop(contract_hashes);
    drop(ifaces);
    trim_allocator();
    trace_driver_phase(phase_trace, "codegen.begin");
    if mode == Mode::EmitIr && !opts.shared && (opts.per_module || out.is_some()) {
        if opts.per_module {
            let dir = out.ok_or_else(|| {
                Error::plain("emit-ir --per-module requires `-o <out-dir>`")
            })?;
            std::fs::create_dir_all(dir)
                .map_err(|e| Error::plain(format!("{}: {e}", dir.display())))?;
            let tmp_path = dir.join(".cinch-emit-ir.tmp");
            {
                let file = std::fs::File::create(&tmp_path)
                    .map_err(|e| Error::plain(format!("{}: {e}", tmp_path.display())))?;
                let mut writer = std::io::BufWriter::with_capacity(1 << 20, file);
                if emit_modules.is_empty() {
                    codegen::emit_for_owned_to_writer(profile, program, &mut writer)?;
                } else {
                    codegen::emit_for_modules_owned_to_writer(profile, program, &emit_modules, &mut writer)?;
                }
            }
            trim_allocator();
            trace_driver_phase(phase_trace, "codegen.end");
            let written = cinch_bootstrap::shard_ir::write_per_module_streaming_hashed(&tmp_path, dir)
                .map_err(Error::plain)?;
            let _ = std::fs::remove_file(&tmp_path);
            let mut modules_json = Vec::with_capacity(written.len());
            for (name, ll_path, sha) in written {
                let file_name = ll_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default()
                    .to_string();
                modules_json.push(cinch_bootstrap::json::obj([
                    ("name", cinch_bootstrap::json::Json::Str(name)),
                    ("ir", cinch_bootstrap::json::Json::Str(file_name)),
                    ("sha256", cinch_bootstrap::json::Json::Str(sha)),
                ]));
            }
            let index = cinch_bootstrap::json::obj([
                ("schema", cinch_bootstrap::json::Json::Int(1)),
                ("modules", cinch_bootstrap::json::Json::Array(modules_json)),
            ]);
            let index_path = dir.join("modules.json");
            std::fs::write(&index_path, format!("{}\n", index.to_pretty()))
                .map_err(|e| Error::plain(format!("{}: {e}", index_path.display())))?;
            return Ok(0);
        }
        if let Some(out) = out {
            use std::io::Write as _;
            struct HashingWriter<W> {
                inner: W,
                hasher: sha2::Sha256,
            }
            impl<W: std::io::Write> std::io::Write for HashingWriter<W> {
                #[crate::grows_stack]
                fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                    let n = self.inner.write(buf)?;
                    sha2::Digest::update(&mut self.hasher, &buf[..n]);
                    Ok(n)
                }
                #[crate::grows_stack]
                fn flush(&mut self) -> std::io::Result<()> {
                    self.inner.flush()
                }
            }
            let file = std::fs::File::create(out)
                .map_err(|e| Error::plain(format!("{}: {e}", out.display())))?;
            let buf_writer = std::io::BufWriter::with_capacity(1 << 20, file);
            if let Some((cache_path, epoch, tokens_hash, _)) = query_cache_ctx {
                let mut writer = HashingWriter {
                    inner: buf_writer,
                    hasher: <sha2::Sha256 as sha2::Digest>::new(),
                };
                if emit_modules.is_empty() {
                    codegen::emit_for_owned_to_writer(profile, program, &mut writer)?;
                } else {
                    codegen::emit_for_modules_owned_to_writer(profile, program, &emit_modules, &mut writer)?;
                }
                writer.flush().map_err(|e| Error::plain(format!("{}: {e}", out.display())))?;
                let ir_sha256 = format!("{:x}", sha2::Digest::finalize(writer.hasher));
                crate::query_cache::save_build(
                    &cache_path,
                    &crate::query_cache::BuildCacheEntry {
                        epoch,
                        tokens_hash,
                        ir_sha256,
                        link_key: String::new(),
                        out_sha256: String::new(),
                    },
                );
            } else {
                let mut writer = buf_writer;
                if emit_modules.is_empty() {
                    codegen::emit_for_owned_to_writer(profile, program, &mut writer)?;
                } else {
                    codegen::emit_for_modules_owned_to_writer(profile, program, &emit_modules, &mut writer)?;
                }
            }
            trim_allocator();
            trace_driver_phase(phase_trace, "codegen.end");
            return Ok(0);
        }
    }
    let ir = if opts.shared {
        let ir = codegen::emit_shared_for_modules(profile, &program, &emit_modules)?;
        drop(program);
        ir
    } else if emit_modules.is_empty() {
        codegen::emit_for_owned(profile, program)?
    } else {
        codegen::emit_for_modules_owned(profile, program, &emit_modules)?
    };
    trim_allocator();
    trace_driver_phase(phase_trace, "codegen.end");
    match mode {
        Mode::Check | Mode::EmitObject => unreachable!(),
        Mode::EmitIr => {
            if opts.per_module {
                let dir = out.ok_or_else(|| {
                    Error::plain("emit-ir --per-module requires `-o <out-dir>`")
                })?;
                let written = cinch_bootstrap::shard_ir::write_per_module_owned(ir, dir, None)
                    .map_err(Error::plain)?;
                let mut modules_json = Vec::with_capacity(written.len());
                for (name, ll_path) in &written {
                    let sha = cinch_bootstrap::sha256::file_hash(ll_path)
                        .map_err(|e| Error::plain(format!("hash {}: {e}", ll_path.display())))?;
                    let file_name = ll_path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or_default()
                        .to_string();
                    modules_json.push(cinch_bootstrap::json::obj([
                        ("name", cinch_bootstrap::json::Json::Str(name.clone())),
                        ("ir", cinch_bootstrap::json::Json::Str(file_name)),
                        ("sha256", cinch_bootstrap::json::Json::Str(sha)),
                    ]));
                }
                let index = cinch_bootstrap::json::obj([
                    ("schema", cinch_bootstrap::json::Json::Int(1)),
                    ("modules", cinch_bootstrap::json::Json::Array(modules_json)),
                ]);
                let index_path = dir.join("modules.json");
                std::fs::write(&index_path, format!("{}\n", index.to_pretty()))
                    .map_err(|e| Error::plain(format!("{}: {e}", index_path.display())))?;
                return Ok(0);
            }
            match out {
                Some(out) => {
                    std::fs::write(out, &ir)
                        .map_err(|e| Error::plain(format!("{}: {e}", out.display())))?;
                    if let Some((cache_path, epoch, tokens_hash, _)) = query_cache_ctx {
                        let ir_sha256 = crate::query_cache::sha256_bytes(ir.as_bytes());
                        crate::query_cache::save_build(
                            &cache_path,
                            &crate::query_cache::BuildCacheEntry {
                                epoch,
                                tokens_hash,
                                ir_sha256,
                                link_key: String::new(),
                                out_sha256: String::new(),
                            },
                        );
                    }
                }
                None => print!("{ir}"),
            }
            Ok(0)
        }
        Mode::Build => {
            let out = out
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| path.with_extension(if opts.shared {
                    if profile.os == "darwin" { "dylib" } else { "so" }
                } else { "" }));
            let ir_path = out.with_extension("ll");
            std::fs::write(&ir_path, &ir)
                .map_err(|e| Error::plain(format!("{}: {e}", ir_path.display())))?;
            let mut objects = object_paths(&opts.package_objects);
            objects.extend(object_paths(&instantiations));
            if active_base.is_none() {
                objects.extend(base_artifact.iter().map(|a| a.object.display().to_string()));
            }
            objects.extend(opts.native_objects.iter().map(|p| p.to_string_lossy().into_owned()));
            let refs: Vec<&str> = objects.iter().map(String::as_str).collect();
            let target = LinkTarget { dead_strip: base_artifact.is_some(), ..link_target(profile, opts) };
            link_for(&ir_path, &out, &refs, &link_plan, &target)?;
            if array_target.is_webgpu()
                && (is_freestanding(profile)
                    || out.extension().and_then(|e| e.to_str()) == Some("wasm"))
            {
                let bridge_path = out.with_extension("webgpu.mjs");
                std::fs::write(&bridge_path, array_report.format_webgpu_js_bridge())
                    .map_err(|e| Error::plain(format!("{}: {e}", bridge_path.display())))?;
            }
            if let Some((cache_path, epoch, tokens_hash, link_plan_desc)) = query_cache_ctx {
                let ir_sha256 = crate::query_cache::sha256_bytes(ir.as_bytes());
                let link_key = crate::query_cache::compute_link_key(
                    &ir_sha256,
                    &link_plan_desc,
                    profile,
                    query_opts,
                );
                let out_sha256 = std::fs::read(&out)
                    .map(|b| crate::query_cache::sha256_bytes(&b))
                    .unwrap_or_default();
                crate::query_cache::save_build(
                    &cache_path,
                    &crate::query_cache::BuildCacheEntry {
                        epoch,
                        tokens_hash,
                        ir_sha256,
                        link_key,
                        out_sha256,
                    },
                );
                crate::instantiate::record_for_cache(&cache_path, &instantiations);
            }
            Ok(0)
        }
        Mode::Run => {
            let tmp = scratch_dir("run")?;
            let ir_path = tmp.join("program.ll");
            // A freestanding target's artifact is a module, not an
            // executable: the `.wasm` suffix is what says so, and what a
            // host loads.
            let exe = tmp.join(if is_freestanding(profile) { "program.wasm" } else { "program" });
            std::fs::write(&ir_path, ir)
                .map_err(|e| Error::plain(format!("{}: {e}", ir_path.display())))?;
            let mut objects = object_paths(&opts.package_objects);
            objects.extend(object_paths(&instantiations));
            if active_base.is_none() {
                objects.extend(base_artifact.iter().map(|a| a.object.display().to_string()));
            }
            objects.extend(opts.native_objects.iter().map(|p| p.to_string_lossy().into_owned()));
            let refs: Vec<&str> = objects.iter().map(String::as_str).collect();
            if is_freestanding(profile) {
                link_for(&ir_path, &exe, &refs, &link_plan, &link_target(profile, opts))?;
                let code = run_wasm_module(&exe, profile)?;
                let _ = std::fs::remove_dir_all(&tmp);
                return Ok(code);
            }
            link_for(&ir_path, &exe, &refs, &link_plan, &LinkTarget {
                opt_level: opts.opt_level.unwrap_or(0),
                dead_strip: base_artifact.is_some(),
                ..LinkTarget::default()
            })?;
            // The program's own command line (the CLI's forwarded
            // words): the entry glue captures them, so the built
            // program reads them with `process-args`.
            let status = std::process::Command::new(&exe)
                .args(&opts.program_args)
                .status()
                .map_err(|e| Error::plain(format!("{}: {e}", exe.display())))?;
            let _ = std::fs::remove_dir_all(&tmp);
            Ok(status.code().unwrap_or(1))
        }
    }
}

/// Build the instantiation object for `demand` at `out`, with its
/// execution ABI beside it as a package object's is (section 4.9 of
/// design/interface-checking.md). The program is the instantiator's source
/// with the linked packages' templates, cut to what the demanded unit
/// reaches before anything is optimised, so the object depends on nothing
/// of the program that demanded it: two demanders build the same bytes.
/// The copies of templates it makes are its own units, defined with
/// weak-ODR linkage; a unit a linked object defines is declared, and any
/// other unit it reaches (the base's) is a private copy, as in a package
/// object.
pub(crate) fn build_instantiation(
    inst: &crate::instantiate::Instantiator,
    demand: &crate::instantiate::Demand,
    profile: &crate::core::TargetProfile,
    opts: &DriverOptions,
    out: &Path,
) -> Result<()> {
    use crate::interface::JsonValue as J;
    let (unit, classes) = demand;
    let name = crate::repr::spec_name(unit, classes);
    let mut program = inst.source.clone();
    let mut present: HashSet<String> = program.fns.iter().map(|f| f.id.to_string()).collect();
    for template in &inst.templates {
        if present.insert(template.id.to_string()) {
            program.fns.push(template.clone());
        }
    }
    // Every module is excluded from the blanket roots: only what the
    // demanded unit reaches is kept.
    let mut modules: HashSet<String> = ["Tuple".to_string(), "<builtin>".to_string()].into_iter().collect();
    let mut owner_of = |symbol: &str| {
        if let Some((module, _)) = symbol.rsplit_once('.') {
            modules.insert(module.to_string());
        }
    };
    program.fns.iter().for_each(|f| owner_of(&f.id.symbol()));
    program.instances.iter().for_each(|i| owner_of(&i.id.symbol()));
    program.prims.iter().for_each(|p| owner_of(&p.unit));
    program.foreigns.values().for_each(|p| owner_of(&p.unit));
    crate::simplify::prune_excluding(&mut program, &[unit.clone()], &modules);
    let roots = [crate::specialize::ObjectRoot::Unit { symbol: unit.clone(), classes: classes.clone() }];
    let (mut program, _, families) =
        crate::specialize::optimize_object_with_foreign(&program, profile, &roots, &[], &opts.simplifier())?;
    let mut emit: Vec<String> = program.fns.iter().filter(|f| inst.defines(&f.id.symbol())).map(|f| f.id.to_string()).collect();
    emit.sort();
    if !emit.contains(&name) {
        return Err(Error::plain(format!("instantiating {name} from its template made no copy of it")));
    }
    let own: HashSet<&str> = emit.iter().map(String::as_str).collect();
    program.private_modules = linked_private_units(&program, |symbol| {
        !crate::core::symbol_in_modules(symbol.strip_suffix("#tail").unwrap_or(symbol), &own)
    });
    program.odr_units = emit.clone();
    let mut excluded = modules;
    excluded.extend(program.private_modules.iter().cloned());
    crate::simplify::prune_excluding(&mut program, &emit, &excluded);
    // An instantiation object is cached by its templates and contracts alone,
    // independent of whichever demander triggered it: do not read lent modes
    // from or validate lent_imports of the demander's package objects here.
    let inst_count_opts = DriverOptions {
        package_objects: Vec::new(),
        lent_objects: Vec::new(),
        ..opts.clone()
    };
    let program = count_program(program, profile, &inst_count_opts, Mode::EmitObject, &emit)?;
    let mut program = program;
    crate::coalesce::coalesce(&mut program, profile)?;
    let program = stack_alloc(program, profile, opts);
    let object = codegen::emit_packed_object(profile, &program, &emit)?;
    let ir_path = out.with_extension("ll");
    std::fs::write(&ir_path, &object.ir).map_err(|e| Error::plain(format!("{}: {e}", ir_path.display())))?;
    let mut assemble = std::process::Command::new(clang());
    assemble.arg(format!("-O{}", opts.opt_level.unwrap_or(2))).arg("-c").arg(&ir_path).arg("-o").arg(out);
    if profile.os != "darwin" && profile.artifact == crate::core::ArtifactProfile::Native {
        assemble.args(["-ffunction-sections", "-fdata-sections"]);
    }
    if is_foreign(profile) {
        assemble.arg("-target").arg(&profile.triple);
    }
    let output = assemble.output().map_err(|e| Error::plain(format!("compile instantiation object: {e}")))?;
    if !output.status.success() {
        return Err(Error::plain(format!(
            "compile the instantiation object of {name} failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let J::Obj(mut fields) = object.abi else { unreachable!() };
    fields.insert("kind".into(), "package-execution".into());
    fields.insert("checking_profile".into(), checking_profile(profile).into());
    fields.insert("modules".into(), J::Arr(Vec::new()));
    let file = out.file_name().and_then(|name| name.to_str())
        .ok_or_else(|| Error::plain("an instantiation object needs a UTF-8 file name"))?;
    fields.insert("object".into(), file.into());
    fields.insert("instantiation".into(), J::Arr(vec![unit.as_str().into(), crate::repr::letters(classes).into()]));
    fields.insert(
        "method_families".into(),
        J::Arr(families.iter().map(|family| J::obj([
            ("class", family.class.as_str().into()),
            ("declared_methods", (family.declared_methods as u64).into()),
            ("slots", J::Arr(family.slots.iter().map(|slot| J::obj([
                ("logical", (slot.logical as u64).into()),
                ("physical", (slot.physical as u64).into()),
                ("own", crate::repr::letters(&slot.own).into()),
            ])).collect())),
        ])).collect()),
    );
    let bytes = std::fs::read(out).map_err(|e| Error::plain(format!("{}: {e}", out.display())))?;
    fields.insert("object_content_hash".into(), crate::interface::content_hash_bytes(&bytes).into());
    fields.insert("interface_refs".into(), J::Arr(Vec::new()));
    let package_path = package_execution_path(out);
    let directory = package_path.parent().expect("package execution interface directory");
    std::fs::create_dir_all(directory).map_err(|e| Error::plain(format!("{}: {e}", directory.display())))?;
    crate::package_interfaces::publish(&package_path, &[], &J::Obj(fields))
}

/// Emit a closed library dependency object. Its physical manifest records the
/// complete checked interface closure; source exports still come only from
/// those interfaces. The final executable supplies apply and one layout table.
fn write_object(
    profile: &crate::core::TargetProfile,
    program: &crate::core::Program,
    ifaces: &[crate::interface::Iface],
    families: &[crate::specialize::MethodFamily],
    path: &Path,
    out: Option<&Path>,
    emit_modules: &[String],
    opts: &DriverOptions,
    contract_hashes: &std::collections::BTreeMap<&str, String>,
    optimisation_metadata: std::collections::BTreeMap<&str, crate::interface::JsonValue>,
    demands: &std::collections::BTreeSet<crate::instantiate::Demand>,
) -> Result<i32> {
    use crate::interface::JsonValue as J;
    let object = codegen::emit_packed_object(profile, program, emit_modules)?;
    let out = out
        .map(Path::to_path_buf)
        .unwrap_or_else(|| path.with_extension("o"));
    let ir_path = out.with_extension("ll");
    let package_execution = !emit_modules.is_empty();
    let package_path = if !package_execution {
        out.with_extension("cpk")
    } else {
        package_execution_path(&out)
    };
    let private = opts.interface_package_private.as_deref();
    if let Some(module) = private {
        if !emit_modules.is_empty() || !ifaces.iter().any(|iface| iface.module == module) {
            return Err(Error::plain(format!("invalid object-only interface module {module}")));
        }
    }
    if out == ir_path || out == package_path || path == package_path {
        return Err(Error::plain(
            "emit-object output must differ from its LLVM and ABI companions",
        ));
    }
    // A failed rebuild must not leave an old manifest advertising new code.
    match std::fs::remove_file(&package_path) {
        Ok(()) => (),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
        Err(error) => return Err(Error::plain(format!("{}: {error}", package_path.display()))),
    }
    std::fs::write(&ir_path, &object.ir)
        .map_err(|e| Error::plain(format!("{}: {e}", ir_path.display())))?;
    let mut assemble = std::process::Command::new(clang());
    // Library objects are assembled once and linked into every consumer,
    // so they are optimized by default (`--opt-level`, 2 unless given):
    // unoptimized objects keep every local in a stack slot and every call
    // out of line.
    let opt_level = opts.opt_level.unwrap_or(2);
    assemble.arg(format!("-O{opt_level}")).arg("-c").arg(&ir_path).arg("-o").arg(&out);
    if opt_level >= 2 && std::env::var("CINCH_THINLTO").ok().as_deref() == Some("1") {
        assemble.arg("-flto=thin");
    }
    // Each unit in its own section on ELF, so a consumer's
    // `--gc-sections` keeps only what it reaches (Mach-O's subsections do
    // the same by default).
    if profile.os != "darwin" && profile.artifact == crate::core::ArtifactProfile::Native {
        assemble.args(["-ffunction-sections", "-fdata-sections"]);
    }
    // An object for a foreign target is assembled for that target: the
    // triple decides which instruction set the body's `asm` is, and the
    // emitted module says so in its own header.
    if is_foreign(profile) {
        assemble.arg("-target").arg(&profile.triple);
    }
    let output = assemble
        .output()
        .map_err(|e| Error::plain(format!("compile library object: {e}")))?;
    if !output.status.success() {
        return Err(Error::plain(format!(
            "compile library object failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let J::Obj(mut fields) = object.abi else {
        unreachable!()
    };
    if package_execution {
        fields.insert("kind".into(), "package-execution".into());
        fields.insert("checking_profile".into(), checking_profile(profile).into());
        fields.insert("modules".into(), J::arr(emit_modules, |name| name.as_str().into()));
        if path.file_stem().and_then(|s| s.to_str()) == Some(crate::base_artifact::ENTRY_MODULE)
            && emit_modules == crate::base_artifact::base_module_names()
        {
            fields.insert("base_manifest".into(), base_package_manifest().into());
            fields.insert("base_compiler".into(), crate::base_artifact::COMPILER_IDENTITY.as_str().into());
        }
        let name = out.file_name().and_then(|name| name.to_str())
            .ok_or_else(|| Error::plain("package object needs a UTF-8 file name"))?;
        fields.insert("object".into(), name.into());
        let directory = package_path.parent().expect("package execution interface directory");
        std::fs::create_dir_all(directory)
            .map_err(|e| Error::plain(format!("{}: {e}", directory.display())))?;
    }
    fields.insert(
        "method_families".into(),
        J::Arr(
            families
                .iter()
                .map(|family| {
                    J::obj([
                        ("class", family.class.as_str().into()),
                        ("declared_methods", (family.declared_methods as u64).into()),
                        (
                            "slots",
                            J::Arr(
                                family
                                    .slots
                                    .iter()
                                    .map(|slot| {
                                        J::obj([
                                            ("logical", (slot.logical as u64).into()),
                                            ("physical", (slot.physical as u64).into()),
                                            ("own", crate::repr::letters(&slot.own).into()),
                                        ])
                                    })
                                    .collect(),
                            ),
                        ),
                    ])
                })
                .collect(),
        ),
    );
    let bytes = std::fs::read(&out).map_err(|e| Error::plain(format!("{}: {e}", out.display())))?;
    fields.insert(
        "object_content_hash".into(),
        crate::interface::content_hash_bytes(&bytes).into(),
    );
    let mut entries = Vec::with_capacity(ifaces.len());
    let mut references = Vec::with_capacity(ifaces.len());
    for iface in ifaces {
        let module = iface.module.as_str();
        let hash = contract_hashes[module].as_str();
        if Some(module) == private {
            fields.insert("private_interfaces".into(), J::Arr(vec![J::obj([
                ("module", module.into()),
                ("iface_hash", hash.into()),
                ("interface", iface.packed_document()),
            ])]));
        } else {
            entries.push((iface, hash));
        }
        references.push(J::obj([
            ("module", module.into()),
            ("iface_hash", hash.into()),
        ]));
    }
    fields.insert("interface_refs".into(), J::Arr(references));
    // The copies of another package's polymorphic units this object calls
    // and does not define: the final link instantiates them (section 4.9
    // of design/interface-checking.md).
    if !demands.is_empty() {
        fields.insert(
            "instantiation_demands".into(),
            J::Arr(demands.iter().map(|(unit, classes)| {
                J::Arr(vec![unit.as_str().into(), crate::repr::letters(classes).into()])
            }).collect()),
        );
    }
    let mut meta_unit_entries: Vec<J> = Vec::new();
    let meta_unit_targets: HashSet<&str> = ifaces
        .iter()
        .flat_map(|iface| iface.units.iter().filter(|u| u.meta_reachable).map(|u| u.target.as_str()))
        .collect();
    for f in &program.fns {
        if meta_unit_targets.contains(f.id.as_str()) {
            let mut unit_fields: std::collections::BTreeMap<String, J> =
                std::collections::BTreeMap::new();
            unit_fields.insert("unit".into(), f.id.as_str().into());
            unit_fields.insert("symbol".into(), f.id.as_str().into());
            unit_fields.insert("params".into(), J::arr(&f.params, |p| p.as_str().into()));
            if let Ok(graph) = program.total_bodies.closure([f.id.as_str()]) {
                unit_fields.insert("total_body".into(), J::PackedGraph(graph));
            }
            if let Some(core_body) = crate::ifaceopt::encode_core_with(&f.body, true) {
                unit_fields.insert("core_body".into(), core_body);
            }
            meta_unit_entries.push(J::Obj(unit_fields));
        }
    }
    if !meta_unit_entries.is_empty() {
        fields.insert("meta_units".into(), J::Arr(meta_unit_entries));
    }
    if !optimisation_metadata.is_empty() {
        fields.insert("optimisations".into(), J::Obj(optimisation_metadata.into_iter()
            .map(|(module, doc)| (module.to_owned(), doc)).collect()));
    }
    crate::package_interfaces::publish(&package_path, &entries, &J::Obj(fields))?;
    Ok(0)
}

/// Emit per-module `.o` files across SCC members in parallel via `rayon` and
/// zero-copy `Arc<Program>` (`codegen::emit_packed_object_shared`).
pub fn emit_scc_objects_parallel(
    profile: &crate::core::TargetProfile,
    program: std::sync::Arc<crate::core::Program>,
    sccs: &[Vec<String>],
    out_dir: &Path,
    opt_level: u8,
) -> Result<Vec<PathBuf>> {
    use rayon::prelude::*;
    std::fs::create_dir_all(out_dir)
        .map_err(|e| Error::plain(format!("{}: {e}", out_dir.display())))?;
    let all_mods: Vec<String> = sccs.iter().flat_map(|c| c.iter().cloned()).collect();
    let results: Vec<Result<PathBuf>> = all_mods
        .par_iter()
        .map(|module_name| {
            let single = [module_name.clone()];
            let obj = codegen::emit_packed_object_shared(profile, std::sync::Arc::clone(&program), &single)?;
            let safe_stem = module_name.replace('/', "_");
            let ll_path = out_dir.join(format!("{safe_stem}.ll"));
            let o_path = out_dir.join(format!("{safe_stem}.o"));
            std::fs::write(&ll_path, &obj.ir)
                .map_err(|e| Error::plain(format!("{}: {e}", ll_path.display())))?;
            let mut cmd = std::process::Command::new(clang());
            cmd.arg(format!("-O{opt_level}"))
                .arg("-c")
                .arg(&ll_path)
                .arg("-o")
                .arg(&o_path);
            if is_foreign(profile) {
                cmd.arg("-target").arg(&profile.triple);
            }
            let out = cmd
                .output()
                .map_err(|e| Error::plain(format!("assemble {module_name}: {e}")))?;
            if !out.status.success() {
                return Err(Error::plain(format!(
                    "assemble {module_name} failed:\n{}",
                    String::from_utf8_lossy(&out.stderr)
                )));
            }
            Ok(o_path)
        })
        .collect();
    let mut out_paths = Vec::with_capacity(results.len());
    for r in results {
        out_paths.push(r?);
    }
    Ok(out_paths)
}

/// Compare two `CINCHPK1` `.cpk` artifacts for metadata/contract changes (`cinch meta diff`).
pub fn run_meta_diff(old_cpk: &Path, new_cpk: &Path) -> Result<String> {
    let old_pairs = crate::package_interfaces::read_interfaces(old_cpk)?;
    let new_pairs = crate::package_interfaces::read_interfaces(new_cpk)?;
    let old_map: std::collections::BTreeMap<&str, &crate::interface::Iface> =
        old_pairs.iter().map(|(i, _)| (i.module.as_str(), i)).collect();
    let new_map: std::collections::BTreeMap<&str, &crate::interface::Iface> =
        new_pairs.iter().map(|(i, _)| (i.module.as_str(), i)).collect();
    let mut diffs = Vec::new();
    for (&m, oi) in &old_map {
        match new_map.get(m) {
            None => diffs.push(format!("- module {m} removed")),
            Some(ni) => {
                if oi.iface_hash() != ni.iface_hash() {
                    diffs.push(format!("~ module {m}: iface_hash {} -> {}", oi.iface_hash(), ni.iface_hash()));
                }
                if oi.scc_hash != ni.scc_hash {
                    diffs.push(format!("~ module {m}: scc_hash {:?} -> {:?}", oi.scc_hash, ni.scc_hash));
                }
                if oi.meta_schemas != ni.meta_schemas {
                    diffs.push(format!("~ module {m}: meta_schemas {} -> {}", oi.meta_schemas.len(), ni.meta_schemas.len()));
                }
                if oi.meta_facts != ni.meta_facts {
                    diffs.push(format!("~ module {m}: meta_facts {} -> {}", oi.meta_facts.len(), ni.meta_facts.len()));
                }
                if oi.meta_rules != ni.meta_rules {
                    diffs.push(format!("~ module {m}: meta_rules {} -> {}", oi.meta_rules.len(), ni.meta_rules.len()));
                }
                if oi.open_variants != ni.open_variants {
                    diffs.push(format!("~ module {m}: open_variants {} -> {}", oi.open_variants.len(), ni.open_variants.len()));
                }
                if oi.call_summary.summary_digest != ni.call_summary.summary_digest {
                    diffs.push(format!(
                        "~ module {m}: call_summary {} -> {}",
                        oi.call_summary.summary_digest, ni.call_summary.summary_digest
                    ));
                }
                instance_diffs(m, oi, ni, &mut diffs);
            }
        }
    }
    for &m in new_map.keys() {
        if !old_map.contains_key(m) {
            diffs.push(format!("+ module {m} added"));
        }
    }
    if diffs.is_empty() {
        Ok("no metadata differences".to_string())
    } else {
        Ok(diffs.join("\n"))
    }
}

/// The instance exports two interfaces of module `m` disagree on, keyed
/// by class and head rather than by the instance's generated name: one
/// line per instance added, removed, or changed in context, methods or
/// implicitness.
fn instance_diffs(m: &str, old: &crate::interface::Iface, new: &crate::interface::Iface, diffs: &mut Vec<String>) {
    type Row<'a> = (Vec<&'a str>, Vec<&'a str>, bool);
    fn rows(iface: &crate::interface::Iface) -> std::collections::BTreeMap<(String, String), Row<'_>> {
        iface
            .exports
            .instances
            .iter()
            .map(|inst| {
                let mut ctx: Vec<&str> = inst.ctx.iter().map(String::as_str).collect();
                ctx.sort_unstable();
                let mut methods: Vec<&str> = inst.methods.iter().map(String::as_str).collect();
                methods.sort_unstable();
                ((inst.class.clone(), inst.target.clone()), (ctx, methods, inst.implicit))
            })
            .collect()
    }
    let (old_rows, new_rows) = (rows(old), rows(new));
    for ((class, target), before) in &old_rows {
        match new_rows.get(&(class.clone(), target.clone())) {
            None => diffs.push(format!("- module {m}: instance {class} {target} removed")),
            Some(after) if after != before => diffs.push(format!(
                "~ module {m}: instance {class} {target}: context {:?} -> {:?}, methods {:?} -> {:?}, implicit {} -> {}",
                before.0, after.0, before.1, after.1, before.2, after.2
            )),
            Some(_) => {}
        }
    }
    for ((class, target), after) in &new_rows {
        if !old_rows.contains_key(&(class.clone(), target.clone())) {
            diffs.push(format!("+ module {m}: instance {class} {target} added, context {:?}", after.0));
        }
    }
}

/// Compile and run a source string; used by tests. Returns the exit code.
pub fn run_source(src: &str) -> Result<i32> {
    run_source_with(src, &mut StagingCx::default())
}

/// [`run_source`] with an explicit staging context.
pub fn run_source_with(src: &str, scx: &mut StagingCx) -> Result<i32> {
    let program = check_sources_with(src, "<test>", scx)?;
    run_program(&program, &crate::core::TargetProfile::native())
}

/// Compile and run a source string under an explicit target profile
/// (the driving bounds are profile parameters; a zero fuel runs nothing
/// and is the unfused baseline).
pub fn run_source_profile(src: &str, profile: &crate::core::TargetProfile) -> Result<i32> {
    let program = check_sources_with(src, "<test>", &mut StagingCx::default())?;
    run_program(&program, profile)
}

/// Specialize, compile and run a checked program.
pub fn run_program(
    program: &crate::core::Program,
    profile: &crate::core::TargetProfile,
) -> Result<i32> {
    run_program_objects(program, profile, &[])
}

/// [`run_program`] linked with extra objects (a `foreign export` program
/// may also leave `main` to the C side; foreign function interface
/// specification section 1).
pub fn run_program_objects(
    program: &crate::core::Program,
    profile: &crate::core::TargetProfile,
    objects: &[&str],
) -> Result<i32> {
    let (mut program, _opt) = crate::specialize::optimize(program, profile)?;
    crate::ad::lower_program(&mut program)?;
    let program = crate::rc::insert_closed(program, profile)?;
    let program = stack_alloc(program, profile, &DriverOptions::default());
    let ir = codegen::emit_for(profile, &program)?;
    let tmp = scratch_dir("test")?;
    let ir_path = tmp.join("program.ll");
    // The artifact a target produces is the target's: an executable for a
    // native one, a module for a freestanding one.
    let exe = tmp.join(if is_freestanding(profile) { "program.wasm" } else { "program" });
    std::fs::write(&ir_path, ir)
        .map_err(|e| Error::plain(format!("{}: {e}", ir_path.display())))?;
    // A profile that is not the host's links the way `build` does for that
    // target, so a test that runs a cross profile executes it where the
    // host can carry it and is refused where it cannot.
    let opts = DriverOptions::default();
    let target = link_target(profile, &opts);
    if is_freestanding(profile) || is_foreign(profile) {
        link_for(&ir_path, &exe, objects, &LinkPlan::default(), &target)?;
        let code = if is_freestanding(profile) {
            run_wasm_module(&exe, profile)?
        } else {
            return Err(Error::plain(format!(
                "target `{}`: a program built for it does not run on this host, whose target is `{}`",
                profile.triple,
                crate::core::TargetProfile::native().triple
            )));
        };
        let _ = std::fs::remove_dir_all(&tmp);
        return Ok(code);
    }
    link_with(&ir_path, &exe, objects, &LinkPlan::default())?;
    let status = std::process::Command::new(&exe)
        .status()
        .map_err(|e| Error::plain(format!("{}: {e}", exe.display())))?;
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(status.code().unwrap_or(1))
}

/// Compile a source file to LLVM IR and execute its `main` through the
/// embedded ORC backend. The runtime is loaded as a shared library so JIT'd
/// code resolves the same `cinch_*` boundary as a native build.
#[cfg(feature = "jit")]
pub fn jit_file(path: &Path) -> Result<i32> {
    let tmp =
        tempfile::tempdir().map_err(|e| Error::plain(format!("jit scratch directory: {e}")))?;
    let ir_path = tmp.path().join("program.ll");
    // JIT always targets the live host CPU: detect host ISA extensions so
    // optimal hardware implementations inline directly with zero dispatch.
    let mut opts = DriverOptions::default();
    opts.target_cpu_native = true;
    opts.dependency_checking = DependencyChecking::Source;
    driver_opts(
        Mode::EmitIr,
        path,
        Some(&ir_path),
        &opts,
    )?;
    let ir = std::fs::read_to_string(&ir_path)
        .map_err(|e| Error::plain(format!("{}: {e}", ir_path.display())))?;
    let runtime = ensure_runtime_dylib()?;
    crate::jit::run_main(&ir, &runtime)
}

/// Load one installed package object into an embedded LLJIT engine and call
/// one of its zero-arity units.
///
/// The engine loads the runtime shared library and registers the layout
/// prefix the object's physical manifest records before the lookup, so a
/// unit that allocates, copies, or drops values runs against the same
/// runtime boundary as a native build. The symbol must name a unit the
/// manifest defines with arity zero; a call through a mismatched physical
/// signature is refused rather than made.
#[cfg(feature = "jit")]
pub fn jit_package_symbol(object: &Path, dependencies: &[PathBuf], symbol: &str) -> Result<i64> {
    let runtime = ensure_runtime_dylib()?;
    let mut engine = crate::jit::JitEngine::new(Some(&runtime))?;
    for dependency in dependencies {
        engine.add_package_object_dependency(dependency)?;
    }
    let package = engine.add_package_object(object)?;
    let arity = package.units.get(symbol).copied().ok_or_else(|| {
        Error::plain(format!(
            "{}: the object's ABI manifest defines no unit {symbol:?} ({} units recorded)",
            package.object.display(),
            package.units.len()
        ))
    })?;
    if arity != 0 {
        return Err(Error::plain(format!(
            "{}: unit {symbol:?} has arity {arity}; this entry point calls zero-arity units only",
            package.object.display()
        )));
    }
    engine.call_i64(symbol)
}

/// Compile and run a source string linked with extra objects; used by
/// the foreign binding tests.
pub fn run_source_objects(src: &str, objects: &[&str]) -> Result<i32> {
    let program = check_sources_with(src, "<test>", &mut StagingCx::default())?;
    run_program_objects(&program, &crate::core::TargetProfile::native(), objects)
}

/// Check and compile a source string into the executable `out`, linked
/// with extra objects, without running it: for a test that runs the
/// program under an environment of its own (the runtime diagnostics).
pub fn build_source_objects(src: &str, objects: &[&str], out: &Path) -> Result<()> {
    let profile = crate::core::TargetProfile::native();
    let program = check_sources_with(src, "<test>", &mut StagingCx::default())?;
    let (mut program, _opt) = crate::specialize::optimize(&program, &profile)?;
    crate::ad::lower_program(&mut program)?;
    let program = crate::rc::insert_closed(program, &profile)?;
    let program = stack_alloc(program, &profile, &DriverOptions::default());
    let ir = codegen::emit_for(&profile, &program)?;
    let ir_path = out.with_extension("ll");
    std::fs::write(&ir_path, &ir)
        .map_err(|e| Error::plain(format!("{}: {e}", ir_path.display())))?;
    link_with(&ir_path, out, objects, &LinkPlan::default())
}

/// Compile and run a source string with the runtime's input source fed
/// from `input` and its output sink captured; used by the runtime I/O
/// and concurrency tests (concurrency specification, sections 4 and 9).
pub fn run_source_io(src: &str, input: &[u8]) -> Result<(i32, String)> {
    let program = check_sources_with(src, "<test>", &mut StagingCx::default())?;
    run_program_io(&program, &crate::core::TargetProfile::native(), input)
}

/// [`run_source_io`] at the program level.
pub fn run_program_io(
    program: &crate::core::Program,
    profile: &crate::core::TargetProfile,
    input: &[u8],
) -> Result<(i32, String)> {
    let (mut program, _opt) = crate::specialize::optimize(program, profile)?;
    crate::ad::lower_program(&mut program)?;
    let program = crate::rc::insert_closed(program, profile)?;
    let program = stack_alloc(program, profile, &DriverOptions::default());
    let ir = codegen::emit_for(profile, &program)?;
    let tmp = scratch_dir("test")?;
    let ir_path = tmp.join("program.ll");
    let exe = tmp.join("program");
    std::fs::write(&ir_path, ir)
        .map_err(|e| Error::plain(format!("{}: {e}", ir_path.display())))?;
    link_with(&ir_path, &exe, &[], &LinkPlan::default())?;
    use std::io::Write;
    let mut child = std::process::Command::new(&exe)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| Error::plain(format!("{}: {e}", exe.display())))?;
    child
        .stdin
        .take()
        .ok_or_else(|| Error::plain("child stdin unavailable"))?
        .write_all(input)
        .map_err(|e| Error::plain(format!("{}: {e}", exe.display())))?;
    let out = child
        .wait_with_output()
        .map_err(|e| Error::plain(format!("{}: {e}", exe.display())))?;
    let _ = std::fs::remove_dir_all(&tmp);
    Ok((
        out.status.code().unwrap_or(1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

#[cfg(test)]
mod m1_2a_module_tests {
    use super::*;

    #[test]
    fn project_loader_derives_root_resolves_multi_segment_slash_and_nested_imports() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("data")).unwrap();
        std::fs::create_dir_all(root.join("app")).unwrap();
        std::fs::write(
            root.join("package.toml"),
            r#"
schema = 2
name = "acme/m1-2a"
version = "0.1.0"
prelude = "none"

[[modules]]
path = "data/list.cinch"

[[modules]]
path = "data/bytes.cinch"

[[modules]]
path = "app/main.cinch"

[[meta_plugins]]
module = "data/list"
allow = ["diagnostics", "wrap-observe-pure"]
"#,
        )
        .unwrap();
        // Omitted root `module` header derives `data/list` from file path.
        std::fs::write(
            root.join("data/list.cinch"),
            crate::cinch_corpus::source("src_driver", "project_loader_derives_root_resolves_multi_segment_slash_and_nested_imports"),
        )
        .unwrap();
        // Nested submodules `data/bytes/word` and `data/bytes/word/le` inside `data/bytes.cinch`.
        std::fs::write(
            root.join("data/bytes.cinch"),
            crate::cinch_corpus::source("src_driver", "project_loader_derives_root_resolves_multi_segment_slash_and_nested_imports_2"),
        )
        .unwrap();
        std::fs::write(
            root.join("app/main.cinch"),
            crate::cinch_corpus::source("src_driver", "project_loader_derives_root_resolves_multi_segment_slash_and_nested_imports_3"),
        )
        .unwrap();

        let loaded = load_project_for(
            &root.join("app/main.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        )
        .unwrap();
        assert_eq!(loaded.entry_modules, vec!["app/main".to_string()]);
        assert!(loaded.order.contains(&"data/list".to_string()));
        assert!(loaded.order.contains(&"data/bytes/word".to_string()));
        assert!(loaded.order.contains(&"data/bytes/word/le".to_string()));
        assert_eq!(loaded.packages.len(), 1);
        assert_eq!(loaded.packages[0].2.meta_plugins.len(), 1);
        assert_eq!(loaded.packages[0].2.meta_plugins[0].module, "data/list");
    }

    #[test]
    fn sibling_file_and_nested_submodule_collision_fails_while_disjoint_sibling_succeeds() {
        // Colliding case: `parent.cinch` defines `module child`, AND `parent/child.cinch` exists.
        let bad_dir = tempfile::tempdir().unwrap();
        let bad_root = bad_dir.path();
        std::fs::create_dir_all(bad_root.join("parent")).unwrap();
        std::fs::write(
            bad_root.join("package.toml"),
            r#"
schema = 2
name = "acme/collision"
version = "0.1.0"
prelude = "none"
modules = [
  { path = "entry.cinch" },
  { path = "parent.cinch" },
  { path = "parent/child.cinch" },
]
"#,
        )
        .unwrap();
        std::fs::write(
            bad_root.join("parent.cinch"),
            crate::cinch_corpus::source("src_driver", "sibling_file_and_nested_submodule_collision_fails_while_disjoint_sibling_succeeds"),
        )
        .unwrap();
        std::fs::write(bad_root.join("parent/child.cinch"), crate::cinch_corpus::source("src_driver", "sibling_file_and_nested_submodule_collision_fails_while_disjoint_sibling_succeeds_2")).unwrap();
        std::fs::write(
            bad_root.join("entry.cinch"),
            crate::cinch_corpus::source("src_driver", "sibling_file_and_nested_submodule_collision_fails_while_disjoint_sibling_succeeds_3"),
        )
        .unwrap();
        let err = match load_project_for(
            &bad_root.join("entry.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        ) {
            Ok(_) => panic!("sibling file + nested submodule collision must fail"),
            Err(e) => e,
        };
        assert!(
            err.to_string().contains("defined both as a nested module")
                && err.to_string().contains("parent/child"),
            "unexpected error: {err}"
        );

        // Non-colliding case: `parent.cinch` defines `module child`, sibling is `parent/other.cinch`.
        let ok_dir = tempfile::tempdir().unwrap();
        let ok_root = ok_dir.path();
        std::fs::create_dir_all(ok_root.join("parent")).unwrap();
        std::fs::write(
            ok_root.join("package.toml"),
            r#"
schema = 2
name = "acme/disjoint"
version = "0.1.0"
prelude = "none"
modules = [
  { path = "entry.cinch" },
  { path = "parent.cinch" },
  { path = "parent/other.cinch" },
]
"#,
        )
        .unwrap();
        std::fs::write(
            ok_root.join("parent.cinch"),
            crate::cinch_corpus::source("src_driver", "sibling_file_and_nested_submodule_collision_fails_while_disjoint_sibling_succeeds_4"),
        )
        .unwrap();
        std::fs::write(ok_root.join("parent/other.cinch"), crate::cinch_corpus::source("src_driver", "sibling_file_and_nested_submodule_collision_fails_while_disjoint_sibling_succeeds_5")).unwrap();
        std::fs::write(
            ok_root.join("entry.cinch"),
            crate::cinch_corpus::source("src_driver", "sibling_file_and_nested_submodule_collision_fails_while_disjoint_sibling_succeeds_6"),
        )
        .unwrap();
        let loaded = load_project_for(
            &ok_root.join("entry.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        )
        .unwrap();
        assert!(loaded.order.contains(&"parent/child".to_string()));
        assert!(loaded.order.contains(&"parent/other".to_string()));
    }

    #[test]
    fn m1_2a_parse_prelude_handles_omitted_order_and_headerless_custom_facade() {
        let pkg = Package::parse(
            r#"
schema = 2
name = "cinch/base"
version = "0.1.0"
prelude = "none"

[[modules]]
path = "data/core.cinch"

[[modules]]
name = "prelude-alt"
path = "prelude_alt.cinch"
facade = true
"#,
        )
        .unwrap();
        assert_eq!(pkg.module_names(), vec!["data/core", "prelude-alt"]);
        assert_eq!(pkg.facade_index(), 1);
        let core_src = crate::cinch_corpus::source("src_driver", "m1_2a_parse_prelude_handles_omitted_order_and_headerless_custom_facade");
        let facade_src = crate::cinch_corpus::source("src_driver", "m1_2a_parse_prelude_handles_omitted_order_and_headerless_custom_facade_2");
        let parsed = parse_prelude_package(
            &pkg,
            |path| match path {
                "data/core.cinch" => Some(core_src),
                "prelude_alt.cinch" => Some(facade_src),
                _ => None,
            },
            None,
        )
        .unwrap();
        let names: Vec<&str> = parsed.modules.iter().map(|m| m.name.text.as_str()).collect();
        assert_eq!(names, vec!["data/core", "prelude-alt"]);
        assert!(parsed.exported_fixities["prelude-alt"].get("+").is_some());
        assert!(parsed.base.get("+").is_some());
    }

    #[test]
    fn m1_2a_export_comma_module_and_nested_only_manifest_file_resolve_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::write(
            root.join("package.toml"),
            r#"
schema = 2
name = "acme/nested-only"
version = "0.1.0"
prelude = "none"
modules = [
  { path = "parent.cinch" },
  { path = "main.cinch" },
]
"#,
        )
        .unwrap();
        // Nested-only `parent.cinch` plus `export x, module word` inside a module.
        std::fs::write(
            root.join("parent.cinch"),
            crate::cinch_corpus::source("src_driver", "m1_2a_export_comma_module_and_nested_only_manifest_file_resolve_cleanly"),
        )
        .unwrap();
        std::fs::write(
            root.join("main.cinch"),
            crate::cinch_corpus::source("src_driver", "m1_2a_export_comma_module_and_nested_only_manifest_file_resolve_cleanly_2"),
        )
        .unwrap();
        let loaded = load_project_for(
            &root.join("main.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        )
        .unwrap();
        assert!(loaded.order.contains(&"parent".to_string()));
        assert!(loaded.order.contains(&"parent/child".to_string()));
        assert!(loaded.order.contains(&"parent/child/word".to_string()));
        // Must NOT create a phantom `parent/child/word` duplicate or `child/word`.
        assert!(!loaded.order.contains(&"child".to_string()));

        // Verify `scan_source_tokens` does not treat `export x, module word` as a nested module.
        let tokens = source_tokens(
            crate::cinch_corpus::source("src_driver", "m1_2a_export_comma_module_and_nested_only_manifest_file_resolve_cleanly_3"),
            "parent.cinch",
        )
        .unwrap();
        let scanned = scan_source_tokens_opts(&tokens, "parent", false, &crate::core::TargetProfile::native());
        let mod_names: Vec<&str> = scanned.modules.iter().map(|(m, _)| m.as_str()).collect();
        assert_eq!(mod_names, vec!["parent", "parent/word"]);
        assert_eq!(scanned.nested.len(), 1);

        // Missing nested submodule inside existing `parent.cinch` must fail cleanly.
        let dir_miss = tempfile::tempdir().unwrap();
        let root_miss = dir_miss.path();
        std::fs::write(root_miss.join("parent.cinch"), crate::cinch_corpus::source("src_driver", "m1_2a_export_comma_module_and_nested_only_manifest_file_resolve_cleanly_4")).unwrap();
        std::fs::write(root_miss.join("main.cinch"), crate::cinch_corpus::source("src_driver", "m1_2a_export_comma_module_and_nested_only_manifest_file_resolve_cleanly_5")).unwrap();
        let miss_err = match load_project_for(
            &root_miss.join("main.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        ) {
            Ok(_) => panic!("missing nested module must fail"),
            Err(e) => e,
        };
        assert!(miss_err.to_string().contains("parent/missing"), "{miss_err}");
    }

    #[test]
    fn m1_2a_reverse_sibling_collision_catches_nested_child_and_multi_segment_ancestors() {
        // Case A: `parent/child.cinch` itself declares `module deep`, while `parent.cinch` declares `module child`.
        let dir_a = tempfile::tempdir().unwrap();
        let root_a = dir_a.path();
        std::fs::create_dir_all(root_a.join("parent")).unwrap();
        std::fs::write(
            root_a.join("package.toml"),
            r#"
schema = 2
name = "acme/rev-col-a"
version = "0.1.0"
prelude = "none"
modules = [
  { path = "entry.cinch" },
  { path = "parent.cinch" },
  { path = "parent/child.cinch" },
]
"#,
        )
        .unwrap();
        std::fs::write(
            root_a.join("parent.cinch"),
            crate::cinch_corpus::source("src_driver", "m1_2a_reverse_sibling_collision_catches_nested_child_and_multi_segment_ancestors"),
        )
        .unwrap();
        std::fs::write(
            root_a.join("parent/child.cinch"),
            crate::cinch_corpus::source("src_driver", "m1_2a_reverse_sibling_collision_catches_nested_child_and_multi_segment_ancestors_2"),
        )
        .unwrap();
        std::fs::write(
            root_a.join("entry.cinch"),
            crate::cinch_corpus::source("src_driver", "m1_2a_reverse_sibling_collision_catches_nested_child_and_multi_segment_ancestors_3"),
        )
        .unwrap();
        let err_a = match load_project_for(
            &root_a.join("entry.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        ) {
            Ok(_) => panic!("reverse sibling collision must fail even when child has nested modules"),
            Err(e) => e,
        };
        assert!(err_a.to_string().contains("defined both as a nested module"), "{err_a}");

        // Case B: `a/b/c.cinch` collides with `a.cinch` declaring `module b/c`.
        let dir_b = tempfile::tempdir().unwrap();
        let root_b = dir_b.path();
        std::fs::create_dir_all(root_b.join("a/b")).unwrap();
        std::fs::write(
            root_b.join("package.toml"),
            r#"
schema = 2
name = "acme/rev-col-b"
version = "0.1.0"
prelude = "none"
modules = [
  { path = "entry.cinch" },
  { path = "a.cinch" },
  { path = "a/b/c.cinch" },
]
"#,
        )
        .unwrap();
        std::fs::write(
            root_b.join("a.cinch"),
            crate::cinch_corpus::source("src_driver", "m1_2a_reverse_sibling_collision_catches_nested_child_and_multi_segment_ancestors_4"),
        )
        .unwrap();
        std::fs::write(root_b.join("a/b/c.cinch"), crate::cinch_corpus::source("src_driver", "m1_2a_reverse_sibling_collision_catches_nested_child_and_multi_segment_ancestors_5")).unwrap();
        std::fs::write(root_b.join("entry.cinch"), crate::cinch_corpus::source("src_driver", "m1_2a_reverse_sibling_collision_catches_nested_child_and_multi_segment_ancestors_6")).unwrap();
        let err_b = match load_project_for(
            &root_b.join("entry.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        ) {
            Ok(_) => panic!("multi-segment ancestor collision must fail"),
            Err(e) => e,
        };
        assert!(err_b.to_string().contains("defined both as a nested module"), "{err_b}");
    }

    #[test]
    fn m1_2a_package_parse_rejects_empty_allow_and_topo_rejects_cross_file_cycles_only() {
        let err = Package::parse(
            r#"
schema = 2
name = "acme/meta-empty"
version = "0.1.0"
modules = [{ path = "main.cinch" }]
meta_plugins = [{ module = "meta/plugin", allow = [] }]
"#,
        )
        .unwrap_err();
        assert!(err.to_string().contains("must not be empty"), "{err}");

        // Intra-package cycle (same package owner) succeeds as a 2-module SCC.
        let dir_scc = tempfile::tempdir().unwrap();
        let root_scc = dir_scc.path();
        std::fs::write(root_scc.join("a.cinch"), crate::cinch_corpus::source("src_driver", "m1_2a_package_parse_rejects_empty_allow_and_topo_rejects_cross_file_cycles_only")).unwrap();
        std::fs::write(root_scc.join("b.cinch"), crate::cinch_corpus::source("src_driver", "m1_2a_package_parse_rejects_empty_allow_and_topo_rejects_cross_file_cycles_only_2")).unwrap();
        let scc_proj = load_project_for(
            &root_scc.join("a.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        )
        .expect("intra-package a<->b cycle must condense into an SCC");
        assert!(
            scc_proj.sccs.iter().any(|scc| scc.len() == 2 && scc.contains(&"a".to_string()) && scc.contains(&"b".to_string())),
            "expected [a, b] SCC, got {:?}",
            scc_proj.sccs
        );

        // Cross-package cycle (root package `a` <-> vendored `pkg-b` `b`) must still be rejected.
        let dir_cyc = tempfile::tempdir().unwrap();
        let root_cyc = dir_cyc.path();
        std::fs::create_dir_all(root_cyc.join("vendor/pkg-b")).unwrap();
        std::fs::write(
            root_cyc.join("package.toml"),
            "schema = 2\nname = \"acme/root-pkg\"\nversion = \"0.1.0\"\nmodules = [{ path = \"a.cinch\", name = \"a\" }]\n",
        )
        .unwrap();
        std::fs::write(
            root_cyc.join("vendor/pkg-b/package.toml"),
            "schema = 2\nname = \"acme/pkg-b\"\nversion = \"0.1.0\"\nmodules = [{ path = \"b.cinch\", name = \"b\" }]\n",
        )
        .unwrap();
        std::fs::write(root_cyc.join("a.cinch"), crate::cinch_corpus::source("src_driver", "m1_2a_package_parse_rejects_empty_allow_and_topo_rejects_cross_file_cycles_only_3")).unwrap();
        std::fs::write(root_cyc.join("vendor/pkg-b/b.cinch"), crate::cinch_corpus::source("src_driver", "m1_2a_package_parse_rejects_empty_allow_and_topo_rejects_cross_file_cycles_only_4")).unwrap();
        let cyc_err = match load_project_for(
            &root_cyc.join("a.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        ) {
            Ok(_) => panic!("cross-package cycle must be rejected"),
            Err(e) => e,
        };
        assert!(cyc_err.to_string().contains("cycle"), "{cyc_err}");

        // Distinct top-level multi-wrapper modules in one file (same owner) condense into an SCC.
        let dir_wrap = tempfile::tempdir().unwrap();
        let root_wrap = dir_wrap.path();
        std::fs::write(
            root_wrap.join("entry.cinch"),
            crate::cinch_corpus::source("src_driver", "m1_2a_package_parse_rejects_empty_allow_and_topo_rejects_cross_file_cycles_only_5"),
        )
        .unwrap();
        let wrap_proj = load_project_for(
            &root_wrap.join("entry.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        )
        .expect("intra-package sibling multi-wrapper cycle condenses into an SCC");
        assert!(
            wrap_proj.sccs.iter().any(|scc| scc.len() == 2 && scc.contains(&"m1".to_string()) && scc.contains(&"m2".to_string())),
            "expected [m1, m2] SCC, got {:?}",
            wrap_proj.sccs
        );

        // Intra-family mutual parent<->child import in one file succeeds.
        let dir_ok = tempfile::tempdir().unwrap();
        let root_ok = dir_ok.path();
        std::fs::write(
            root_ok.join("parent.cinch"),
            crate::cinch_corpus::source("src_driver", "m1_2a_package_parse_rejects_empty_allow_and_topo_rejects_cross_file_cycles_only_6"),
        )
        .unwrap();
        let ok = load_project_for(
            &root_ok.join("parent.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        )
        .unwrap();
        assert!(ok.order.contains(&"parent".to_string()));
        assert!(ok.order.contains(&"parent/word".to_string()));
    }

    #[test]
    fn packages_toml_workspace_discovery_and_dependencies_shorthand() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("packages/lib")).unwrap();
        std::fs::create_dir_all(root.join("packages/app")).unwrap();
        std::fs::create_dir_all(root.join("packages/ignored")).unwrap();
        std::fs::write(
            root.join("packages.toml"),
            r#"
[workspace]
members = ["packages/*"]
exclude = ["packages/ignored"]
"#,
        )
        .unwrap();
        std::fs::write(
            root.join("packages/lib/package.toml"),
            r#"
schema = 2
name = "acme/lib"
version = "0.1.0"
prelude = "none"

[[modules]]
path = "util.cinch"
exposed = true
"#,
        )
        .unwrap();
        std::fs::write(
            root.join("packages/lib/util.cinch"),
            crate::cinch_corpus::source("src_driver", "packages_toml_workspace_discovery_and_dependencies_shorthand"),
        )
        .unwrap();
        std::fs::write(
            root.join("packages/app/package.toml"),
            r#"
schema = 2
name = "acme/app"
version = "0.1.0"
prelude = "none"

[[modules]]
path = "main.cinch"

[dependencies]
"acme/lib" = { path = "../lib" }
"reg/extra" = "^1.0"
"#,
        )
        .unwrap();
        std::fs::write(
            root.join("packages/app/main.cinch"),
            crate::cinch_corpus::source("src_driver", "packages_toml_workspace_discovery_and_dependencies_shorthand_2"),
        )
        .unwrap();
        // Excluded member with colliding module name must not be loaded.
        std::fs::write(
            root.join("packages/ignored/package.toml"),
            "schema = 2\nname = \"acme/ignored\"\nversion = \"0.1.0\"\nprelude = \"none\"\nmodules = [{ path = \"util.cinch\" }]\n",
        )
        .unwrap();
        std::fs::write(
            root.join("packages/ignored/util.cinch"),
            crate::cinch_corpus::source("src_driver", "packages_toml_workspace_discovery_and_dependencies_shorthand_3"),
        )
        .unwrap();

        let loaded = load_project_for(
            &root.join("packages/app/main.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        )
        .unwrap();
        assert!(loaded.order.contains(&"util".to_string()));
        assert!(loaded.order.contains(&"main".to_string()));
        assert_eq!(loaded.packages.len(), 2);

        // `[dependencies]` shorthand also parses cleanly through `Package::parse`.
        let pkg = Package::parse(
            r#"
schema = 2
name = "acme/shorthand"
version = "0.1.0"
modules = [{ path = "main.cinch" }]

[dependencies]
"ns/one" = "^1.0"
"ns/two" = { version = "^2.0" }
"ns/local" = { path = "../local" }
"ns/git" = { git = "https://example.com/repo.git", rev = "deadbeef" }
"#,
        )
        .unwrap();
        assert_eq!(pkg.name, "acme/shorthand");
        assert_eq!(
            pkg.path_dependencies,
            vec![("ns/local".to_string(), PathBuf::from("../local"))],
            "only the path entry is a directory to follow, with the name it declares"
        );
    }

    /// A package declares its dependency by path: the loader follows it from
    /// that manifest, so the dependency's modules are in the project without
    /// being vendored under it (`design/package-management.md`, "Sources").
    #[test]
    fn path_dependencies_are_followed_from_the_declaring_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("app")).unwrap();
        std::fs::create_dir_all(root.join("libs/util")).unwrap();
        std::fs::write(
            root.join("libs/util/package.toml"),
            "schema = 2\nname = \"acme/util\"\nversion = \"0.1.0\"\nprelude = \"none\"\nmodules = [{ path = \"util.cinch\", exposed = true }]\n",
        )
        .unwrap();
        std::fs::write(root.join("libs/util/util.cinch"), crate::cinch_corpus::source("src_driver", "path_dependencies_are_followed_from_the_declaring_manifest")).unwrap();
        std::fs::write(
            root.join("app/package.toml"),
            "schema = 2\nname = \"acme/app\"\nversion = \"0.1.0\"\nprelude = \"none\"\nmodules = [{ path = \"main.cinch\" }]\n\n[dependencies]\n\"acme/util\" = { path = \"../libs/util\" }\n",
        )
        .unwrap();
        std::fs::write(root.join("app/main.cinch"), crate::cinch_corpus::source("src_driver", "path_dependencies_are_followed_from_the_declaring_manifest_2")).unwrap();
        let loaded = load_project_for(
            &root.join("app/main.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        )
        .unwrap();
        assert!(loaded.order.contains(&"util".to_string()), "the dependency's module is in the project: {:?}", loaded.order);
        assert!(loaded.order.contains(&"main".to_string()));
        assert_eq!(loaded.packages.len(), 2, "the project and its dependency");
        // The dependency is a dependency, not a project package: a
        // diagnostic names it `<package>/<path>`.
        assert_eq!(loaded.display.get("util").map(String::as_str), Some("acme/util/util.cinch"));

        // A path that names no package is refused, not silently skipped.
        std::fs::write(
            root.join("app/package.toml"),
            "schema = 2\nname = \"acme/app\"\nversion = \"0.1.0\"\nprelude = \"none\"\nmodules = [{ path = \"main.cinch\" }]\n\n[dependencies]\n\"acme/util\" = { path = \"../libs/absent\" }\n",
        )
        .unwrap();
        let err = match load_project_for(
            &root.join("app/main.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        ) {
            Ok(_) => panic!("a path dependency without a manifest must be refused"),
            Err(e) => e,
        };
        assert!(err.to_string().contains("libs/absent"), "{err}");
    }

    /// `cinch pkg install` materialises a path dependency under `vendor/`,
    /// and the project manifest keeps the `path` entry that names it. The
    /// installed copy is the package the project has; following the origin
    /// path would load a second copy of the same name and collide on its
    /// modules. The name decides before the path is touched, so a project
    /// installed from a path that is gone still builds.
    #[test]
    fn an_installed_vendor_copy_supersedes_the_path_dependency_that_named_it() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("app")).unwrap();
        std::fs::write(
            root.join("app/package.toml"),
            "schema = 2\nname = \"acme/app\"\nversion = \"0.1.0\"\nprelude = \"none\"\nmodules = [{ path = \"main.cinch\" }]\n\n[dependencies]\n\"acme/util\" = { path = \"../libs/util\" }\n",
        )
        .unwrap();
        std::fs::write(root.join("app/main.cinch"), crate::cinch_corpus::source("src_driver", "an_installed_vendor_copy_supersedes_the_path_dependency_that_named_it")).unwrap();
        // What the installer wrote, at the path the project declares (which
        // does not exist here: the origin was removed after installing).
        std::fs::create_dir_all(root.join("app/vendor/acme/util/0.1.0")).unwrap();
        std::fs::write(
            root.join("app/vendor/acme/util/0.1.0/package.toml"),
            "schema = 2\nname = \"acme/util\"\nversion = \"0.1.0\"\nprelude = \"none\"\nmodules = [{ path = \"util.cinch\", exposed = true }]\n",
        )
        .unwrap();
        std::fs::write(root.join("app/vendor/acme/util/0.1.0/util.cinch"), crate::cinch_corpus::source("src_driver", "an_installed_vendor_copy_supersedes_the_path_dependency_that_named_it_2")).unwrap();
        let loaded = load_project_for(
            &root.join("app/main.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        )
        .unwrap();
        assert!(loaded.order.contains(&"util".to_string()));
        assert_eq!(loaded.packages.len(), 2, "the project and one copy of its dependency");
        assert!(
            loaded.packages.iter().any(|(dir, _, _)| dir.ends_with("vendor/acme/util/0.1.0")),
            "the installed copy is the one loaded: {:?}",
            loaded.packages.iter().map(|(dir, _, _)| dir.display().to_string()).collect::<Vec<_>>()
        );
    }

    /// The package at a declared path must be the one the entry names: the
    /// source resolver refuses a mismatch, and so does the loader rather
    /// than admitting whatever package sits there.
    #[test]
    fn a_path_dependency_whose_manifest_declares_another_name_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("app")).unwrap();
        std::fs::create_dir_all(root.join("libs/util")).unwrap();
        std::fs::write(
            root.join("libs/util/package.toml"),
            "schema = 2\nname = \"acme/other\"\nversion = \"0.1.0\"\nprelude = \"none\"\nmodules = [{ path = \"util.cinch\", exposed = true }]\n",
        )
        .unwrap();
        std::fs::write(root.join("libs/util/util.cinch"), crate::cinch_corpus::source("src_driver", "a_path_dependency_whose_manifest_declares_another_name_is_refused")).unwrap();
        std::fs::write(
            root.join("app/package.toml"),
            "schema = 2\nname = \"acme/app\"\nversion = \"0.1.0\"\nprelude = \"none\"\nmodules = [{ path = \"main.cinch\" }]\n\n[dependencies]\n\"acme/util\" = { path = \"../libs/util\" }\n",
        )
        .unwrap();
        std::fs::write(root.join("app/main.cinch"), crate::cinch_corpus::source("src_driver", "a_path_dependency_whose_manifest_declares_another_name_is_refused_2")).unwrap();
        let err = match load_project_for(
            &root.join("app/main.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        ) {
            Ok(_) => panic!("a dependency that declares another name must be refused"),
            Err(e) => e,
        };
        let text = err.to_string();
        assert!(text.contains("acme/util") && text.contains("acme/other"), "{text}");
    }

    /// One version per package name: two traversed paths that name the same
    /// package but resolve to different directories are refused, as
    /// `pkg::LocalPlanner` refuses two contents for one name, instead of
    /// whichever the traversal reached first winning.
    #[test]
    fn two_paths_naming_one_package_in_different_directories_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("app")).unwrap();
        std::fs::write(
            root.join("app/package.toml"),
            "schema = 2\nname = \"acme/app\"\nversion = \"0.1.0\"\nprelude = \"none\"\nmodules = [{ path = \"main.cinch\" }]\n\n[dependencies]\n\"acme/a\" = { path = \"../libs/a\" }\n\"acme/b\" = { path = \"../libs/b\" }\n",
        )
        .unwrap();
        std::fs::write(root.join("app/main.cinch"), crate::cinch_corpus::source("src_driver", "two_paths_naming_one_package_in_different_directories_are_refused")).unwrap();
        // `a` and `b` both depend on `acme/util`, at two different packages.
        for (name, other) in [("a", "util-one"), ("b", "util-two")] {
            std::fs::create_dir_all(root.join(format!("libs/{name}"))).unwrap();
            std::fs::write(
                root.join(format!("libs/{name}/package.toml")),
                format!("schema = 2\nname = \"acme/{name}\"\nversion = \"0.1.0\"\nprelude = \"none\"\nmodules = [{{ path = \"{name}.cinch\", exposed = true }}]\n\n[dependencies]\n\"acme/util\" = {{ path = \"../{other}\" }}\n"),
            )
            .unwrap();
            std::fs::write(root.join(format!("libs/{name}/{name}.cinch")), crate::cinch_corpus::fill(&crate::cinch_corpus::source("src_driver", "two_paths_naming_one_package_in_different_directories_are_refused_2"), &[])).unwrap();
        }
        for other in ["util-one", "util-two"] {
            std::fs::create_dir_all(root.join(format!("libs/{other}"))).unwrap();
            std::fs::write(
                root.join(format!("libs/{other}/package.toml")),
                "schema = 2\nname = \"acme/util\"\nversion = \"0.1.0\"\nprelude = \"none\"\nmodules = [{ path = \"util.cinch\", exposed = true }]\n",
            )
            .unwrap();
            std::fs::write(root.join(format!("libs/{other}/util.cinch")), crate::cinch_corpus::source("src_driver", "two_paths_naming_one_package_in_different_directories_are_refused_3")).unwrap();
        }
        let err = match load_project_for(
            &root.join("app/main.cinch"),
            &crate::core::BuildProfiles::native(),
            None,
            None,
            true,
        ) {
            Ok(_) => panic!("two directories for one package name must be refused"),
            Err(e) => e,
        };
        let text = err.to_string();
        assert!(text.contains("one version per package name") && text.contains("acme/util"), "{text}");
        assert!(text.contains("util-one") && text.contains("util-two"), "both directories are named: {text}");
    }
}

#[cfg(test)]
mod draft_03_m1_2c_exec_tests {
    use super::*;

    fn check_d03(src: &str, profile: &crate::core::TargetProfile) -> Result<crate::core::Program> {
        let core_src = crate::cinch_corpus::source("src_driver", "compile_and_run_d03_with_ir");
        let prelude_src = crate::cinch_corpus::source("src_driver", "compile_and_run_d03_with_ir_2");
        let base_fix = crate::parser::FixityTable::new();
        let core_toks = crate::layout::layout(crate::lexer::lex(core_src).unwrap()).unwrap();
        let core_parsed = crate::parser::parse_modules_with_root(
            &core_toks,
            "data/core",
            &base_fix,
            &HashMap::new(),
        )
        .expect("parse core");
        let prelude_toks = crate::layout::layout(crate::lexer::lex(prelude_src).unwrap()).unwrap();
        let prelude_parsed = crate::parser::parse_modules_with_root(
            &prelude_toks,
            "prelude",
            &base_fix,
            &HashMap::new(),
        )
        .expect("parse prelude");
        let main_toks = crate::layout::layout(crate::lexer::lex(src).unwrap()).unwrap();
        let main_parsed = crate::parser::parse_modules_with_root(
            &main_toks,
            "Main",
            &base_fix,
            &prelude_parsed.exported_fixities,
        )
        .expect("parse main");

        let mut prelude_mods = core_parsed.modules;
        prelude_mods.extend(prelude_parsed.modules);
        let mut scx = StagingCx::default();
        scx.entry_modules = vec!["Main".to_string()];
        let hashes = HashMap::new();
        crate::check::check_program_multi_full(
            &prelude_mods,
            &main_parsed.modules,
            &hashes,
            &scx,
            &[],
            profile,
        )
        .map(|(program, _, _, _)| program)
    }

    fn compile_and_run_d03_with_ir(
        src: &str,
        c_src: Option<&str>,
        threads_list: &[&str],
    ) -> String {
        let tmp = scratch_dir("d03-m12c-exec").unwrap();
        let profile = crate::core::TargetProfile::native();
        let common_c = r#"
#include <stdint.h>
int64_t cinch_test_add(int64_t a, int64_t b) { return a + b; }
int64_t cinch_test_eq(int64_t a, int64_t b) { return a == b ? 1 : 0; }
"#;
        let program = check_d03(src, &profile).expect("typecheck Draft 0.3 exec test");

        let (mut program, _opt) = crate::specialize::optimize(&program, &profile)
            .expect("specialize");
        crate::ad::lower_program(&mut program).expect("ad lower");
        let pre_rc_dump = program
            .fns
            .iter()
            .filter(|f| f.id.as_str().contains("optic") || f.id.as_str().starts_with("Main."))
            .map(|f| format!("fn {} ({:?}) = {:?}", f.id.symbol(), f.params, f.body))
            .collect::<Vec<_>>()
            .join("\n");
        let program = crate::rc::insert_closed(program, &profile)
            .unwrap_or_else(|e| panic!("rc insert: {e:?}\n--- PRE-RC DUMP ---\n{pre_rc_dump}"));
        let program = stack_alloc(program, &profile, &DriverOptions::default());
        let ir = crate::codegen::emit_for(&profile, &program).expect("codegen");

        let ir_path = tmp.join("program.ll");
        let exe_path = tmp.join("program");
        std::fs::write(&ir_path, &ir).unwrap();

        let mut obj_paths: Vec<String> = Vec::new();
        if let Some(extra) = c_src {
            let full_c = format!("{common_c}\n{extra}");
            let c_path = tmp.join("fixture.c");
            let o_path = tmp.join("fixture.o");
            std::fs::write(&c_path, full_c).unwrap();
            let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
            let status = std::process::Command::new(cc)
                .args(["-O2", "-c", "-pthread"])
                .arg(&c_path)
                .arg("-o")
                .arg(&o_path)
                .status()
                .expect("invoke C compiler for fixture");
            assert!(status.success(), "fixture C compilation failed");
            obj_paths.push(o_path.to_string_lossy().into_owned());
        }
        let obj_refs: Vec<&str> = obj_paths.iter().map(String::as_str).collect();
        link_with(&ir_path, &exe_path, &obj_refs, &LinkPlan::default())
            .expect("link compiled binary");

        for &threads in threads_list {
            let out = std::process::Command::new(&exe_path)
                .env("CINCH_LEAK_CHECK", "1")
                .env("CINCH_RC_DEBUG", "1")
                .env("CINCH_THREADS", threads)
                .output()
                .expect("run compiled binary");
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(
                out.status.code() == Some(42),
                "threads={threads} failed: status={:?}, stdout={}, stderr={}",
                out.status.code(),
                String::from_utf8_lossy(&out.stdout),
                stderr
            );
            assert!(
                stderr.contains("cinch-leak:") && stderr.contains("leaked=0") && !stderr.contains("LEAK"),
                "threads={threads} leaked under CINCH_LEAK_CHECK=1: {stderr}"
            );
        }
        let _ = std::fs::remove_dir_all(&tmp);
        ir
    }

    fn compile_and_run_d03(
        src: &str,
        c_src: Option<&str>,
        threads_list: &[&str],
    ) {
        let _ = compile_and_run_d03_with_ir(src, c_src, threads_list);
    }

    #[test]
    fn m1_2c_exec_timeout_race_and_app_auto_thunk() {
        let src = crate::cinch_corpus::source("src_driver", "m1_2c_exec_timeout_race_and_app_auto_thunk");
        compile_and_run_d03(src, None, &["1", "4"]);
    }

    #[test]
    fn m1_2c_exec_with_background_cancels_loop() {
        let src = crate::cinch_corpus::source("src_driver", "m1_2c_exec_with_background_cancels_loop");
        compile_and_run_d03(src, None, &["1", "4"]);
    }

    #[test]
    fn m1_2c_exec_recv_or_cancel_ready_and_cancelled() {
        let src = crate::cinch_corpus::source("src_driver", "m1_2c_exec_recv_or_cancel_ready_and_cancelled");
        compile_and_run_d03(src, None, &["1", "4"]);
    }

    #[test]
    fn m1_2c_exec_run_blocking_with_cancel_and_fast_drop() {
        // A hook and an opaque foreign wait do not establish that the hook
        // wakes the worker. Exercise the real wakeup in runtime/tests/sched.rs.
        let src = crate::cinch_corpus::source("src_driver", "m1_2c_exec_run_blocking_with_cancel_and_fast_drop");
        let err = check_d03(src, &crate::core::TargetProfile::native())
            .err().expect("unproved foreign wakeup");
        assert!(err.to_string().contains("E-TASK-SHUTDOWN"), "{err}");

        // Outside a cancellable scope the foreign call is allowed. Check
        // the generated code and the unused hook's lifetime on both pools.
        let fast = crate::cinch_corpus::source("src_driver", "blocking_fast_drop");
        let c_src = r#"
#include <stdint.h>
static int64_t calls = 0;
void test_trigger_cancel(void) { calls += 1; }
int64_t test_hook_calls(void) { return calls; }
int64_t test_fast_ok(int64_t v) { return v; }
"#;
        compile_and_run_d03(fast, Some(c_src), &["1", "4"]);
    }

    #[test]
    fn m1_2c_exec_run_blocking_without_foreign_and_abandon() {
        // 1. Standalone `run-blocking-with-cancel` + `run-blocking-or-abandon` with NO `foreign` imports in Main.
        let no_foreign_src = crate::cinch_corpus::source("src_driver", "m1_2c_exec_run_blocking_without_foreign_and_abandon");
        compile_and_run_d03(no_foreign_src, None, &["1", "4"]);

        // 2. Real timed-out `run-blocking-or-abandon` abandons slow blocking call immediately without leak.
        let c_src = r#"
#include <stdint.h>
#include <unistd.h>

int64_t test_slow_block(int64_t ms) {
    usleep((useconds_t)(ms * 1000));
    return 77;
}

int64_t test_fast_block(int64_t v) {
    return v;
}
"#;
        let abandon_src = crate::cinch_corpus::source("src_driver", "m1_2c_exec_run_blocking_without_foreign_and_abandon_2");
        compile_and_run_d03(abandon_src, Some(c_src), &["1", "4"]);
    }

    #[test]
    fn m1_2c_exec_auto_thunk_no_double_thunk_ir_and_run() {
        let var_src = crate::cinch_corpus::source("src_driver", "m1_2c_exec_auto_thunk_no_double_thunk_ir_and_run");
        let ir1 = compile_and_run_d03_with_ir(var_src, None, &["1", "4"]);
        let delay_calls1 = ir1.matches("call i64 @\"cinch.prim.delay\"(").count();
        assert_eq!(
            delay_calls1, 1,
            "expected only 1 cinch.prim.delay call in IR for `(42: [] Int)`, got {delay_calls1}"
        );

        let app_src = crate::cinch_corpus::source("src_driver", "m1_2c_exec_auto_thunk_no_double_thunk_ir_and_run_2");
        let ir2 = compile_and_run_d03_with_ir(app_src, None, &["1", "4"]);
        let delay_calls2 = ir2.matches("call i64 @\"cinch.prim.delay\"(").count();
        assert_eq!(
            delay_calls2, 1,
            "expected only 1 cinch.prim.delay call in IR for `wrap-thunk 42`, got {delay_calls2}"
        );
    }

    #[test]
    fn m1_2c_exec_race_alloc_spin_vs_sleep_single_thread() {
        let src = crate::cinch_corpus::source("src_driver", "m1_2c_exec_race_alloc_spin_vs_sleep_single_thread");
        compile_and_run_d03(src, None, &["1", "4"]);
    }
}

#[cfg(test)]
mod draft_03_m1_2d_exec_tests {
    use super::*;

    fn compile_and_run_d03_m12d(src: &str) -> (String, String) {
        let tmp = scratch_dir("d03-m12d-exec").unwrap();
        let profile = crate::core::TargetProfile::native();
        let core_src = crate::cinch_corpus::source("src_driver", "compile_and_run_d03_m12d");
        let prelude_src = crate::cinch_corpus::source("src_driver", "compile_and_run_d03_m12d_2");
        let common_c = r#"
#include <stdint.h>
int64_t cinch_test_eq(int64_t a, int64_t b) { return a == b ? 1 : 0; }
"#;
        let base_fix = crate::parser::FixityTable::new();
        let core_toks = crate::layout::layout(crate::lexer::lex(core_src).unwrap()).unwrap();
        let core_parsed = crate::parser::parse_modules_with_root(
            &core_toks,
            "data/core",
            &base_fix,
            &HashMap::new(),
        )
        .expect("parse core");
        let prelude_toks = crate::layout::layout(crate::lexer::lex(prelude_src).unwrap()).unwrap();
        let prelude_parsed = crate::parser::parse_modules_with_root(
            &prelude_toks,
            "prelude",
            &base_fix,
            &HashMap::new(),
        )
        .expect("parse prelude");
        let main_toks = crate::layout::layout(crate::lexer::lex(src).unwrap()).unwrap();
        let main_parsed = crate::parser::parse_modules_with_root(
            &main_toks,
            "Main",
            &base_fix,
            &prelude_parsed.exported_fixities,
        )
        .expect("parse main");

        let mut prelude_mods = core_parsed.modules;
        prelude_mods.extend(prelude_parsed.modules);
        let mut scx = StagingCx::default();
        scx.entry_modules = vec!["Main".to_string()];
        let hashes = HashMap::new();
        let (program, _ifaces, _report, _) = crate::check::check_program_multi_full(
            &prelude_mods,
            &main_parsed.modules,
            &hashes,
            &scx,
            &[],
            &profile,
        )
        .expect("typecheck Draft 0.3 m12d exec test");

        let (mut program, _opt) = crate::specialize::optimize(&program, &profile)
            .expect("specialize");
        crate::ad::lower_program(&mut program).expect("ad lower");
        let pre_rc_dump = program
            .fns
            .iter()
            .filter(|f| f.id.as_str().contains("optic") || f.id.as_str().starts_with("Main."))
            .map(|f| format!("fn {} ({:?}) = {:?}", f.id.symbol(), f.params, f.body))
            .collect::<Vec<_>>()
            .join("\n");
        let program = crate::rc::insert_closed(program, &profile)
            .unwrap_or_else(|e| panic!("rc insert: {e:?}\n--- PRE-RC DUMP ---\n{pre_rc_dump}"));
        let core_dump = program
            .fns
            .iter()
            .filter(|f| f.id.as_str().starts_with("Main."))
            .map(|f| format!("fn {} = {:?}", f.id.symbol(), f.body))
            .collect::<Vec<_>>()
            .join("\n");
        let program = stack_alloc(program, &profile, &DriverOptions::default());
        let ir = crate::codegen::emit_for(&profile, &program).expect("codegen");

        let ir_path = tmp.join("program.ll");
        let exe_path = tmp.join("program");
        std::fs::write(&ir_path, &ir).unwrap();

        let c_path = tmp.join("fixture.c");
        let o_path = tmp.join("fixture.o");
        std::fs::write(&c_path, common_c).unwrap();
        let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
        let status = std::process::Command::new(cc)
            .args(["-O2", "-c", "-pthread"])
            .arg(&c_path)
            .arg("-o")
            .arg(&o_path)
            .status()
            .expect("invoke C compiler");
        assert!(status.success(), "C compilation failed");
        let o_str = o_path.to_string_lossy().into_owned();
        link_with(&ir_path, &exe_path, &[o_str.as_str()], &LinkPlan::default())
            .expect("link compiled binary");

        let out = std::process::Command::new(&exe_path)
            .env("CINCH_LEAK_CHECK", "1")
            .env("CINCH_RC_DEBUG", "1")
            .output()
            .expect("run compiled binary");
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(
            out.status.code() == Some(42),
            "failed: status={:?}, stdout={}, stderr={}\n--- RC CORE ---\n{}",
            out.status,
            String::from_utf8_lossy(&out.stdout),
            stderr,
            core_dump
        );
        assert!(
            stderr.contains("cinch-leak:") && stderr.contains("leaked=0") && !stderr.contains("LEAK"),
            "leaked under CINCH_LEAK_CHECK=1: {stderr}"
        );
        let _ = std::fs::remove_dir_all(&tmp);
        (core_dump, ir)
    }

    #[test]
    fn m1_2d_exec_flat_try_plain_do_local_do_and_handle() {
        let src = crate::cinch_corpus::source("src_driver", "m1_2d_exec_flat_try_plain_do_local_do_and_handle");
        // a = 10 + 2 + 1 = 13
        // b = 4 + 2 + 3 = 9
        // c = 5
        // d = (3 + 1) * 2 = 8
        // e = 1 + 1 + 1 = 3
        // f = 2 + 1 = 3
        // wait: 13 + 9 + 5 + 8 + 3 + 3 = 41 -> adjust one +1 so sum == 42!
        let src_42 = src.replace("let a = handle (step-ask 2)", "let a = handle (step-ask 3)");
        let (_core, _ir) = compile_and_run_d03_m12d(&src_42);
    }

    #[test]
    fn m1_2d_exec_records_punning_deep_update_and_perceus_reuse() {
        let src = crate::cinch_corpus::source("src_driver", "m1_2d_exec_records_punning_deep_update_and_perceus_reuse");
        // city=12 + zip=5 + bv=10 + ms=(1+1=2) + extra=11 = 40; let zip = 7 -> 42!
        let src_42 = src.replace("user.addr.zip = 5", "user.addr.zip = 7");
        let (core_dump, _ir) = compile_and_run_d03_m12d(&src_42);
        assert!(
            core_dump.contains("Reuse"),
            "expected Perceus in-place `Reuse` in Main.bump-box / deep update Core IR, got:\n{core_dump}"
        );
    }

    #[test]
    fn m1_2d_exec_optic_lattice_runtime_and_first_class() {
        let src = crate::cinch_corpus::source("src_driver", "m1_2d_exec_optic_lattice_runtime_and_first_class");
        // a=10, b=4, c=5, d=3, e=2+4=6, f=20 -> too big! Adjust:
        // Wait: 10+4+5+3+6+20 = 48. Let's replace city=20 with city=5 -> 10+4+5+3+6+5 + g(1) + h((0+2)+(1+3)=6) + k((0+1)+(1+0)=2) + m(1) = 43.
        // Replace d: `if ok then 2 else 0` -> 42!
        let src_42 = src
            .replace("city = 20", "city = 5")
            .replace("if ok then 3 else 0", "if ok then 2 else 0");
        let (_core, _ir) = compile_and_run_d03_m12d(&src_42);
    }

    #[test]
    fn m1_2d_exec_type_aliases_hkt_and_codata_getter() {
        let src = crate::cinch_corpus::source("src_driver", "m1_2d_exec_type_aliases_hkt_and_codata_getter");
        // v = 22, o = 20 -> 42!
        let (_core, _ir) = compile_and_run_d03_m12d(src);
    }

    #[test]
    fn m1_2d_exec_r2_optics_deep_ix_aliases_reindexed_and_nullary_ctors() {
        let src = crate::cinch_corpus::source("src_driver", "m1_2d_exec_r2_optics_deep_ix_aliases_reindexed_and_nullary_ctors");
        // a = 5 + 2 = 7
        // b = 3 + 4 = 7
        // c = 3
        // d = 3 + 4 = 7
        // e = 4 + 5 = 9
        // f = 1
        // g = (0 + 1) + (1 + 2) = 4
        // h = 22 -> replace with `2` so h = 4 => 7+7+3+7+9+1+4+4 = 42!
        let src_42 = src.replace("pure (\\z -> z + y) 20", "pure (\\z -> z + y) 2");
        let (_core, _ir) = compile_and_run_d03_m12d(&src_42);
    }

    #[test]
    fn m1_2d_exec_r2_resume_underscore_and_emit_k_across_abort() {
        let src = crate::cinch_corpus::source("src_driver", "m1_2d_exec_r2_resume_underscore_and_emit_k_across_abort");
        // Wait: h-ind had `if x == 0 then throw 5 else Ok 0` -> branch types mismatch (`throw 5` vs `Ok 0` in `return v -> Ok v`!). Fix `else 0`.
        // Sum: r1=5 + r2=6 + r3=15 + r4=16 = 42!
        let src_42 = src.replace("else Ok 0", "else 0");
        let (_core, _ir) = compile_and_run_d03_m12d(&src_42);
    }

    #[test]
    fn m1_2d_exec_r3_compose_effects_and_meta_target_chains() {
        let src = crate::cinch_corpus::source("src_driver", "m1_2d_exec_r3_compose_effects_and_meta_target_chains");
        // r1 = 1 + 3 + 1 = 5
        // r2 = 1 + 4 + 1 = 6
        // r3 = 1 + 2 = 3
        // r4 = 0 + 4 + 2 = 6
        // r5 = 7
        // r6 = 5
        // r7 = 6
        // r8 = 4
        // r9 = 2
        // Sum: 5 + 6 + 3 + 6 + 7 + 5 + 6 + 4 + 2 = 44 -> replace `score = 4` with `score = 2` so r4 = 4 => total 42!
        let src_42 = src.replace("Member { score = 4 }", "Member { score = 2 }");
        let (_core, _ir) = compile_and_run_d03_m12d(&src_42);
    }

    #[test]
    fn m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build() {
        // 1. Combined native execution via `compile_and_run_d03_m12d` covering all 5 previously
        //    hanging `PendingOptic` `.[k]` forms + `p13_meta_dyn_ix` + `p14_tail_args` +
        //    `comp user-name` + `to-list (.members.[] >>> .addr.city >>> fn)`.
        let src = crate::cinch_corpus::source("src_driver", "m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build");
        // r1 = 1 + 2 = 3
        // r2 = 1 + 2 = 3
        // r3 = 5
        // r4 = 0 + 2 + 2 = 4
        // r5 = 6
        // r6 = 7
        // r7 = 8
        // r8 = 5 + 1 = 6
        // Sum: 3 + 3 + 5 + 4 + 6 + 7 + 8 + 6 = 42
        let (_core, _ir) = compile_and_run_d03_m12d(src);

        // 2. Individual standalone builds + native executions (plus `count_program` / `rc::insert`
        //    audit) for each previously hanging `PendingOptic` `.[k]` / `Ty::Meta` / trailing-arg case.
        let preamble = crate::cinch_corpus::source("src_driver", "m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build_2");
        let standalone_cases = [
            (
                "first_class_ix_set",
                crate::cinch_corpus::source("src_driver", "m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build_3"),
            ),
            (
                "p3_reindexed_iover",
                crate::cinch_corpus::source("src_driver", "m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build_4"),
            ),
            (
                "meta_ix_preview_after_mapped",
                crate::cinch_corpus::source("src_driver", "m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build_5"),
            ),
            (
                "meta_ix_nested_set_after_noix",
                crate::cinch_corpus::source("src_driver", "m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build_6"),
            ),
            (
                "meta_nonvar_ix_expr",
                crate::cinch_corpus::source("src_driver", "m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build_7"),
            ),
            (
                "p13_meta_dyn_ix",
                crate::cinch_corpus::source("src_driver", "m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build_8"),
            ),
            (
                "p14_tail_args",
                crate::cinch_corpus::source("src_driver", "m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build_9"),
            ),
        ];
        for (label, body) in standalone_cases {
            let full_src = format!("{preamble}\n{body}");
            let t0 = std::time::Instant::now();
            let (_c, _i) = compile_and_run_d03_m12d(&full_src);
            assert!(
                t0.elapsed() < std::time::Duration::from_secs(15),
                "standalone case `{label}` took too long ({:?})",
                t0.elapsed()
            );
        }
        // Also exercise `count_program` (`rc::insert`) directly on `p3_reindexed_iover`
        // + `let l = .members.[0].score in set l 42 g` (mirroring `Mode::Build` / `--dump-core owned`).
        let core_src = crate::cinch_corpus::source("src_driver", "m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build_10");
        let prelude_src = crate::cinch_corpus::source("src_driver", "m1_2d_exec_r4_pending_ix_meta_chains_trailing_args_and_mode_build_11");
        let main_src = format!("{preamble}\n{}", standalone_cases[1].1);
        let base_fix = crate::parser::FixityTable::new();
        let core_parsed = crate::parser::parse_modules_with_root(
            &crate::layout::layout(crate::lexer::lex(core_src).unwrap()).unwrap(),
            "data/core",
            &base_fix,
            &HashMap::new(),
        )
        .unwrap();
        let prelude_parsed = crate::parser::parse_modules_with_root(
            &crate::layout::layout(crate::lexer::lex(prelude_src).unwrap()).unwrap(),
            "prelude",
            &base_fix,
            &HashMap::new(),
        )
        .unwrap();
        let main_parsed = crate::parser::parse_modules_with_root(
            &crate::layout::layout(crate::lexer::lex(&main_src).unwrap()).unwrap(),
            "Main",
            &base_fix,
            &prelude_parsed.exported_fixities,
        )
        .unwrap();
        let mut prelude_mods = core_parsed.modules;
        prelude_mods.extend(prelude_parsed.modules);
        let mut scx = StagingCx::default();
        scx.entry_modules = vec!["Main".to_string()];
        let profile = crate::core::TargetProfile::native();
        let (program, _, _, _) = crate::check::check_program_multi_full(
            &prelude_mods,
            &main_parsed.modules,
            &HashMap::new(),
            &scx,
            &[],
            &profile,
        )
        .unwrap();
        let t0 = std::time::Instant::now();
        let _counted = count_program(program, &profile, &DriverOptions::default(), Mode::Build, &[])
            .expect("count_program must complete cleanly");
        assert!(
            t0.elapsed() < std::time::Duration::from_secs(5),
            "count_program took too long ({:?})",
            t0.elapsed()
        );
    }

    #[test]
    fn r5_exec_pure_builtin_methods_compose_and_ix_preview() {
        let cases = [
            (
                "direct_pure_fn_compose",
                crate::cinch_corpus::source("src_driver", "r5_exec_pure_builtin_methods_compose_and_ix_preview"),
            ),
            (
                "let_bound_compose_pure",
                crate::cinch_corpus::source("src_driver", "r5_exec_pure_builtin_methods_compose_and_ix_preview_2"),
            ),
            (
                "pure_ix_preview",
                crate::cinch_corpus::source("src_driver", "r5_exec_pure_builtin_methods_compose_and_ix_preview_3"),
            ),
        ];
        for (_label, src) in cases {
            let (_core, _ir) = crate::check::with_compact_native_tables(|| compile_and_run_d03_m12d(src));
        }
    }

    #[test]
    fn m1_3a_scan_file_detects_use_meta_imports() {
        let src = crate::cinch_corpus::source("src_driver", "m1_3a_scan_file_detects_use_meta_imports");
        let scanned = scan_file(src, "app.cinch").expect("scan_file should succeed");
        assert_eq!(scanned.modules.len(), 1);
        let (mod_name, imps) = &scanned.modules[0];
        assert_eq!(mod_name, "app");
        assert!(imps.contains(&("security/taint".to_string(), true)), "imps={imps:?}");
        assert!(imps.contains(&("data/list".to_string(), false)), "imps={imps:?}");
    }
}
