//! What:
//! Reads the Git configuration files in Git's order and refuses the settings only Git can apply.
//! Why:
//! `git_refs.rs` holds the layout,
//! `HEAD` and references;
//! the configuration reading was split out to keep each file under the line limit.
//! The order is the system file,
//! the XDG or home file,
//! `~/.gitconfig`,
//! the repository's own `config`,
//! and then the working tree's `config.worktree` when that file turns `extensions.worktreeConfig` on.
//! Both of those are `git-config(1)`'s FILES and EXTENSIONS sections.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // git-settings.ts
//! export function readConfig(layout: GitLayout, env: NativeEnvironment): ParsedConfig  // throws: ask Git
//! ```

/// Error text built only on failure,
/// from a `format_args!` value.
use crate::lazy_error_text::ExplainedError;
/// Imports the path types.
use std::cell::Cell;
// What:     `use path::Name;` imports names from another module or crate so they can be used unqualified in this file. `::` separates the path segments; `{A, B}` imports several names at once.
// Why:      The code below names these items directly instead of spelling their full paths each time.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Name } from './module.ts';
// ```
// What:     `PathBuf` is an owned file path and `&Path` the borrowed view of one (the same pair as `String` and `&str`).
// Why:      Joined or stored paths are owned; paths passed in are borrowed.
//
// In TS you'd write (pseudocode):
// ```ts
// // TS has one type for this: string
// ```
/// Imports `std::path::{Path, PathBuf}` for this file.
use std::path::{
    Path,
    PathBuf,
};
// Imports `crate::git_base::system_config_of_git`.
/// Imports `crate::git_base::system_config_of_git` for this file.
use crate::git_base::system_config_of_git;

/// Imports the configuration types and the lexer entry point.
use crate::git_config::{
    ConfigEntry,
    ParsedConfig,
    parse_bool,
    parse_config,
};
/// Imports the layout and environment types and the file readers.
use crate::git_refs::{
    GitLayout,
    NativeEnvironment,
    read_optional,
};
/// Imports the refspec check.
use crate::git_refspec::check_refspec;

/// What:
/// `fn is_extension(entry: &&ConfigEntry) -> bool` says whether a variable is a repository extension (`extensions.*`).
/// Why:
/// It names the test that finds a setting only Git applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isExtension = (entry: ConfigEntry): boolean => entry.name.startsWith('extensions.');
/// ```
pub(crate) fn is_extension(entry: &&ConfigEntry) -> bool {
    return entry.name.starts_with("extensions.");
}

/// The `remote.<name>.<key>` keys whose value is a plain string.
const REMOTE_STRING_KEYS: [&str; 9] = [
    "url",
    "pushurl",
    "tagopt",
    "proxy",
    "proxyauthmethod",
    "vcs",
    "receivepack",
    "uploadpack",
    "partialclonefilter",
];

/// The `remote.<name>.<key>` keys whose value is a Git boolean.
const REMOTE_BOOLEAN_KEYS: [&str; 6] = [
    "mirror",
    "skipdefaultupdate",
    "skipfetchall",
    "prune",
    "prunetags",
    "promisor",
];

/// The `branch.<name>.<key>` keys whose value is a plain string.
const BRANCH_STRING_KEYS: [&str; 5] = [
    "remote",
    "merge",
    "pushremote",
    "description",
    "mergeoptions",
];

/// The words `branch.<name>.rebase` takes besides a boolean.
const REBASE_WORDS: [&str; 3] = ["merges", "interactive", "i"];

/// What:
/// `fn rejected_entry(name: &str, why: &str, origin: Option<&Path>) -> String` words the refusal of one configuration entry:
/// the file it was read from,
/// the entry's name,
/// the reason,
/// and that Git rejects it or this reader cannot judge it.
/// Why:
/// A function replaces the closure that captured the entry,
/// and the file is the first thing a person needs to know when a run of this tool declines.
fn rejected_entry(
    name: &str,
    why: &str,
    origin: Option<&Path>,
) -> String {
    // What: `origin.map(...)` turns the optional file into the optional clause that names it, and `unwrap_or` takes that clause or gives the one for a text read without a file.
    // Why: every refusal names where the setting was read, whether or not a file stood behind it.
    let where_from: String = origin
        .map(|file| {
            return format!("the configuration file {} ", file.display());
        })
        .unwrap_or_else(|| {
            return "a configuration text with no file behind it ".to_string();
        });
    return format!(
        "{where_from}sets {name}, which is {why}, and Git rejects it or this reader cannot judge it"
    );
}

/// What:
/// `pub(crate) fn check_remote_and_branch_settings(config: &ParsedConfig) -> Result<(), String>` checks every `remote.*` and
/// `branch.*` variable in the configuration,
/// against the classes Git loads them as.
/// Why:
/// Review finding (4a 3):
/// Git loads all remote and branch configuration when it resolves an upstream,
/// so a refspec that is
/// invalid,
/// a boolean that is not one or a required string written without a value anywhere makes Git fail where a narrower check
/// would not.
/// A key this reader has no class for is Git's to judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkRemoteAndBranchSettings(config: ParsedConfig): void  // throws: ask Git
/// ```
pub(crate) fn check_remote_and_branch_settings(config: &ParsedConfig) -> Result<(), String> {
    for entry in &config.entries {
        // `Some`: the present or the absent value of an `Option`.
        // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
        // Borrow `&str`: lends the value without copying or giving it away.
        // What:     `String` is an owned, growable UTF-8 text; the sibling `&str` is a borrowed read-only view that owns nothing.
        // Why:      A returned value or a stored field must own its text, so `String` and not `&str`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // TS has one type for this: string
        // ```
        let (family, rest): (&str, &str) = if let Some(rest) = entry.name.strip_prefix("remote.") {
            ("remote", rest)
        // `Some`: the present or the absent value of an `Option`.
        // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
        } else if let Some(rest) = entry.name.strip_prefix("branch.") {
            ("branch", rest)
        } else {
            continue;
        };
        let key: &str = rest.rsplit('.').next().unwrap_or("");
        // Typed binding: `has_subsection: bool`.
        let has_subsection: bool = rest.contains('.');
        // Macro `format!`: builds or prints text (or a list) from a template.
        // Typed binding: `value: Option<&str>`.
        let value: Option<&str> = entry.value.as_deref();
        // `match`: picks the arm whose pattern fits the value.
        match (family, has_subsection) {
            // `match`: picks the arm whose pattern fits the value.
            ("remote", true) if key == "fetch" || key == "push" => match value {
                Some(spec) => check_refspec(spec)?,
                // `Err(...)`: builds the success or the failure variant of a `Result`.
                // `None`: the present or the absent value of an `Option`.
                None => {
                    return Err(rejected_entry(
                        &entry.name,
                        "written without a value",
                        entry.origin.as_deref(),
                    ));
                }
            },
            // Borrow `&key`: lends the value without copying or giving it away.
            ("remote", true) if REMOTE_BOOLEAN_KEYS.contains(&key) => {
                // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
                // Closure `|_|`: an anonymous function, like a TS arrow function.
                // `.map_err(...)`: converts the callee's error into this function's error type.
                if parse_bool(value).is_err() {
                    return Err(rejected_entry(
                        &entry.name,
                        "not a boolean",
                        entry.origin.as_deref(),
                    ));
                }
            }
            // Borrow `&key`: lends the value without copying or giving it away.
            ("remote", true) if REMOTE_STRING_KEYS.contains(&key) => {
                if value.is_none() {
                    // `Err(...)`: builds the success or the failure variant of a `Result`.
                    return Err(rejected_entry(
                        &entry.name,
                        "written without a value",
                        entry.origin.as_deref(),
                    ));
                }
            }
            ("remote", false) if key == "pushdefault" => {
                if value.is_none() {
                    // `Err(...)`: builds the success or the failure variant of a `Result`.
                    return Err(rejected_entry(
                        &entry.name,
                        "written without a value",
                        entry.origin.as_deref(),
                    ));
                }
            }
            // Borrow `&key`: lends the value without copying or giving it away.
            ("branch", true) if BRANCH_STRING_KEYS.contains(&key) => {
                if value.is_none() {
                    // `Err(...)`: builds the success or the failure variant of a `Result`.
                    return Err(rejected_entry(
                        &entry.name,
                        "written without a value",
                        entry.origin.as_deref(),
                    ));
                }
            }
            ("branch", true) if key == "rebase" => {
                // `Some`: the present or the absent value of an `Option`.
                // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
                if let Some(text) = value
                    // `Some`: the present or the absent value of an `Option`.
                    && parse_bool(Some(text)).is_err()
                    // Borrow `&text`: lends the value without copying or giving it away.
                    && !REBASE_WORDS.contains(&text)
                {
                    // `Err(...)`: builds the success or the failure variant of a `Result`.
                    return Err(rejected_entry(
                        &entry.name,
                        "neither a boolean nor a rebase mode",
                        entry.origin.as_deref(),
                    ));
                }
            }
            // Borrow `&key`: lends the value without copying or giving it away.
            ("branch", false) if ["autosetupmerge", "autosetuprebase", "sort"].contains(&key) => {}
            // `Err(...)`: builds the success or the failure variant of a `Result`.
            _ => {
                return Err(rejected_entry(
                    &entry.name,
                    "a setting this reader has no class for",
                    entry.origin.as_deref(),
                ));
            }
        }
    }
    return Ok(());
}

/// What:
/// `const WORKTREE_CONFIGURATION_EXTENSION: &str` is the name the lexer gives `extensions.worktreeConfig`:
/// the section and the key lowercased.
/// Why:
/// It is the one extension this reader follows rather than declines,
/// so it is named once here and compared against by both the reader and its tests.
pub(crate) const WORKTREE_CONFIGURATION_EXTENSION: &str = "extensions.worktreeconfig";

/// What:
/// `fn refused_extension(file: &Path, entry: &ConfigEntry) -> String` words the refusal of one `extensions.*` variable,
/// naming the file that set it and the variable itself.
/// Why:
/// These are the settings only Git can apply,
/// and the file is what a person needs to change to make the reader answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusedExtension = (file: string, entry: ConfigEntry): string =>
///   `the configuration file ${file} sets ${entry.name}, a repository extension that only Git applies`;
/// ```
fn refused_extension(
    file: &Path,
    entry: &ConfigEntry,
) -> String {
    // Macro `format!`: builds a `String` from a template.
    return format!(
        "the configuration file {} sets {}, a repository extension that only Git applies",
        file.display(),
        entry.name
    );
}

/// What:
/// `fn check_extensions_outside_the_repository_file(config: &ParsedConfig, file: &Path) -> Result<(), String>`
/// refuses any `extensions.*` variable read from a file other than the repository's own `config`.
/// Why:
/// Git reads the extension block from `<common dir>/config` alone (its `setup.c` reads that one file's format),
/// so an extension a system,
/// user or `config.worktree` file sets is one this reader cannot place,
/// and Git's own answer is the safe one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkExtensionsOutsideTheRepositoryFile(config: ParsedConfig, file: string): void  // throws: ask Git
/// ```
fn check_extensions_outside_the_repository_file(
    config: &ParsedConfig,
    file: &Path,
) -> Result<(), String> {
    for entry in &config.entries {
        // Closure `|entry|`: an anonymous function, like a TS arrow function.
        // What: `is_extension(&entry)` is the test that this variable's name starts with `extensions.`.
        // Why: those are the settings this reader does not apply, and the ones refused here.
        if is_extension(&entry) {
            return Err(refused_extension(file, entry));
        }
    }
    return Ok(());
}

/// What:
/// `fn worktree_configuration(config: &ParsedConfig, file: &Path) -> Result<bool, String>` answers whether the repository's own
/// `config` turns the per-worktree configuration file on,
/// and refuses every other extension it sets.
/// Why:
/// Git reads `<git dir>/config.worktree` only when `extensions.worktreeConfig` is true in the repository's `config`.
/// That rule is the EXTENSIONS section of `git-config(1)`.
/// This answer decides whether that file is part of the configuration at all,
/// and the last occurrence of the variable wins as it does for every single-valued variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreeConfiguration(config: ParsedConfig, file: string): boolean  // throws: ask Git
/// ```
fn worktree_configuration(
    config: &ParsedConfig,
    file: &Path,
) -> Result<bool, String> {
    // What: `let mut enabled: bool = false;` is a binding that may change, whose value is one of the two truth values.
    // Why: every occurrence of the variable is read in file order, and the last one decides.
    let mut enabled: bool = false;
    for entry in &config.entries {
        // What: `is_extension(&entry)` says whether this variable is one of `extensions.*`.
        // Why: the other extensions are refused, and this one is the value being read.
        if !is_extension(&entry) {
            continue;
        }
        if entry.name != WORKTREE_CONFIGURATION_EXTENSION {
            return Err(refused_extension(file, entry));
        }
        // What: `parse_bool(entry.value.as_deref())` reads the value as Git's boolean, with `map_err` turning a spelling it does not know into a refusal that names the file.
        // Why: `yes`, `on`, `1` and a key written without a value are all true for Git, and a spelling the reader does not know is Git's to judge.
        enabled = parse_bool(entry.value.as_deref()).map_err(|message| {
            return format!(
                "the configuration file {} sets {WORKTREE_CONFIGURATION_EXTENSION} to {message}",
                file.display()
            );
        })?;
    }
    return Ok(enabled);
}

/// What:
/// `fn check_working_tree_settings(config: &ParsedConfig, file: &Path) -> Result<(), String>` refuses the two settings that decide
/// which directory is the working tree.
/// Why:
/// With the per-worktree configuration on,
/// Git takes `core.bare` and `core.worktree` from `<git dir>/config.worktree`.
/// That rule is the CONFIGURATION FILE section of `git-worktree(1)`.
/// This reader decides nothing from either of them,
/// so a file that sets one is left to Git rather than read around.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkWorkingTreeSettings(config: ParsedConfig, file: string): void  // throws: ask Git
/// ```
fn check_working_tree_settings(
    config: &ParsedConfig,
    file: &Path,
) -> Result<(), String> {
    for entry in &config.entries {
        if entry.name == "core.bare" || entry.name == "core.worktree" {
            // Macro `format!`: builds a `String` from a template.
            return Err(format!(
                "the configuration file {} sets {}, which decides which directory is the working tree, so only Git applies it",
                file.display(),
                entry.name
            ));
        }
    }
    return Ok(());
}

/// What:
/// `fn check_repository_settings(config: &ParsedConfig) -> Result<(), String>` refuses the repository formats this reader cannot
/// read exactly.
/// Why:
/// Any repository format other than 0 or 1 is Git's to judge;
/// the extensions are checked where they are read,
/// because a refusal has to name the file that set one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkRepositorySettings(config: ParsedConfig): void  // throws: ask Git
/// ```
pub(crate) fn check_repository_settings(config: &ParsedConfig) -> Result<(), String> {
    // `Some`: the present or the absent value of an `Option`.
    // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
    for format in config.values("core", None, "repositoryformatversion") {
        // `match`: picks the arm whose pattern fits the value.
        match format {
            // `Some`: the present or the absent value of an `Option`.
            Some("0" | "1") => {}
            // `Err(...)`: builds the success or the failure variant of a `Result`.
            // Macro `format!`: builds or prints text (or a list) from a template.
            other => {
                return Err(format!(
                    "core.repositoryformatversion is {other:?}, which only Git judges"
                ));
            }
        }
    }
    return Ok(());
}

/// What:
/// `pub fn read_config(layout: &GitLayout, environment: &NativeEnvironment) -> Result<ParsedConfig, String>` reads the
/// configuration files in Git's order (system,
/// XDG or home,
/// home,
/// repository,
/// and the working tree's own file when the repository turns it on) and refuses what only Git can apply.
/// Why:
/// Later files override earlier ones;
/// an `include`,
/// an unreadable file or a refused setting makes the caller ask Git,
/// and the refusal names the file it read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readConfig(layout: GitLayout, env: NativeEnvironment): ParsedConfig  // throws: ask Git
/// ```
pub fn read_config(
    layout: &GitLayout,
    environment: &NativeEnvironment,
    root: &Path,
    starts: &Cell<u32>,
) -> Result<ParsedConfig, String> {
    // `match`: picks the arm whose pattern fits the value.
    // Borrow `&environment.system_config`: lends the value without copying or giving it away.
    // Typed binding: `system: PathBuf`.
    let system: PathBuf = match &environment.system_config {
        // `Some`: the present or the absent value of an `Option`.
        // What:     `.clone()` makes an independent copy of an owned value (a new `String`, `Vec`, ...), leaving the original usable.
        // Why:      The copy can be stored or moved elsewhere while the original stays in place.
        // Gotcha:   Cloning a large value copies all of it; it is not free like passing a reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // structuredClone(value)  // or [...list] / {...object}
        // ```
        Some(found) => found.clone(),
        // `None`: the present or the absent value of an `Option`.
        // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
        None => system_config_of_git(environment, root, starts)?,
    };
    // What:     `let mut x` declares a variable that can be reassigned or changed; plain `let x` is a constant binding (TS `const`).
    // Why:      The value is built up or replaced step by step below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let x = ...;   // plain Rust `let` is TS `const`
    // ```
    // What: `let mut files: Vec<PathBuf> = vec![system];` builds a growable list whose first element is the system configuration file.
    // Why: the list is filled with one path per scope below, and `Vec` rather than a borrowed slice because it is built here.
    let mut files: Vec<PathBuf> = vec![system];
    if let Some(xdg) = &environment.xdg_config_home {
        files.push(xdg.join("git/config"));
    } else if let Some(home) = &environment.home {
        files.push(home.join(".config/git/config"));
    }
    if let Some(home) = &environment.home {
        files.push(home.join(".gitconfig"));
    }
    // What: `let mut merged: ParsedConfig = ParsedConfig::default();` is the empty configuration the files are folded into in Git's order.
    // Why: later files override earlier ones, so one list in read order is the whole configuration.
    let mut merged: ParsedConfig = ParsedConfig::default();
    for file in &files {
        // `Some`: the present or the absent value of an `Option`.
        // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
        // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
        let Some(text) = read_optional(file)? else {
            continue;
        };
        // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
        // `.map_err(...)`: converts the callee's error into this function's error type.
        // Typed binding: `parsed: ParsedConfig`.
        let mut parsed: ParsedConfig =
            parse_config(&text).described(format_args!("{}", file.display()))?;
        // What: `parsed.recorded_from(file)` stamps every variable with the file it was read from.
        // Why: a refusal names the file that holds the setting, and the file is lost once the lists are merged.
        parsed.recorded_from(file);
        // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
        // Borrow `&parsed`: lends the value without copying or giving it away.
        check_extensions_outside_the_repository_file(&parsed, file)?;
        merged.extend_with(parsed);
    }
    // What: `let repository_file: PathBuf = layout.common_dir.join("config");` is the repository's own configuration file, which Git reads extensions from.
    // Why: the per-worktree file is read only on that file's own answer, and the file has to be named in a refusal.
    let repository_file: PathBuf = layout.common_dir.join("config");
    // What: `let enabled: bool = false;` is a binding that may change, whose value is one of the two truth values.
    // Why: the per-worktree file is read only when the repository's own file turns it on.
    let mut enabled: bool = false;
    // `Some`: the present or the absent value of an `Option`.
    // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
    // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
    if let Some(text) = read_optional(&repository_file)? {
        // Borrow `&repository_file`: lends the value without copying or giving it away.
        // Typed binding: `parsed: ParsedConfig`.
        let mut parsed: ParsedConfig =
            parse_config(&text).described(format_args!("{}", repository_file.display()))?;
        // What: `parsed.recorded_from(&repository_file)` stamps this file's variables with its own path.
        // Why: a refusal of one of them has to name the file it was read from.
        parsed.recorded_from(&repository_file);
        // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
        // Borrow `&parsed`: lends the value without copying or giving it away.
        // Borrow `&repository_file`: lends the value without copying or giving it away.
        enabled = worktree_configuration(&parsed, &repository_file)?;
        merged.extend_with(parsed);
    }
    if enabled {
        // What: `layout.git_dir.join("config.worktree")` is the per-worktree file Git reads after the shared one, and it is the linked worktree's own directory here.
        // Why: `$GIT_DIR` is `$GIT_COMMON_DIR` for the main working tree and `$GIT_COMMON_DIR/worktrees/<id>/` for another one (`git-config(1)`, EXTENSIONS, `worktreeConfig`).
        let worktree_file: PathBuf = layout.git_dir.join("config.worktree");
        // `Some`: the present or the absent value of an `Option`.
        // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
        // `if let`/`let else`: continues only when the value fits the pattern, binding its parts.
        if let Some(text) = read_optional(&worktree_file)? {
            // Borrow `&worktree_file`: lends the value without copying or giving it away.
            // Typed binding: `worktree: ParsedConfig`.
            let mut worktree: ParsedConfig =
                parse_config(&text).described(format_args!("{}", worktree_file.display()))?;
            // What: `worktree.recorded_from(&worktree_file)` stamps this file's variables with its own path.
            // Why: a refusal of one of them has to name the file it was read from.
            worktree.recorded_from(&worktree_file);
            // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
            // Borrow `&worktree`: lends the value without copying or giving it away.
            check_extensions_outside_the_repository_file(&worktree, &worktree_file)?;
            // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
            check_working_tree_settings(&worktree, &worktree_file)?;
            merged.extend_with(worktree);
        }
    }
    if merged.has_include {
        return Err(
            "a configuration file has include or includeIf, which only Git follows".to_string(),
        );
    }
    // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
    // Borrow `&merged`: lends the value without copying or giving it away.
    check_repository_settings(&merged)?;
    // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
    // Borrow `&merged`: lends the value without copying or giving it away.
    check_remote_and_branch_settings(&merged)?;
    return Ok(merged);
}
