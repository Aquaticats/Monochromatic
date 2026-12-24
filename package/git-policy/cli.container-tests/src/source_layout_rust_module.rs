//! What:
//!  The file that declares one Rust module of a crate,
//!  found by the module's own name through the crate's declarations.
//! Why:
//!  A split moves files between folders,
//!  so a test that names a folder reads nothing on the moved tree.
//!   One file must declare the name,
//!  and zero or several are refused by a sentence naming what was searched and where each declaration stands.
//!  Captured from `package/git-policy/cli/bin/rust-source-file-of-module.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { rustSourceFileOfModule, type DeclaredModule } from './rust-source-file-of-module.ts';
//! ```

/// Import the crate's module path relative calculator.
use crate::source_layout_node_paths::relative_posix;
/// Import the shared Cargo target parser.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_cargo_targets::parse_cargo_targets;
/// Import the shared scanner error type.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_error::CargoMutantsToolingError;
/// Import the shared Node path join.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_paths::join_paths;
/// Import the shared insertion-ordered reference root set.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_string_set::StringSet;
/// Import the shared module scanner and its entry shape.
use monochromatic_mutation_test_cli_cargo_mutants::rust_module_target_scan::scan_target_modules;
/// Import serialization for captured module records.
use serde::Serialize;
/// Import ordered maps for the per-crate remembered scan.
use std::collections::HashMap;
/// Import formatting for refusal display.
use std::fmt;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One module a crate declares:
///  its module path and the file that holds it.
/// Why:
///  A caller names a module by its last segment and gets both back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeclaredModule = { path: string[]; file: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeclaredModule {
    /// The module path from its target's root,
    /// segment by segment as the declaration names it.
    pub path: Vec<String>,
    /// The absolute path of the file that holds the module,
    /// found by following the declarations from the target's root.
    pub file: String,
}

/// What:
///  The refusal when no file or more than one file declares a module name.
/// Why:
///  A renamed or duplicated module is reported with its count and every place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RustModuleFileError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustModuleFileError {
    /// The refusal sentence,
    /// which names the module searched and every file that declares that name.
    message: String,
}

/// What:
///  `impl RustModuleFileError` holds the module refusal's constructor and its two readers.
/// Why:
///  every missing or duplicated declaration reports one class name and sentence,
///  and fixtures compare both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RustModuleFileError { constructor(message: string) {} }
/// ```
impl RustModuleFileError {
    /// What:
    ///  Build the refusal from its sentence.
    /// Why:
    ///  Every missing or duplicate declaration reports one exact sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RustModuleFileError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
        };
    }

    /// What:
    ///  The TypeScript error class name.
    /// Why:
    ///  Captured rejections compare the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name === 'RustModuleFileError';
    /// ```
    pub fn name(&self) -> &'static str {
        return "RustModuleFileError";
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  A failing test prints this sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// What:
///  `impl fmt::Display for RustModuleFileError` prints the module refusal as its stored sentence alone.
/// Why:
///  the failing test prints this sentence and compares it with the captured one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
impl fmt::Display for RustModuleFileError {
    /// What:
    ///  Write the refusal sentence.
    /// Why:
    ///  Display and the captured message are one text.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
///  `impl std::error::Error for RustModuleFileError` makes the module refusal a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed class.
/// Why:
///  the module finder's `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RustModuleFileError extends Error {}
/// ```
impl std::error::Error for RustModuleFileError {}

/// What:
///  A failure before the module reader can pick a file.
/// Why:
///  The manifest read,
///  the shared scanner and the module name refusal are distinct TypeScript error classes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw Error | CargoMutantsToolingError | RustModuleFileError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RustModuleReadError {
    /// The manifest could not be read.
    ManifestRead {
        /// The manifest's path as the reader asked for it,
        /// quoted back in the sentence beside the reason.
        path: String,
        /// The operating system's own reason the manifest could not be read,
        /// kept verbatim so a reader sees what the kernel said.
        reason: String,
    },
    /// The shared scanner refused the manifest or a source file.
    Tooling(
        /// The shared module scanner's own refusal,
        /// passed on unchanged so its class name and sentence reach the caller.
        CargoMutantsToolingError,
    ),
    /// No single file declares the requested module name.
    ModuleFile(
        /// The refusal that counts the files declaring the name and names each one,
        /// kept typed so its class name reaches the caller.
        RustModuleFileError,
    ),
}

/// What:
///  `impl RustModuleReadError` answers the TypeScript class name and sentence of one module-read failure.
/// Why:
///  the three cases report three JavaScript class names,
///  and captured rejections compare the name as well as the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RustModuleReadError extends Error {}
/// ```
impl RustModuleReadError {
    /// What:
    ///  The TypeScript error class name.
    /// Why:
    ///  Captured rejections compare the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            RustModuleReadError::ManifestRead {
                ..
            } => "Error",
            RustModuleReadError::Tooling(error) => error.name(),
            RustModuleReadError::ModuleFile(error) => error.name(),
        };
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  Callers print the sentence and fixtures compare its normalized bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            RustModuleReadError::ManifestRead {
                path,
                reason,
            } => format!("{path}: {reason}"),
            RustModuleReadError::Tooling(error) => error.to_string(),
            RustModuleReadError::ModuleFile(error) => error.message().to_string(),
        };
    }
}

/// What:
///  `impl fmt::Display for RustModuleReadError` prints the failure as its sentence alone.
/// Why:
///  logs show the same sentence as the TypeScript error message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
impl fmt::Display for RustModuleReadError {
    /// What:
    ///  Write the refusal sentence.
    /// Why:
    ///  Logs show the same sentence as the TypeScript error message.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// What:
///  `impl std::error::Error for RustModuleReadError` makes the module-read failure a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed enum.
/// Why:
///  the finder's `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RustModuleReadError extends Error {}
/// ```
impl std::error::Error for RustModuleReadError {}

/// What:
///  `CrateModules` is the result of scanning one crate folder once:
///  its target roots and every module they declare.
///  Its sibling scanning again per lookup would rescan the crate for each module name.
/// Why:
///  a finder that is asked several module names of one crate keeps this record instead of rescanning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateModules = { roots: string[]; modules: DeclaredModule[] };
/// ```
#[derive(Debug, Clone)]
struct CrateModules {
    /// The target roots the scan read,
    /// the library's root followed by each test target's root.
    roots: Vec<String>,
    /// Every module every target declares,
    /// the roots themselves left out because they hold no name of their own.
    modules: Vec<DeclaredModule>,
}

/// What:
///  `crate_modules` reads one crate folder's manifest and scans every target's module tree.
/// Why:
///  a caller names a module by its last segment only,
///  so the reader needs the roots the scan searched and every module they declare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const manifest = readFileSync(join(crateDirectory, 'Cargo.toml'), 'utf8'); const targets = parseCargoTargets(manifest, crateDirectory); const scanned = roots.map((root) => scanTargetModules(root, referenceRoots));
/// ```
fn crate_modules(crate_directory: &str) -> Result<CrateModules, RustModuleReadError> {
    // The crate's manifest path and text.
    let manifest_path: PathBuf = join_paths(Path::new(crate_directory), &["Cargo.toml"]);
    let manifest: String = match std::fs::read_to_string(&manifest_path) {
        Ok(read) => read,
        Err(error) => {
            return Err(RustModuleReadError::ManifestRead {
                path: manifest_path.to_string_lossy().into_owned(),
                reason: error.to_string(),
            });
        }
    };
    // The targets the manifest declares.
    let targets = parse_cargo_targets(manifest.as_str(), crate_directory)
        .map_err(RustModuleReadError::Tooling)?;
    // The roots a module of the crate can stand in.
    let mut roots: Vec<String> = vec![targets.library_root];
    for target in targets.test_targets {
        roots.push(target.root);
    }
    // The reference roots the shared scanner follows.
    let mut reference_roots: StringSet = StringSet::new();
    let _ = reference_roots.insert("crate".to_string());
    let _ = reference_roots.insert("super".to_string());
    // Every module every root declares, the roots themselves left out.
    let mut modules: Vec<DeclaredModule> = Vec::new();
    for root in &roots {
        let scanned = scan_target_modules(root.as_str(), &reference_roots)
            .map_err(RustModuleReadError::Tooling)?;
        for entry in scanned.modules {
            if entry.path.is_empty() {
                continue;
            }
            modules.push(DeclaredModule {
                path: entry.path,
                file: entry.file,
            });
        }
    }
    return Ok(CrateModules {
        roots,
        modules,
    });
}

/// What:
///  `refusal_sentence` builds the sentence for a module name that no file or several files declare.
/// Why:
///  a reader must see the count and which roots were searched,
///  and for a duplicate which file and module path each candidate holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// found.length === 0 ? `no file ... declares a module named "${module}": searched ...` : `${places.length} files ... declare a module named "${module}": ...`;
/// ```
fn refusal_sentence(
    module: &str,
    crate_directory: &str,
    found: &[DeclaredModule],
    roots: &[String],
) -> String {
    // The roots as paths from the crate's folder, joined with comma and space.
    let searched: Vec<String> = roots
        .iter()
        .map(|root| return relative_posix(crate_directory, root.as_str()))
        .collect();
    let searched_text: String = searched.join(", ");
    if found.is_empty() {
        return format!(
            "no file the crate's declarations read declares a module named \"{module}\": searched the modules of {searched_text}, found 0 declaring that name; a module a move renamed or dropped leaves this reading with nothing to read"
        );
    }
    // One place per file, keeping first-seen order and the last module path for a file.
    let mut places: Vec<(String, String)> = Vec::new();
    for entry in found {
        let module_path: String = entry.path.join("::");
        match places
            .iter_mut()
            .find(|(file, _)| return *file == entry.file)
        {
            Some((_, held_path)) => *held_path = module_path,
            None => places.push((entry.file.clone(), module_path)),
        }
    }
    // Each place as a person reads it.
    let mut named: Vec<String> = Vec::new();
    for (file, module_path) in &places {
        named.push(format!(
            "{module_path} ({})",
            relative_posix(crate_directory, file.as_str())
        ));
    }
    return format!(
        "{} files the crate's declarations read declare a module named \"{module}\", so this reading names no one of them: {}; searched the modules of {searched_text}",
        places.len(),
        named.join(", "),
    );
}

/// What:
///  One crate's remembered module scans.
/// Why:
///  A caller asking several module names of one crate scans it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const modulesByCrate = new Map<string, Promise<CrateModules>>();
/// ```
#[derive(Debug, Default)]
pub struct RustModuleFileFinder {
    /// The scans already made,
    /// keyed by the crate folder text and kept across lookups so one crate is scanned once.
    remembered: HashMap<String, CrateModules>,
}

/// What:
///  `impl RustModuleFileFinder` answers the one file declaring a module name,
///  reusing a scan of the same crate folder.
/// Why:
///  a caller asking several names of one crate would otherwise walk its sources again for each name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RustModuleFileFinder { find({ crateDirectory, module }) { ... } }
/// ```
impl RustModuleFileFinder {
    /// What:
    ///  An empty finder with no crate scanned.
    /// Why:
    ///  Tests and callers choose one finder for the lookups they share.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Map();
    /// ```
    pub fn new() -> RustModuleFileFinder {
        return RustModuleFileFinder {
            remembered: HashMap::new(),
        };
    }

    /// What:
    ///  Find the one file that declares a module of a name.
    /// Why:
    ///  Miss and duplicate declarations are refused with one sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rustSourceFileOfModule({ crateDirectory, module });
    /// ```
    pub fn find(
        &mut self,
        crate_directory: &Path,
        module: &str,
    ) -> Result<DeclaredModule, RustModuleReadError> {
        // The crate folder as the cache keys it.
        let key: String = crate_directory.to_string_lossy().into_owned();
        if !self.remembered.contains_key(&key) {
            let scanned: CrateModules = crate_modules(key.as_str())?;
            let _ = self.remembered.insert(key.clone(), scanned);
        }
        let tree: CrateModules = match self.remembered.get(&key) {
            Some(found) => found.clone(),
            None => {
                return Err(RustModuleReadError::ManifestRead {
                    path: key,
                    reason: "the crate was not scanned".to_string(),
                });
            }
        };
        // Every module whose own last name is the requested one.
        let found: Vec<DeclaredModule> = tree
            .modules
            .iter()
            .filter(|entry| {
                return entry.path.last().map(|name| return name.as_str()) == Some(module);
            })
            .cloned()
            .collect();
        // The distinct files that declare the name.
        let mut files: Vec<String> = Vec::new();
        for entry in &found {
            if !files.iter().any(|file| return *file == entry.file) {
                files.push(entry.file.clone());
            }
        }
        if found.is_empty() || files.len() != 1 {
            return Err(RustModuleReadError::ModuleFile(RustModuleFileError::new(
                refusal_sentence(module, key.as_str(), &found, &tree.roots),
            )));
        }
        let one: DeclaredModule = match found.first() {
            Some(entry) => entry.clone(),
            None => {
                return Err(RustModuleReadError::ModuleFile(RustModuleFileError::new(
                    refusal_sentence(module, key.as_str(), &found, &tree.roots),
                )));
            }
        };
        return Ok(one);
    }
}

/// What:
///  Find the one file that declares a module name in one fresh scan.
/// Why:
///  A one-shot caller needs no cache,
///  and every refusal matches the shared reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rustSourceFileOfModule({ crateDirectory, module });
/// ```
pub fn rust_source_file_of_module(
    crate_directory: &Path,
    module: &str,
) -> Result<DeclaredModule, RustModuleReadError> {
    let mut finder: RustModuleFileFinder = RustModuleFileFinder::new();
    return finder.find(crate_directory, module);
}
