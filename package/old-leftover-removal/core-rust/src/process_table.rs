//! The listing of the process table and the readers of a process's status.

/// What:
/// `use std::fs;` imports the file system calls of the standard library.
/// Why:
/// The process table is a folder,
/// listed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// `use std::io;` imports the error type of input and output.
/// Why:
/// A listing that breaks off and a process that ended are both told apart by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NodeJS.ErrnoException
/// ```
use std::io;

/// What:
/// `use std::path::Path;` imports the borrowed path type.
/// Why:
/// The place of procfs is handed in,
/// so a test can hand in its own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a string
/// ```
use std::path::Path;

/// What:
///     `UnreadTable` says the process table was not read whole:
///     it could not be listed at all,
///     or its listing broke off.
///     It is the error side of the scan's `Result`,
///     the sibling of `ScanReport`.
/// Why:
///     A process the listing never reached may use anything,
///     so no report exists then.
///     Code that wants one has to say what it does without it,
///     which an empty list of uses with a mark beside it did not make it do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnreadTable = { why: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnreadTable {
    /// The sentence a report prints:
    /// what could not be read,
    /// and the kernel's reason.
    pub why: String,
}

/// What:
///     `open_process_table` opens the folder of procfs for listing,
///     or answers why it could not.
/// Why:
///     A folder that cannot be opened answers for no process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openProcessTable(procRoot: string): fs.Dir // throws UnreadTable
/// ```
pub fn open_process_table(proc_root: &Path) -> Result<fs::ReadDir, UnreadTable> {
    return match fs::read_dir(proc_root) {
        Ok(found) => Ok(found),
        Err(error) => Err(UnreadTable {
            why: format!(
                "the process table could not be listed ({}: {error})",
                proc_root.display()
            ),
        }),
    };
}

/// What:
///     `whole_listing` collects every entry of a listing of `proc_root`,
///     or answers why it could not.
///     `impl IntoIterator<Item = io::Result<fs::DirEntry>>` accepts anything that can be looped over
///     and yields entries or errors,
///     which is the real listing or a test's broken one.
/// Why:
///     A listing that breaks off is never taken for a shorter table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wholeListing(procRoot: string, entries: Iterable<fs.Dirent | Error>): fs.Dirent[] // throws UnreadTable
/// ```
pub fn whole_listing(
    proc_root: &Path,
    entries: impl IntoIterator<Item = io::Result<fs::DirEntry>>,
) -> Result<Vec<fs::DirEntry>, UnreadTable> {
    let mut found: Vec<fs::DirEntry> = Vec::new();
    for listing in entries {
        // What: each entry of a listing is itself a `Result`, the entry or the error met in its place.
        // Why: skipping a failed one would answer a table with processes missing from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (listing instanceof Error) throw new UnreadTable(...)
        // ```
        match listing {
            Ok(entry) => found.push(entry),
            Err(error) => {
                return Err(UnreadTable {
                    why: format!(
                        "the process table could be read only in part (the listing of {} broke off: {error})",
                        proc_root.display()
                    ),
                });
            }
        }
    }
    return Ok(found);
}

/// What:
///     `list_process_table` is every entry of procfs,
///     opened and read whole.
///     `?` after the opening returns its refusal to the caller at once.
/// Why:
///     Every question a removal asks the process table goes through one listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listProcessTable = (procRoot: string) => wholeListing(procRoot, openProcessTable(procRoot));
/// ```
pub fn list_process_table(proc_root: &Path) -> Result<Vec<fs::DirEntry>, UnreadTable> {
    return whole_listing(proc_root, open_process_table(proc_root)?);
}

/// What:
/// `fn status_field(status: &str, name: &str) -> Option<&str>` is one field of `/proc/<pid>/status`.
/// Why:
/// The status of another user's process is readable where its descriptors are not,
/// and it says as whom that process runs and whether it has any file at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statusField = (status: string, name: string): string | undefined => status.split('\n').find((line) => line.startsWith(`${name}:`))?.slice(name.length + 1).trim();
/// ```
pub fn status_field<'a>(
    status: &'a str,
    name: &str,
) -> Option<&'a str> {
    for line in status.lines() {
        let Some(rest) = line.strip_prefix(name) else {
            continue;
        };
        let Some(value) = rest.strip_prefix(':') else {
            continue;
        };
        return Some(value.trim());
    }
    return None;
}

/// What:
/// `fn holds_no_file(status: &str) -> bool` says whether a process whose entries cannot be read still cannot hold any file:
/// it has ended,
/// or it is a kernel thread,
/// which has no descriptor table.
/// Why:
/// Neither can hold a record,
/// so neither is uncertainty a removal has to carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsNoFile = (status: string): boolean => (statusField(status, 'State') ?? '').startsWith('Z') || statusField(status, 'Kthread') === '1';
/// ```
pub fn holds_no_file(status: &str) -> bool {
    let state: &str = status_field(status, "State").unwrap_or("");
    if state.starts_with('Z') {
        return true;
    }
    return status_field(status, "Kthread") == Some("1");
}

/// What:
/// `fn real_uid_of(field: &str) -> Option<u32>` is the real uid of a `/proc/<pid>/status` `Uid:` field,
/// which lists the real,
/// the effective,
/// the saved and the file-system uid in that order.
/// Why:
/// The real uid says as whom the process started,
/// which is the owner whose access decides whether it could reach a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realUidOf = (field: string): number | undefined => { const first = field.split(/\s+/u)[0]; return first === undefined ? undefined : Number(first); };
/// ```
pub fn real_uid_of(field: &str) -> Option<u32> {
    let first: &str = field.split_whitespace().next()?;
    return first.parse::<u32>().ok();
}

/// What:
/// `pub fn process_ended(error: &std::io::Error) -> bool` says whether a failed read of a `/proc/<pid>` file means the process is
/// gone.
/// Why:
/// An ended process holds no container and no layer.
/// The open of its files answers "no such file",
/// and the read of one opened before it ended answers "no such process",
/// which a pass of 2026-12-24 met and read as unknown,
/// so that it kept 269 images.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const processEnded = (error: NodeJS.ErrnoException): boolean => error.code === 'ENOENT' || error.code === 'ESRCH';
/// ```
pub fn process_ended(error: &std::io::Error) -> bool {
    return error.kind() == io::ErrorKind::NotFound
        || error.raw_os_error() == Some(rustix::io::Errno::SRCH.raw_os_error());
}
