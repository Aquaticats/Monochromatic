//! What this computer says it can mount,
//! asked of the computer itself:
//! the rows of `/etc/fstab`,
//! systemd's mount unit files and the ZFS datasets and pools.
//!
//! An answer that could not be had is an `Err`,
//! and a caller that gets one forgets nothing.

/// What:
///     `BTreeSet<T>` is TypeScript's `Set<T>` kept in sorted order (its siblings are `HashSet`,
///     unordered,
///     and `Vec`,
///     a list).
/// Why:
///     The names of pools are asked about one at a time and never twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set<string>()
/// ```
use std::collections::BTreeSet;
/// What:
///     `OsStringExt` adds `OsString::from_vec` on Unix:
///     a path name made of raw bytes.
/// Why:
///     A unit name escapes single bytes,
///     which need not be text on their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(bytes)
/// ```
use std::os::unix::ffi::OsStringExt;
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one (the pair is like `&str` and `String`).
/// Why:
///     Every answer here is a list of folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Command` builds a program to start and `Output` is what it printed and how it ended.
/// Why:
///     ZFS is asked by running `zfs list`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync, type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// The bounded child runner of this crate.
/// What:
///     `output_within` runs one command with a deadline and `Bound` names the deadline and the words of a timeout.
/// Why:
///     A pool that stopped answering must not hold the pass for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputWithin, type Bound } from '../bounded-run';
/// ```
use crate::bounded_run::{
    Bound,
    output_within,
};

/// The folders systemd loads system units from,
/// in the list of `systemd.unit(5)` (systemd 261),
/// "Table 1".
/// A generated unit (from `/etc/fstab` or from ZFS's list cache) is in one of the `generator` folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNIT_FOLDERS: readonly string[] = [...];
/// ```
#[cfg(not(test))]
const UNIT_FOLDERS: [&str; 12] = [
    "/etc/systemd/system.control",
    "/run/systemd/system.control",
    "/run/systemd/transient",
    "/run/systemd/generator.early",
    "/etc/systemd/system",
    "/etc/systemd/system.attached",
    "/run/systemd/system",
    "/run/systemd/system.attached",
    "/run/systemd/generator",
    "/usr/local/lib/systemd/system",
    "/usr/lib/systemd/system",
    "/run/systemd/generator.late",
];

/// What:
///     `struct Declarations` is every answer that was had:
///     the folders something declares a mount at,
///     and the ZFS pools imported now.
///     `Vec<PathBuf>` is an owned,
///     growable list of paths (`&[PathBuf]` would only borrow one).
/// Why:
///     The rule that forgets a mount point reads the answers together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Declarations = { folders: string[]; pools: Set<string> };
/// ```
#[derive(Clone, Debug, Default)]
pub(super) struct Declarations {
    /// The folders a row of the register,
    /// a unit or a dataset that can be mounted names.
    pub(super) folders: Vec<PathBuf>,
    /// The ZFS pools that are imported now,
    /// by name.
    pub(super) pools: BTreeSet<String>,
}

/// What:
///     `Result<Declarations, String>` is either the answers (`Ok`) or why one could not be had (`Err`),
///     TypeScript's value-or-thrown-error made into a value.
/// Why:
///     A question with no answer keeps every mount point,
///     so the reason travels to the line that says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = Declarations | { unanswered: string };
/// ```
pub(super) type Answer = Result<Declarations, String>;

/// What:
///     `fn ask_this_computer` asks the three sources.
///     `declared_rows` is what `/etc/fstab` names,
///     already read by the caller.
/// Why:
///     One function is what a real pass hands to the rule,
///     and a test hands it a stand-in instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askThisComputer(declaredRows: Rows): Answer
/// ```
pub(super) fn ask_this_computer(declared_rows: Result<Vec<PathBuf>, String>) -> Answer {
    // What: `#[cfg(test)]` compiles this block only into the unit tests, where it answers that nothing was asked.
    // Why: a unit test must not run `zfs` on the machine it runs on. A test that wants answers hands in its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (import.meta.vitest) return { unanswered: '...' };
    // ```
    #[cfg(test)]
    {
        drop(declared_rows);
        return Err(String::from("a unit test asks this computer nothing"));
    }
    #[cfg(not(test))]
    {
        // What: `?` returns the `Err` to the caller at once and otherwise gives the value inside `Ok`.
        // Why: one source with no answer leaves the whole answer open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let folders = declaredRows(); // throws
        // ```
        let mut folders: Vec<PathBuf> = declared_rows?;
        // `&` lends the list of unit folders, and `?` passes a failure on.
        folders.extend(unit_mount_points(&UNIT_FOLDERS.map(PathBuf::from))?);
        // Asks ZFS, with the program found on `PATH` and the kernel module's folder as they are on this computer.
        let zfs: Declarations = ask_zfs(
            &std::env::var_os("PATH").unwrap_or_default(),
            Path::new("/sys/module/zfs"),
        )?;
        // Adds the datasets' folders to the others.
        folders.extend(zfs.folders);
        // `Ok(...)` is the success case, and with no `;` it is the value returned.
        return Ok(Declarations {
            folders,
            pools: zfs.pools,
        });
    }
}

/// What:
///     `fn unit_mount_points` is every folder a `.mount` or `.automount` unit file in these folders is for.
///     `&[PathBuf]` borrows a list.
/// Why:
///     systemd requires a mount unit to be named after its mount point (`systemd.mount(5)`),
///     so the names are enough and no service manager is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitMountPoints(unitFolders: string[]): string[]
/// ```
pub(super) fn unit_mount_points(unit_folders: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    // `Vec::new()` is an empty list; `mut` lets it grow.
    let mut found: Vec<PathBuf> = Vec::new();
    for folder in unit_folders {
        // What: `match` picks a branch by what `read_dir` answered. `Err(error) if ...` is an error that passes a test.
        // Why: a folder that is not there declares nothing, and any other failure is a question with no answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { entries = readdirSync(folder) } catch (e) { if (e.code === 'ENOENT') continue; throw e }
        // ```
        let entries: std::fs::ReadDir = match std::fs::read_dir(folder) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("{}: {error}", folder.display())),
        };
        for entry in entries {
            // `match` takes the entry, or gives up with the error reworded.
            let name: std::ffi::OsString = match entry {
                Ok(listed) => listed.file_name(),
                Err(error) => return Err(format!("{}: {error}", folder.display())),
            };
            // `if let Some(point)` runs only when the name is a mount unit's.
            if let Some(point) = mount_point_of_unit_name(name.as_encoded_bytes()) {
                found.push(point);
            }
        }
    }
    return Ok(found);
}

/// What:
///     `fn escaped_byte` reads the two hexadecimal digits after `\x`,
///     or nothing when this is not an escape.
///     `u8` is one byte.
/// Why:
///     A unit name writes a space as `\x20`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const escapedByte = (rest: Uint8Array): number | undefined => ...;
/// ```
fn escaped_byte(rest: &[u8]) -> Option<u8> {
    // Each `?` returns nothing when its step does not fit; `..2` is the first two bytes.
    let digits: &[u8] = rest.strip_prefix(b"\\x")?.get(..2)?;
    // `ok()?` turns a refusal into nothing.
    let text: &str = std::str::from_utf8(digits).ok()?;
    // Base 16; `ok()` makes a refusal nothing, and with no `;` this is returned.
    return u8::from_str_radix(text, 16).ok();
}

/// What:
///     `fn mount_point_of_unit_name` turns `mnt-old\x20disk.mount` back into `/mnt/old disk`:
///     `-` stands for `/` and `\xNN`
///     for one byte (`systemd.unit(5)`,
///     "String Escaping for Inclusion in Unit Names").
///     `&[u8]` borrows raw bytes and `Option<PathBuf>` is a path or nothing.
/// Why:
///     The answer is compared with recorded paths,
///     not with unit names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountPointOfUnitName(name: Uint8Array): string | undefined
/// ```
pub(super) fn mount_point_of_unit_name(name: &[u8]) -> Option<PathBuf> {
    // `b".mount"` is text as bytes; `strip_suffix` answers the rest when the name ends so.
    let stem: &[u8] = if let Some(stem) = name.strip_suffix(b".mount") {
        stem
    } else {
        // `?` returns nothing when neither ending fits.
        name.strip_suffix(b".automount")?
    };
    // The path starts at the root; the unit for the root itself is named `-`.
    let mut path: Vec<u8> = vec![b'/'];
    if stem == b"-" {
        return Some(PathBuf::from("/"));
    }
    let mut index: usize = 0;
    // `usize` (not `u32`) is the type a list is indexed with.
    while index < stem.len() {
        // `stem[index..]` borrows the rest from here on.
        let rest: &[u8] = &stem[index..];
        // `match` below picks by whether an escape starts here.
        let escaped: Option<u8> = escaped_byte(rest);
        // `match` takes the escaped byte when there is one.
        match escaped {
            Some(byte) => {
                path.push(byte);
                index += 4;
            }
            None => {
                // `b'-'` is one byte; `if` used as a value picks what is pushed.
                path.push(if stem[index] == b'-' {
                    b'/'
                } else {
                    stem[index]
                });
                index += 1;
            }
        }
    }
    // `OsString::from_vec` takes the bytes as a path name, and `Some` says there is one.
    return Some(PathBuf::from(std::ffi::OsString::from_vec(path)));
}

/// What:
///     `fn the_zfs_program_is_on` looks for a file named `zfs` in the folders of a `PATH` value.
/// Why:
///     A missing program and a failing one mean different things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theZfsProgramIsOn = (path: string) => path.split(':').some((f) => isFile(join(f, 'zfs')));
/// ```
fn the_zfs_program_is_on(path_variable: &std::ffi::OsStr) -> bool {
    // `split_paths` cuts the value at its colons.
    for folder in std::env::split_paths(path_variable) {
        if folder.join("zfs").is_file() {
            return true;
        }
    }
    return false;
}

/// What:
///     `fn is_line_feed`,
///     `fn is_tab` and `fn is_slash` say whether one byte (`&u8` borrows it) is that character.
/// Why:
///     `split` takes such a question to know where to cut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: text.split('\n')
/// ```
fn is_line_feed(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// The question for the columns of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: text.split('\t')
/// ```
fn is_tab(byte: &u8) -> bool {
    return *byte == b'\t';
}

/// The question for the pieces of a dataset's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: text.split('/')
/// ```
fn is_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
///     `fn ask_zfs` answers the datasets and pools.
///     `path_variable` is the value of `PATH` (`&OsStr` borrows text that need
///     not be UTF-8) and `module` the folder the kernel shows while its ZFS module is loaded.
/// Why:
///     "There is no ZFS here" is an answer only when there is neither the program nor the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askZfs(pathVariable: string, module: string): Declarations
/// ```
pub(super) fn ask_zfs(
    path_variable: &std::ffi::OsStr,
    module: &Path,
) -> Answer {
    if !the_zfs_program_is_on(path_variable) {
        if module.exists() {
            return Err(String::from(
                "the ZFS kernel module is loaded and no zfs program is on PATH",
            ));
        }
        // `Declarations::default()` is the empty answer.
        return Ok(Declarations::default());
    }
    // The deadline of the question and the words of a timeout; 60 s is the bound this crate gives a question to a manager.
    let bound: Bound = Bound {
        limit: crate::lean_manager_commands::COMMAND_LIMIT,
        what: String::from("zfs list"),
        rerun: String::from("cargo-shadow lean run"),
    };
    // `args` are the words after the program. `-H` prints tab-separated columns with no heading (`zfs-list(8)`).
    return match output_within(
        Command::new("zfs").args([
            "list",
            "-H",
            "-t",
            "filesystem",
            "-o",
            "name,mountpoint,canmount",
        ]),
        None,
        &bound,
    ) {
        // `&output` lends what was printed to the reader of it.
        Ok(output) => datasets_named(&output),
        Err(error) => Err(format!("zfs list: {error}")),
    };
}

/// What:
///     `fn datasets_named` reads what `zfs list` printed:
///     one dataset to a line,
///     its name,
///     mount point and `canmount`.
/// Why:
///     A dataset that is not mounted,
///     also one whose key is not loaded,
///     is still listed,
///     so its folder stays declared.
///     One with `canmount=off` can never be mounted,
///     and `none` and `legacy` name no folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function datasetsNamed(output: SpawnSyncReturns<Buffer>): Declarations
/// ```
pub(super) fn datasets_named(output: &Output) -> Answer {
    if !output.status.success() {
        // `from_utf8_lossy` reads bytes as text, replacing what is not UTF-8.
        return Err(format!(
            "zfs list: {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    // `Default::default()` starts empty; `mut` lets it fill.
    let mut found: Declarations = Declarations::default();
    // `split` cuts at line feeds; the pieces are bytes, so a mount point keeps every byte it has.
    for line in output.stdout.split(is_line_feed) {
        if line.is_empty() {
            continue;
        }
        // `collect()` gathers the tab-separated columns into a list.
        let columns: Vec<&[u8]> = line.split(is_tab).collect();
        // `let [..] = columns.as_slice() else` takes exactly three columns or runs the other branch.
        let [name, point, can_mount] = columns.as_slice() else {
            return Err(String::from(
                "zfs list: a line does not hold a name, a mount point and canmount",
            ));
        };
        // The pool is the name up to its first `/`; `next` answers that piece, and a name always has one.
        let pool: &[u8] = name.split(is_slash).next().unwrap_or(name);
        // `insert` adds to the set; `into_owned` makes the text this set's own.
        found
            .pools
            .insert(String::from_utf8_lossy(pool).into_owned());
        // `*` reads through the borrow to compare the bytes.
        if *can_mount != b"off" && point.starts_with(b"/") {
            // `to_vec` copies the bytes into a path this list owns.
            found
                .folders
                .push(PathBuf::from(std::ffi::OsString::from_vec(point.to_vec())));
        }
    }
    return Ok(found);
}
