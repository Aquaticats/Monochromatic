//! What:
//! Whether a name that comes from the plan,
//! the lock or a release tag can be used as one directory name under the toolchain root:
//! a tool id (after `install_dir_name` maps it),
//! a version,
//! a crate's package name and a bin name.
//! Why:
//! These names are joined onto a path,
//! and `remove_dir_all` runs on some of the joined paths.
//! A name such as `..` or `../x` would make the join leave the tool's directory,
//! so every boundary that accepts a name asks here first,
//! and `tool_install_dir` asks again before it builds a path.
//! The check validates and never rewrites:
//! the lock already holds versions such as `temurin-21.0.13+9.0.LTS` and `b9829`,
//! and renaming them would orphan the installs.
//!
//! The toolchain root also holds directories that belong to no tool:
//! `cargo` (the `cargo-binstall` install roots),
//! `downloads`,
//! `exposure` and `launchers` (the global scope's link directories) and the file `bin.config.json`.
//! A tool id that maps to one of them is refused.
//! The ids `bin` and `node` also name directories the toolchain uses (`bin` is where the `bin` program downloads to,
//! `node` is where the pnpm route looks for Node),
//! but they are the tools that own those directories and the shipped lock names both,
//! so they stay allowed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // segment.ts
//! export function nameProblem(text: string): string | undefined
//! export function checkToolId(id: string): void  // throws, naming the id
//! export function checkVersion(version: string): void  // throws, naming the version
//! export function checkBinName(name: string): void  // throws, naming the bin
//! export function checkDirectoryName(label: string, text: string): void  // throws
//! ```

/// Imports `CURRENT_LINK_NAME` from `super::cargo_installs`.
use super::cargo_installs::CURRENT_LINK_NAME;
/// Imports `install_dir_name` from `super::layout`.
use super::layout::install_dir_name;
/// Imports `ScopeKind` from `super::scope`,
/// the scope whose plan a refusal names the repair for.
use super::scope::ScopeKind;
/// Imports the builder of the command a remedy prints.
use super::the_command_a_remedy_prints::the_command;

/// The names under the toolchain root that belong to no tool,
/// so no tool id may map to one of them.
pub const RESERVED_TOOL_DIRECTORIES: [&str; 5] = [
    "cargo",
    "downloads",
    "exposure",
    "launchers",
    "bin.config.json",
];

/// What:
/// Why `text` cannot be a single plain file or directory name,
/// or `None` when it can.
/// Why:
/// The empty name,
/// `.` and `..` name directories that already exist,
/// and a separator or a NUL character ends the segment early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nameProblem(text: string): string | undefined
/// ```
pub fn name_problem(text: &str) -> Option<&'static str> {
    if text.is_empty() {
        return Some("is empty");
    }
    if text == "." || text == ".." {
        return Some("is a reference to a directory (`.` or `..`), not a name");
    }
    if text.contains(['/', '\\', '\0']) {
        return Some("holds a path separator (`/` or `\\`) or a NUL character");
    }
    return None;
}

/// Why `text` cannot be the name of a directory the installer creates under a tool's directory,
/// or `None` when it can:
/// the problems of `name_problem`,
/// and a leading dot,
/// because the installer gives its own staging directories dot-names and the version scan skips dot-names.
pub fn directory_name_problem(text: &str) -> Option<&'static str> {
    if let Some(problem) = name_problem(text) {
        return Some(problem);
    }
    if text.starts_with('.') {
        return Some(
            "starts with a dot, which the installer keeps for its own hidden staging directories",
        );
    }
    return None;
}

/// What a person can do about a refused plan name (an id,
/// a bin name or a package name),
/// in the scope of the run that read the plan.
/// Why:
/// The repair is a verb of this tool run where the plan is,
/// so a machine-wide run's sentence carries `-g` and a checkout's names no scope word;
/// a sentence without it was a second refusal when it was pasted (issue 6402).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planNameRemedy(scope: 'repo' | 'global'): string  // 'rename it in toolchain.plan.jsonc and run `mpm-shadow update` to write the lock again'
/// ```
pub fn plan_name_remedy(scope: ScopeKind) -> String {
    return format!(
        "rename it in toolchain.plan.jsonc and run `{}` to write the lock again",
        the_command(scope, "update", "")
    );
}

/// What a person can do about a refused plan name,
/// for a caller that cannot know which scope's plan the name came from:
/// the plan file by name,
/// and the command that read it to run again.
/// Why:
/// The layout layer refuses a name while it builds a path,
/// and the prune judges other checkouts' locks,
/// so neither can name the scope the sentence would have to carry;
/// the command that read the plan writes the lock again once the name is fixed,
/// whatever scope it works in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PLAN_NAME_REMEDY = 'rename it in toolchain.plan.jsonc and run the command that read it again';
/// ```
pub const A_PLAN_NAME_REMEDY: &str =
    "rename it in toolchain.plan.jsonc and run the command that read it again";

/// What a person can do about a refused version.
const VERSION_REMEDY: &str = "pin a version that is one plain name in the request, \
                              or correct the version in toolchain.lock.json if the lock was edited by hand";

/// The refusal text for a name that is not one plain directory name:
/// what it is called here (`label`),
/// the name itself,
/// the problem,
/// and what the person can do about it.
pub(crate) fn refusal(
    label: &str,
    text: &str,
    problem: &str,
    remedy: &str,
) -> String {
    return format!(
        "{label} {text:?} {problem}, so it cannot be used as a directory name under the toolchain root; {remedy}"
    );
}

/// What:
/// The problem with `id` as one directory name under the toolchain root,
/// or `None` when it has none.
/// Why:
/// The layout layer builds paths from an id it read from a plan or a lock formed by `install`,
/// and it refuses one that is not one plain name or that the root keeps for something else;
/// it knows no scope,
/// so the text it adds is `A_PLAN_NAME_REMEDY`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toolIdProblem(id: string): string | undefined
/// ```
pub fn tool_id_problem(id: &str) -> Option<String> {
    let directory: String = install_dir_name(id);
    if let Some(problem) = directory_name_problem(&directory) {
        return Some(format!(
            "becomes the directory name {directory:?}, which {problem}"
        ));
    }
    if RESERVED_TOOL_DIRECTORIES.contains(&directory.as_str()) {
        return Some(format!(
            "becomes the directory name {directory:?}, which the toolchain root already uses for something that is no tool"
        ));
    }
    return None;
}

/// What:
/// The problem with `text` as a directory name for `label`,
/// or `None` when it has none:
/// the refusal sentence without its repair,
/// which a caller that knows the run's scope completes with `plan_name_remedy`.
/// Why:
/// The package name of a `cargo-binstall` entry is the third plan name,
/// and one caller reads it while it does not know which scope's plan it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directoryNameRefusal(label: string, text: string): string | undefined
/// ```
fn directory_name_refusal(
    label: &str,
    text: &str,
) -> Option<String> {
    let problem: &'static str = directory_name_problem(&install_dir_name(text))?;
    return Some(refusal(label, text, problem, A_PLAN_NAME_REMEDY));
}

/// What:
/// Checks a name that becomes a directory name as it is,
/// and returns the refusal text when it cannot.
/// Why:
/// The crate directory of the `cargo-binstall` route is built from the package name this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkDirectoryName(scope: 'repo' | 'global', label: string, text: string): void  // throws
/// ```
pub fn check_directory_name(
    scope: ScopeKind,
    label: &str,
    text: &str,
) -> Result<(), String> {
    if let Some(problem) = directory_name_problem(&install_dir_name(text)) {
        return Err(refusal(label, text, problem, &plan_name_remedy(scope)));
    }
    return Ok(());
}

/// What:
/// Checks a tool id:
/// the directory name `install_dir_name` makes of it must be one plain name,
/// and not one of `RESERVED_TOOL_DIRECTORIES`.
/// Why:
/// `install_dir_name` already turns `/`,
/// `\` and NUL into `-`,
/// so what remains to refuse is a dot-name and the names the toolchain root uses for other things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkToolId(scope: 'repo' | 'global', id: string): void  // throws
/// ```
pub fn check_tool_id(
    scope: ScopeKind,
    id: &str,
) -> Result<(), String> {
    let Some(problem) = tool_id_problem(id) else {
        return Ok(());
    };
    return Err(refusal(
        "the tool id",
        id,
        &problem,
        &plan_name_remedy(scope),
    ));
}

/// What:
/// Checks a version:
/// one plain name,
/// not `current` (the link that names the running version).
/// Why:
/// The version is the name of the directory the tool installs into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkVersion(version: string): void  // throws
/// ```
pub fn check_version(version: &str) -> Result<(), String> {
    if let Some(problem) = directory_name_problem(version) {
        return Err(refusal("the version", version, problem, VERSION_REMEDY));
    }
    if version == CURRENT_LINK_NAME {
        return Err(refusal(
            "the version",
            version,
            "is the name of the link that points at the running version",
            VERSION_REMEDY,
        ));
    }
    return Ok(());
}

/// What:
/// Checks a bin name:
/// one plain name.
/// Why:
/// The name is joined onto the exposure and launcher directories to make a link,
/// and searched for inside the install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkBinName(scope: 'repo' | 'global', name: string): void  // throws
/// ```
pub fn check_bin_name(
    scope: ScopeKind,
    name: &str,
) -> Result<(), String> {
    if let Some(problem) = name_problem(name) {
        return Err(refusal(
            "the bin name",
            name,
            problem,
            &plan_name_remedy(scope),
        ));
    }
    return Ok(());
}

/// What:
/// The refusal of a bin name that is not one plain name,
/// for a caller that cannot know which scope's plan the name came from.
/// Why:
/// The prune judges the locks of other checkouts,
/// so its sentence names `A_PLAN_NAME_REMEDY` rather than a scope's verb.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function bin_name_refusal(name: string): string | undefined
/// ```
pub fn bin_name_refusal(name: &str) -> Option<String> {
    let problem: &'static str = name_problem(name)?;
    return Some(refusal("the bin name", name, problem, A_PLAN_NAME_REMEDY));
}

/// What:
/// The refusal of a package name that is not one plain directory name,
/// for a caller that cannot know which scope's plan the name came from.
/// Why:
/// A lock read from another checkout names packages,
/// and the prune refuses one before it builds a path from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function package_name_refusal(name: string): string | undefined
/// ```
pub fn package_name_refusal(name: &str) -> Option<String> {
    return directory_name_refusal("the package name", name);
}
