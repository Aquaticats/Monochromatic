//! What:
//! The one reading of the process table for this pass:
//! for every process,
//! the namespaces it stands in and whether it is a pause process of this account,
//! and every path the processes of this account refer to.
//! Why:
//! All of the judgement rests on one reading,
//! and a reading that could not be made whole answers no table at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readTable(env: PauseEnvironment, deadline: Deadline): Table // throws the reason
//! ```

/// The environment the reading is made in.
use super::PauseEnvironment;
/// The run's deadline.
use crate::lean_identity::Deadline;
/// The one listing of the process table,
/// which refuses a listing that broke off,
/// and the readers of a status text.
use crate::lean_proc_scan::{
    list_process_table,
    process_status::{
        real_uid_of,
        status_field,
    },
};
/// Whether a failed read means the process is gone.
use crate::lean_podman_cleanup::process_ended;
/// What:
///     `HashMap` and `HashSet` are the map and the set of the standard library.
/// Why:
///     Each user namespace is asked for its parents once,
///     and each path is kept once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()`, `new Set()`.
/// ```
use std::collections::{
    HashMap,
    HashSet,
};
/// What:
///     `fs` is the standard library's file system module.
/// Why:
///     The table is files and links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs'
/// ```
use std::fs;
/// What:
///     `OsStrExt` gives the bytes of a path on Unix.
/// Why:
///     A command line and a path are bytes,
///     not always text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Buffer.from(path)`
/// ```
use std::os::unix::ffi::OsStrExt;
/// What:
///     `MetadataExt` reads the device and inode numbers of a file.
/// Why:
///     They say whether two paths are one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `stats.dev`, `stats.ino`
/// ```
use std::os::unix::fs::MetadataExt;
/// What:
///     `Path` is a borrowed file system path and `PathBuf` an owned one.
/// Why:
///     The paths the processes refer to are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The names in a status file of the programs that may be,
/// or may be starting,
/// Podman's work.
/// Why:
/// Such a process whose namespaces cannot be read,
/// or that has not joined a namespace,
/// keeps everything.
const PODMAN_PROGRAM_NAMES: [&str; 5] = ["podman", "podman-remote", "buildah", "conmon", "catatonit"];

/// The programs whose command may join a namespace later,
/// by the name of their first argument.
const PODMAN_CLIENT_NAMES: [&str; 3] = ["podman", "podman-remote", "buildah"];

/// The name a pause process gives itself when no `catatonit` is installed (`do_pause` of Podman's `rootless_linux.c`).
const FALLBACK_PAUSE_NAME: &str = "podman pause";

/// The suffix `/proc` puts after the path of a file that was removed.
const DELETED_SUFFIX: &str = " (deleted)";

/// What a process is to this pass.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    /// Shown by its owner,
    /// program and arguments to be a pause process of this account.
    Pause,
    /// Named like one and not shown to be one.
    NamedLikeOne,
    /// Anything else.
    Other,
}

/// What:
///     `struct Process` is what was read of one process that the judgement needs.
/// Why:
///     The judgement reads no file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Process = { pid: number; name: string; kind: Kind; namespaces: string[]; sharesOwn: boolean; started: number | undefined }
/// ```
#[derive(Clone, Debug)]
pub(super) struct Process {
    /// The process number.
    pub(super) pid: i32,
    /// The name its status file gives.
    pub(super) name: String,
    /// What it is to this pass.
    pub(super) kind: Kind,
    /// The user and mount namespaces that hold it,
    /// with the user namespaces above its own,
    /// without this run's two.
    pub(super) namespaces: Vec<String>,
    /// Whether it stands in this run's own user or mount namespace.
    pub(super) shares_own: bool,
    /// When it started,
    /// in clock ticks since the computer started;
    /// `None` when that was not read.
    pub(super) started: Option<u64>,
}

/// The whole reading.
#[derive(Debug, Default)]
pub(super) struct Table {
    /// Every process whose namespaces were read.
    pub(super) processes: Vec<Process>,
    /// Every absolute path a process of this account refers to:
    /// its working directory,
    /// open files and arguments,
    /// and every bound socket.
    pub(super) referred_to: HashSet<PathBuf>,
    /// The seconds since the computer started;
    /// `None` when that was not read.
    pub(super) uptime: Option<u64>,
    /// Why nothing may be ended whatever the groups look like,
    /// when a command of Podman has joined no namespace yet.
    pub(super) not_joined: Option<i32>,
}

/// What:
///     `fn read_table(..) -> Result<Table, String>` reads every process once.
///     The `Err` side is the reason no table exists.
/// Why:
///     A process that is missed could be the one that needs a pause process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTable(env: PauseEnvironment, deadline: Deadline): Table
/// ```
pub(super) fn read_table(
    environment: &PauseEnvironment<'_>,
    deadline: &Deadline,
) -> Result<Table, String> {
    // What: `own_namespace(..)?` returns the reason at once when this run's own namespace cannot be read.
    // Why: without it no other process can be told apart from this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownUser = ownNamespace('user')
    // ```
    let own_user: String = own_namespace(&environment.proc_root, "user")?;
    let own_mount: String = own_namespace(&environment.proc_root, "mnt")?;
    let mut table: Table = Table {
        uptime: read_uptime(&environment.proc_root),
        ..Table::default()
    };
    // The user namespaces above each namespace already asked about.
    let mut above_of: HashMap<String, Vec<String>> = HashMap::new();
    // What: `map_err` turns the listing's refusal into the text this function answers with.
    // Why: one kind of reason for the caller.
    let entries = list_process_table(&environment.proc_root).map_err(|unread| return unread.why)?;
    for entry in entries {
        if deadline.passed() {
            return Err(String::from("the run's deadline passed while the processes were read"));
        }
        // What: `parse::<i32>` answers the number, or an error for an entry that is no process.
        // Why: only processes are read.
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<i32>() else {
            continue;
        };
        let folder: PathBuf = entry.path();
        // What: `let Some(..) = .. else` goes on to the next entry when the process is gone.
        // Why: an ended process stands in no namespace.
        let Some(status) = read_or_ended(&folder.join("status"))? else {
            continue;
        };
        // A process that ended and is not yet collected, and a thread of the kernel, stand in none of these.
        if status_field(&status, "State").is_some_and(|state| return state.starts_with('Z'))
            || status_field(&status, "Kthread") == Some("1")
        {
            continue;
        }
        let name: String = status_field(&status, "Name").unwrap_or("").to_string();
        let Some(uid) = status_field(&status, "Uid").and_then(real_uid_of) else {
            return Err(format!("{} names no user id", folder.join("status").display()));
        };
        let of_this_account: bool = uid == environment.own_uid;
        // What: a tuple pattern takes both reads at once; `match` sorts out which failed.
        // Why: a process of another account cannot be read, and cannot stand in a namespace this account owns unless it can be read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { user = readlink(...); mount = readlink(...) } catch (e) { ... }
        // ```
        let (user, mount) = match (namespace_of(&folder, "user"), namespace_of(&folder, "mnt")) {
            (Ok(user), Ok(mount)) => (user, mount),
            (Err(error), _) | (_, Err(error)) => {
                if process_ended(&error) {
                    continue;
                }
                if of_this_account && PODMAN_PROGRAM_NAMES.contains(&name.as_str()) {
                    return Err(format!(
                        "the namespaces of process {pid} ({name}) of this account could not be read ({error})"
                    ));
                }
                continue;
            }
        };
        let arguments: Vec<Vec<u8>> = arguments_of(&folder);
        if of_this_account {
            note_references(&folder, &arguments, &mut table.referred_to);
        }
        let mut namespaces: Vec<String> = Vec::new();
        let shares_own: bool = user == own_user || mount == own_mount;
        if user != own_user {
            // What: `contains_key` then `insert` asks once for each namespace.
            // Why: many processes share one.
            if !above_of.contains_key(&user) {
                match environment.kernel.user_namespaces_above(&environment.proc_root, pid) {
                    Ok(above) => {
                        above_of.insert(user.clone(), above);
                    }
                    Err(error) if process_ended(&error) => continue,
                    Err(error) => {
                        return Err(format!(
                            "the namespaces above the one of process {pid} ({name}) could not be read ({error})"
                        ));
                    }
                }
            }
            namespaces.push(user.clone());
            for above in above_of.get(&user).into_iter().flatten() {
                if *above != own_user {
                    namespaces.push(above.clone());
                }
            }
        }
        if mount != own_mount {
            namespaces.push(mount);
        }
        if of_this_account && user == own_user && is_podman_client(&name, &arguments) {
            table.not_joined = Some(pid);
        }
        table.processes.push(Process {
            pid,
            kind: kind_of(environment, &folder, &status, &name, &arguments),
            name,
            namespaces,
            shares_own,
            started: start_of(&folder),
        });
    }
    // The sockets of this network namespace; a runtime folder holds the session's.
    note_bound_sockets(&environment.proc_root, &mut table.referred_to);
    return Ok(table);
}

/// What:
///     `fn own_namespace(..)` is the name of this run's namespace of one kind.
/// Why:
///     A process in it is never judged by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownNamespace = (procRoot: string, kind: string): string => readlinkSync(`${procRoot}/self/ns/${kind}`)
/// ```
fn own_namespace(
    proc_root: &Path,
    kind: &str,
) -> Result<String, String> {
    return namespace_of(&proc_root.join("self"), kind)
        .map_err(|error| return format!("this run's own {kind} namespace could not be read ({error})"));
}

/// What:
///     `fn namespace_of(..) -> io::Result<String>` reads the link `ns/<kind>`,
///     whose text is like `user:[4026531837]`.
/// Why:
///     Two processes are in one namespace exactly when the texts are equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaceOf = (folder: string, kind: string): string => readlinkSync(`${folder}/ns/${kind}`)
/// ```
fn namespace_of(
    folder: &Path,
    kind: &str,
) -> std::io::Result<String> {
    let target: PathBuf = fs::read_link(folder.join("ns").join(kind))?;
    return Ok(target.to_string_lossy().into_owned());
}

/// What:
///     `fn read_or_ended(..) -> Result<Option<String>, String>` is a file's text,
///     `None` when its process is gone,
///     and the reason for any other failure.
/// Why:
///     Gone and unreadable are different answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOrEnded(path: string): string | undefined // throws
/// ```
fn read_or_ended(path: &Path) -> Result<Option<String>, String> {
    // What: `from_utf8_lossy` reads bytes as text, replacing what is not text.
    // Why: a process may give itself a name that is not text.
    return match fs::read(path) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) if process_ended(&error) => Ok(None),
        Err(error) => Err(format!("{} could not be read ({error})", path.display())),
    };
}

/// What:
///     `fn arguments_of(..) -> Vec<Vec<u8>>` is the command line split at its zero bytes;
///     empty when it was not read.
/// Why:
///     A pause process is shown by its arguments,
///     and an empty list shows nothing,
///     so it keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argumentsOf = (folder: string): Buffer[] => read(`${folder}/cmdline`).split('\0').filter(Boolean)
/// ```
fn arguments_of(folder: &Path) -> Vec<Vec<u8>> {
    let bytes: Vec<u8> = fs::read(folder.join("cmdline")).unwrap_or_default();
    let mut arguments: Vec<Vec<u8>> = Vec::new();
    // What: `split(|byte| *byte == 0)` cuts at every zero byte; `|byte|` begins a function without a name.
    // Why: the kernel ends each argument with one.
    for part in bytes.split(|byte| return *byte == 0) {
        if !part.is_empty() {
            arguments.push(part.to_vec());
        }
    }
    return arguments;
}

/// What:
///     `fn base_name(argument: &[u8]) -> &[u8]` is what follows the last slash.
///     `&[u8]` is a borrowed run of bytes.
/// Why:
///     `/usr/bin/podman` and `podman` are one program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseName = (a: Buffer) => a.subarray(a.lastIndexOf(47) + 1)
/// ```
fn base_name(argument: &[u8]) -> &[u8] {
    return argument.rsplit(|byte| return *byte == b'/').next().unwrap_or(argument);
}

/// What:
///     `fn is_podman_client(..) -> bool` says whether this process is a `podman` or `buildah` command.
/// Why:
///     One that still stands in this run's user namespace may be about to join any of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isPodmanClient = (name: string, args: Buffer[]) => CLIENTS.includes(name) || CLIENTS.includes(baseName(args[0]))
/// ```
fn is_podman_client(
    name: &str,
    arguments: &[Vec<u8>],
) -> bool {
    let first: &[u8] = arguments.first().map_or(&[], |argument| return base_name(argument));
    return PODMAN_CLIENT_NAMES
        .iter()
        .any(|client| return *client == name || client.as_bytes() == first);
}

/// What:
///     `fn kind_of(..) -> Kind` decides whether a process is a pause process of this account,
///     by its owner,
///     its program and its arguments.
/// Why:
///     Nothing else is ever signalled,
///     and anything not read keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindOf(env, folder, status, name, args): 'pause' | 'namedLikeOne' | 'other'
/// ```
fn kind_of(
    environment: &PauseEnvironment<'_>,
    folder: &Path,
    status: &str,
    name: &str,
    arguments: &[Vec<u8>],
) -> Kind {
    let (programs, arguments_match): (&[PathBuf], bool) = if name == "catatonit" {
        // What: `==` on a list compares it item by item; `b"catatonit"` is the bytes of a text.
        // Why: Podman executes it with exactly these (`rootless_linux.c`, `do_pause`); a pod's infra container has `/catatonit`.
        let exact: bool = arguments.len() == 2 && arguments[0] == b"catatonit" && arguments[1] == b"-P";
        (&environment.catatonit_programs, exact)
    } else if name == FALLBACK_PAUSE_NAME {
        let exact: bool = arguments.len() == 1 && base_name(&arguments[0]) == b"podman";
        (&environment.podman_programs, exact)
    } else {
        return Kind::Other;
    };
    // What: the `Uid:` line holds the real, effective, saved and file user ids.
    // Why: all four are this account for a process this account may claim as its own.
    let owned: bool = status_field(status, "Uid").is_some_and(|ids| {
        return ids
            .split_whitespace()
            .all(|id| return id.parse::<u32>().ok() == Some(environment.own_uid));
    });
    if owned && arguments_match && runs_one_of(folder, programs) {
        return Kind::Pause;
    }
    return Kind::NamedLikeOne;
}

/// What:
///     `fn runs_one_of(..) -> bool` says whether the program the process runs is one of the system's:
///     the same file,
///     or a file that was removed from one of their paths,
///     as an upgrade does.
/// Why:
///     A program of another place with the same name is not Podman's pause process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runsOneOf(folder: string, programs: string[]): boolean
/// ```
fn runs_one_of(
    folder: &Path,
    programs: &[PathBuf],
) -> bool {
    let link: PathBuf = folder.join("exe");
    let Ok(target) = fs::read_link(&link) else {
        return false;
    };
    // What: `strip_suffix` answers the text without its ending, or nothing when it does not end so.
    // Why: an upgraded program's path carries the mark of a removed file.
    let removed_from: Option<&str> = target.to_str().and_then(|text| return text.strip_suffix(DELETED_SUFFIX));
    // What: `metadata` follows the link to the file the process runs.
    // Why: device and inode name one file whatever path led to it.
    let running: Option<(u64, u64)> = fs::metadata(&link).ok().map(|found| return (found.dev(), found.ino()));
    for program in programs {
        if removed_from.is_some_and(|path| return Path::new(path) == program) {
            return true;
        }
        let installed: Option<(u64, u64)> =
            fs::metadata(program).ok().map(|found| return (found.dev(), found.ino()));
        if installed.is_some() && installed == running {
            return true;
        }
    }
    return false;
}

/// What:
///     `fn start_of(..) -> Option<u64>` is the 22nd field of `stat`,
///     the start time in clock ticks since the computer started.
/// Why:
///     Its age does not move when the clock of the wall is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startOf = (folder) => Number(stat.slice(stat.lastIndexOf(')') + 1).trim().split(' ')[19])
/// ```
fn start_of(folder: &Path) -> Option<u64> {
    let bytes: Vec<u8> = fs::read(folder.join("stat")).ok()?;
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    // What: `rsplit_once(')')` cuts at the last `)`; `?` answers nothing when there is none.
    // Why: the name between the brackets may hold spaces and brackets of its own.
    let (_, after) = text.rsplit_once(')')?;
    // The first field after the name is the third of the line, so the 22nd is the twentieth here.
    return after.split_whitespace().nth(19)?.parse::<u64>().ok();
}

/// What:
///     `fn read_uptime(..) -> Option<u64>` is the whole seconds of `/proc/uptime`.
/// Why:
///     An age is this less the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readUptime = (procRoot) => Math.floor(Number(read(`${procRoot}/uptime`).split(' ')[0]))
/// ```
fn read_uptime(proc_root: &Path) -> Option<u64> {
    let text: String = fs::read_to_string(proc_root.join("uptime")).ok()?;
    return text.split(['.', ' ']).next()?.parse::<u64>().ok();
}

/// What:
///     `fn note_references(..)` adds the paths one process refers to;
///     `&mut HashSet<PathBuf>` lends the set to add to.
/// Why:
///     A process that works in,
///     holds a file of or is told a path under a runtime folder could use that folder's pause process again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteReferences(folder: string, args: Buffer[], into: Set<string>): void
/// ```
fn note_references(
    folder: &Path,
    arguments: &[Vec<u8>],
    referred_to: &mut HashSet<PathBuf>,
) {
    let mut links: Vec<PathBuf> = vec![folder.join("cwd")];
    // What: `if let Ok(..)` runs only when the folder could be listed; `flatten` skips entries that failed.
    // Why: what cannot be seen adds no path.
    if let Ok(descriptors) = fs::read_dir(folder.join("fd")) {
        for descriptor in descriptors.flatten() {
            links.push(descriptor.path());
        }
    }
    for link in links {
        if let Ok(target) = fs::read_link(link)
            && target.is_absolute()
        {
            referred_to.insert(target);
        }
    }
    for argument in arguments {
        // What: `split` at `=` takes `--exit-dir=/run/x` apart.
        // Why: a path may follow an option in one argument.
        for part in argument.split(|byte| return *byte == b'=') {
            if part.starts_with(b"/") {
                // What: `OsStr::from_bytes` reads bytes as a path without changing them.
                referred_to.insert(PathBuf::from(std::ffi::OsStr::from_bytes(part)));
            }
        }
    }
}

/// What:
///     `fn note_bound_sockets(..)` adds the path of every bound socket from `/proc/net/unix`.
/// Why:
///     A session's bus and manager sockets lie in its runtime folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const line of read('/proc/net/unix')) { const path = line.split(' ')[7]; if (path?.startsWith('/')) into.add(path) }
/// ```
fn note_bound_sockets(
    proc_root: &Path,
    referred_to: &mut HashSet<PathBuf>,
) {
    let text: Vec<u8> = fs::read(proc_root.join("net/unix")).unwrap_or_default();
    for line in text.split(|byte| return *byte == b'\n') {
        // The path is everything from the first slash of the line: no field before it holds one.
        if let Some(at) = line.iter().position(|byte| return *byte == b'/') {
            referred_to.insert(PathBuf::from(std::ffi::OsStr::from_bytes(&line[at..])));
        }
    }
}
