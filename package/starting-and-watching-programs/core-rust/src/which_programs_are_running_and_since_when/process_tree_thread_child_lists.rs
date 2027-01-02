//! What:
//!  The process numbers below one process,
//!  read from the kernel's per-thread child lists.
//! Why:
//!  A notice that looks many times must not pay a pass over `/proc` for each look,
//!  and one walk of the kernel's child lists is about nine hundred times cheaper
//!  (the measurement is in the doc of `descendant_numbers_from_thread_lists`).
//!  What this look answers is a set of numbers and never a start time,
//!  so a caller that ends what it finds still reads the tree itself
//!  (`process_tree.rs` and `descendants_of`).
//!
//! Files beside this one,
//!  and why the tree is not one file:
//!  `process_tree.rs` holds the tree itself,
//!  read from `/proc` with the start time that proves each member,
//!  and re-exports this file's one question so no caller changes.
//!  `rust/max-lines` splits the tree by role,
//!  and the cheap look through the kernel's own child lists is the role a reader can hold alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const numbers = descendantNumbersFromThreadLists(root); // undefined without the kernel's lists
//! ```

/// Import the borrowed filesystem path a file under `/proc` is named by.
#[cfg(target_os = "linux")]
use std::path::Path;
/// What:
///  The process numbers below `root`,
/// read from the kernel's per-thread child lists.
/// Why:
///   A notice that looks many times must not pay a pass over `/proc` for each look.
/// Measured on 2026-11-09 on this host (1,210 entries in `/proc`;
/// the load average was 44 on 6 threads when the runs ended and 91 an hour before them):
/// one pass reading every `/proc/<pid>/stat` took 17.6 ms at the median and 19.7 ms at most over 30 looks,
/// and one walk of the child lists 19.6 microseconds at the median and 26.3 at most over 30 walks,
/// about 900 times cheaper.
///  The kill still reads all of `/proc` (`descendants_of`),
/// because that read names the start time that proves a process is still the one that was found.
/// Nothing is returned when the kernel has no child lists (`CONFIG_PROC_CHILDREN` off or a `/proc` that is not there),
/// so the caller can read `/proc` instead.
///  A child of any thread of `root` is below it:
/// the list of the thread that started it is the one that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const numbers = descendantNumbersFromThreadLists(root); // undefined without the kernel's lists
/// ```
#[cfg(target_os = "linux")]
pub fn descendant_numbers_from_thread_lists(root: i32) -> Option<Vec<i32>> {
    let mut frontier: Vec<i32> = child_numbers_of(root)?;
    let mut below: Vec<i32> = Vec::new();
    while let Some(pid) = frontier.pop() {
        below.push(pid);
        frontier.extend(child_numbers_of(pid).unwrap_or_default());
    }
    return Some(below);
}

/// How many bytes of one thread's list of children this reads.
/// Why:
///  The list is one number per child,
///  so its length is the number of children a process started,
///  which is the system's state and not this command's:
///  1 MiB holds about forty thousand children,
///  and a list past it is not used rather than read whole.
#[cfg(target_os = "linux")]
const CHILDREN_BYTES_AT_MOST: u64 = 1 << 20;

/// What:
///  The words that refuse everything but a plain file:
///  a named pipe,
///  a device or a directory.
/// Why:
///   A person meets this text when a file this read cannot take is not a plain file,
/// and it names what the path holds instead.
#[cfg(target_os = "linux")]
const NOT_A_PLAIN_FILE: &str = "it is not a plain file (a named pipe, a device or a directory)";

/// What:
///  The refusal of a file larger than the caller's bound.
/// Why:
///   A bound is what keeps a file under `/proc` from deciding how much memory a command reads,
/// and the refusal says which of the reader's two limits was met.
#[cfg(target_os = "linux")]
const TOO_LARGE: &str = "it is larger than this command reads";

/// What:
///  The refusal of bytes that are not text.
/// Why:
///   Both readers of the kernel's own text files parse the text they read,
///  so bytes that are not text are refused where they are read rather than where they are parsed.
#[cfg(target_os = "linux")]
const NOT_TEXT: &str = "it is not text";

/// What:
///  The text of the plain file at `path`,
///  read without blocking and without following a link,
///  refused when the open handle is anything else,
///  and refused past `limit` bytes or when its bytes are not text.
///  `&Path` lends a path and `u64` is the bound the caller chose.
/// Why:
///   A file under `/proc` is text the kernel writes,
///  and its name can be swapped for a pipe or a device:
///  an open that cannot wait and a type taken from the open handle
///  are the only two things that keep a command from being held or redirected there.
///  Both readers of this library read the kernel's own small text files with this one function,
///  so a change to how one such file is read is a change to both,
///  and neither can drop a step the other keeps.
///  `rustix`'s `open` is the published crate's call that asks for the flags,
///  which the standard library's `File::open` cannot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readProcTextAt(path: string, limit: number): string;
/// ```
#[cfg(target_os = "linux")]
pub(crate) fn read_proc_text_at(
    path: &Path,
    limit: u64,
) -> std::io::Result<String> {
    // What: `rustix::fs::open` is the published crate's `open(2)`, `OFlags` are the flags it passes, and `Mode` is the
    //  creation mode, which this read uses nothing of.
    // Why: `NOFOLLOW` refuses a link, `NONBLOCK` answers at once rather than waiting for a writer of a pipe, and
    //  `CLOEXEC` keeps the handle away from any child.
    // In TS: `openSync(path, 'r', 0o666, O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC)`
    let opened: std::os::fd::OwnedFd = rustix::fs::open(
        path,
        rustix::fs::OFlags::RDONLY
            | rustix::fs::OFlags::NONBLOCK
            | rustix::fs::OFlags::CLOEXEC
            | rustix::fs::OFlags::NOFOLLOW,
        rustix::fs::Mode::empty(),
    )?;
    // What: `File::from` takes the open descriptor over, so the standard library reads it and the handle closes when
    //  this value drops.
    // Why: the type is taken from the open handle, so a name swapped for a pipe between the open and the read is never
    //  waited on.
    // In TS: `const file = new FileHandle(fd)`
    let file: std::fs::File = std::fs::File::from(opened);
    // What: `metadata()` is `stat(2)` of the open handle, and `is_file()` says it is a regular file.
    // Why: `/proc` entries are regular files, and anything else at that name is refused instead of read: a directory
    //  fails a read anyway, and a pipe that a writer never comes to would read as no bytes at all.
    // In TS: `if (!statSync(file).isFile()) throw new Error(NOT_A_PLAIN_FILE)`
    if !file.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            NOT_A_PLAIN_FILE,
        ));
    }
    // What: `Read::take(limit + 1)` puts one byte more than the bound in front of the reader, and `read_to_end` reads
    //  every byte it is given into `Vec<u8>`.
    // Why: a byte past the bound is what tells a file that fits from one that does not.
    // In TS: `const bytes = readAllSync(file, limit + 1)`
    let mut bytes: Vec<u8> = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(&file, limit + 1), &mut bytes)?;
    // What: `len()` is the count of bytes read, and `as u64` widens it to compare with the bound.
    // Why: a file past the bound is refused rather than read into memory, which is the whole reason for a bound.
    // In TS: `if (bytes.length > limit) throw new Error(TOO_LARGE)`
    if bytes.len() as u64 > limit {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            TOO_LARGE,
        ));
    }
    // What: `String::from_utf8` answers the text or the bytes that are not one, and `match` returns the pair's answer.
    // Why: every caller parses text, so text is the only answer it can use.
    // In TS: `return new TextDecoder().decode(bytes)`
    return match String::from_utf8(bytes) {
        Ok(text) => Ok(text),
        Err(_not_text) => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            NOT_TEXT,
        )),
    };
}

/// The process numbers of the children `pid` started,
/// from the list of every one of its threads,
/// and nothing when it has no child list at all.
#[cfg(target_os = "linux")]
fn child_numbers_of(pid: i32) -> Option<Vec<i32>> {
    let tasks = std::fs::read_dir(format!("/proc/{pid}/task")).ok()?;
    let mut found: Vec<i32> = Vec::new();
    let mut read_one: bool = false;
    for task in tasks.flatten() {
        // What: the one reader of the kernel's own text files, which refuses a link, a pipe, a device, a directory, a
        //  list past the bound and bytes that are not text.
        // Why: a thread whose list this kernel does not offer is skipped, exactly as a list it refuses is.
        // In TS: `const text = readProcTextAt(join(task.path(), 'children'), CHILDREN_BYTES_AT_MOST)` inside a try
        let Ok(text): std::io::Result<String> = read_proc_text_at(
            task.path().join("children").as_path(),
            CHILDREN_BYTES_AT_MOST,
        ) else {
            continue;
        };
        read_one = true;
        for word in text.split_ascii_whitespace() {
            if let Ok(member) = word.parse::<i32>() {
                found.push(member);
            }
        }
    }
    if !read_one {
        return None;
    }
    return Some(found);
}

/// Only Linux lists child processes;
/// elsewhere nothing is found and the caller reads `/proc`.
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(target_os = "linux"))]
pub fn descendant_numbers_from_thread_lists(_root: i32) -> Option<Vec<i32>> {
    return None;
}
