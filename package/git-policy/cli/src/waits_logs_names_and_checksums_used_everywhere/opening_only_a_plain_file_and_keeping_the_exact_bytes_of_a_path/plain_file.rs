//! What:
//!  Reading a file only when it is a plain one:
//! opened without blocking and without following a link,
//! refused when the open handle is a named pipe,
//! a device or a directory,
//! and never read past a limit;
//! and writing one the same way.
//! Why:
//!  Opening a named pipe for reading waits for a writer that may never come,
//! and a command that waits while it owns a checkout or a worktree blocks every other command that wants it,
//! with nothing said and no end.
//! A file beside a checkout can be made by any process that may write that directory,
//! and a `.git`,
//! a registration's `gitdir`,
//! a journal and a list of files are all read this way,
//! and a name the wrapper writes inside a directory of its own is written this way,
//! so the type is taken from the open handle:
//! a name swapped for a link or a pipe between a check and the open cannot redirect the read or the write,
//!  and the read is bounded by the caller's limit.
//! A file a person names in a configuration is read through a link
//!  (`read_plain_file_through_links`):
//! the pipe is what must not be waited on there,
//!  and a link of the person's own is the path the configuration means.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const bytes = readPlainFile(path, limit); // throws when the file is not a plain one
//! writePlainFile(path, bytes);              // the same, for a name the wrapper writes
//! ```

use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// How many bytes of a small file this reads:
/// a journal,
/// a registration's `gitdir`,
/// a repository's configuration or a list of paths,
/// a Git directory's `commondir` or `HEAD` file,
/// a fetched-heads list or a todo list.
///  A file past the bound is refused with its path named rather than read whole,
/// so no record beside a checkout decides how much memory a command reads.
///  The measurement beside the value,
/// on this repository on 2026-11-09:
/// its `.git/config` is 74,878 bytes and its longest registration `gitdir` 122;
/// and on 2026-11-25 its `.git/config` had grown to 164,616 bytes,
/// its `.git/FETCH_HEAD` was 183,958 bytes,
///  a linked worktree's `commondir` was 6 bytes
/// and a `HEAD` file 21 to 81.
///  A list of unreadable files has no measurement:
/// it holds one path per entry the migration could not read.
/// A worktree's `.git` file is read with the smaller `GIT_FILE_LIMIT`
///  (`worktree_convert_inspection.rs`).
pub const SMALL_FILE_LIMIT: u64 = 1 << 20;

/// The most bytes of a `.git` pointer or a registration file that are read.
pub const GIT_FILE_LIMIT: u64 = 1 << 16;

/// What:
///  The words that refuse everything but a plain file,
///  shared by both opens so the two read alike.
/// Why:
///   A person meets this text when a rules file is not one,
/// and it names what the path holds instead.
const NOT_A_PLAIN_FILE: &str = "it is not a plain file (a named pipe, a device or a directory)";

/// What:
///  Whether the open follows a link the name holds,
///  or refuses it.
/// Why:
///   A named argument reads at the call site,
/// where a bare flag would not.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Links {
    /// The name is the file:
    /// a link is refused,
    /// so a name swapped for one cannot redirect the read.
    NotFollowed,
    /// The name may hold a link to the file,
    /// which is read:
    /// a link of a person's own is the path a configuration means.
    Followed,
}

/// What:
///  The file `path` names,
///  opened without blocking,
/// with `links` deciding whether a link is followed,
///  and nothing about its type asked.
/// Why:
///   One body makes every open of this module,
/// so no caller reaches an open that waits for a writer,
///  and the two readers differ in their flags alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openWith(path, links) { const flags = O_NONBLOCK | O_CLOEXEC | (links === 'followed' ? 0 : O_NOFOLLOW); return openSync(path, 'r', 0o666, flags); }
/// ```
fn open_with(
    path: &Path,
    links: Links,
) -> std::io::Result<std::fs::File> {
    let following: libc::c_int = match links {
        Links::NotFollowed => libc::O_NOFOLLOW,
        Links::Followed => 0,
    };
    return std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC | following)
        .open(path);
}

/// What:
///  The file `path` names,
///  opened without blocking and without following a link,
/// and nothing about its type asked.
/// Why:
///   A caller that only sets a time on a name,
/// or reads a name that may be a directory,
/// needs the open that cannot wait and must not be refused for its type;
/// one body makes that open,
/// so no caller can reach an open that waits for a writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openWithoutBlocking(path: string): File { return openSync(path, 'r', 0o666, O_NONBLOCK | O_CLOEXEC | O_NOFOLLOW); }
/// ```
pub fn open_without_blocking(path: &Path) -> std::io::Result<std::fs::File> {
    return open_with(path, Links::NotFollowed);
}

/// What:
///  The file `path` names,
///  opened without blocking,
/// with `links` deciding whether a link is followed,
///  and refused when the open handle is not a plain file.
/// Why:
///   One body decides what a plain file is,
/// so the two opens differ in their flags alone and neither can be read as a pipe or a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedPlain(path, links) { const file = openWith(path, links); return fstatSync(file).isFile() ? file : refuse(); }
/// ```
fn opened_plain(
    path: &Path,
    links: Links,
) -> std::io::Result<std::fs::File> {
    return require_plain(open_with(path, links)?);
}

/// What:
///  Check the open handle before consuming bytes from it.
/// Why:
///  Both the ordinary open and a lookup in a held directory must reject pipes and directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!fstatSync(file).isFile()) throw new TypeError(notAPlainFile);
/// ```
///
/// # Errors
/// The file type is unknown or is not a regular file.
fn require_plain(file: std::fs::File) -> std::io::Result<std::fs::File> {
    if !file.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            NOT_A_PLAIN_FILE,
        ));
    }
    return Ok(file);
}

/// What:
///  The plain file at `path` itself:
/// opened without blocking and without following a link,
///  and refused when the open handle is a named pipe,
///  a device or a directory.
/// Why:
///   A caller that reads the file line by line needs the handle,
/// and the type is taken from it so a name swapped for a pipe between a check and the open cannot redirect the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openPlainFile(path: string): File; // throws
/// ```
pub fn open_plain_file(path: &Path) -> std::io::Result<std::fs::File> {
    return opened_plain(path, Links::NotFollowed);
}

/// What:
///  The bytes of the plain file at `path`,
///  read through the open `links` makes,
///  and refused when it is larger than `limit`.
/// Why:
///   One body decides the limit for both readers,
/// so the two can differ in the open alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPlainFileWith(path, limit, links) { const file = openedPlain(path, links); ...; }
/// ```
fn read_plain_file_with(
    path: &Path,
    limit: u64,
    links: Links,
) -> std::io::Result<Vec<u8>> {
    #[cfg(test)]
    note_a_read(path);
    return read_bounded(opened_plain(path, links)?, limit);
}

/// What:
///  Read a file relative to an open directory without following a final link.
/// Why:
///  The boot probe should read the table from the very same procfs where it found the thread,
///  even if the name of the directory now reaches another mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return readBounded(requirePlain(openAt(directory, relative, noFollow | nonBlock)), limit);
/// ```
///
/// # Errors
/// Opening the file failed,
/// the open handle refused a read or the contents exceeded the limit.
pub(crate) fn read_plain_file_at(
    directory: impl std::os::fd::AsFd,
    relative: &Path,
    limit: u64,
) -> std::io::Result<Vec<u8>> {
    use rustix::fs::{
        Mode,
        OFlags,
        openat,
    };

    #[cfg(test)]
    note_a_read(relative);
    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOFOLLOW;
    let file = openat(directory, relative, flags, Mode::empty())?;
    return read_bounded(require_plain(file.into())?, limit);
}

/// What:
///  Read a verified file with the caller's byte limit.
/// Why:
///  Read one byte past the limit so a truncated prefix can never look like a full record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = readAtMost(file, limit + 1);
/// if (bytes.length > limit) throw new RangeError();
/// ```
///
/// # Errors
/// The file could not be read or it exceeded the caller's limit.
fn read_bounded(
    file: std::fs::File,
    limit: u64,
) -> std::io::Result<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(&file, limit + 1), &mut bytes)?;
    if bytes.len() as u64 > limit {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "it is larger than this command reads",
        ));
    }
    return Ok(bytes);
}

/// What:
///  The bytes of the plain file at `path`,
/// opened without blocking and without following a link,
/// refused when it is anything else or larger than `limit`.
/// Why:
///   See the module description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPlainFile(path: string, limit: number): Buffer; // throws
/// ```
pub fn read_plain_file(
    path: &Path,
    limit: u64,
) -> std::io::Result<Vec<u8>> {
    return read_plain_file_with(path, limit, Links::NotFollowed);
}

/// What:
///  The bytes of the plain file `path` names,
///  opened without blocking and following a link,
///  refused when the open handle is anything but a plain file or larger than `limit`.
/// Why:
///   A rules file is named in a configuration by a person,
///  who may keep it behind a link of their own:
/// following that link is the path the configuration means,
/// while opening a named pipe for reading waits for a writer that may never come.
/// The type is taken from the open handle here too,
/// so a name swapped for a pipe after a look cannot be read at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPlainFileThroughLinks(path: string, limit: number): Buffer; // throws
/// ```
pub fn read_plain_file_through_links(
    path: &Path,
    limit: u64,
) -> std::io::Result<Vec<u8>> {
    return read_plain_file_with(path, limit, Links::Followed);
}

/// The text of the plain file at `path`,
/// read like `read_plain_file`.
pub fn read_plain_text(path: &Path) -> std::io::Result<String> {
    return read_plain_text_at(path, SMALL_FILE_LIMIT);
}

/// How many bytes of a mount table this reads:
/// the kernel's own,
/// under `/proc/<pid>/mountinfo` or this process's.
/// Why:
///  The number of mounts is the system's state and not this command's:
/// a container's namespace can hold tens of thousands of entries,
/// and each one is read into this process's memory whole.
///  Measured on this host on 2026-11-12:
/// this process's own table was 5,250 bytes.
///  A table past the bound is refused rather than read,
///  and a caller that refuses a mount it cannot see treats the file as one that may be held.
pub const MOUNT_TABLE_LIMIT: u64 = 4 << 20;

/// What:
///  The text of the plain file at `path`,
///  refused when it is larger than `limit` or not text.
/// Why:
///   A file under `/proc` is text the kernel writes,
///  and what it holds can be the system's state or another process's:
///  the limit is the caller's,
///  because one bound for every such file would be too small for a mount table
///  and too large for a process name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPlainTextAt(path: string, limit: number): string;
/// ```
pub fn read_plain_text_at(
    path: &Path,
    limit: u64,
) -> std::io::Result<String> {
    return match String::from_utf8(read_plain_file(path, limit)?) {
        Ok(text) => Ok(text),
        Err(_not_text) => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "it is not text",
        )),
    };
}

/// What:
///  The file `path` names,
/// created when it is not there and emptied when it is,
/// opened without blocking and without following a link,
///  and refused when the open handle is not a plain file.
/// Why:
///   A write that follows a link replaces the file it points at,
/// and one that opens a named pipe waits for a reader;
///  both are entries another process may put at a name the wrapper writes,
/// so the type of what was opened decides and never the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedForWriting(path: string): File { const file = openSync(path, 'w', 0o666, O_NONBLOCK | O_CLOEXEC | O_NOFOLLOW); return fstatSync(file).isFile() ? file : refuse(); }
/// ```
fn opened_for_writing(path: &Path) -> std::io::Result<std::fs::File> {
    let file: std::fs::File = match std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC | libc::O_NOFOLLOW)
        .open(path)
    {
        Ok(opened) => opened,
        // A named pipe opened for writing without a reader answers this at once, so the caller's message says what the name
        //  holds rather than what the kernel calls it.
        Err(error) if error.raw_os_error() == Some(libc::ENXIO) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                NOT_A_PLAIN_FILE,
            ));
        }
        Err(error) => return Err(error),
    };
    if !file.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            NOT_A_PLAIN_FILE,
        ));
    }
    return Ok(file);
}

/// What:
///  Write `bytes` to the plain file at `path`,
/// created when it is not there,
/// opened without blocking and without following a link,
///  and refused when the name holds anything else.
/// Why:
///   See the module description:
/// a write through a link loses the file it points at,
/// and one to a named pipe waits for a reader that may never come.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writePlainFile(path, bytes); // throws when the name holds a link, a pipe, a device or a directory
/// ```
pub fn write_plain_file(
    path: &Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut file: std::fs::File = opened_for_writing(path)?;
    return file.write_all(bytes);
}

/// What:
///  Open the plain file at `path` for reading and writing without changing a byte of it,
///  created empty when it is not there,
///  without blocking and without following a link,
///  and refused when the name holds anything else.
///  `std::io::Result<std::fs::File>` is the open file or the reason there is none.
/// Why:
///  A process takes a hold on such a file (an exclusive `flock`),
///  and some file systems give that hold only on a file opened for writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file = openPlainFileToHold(path); // throws when the name holds a link, a pipe, a device or a directory
/// ```
pub(crate) fn open_plain_file_to_hold(path: &Path) -> std::io::Result<std::fs::File> {
    // What: `OpenOptions` is the builder of an open; `?` returns the error to the caller at once.
    //       No `.truncate(true)`, so what the file holds stays.
    //       `custom_flags` adds the Linux flags: do not block, close in child programs, do not follow a link.
    // Why:  See the function's own comment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = await open(path, O_RDWR | O_CREAT | O_NONBLOCK | O_CLOEXEC | O_NOFOLLOW);
    // ```
    let file: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC | libc::O_NOFOLLOW)
        .open(path)?;
    return require_plain(file);
}

// What: The plain files this thread has read, and the writer that records them.
// Why:  A control says how many files a step opens, which is the cost that a machine under I/O pressure makes a person wait
//       for; a step that reads a queue of thousands of records to use one of them shows here
//       (`doc/planning/cli-git-commit-latency-alpha-11-against-alpha-10.md`). The record is per thread, so controls that
//       nextest runs beside each other do not see one another's reads.
#[cfg(test)]
thread_local! {
    /// The paths read on this thread since the last control took them.
    static READS: std::cell::RefCell<Vec<std::path::PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Records one read of the thread's own list,
/// which the controls read.
#[cfg(test)]
fn note_a_read(path: &Path) {
    READS.with(|reads| {
        reads.borrow_mut().push(path.to_path_buf());
    });
}

/// What:
///  The plain files this thread has read since the last call,
///  taken and forgotten.
/// Why:
///  A control asks what a step it is about to run opens,
///  so the list starts empty at the question rather than at the start of the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = takeReads();
/// ```
#[cfg(test)]
pub(crate) fn take_reads() -> Vec<std::path::PathBuf> {
    return READS.with(|reads| {
        return std::mem::take(&mut *reads.borrow_mut());
    });
}

/// Plain-file controls stay out of the release executable.
#[cfg(test)]
#[path = "plain_file_tests.rs"]
mod tests;
