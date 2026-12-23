//! What:
//! Finds the rustup home folder and reads rustup's `settings.toml`.
//! Why:
//! Starship selects the toolchain rustup would choose from `RUSTUP_TOOLCHAIN`,
//! the settings file's overrides and default,
//! and the host triple the settings file names;
//! this mirrors `rustup_home_with_cwd`,
//! `RustupSettings::load` and `RustupSettings::lookup_override`
//! in Starship 1.28.0 `src/modules/rust.rs:245-253`,
//! `:589-619` and `:753-788`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RustupSettings = {
//!   defaultHostTriple?: string;
//!   defaultToolchain?: string;
//!   overrides: Map<string, string>;
//!   version?: string;
//! };
//! function rustupHome(workingFolder: string, machine: MachineThePromptRunsOn): string | undefined;
//! function loadRustupSettings(workingFolder: string, machine: MachineThePromptRunsOn): RustupSettings | undefined;
//! ```

/// Import the sorted map.
/// What:
/// `BTreeMap` is the standard map that keeps its keys sorted and owns them;
/// its sibling `HashMap` finds a key faster but forgets the order.
/// Why:
/// The overrides table maps a folder to a toolchain name,
/// and a sorted map gives each test the same comparison order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const overrides = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the bounded file reader.
/// What:
/// `read_small_file` opens a regular file without blocking and reads it within a size bound.
/// Why:
/// `settings.toml` is read from disk when the prompt renders,
/// and Starship reads it through its bounded `read_file`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The helper below is the same bounded read as Node's readFileSync with a size check.
/// ```
use crate::reading_the_tool_versions_of_rust_python_and_java::reading_a_small_file::read_small_file;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a path lent to a function;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The working folder and override keys are borrowed for comparison,
/// while the resolved rustup home is returned owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the promise of a type that it can be read.
/// What:
/// `serde` is the most used library for turning data into Rust types;
/// `#[derive(Deserialize)]` writes the reading code while the program is built.
/// Why:
/// Starship parses `settings.toml` into a struct with the same fields,
/// and the TOML library uses that promise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A parser like `toml` in JS fills a plain object without a decorator.
/// ```
use serde::Deserialize;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot with `RUSTUP_HOME` and `HOME`.
/// Why:
/// The rustup home is resolved from those two variables and never from this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// The variable that names the rustup home folder.
const RUSTUP_HOME_VARIABLE_NAME: &str = "RUSTUP_HOME";

/// The variable that names the user's home folder.
const HOME_VARIABLE_NAME: &str = "HOME";

/// The folder under the user's home that holds rustup's data.
const RUSTUP_HOME_FOLDER_NAME: &str = ".rustup";

/// The file inside the rustup home that holds its settings.
const SETTINGS_FILE_NAME: &str = "settings.toml";

/// The settings file version Starship reads.
/// Rustup writes `"12"` in `settings.toml`;
/// any other version is ignored.
const SUPPORTED_SETTINGS_VERSION: &str = "12";

/// What:
/// Rustup's settings read from `settings.toml`.
/// Why:
/// The selected toolchain,
/// its host triple and folder overrides come from this one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RustupSettings = {
///   defaultHostTriple?: string;
///   defaultToolchain?: string;
///   overrides: Map<string, string>;
///   version?: string;
/// };
/// ```
#[derive(Debug, Default, Deserialize)]
pub(crate) struct RustupSettings {
    /// What:
    /// The host triple rustup uses to complete a short toolchain name.
    /// Why:
    /// A short channel like `stable` is installed under `<toolchain>-<host triple>`.
    default_host_triple: Option<String>,
    /// What:
    /// The toolchain rustup uses when no override or toolchain file names one.
    /// Why:
    /// It is the fourth source Starship consults for the selected toolchain.
    default_toolchain: Option<String>,
    /// What:
    /// Folder-to-toolchain overrides from the `[overrides]` table.
    /// Why:
    /// The longest folder prefix of the working folder chooses the toolchain.
    overrides: BTreeMap<PathBuf, String>,
    /// What:
    /// The settings format version rustup wrote.
    /// Why:
    /// Starship accepts the file only when this is `"12"`.
    version: Option<String>,
}

/// What:
///  The methods that read one rustup settings file for the prompt.
/// Why:
///  The toolchain and override fields are read from the parsed struct,
///  and only `load` touches the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RustupSettings { static load(workingFolder: string, machine: MachineThePromptRunsOn): RustupSettings | undefined }
/// ```
impl RustupSettings {
    /// What:
    /// Reads and checks the rustup settings for one working folder.
    /// Why:
    /// Every other function reads the parsed fields instead of the file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function load(workingFolder: string, machine: MachineThePromptRunsOn): RustupSettings | undefined {
    ///   const home = rustupHome(workingFolder, machine);
    ///   if (home === undefined) return undefined;
    ///   try { return fromTomlString(readFileSync(join(home, 'settings.toml'), 'utf8')); }
    ///   catch { return undefined; }
    /// }
    /// ```
    pub(crate) fn load(
        working_folder: &Path,
        machine: &MachineThePromptRunsOn,
    ) -> Option<RustupSettings> {
        // What:
        // `rustup_home` answers the folder holding rustup's data, or `None` when no home is known.
        // `?` returns `None` from this function when the home is unknown.
        // Why:
        // Without a rustup home there is no settings file to read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const home = rustupHome(workingFolder, machine);
        // if (home === undefined) return undefined;
        // ```
        let rustup_home_folder: PathBuf = rustup_home(working_folder, machine)?;
        // What:
        // `.join(SETTINGS_FILE_NAME)` builds the settings path;
        // `read_small_file` returns the bounded UTF-8 text or no text, and `?` passes `None` on failure.
        // Why:
        // A missing, unreadable or non-UTF-8 settings file is ignored as Starship's read_file does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = tryReadFile(join(home, 'settings.toml'));
        // if (text === undefined) return undefined;
        // ```
        let settings_text: String = read_small_file(&rustup_home_folder.join(SETTINGS_FILE_NAME))?;
        // What:
        // `from_toml_str` parses the text and checks the version.
        // Why:
        // All checks live in one function that tests can call with text as well.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return fromTomlString(text);
        // ```
        return RustupSettings::from_toml_str(&settings_text);
    }

    /// What:
    /// Parses the settings text and keeps it only when its version is `"12"`.
    /// Why:
    /// A settings file of another format could assign fields different meanings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromTomlString(text: string): RustupSettings | undefined {
    ///   let settings: RustupSettings;
    ///   try { settings = parseToml(text); } catch { return undefined; }
    ///   return settings.version === '12' ? settings : undefined;
    /// }
    /// ```
    pub(crate) fn from_toml_str(toml_text: &str) -> Option<RustupSettings> {
        // What:
        // `toml::from_str::<RustupSettings>` parses the text into the struct,
        // returning `Ok(settings)` or an error;
        // `.ok()?` drops the error and leaves `None` for malformed text or a wrong field type.
        // Why:
        // Starship reads the same fields from the TOML library and ignores a file that does not parse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let settings;
        // try { settings = parseToml(text); } catch { return undefined; }
        // ```
        let settings: RustupSettings = toml::from_str(toml_text).ok()?;
        // What:
        // `.as_deref()` lends the optional version text as `Option<&str>`;
        // `== Some(SUPPORTED_SETTINGS_VERSION)` checks it is exactly `"12"`.
        // Why:
        // Starship ignores every other settings version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (settings.version !== '12') return undefined;
        // ```
        if settings.version.as_deref() != Some(SUPPORTED_SETTINGS_VERSION) {
            return None;
        }
        // What:
        // `Some(settings)` wraps the parsed struct as the present answer.
        // Why:
        // The caller now has the checked settings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return settings;
        // ```
        return Some(settings);
    }

    /// What:
    /// Lends the host triple the settings file names,
    /// if any.
    /// Why:
    /// The caller falls back to guessing this machine's triple when the file names none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function defaultHostTriple(): string | undefined {
    ///   return this.defaultHostTriple;
    /// }
    /// ```
    pub(crate) fn default_host_triple(&self) -> Option<&str> {
        // What:
        // `.as_deref()` turns `Option<String>` into `Option<&str>` without copying.
        // Why:
        // The caller reads the text without taking ownership.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.defaultHostTriple;
        // ```
        return self.default_host_triple.as_deref();
    }

    /// What:
    /// Lends the default toolchain the settings file names,
    /// if any.
    /// Why:
    /// The caller consults it after overrides and toolchain files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function defaultToolchain(): string | undefined {
    ///   return this.defaultToolchain;
    /// }
    /// ```
    pub(crate) fn default_toolchain(&self) -> Option<&str> {
        // `.as_deref()` lends the text without copying.
        return self.default_toolchain.as_deref();
    }

    /// What:
    /// Finds the longest override folder that is a prefix of the working folder.
    /// Why:
    /// Rustup applies the most specific folder override,
    /// matching Starship's `lookup_override` on the parsed override table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function lookupOverride(cwd: string): string | undefined {
    ///   let best: { folder: string; toolchain: string } | undefined;
    ///   for (const [folder, toolchain] of this.overrides) {
    ///     if (!pathStartsWith(cwd, folder)) continue;
    ///     if (best === undefined || components(folder).length > components(best.folder).length) {
    ///       best = { folder, toolchain };
    ///     }
    ///   }
    ///   return best?.toolchain;
    /// }
    /// ```
    pub(crate) fn lookup_override(
        &self,
        working_folder: &Path,
    ) -> Option<String> {
        // What:
        // `.iter()` walks each borrowed folder-and-toolchain pair;
        // `.filter` keeps only folders that are prefixes of the working folder.
        // `working_folder.starts_with(folder)` compares whole path components, not text prefixes.
        // Why:
        // An override applies to its folder and every folder below it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let matching = [...this.overrides].filter(([folder]) => pathStartsWith(cwd, folder));
        // ```
        let matching_overrides = self
            .overrides
            .iter()
            .filter(|(override_folder, _)| return working_folder.starts_with(override_folder));
        // What:
        // `.max_by_key` chooses the entry with the most path components,
        // because a deeper folder is the more specific override.
        // Why:
        // Starship compares the component count to choose the longest folder prefix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const best = matching.reduce((a, b) =>
        //   components(b.folder).length > components(a.folder).length ? b : a,
        // );
        // ```
        let longest_override = matching_overrides
            .max_by_key(|(override_folder, _)| return override_folder.components().count());
        // What:
        // `match` takes the toolchain name from the longest override and copies it with `.clone()`,
        // or answers `None` when no folder matched.
        // Why:
        // The caller's selected toolchain is an owned text,
        // while the map's value is borrowed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return best === undefined ? undefined : best.toolchain;
        // ```
        return longest_override.map(|(_, toolchain)| return toolchain.clone());
    }
}

/// What:
/// Resolves the rustup home folder from the environment snapshot and working folder.
/// Why:
/// `home::rustup_home_with_cwd` reads a nonempty `RUSTUP_HOME`,
/// resolves a relative one against the working folder,
/// and otherwise joins `.rustup` to `HOME`
/// (Starship 1.28.0 `src/modules/rust.rs:245-253`,
/// `home-0.5.12/src/env.rs:100-115`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustupHome(workingFolder: string, machine: MachineThePromptRunsOn): string | undefined {
///   const rustupHome = machine.variable('RUSTUP_HOME');
///   if (rustupHome !== undefined && rustupHome !== '') {
///     return path.isAbsolute(rustupHome) ? rustupHome : join(workingFolder, rustupHome);
///   }
///   const home = machine.variable('HOME');
///   if (home === undefined) return undefined;
///   return join(workingFolder, home, '.rustup');
/// }
/// ```
pub(crate) fn rustup_home(
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
) -> Option<PathBuf> {
    // What:
    // `machine.variable(RUSTUP_HOME_VARIABLE_NAME)` lends the variable's operating-system text,
    // and `filter(|value| !value.is_empty())` keeps it only when it is not empty.
    // Why:
    // An empty `RUSTUP_HOME` counts as unset, as the home crate's `.filter(|h| !h.is_empty())` does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rustup = machine.variable('RUSTUP_HOME');
    // if (rustup !== undefined && rustup !== '') {
    // ```
    let configured_home = machine
        .variable(RUSTUP_HOME_VARIABLE_NAME)
        .filter(|value| return !value.is_empty());
    // What:
    // `if let Some(value)` handles the configured path branch.
    // Why:
    // `RUSTUP_HOME` outranks the user's home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (configuredHome !== undefined) { ... }
    // ```
    if let Some(value) = configured_home {
        // What:
        // `PathBuf::from(value)` makes an owned path from the variable's bytes.
        // Why:
        // The path is checked and possibly joined below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const home = PathBuf.from(rustupValue);
        // ```
        let home: PathBuf = PathBuf::from(value);
        // What:
        // `home.is_absolute()` tells whether the working folder must be joined;
        // the `return` gives the absolute path or the joined relative one.
        // Why:
        // `rustup_home_with_cwd` resolves a relative `RUSTUP_HOME` against the working folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return isAbsolute(home) ? home : join(workingFolder, home);
        // ```
        if home.is_absolute() {
            return Some(home);
        }
        return Some(working_folder.join(home));
    }
    // What:
    // `machine.variable(HOME_VARIABLE_NAME)` lends `HOME` when the snapshot sets it.
    // `let Some(home_value) = ... else { return None; }` ends with no home when it is absent.
    // Why:
    // Without `HOME` this snapshot names no user home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const homeValue = machine.variable('HOME');
    // if (homeValue === undefined) return undefined;
    // ```
    let home_value = machine.variable(HOME_VARIABLE_NAME)?;
    // What:
    // `PathBuf::from(home_value)` owns the env text;
    // `if home_path.is_absolute()` joins `.rustup` directly and otherwise joins it below
    // the working folder, since the prompt program runs with the working folder as its cwd.
    // Why:
    // Starship's home folder applies `$HOME/.rustup`, and a relative `HOME` is relative to cwd.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const homePath = PathBuf.from(homeValue);
    // const base = isAbsolute(homePath) ? homePath : join(workingFolder, homePath);
    // return join(base, '.rustup');
    // ```
    let home_path: PathBuf = PathBuf::from(home_value);
    // `base_folder` is the absolute home folder this prompt uses.
    let base_folder: PathBuf = if home_path.is_absolute() {
        home_path
    } else {
        working_folder.join(home_path)
    };
    // What:
    // `.join(RUSTUP_HOME_FOLDER_NAME)` adds `.rustup` and `Some(...)` wraps the owned path.
    // Why:
    // The caller receives the rustup data folder under the user's home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(base, '.rustup');
    // ```
    return Some(base_folder.join(RUSTUP_HOME_FOLDER_NAME));
}
