//! What:
//! How a launcher finds the program to run and what it says when it finds none:
//! the program its record names,
//! otherwise the program of the same name under the tool's `current` link,
//! and,
//! when neither exists,
//! one sentence naming the tool,
//! the locked version,
//! the version `current` names
//! and the command that makes the tree's links again.
//! Also the two reads both need:
//! the version `current` names and the version a lock pins.
//! Why:
//! A release archive of this repository unpacks into a folder whose name carries the version
//! (`monochromatic-cargo-shadow-0.1.4-x86_64-unknown-linux-gnu`),
//! so a record written when `current` named 0.1.4 holds a path through that folder.
//! Installing 0.1.5 in any tree deletes the 0.1.4 folder (older repository tools are never kept),
//! and every other tree's launcher then pointed at a file that no longer exists and exited 127,
//! although `current` named a working program all along.
//! Following `current` at run time makes a launcher outlive any number of version moves
//! without a new `install` in its tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // launcher-current-link.ts
//! export function locked_version(lockText: string, toolId: string): string | undefined
//! export function version_that_runs(real: string): string | undefined
//! export function program_to_run(real: string): string
//! export function missing_program_advice(facts: MissingProgram): string
//! ```

/// Imports `OsStr` from `std::ffi`.
use std::ffi::OsStr;
/// Imports `fs` from `std`.
use std::fs;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Value` from `serde_json`.
use serde_json::Value;

/// Imports `CURRENT_LINK_NAME` from `super::cargo_installs`.
use super::cargo_installs::CURRENT_LINK_NAME;
/// Imports `find_bin_under` from `super::layout`.
use super::layout::find_bin_under;
/// Imports `ScopeKind` from `super::scope`.
use super::scope::ScopeKind;
/// Imports the two builders of the command a remedy prints,
/// so each scope's sentence names a command its own shell can run.
use super::the_command_a_remedy_prints::{
    the_command,
    the_command_in_a_checkout,
};
/// Imports `file_name_text` from `super::util`.
use super::util::file_name_text;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// A borrowed view of the version strings in a generated toolchain lock.
/// Why:
/// A launcher needs a single pin before starting the tool.
/// Decoding download URLs and installation settings allocates most of the lock on every invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pins = { tools: Record<string, { version: string }> };
/// ```
#[derive(serde::Deserialize)]
struct Pins<'lock> {
    /// Borrow both the tool names and the versions from the input.
    #[serde(borrow)]
    tools: std::collections::BTreeMap<&'lock str, Pin<'lock>>,
}

/// A single tool's version in the generated document.
#[derive(serde::Deserialize)]
struct Pin<'lock> {
    /// The comparison uses the exact version string.
    version: &'lock str,
}

/// What:
/// Whether a borrowed pin rules out an older-lock warning.
/// Why:
/// A matching version cannot warrant a warning.
/// Skipping unrelated fields can let malformed metadata through,
/// so every warning and every repair message still uses the full reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const matches = pins?.tools[id]?.version === running;
/// ```
pub(super) fn borrowed_pin_matches(
    lock_text: &str,
    tool_id: &str,
    running: &str,
) -> bool {
    let Ok(pins) = serde_json::from_str::<Pins<'_>>(lock_text) else {
        return false;
    };
    return pins
        .tools
        .get(tool_id)
        .is_some_and(|pin| return pin.version == running);
}

/// The version the lock pins for the tool,
/// read from the lock's text.
pub fn locked_version(
    lock_text: &str,
    tool_id: &str,
) -> Option<String> {
    let lock: Value = serde_json::from_str(lock_text).ok()?;
    return lock
        .get("tools")?
        .get(tool_id)?
        .get("version")?
        .as_str()
        .map(str::to_string);
}

/// Whether a path is a link named `current`,
/// the link of a repository-published tool
/// (an archive folder that happens to be called `current` is a directory and does not count).
fn is_current_link(candidate: &&Path) -> bool {
    return candidate.file_name() == Some(OsStr::new(CURRENT_LINK_NAME)) && candidate.is_symlink();
}

/// What:
/// The `current` link above a program's path:
/// the nearest ancestor that is a link named `current`.
/// Why:
/// Both the program a launcher starts and the launcher's own source are found this way:
/// the link is the boundary of one installed version,
/// whichever route installed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function currentLinkAbove(real: string): string | undefined
/// ```
pub fn current_link_above(real: &Path) -> Option<&Path> {
    return real.ancestors().skip(1).find(is_current_link);
}

/// What:
/// The version `link` names:
/// the final directory of its target,
/// resolved through the link chain when it can be,
/// so a `current` that forwards to the other root's `current` names the version behind the chain.
/// Why:
/// A link's own text is either a version name or another link;
/// only the resolved target separates the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function versionNamedBy(link: string): string | undefined
/// ```
pub fn version_named_by(link: &Path) -> Option<String> {
    // The final directory's name, so a `current` that forwards to the other toolchain root's `current` still names the
    // version that runs; a link that does not resolve falls back to its own target.
    let target: PathBuf = match fs::canonicalize(link) {
        Ok(resolved) => resolved,
        Err(_) => fs::read_link(link).ok()?,
    };
    let name: String = file_name_text(&target);
    if name.is_empty() {
        return None;
    }
    return Some(name);
}

/// The version the tool's `current` link names,
/// found from the real program's path:
/// `<crate directory>/current/bin/<name>` for a crate,
/// `<tool directory>/current/<archive folder>/<name>` for a release archive record written before `link_stable_programs`,
/// and `<tool directory>/current/<name>` for a record written after it,
/// so the link is the nearest ancestor of the program that is named `current`.
pub fn version_that_runs(real: &Path) -> Option<String> {
    return version_named_by(current_link_above(real)?);
}

/// What:
/// The program a launcher runs:
/// `real` when it exists,
/// otherwise the program of the same file name under the `current` link above `real`,
/// otherwise `real` again (the launcher then reports that it could not start it).
/// Why:
/// The folder below `current` of a release archive carries the version,
/// so the path a record written before `link_stable_programs` names stops existing when `current` moves,
/// while a program of the same name still sits under `current`,
/// now also as the version-independent link the install writes.
/// The search finds that link first,
/// so a repaired record needs no repair after the next version move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function programToRun(real: string): string
/// ```
pub fn program_to_run(real: &Path) -> PathBuf {
    if real.exists() {
        return real.to_path_buf();
    }
    let Some(link) = current_link_above(real) else {
        return real.to_path_buf();
    };
    let Some(name) = real.file_name() else {
        return real.to_path_buf();
    };
    return match find_bin_under(link, &name.to_string_lossy()) {
        Some(found) => found,
        None => real.to_path_buf(),
    };
}

/// What a launcher knows when it found no program to start.
#[derive(Clone, Copy, Debug)]
pub struct MissingProgram<'facts> {
    /// The tool's id in the lock.
    pub tool_id: &'facts str,
    /// Which scope made the launcher.
    pub scope: ScopeKind,
    /// The lock file the record names.
    pub lock_file: &'facts Path,
    /// The program the record names.
    pub real: &'facts Path,
    /// The lock file's text,
    /// when it could be read.
    pub lock_text: Option<&'facts str>,
}

/// What:
/// Whether `path` lies below one of the account's default toolchain folders,
/// `<home>/.local/share/monochromatic-dev/toolchain` or `toolchain-global`.
/// Why:
/// A launcher that named a copy there has to say in words that the account's own cleanup can remove that copy,
/// because chromapm never changes that folder and cannot promise the copy stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isInAnAccountDefaultToolchainFolder(path: string): boolean {
///   const parts = path.split('/');
///   for (let i = 0; i + 3 < parts.length; i++) {
///     if (parts[i] === '.local' && parts[i + 1] === 'share' && parts[i + 2] === 'monochromatic-dev'
///       && (parts[i + 3] === 'toolchain' || parts[i + 3] === 'toolchain-global')) return true;
///   }
///   return false;
/// }
/// ```
fn is_in_an_account_default_toolchain_folder(path: &Path) -> bool {
    let mut parts: Vec<String> = Vec::new();
    for component in path.components() {
        if let std::path::Component::Normal(name) = component {
            parts.push(name.to_string_lossy().to_string());
        }
    }
    let mut index: usize = 0;
    while index + 3 < parts.len() {
        let is_default_folder: bool = parts[index] == ".local"
            && parts[index + 1] == "share"
            && parts[index + 2] == "monochromatic-dev"
            && (parts[index + 3] == "toolchain" || parts[index + 3] == "toolchain-global");
        if is_default_folder {
            return true;
        }
        index += 1;
    }
    return false;
}

/// What:
/// One sentence for a launcher that found no program:
/// the tool,
/// the version the lock pins,
/// the version `current` names (each only when it could be read),
/// that no program of that name exists,
/// and the one command that makes the links again.
/// Why:
/// `install` rebuilds the exposure directory and every launcher record from the lock,
/// so it is the one command that fixes a tree whose launcher cannot find its program;
/// an account-wide command must carry the global switch wherever it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function missingProgramAdvice(facts: MissingProgram): string
/// ```
pub fn missing_program_advice(facts: MissingProgram<'_>) -> String {
    let name: String = file_name_text(facts.real);
    let locked_pin: Option<String> = match facts.lock_text {
        Some(text) => locked_version(text, facts.tool_id),
        None => None,
    };
    let current_version: Option<String> = version_that_runs(facts.real);
    let where_locked: &str = match facts.scope {
        ScopeKind::Repo => "this tree",
        ScopeKind::Global => "this machine's global lock",
    };
    let versions: String = match (locked_pin, current_version) {
        (Some(locked), Some(used)) => format!(
            "{} is locked at {locked} in {where_locked} and its `current` link names {used}, but",
            facts.tool_id
        ),
        (Some(locked), None) => format!(
            "{} is locked at {locked} in {where_locked} and has no readable `current` link, so",
            facts.tool_id
        ),
        (None, Some(used)) => format!("{}'s `current` link names {used}, but", facts.tool_id),
        (None, None) => format!("{} has no readable `current` link, so", facts.tool_id),
    };
    let command: String = repair_command(facts.scope, facts.lock_file);
    let account_note: &str = if is_in_an_account_default_toolchain_folder(facts.real) {
        " The recorded path lies in the account's default toolchain folder, which chromapm never changes; if that folder's cleanup removed the version, that is why the program is gone."
    } else {
        ""
    };
    return format!(
        "{versions} no program named {name} was found under `current` or at the recorded path;{account_note} {command}"
    );
}

/// What:
/// The one command that makes a launcher's links again in its scope.
/// Why:
/// `install` rebuilds the exposure directory and every launcher record from the lock,
/// so it is the remedy for a missing program and for a program whose interpreter is missing as well;
/// pass the global switch for an account-wide launcher even inside a checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function repairCommand(scope: ScopeKind, lockFile: string): string
/// ```
pub fn repair_command(
    scope: ScopeKind,
    lock_file: &Path,
) -> String {
    return match scope {
        ScopeKind::Repo => {
            let tree: PathBuf = lock_file
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_default();
            format!(
                "run `{}` in {} to make this tree's links again",
                the_command_in_a_checkout("install", ""),
                shown_in_a_sentence(&tree)
            )
        }
        ScopeKind::Global => {
            format!(
                "run `{}` to make the machine-global links again",
                the_command(ScopeKind::Global, "install", "")
            )
        }
    };
}
