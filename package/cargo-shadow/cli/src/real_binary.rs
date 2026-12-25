//! What:
//! Finds the real `cargo` on PATH while skipping the shadow itself.
//! Why:
//! The shadow is first on PATH under the name `cargo`,
//! so a plain PATH search would find the shadow again and run itself forever.
//! Every candidate that resolves to this executable is skipped,
//! not only the first,
//! because a repository directory and a global directory can both hold a link to it.
//! The list itself is read as operating-system text and split at this platform's separator,
//! so an entry whose bytes are not valid UTF-8 is an entry like any other
//! and never costs the rest of the list (issue 6802).
//!
//! The start's own check is not here:
//! the chosen program is opened and judged by `crate::shadow_identity::vet`
//! (`src/shadow_identity/vetted_program.rs`),
//! the check Cargo,
//! pnpm and search keep byte for byte equal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // real-binary.ts
//! export function findInPath(name: string, pathVariable: Buffer, skip: string): string | undefined { ... }
//! ```

/// What:
/// `use crate::constants::{PATH_VARIABLE, SHADOWED_NAME};` imports two fixed values of this crate:
/// the name of the environment variable that holds the list of folders to search,
/// and the name the shadow is started under.
/// Why:
/// The read of the list and the sentence about a list with no real tool in it name both,
/// and one spelling each keeps the variable's name and the tool's name in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PATH_VARIABLE, SHADOWED_NAME } from 'crate/constants';
/// ```
use crate::constants::{
    PATH_VARIABLE,
    SHADOWED_NAME,
};
/// Imports the owned form of operating-system text:
/// a value whose bytes need not be valid UTF-8.
/// The sibling a reader might expect is `String`,
/// which holds valid text only.
/// Why:
/// A variable this file reads is taken in that shape and never converted to `String`:
/// the conversion is what refused a list holding bytes that are not text (issue 6802).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a Node string is UTF-16 text, and the byte form is a Buffer.
/// ```
use std::ffi::OsString;
/// Imports the file-system module (resolves symlinks,
/// reads permissions).
use std::fs;

/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// What:
/// `mod find_in_path;` declares the search of `PATH` for the real tool,
/// in `src/real_binary/find_in_path.rs`.
/// Why:
/// The search is one subject and the check of what it found is another,
/// and splitting them keeps this file under the code-line limit while leaving every caller's
/// `crate::real_binary::find_in_path` the path it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export * from './real_binary/find_in_path.ts';
/// ```
mod find_in_path;
/// The search and the run of it that is given the running image's identity,
/// re-exported so every caller keeps naming them through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { findInPath, findInPathWithImage } from './real_binary/find_in_path.ts';
/// ```
pub use self::find_in_path::{
    find_in_path,
    find_in_path_with_image,
};

/// The suffix of the record that the toolchain writes beside a launcher (`chromapm`,
/// `package/chromapm/cli/README.md`,
/// section "The launcher").
pub const LAUNCH_RECORD_SUFFIX: &str = ".launch";

/// How many launchers in a row are followed before the chain is taken as one that never reaches a program:
/// a record chain longer than this is a loop,
/// and a loop leads back.
const MAX_LAUNCHER_HOPS: usize = 8;

/// What:
/// `pub fn running_image_identity() -> Option<(u64, u64)>` is the device and inode of the executable image this process runs.
/// Why:
/// A look through `/proc/self/exe` reaches the running image even when its installed path was replaced or removed,
/// and needs no right to read it;
/// the image is never opened,
/// since every `cargo` command would pay for that.
/// `None` where the link cannot be followed,
/// in which case only the pathname-based skips apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runningImageIdentity(): [bigint, bigint] | undefined
/// ```
pub fn running_image_identity() -> Option<(u64, u64)> {
    /// The device and inode numbers that identify an executable whatever its name.
    use std::os::unix::fs::MetadataExt;
    // What:     `fs::metadata` asks for a path's size, kind, device and inode, following links.
    // Why:      `/proc/self/exe` is a link the kernel follows to the running image itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = statSync('/proc/self/exe');
    // ```
    let found: fs::Metadata = fs::metadata("/proc/self/exe").ok()?;
    return Some((found.dev(), found.ino()));
}

/// What:
/// `fn identity_of(path: &Path) -> Option<(u64, u64)>` is the device and inode of the file a path names,
/// through links.
/// Why:
/// Two names of one executable (hard links) have different resolved pathnames and one identity;
/// `None` for a path that cannot be examined,
/// which then matches nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function identityOf(path: string): [bigint, bigint] | undefined { const s = statSync(path, { bigint: true, throwIfNoEntry: false }); return s && [s.dev, s.ino]; }
/// ```
pub(super) fn identity_of(path: &Path) -> Option<(u64, u64)> {
    /// The device and inode numbers that identify an executable whatever its name.
    use std::os::unix::fs::MetadataExt;
    let found: fs::Metadata = fs::metadata(path).ok()?;
    return Some((found.dev(), found.ino()));
}

/// What:
/// `fn has_skipped_identity(path: &Path, skipped: &[(u64, u64)]) -> bool` says whether the file a path names is one of the skipped files.
/// Why:
/// A function replaces the closure that compared the identity with the skipped list.
pub(super) fn has_skipped_identity(
    path: &Path,
    skipped: &[(u64, u64)],
) -> bool {
    return match identity_of(path) {
        Some(found) => skipped.contains(&found),
        None => false,
    };
}

/// What:
/// `fn real_path_of_record(text: &str) -> Option<PathBuf>` reads the `real` path from the JSON text of a launch record.
/// Why:
/// A function replaces the closure that `and_then` ran on the parsed value.
fn real_path_of_record(text: &str) -> Option<PathBuf> {
    let value: serde_json::Value = serde_json::from_str(text).ok()?;
    return value.get("real")?.as_str().map(PathBuf::from);
}

/// What:
/// `fn leads_back_to(resolved: &Path, skip: &[PathBuf]) -> bool` says whether a PATH candidate is a launcher whose record names a
/// binary that is one of the skipped paths,
/// directly or through further launchers.
/// Why:
/// The toolchain puts a launcher between the link on PATH and the shadow:
/// the launcher is a file of its own,
/// so its resolved path is not the shadow's,
/// yet starting it starts the shadow again.
/// The record beside the launcher (`<launcher>.launch`,
/// a JSON object with the `real` binary) names the program it starts,
/// and reading it starts nothing,
/// so the candidate is skipped before it is run
/// and no second instance of the shadow exists.
/// An unreadable or unparsable record is not a launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadsBackTo(resolved: string, skip: string[]): boolean
/// ```
pub(super) fn leads_back_to(
    resolved: &Path,
    skip: &[PathBuf],
    skipped: &[(u64, u64)],
) -> bool {
    let mut current: PathBuf = resolved.to_path_buf();
    for _hop in 0..MAX_LAUNCHER_HOPS {
        let mut record_name: std::ffi::OsString = current.as_os_str().to_os_string();
        record_name.push(LAUNCH_RECORD_SUFFIX);
        let Ok(text) = fs::read_to_string(PathBuf::from(record_name)) else {
            return false;
        };
        let Some(real) = real_path_of_record(&text) else {
            return false;
        };
        let Ok(target) = fs::canonicalize(&real) else {
            return false;
        };
        if skip.contains(&target) || has_skipped_identity(&target, skipped) {
            return true;
        }
        current = target;
    }
    return true;
}

/// What:
/// `pub fn own_real_path() -> PathBuf` is the shadow's own resolved executable path,
/// or an empty path when the system cannot say.
/// Why:
/// The PATH search skips every entry that resolves to it;
/// an empty path matches nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function ownRealPath(): string { return fs.realpathSync(process.execPath); }
/// ```
pub fn own_real_path() -> PathBuf {
    if let Ok(executable) = std::env::current_exe() {
        if let Ok(resolved) = fs::canonicalize(&executable) {
            return resolved;
        }
        return executable;
    }
    return PathBuf::new();
}

/// What:
/// `pub fn path_variable() -> Option<OsString>` is the list of folders this program searches,
/// as the operating system holds it:
/// `Some(value)` when the variable is set,
/// whatever bytes the value holds,
/// and `None` when it is not set at all.
/// Why:
/// This is the one read of the variable in the crate's shipped code,
/// so every other place takes the list from here and the guard `src/path_read_as_text_guard_tests.rs` has one subject.
/// `std::env::var` answers the same error for a value that is not valid text as for an absent variable,
/// so a read through it cannot tell the two apart and reads a list that is not text as an empty list (issue 6802).
/// `OsString` (sibling:
/// `String`,
/// which holds valid text only) because an entry need not be text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pathVariable(): Buffer | undefined { return process.env.PATH === undefined ? undefined : Buffer.from(process.env.PATH); }
/// ```
pub fn path_variable() -> Option<OsString> {
    // What: `std::env::var_os(PATH_VARIABLE)` reads the variable as operating-system text and answers `Option`:
    // `Some(value)` when it is there, whatever its bytes, and `None` when it is not there at all.
    // Why: `Some("")` and `None` are different states: an empty value is one empty entry,
    // while `None` is no list at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.env.PATH === undefined ? undefined : Buffer.from(process.env.PATH);
    // ```
    return std::env::var_os(PATH_VARIABLE);
}

/// What:
/// `pub fn no_real_cargo_line(purpose: &str) -> String` is the one sentence the shadow prints when the list it read holds no real
/// `cargo`,
/// and the different sentence it prints when there is no list at all.
/// `purpose` is the phrase that says what needed the tool,
/// with the space that separates it from the sentence before it (`""` for the shadow's own run,
/// `" for the install step"` for the step).
/// Why:
/// A person whose search found nothing has to be told which state they are in:
/// a list that was read and holds no real tool,
/// or no list at all.
/// Asking them to fix a `PATH` that is not there sends them to a variable that does not exist,
/// and the sentence about a readable list stays true for every list the shadow can read,
/// including one whose entries are not text (issue 6802).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function noRealCargoLine(purpose: string): string {
///   if (pathVariable() === undefined) return `cargo-shadow: PATH is not set, so there is no list of folders to search for the real cargo${purpose}, and the shadow keeps no default path of its own; set PATH and run the command again`;
///   return `cargo-shadow: no real cargo found on PATH${purpose}`;
/// }
/// ```
pub fn no_real_cargo_line(purpose: &str) -> String {
    // What: `format!(...)` builds an owned `String` from a template (a TS template literal), and `{PATH_VARIABLE}` and
    // `{SHADOWED_NAME}` paste the two constants in.
    // Why: The sentence names the variable and the tool, and both names are typed once in `constants.rs`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cargo-shadow: PATH is not set, ...`;
    // ```
    if path_variable().is_none() {
        // What: `format!(...)` fills three named arguments into the template: `variable` is the variable's name,
        // `tool` is the name the shadow is started under, and `purpose` is the phrase the caller passes.
        // Why: `concat!` pastes the pieces into one literal, and a template a macro expanded captures no variable by its name,
        // so every filled value is named here; the pieces stay short enough that no line of this file is a long one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return format('cargo-shadow: {variable} is not set, ...', { variable: PATH_VARIABLE, tool: SHADOWED_NAME, purpose });
        // ```
        return format!(
            concat!(
                "cargo-shadow: {variable} is not set, so there is no list of folders to search for the real ",
                "{tool}{purpose}, and the shadow keeps no default path of its own; set {variable} ",
                "and run the command again"
            ),
            variable = PATH_VARIABLE,
            tool = SHADOWED_NAME,
            purpose = purpose
        );
    }
    return format!("cargo-shadow: no real {SHADOWED_NAME} found on {PATH_VARIABLE}{purpose}");
}

/// What:
/// `pub fn find_real_cargo() -> Option<PathBuf>` is the first `cargo` on PATH that is not this binary.
/// Why:
/// The install step and the catalog commands run cargo themselves,
/// and they must never run the shadow again.
/// The result keeps the PATH entry's own name (not its resolved path):
/// `~/.cargo/bin/cargo` is a rustup proxy that picks the toolchain from the name it was started under,
/// so only the skip test uses resolved paths.
/// `None` answers both states that give no program,
/// and the caller tells them apart with `no_real_cargo_line`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findRealCargo(): string | undefined { const list = pathVariable(); return list === undefined ? undefined : findInPath('cargo', list, [ownRealPath()]); }
/// ```
pub fn find_real_cargo() -> Option<PathBuf> {
    // What: `path_variable()` is this crate's one read of the list, as operating-system text.
    // Why: A value that is not valid text is a list like any other,
    // so the search below reads it instead of an empty text.
    let list: Option<OsString> = path_variable();
    // What: `list.as_deref()` lends the owned value as a borrowed `&OsStr`,
    // and `and_then(...)` answers `None` at once when the variable is not set,
    // so no folder is searched then.
    // Why: With no list there is no search, and the shadow keeps no default path of its own.
    return list.as_deref().and_then(|value| {
        return find_in_path(SHADOWED_NAME, value, &[own_real_path()]);
    });
}

/// What:
/// `#[cfg(test)] mod real_binary_tests;` declares the tests in `src/real_binary_tests.rs`;
/// the attribute compiles it only for test builds (a TS test file that production code never imports).
/// Why:
/// Its header says:
/// "The unit tests of the PATH lookup:"
/// so the behavior of `real_binary` is pinned where a change shows up as a red test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // real_binary_tests.test.ts, run by the test runner only
/// ```
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "real_binary_tests.rs"]
mod real_binary_tests;
