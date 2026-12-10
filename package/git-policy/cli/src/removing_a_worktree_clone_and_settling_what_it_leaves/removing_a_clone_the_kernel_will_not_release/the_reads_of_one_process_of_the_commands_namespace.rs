//! What:
//!  The reads one process of this command's own mount namespace answers:
//!  the links its working directory,
//!  root and program are,
//!  the folders its descriptors,
//!  mappings and threads are listed in,
//!  the thread folders that say which mount namespace it stands in,
//!  the account its status names,
//!  and the table a socket's address is read from.
//! Why:
//!  The pass that finds a path holder asks the same seven questions of every
//!  process,
//!  and each question is one file or one link the kernel answers,
//!  so the reads live here and the pass reads them as one shape.
//!  Three answers have to stay apart for every one of them:
//!  a path,
//!  a process that ended,
//!  and a read this account may not make,
//!  because the last one is a blind spot and the middle one is churn that the
//!  next pass does not meet.
//!  A descriptor of a socket names an inode and never a path,
//!  so the table of unix sockets is read here too and joined to those
//!  descriptors by the one number the two share.
//!  Nothing here signals,
//!  writes or mounts anything:
//!  every read is one the kernel answers,
//!  and the root it is answered from is the caller's,
//!  so a control reads a fixture tree and this machine's processes are read only
//!  where the caller names the tree this machine keeps them in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const link: OneLink = oneLinkOfATask(task, 'cwd');
//! const listing: OneListing = thePathsTheDescriptorsName(task);
//! const sockets: ASocketTheTableLists[] = theSocketsTheTableLists('/proc');
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text_at;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    DELETED_SUFFIX,
    DESCRIPTORS_FOLDER,
    MAPPINGS_FILE,
    MAPPINGS_LIMIT,
    MOUNT_NAMESPACE_LINK,
    NAMESPACES_FOLDER,
    WORKING_DIRECTORY_LINK,
};
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

//region The names and bounds a process's own records are read by

/// The link below a process that names the program it runs.
/// Why:
///  It is the one read that shows a process whose working directory,
///  root and descriptors are elsewhere,
///  such as a build started with another directory and left running:
///  the program it runs is a file of the clone.
pub(crate) const EXECUTABLE_LINK: &str = "exe";

/// The folder below a process that holds one link per mapping.
/// Why:
///  A mapping's own name is the range it covers and its target is the file the
///  kernel mapped,
///  so this folder answers which files a process holds mapped alongside the `maps` text,
///  and a kernel that keeps no such folder answers the text alone.
pub(crate) const MAPPED_FILES_FOLDER: &str = "map_files";

/// The folder below a process that holds one folder per thread.
/// Why:
///  A thread may change its own working directory without its process's,
///  so a build or a shell whose thread stands in the clone holds it through this
///  read and through no other.
pub(crate) const THREADS_FOLDER: &str = "task";

/// The file below a process whose first line names the account it runs as.
/// Why:
///  The account is what tells a holder this pass may end from a process it may
///  not look into at all,
///  and the kernel answers it here for every process,
///  including one that hides its working directory from every reader.
pub(crate) const STATUS_FILE: &str = "status";

/// The row of the status file that names the account.
/// Why:
///  The file holds one row per field and this row carries four numbers,
///  and only its first is the real user the account's own processes carry.
pub(crate) const STATUS_ACCOUNT_FIELD: &str = "Uid:";

/// The bytes a status file is read within.
/// Why:
///  A status file is a few kilobytes for any process and lists every capability
///  the process holds,
///  so one past this bound is a read this pass refuses rather than reads into
///  this process's memory.
pub(crate) const STATUS_FILE_LIMIT: u64 = 1 << 20;

/// The path below a process record root that holds the table of unix sockets.
/// Why:
///  A socket's descriptor names an inode and never a path
///  (`fd/<n>` reads `socket:[4029193]`),
///  so the address a socket was bound at is in this table and nowhere else.
pub(crate) const SOCKET_TABLE: &[&str] = &["net", "unix"];

/// The bytes a table of unix sockets is read within.
/// Why:
///  One line per socket is about 100 bytes and a machine may hold thousands,
///  so this bound leaves a desktop's whole table room by an order of magnitude,
///  and a table past it is refused rather than read.
pub(crate) const SOCKET_TABLE_LIMIT: u64 = 1 << 20;

/// The columns of a line of the socket table up to and including its path.
/// Why:
///  The kernel prints `Num RefCount Protocol Flags Type St Inode Path` for a
///  socket with an address,
///  and that layout is the one
///  `waits_logs_names_and_checksums_used_everywhere/reading_paths_and_listening_sockets_from_the_machine/earlier_unix_sockets_that_listen.rs` reads the flags column from.
pub(crate) const SOCKET_TABLE_COLUMNS: usize = 8;

/// The column of a socket table line that holds the socket's inode.
/// Why:
///  The inode is the one number a descriptor and a table line share,
///  so it is what joins the two reads of one socket.
pub(crate) const SOCKET_INODE_COLUMN: usize = 6;

//endregion The names and bounds a process's own records are read by

/// What:
///  One socket the table of unix sockets names an address for.
/// Why:
///  A descriptor names a socket by its inode alone,
///  so the address a socket was bound at is a fact of the table rather than of
///  the process,
///  and a read that shows a socket under the clone names both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ASocketTheTableLists = { inode; at };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ASocketTheTableLists {
    /// The inode the kernel gives this socket,
    /// which is the number a descriptor of it names.
    pub inode: u64,
    /// The address it was bound at,
    /// as the table prints it.
    pub at: PathBuf,
}

/// What:
///  Every unix socket the table names an address for,
///  or the sentence that says the table could not be read.
/// Why:
///  A bound socket's address is the only proof that it lies inside the clone,
///  and a table this account may not read would make every socket a blind spot,
///  so the answer is either the whole table or one sentence a refusal names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSocketsTheTableLists(root: string): ASocketTheTableLists[]; // throws when the table cannot be read
/// ```
pub(crate) fn the_sockets_the_table_lists(
    records_root: &Path
) -> Result<Vec<ASocketTheTableLists>, String> {
    let mut table: PathBuf = records_root.to_path_buf();
    for one in SOCKET_TABLE {
        table.push(one);
    }
    let text: String = read_plain_text_at(table.as_path(), SOCKET_TABLE_LIMIT)
        .map_err(|refusal| return format!("{} could not be read: {refusal}", table.display()))?;
    let mut sockets: Vec<ASocketTheTableLists> = Vec::new();
    for line in text.lines() {
        if let Some(socket) = one_socket_of_a_table_line(line) {
            sockets.push(socket);
        }
    }
    return Ok(sockets);
}

/// What:
///  One socket of one line of the table,
///  or nothing when the line is the table's heading or names no address.
/// Why:
///  The first line names the columns and a socket without an address prints no
///  path column,
///  so both are skipped rather than read as an address in this command's
///  filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const socket = oneSocketOf(line); // undefined for the heading and for an unnamed socket
/// ```
fn one_socket_of_a_table_line(line: &str) -> Option<ASocketTheTableLists> {
    let columns: Vec<&str> = line.split_whitespace().collect();
    if columns.len() < SOCKET_TABLE_COLUMNS {
        return None;
    }
    let inode: u64 = columns[SOCKET_INODE_COLUMN].parse().ok()?;
    let at: String = columns[SOCKET_TABLE_COLUMNS - 1..].join(" ");
    return Some(ASocketTheTableLists {
        inode,
        at: PathBuf::from(at),
    });
}

/// What:
///  What one link of one process came to.
/// Why:
///  A link that names a path,
///  a link that names none,
///  a link whose process ended,
///  and a link this account may not read are four answers a caller must tell
///  apart,
///  and only the third is churn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneLink = { kind: 'names'; path } | { kind: 'names-nothing' } | { kind: 'ended' } | { kind: 'refused'; refusal };
/// ```
#[derive(Debug)]
pub(crate) enum OneLink {
    /// The link names a path.
    Names(PathBuf),
    /// The link is not there,
    /// and its absence is an answer of its own:
    /// a kernel thread runs no program,
    /// so it has no `exe` link and is no ending.
    NamesNothing,
    /// The process or thread the link belongs to ended.
    Ended,
    /// The kernel refused the read.
    Refused(String),
}

/// What:
///  One link below a process,
///  read as the kernel answers it.
/// Why:
///  The three reads that are a single link are made the same way,
///  and the kernel's suffix for a path that was removed is taken off,
///  because a file that was removed still holds the clone.
///  A link that is not there is an ending for a working directory or a root,
///  which every live process has,
///  and nothing at all for a program,
///  which a kernel thread has none of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const link = readLinkOrEnded(`${task}/${name}`);
/// ```
pub(crate) fn one_link_of_a_task(
    task: &Path,
    link: &str,
) -> OneLink {
    let at: PathBuf = task.join(link);
    // What: whether a link that is not there means the process ended rather than an answer of its own.
    // Why:  a working directory and a root exist for every live process, and a kernel thread runs no program,
    //       so the same `ENOENT` is an ending for the two and an answer for the third.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aMissingLinkIsAnEnding = link !== 'exe';
    // ```
    let a_missing_link_is_an_ending: bool = link != EXECUTABLE_LINK;
    return match std::fs::read_link(at.as_path()) {
        Ok(target) => OneLink::Names(without_the_removal_suffix(target)),
        Err(refusal) if the_task_ended(&refusal) && a_missing_link_is_an_ending => OneLink::Ended,
        Err(refusal) if the_task_ended(&refusal) => OneLink::NamesNothing,
        Err(refusal) => OneLink::Refused(refusal.to_string()),
    };
}

/// What:
///  What one listing of one folder of a process came to.
/// Why:
///  A folder of links answers a list,
///  a process that is gone refuses with one of two errnos that are told apart
///  from a refused read,
///  and a caller keeps the three apart exactly as it keeps the one-link reads
///  apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneListing = { kind: 'named'; paths; inodes } | { kind: 'ended' } | { kind: 'refused'; refusal };
/// ```
#[derive(Debug)]
pub(crate) enum OneListing {
    /// The folder listed,
    /// with the paths its links name and the inodes its sockets name.
    Named(Vec<PathBuf>, Vec<u64>),
    /// The process ended between the reads.
    Ended,
    /// The kernel refused the read.
    Refused(String),
}

/// What:
///  The paths the descriptors of one process name,
///  and the inodes of the sockets among them.
/// Why:
///  An open file under the clone is the design's own proof that a process holds
///  it,
///  and a socket's descriptor names its inode rather than a path,
///  so the two are gathered in one pass over the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listing = readDirectory(`${task}/fd`);
/// ```
pub(crate) fn the_paths_the_descriptors_name(task: &Path) -> OneListing {
    let folder: PathBuf = task.join(DESCRIPTORS_FOLDER);
    let listing = match std::fs::read_dir(folder.as_path()) {
        Ok(listed) => listed,
        Err(refusal) if the_task_ended(&refusal) => return OneListing::Ended,
        Err(refusal) => return OneListing::Refused(refusal.to_string()),
    };
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut inodes: Vec<u64> = Vec::new();
    for listed in listing {
        let Ok(open) = listed else {
            continue;
        };
        // What: the name one descriptor's link prints, or nothing when that descriptor ended before this read.
        // Why:  a descriptor that ended between the listing and this read held nothing by then.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = readLinkOrNothing(folder.join(open.name));
        // ```
        let Ok(target) = std::fs::read_link(folder.join(open.file_name()).as_path()) else {
            continue;
        };
        match the_socket_an_inode_names(target.to_str().unwrap_or_default()) {
            Some(inode) => inodes.push(inode),
            None => paths.push(without_the_removal_suffix(target)),
        }
    }
    return OneListing::Named(paths, inodes);
}

/// What:
///  The inode a socket descriptor names,
///  or nothing when the descriptor names no socket.
/// Why:
///  The kernel prints `socket:[<inode>]` for a descriptor bound to a socket and
///  the path it holds for every other,
///  so this is what tells the two apart in one listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inode = /^socket:\[(\d+)\]$/.exec(target)?.[1];
/// ```
fn the_socket_an_inode_names(target: &str) -> Option<u64> {
    let rest: &str = target.strip_prefix("socket:[")?;
    let number: &str = rest.strip_suffix(']')?;
    return number.parse().ok();
}

/// What:
///  The paths the mappings of one process name.
/// Why:
///  A file of the clone mapped into a process holds the clone's data,
///  and the kernel prints the path as the last field of a mapping's line,
///  so one field per line is the text's whole read.
///  The folder of links per mapping is read too,
///  because a kernel that keeps it names a file the text's own bound cut away,
///  and a kernel that keeps none answers nothing rather than a blind spot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = readDirectoryOrNothing(`${task}/map_files`).map(readlink).concat(parseMaps(readText(`${task}/maps`)));
/// ```
pub(crate) fn the_paths_the_mappings_name(task: &Path) -> OneListing {
    let mut paths: Vec<PathBuf> = Vec::new();
    let folder: PathBuf = task.join(MAPPED_FILES_FOLDER);
    if let Ok(listing) = std::fs::read_dir(folder.as_path()) {
        for listed in listing {
            let Ok(one) = listed else {
                continue;
            };
            let Ok(target) = std::fs::read_link(one.path()) else {
                continue;
            };
            paths.push(without_the_removal_suffix(target));
        }
    }
    let file: PathBuf = task.join(MAPPINGS_FILE);
    let text: String = match read_plain_text_at(file.as_path(), MAPPINGS_LIMIT) {
        Ok(read) => read,
        Err(refusal) if the_task_ended(&refusal) => return OneListing::Ended,
        Err(refusal) => return OneListing::Refused(refusal.to_string()),
    };
    for line in text.lines() {
        // The five fields before the path are the addresses, the permissions, the offset, the device and the inode.
        let Some(path) = line.splitn(6, ' ').nth(5) else {
            continue;
        };
        let trimmed: &str = path.trim();
        if !trimmed.starts_with('/') {
            continue;
        }
        paths.push(without_the_removal_suffix(PathBuf::from(trimmed)));
    }
    return OneListing::Named(paths, Vec::new());
}

/// What:
///  The working directories of the threads of one process,
///  read through the folder the kernel keeps its threads in.
/// Why:
///  A thread may change its own working directory with `fchdir` without its
///  process's,
///  so a build whose thread stands in the clone is a holder this read names and
///  the process's own working directory does not.
///  The thread whose number is the process's own is skipped,
///  because its working directory is the process's own one,
///  which the link read made already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = readDirectory(`${task}/task`).filter((t) => t !== pid).map((t) => readlink(`${task}/task/${t}/cwd`));
/// ```
pub(crate) fn the_paths_the_threads_have_as_their_working_directory(task: &Path) -> OneListing {
    let folder: PathBuf = task.join(THREADS_FOLDER);
    let listing = match std::fs::read_dir(folder.as_path()) {
        Ok(listed) => listed,
        Err(refusal) if the_task_ended(&refusal) => return OneListing::Ended,
        Err(refusal) => return OneListing::Refused(refusal.to_string()),
    };
    let own: Option<&OsStr> = task.file_name();
    let mut paths: Vec<PathBuf> = Vec::new();
    for listed in listing {
        let Ok(one) = listed else {
            continue;
        };
        if let Some(name) = own {
            // What: whether this thread is the process's own, whose working directory the link read made already.
            // Why:  a thread folder is named by its thread's number, and the process's own number is the one its folder is.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (name === thread) continue;
            // ```
            if name == one.file_name() {
                continue;
            }
        }
        let Ok(target) = std::fs::read_link(one.path().join(WORKING_DIRECTORY_LINK).as_path())
        else {
            continue;
        };
        paths.push(without_the_removal_suffix(target));
    }
    return OneListing::Named(paths, Vec::new());
}

/// What:
///  Whether any thread of one process stands in one mount namespace.
/// Why:
///  The kernel names a mount namespace by its threads,
///  so a process is one of the command's own only when one of its threads is in
///  that namespace,
///  and a thread that unshared one of its own is the difference between a
///  holder this command may end and a process standing in another copy of the
///  folder at the same path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const thread of readDirectory(`${process}/task`)) if (readlink(`${thread}/ns/mnt`) === namespace) return true;
/// ```
pub(crate) fn any_thread_stands_in(
    process: &Path,
    namespace: &str,
) -> Result<bool, String> {
    let folder: PathBuf = process.join(THREADS_FOLDER);
    let listing = std::fs::read_dir(folder.as_path())
        .map_err(|refusal| return format!("{}: {refusal}", folder.display()))?;
    for listed in listing {
        let Ok(thread) = listed else {
            continue;
        };
        let link: PathBuf = thread
            .path()
            .join(NAMESPACES_FOLDER)
            .join(MOUNT_NAMESPACE_LINK);
        // A thread's link this account cannot read is no namespace's, and the other threads answer.
        let Ok(target) = std::fs::read_link(link.as_path()) else {
            continue;
        };
        if target.to_string_lossy() == namespace {
            // What: one of this process's threads is in the namespace asked about.
            // Why: the process is one of that namespace's tasks, so its reads are this pass's.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return true;
            // ```
            return Ok(true);
        }
    }
    // What: no thread of this process is in the namespace asked about.
    // Why: a process in another copy holds the folder at that path in that copy, which this clone is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return Ok(false);
}

/// What:
///  The account one process runs as,
///  or nothing when the kernel refuses that read.
/// Why:
///  The account is what tells a process this command may end from one it may
///  not look into,
///  and the status file answers it for every process,
///  including one that hides every other read from this account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = readText(`${process}/status`); const uid = /^Uid:\s+(\d+)/m.exec(status)?.[1];
/// ```
pub(crate) fn the_account_of(process: &Path) -> Option<u32> {
    let file: PathBuf = process.join(STATUS_FILE);
    let text: String = read_plain_text_at(file.as_path(), STATUS_FILE_LIMIT).ok()?;
    for line in text.lines() {
        let Some(rest) = line.strip_prefix(STATUS_ACCOUNT_FIELD) else {
            continue;
        };
        return rest.split_whitespace().next()?.parse().ok();
    }
    return None;
}

/// What:
///  The process number one record folder names,
///  or nothing when the folder names none.
/// Why:
///  The folder the pass reads is `<root>/<pid>`,
///  so its own name is the number a record is read by,
///  and a folder that names no number is the table's own `self` or another
///  entry that is no process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid = /^[0-9]+$/.test(name) ? Number(name) : undefined;
/// ```
pub(crate) fn the_number_of_this_record(process: &Path) -> Option<i32> {
    let name: &str = process.file_name()?.to_str()?;
    if name.is_empty() {
        return None;
    }
    for one in name.chars() {
        if !one.is_ascii_digit() {
            return None;
        }
    }
    return name.parse().ok();
}

/// What:
///  The account this process runs as,
///  which is the one a process of the command's own namespace is read by.
/// Why:
///  A read of another account's process is refused by the kernel,
///  so the account decides what may be read before any other read is made,
///  and this is the number this command's own processes carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.getuid()
/// ```
pub(crate) fn this_accounts_user() -> u32 {
    // SAFETY: `getuid` reads this process's credentials and cannot fail.
    return unsafe { libc::getuid() };
}

/// What:
///  Whether one refused read of a process's own folder means the process ended.
/// Why:
///  `ENOENT` and `ESRCH` are the two answers a read of a process that ended
///  gives,
///  and every other refusal is a read this process may not make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = errno === 2 || errno === 3;
/// ```
fn the_task_ended(refusal: &std::io::Error) -> bool {
    return matches!(
        refusal.raw_os_error(),
        Some(libc::ENOENT) | Some(libc::ESRCH)
    );
}

/// What:
///  One path as the kernel printed it,
///  without the suffix it appends to a removed file.
/// Why:
///  A working directory or a descriptor whose file was removed still holds the
///  clone,
///  and the kernel ends the path it prints with that suffix,
///  so a path that kept it would never compare equal to a mount point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clean = text.endsWith(' (deleted)') ? text.slice(0, -' (deleted)'.length) : text;
/// ```
fn without_the_removal_suffix(path: PathBuf) -> PathBuf {
    let text: &str = match path.to_str() {
        Some(text) => text,
        None => return path,
    };
    let Some(clean) = text.strip_suffix(DELETED_SUFFIX) else {
        return path;
    };
    return PathBuf::from(clean);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_reads_of_one_process_of_the_commands_namespace_tests.rs"]
mod tests;
