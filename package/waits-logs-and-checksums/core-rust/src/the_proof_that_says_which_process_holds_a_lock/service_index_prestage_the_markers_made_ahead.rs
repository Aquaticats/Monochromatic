//! What:
//!  The markers this service keeps made ahead of the landing that asks for one:
//!  the marked file that becomes the index lock,
//!  the slot one making fills,
//!  the record of every file made,
//!  and the one step in which a marker's file is created and recorded.
//! Why:
//!   The file of a marker must be flushed before a landing can place it,
//!  so the making runs beside the landing and its file is recorded
//!  before the service's own sweep may remove it.
//!  They live beside the making and the taking,
//!  because that file is at the line bound the repository linter enforces (`rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // landing/serviceIndexPrestageTheMarkersMadeAhead.ts
//! export type Prestaged = { staged: PathBuf; held: File; marker: string; identity: WrittenMarker };
//! const madeAhead: MadeAhead[] = [];
//! ```

/// The error the blocking job returns when it cannot run.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError;
/// Runs the blocking job that makes one marker.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Reads a marker file's metadata and opens it with no-follow flags.
use std::os::unix::fs::{
    MetadataExt,
    OpenOptionsExt as _,
};
/// The lock path a slot is for and the path of the marker file made for it.
use std::path::{
    Path,
    PathBuf,
};
/// The flag a caller clears when a made-ahead marker is no longer wanted.
use std::sync::atomic::AtomicBool;
/// The handle that waits for the job making a slot's marker.
use tokio::task::JoinHandle;
/// What:
///  The fields of a marker file that no other file can share:
///  its device,
///  inode,
///  size,
///  birth time where the filesystem reports one,
///  and change time to the nanosecond.
/// Why:
///  A device and inode are reused at once on ext4 when a file is removed and another takes its name,
///  while the birth time,
///  size and change time of the new file differ from those of the marker written there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenMarker = { device: number; inode: number; size: number; bornNs?: bigint; changeTimeSeconds: number; changeTimeNanoseconds: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WrittenMarker {
    /// The device of the file the making wrote.
    pub device: u64,
    /// The inode of the file the making wrote.
    pub inode: u64,
    /// The size in bytes of the file the making wrote.
    pub size: u64,
    /// The birth time in nanoseconds since the Unix epoch,
    /// where the filesystem reports one.
    pub born_ns: Option<u128>,
    /// The change time of the file the making wrote,
    /// in whole seconds since the Unix epoch.
    pub change_time_seconds: i64,
    /// The nanoseconds of that change time.
    pub change_time_nanoseconds: i64,
}

/// What:
///  The birth time of a file in nanoseconds since the Unix epoch,
///  where the filesystem reports one.
/// Why:
///  A freed inode number can be handed out again at once while the change time is not yet another tick;
///  the birth time is the file's own and stays with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const birthNs = (meta: Metadata) => { try { return BigInt(meta.createdMs) * 1000000n } catch { return undefined } };
/// ```
pub fn birth_ns_of(on_disk: &std::fs::Metadata) -> Option<u128> {
    let born: std::time::SystemTime = on_disk.created().ok()?;
    return match born.duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => Some(elapsed.as_nanos()),
        Err(_) => None,
    };
}

/// What:
///  Reads a `WrittenMarker` from the metadata of the file the making wrote.
/// Why:
///  The making records the identity once,
///  and every later comparison uses the same fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writtenMarkerOf(onDisk: Metadata): WrittenMarker
/// ```
pub fn written_marker_of(on_disk: &std::fs::Metadata) -> WrittenMarker {
    return WrittenMarker {
        device: on_disk.dev(),
        inode: on_disk.ino(),
        size: on_disk.len(),
        born_ns: birth_ns_of(on_disk),
        change_time_seconds: on_disk.ctime(),
        change_time_nanoseconds: on_disk.ctime_nsec(),
    };
}

/// What:
///  Whether the metadata `on_path` is a regular file with every field of `identity`.
/// Why:
///  The device and inode alone can name a new file after the old one was removed,
///  so the birth time,
///  size and change time to the nanosecond are compared as well,
///  all from the one metadata read the caller already made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesTheWrittenMarker(identity: WrittenMarker, onPath: Metadata): boolean
/// ```
pub fn names_the_written_marker(
    identity: &WrittenMarker,
    on_path: &std::fs::Metadata,
) -> bool {
    return on_path.file_type().is_file()
        && on_path.dev() == identity.device
        && on_path.ino() == identity.inode
        && on_path.len() == identity.size
        && birth_ns_of(on_path) == identity.born_ns
        && on_path.ctime() == identity.change_time_seconds
        && on_path.ctime_nsec() == identity.change_time_nanoseconds;
}

/// A marked file that is flushed and ready to become the lock.
#[derive(Debug)]
pub struct Prestaged {
    /// Where the file is.
    pub staged: PathBuf,
    /// The file when a batch took it and opened it to place as the lock;
    /// nothing while it waits in the landing's slots,
    /// because the making closed it when its work ended.
    pub held: Option<std::fs::File>,
    /// The text in it.
    pub marker: String,
    /// The identity of the file the making wrote,
    /// which a later open must still name.
    pub identity: WrittenMarker,
}

/// The marker being made or made for one lock path and one batch.
pub struct Slot {
    /// The lock path this marker is made for.
    pub lock: PathBuf,
    /// The batch number the marker names.
    pub seq: u64,
    /// Whether the marker is still wanted:
    /// a caller that will not use it,
    /// or the service's end,
    /// clears it,
    /// so the job makes no file and no thread waits for the making.
    pub wanted: std::sync::Arc<AtomicBool>,
    /// The job making this marker and the result of that making.
    pub work: JoinHandle<Result<std::io::Result<Prestaged>, BlockingJobError>>,
}

/// What:
///  The files the service has made ahead,
/// named for the shutdown that ends the process from another thread:
/// each lock and batch the file was made for,
/// the pathname of its file,
/// and the identity of the file written there.
/// Why:
///   The slots that hold the made-ahead markers belong to the landing thread,
/// and a service stopped by a signal ends the process from its shutdown task,
/// where no destructor of the landing thread runs.
/// The lock and the batch let a slot that will not be used find its own file here and remove it without waiting for
///  the job that makes it,
/// the identity keeps a removal from taking a pathname that now names another file,
///  and an entry is cleared whenever the landing thread takes,
/// places or removes the file.
/// Lock kept:
///  the landing thread writes this list and the shutdown task takes it,
/// so two threads reach it,
/// and a pathname with an identity is not one word an atomic could hold.
/// Under it only the list is changed:
/// no Git process,
/// no file and no other lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let madeAhead: { lock: string; seq: number; path: string; identity: WrittenMarker }[] = [];
/// ```
pub static MADE_AHEAD: std::sync::Mutex<Vec<MadeAhead>> = std::sync::Mutex::new(Vec::new());

/// What:
///  The one step in which a marker's file is created and recorded,
/// with the end of the service on the same step.
/// Why:
///   The service's markers are removed from another thread,
/// and a file created but not yet recorded is a file such a removal would miss;
/// so a making holds this step from its read of whether its file is still wanted to the record of the file,
/// and the sweep of the service's end sets that end and takes the records inside the same step:
/// either the sweep sees the file or the making makes none.
/// Lock kept:
///  a making job and the two calls that end the keeping,
/// and nothing of the commit's path,
/// because the step holds a creation and its record and never a flush,
/// so the landing thread's own takes and removals never wait for a flush.
/// Limits:
///  a creation and a record are two file calls the page cache answers;
/// a filesystem that stalls them stalls a take as well,
/// which the flush this step replaced never did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mutex(() => { if (!wanted || serviceEnds) return undefined; const made = stageMarker(); record(made); return made })
/// ```
pub(super) static CREATING_AND_RECORDING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Whether the service has stopped keeping markers made ahead:
/// from its last sweep on no file is made,
/// so no marker can outlive the sweep that would have removed it.
pub static SERVICE_ENDS: AtomicBool = AtomicBool::new(false);

/// One file made ahead and where it was written.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MadeAhead {
    /// The lock whose marker it is,
    /// so the slot that made it finds its own file here.
    pub lock: PathBuf,
    /// The batch it was made for.
    pub seq: u64,
    /// The pathname of the file,
    /// which the landing thread renames onto the lock.
    pub path: PathBuf,
    /// The identity of the file written there.
    pub identity: WrittenMarker,
}

/// What:
///  The step of a making and of the service's end,
/// taken the one way by every holder,
/// and kept after a panic that gave it up,
/// so a making and the sweep still exclude each other.
/// Why:
///   One place takes the lock,
/// so no caller can take it in another order than its two other holders.
/// Lock kept:
///  `CREATING_AND_RECORDING`,
///  for the reason written above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const step = creatingAndRecording.lock()
/// ```
pub fn in_the_step_of_creating_and_recording() -> std::sync::MutexGuard<'static, ()> {
    return CREATING_AND_RECORDING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

/// Records a file that was just made,
/// so a stop that runs on another thread removes it.
pub fn record_the_file(
    lock: &Path,
    seq: u64,
    made: &Prestaged,
) -> std::io::Result<()> {
    let Ok(mut kept) = MADE_AHEAD.lock() else {
        return Err(std::io::Error::other(
            "the record of the files made ahead could not be written",
        ));
    };
    kept.push(MadeAhead {
        lock: lock.to_path_buf(),
        seq,
        path: made.staged.clone(),
        identity: made.identity,
    });
    return Ok(());
}

/// The error of a marker that was let go,
/// or of one the service stopped keeping,
/// before its file was made:
/// nothing waits for such a job,
/// so no caller reads this.
pub fn no_longer_wanted() -> std::io::Error {
    return std::io::Error::other("the marker made ahead is no longer wanted");
}

/// Removes the file a record names when the pathname still names that file,
/// and leaves any other file at the pathname alone.
/// A file that took the same device and inode after the marker was removed is another file,
/// and the birth time,
/// size and change time the record holds tell them apart.
pub fn remove_the_recorded_file(made: MadeAhead) {
    let Ok(on_path) = std::fs::symlink_metadata(made.path.as_path()) else {
        return;
    };
    if names_the_written_marker(&made.identity, &on_path) {
        let _removed = std::fs::remove_file(made.path.as_path());
    }
}

/// Whether a commit has begun to wait for the marker being made,
/// so a control can hold the flush until a commit is waiting for it instead of racing a timer against the flush.
#[cfg(any(test, feature = "test-only-switches"))]
pub static COMMIT_WAITING: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// What:
///  Whether the pathname of the staged file still names the file that was made and flushed:
/// a regular file,
/// not a link,
/// with the device,
/// inode,
/// size,
/// birth time and change time the making recorded.
/// Why:
///   `metadata` follows links,
/// and a link to the original file would pass a check by it and be placed as the link,
/// which is not the file that was flushed.
/// A new file that reuses the inode after the marker was removed has another birth time,
/// size or change time,
/// and the check uses the metadata it already read.
/// The check is a preflight,
/// not a guard:
/// a replacement after it is not seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const on = await lstat(path); namesTheWrittenMarker(made.identity, on)
/// ```
pub fn still_there(made: &Prestaged) -> bool {
    let Ok(on_path) = std::fs::symlink_metadata(&made.staged) else {
        return false;
    };
    return names_the_written_marker(&made.identity, &on_path);
}

/// Takes the record of the marker made for batch `seq` of the lock at `lock`,
/// so the removal of its file runs with nothing held.
pub fn take_the_record_of(
    lock: &Path,
    seq: u64,
) -> Option<MadeAhead> {
    let Ok(mut kept) = MADE_AHEAD.lock() else {
        return None;
    };
    let mut wanted: Option<MadeAhead> = None;
    let mut remaining: Vec<MadeAhead> = Vec::new();
    for made in std::mem::take(&mut *kept) {
        if wanted.is_none() && made.lock == lock && made.seq == seq {
            wanted = Some(made);
        } else {
            remaining.push(made);
        }
    }
    *kept = remaining;
    return wanted;
}

/// What:
///  Opens the marker's file again when the piece of work that places it begins,
///  and answers nothing when the path no longer names the file the making wrote.
/// Why:
///   The making closes its descriptor when its flush ends,
///  so a marker waiting in a slot holds no descriptor of the Git directory;
///  the landing that takes it opens it for the hold,
///  and the identity of the file the making wrote is checked before the descriptor is taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = open(made.staged, O_RDWR | O_NOFOLLOW); stat(held) matches made ? held : undefined
/// ```
pub fn open_the_made_marker(made: &Prestaged) -> Option<std::fs::File> {
    let opened: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(&made.staged)
        .ok()?;
    let on_disk: std::fs::Metadata = opened.metadata().ok()?;
    if !names_the_written_marker(&made.identity, &on_disk) {
        return None;
    }
    return Some(opened);
}

/// Waits for the marker being made and gives it;
/// nothing when it could not be made,
/// or the job could not run,
/// or the runtime could not be entered.
/// The service's landing thread is the one that waits,
/// outside the runtime.
pub fn made_marker(
    work: JoinHandle<Result<std::io::Result<Prestaged>, BlockingJobError>>
) -> Option<Prestaged> {
    return match run_on_runtime(work) {
        Ok(Ok(Ok(Ok(made)))) => Some(made),
        // A marker that could not be made, a job that could not run, a task that was cancelled, a runtime that could not start.
        _ => None,
    };
}
