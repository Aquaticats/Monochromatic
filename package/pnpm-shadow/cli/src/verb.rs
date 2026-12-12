//! What:
//! Decides from pnpm's arguments whether the manifest warning makes sense for this run:
//! only when pnpm is about to resolve
//! or change dependencies from `package.json`,
//! and never for a help or version request.
//! Why:
//! A warning about a literal version helps at the moment pnpm would act on it (`pnpm add`,
//! `pnpm install`) and is noise,
//! plus a directory walk,
//! before `pnpm run`,
//! `pnpm list` or `pnpm --version`.
//! The user's words:
//! "only when the warning would
//! make sense".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // verb.ts
//! export function warningMakesSense(args: string[]): boolean { ... }
//! ```

/// Imports the owned operating-system text type:
/// arguments may be invalid UTF-8.
use std::ffi::{
    OsStr,
    OsString,
};
/// Borrow option prefixes and paths without changing a non-text byte.
use std::os::unix::ffi::OsStrExt;
/// The resolved directory is owned independently of the argument list.
use std::path::PathBuf;

/// What:
/// `pub const INSTALL_CLASS_VERBS: [&str; 24] = [...]` is the fixed list of pnpm commands,
/// with their aliases,
/// that resolve
/// or change dependencies from `package.json`.
/// A fixed-size array (sibling:
/// `Vec<&str>`) because the list never grows at
/// run time.
/// Why:
/// Read from `pnpm --help` of pnpm 12.29.0:
/// `add`,
/// `install` (`i`),
/// `install-test` (`it`),
/// `update` (`up`,
/// `upgrade`),
/// `remove` (`rm`,
/// `uninstall`,
/// `un`,
/// `uni`),
/// `dedupe`,
/// `import`,
/// `link` (`ln`),
/// `unlink` (`dislink`),
/// `ci`
/// (`clean-install`,
/// `ic`,
/// `install-clean`),
/// and `pipeline`,
/// whose first step is a frozen install of the versions the manifests name.
/// `fetch`,
/// `prune`,
/// `deploy` and the read-only commands read the lockfile or
/// the installed tree,
/// not the specifiers,
/// so a warning there would not make sense.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const INSTALL_CLASS_VERBS = ['add', 'install', 'i', ...] as const;
/// ```
pub const INSTALL_CLASS_VERBS: [&str; 24] = [
    "add",
    "install",
    "i",
    "install-test",
    "it",
    "update",
    "up",
    "upgrade",
    "remove",
    "rm",
    "uninstall",
    "un",
    "uni",
    "dedupe",
    "import",
    "link",
    "ln",
    "unlink",
    "dislink",
    "ci",
    "clean-install",
    "ic",
    "install-clean",
    "pipeline",
];

/// What:
/// `pub const MANIFEST_EDITING_VERBS: [&str; 4] = [...]` is the fixed list of pnpm commands,
/// with their aliases,
/// that write the `package.json` of the project they run in without resolving the versions it names.
/// A fixed-size array (sibling:
/// `Vec<&str>`) because the list never grows at run time.
/// Why:
/// Read from `pnpm --help` of pnpm 12.29.0:
/// `pkg` ("Manages your package.json"),
/// `set-script` (`ss`),
/// and `patch-commit`,
/// which records the patch it generated in the manifest.
/// The owner chose these three (issue 6758 follow-up,
/// `doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`):
/// a manifest changes before the commit the catalog policy would refuse,
/// so the warning is worth its scan at the moment of the edit,
/// as it is at the moment of an install.
/// A command that writes a manifest and is not on this list stays out until the owner names it,
/// because each one is a change of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MANIFEST_EDITING_VERBS = ['pkg', 'set-script', 'ss', 'patch-commit'] as const;
/// ```
pub const MANIFEST_EDITING_VERBS: [&str; 4] = ["pkg", "set-script", "ss", "patch-commit"];

/// The commands that run another command over every project:
/// `pnpm recursive install` is an install,
/// so the word after
/// one of these is the verb.
pub const RECURSIVE_VERBS: [&str; 3] = ["recursive", "multi", "m"];

/// What:
/// `pub const VALUE_OPTIONS: [&str; 20] = [...]` lists the pnpm options that take the next argument as their value.
/// Why:
/// The verb is the first word that is not an option,
/// so the value of `--dir x` or `--filter y` must not be mistaken for it.
/// Read from `pnpm --help` of pnpm 12.29.0;
/// an option written `--name=value` is one word and needs no entry.
/// A new pnpm
/// option that takes a value must be added here (the same rule `mpm-shadow` keeps for mpm).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const VALUE_OPTIONS = ['--dir', '-C', '--filter', '-F', ...] as const;
/// ```
pub const VALUE_OPTIONS: [&str; 20] = [
    "--env-file",
    "-C",
    "--dir",
    "--store-dir",
    "--state-dir",
    "--npmrc-auth-file",
    "--userconfig",
    "--workspace-packages",
    "--registry",
    "--https-proxy",
    "--http-proxy",
    "--no-proxy",
    "--reporter",
    "--loglevel",
    "-F",
    "--filter",
    "--filter-prod",
    "--test-pattern",
    "--changed-files-ignore-pattern",
    "--workspace-concurrency",
];

/// A word anywhere before `--` that makes pnpm print help or its version and stop,
/// so nothing is installed.
pub const HELP_OR_VERSION_WORDS: [&str; 4] = ["--help", "-h", "--version", "-v"];

/// What:
/// The parts of a command line the advisory needs,
/// borrowed from pnpm's original arguments.
/// Why:
/// Only pnpm changes directories.
/// The shadow needs the same starting point for its scan,
/// even when the option follows the verb or the path contains bytes outside UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { verb?: string; directory?: Buffer; helpOrVersion: boolean };
/// ```
#[derive(Default)]
struct Invocation<'a> {
    /// Command word after any recursive prefix and outside option values.
    /// A missing verb leaves the request to pnpm.
    verb: Option<&'a OsStr>,
    /// The sole directory argument.
    /// An empty or repeated directory makes the whole invocation ambiguous.
    /// Preserve its bytes so a non-UTF-8 path selects the same workspace for both programs.
    directory: Option<&'a OsStr>,
    /// Help and version requests leave dependencies alone and need no advisory scan.
    help_or_version: bool,
}

/// What:
/// Read a short option taking a value,
/// including a group such as `-rC../app`.
/// Why:
/// The first value option owns the rest of the word.
/// In `-F-Capp` the filter is `-Capp`.
/// An empty tail means the value follows in a separate word.
/// An explicit equals sign stays
/// until the caller can distinguish a missing argument from an explicitly empty value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortValue(word: Buffer): { option: 'C' | 'F'; tail: Buffer } | undefined
/// ```
fn short_value(word: &[u8]) -> Option<(u8, &[u8])> {
    let mut tail = word.strip_prefix(b"-")?;
    while let Some((&flag, rest)) = tail.split_first() {
        match flag {
            b'C' | b'F' => return Some((flag, rest)),
            b'r' | b'w' | b'y' => tail = rest,
            _ => return None,
        }
    }
    return None;
}

/// What:
/// Read the verb and pnpm's directory in a single walk up to the script separator.
/// Why:
/// pnpm accepts `--dir` anywhere on either side of the verb,
/// but only once.
/// A missing or repeated directory leaves no reliable workspace.
/// pnpm diagnoses its own arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invocation(args: Buffer[]): Invocation | undefined
/// ```
fn invocation(arguments: &[OsString]) -> Option<Invocation<'_>> {
    let mut result = Invocation::default();
    let mut recursive = false;
    let mut words = arguments
        .iter()
        .map(OsString::as_os_str)
        .take_while(|word| return *word != "--");
    while let Some(word) = words.next() {
        let bytes = word.as_bytes();
        let text = word.to_str();
        if text.is_some_and(|name| return HELP_OR_VERSION_WORDS.contains(&name)) {
            result.help_or_version = true;
            continue;
        }
        let directory = if word == "--dir" {
            words.next()?
        } else if let Some(value) = bytes.strip_prefix(b"--dir=") {
            OsStr::from_bytes(value)
        } else if let Some((flag, tail)) = short_value(bytes) {
            let value = if tail.is_empty() {
                words.next()?
            } else {
                OsStr::from_bytes(tail.strip_prefix(b"=").unwrap_or(tail))
            };
            if flag == b'F' {
                continue;
            }
            value
        } else {
            if text.is_some_and(|name| return VALUE_OPTIONS.contains(&name)) {
                words.next()?;
            } else if result.verb.is_none() && !bytes.starts_with(b"-") {
                if !recursive && text.is_some_and(|name| return RECURSIVE_VERBS.contains(&name)) {
                    recursive = true;
                } else {
                    result.verb = Some(word);
                }
            }
            continue;
        };
        if directory.is_empty() || result.directory.is_some() {
            return None;
        }
        result.directory = Some(directory);
    }
    return Some(result);
}

/// What:
/// `pub fn find_verb(arguments: &[OsString]) -> Option<String>` returns the command word:
/// the first word that is not an
/// option or an option's value,
/// looking through one `recursive` word.
/// Why:
/// `pnpm --filter app add zod` and `pnpm -C ../x install` have the verb after options;
/// `None` means there is none
/// (`pnpm` alone,
/// or only options).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findVerb(args: string[]): string | undefined
/// ```
pub fn find_verb(arguments: &[OsString]) -> Option<String> {
    return Some(invocation(arguments)?.verb?.to_string_lossy().into_owned());
}

/// What:
/// `pub fn is_checked_verb(verb: &str) -> bool` says whether a command word earns the manifest scan and its warning.
/// Why:
/// Two lists answer it:
/// the install-class verbs and the manifest-editing verbs.
/// Every caller asks the one question,
/// so the question is asked of one function that both lists cannot drift out of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isCheckedVerb(verb: string): boolean {
///   return INSTALL_CLASS_VERBS.includes(verb) || MANIFEST_EDITING_VERBS.includes(verb);
/// }
/// ```
pub fn is_checked_verb(verb: &str) -> bool {
    return INSTALL_CLASS_VERBS.contains(&verb) || MANIFEST_EDITING_VERBS.contains(&verb);
}

/// The arguments alone decide whether an advisory belongs to this command.
/// Only a caller that needs the scan touches the file system.
pub fn warning_makes_sense(arguments: &[OsString]) -> bool {
    return checked_invocation(arguments).is_some();
}

/// Keep the public command test and the shim's choice of workspace on the same reading.
fn checked_invocation(arguments: &[OsString]) -> Option<Invocation<'_>> {
    let command = invocation(arguments)?;
    if command.help_or_version || !is_checked_verb(command.verb?.to_str()?) {
        return None;
    }
    return Some(command);
}

/// What:
/// Resolve the starting directory for a checked command using the path pnpm acts on.
/// Why:
/// Searching upward from a symlink's parent can otherwise cross into the wrong workspace.
/// If pnpm cannot enter that directory,
/// leave the error to pnpm and skip the advisory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function warningStart(args: Buffer[]): Path | undefined
/// ```
pub(crate) fn warning_start(arguments: &[OsString]) -> Option<PathBuf> {
    let command = checked_invocation(arguments)?;
    let Some(directory) = command.directory else {
        return std::env::current_dir().ok();
    };
    let resolved = std::fs::canonicalize(directory).ok()?;
    return resolved.is_dir().then_some(resolved);
}
