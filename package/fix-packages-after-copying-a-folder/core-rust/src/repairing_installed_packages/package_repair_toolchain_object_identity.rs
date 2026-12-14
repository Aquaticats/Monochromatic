//! What:
//!  The object a name holds,
//!  as device,
//!  inode,
//!  size and write time,
//!  and the comparisons the repair makes with it:
//!  whether a launcher record names another checkout's lock,
//!  however that lock is spelled,
//!  and whether the object at a name is still the one a pass judged,
//!  the program a record says its launcher runs,
//!  and the one bounded read both readers of the launcher directory take.
//! Why:
//!  `package_repair_toolchain.rs` would otherwise pass the file-size limit,
//!  and one file has many spellings:
//!  a link to the worktree,
//!  a path that walks into a directory and back out of it,
//!  and a bind mount of the same folder all resolve to one object,
//!  so the comparison is the object's and it lives in a file of its own.
//!  The read is here because the record whose lock this file's comparison reads is the first of those readers,
//!  and the lock beside it is read by the second through the same body.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const identityOf = (path: string) => [statSync(path).dev, statSync(path).ino, statSync(path).size, statSync(path).mtime];
//! ```

/// Import the one lock file name a worktree holds.
use super::names_and_bounds::CHROMAPM_LOCK_FILE;
/// Import the slot a control stands a concurrent writer in,
/// which only a control build has,
/// and which a build of this crate as a library keeps as well,
/// because a depending crate's tests reach the reader.
#[cfg(any(test, feature = "test-only-switches"))]
use super::names_and_bounds::WHEN_THE_RECORD_IS_OPENED;
/// Import the record's keys that name its lock and its program.
use super::names_and_bounds::{
    LOCK_KEY,
    PROGRAM_KEY,
};
/// Import the byte bound a record is read at and the log tag.
use super::names_and_bounds::{
    LONGEST_RECORD,
    TAG,
};
/// Import native paths.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  The object a name held:
///  its device and inode,
///  its size,
///  and the moment it was written.
/// Why:
///   A launcher a concurrent install writes is a new object under the same name
///   (the toolchain program places it with a rename),
///   so an object equal in all four is the one the pass classified and no other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Identity = { device: bigint; inode: bigint; size: bigint; modified: [bigint, bigint] };
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Identity {
    /// The device the object is on.
    device: u64,
    /// Its inode.
    inode: u64,
    /// Its size in bytes.
    size: u64,
    /// When it was last written,
    /// in whole seconds since the epoch.
    modified_seconds: i64,
    /// And the nanoseconds of that moment.
    modified_nanoseconds: i64,
}

/// What:
///  The object `path` names now,
///  or nothing when it is not there.
/// Why:
///   A launcher is compared with the object the pass classified,
///  and an absent one was removed by someone else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = (path) => { const s = statSync(path); return [s.dev, s.ino, s.size, s.mtime]; };
/// ```
pub(super) fn identity_of(path: &Path) -> Option<Identity> {
    return identity_from(std::fs::symlink_metadata(path).ok()?);
}

/// What:
///  The object `path` names once every link and relative segment on the way is resolved.
/// Why:
///   A record's `lockFile` may name one file through any spelling,
///  so what is compared is the object and not the text:
///  a link to the worktree,
///  a path through `..` and a bind mount of the same folder all resolve to one object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identityFollowingLinks = (path) => { const s = statSync(path); return [s.dev, s.ino, s.size, s.mtime]; };
/// ```
fn identity_following_links_of(path: &Path) -> Option<Identity> {
    return identity_from(std::fs::metadata(path).ok()?);
}

/// What:
///  The identity of one looked-up object.
/// Why:
///   Both looks above hand the same four numbers on,
///  so the comparison between them cannot differ.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identityFrom = (found) => ({ device: found.dev, inode: found.ino, size: found.size, modified: found.mtime });
/// ```
fn identity_from(found: std::fs::Metadata) -> Option<Identity> {
    use std::os::unix::fs::MetadataExt as _;
    return Some(Identity {
        device: found.dev(),
        inode: found.ino(),
        size: found.size(),
        modified_seconds: found.mtime(),
        modified_nanoseconds: found.mtime_nsec(),
    });
}

/// What:
///  This worktree's own toolchain lock,
///  as a record spells it and as the filesystem resolves it,
///  so a record that names either spelling is not a copy of another checkout's.
/// Why:
///  One read of that pair serves every record of a pass,
///  and the removal asks the same question again of the bytes it holds,
///  so the two answers cannot be given by different comparisons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const own = (destination) => ({ own: join(destination, 'chromapm.lock.json'), real: realpath(destination) + '/chromapm.lock.json' });
/// ```
pub(super) struct ThisWorktreesLock {
    /// The lock's name as a record spells it.
    spelling: PathBuf,
    /// The same name as the filesystem resolves the worktree,
    /// for a name whose object cannot be read.
    real: Option<PathBuf>,
    /// The object the lock is,
    /// when it is there.
    identity: Option<Identity>,
}

impl ThisWorktreesLock {
    /// The lock of `destination`.
    pub(super) fn of(destination: &Path) -> ThisWorktreesLock {
        // What: `join` appends the lock's name to the worktree's path.
        // Why:  a record's `lockFile` is a path, so the worktree's own lock is compared as one.
        // In TS: `const own = join(destination, 'chromapm.lock.json');`
        let own: PathBuf = destination.join(CHROMAPM_LOCK_FILE);
        // What: `canonicalize` resolves every link and `..` of the worktree itself, and `map` appends the lock's name
        //  to it, while `ok()` turns a refusal into the absent variant of `Option`.
        // Why:  a record may name the lock through a link to the worktree, and the resolved spelling is what that is.
        // In TS: `const resolved = (() => { try { return realpathSync(destination); } catch { return undefined; } })()?.concat('/chromapm.lock.json')`
        let real: Option<PathBuf> = std::fs::canonicalize(destination)
            .ok()
            .map(|root: PathBuf| return root.join(CHROMAPM_LOCK_FILE));
        // What: `identity_following_links_of` is `stat(2)` of the name with its links followed.
        // Why:  a lock behind a link of the person's own is the lock the worktree means.
        // In TS: `const identity = identityFollowingLinks(own);`
        let identity: Option<Identity> = identity_following_links_of(own.as_path());
        // What: the tail expression builds the record of this worktree's own lock from the three values.
        // Why:  every question below reads one value made once, so two records cannot be judged by two reads.
        // In TS: `return { spelling: own, real, identity };`
        return ThisWorktreesLock {
            spelling: own,
            real,
            identity,
        };
    }

    /// Whether `record` names a lock other than this worktree's:
    /// `Some(true)` when it does,
    /// `Some(false)` when it names this one,
    /// and nothing when it cannot be read as a record holding a lock.
    /// Why:
    ///   One file has many spellings,
    /// and a record may name this worktree's lock through a link to the worktree,
    ///  a path that walks into a directory and back out of it,
    /// or a bind mount of the same folder:
    ///  every one of them resolves to the same object,
    /// and only the object's identity tells that from a copy of another
    ///  checkout's lock.
    ///  Comparing spellings deleted a record an install had just written,
    /// which is why the comparison is the object's.
    ///  A name whose object cannot be read (a lock that is gone) falls back to the two spellings this release writes.
    pub(super) fn names_another_lock(
        &self,
        record: &Path,
    ) -> Option<bool> {
        let named: PathBuf = lock_named_by_record(record)?;
        if let Some(theirs) = identity_following_links_of(named.as_path())
            && let Some(ours) = self.identity
        {
            // What: `!=` compares the two objects, and the value is wrapped in `Some` because the record answered.
            // Why:  an object that is not ours is another checkout's lock, which is the stale state.
            // In TS: `return theirs !== ours`
            return Some(ours != theirs);
        }
        // What: the record's own spelling is compared with this worktree's lock's spelling, written and resolved,
        //  because no object answered the question above.
        // Why:  a lock that is gone leaves only its name to compare.
        // In TS: `const mine = named === spelling || named === real;`
        let mine: bool = self.spelling == named
            || self
                .real
                .as_ref()
                .is_some_and(|real: &PathBuf| return *real == named);
        // What: the tail expression answers "another lock" when the spelling is not this worktree's.
        // Why:  a record naming a lock that is not here is a copy of another checkout's layout.
        // In TS: `return !mine;`
        return Some(!mine);
    }
}

/// What:
///  Run the replacement a control queued,
///  once,
///  at the one instruction before this release opens a launcher record.
/// Why:
///   A record is a file another command may replace at any moment,
///  and the window between a look at its name and its open cannot be timed from a fixture;
///  a control that shows what the read does in that window stands in it here.
///  The slot is per thread and absent from a release build,
///  so controls running beside each other never see one another's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aControlMayReplaceTheRecordNow() { const replace = take(); if (replace) replace(); }
/// ```
#[cfg(any(test, feature = "test-only-switches"))]
fn a_control_may_replace_the_record_now() {
    let Some(replace) =
        WHEN_THE_RECORD_IS_OPENED.with(|cell: &std::cell::RefCell<Option<Box<dyn FnOnce()>>>| {
            return cell.borrow_mut().take();
        })
    else {
        return;
    };
    replace();
}

/// What:
///  The words that refuse everything but a plain file:
///  a named pipe,
///  a device or a directory.
/// Why:
///   A record or a lock that is one of those is left alone,
///  and the diagnostic log names what the path holds instead.
const NOT_A_PLAIN_FILE: &str = "it is not a plain file (a named pipe, a device or a directory)";

/// What:
///  The refusal of a file larger than the bound the caller reads at.
/// Why:
///   The bound is what keeps a file at a record's name from deciding how much memory a command reads,
///  and the refusal says which of the reader's two limits was met.
const TOO_LARGE: &str = "it is larger than this command reads";

/// What:
///  The refusal of bytes that are not text.
/// Why:
///   A launcher record is JSON and is parsed from text,
///  so bytes that are not text are refused where they are read.
const NOT_TEXT: &str = "it is not text";

/// What:
///  At most `limit` bytes of the plain file at `path`,
///  read without blocking,
///  and refused when the open handle is anything else.
///  `follow` says whether a link of the person's own is followed.
/// Why:
///   A copy of a worktree can leave anything at a name in its launcher directory,
///  and opening a named pipe for reading waits for a writer that may never come,
///  so the flags are asked for at the open and the type is taken from the open handle;
///  `rustix`'s `open` is the published crate's call that asks for them.
///  The launcher records and the lock beside them share this one read,
///  so a file here cannot be read in a way the other reader does not.
///  The process library has a reader of its own for the kernel's own text files,
///  and this file may name no file of it and the two libraries share no file-reading call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAtMost(path: string, limit: number, follow: boolean): Buffer;
/// ```
pub fn read_at_most(
    path: &Path,
    limit: u64,
    follow: bool,
) -> std::io::Result<Vec<u8>> {
    // What: `OFlags` is the flag list `open(2)` takes, `Mode` is a creation mode this read uses nothing of, and
    //  `RDONLY` asks for nothing but reading.
    // Why: `NONBLOCK` answers at once instead of waiting for a writer of a pipe, `CLOEXEC` keeps the handle from a
    //  child, and `NOFOLLOW` is left off only where the lock's own link is the file the worktree means.
    // In TS: `const flags = O_RDONLY | O_NONBLOCK | O_CLOEXEC | (follow ? 0 : O_NOFOLLOW)`
    let mut flags: rustix::fs::OFlags =
        rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::NONBLOCK | rustix::fs::OFlags::CLOEXEC;
    if !follow {
        flags |= rustix::fs::OFlags::NOFOLLOW;
    }
    // What: `rustix::fs::open` is the published crate's `open(2)`, and it answers the descriptor it opened.
    // Why: an open that cannot wait is the only thing that keeps a pipe at a record's name from holding the command.
    // In TS: `const opened = openSync(path, 'r', 0o666, flags)`
    let opened: std::os::fd::OwnedFd = rustix::fs::open(path, flags, rustix::fs::Mode::empty())?;
    // What: `File::from` takes the open descriptor over, so the standard library reads it and close(2) runs when this
    //  value drops.
    // Why: the type is taken from the open handle, so a name swapped for a pipe after a look is refused here.
    // In TS: `const file = new FileHandle(opened)`
    let file: std::fs::File = std::fs::File::from(opened);
    // What: `metadata()` is `stat(2)` of the open handle, and `is_file()` says it is a regular file.
    // Why: a directory or a device at a record's name is refused rather than read.
    // In TS: `if (!statSync(file).isFile()) throw new Error(NOT_A_PLAIN_FILE)`
    if !file.metadata()?.file_type().is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            NOT_A_PLAIN_FILE,
        ));
    }
    // What: `Read::take(limit + 1)` puts one byte more than the bound in front of the reader, and `read_to_end` reads
    //  every byte into `Vec<u8>`.
    // Why: a byte past the bound is what tells a file that fits from one that does not.
    // In TS: `const bytes = readAllSync(file, limit + 1)`
    let mut bytes: Vec<u8> = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(&file, limit + 1), &mut bytes)?;
    // What: `len()` is the count of bytes read, and `as u64` widens it to compare with the bound.
    // Why: a file past the bound is refused rather than read into memory.
    // In TS: `if (bytes.length > limit) throw new Error(TOO_LARGE)`
    if bytes.len() as u64 > limit {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            TOO_LARGE,
        ));
    }
    // What: the function's tail expression answers the bytes it read.
    // Why: the lock beside a record is read as bytes, so this reader cannot convert to text on its way out.
    // In TS: `return bytes;`
    return Ok(bytes);
}

/// What:
///  The text of the plain file at `path`,
///  read like `read_at_most` without following a link,
///  and refused when its bytes are not text.
/// Why:
///   A launcher record is JSON that is parsed from text,
///  and bytes that are not text are refused where they are read rather than where they are parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTextAtMost(path: string, limit: number): string;
/// ```
pub fn read_text_at_most(
    path: &Path,
    limit: u64,
) -> std::io::Result<String> {
    // What: the bytes of the record, read through the one bounded read above.
    // Why: one body decides the flags and the bound for both readers of the launcher directory.
    // In TS: `const bytes = readAtMost(path, limit, false);`
    let bytes: Vec<u8> = read_at_most(path, limit, false)?;
    // What: `String::from_utf8` answers the text or the bytes that are not one, and `match` returns the pair's answer.
    // Why: the record is parsed as JSON, so text is the only answer the caller can use.
    // In TS: `return new TextDecoder().decode(bytes)`
    return match String::from_utf8(bytes) {
        Ok(text) => Ok(text),
        Err(_not_text) => Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            NOT_TEXT,
        )),
    };
}

/// What:
///  The launcher record at `path`,
///  read through the one bounded read,
///  or nothing when this release cannot read it as a record.
/// Why:
///   Every key a record carries is read from one body,
///  so a record this repair reads for its lock and one it reads for its program are read the same way,
///  and a control that replaces a record stands in one window rather than in two.
///  The record is read the way the lock beside it is read (`read_at_most`):
///  opened without blocking and without following a link,
///  refused unless the open handle is a plain file,
///  and never read past `LONGEST_RECORD`.
///  A named pipe at that name therefore holds neither the add's thread nor a job of the service's pool,
///  a name swapped for one after any look is refused at the open rather than waited on,
///  and no file at that name decides how much memory a command reads.
///  A record refused there is left alone,
///  which is what a record this release cannot read already gets:
///  the add answers and goes on,
///  the repair asks the record again on its next pass,
///  the diagnostic log names the file and what refused it,
///  and the person sees no line of this repair unless another record asks for work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordAt(path: string): unknown | undefined;
/// ```
fn record_at(path: &Path) -> Option<serde_json::Value> {
    // What: a control's replacement of the record, run once at the one instruction before this release opens it.
    // Why:  the window between a look at the record's name and its open cannot be timed from a fixture.
    // In TS: `aControlMayReplaceTheRecordNow()`
    #[cfg(any(test, feature = "test-only-switches"))]
    a_control_may_replace_the_record_now();
    let text: String = match read_text_at_most(path, LONGEST_RECORD) {
        Ok(text) => text,
        Err(error) => {
            tracing::debug!(
                tag = TAG,
                message = format!(
                    "{} is no launcher record this release reads, so it is left ({error})",
                    path.display()
                )
                .as_str(),
            );
            return None;
        }
    };
    // What: `from_str` parses the text as JSON, and `ok()` turns a refusal into the absent variant of `Option`.
    // Why:  the record is one JSON object, and text that is not one is left alone as a record this release cannot read.
    // In TS: `return JSON.parse(text)`
    return serde_json::from_str::<serde_json::Value>(text.as_str()).ok();
}

/// What:
///  The lock file a launcher record names,
/// when the record can be read and holds the key.
///  `Option<PathBuf>` is "the path,
/// or no answer".
/// Why:
///   A record that cannot be read,
/// is not JSON or names no lock is left alone,
/// and each step of reading it may fail the same way.
///  A record naming another checkout's lock is what the repair is looking for,
/// and this is the one place that answer is taken from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockNamedByRecord(path: string): string | undefined;
/// ```
pub(super) fn lock_named_by_record(path: &Path) -> Option<PathBuf> {
    let record: serde_json::Value = record_at(path)?;
    let lock: &str = record.get(LOCK_KEY).and_then(serde_json::Value::as_str)?;
    // What: `PathBuf::from` owns a copy of the name the record carries, whose sibling `&Path` borrows one.
    // Why:  the caller keeps the path past the record's own bytes.
    // In TS: `return lock;`
    return Some(PathBuf::from(lock));
}

/// What:
///  The installed program a launcher record says its launcher runs,
///  when the record can be read and holds the key.
/// Why:
///   A worktree whose own link to the toolchain program is missing still has the launcher the install wrote,
///  and the program that launcher names is the one the machine-wide install holds,
///  so the repair can start a program this worktree already has rather than reporting none.
///  The path is the one the record carries,
///  never a path this library builds:
///  where an install puts its programs is the program's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programNamedByRecord(path: string): string | undefined;
/// ```
pub(super) fn program_named_by_record(path: &Path) -> Option<PathBuf> {
    let record: serde_json::Value = record_at(path)?;
    let program: &str = record
        .get(PROGRAM_KEY)
        .and_then(serde_json::Value::as_str)?;
    // What: the owned path of the program, copied out of the record's bytes.
    // Why:  the caller asks the filesystem about it after the record's text is gone.
    // In TS: `return program;`
    return Some(PathBuf::from(program));
}
