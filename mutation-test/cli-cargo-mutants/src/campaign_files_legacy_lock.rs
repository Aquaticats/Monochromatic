//! What:
//!  Keeps the kernel advisory lock an earlier package release took on a campaign evidence directory.
//! Why:
//!  A campaign of the earlier release takes that lock without looking at a claim file,
//!  so a new campaign must see it and hold it for as long as its claim lives.
//!  The kernel lock is taken and held directly with the declared `rustix` dependency instead of
//!  starting the external `flock` program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { holdLegacyLock } from './legacy-flock.ts';
//! ```

/// Import the typed lock refusals and error type.
use crate::campaign_files_errors::{
    CampaignFilesError,
    CampaignFilesToolingError,
};
/// Import the exclusive nonblocking kernel lock call.
use rustix::fs::{
    FlockOperation,
    flock,
};
/// Import filesystem metadata and open options.
use std::fs::{
    self,
    File,
    OpenOptions,
};
/// Import the nonblocking and no-follow open flags and Unix file metadata fields.
use std::os::unix::fs::{
    MetadataExt,
    OpenOptionsExt,
};

/// What:
///  `MOST_LOCK_ATTEMPTS` is how many times a path may change before the hold gives up.
/// Why:
///  Another probe may replace a lock file at the path while this one opens it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mostProbeAttempts = 3;
/// ```
const MOST_LOCK_ATTEMPTS: u32 = 3;

/// What:
///  `LOCK_FILE_MODE` is the permission mode of a lock file this process creates.
/// Why:
///  The earlier release created lock files with the ordinary file mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lockFileMode = 0o666;
/// ```
const LOCK_FILE_MODE: u32 = 0o666;

/// What:
///  `LOCK_PROGRAM_NAME` names the program the earlier release used to take this lock.
/// Why:
///  A syscall failure renders the same probe diagnostic naming that program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const flockProgram = 'flock';
/// ```
const LOCK_PROGRAM_NAME: &str = "flock";

/// What:
///  `LEGACY_PROBE_STATUS` marks a failed direct probe in the rendered diagnostic.
/// Why:
///  The TypeScript probe reports `-1` when its lock command ended without a status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noStatus = -1;
/// ```
const LEGACY_PROBE_STATUS: i32 = -1;

/// What:
///  `LegacyHold` is the outcome of holding or probing the earlier release's lock on a path.
/// Why:
///  A busy lock refuses the caller while an absent path or a kept open descriptor decides the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'busy' } | { kind: 'absent' } | { kind: 'kept'; lock: File };
/// ```
#[derive(Debug)]
pub enum LegacyHold {
    /// A process of the earlier release holds the lock.
    Busy,
    /// The path does not exist where creation was not asked.
    Absent,
    /// This process holds the lock until the opened file is dropped.
    Kept {
        /// Open file description carrying the kernel lock.
        lock: File,
    },
}

/// What:
///  `open_for_hold(path, create)` opens the path with the probe flags and optional creation.
/// Why:
///  The kernel lock belongs to the opened file description,
///  and a symlink is never followed for a lock path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await open(path, O_RDONLY | O_NONBLOCK | O_NOFOLLOW | (create ? O_CREAT : 0), 0o666);
/// ```
fn open_for_hold(
    path: &str,
    create: bool,
) -> Result<Option<File>, CampaignFilesError> {
    // What: Build the nonblocking and no-follow open flags.
    // Why:  A lock probe must never wait and must never follow a symlink.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flags = O_RDONLY | O_NONBLOCK | O_NOFOLLOW;
    // ```
    let flags: i32 = (rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::NONBLOCK).bits() as i32;
    let mut options = OpenOptions::new();
    options.read(true).custom_flags(flags);
    if create {
        // What: Allow creating a missing plain lock file and set its mode.
        // Why:  A slot lock file may not exist before the first poll.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // flags |= O_CREAT; mode = 0o666;
        // ```
        options.create(true).mode(LOCK_FILE_MODE);
    }
    // What: Open the path and classify a missing path only when creation was not asked.
    // Why:  A missing evidence directory is absent while other open failures are refusals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return await open(path, flags, lockFileMode); }
    // catch (error) { if (!create && isMissing(error)) return 'absent'; throw ...; }
    // ```
    return match options.open(path) {
        Ok(opened) => Ok(Some(opened)),
        Err(error) => {
            if !create && error.kind() == std::io::ErrorKind::NotFound {
                return Ok(None);
            }
            let cause: String = format!("Error: {error}");
            let failure: CampaignFilesToolingError = if create {
                CampaignFilesToolingError::LegacyLockHoldOpenFailed {
                    path: path.to_owned(),
                    cause,
                }
            } else {
                CampaignFilesToolingError::LegacyLockOpenFailed {
                    path: path.to_owned(),
                    cause,
                }
            };
            Err(failure.into())
        }
    };
}

/// What:
///  `try_lock_file(file)` tries the exclusive kernel lock without waiting.
/// Why:
///  A held lock is an ordinary busy answer while another errno is a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// flock(descriptor, '--nonblock', '--exclusive');
/// ```
fn try_lock_file(file: &File) -> Result<bool, CampaignFilesError> {
    // What: Request the exclusive lock without blocking.
    // Why:  Claim acquisition never waits for another process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = await lockIsHeld({ descriptor: file.fd });
    // ```
    return match flock(file, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(false),
        Err(error) if error == rustix::io::Errno::WOULDBLOCK => Ok(true),
        Err(error) => Err(CampaignFilesToolingError::LegacyLockProbeFailed {
            program: String::from(LOCK_PROGRAM_NAME),
            status: LEGACY_PROBE_STATUS,
            stderr: error.to_string(),
        }
        .into()),
    };
}

/// What:
///  `hold_legacy_lock(path, create)` tries the earlier release's kernel lock and keeps it when free.
/// Why:
///  A campaign holds this lock beside its claim so both releases exclude each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hold = await holdLegacyLock({ path, create });
/// ```
pub fn hold_legacy_lock(
    path: &str,
    create: bool,
) -> Result<LegacyHold, CampaignFilesError> {
    // What: Start with the bounded number of probe attempts.
    // Why:  A path that keeps being replaced eventually gives up with an answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let attemptsLeft = mostProbeAttempts;
    // ```
    let mut attempts_left: u32 = MOST_LOCK_ATTEMPTS;
    loop {
        if attempts_left < 1 {
            // What: Refuse when every attempt found a replaced path.
            // Why:  No lock could be kept on one stable file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new CargoMutantsToolingError(`${path} keeps being replaced ...`);
            // ```
            return Err(CampaignFilesToolingError::LegacyLockReplacedWhileHeld {
                path: path.to_owned(),
            }
            .into());
        }
        // What: Open the path for holding the lock.
        // Why:  The kernel lock is attached to this open file description.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const opened = await openForHold({ path, create });
        // if (opened === 'absent') return { kind: 'absent' };
        // ```
        let Some(file): Option<File> = open_for_hold(path, create)? else {
            return Ok(LegacyHold::Absent);
        };
        // What: Read the opened file's metadata.
        // Why:  Creation only accepts a plain file and later checks compare device and inode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = await file.stat();
        // ```
        let status = file.metadata()?;
        if create && !status.is_file() {
            // What: Refuse a created lock path that is not a plain file.
            // Why:  The earlier release only ever made plain lock files.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new CargoMutantsToolingError(`${path} is not a plain file ...`);
            // ```
            return Err(CampaignFilesToolingError::LegacyLockNotPlainFile {
                path: path.to_owned(),
            }
            .into());
        }
        // What: Try the exclusive nonblocking lock on this descriptor.
        // Why:  A busy holder refuses this campaign.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (await lockIsHeld({ descriptor: file.fd })) return { kind: 'busy' };
        // ```
        if try_lock_file(&file)? {
            return Ok(LegacyHold::Busy);
        }
        // What: Check that the path still names the file just locked.
        // Why:  Another probe could have replaced it between open and lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const onDisk = await statOnDisk(path);
        // if (onDisk === 'absent' || onDisk.dev !== status.dev || onDisk.ino !== status.ino) { attemptsLeft -= 1; continue; }
        // ```
        let on_disk = match fs::symlink_metadata(path) {
            Ok(found) => Some(found),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                return Err(CampaignFilesToolingError::LegacyLockExamineFailed {
                    path: path.to_owned(),
                    cause: format!("Error: {error}"),
                }
                .into());
            }
        };
        let still_same: bool = match on_disk {
            Some(found) => found.dev() == status.dev() && found.ino() == status.ino(),
            None => false,
        };
        if !still_same {
            // What: Drop the descriptor and try again with one fewer attempt.
            // Why:  This descriptor locked a file the path no longer names.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // attemptsLeft -= 1; continue;
            // ```
            drop(file);
            attempts_left -= 1;
            continue;
        }
        // What: Return the held kernel lock with its open file description.
        // Why:  The lock stays held until the caller drops this file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'kept', lock };
        // ```
        return Ok(LegacyHold::Kept {
            lock: file,
        });
    }
}
