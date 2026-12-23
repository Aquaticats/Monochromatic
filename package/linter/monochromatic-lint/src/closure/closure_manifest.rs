//! What:
//!  The per-package prerequisite manifest of the closure check.
//! Why:
//!  A package may need machine facts before `cargo check` can compile it (a system library,
//! a tool,
//! prepared artifacts).
//!  The manifest names them from a fixed list of kinds that this program implements;
//!  it never holds a command,
//! so repository JSONC still cannot choose an executable to run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Prerequisite = { kind: 'pkg-config'; modules: string[] } | { kind: 'executables'; names: string[] }
//!   | { kind: 'qmake' } | { kind: 'ide-runtime-artifacts' } | { kind: 'libghostty-offline-inputs' }
//!   | { kind: 'android-ndk' } | { kind: 'rust-target'; target: string };
//! function readPrerequisites(directory: Path): Prerequisite[]; // throws string
//! ```

/// Import the shared data validation and string readers of the configuration.
use crate::config_data::{
    key_text,
    strings,
    text,
    validate_data,
};
/// Import the lockfile name whose Rust toolchain row names the targets this repository installs.
use crate::config_pin::LOCK_NAME;
/// Import the exact JSONC parser and value model.
use monochromatic_jsonc_edit::{
    JsoncKind,
    JsoncValue,
    parse_jsonc,
};
/// Import the path types that locate the manifest beside a package's `Cargo.toml`.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The file name of the manifest,
///  looked up in the directory of the package's `Cargo.toml`.
/// Why:
///  A package without the file has no prerequisites beyond the generic ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PREREQUISITES_FILE = 'monochromatic-lint.prerequisites.jsonc';
/// ```
pub const PREREQUISITES_FILE: &str = "monochromatic-lint.prerequisites.jsonc";

/// What:
///  The kinds a manifest may name.
/// Why:
///  An unknown key is an error that names this list,
///  so a misspelling cannot silently drop a prerequisite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KINDS = ['pkg-config', 'executables', 'qmake', 'ide-runtime-artifacts', 'libghostty-offline-inputs', 'android-ndk', 'rust-target'] as const;
/// ```
pub const KINDS: &[&str] = &[
    "pkg-config",
    "executables",
    "qmake",
    "ide-runtime-artifacts",
    "libghostty-offline-inputs",
    "android-ndk",
    "rust-target",
];

/// What:
///  One prerequisite of a package.
/// Why:
///  Each variant is a check or a preparation that this program implements;
///  the manifest only selects among them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Prerequisite = { kind: string; names?: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Prerequisite {
    /// Every named `pkg-config` module is installed.
    PkgConfig(
        /// The module names,
        ///  each a plain name.
        Vec<String>,
    ),
    /// Every named program is on `PATH`.
    Executables(
        /// The program names,
        ///  each a plain name.
        Vec<String>,
    ),
    /// A Qt 6 `qmake` is available and `QMAKE` points at it.
    Qmake,
    /// The IDE's runtime and licenses artifacts are prepared,
    ///  and the build directory links to them.
    IdeRuntimeArtifacts,
    /// The Ghostty source tree and the Zig packages that `libghostty-vt-sys` builds from are fetched,
    ///  and the build reads them from there instead of downloading.
    LibghosttyOfflineInputs,
    /// The Android NDK is installed and the cross-compilation variables are set.
    AndroidNdk,
    /// The named Rust target's standard library and C compiler are installed,
    ///  and the check compiles for that target.
    RustTarget(
        /// One target triple that the nearest `chromapm.lock.json` lists in `rustTargets`.
        String,
    ),
}

/// What:
///  True for a module or program name that cannot be read as an option or a path.
/// Why:
///  The names reach the argument vector of `pkg-config` and a `PATH` search,
///  so a leading dash,
/// a separator or a space is refused instead of escaped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validName(name: string): boolean { return /^[A-Za-z0-9][A-Za-z0-9._+-]{0,127}$/.test(name); }
/// ```
fn valid_name(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    if !first.is_ascii_alphanumeric() || name.len() > 128 {
        return false;
    }
    for character in characters {
        if !character.is_ascii_alphanumeric() && !matches!(character, '.' | '_' | '+' | '-') {
            return false;
        }
    }
    return true;
}

/// What:
///  Read a non-empty list of valid names for one kind.
/// Why:
///  An empty list would name no prerequisite,
///  which is almost certainly a mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function names(kind: string, value: JsoncValue): string[]; // throws string
/// ```
fn names(
    kind: &str,
    value: &JsoncValue,
) -> Result<Vec<String>, String> {
    let list: Vec<String> = match strings(value, kind) {
        Ok(found) => found,
        Err(error) => return Err(format!("{kind}: {error}")),
    };
    if list.is_empty() {
        return Err(format!(
            "{kind} names no entry; remove the key or list a name."
        ));
    }
    for name in &list {
        if !valid_name(name) {
            return Err(format!(
                "{kind} entry {name:?} is not a plain name (letters, digits, dot, underscore, plus and dash; no separator or leading dash)."
            ));
        }
    }
    return Ok(list);
}

/// What:
///  Read one plain target name for a kind that takes a single string.
/// Why:
///  A target triple reaches the argument vector of `rustc` and `cargo`,
///  so a list,
///  a number or a name with a separator is refused instead of escaped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function singleName(kind: string, value: JsoncValue): string; // throws string
/// ```
fn single_name(
    kind: &str,
    value: &JsoncValue,
) -> Result<String, String> {
    // What: decode the JSON string, or return the type error prefixed with the kind.
    // Why: a target kind takes exactly one name and cannot coerce another JSON kind into text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = text(value, kind);
    // ```
    let name: String = match text(value, kind) {
        Ok(found) => found,
        Err(error) => return Err(format!("{kind}: {error}")),
    };
    // What: refuse a name that is not a plain name.
    // Why: the value reaches rustc's and cargo's argument vector, and existing kinds apply the same rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!validName(name)) throw new Error('...');
    // ```
    if !valid_name(name.as_str()) {
        return Err(format!(
            "{kind} entry {name:?} is not a plain name (letters, digits, dot, underscore, plus and dash; no separator or leading dash)."
        ));
    }
    // What: the validated target name as owned text.
    // Why: the caller stores it in the parsed prerequisite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return name;
    // ```
    return Ok(name);
}

/// What:
///  Accept only the literal `true` for a kind that takes no argument.
/// Why:
///  `false` or a list would read as a setting this kind does not have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onlyTrue(kind: string, value: JsoncValue): void; // throws string
/// ```
fn only_true(
    kind: &str,
    value: &JsoncValue,
) -> Result<(), String> {
    if let JsoncKind::Boolean {
        value: true,
    } = value.kind
    {
        return Ok(());
    }
    return Err(format!("{kind} takes the value true."));
}

/// What:
///  Parse the text of a manifest.
/// Why:
///  The text is data only:
///  an object whose keys are kinds from the fixed list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePrerequisites(source: string): Prerequisite[]; // throws string
/// ```
pub fn parse_prerequisites(source: &str) -> Result<Vec<Prerequisite>, String> {
    let root: JsoncValue = match parse_jsonc(source) {
        Ok(value) => value,
        Err(error) => return Err(format!("it is not valid JSONC: {error:?}")),
    };
    if let Err(error) = validate_data(&root) {
        return Err(format!("{error}"));
    }
    let Some(entries) = root.entries() else {
        return Err(String::from(
            "it must be an object whose keys name prerequisites.",
        ));
    };
    let mut found: Vec<Prerequisite> = Vec::<Prerequisite>::new();
    for entry in entries {
        let key: String = match key_text(&entry.key.name) {
            Ok(text) => text,
            Err(error) => return Err(format!("{error}")),
        };
        match key.as_str() {
            "pkg-config" => found.push(Prerequisite::PkgConfig(names(&key, &entry.value)?)),
            "executables" => found.push(Prerequisite::Executables(names(&key, &entry.value)?)),
            "qmake" => {
                only_true(&key, &entry.value)?;
                found.push(Prerequisite::Qmake);
            }
            "ide-runtime-artifacts" => {
                only_true(&key, &entry.value)?;
                found.push(Prerequisite::IdeRuntimeArtifacts);
            }
            "libghostty-offline-inputs" => {
                only_true(&key, &entry.value)?;
                found.push(Prerequisite::LibghosttyOfflineInputs);
            }
            "android-ndk" => {
                only_true(&key, &entry.value)?;
                found.push(Prerequisite::AndroidNdk);
            }
            "rust-target" => found.push(Prerequisite::RustTarget(single_name(&key, &entry.value)?)),
            _ => {
                return Err(format!(
                    "{key:?} is not a prerequisite this linter implements; the kinds are {}.",
                    KINDS.join(", ")
                ));
            }
        }
    }
    return Ok(found);
}

/// What:
///  Read the Rust target triples the nearest lockfile installs.
/// Why:
///  A package may only name a target that the repository toolchain installation provides,
///  so a typo or a target the lock does not ask for is refused while reading the manifest
///  instead of silently skipping every package that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowedRustTargets(directory: Path): [Path, string[]]; // throws string
/// ```
fn allowed_rust_targets(directory: &Path) -> Result<(PathBuf, Vec<String>), String> {
    // What: walk the package directory and its ancestors for the first chromapm lockfile.
    // Why: the nearest lockfile governs the repository the package belongs to,
    // and a lockfile that omits the row stops the search instead of borrowing a farther one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const ancestor of directory.ancestors()) { ... }
    // ```
    for ancestor in directory.ancestors() {
        let path: PathBuf = ancestor.join(LOCK_NAME);
        // What: read the lockfile as text, or continue when no lockfile sits at this ancestor.
        // Why: an absent lockfile is normal for every ancestor until the repository root.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let source: string;
        // try { source = readFileSync(path, 'utf8'); } catch (e) { if (e.code === 'ENOENT') continue; throw e; }
        // ```
        let source: String = match std::fs::read_to_string(&path) {
            Ok(found) => found,
            Err(error) => {
                if error.kind() == std::io::ErrorKind::NotFound {
                    continue;
                }
                return Err(format!("{} cannot be read: {error}.", path.display()));
            }
        };
        // What: parse the lockfile's JSON text.
        // Why: the target list is one row of the lock's tool table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lock = JSON.parse(source);
        // ```
        let lock: serde_json::Value = match serde_json::from_str(source.as_str()) {
            Ok(value) => value,
            Err(error) => return Err(format!("{} is not valid JSON: {error}.", path.display())),
        };
        // What: read the array under the rust row's rustTargets option.
        // Why: the repository installer and this check must name the same targets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const targets = lock.tools?.rust?.options?.rustTargets;
        // ```
        let Some(elements) = lock
            .pointer("/tools/rust/options/rustTargets")
            .and_then(serde_json::Value::as_array)
        else {
            return Err(format!(
                "{} has no tools.rust.options.rustTargets list.",
                path.display()
            ));
        };
        // What: decode each target name, refusing any non-string entry.
        // Why: the list is data only and every entry is compared against the manifest's text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const targets: string[] =;
        // ```
        let mut targets: Vec<String> = Vec::<String>::new();
        for element in elements {
            let Some(name) = element.as_str() else {
                return Err(format!(
                    "{} has a non-string entry under tools.rust.options.rustTargets.",
                    path.display()
                ));
            };
            targets.push(String::from(name));
        }
        // What: the first lockfile's path and its target list.
        // Why: the caller reports both the allowed list and where it was read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [path, targets];
        // ```
        return Ok((path, targets));
    }
    // What: no lockfile was found above the package directory.
    // Why: without the repository lockfile there is no installed Rust target to compare against.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`no ${LOCK_NAME} was found at or above ${directory}`);
    // ```
    return Err(format!(
        "no {LOCK_NAME} was found at or above {} to name the Rust targets this repository installs.",
        directory.display()
    ));
}

/// What:
///  Refuse a manifest whose Rust target the nearest lockfile does not list.
/// Why:
///  The target must be one the repository toolchain installation provides,
///  and checking that while reading the manifest names the file and the allowed list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateRustTargets(prerequisites: Prerequisite[], directory: Path): void; // throws string
/// ```
fn validate_rust_targets(
    prerequisites: &[Prerequisite],
    directory: &Path,
) -> Result<(), String> {
    // What: the lockfile answer, read only when a manifest names a Rust target.
    // Why: manifests with other kinds must keep working outside a repository with a lockfile.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let allowed: [Path, string[]] | undefined;
    // ```
    let mut allowed: Option<(PathBuf, Vec<String>)> = None;
    for prerequisite in prerequisites {
        // What: select only the Rust target entries of the manifest.
        // Why: other kinds are validated by their own parsers and probe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (prerequisite.kind !== 'rust-target') continue;
        // ```
        let Prerequisite::RustTarget(target) = prerequisite else {
            continue;
        };
        // What: read the lockfile answer once for the first target entry.
        // Why: a manifest normally names one target and the ancestor search need not repeat.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (allowed === undefined) allowed = allowedRustTargets(directory);
        // ```
        if allowed.is_none() {
            allowed = Some(allowed_rust_targets(directory)?);
        }
        // What: look for the named target in the lockfile's list without a closure.
        // Why: the linter's own closure lint forbids an avoidable closure in this package.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [lock, targets] = allowed;
        // let found = false;
        // for (const name of targets) if (name === target) found = true;
        // ```
        let Some((lock, targets)) = &allowed else {
            return Err(String::from(
                "the Rust target list of the lockfile could not be read.",
            ));
        };
        let mut found: bool = false;
        for name in targets {
            if name == target {
                found = true;
            }
        }
        // What: refuse a target the lockfile does not list.
        // Why: a misspelled or unrequested target would otherwise look like a missing machine prerequisite.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!found) throw new Error(`rust-target entry ${target} is not listed by ${lock}: ...`);
        // ```
        if !found {
            return Err(format!(
                "rust-target entry {target:?} is not one of the Rust targets {} lists under tools.rust.options.rustTargets ({}).",
                lock.display(),
                targets.join(", ")
            ));
        }
    }
    // What: every Rust target entry is one the lockfile installs.
    // Why: the caller may proceed to the machine probe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  Read the manifest of a package directory,
///  or no prerequisites when the file is absent.
/// Why:
///  A manifest that exists but cannot be read or understood must stop the package,
///  not be treated as empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPrerequisites(directory: Path): Prerequisite[]; // throws string
/// ```
pub fn read_prerequisites(directory: &Path) -> Result<Vec<Prerequisite>, String> {
    let path = directory.join(PREREQUISITES_FILE);
    let source: String = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(Vec::<Prerequisite>::new());
            }
            return Err(format!("{PREREQUISITES_FILE} cannot be read: {error}."));
        }
    };
    let found: Vec<Prerequisite> = match parse_prerequisites(source.as_str()) {
        Ok(found) => found,
        Err(reason) => return Err(format!("{PREREQUISITES_FILE}: {reason}")),
    };
    // What: enforce that every named Rust target is one the repository lock installs.
    // Why: the manifest's target reaches the compiler command, and a wrong name is a manifest error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // validateRustTargets(found, directory);
    // ```
    match validate_rust_targets(found.as_slice(), directory) {
        Ok(()) => return Ok(found),
        Err(reason) => return Err(format!("{PREREQUISITES_FILE}: {reason}")),
    }
}

/// Manifest grammar controls stay outside release artifacts.
#[cfg(test)]
#[path = "closure_manifest_tests.rs"]
mod tests;
