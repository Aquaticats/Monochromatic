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

/// The Unix option and mode extensions that open a plain file without blocking or following a link.
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
};
/// The path naming the plain file to read or write.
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
    #[cfg(any(test, feature = "test-only-switches"))]
    note_a_read(path);
    return read_bounded(opened_plain(path, links)?, limit);
}

/// What:
///  Open a plain file relative to an open directory without following a final link,
///  without blocking and without waiting,
///  and take its type from the open handle.
/// Why:
///  The boot probe and the add's plan reader hold a folder open,
///  so a name replaced after the folder was checked cannot redirect them,
///  and the type of what they opened is the kind they then check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file = requirePlain(openAt(directory, relative, RDONLY | NONBLOCK | CLOEXEC | NOFOLLOW));
/// ```
///
/// # Errors
/// Opening the file failed,
/// or the open handle is not a regular file.
pub fn open_plain_file_at(
    directory: impl std::os::fd::AsFd,
    relative: &Path,
) -> std::io::Result<std::fs::File> {
    /// The low-level open flags and call that open a named entry relative to a folder.
    use rustix::fs::{
        Mode,
        OFlags,
        openat,
    };

    let flags = OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOFOLLOW;
    let file = openat(directory, relative, flags, Mode::empty())?;
    return require_plain(file.into());
}

/// What:
///  Read a file relative to an open directory without following a final link.
/// Why:
///  The boot probe should read the table from the very same procfs where it found the thread,
///  even if the name of the directory now reaches another mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return readBounded(openPlainFileAt(directory, relative), limit);
/// ```
///
/// # Errors
/// Opening the file failed,
/// the open handle refused a read or the contents exceeded the limit.
pub fn read_plain_file_at(
    directory: impl std::os::fd::AsFd,
    relative: &Path,
    limit: u64,
) -> std::io::Result<Vec<u8>> {
    #[cfg(any(test, feature = "test-only-switches"))]
    note_a_read(relative);
    return read_bounded(open_plain_file_at(directory, relative)?, limit);
}

/// What:
///  Read a verified file with the caller's byte limit.
/// Why:
///  Read one byte past the limit so a truncated prefix can never look like a full record,
///  and the add's plan reader reads the bytes of the very open file whose kind,
///  size and owner it checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = readAtMost(file, limit + 1);
/// if (bytes.length > limit) throw new RangeError();
/// ```
///
/// # Errors
/// The file could not be read or it exceeded the caller's limit.
pub fn read_bounded(
    file: std::fs::File,
    limit: u64,
) -> std::io::Result<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(&file, limit + 1), &mut bytes)?;
    #[cfg(any(test, feature = "test-only-switches"))]
    note_bytes_read(bytes.len());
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

/// How many bytes one read that stops at the first line takes from the file at once.
/// Why:
///  A reflog line is a few hundred bytes,
/// so one chunk holds the line and a caller reads no more of a multi-megabyte file
///  than that chunk,
///  while the chunk keeps the number of read calls small when a sweep reads many branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_LINE_READ_CHUNK = 4096;
/// ```
const FIRST_LINE_READ_CHUNK: usize = 4096;

/// What:
///  The bytes of the plain file at `path` through its first line break,
///  opened without blocking and without following a link,
///  refused when it is anything else or its first line is larger than `limit`.
/// Why:
///  A caller that reads only a reflog's oldest entry,
///  such as the question of what a branch was made from,
///  needs no byte after the first line break,
///  and a reflog grows with every move of its branch while its first line stays put.
///  The limit bounds the first line alone,
///  so a file past it is still read when its first line is short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPlainFileFirstLine(path: string, limit: number): Buffer; // throws
/// ```
pub fn read_plain_file_first_line(
    path: &Path,
    limit: u64,
) -> std::io::Result<Vec<u8>> {
    #[cfg(any(test, feature = "test-only-switches"))]
    note_a_read(path);
    let mut file: std::fs::File = opened_plain(path, Links::NotFollowed)?;
    return read_first_line_bounded(&mut file, limit);
}

/// What:
///  Read chunks from `file` until its first line break or the end,
///  and refuse it when the bytes through that break are more than `limit`.
/// Why:
///  One loop holds both bounds:
///  the first line is kept whole,
///  and no byte past its break is added to the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFirstLineBounded(file: File, limit: number): Buffer {
///   let bytes = Buffer.alloc(0);
///   while (true) {
///     const chunk = file.read(FIRST_LINE_READ_CHUNK);
///     if (chunk.length === 0) return bytes;
///     const at = chunk.indexOf(0x0a);
///     const taken = at === -1 ? chunk.length : at + 1;
///     if (bytes.length + taken > limit) throw new Error('it is larger than this command reads');
///     bytes = Buffer.concat([bytes, chunk.subarray(0, taken)]);
///     if (at !== -1) return bytes;
///   }
/// }
/// ```
fn read_first_line_bounded(
    file: &mut std::fs::File,
    limit: u64,
) -> std::io::Result<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut chunk: [u8; FIRST_LINE_READ_CHUNK] = [0_u8; FIRST_LINE_READ_CHUNK];
    loop {
        let count: usize = std::io::Read::read(file, &mut chunk)?;
        if count == 0 {
            return Ok(bytes);
        }
        #[cfg(any(test, feature = "test-only-switches"))]
        note_bytes_read(count);
        let line_end: Option<usize> = chunk[..count].iter().position(|byte| return *byte == b'\n');
        let taken: usize = match line_end {
            Some(at) => at + 1,
            None => count,
        };
        if bytes.len() as u64 + taken as u64 > limit {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "it is larger than this command reads",
            ));
        }
        bytes.extend_from_slice(&chunk[..taken]);
        if line_end.is_some() {
            return Ok(bytes);
        }
    }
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
    return opened_for_writing_with_mode(path, MODE_OF_A_NEW_FILE);
}

/// The permission bits a new file asks for when its writer names none:
/// reading and writing for everybody,
/// less what the account's `umask` takes away.
/// It is what `std::fs::OpenOptions` asks for too.
const MODE_OF_A_NEW_FILE: u32 = 0o666;

/// What:
///  `opened_for_writing`,
///  with the permission bits a file asks for that is not there yet.
/// Why:
///  A copy of a private file has to be private from its first moment:
///  a program that opened the new file while others could read it keeps reading after the bits are taken away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedForWritingWithMode(path: string, mode: number): File; // openSync(path, 'w', mode, ...)
/// ```
fn opened_for_writing_with_mode(
    path: &Path,
    mode: u32,
) -> std::io::Result<std::fs::File> {
    let file: std::fs::File = match std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(mode)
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
    /// The trait that supplies `write_all` for the plain file.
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
pub fn open_plain_file_to_hold(path: &Path) -> std::io::Result<std::fs::File> {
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
#[cfg(any(test, feature = "test-only-switches"))]
thread_local! {
    /// The paths read on this thread since the last control took them.
    static READS: std::cell::RefCell<Vec<std::path::PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
}

// What:
//  The bytes the reads on this thread took since the last control took them.
// Why:
//  A control that says a read stops at a reflog's first line counts bytes rather than time,
//  and the count must not grow with the rest of the file.
//
// In TS you'd write (pseudocode):
// ```ts
// const BYTES_READ = 0;
// ```
#[cfg(any(test, feature = "test-only-switches"))]
thread_local! {
    /// The bytes read on this thread since the last control took them.
    static BYTES_READ: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Counts bytes this thread's plain-file reads returned from the operating system.
/// Why:
///  Every bounded read records the bytes it took,
///  including the bytes one chunk holds past a first line break.
#[cfg(any(test, feature = "test-only-switches"))]
fn note_bytes_read(count: usize) {
    BYTES_READ.with(|bytes| {
        bytes.set(bytes.get() + count as u64);
    });
}

/// What:
///  The bytes this thread's plain-file reads took since the last call,
///  taken and forgotten.
/// Why:
///  A control asks how much a step it is about to run read,
///  so the count starts empty at the question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = takeBytesRead();
/// ```
#[cfg(any(test, feature = "test-only-switches"))]
pub fn take_bytes_read() -> u64 {
    return BYTES_READ.with(|bytes| {
        return bytes.replace(0);
    });
}
/// Records one read of the thread's own list,
/// which the controls read.
#[cfg(any(test, feature = "test-only-switches"))]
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
#[cfg(any(test, feature = "test-only-switches"))]
pub fn take_reads() -> Vec<std::path::PathBuf> {
    return READS.with(|reads| {
        return std::mem::take(&mut *reads.borrow_mut());
    });
}

/// How many bytes one read of a plain copy takes.
///  The index of this repository held about four megabytes on 2026-12-25,
///  so its copy takes a handful of reads,
///  and a larger file takes no more memory than one piece.
const COPY_CHUNK_BYTES: usize = 1 << 20;

/// What:
///  Copies the file `source` names to `destination` by reading and writing its bytes,
///  gives the copy the source's permission bits,
///  and answers the number of bytes written.
///  A link at the source is followed,
///  as `std::fs::copy` follows it,
///  and a link at the destination is refused.
/// Why:
///  `std::fs::copy` asks Linux to copy from file to file,
///  which ZFS answers with a block clone,
///  and a clone of a file written a moment ago waits until the pool has written that round out.
///  On 2026-12-25 one round took 323.8 s and held four commits,
///  whose index was such a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copied = copyFileBytesByReadingAndWriting(source, destination); // throws on failure
/// ```
pub fn copy_file_bytes_by_reading_and_writing(
    source: &Path,
    destination: &Path,
) -> std::io::Result<u64> {
    let (mut input, mut output): (std::fs::File, std::fs::File) =
        opened_for_a_copy(source, destination)?;
    return copy_open_bytes_by_reading_and_writing(&mut input, &mut output);
}

/// What:
///  The two files of one plain copy,
///  open,
///  the destination empty and with the permission bits of the source.
/// Why:
///  A copy that fails or is killed half-way leaves what it wrote.
///  With the bits set after the bytes,
///  that rest of a private file could be read by other accounts.
///  A destination that was there before keeps its own bits when it is opened,
///  so they are set on the open file as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openedForACopy(source: string, destination: string): [File, File]; // fchmod before the first write
/// ```
fn opened_for_a_copy(
    source: &Path,
    destination: &Path,
) -> std::io::Result<(std::fs::File, std::fs::File)> {
    let input: std::fs::File = opened_plain(source, Links::Followed)?;
    let permissions: std::fs::Permissions = input.metadata()?.permissions();
    let output: std::fs::File =
        opened_for_writing_with_mode(destination, permissions.mode() & PERMISSION_BITS)?;
    output.set_permissions(permissions)?;
    return Ok((input, output));
}

/// The bits of a file's mode that are permissions:
/// the rest says what kind of file it is.
const PERMISSION_BITS: u32 = 0o7777;

/// What:
///  Reads `reader` in pieces until it answers end of file,
///  writes every piece to `writer`,
///  and answers the number of bytes written.
/// Why:
///  A caller that opened its two files itself,
///  because their times or their creation matter to it,
///  copies between those two and not between whatever the names hold by then.
///  `std::io::copy` between two files is the block clone `copy_file_bytes_by_reading_and_writing` is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let total = 0; for (;;) { const n = reader.read(buffer); if (n === 0) break; writer.write(buffer.subarray(0, n)); total += n; } return total;
/// ```
pub fn copy_open_bytes_by_reading_and_writing(
    reader: &mut dyn std::io::Read,
    writer: &mut dyn std::io::Write,
) -> std::io::Result<u64> {
    let mut buffer: Vec<u8> = vec![0_u8; COPY_CHUNK_BYTES];
    let mut copied: u64 = 0;
    loop {
        let read: usize = match reader.read(buffer.as_mut_slice()) {
            Ok(0) => break,
            Ok(count) => count,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        writer.write_all(&buffer[..read])?;
        copied += read as u64;
    }
    return Ok(copied);
}

/// Plain-file controls stay out of the release executable.
#[cfg(test)]
#[path = "plain_file_tests.rs"]
mod tests;
