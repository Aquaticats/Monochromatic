//! What:
//! Mechanism A,
//! toolchain-keyed build folders:
//! for a host cargo run the shadow sets `CARGO_BUILD_BUILD_DIR` to
//! `<base>/toolchain/<toolchain>/<xx>/<14 hex>` for the child cargo only,
//! and leaves a ledger file in it naming the workspace.
//! Why:
//! A nightly update dirties every unit of a build folder in place and Cargo never removes the old ones
//! (`doc/planning/lean-build-dirs.md`,
//! option A),
//! so the first build under a new toolchain loses nothing by starting in a fresh folder,
//! and retiring a toolchain is removing a directory.
//! The environment variable is used verbatim by Cargo,
//! so the workspace key is computed here (SHA-256 of the canonical workspace root,
//! the same shard and hash shape as `{workspace-path-hash}`).
//! The base is the part of the user's `build.build-dir` before `{workspace-path-hash}` in `$CARGO_HOME/config.toml`;
//! with no such setting,
//! with an explicit `CARGO_BUILD_BUILD_DIR`,
//! or with no known toolchain,
//! the shadow sets nothing.
//! Runs that bypass the shadow (an IDE launching Cargo itself) keep the user's setting and are covered by mechanisms B to F.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function keyedBuildDirectory(base: string, toolchain: string, root: string): string
//! ```

/// Arguments,
/// files and paths.
use std::{
    ffi::OsString,
    fs,
    os::unix::ffi::OsStrExt,
    path::{
        Path,
        PathBuf,
    },
    process::Command,
};

/// Named reads of paths and text:
/// a ledger and the person's Cargo configuration are read the way every other name here is.
use crate::lean_text::{
    read_regular_text,
    read_small_text,
};
/// Import the call that sets a file's times.
/// What:
///     `rustix` is a library of safe wrappers around the system calls of Unix.
///     `utimensat` sets the times of the file a path names,
///     `Timestamps` and `Timespec` carry them,
///     `UTIME_NOW` asks for the kernel's present time,
///     `CWD` and `AtFlags` say how the path is read.
/// Why:
///     The mark of a build takes the kernel's own time,
///     which is the clock every other file time comes from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { utimesSync } from 'node:fs';
/// ```
use rustix::fs::{
    AtFlags,
    CWD,
    Timespec,
    Timestamps,
    UTIME_NOW,
    utimensat,
};
/// The digest that keys a workspace.
use sha2::{
    Digest,
    Sha256,
};
/// The reader of `config.toml`.
use toml_edit::DocumentMut;

/// The Cargo variable the shadow sets for the child only.
pub const BUILD_DIR_VARIABLE: &str = "CARGO_BUILD_BUILD_DIR";

/// The directory under the base that holds the keyed folders.
pub const KEYED_DIRECTORY: &str = "toolchain";

/// The ledger file inside a keyed folder:
/// the workspace root it was made for.
pub const LEDGER_FILE: &str = ".cargo-shadow-workspace";

/// The most bytes of a ledger that are read.
/// Why:
/// A ledger is one line naming one workspace root,
/// and a path on Linux is at most 4096 bytes (`PATH_MAX` file and path names,
/// `limits.h`),
/// so twice that is longer than any ledger this tool writes and small enough that a file of another kind is rejected
/// rather than read.
pub(crate) const LEDGER_BYTES: usize = 8_192;

/// The template token the base is cut at.
const HASH_TOKEN: &str = "{workspace-path-hash}";

/// The number of hexadecimal digits of the shard directory.
const SHARD_LENGTH: usize = 2;

/// The number of hexadecimal digits of the workspace directory.
const KEY_LENGTH: usize = 14;

/// What:
/// `pub fn base_of_template(template: &str) -> Option<PathBuf>` is the directory a `build.build-dir` template starts with,
/// when the template ends with the workspace hash.
/// Why:
/// `/var/mnt/encrypted/cargo-build/{workspace-path-hash}` has the base `/var/mnt/encrypted/cargo-build`.
/// A template with another variable in the base,
/// a relative base,
/// or text after the token is not one the shadow keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const baseOfTemplate = (t: string): string | undefined => t.endsWith('/{workspace-path-hash}') && !t.slice(0, -21).includes('{') && t.startsWith('/') ? t.slice(0, -21) : undefined;
/// ```
pub fn base_of_template(template: &str) -> Option<PathBuf> {
    let base: &str = template.strip_suffix(HASH_TOKEN)?.trim_end_matches('/');
    if base.is_empty() || base.contains('{') || !base.starts_with('/') {
        return None;
    }
    return Some(PathBuf::from(base));
}

/// What:
/// `pub fn configured_base(cargo_home: &Path) -> Option<PathBuf>` reads `build.build-dir` from the user's Cargo configuration
/// and returns its base.
/// Why:
/// The base is where the user already keeps build folders.
/// The configuration is a file a person writes and a tool may have left a pipe at,
/// so it is opened by the rule that never waits and a name that cannot be read that way is no base at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function configuredBase(cargoHome: string): string | undefined
/// ```
pub fn configured_base(cargo_home: &Path) -> Option<PathBuf> {
    for name in ["config.toml", "config"] {
        let Ok(text) = read_regular_text(&cargo_home.join(name)) else {
            continue;
        };
        let Ok(document) = text.parse::<DocumentMut>() else {
            return None;
        };
        let template: &str = document.get("build")?.get("build-dir")?.as_str()?;
        return base_of_template(template);
    }
    return None;
}

/// What:
/// `pub fn toolchain_of(arguments: &[OsString], variable: Option<&str>) -> Option<String>` is the toolchain a cargo run uses,
/// from a leading `+toolchain` argument or `RUSTUP_TOOLCHAIN`.
/// Why:
/// Both are how rustup picks the toolchain.
/// A name that is not a single plain path segment is not used as a folder name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function toolchainOf(args: string[], variable?: string): string | undefined
/// ```
pub fn toolchain_of(
    arguments: &[OsString],
    variable: Option<&str>,
) -> Option<String> {
    let mut chosen: Option<String> = variable.map(str::to_string);
    let first: Option<&str> = arguments.first().and_then(|word| return word.to_str());
    if let Some(text) = first
        && let Some(name) = text.strip_prefix('+')
    {
        chosen = Some(name.to_string());
    }
    let name: String = chosen?;
    let mut plain: bool = !name.is_empty() && !name.starts_with('.');
    for character in name.chars() {
        if !(character.is_ascii_alphanumeric() || "-_.".contains(character)) {
            plain = false;
        }
    }
    return if plain { Some(name) } else { None };
}

/// What:
/// `pub fn workspace_key(root: &Path) -> (String, String)` is the shard and the key of a workspace root.
/// Why:
/// SHA-256 of the root's bytes gives a stable name of the same shape as Cargo's template.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const workspaceKey = (root: string) => { const hex = sha256(root).toString('hex'); return [hex.slice(0, 2), hex.slice(2, 16)]; };
/// ```
pub fn workspace_key(root: &Path) -> (String, String) {
    let digest = Sha256::digest(root.as_os_str().as_bytes());
    let hex = crate::verify::hex(&digest[..(SHARD_LENGTH + KEY_LENGTH) / 2]);
    return (
        hex[..SHARD_LENGTH].to_string(),
        hex[SHARD_LENGTH..SHARD_LENGTH + KEY_LENGTH].to_string(),
    );
}

/// What:
/// `pub fn keyed_build_dir(base: &Path, toolchain: &str, root: &Path) -> PathBuf` is the folder of a workspace under a toolchain.
/// Why:
/// Retiring the toolchain is removing `<base>/toolchain/<toolchain>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const keyedBuildDir = (base: string, toolchain: string, root: string): string => join(base, 'toolchain', toolchain, ...workspaceKey(root));
/// ```
pub fn keyed_build_dir(
    base: &Path,
    toolchain: &str,
    root: &Path,
) -> PathBuf {
    let (shard, key) = workspace_key(root);
    return base
        .join(KEYED_DIRECTORY)
        .join(toolchain)
        .join(shard)
        .join(key);
}

/// What:
/// `pub fn leave_ledger(folder: &Path, root: &Path)` writes the ledger file of a keyed folder unless it already names this
/// workspace.
/// The root is written as it is,
/// a space at either end of its name included,
/// because the ledger is read back as it was written.
/// Why:
/// Mechanism C removes a folder only when the workspace it names is gone,
/// and the ledger is the only record of it.
/// Any deletion inside the build folder can take the ledger,
/// the one the owner allowed and suspended on 2026-11-28 among others,
/// so a ledger that is gone,
/// empty,
/// or left by a workspace other than the one this folder is keyed for is written again by the next cargo run through the
/// shadow,
/// and a folder whose ledger already names this workspace keeps it (Medium A of the alpha.20 read).
/// The write is skipped when the record is right,
/// so a cargo run costs one small read where it used to cost one `stat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leaveLedger(folder: string, root: string): void {
///   if (readLedger(folder) === root) return;
///   if (mkdtempSync) writeFileSync(join(folder, LEDGER_FILE), `${root}\n`);
/// }
/// ```
pub fn leave_ledger(
    folder: &Path,
    root: &Path,
) {
    let ledger: PathBuf = folder.join(LEDGER_FILE);
    // What: `read_ledger(folder).as_deref() == Some(root)` asks whether the record already names this workspace.
    // Why: only that answer may skip the write, because every other value is evidence Mechanism C cannot use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readLedger(folder) === root) return;
    // ```
    if read_ledger(folder).as_deref() == Some(root) {
        return;
    }
    if fs::create_dir_all(folder).is_ok() {
        // What: the first line is the workspace; a second names the checkout it lies in, when there is one.
        // `if let Some(..)` runs only then, and `push_str` appends.
        // Why: a folder goes before its day only when that checkout is gone, and a package missing from a checkout
        // that stands costs no build folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let text = `${root}\n`; const checkout = checkoutAbove(root); if (checkout) text += `${checkout}\n`
        // ```
        let mut text: String = format!("{}\n", root.display());
        if let Some(checkout) = crate::lean_checkouts::checkout_above(root) {
            text.push_str(&format!("{}\n", checkout.display()));
        }
        let _ = fs::write(&ledger, text);
    }
}

/// What:
/// `pub fn ledger_checkout(folder: &Path, root: &Path) -> Option<PathBuf>` is the checkout the second line of a
/// ledger names,
/// when the workspace `root` lies in it.
/// A ledger with no second line,
/// one written before the shadow wrote it or for a workspace in no checkout,
/// answers nothing.
/// Why:
/// The cleanup asks whether that checkout is gone before it takes the folder early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function ledgerCheckout(folder: string, root: string): string | undefined
/// ```
pub fn ledger_checkout(
    folder: &Path,
    root: &Path,
) -> Option<PathBuf> {
    // `.ok()?` takes the text out of a successful read, and otherwise answers nothing.
    let text: String = read_small_text(&folder.join(LEDGER_FILE), LEDGER_BYTES).ok()?;
    // What: `lines().nth(1)?` is the second line, counted from 0, or nothing.
    // Why: the first line is the workspace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = text.split('\n')[1]; if (!line) return undefined
    // ```
    let checkout: PathBuf = PathBuf::from(text.lines().nth(1)?);
    // A line that does not hold the workspace is not believed.
    if !checkout.is_absolute() || !root.starts_with(&checkout) {
        return None;
    }
    return Some(checkout);
}

/// What one read of a keyed folder's ledger found.
/// Why:
/// The ledger is the only record of which workspace a keyed folder was made for,
/// so a ledger that is there and cannot be read is no record either:
/// read as a folder that was made before the shadow wrote one,
/// it fell to the bars meant for a tree nothing identifies
/// (Medium 4 of the alpha.23 read).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Ledger {
    /// There is no ledger at the folder's name.
    Absent,
    /// The ledger names a workspace root.
    Named(
        /// The root it names.
        PathBuf,
    ),
    /// The ledger is there and the pass could not read it as the record it is.
    Unread {
        /// The ledger file.
        file: PathBuf,
        /// Why it could not be read.
        why: String,
    },
}

/// What:
/// `pub fn read_ledger_answer(folder: &Path) -> Ledger` is what a keyed folder's ledger says:
/// the workspace root it names,
/// that there is none,
/// or that one is there and could not be read.
/// Why:
/// The toolchain pin read has to tell a folder that never had a record from one whose record it could not read,
/// because the first names no workspace and the second is a tree whose workspace the pass could not learn.
/// The read waits on nothing,
/// takes a regular file only,
/// and stops at the length no ledger exceeds,
/// as `read_ledger` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const readLedgerAnswer = (folder: string): Ledger => { try { const text = readSmallText(join(folder, LEDGER_FILE), LEDGER_BYTES); const line = text.split('\n')[0]; if (line.trim() === '') return { unread: { file: join(folder, LEDGER_FILE), why: 'it holds no line naming a workspace' } }; return { named: line }; } catch (error) { if (error.code !== 'ENOENT') return { unread: { file: join(folder, LEDGER_FILE), why: String(error) } }; const entry = lstatSync(join(folder, LEDGER_FILE), { throwIfNoEntry: false }); return entry === undefined ? { absent: true } : { unread: { file: join(folder, LEDGER_FILE), why: 'no file is there at the name, and an entry is' } }; } };
/// ```
pub fn read_ledger_answer(folder: &Path) -> Ledger {
    let path: PathBuf = folder.join(LEDGER_FILE);
    let text: String = match read_small_text(&path, LEDGER_BYTES) {
        Ok(found) => found,
        // What: `io::ErrorKind::NotFound` from the read is asked again with `fs::symlink_metadata`, which follows no link.
        // Why: the read follows a link, so a link that names nothing answers as a name that is not there; the record is there, and
        // a ledger nothing could read is no evidence that the workspace is gone
        // (Medium 3 of the second-pass read of `0.1.5-alpha.24`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.kind === 'NotFound') return symlinkMetadataMissing(path) ? { absent: true } : { unread: { file: path, why: 'it is a link that names nothing' } };
        // ```
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return match fs::symlink_metadata(&path) {
                Err(also_missing) if also_missing.kind() == std::io::ErrorKind::NotFound => {
                    Ledger::Absent
                }
                Ok(entry) => Ledger::Unread {
                    // What: `entry.file_type().is_symlink()` says whether the entry at the name is a link rather than a file.
                    // Why: the sentence a person reads says which state the name is in, and a link that names nothing and a file
                    // that vanished between two calls are both a record that is there and could not be read.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // why: entry.isSymbolicLink() ? 'it is a symbolic link that names nothing' : 'no file was read at it',
                    // ```
                    file: path,
                    why: if entry.file_type().is_symlink() {
                        String::from("it is a symbolic link that names nothing")
                    } else {
                        String::from("no file was read at it, and an entry is there")
                    },
                },
                Err(denied) => Ledger::Unread {
                    file: path,
                    why: denied.to_string(),
                },
            };
        }
        Err(error) => {
            return Ledger::Unread {
                file: path,
                why: error.to_string(),
            };
        }
    };
    // What: `text.lines().next()?` is the line as it is written, and `str::lines` takes off a line ending and nothing else.
    // Why: this tool writes the root and one newline, so whitespace inside the line is part of the root:
    // trimming it turned the ledger of a workspace whose name ends in a space into a record of a name that is not there, and the tree
    // was removed though its workspace exists (Low 12 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = text.split('\n')[0].replace(/\r$/, '');
    // ```
    let Some(line) = text.lines().next() else {
        return Ledger::Unread {
            file: path,
            why: String::from("it holds no line naming a workspace"),
        };
    };
    if line.trim().is_empty() {
        return Ledger::Unread {
            file: path,
            why: String::from("its line names no workspace"),
        };
    }
    let exact: PathBuf = PathBuf::from(line);
    if !line.starts_with(char::is_whitespace) && !line.ends_with(char::is_whitespace) {
        return Ledger::Named(exact);
    }
    // What: a line with whitespace at either end is read both ways, and the reading that names a directory on disk wins.
    // Why: a person or another tool may have written the root with spaces around it, and such a ledger still names its workspace;
    // the exact reading wins when it names one, which is the case a workspace name really holds the space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = line.trim();
    // return existsSync(trimmed) && !existsSync(line) ? { named: trimmed } : { named: line };
    // ```
    let trimmed: PathBuf = PathBuf::from(line.trim());
    if trimmed.exists() && !exact.exists() {
        return Ledger::Named(trimmed);
    }
    return Ledger::Named(exact);
}

/// What:
/// `pub fn read_ledger(folder: &Path) -> Option<PathBuf>` is the workspace root a keyed folder was made for.
/// Why:
/// The pin read reads a tree's ledger,
/// and that read must answer at once:
/// a ledger that is a pipe with no writer would otherwise hold the pass until a writer arrived,
/// which nothing promises to do,
/// so the read waits on nothing,
/// takes a regular file only,
/// and stops at the length no ledger exceeds.
/// A ledger that is there and could not be read answers nothing here;
/// `read_ledger_answer` is the reading that tells that apart from a folder with no ledger at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const readLedger = (folder: string): string | undefined => { const found = readLedgerAnswer(folder); return 'named' in found ? found.named : undefined; };
/// ```
pub fn read_ledger(folder: &Path) -> Option<PathBuf> {
    return match read_ledger_answer(folder) {
        Ledger::Named(root) => Some(root),
        Ledger::Absent
        | Ledger::Unread {
            ..
        } => None,
    };
}

/// The Cargo subcommands that compile nothing,
/// so starting one is no build of the folder.
/// Why:
/// Tools ask `cargo metadata` of many workspaces;
/// marking those would keep folders nobody builds in.
/// A subcommand this list does not know counts as a build,
/// which keeps a folder rather than losing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_BUILDING_VERBS = ['metadata', 'tree', 'fmt', /* ... */];
/// ```
const NOT_BUILDING_VERBS: [&str; 20] = [
    "add",
    "clean",
    "config",
    "fetch",
    "fmt",
    "generate-lockfile",
    "help",
    "init",
    "locate-project",
    "metadata",
    "new",
    "pkgid",
    "remove",
    "rm",
    "search",
    "tree",
    "update",
    "vendor",
    "verify-project",
    "version",
];

/// What:
/// `pub(crate) fn may_compile(arguments: &[OsString]) -> bool` says whether the words name a subcommand that
/// may compile.
/// Why:
/// The mark of a build and the record of a workspace both follow only such a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mayCompile = (args: string[]): boolean => !NOT_BUILDING_VERBS.includes(findVerb(args) ?? 'help')
/// ```
pub(crate) fn may_compile(arguments: &[OsString]) -> bool {
    // A help or version word before `--` makes cargo print and stop, which builds nothing.
    if crate::verb::words_before_double_dash(arguments)
        .iter()
        .any(|word| return crate::verb::HELP_OR_VERSION_WORDS.contains(&word.as_str()))
    {
        return false;
    }
    // What: `let Some(verb) = ... else` takes the subcommand out of the words, or answers no when there is none.
    // Why: `cargo` with no subcommand builds nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verb = findVerb(args); if (verb === undefined) return false
    // ```
    let Some(verb): Option<String> = crate::verb::find_verb(arguments) else {
        return false;
    };
    // With no `;` the value is what the function returns; `!` negates and `as_str()` borrows the text.
    return !NOT_BUILDING_VERBS.contains(&verb.as_str());
}

/// What:
/// `pub fn mark_built(folder: &Path, arguments: &[OsString])` sets the modification time of the folder's ledger to now
/// when the words name a subcommand that may compile.
/// Why:
/// Cargo writes nothing when a build finds everything fresh,
/// so this is the mark the cleanup reads to see that the folder was built today.
/// A folder whose mark cannot be set is judged by its other times,
/// and Cargo starts all the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markBuilt(folder: string, args: string[]): void
/// ```
pub fn mark_built(
    folder: &Path,
    arguments: &[OsString],
) {
    // A command that compiles nothing is no build of the folder.
    if !may_compile(arguments) {
        return;
    }
    let ledger: PathBuf = folder.join(LEDGER_FILE);
    // What: `utimensat` is the system call that sets a file's access and modification times.
    // `UTIME_NOW` in the nanosecond field asks the kernel to write its own present time,
    // `SYMLINK_NOFOLLOW` never follows a link,
    // `CWD` is where a relative path would start,
    // and `let _ =` drops the answer.
    // Why: Cargo writes nothing when a build finds everything fresh,
    // so this is the mark the cleanup reads to see that the folder was built today.
    // A folder whose mark cannot be set is judged by its other times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { utimesSync(ledger, 'now', 'now') } catch {}
    // ```
    let now: Timespec = Timespec {
        tv_sec: 0,
        tv_nsec: UTIME_NOW,
    };
    let _ = utimensat(
        CWD,
        &ledger,
        &Timestamps {
            last_access: now,
            last_modification: now,
        },
        AtFlags::SYMLINK_NOFOLLOW,
    );
}

/// What:
/// `pub fn apply_keyed_build_dir(command: &mut Command, arguments: &[OsString], working_directory: &Path)` sets the keyed build
/// folder in the environment of the child cargo when every condition holds,
/// and leaves the ledger.
/// Why:
/// It is the only change the shadow makes to the child's environment for mechanism A.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function applyKeyedBuildDir(command: Command, args: string[], cwd: string): void
/// ```
pub fn apply_keyed_build_dir(
    command: &mut Command,
    arguments: &[OsString],
    working_directory: &Path,
    cargo_program: &Path,
) {
    if std::env::var_os(BUILD_DIR_VARIABLE).is_some() {
        return;
    }
    let cargo_home: PathBuf = match std::env::var_os("CARGO_HOME") {
        Some(home) => PathBuf::from(home),
        None => match std::env::var_os("HOME") {
            Some(home) => PathBuf::from(home).join(".cargo"),
            None => return,
        },
    };
    let Some(base) = configured_base(&cargo_home) else {
        return;
    };
    let variable: Option<String> = std::env::var("RUSTUP_TOOLCHAIN").ok();
    let Some(toolchain) = toolchain_of(arguments, variable.as_deref()) else {
        // With no toolchain Cargo names the folder itself, and the shadow only records whose it is.
        crate::lean_cargo_folder::note_cargo_folder(&base, arguments, working_directory);
        return;
    };
    let start: PathBuf = crate::shadow_step::start_dir(arguments, working_directory);
    let Some(found) = crate::workspace::find_cargo_root(&start) else {
        return;
    };
    let Ok(root) = fs::canonicalize(found) else {
        return;
    };
    let folder: PathBuf = keyed_build_dir(&base, &toolchain, &root);
    // A linked worktree's missing build folder is filled from the main checkout before Cargo runs,
    // and a folder a newer worktree found at its reused path has the workspace's own crates cleaned out,
    // for a command that builds only; one look at the folder plus one at the worktree and its ledger is what an
    // ordinary call costs.
    #[cfg(target_os = "linux")]
    if may_compile(arguments) {
        if folder.exists() {
            crate::copying_the_build_folder::clean_own_members_for_a_newer_worktree(
                cargo_program,
                &root,
                &folder,
                arguments,
            );
        } else {
            crate::copying_the_build_folder::fill_from_main_checkout(
                cargo_program,
                &root,
                &base,
                &toolchain,
                &folder,
            );
        }
    }
    leave_ledger(&folder, &root);
    mark_built(&folder, arguments);
    command.env(BUILD_DIR_VARIABLE, &folder);
}

/// The tests of the toolchain-keyed build folder.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_keyed_folder_tests.rs"]
mod lean_keyed_folder_tests;
