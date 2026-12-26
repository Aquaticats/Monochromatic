//! The thread that listens for the drive of the opened folder being ejected.
//! Asking for the notice may take a while on a silent drive,
//! so none of it happens on the controller's thread.

/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
///     The thread keeps its own copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Arc` is a shared owner:
///     several holders of one value.
/// Why:
///     The stop flag is held by the thread and by the handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object reference is shared.
/// ```
use std::sync::Arc;
/// What:
///     `AtomicBool` is a true or false several threads change safely.
/// Why:
///     Dropping the handle tells the thread to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new AbortController();
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// What:
///     `mpsc` is a queue between threads;
///     `Receiver` its reading end.
/// Why:
///     The controller takes notices when it is ready.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new MessageChannel();
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
};
/// What:
///     `Thread` is a handle that can wake a sleeping thread.
/// Why:
///     The engine sleeps between turns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the event loop wakes itself.
/// ```
use std::thread::Thread;
/// What:
///     `Duration` is a length of time and `Instant` a moment.
/// Why:
///     The notice has a deadline and the time to answer is logged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::{
    Duration,
    Instant,
};

/// How long macOS and Windows are kept waiting for the answer.
/// The player answers within `ANSWER_WITHIN` of `controller_drive_leaving.rs`,
/// which is half of this.
const SYSTEM_WAITS: Duration = Duration::from_secs(10);
/// How often a sleeping watch thread looks whether its folder was left.
const LOOK_AT_STOP: Duration = Duration::from_secs(1);

/// What the player is told about the drive.
/// What:
///     `enum` is a value that is one of the listed kinds.
///     `Box<dyn FnOnce() + Send>` is an owned function that may be called once and moved between threads.
/// Why:
///     The package's own notice cannot be made outside it,
///     and tests play notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DriveNotice = { kind: 'unmountRequested'; asked: number; answer: () => void } | { kind: 'removalCancelled' };
/// ```
pub(crate) enum DriveNotice {
    /// Close everything,
    /// then call `answer`.
    UnmountRequested {
        /// When the notice arrived.
        asked: Instant,
        /// Tells the system that nothing is open.
        answer: Box<dyn FnOnce() + Send>,
    },
    /// The eject did not happen.
    RemovalCancelled,
    /// The drive is gone.
    Removed,
    /// The drive is back.
    Mounted,
    /// This folder's drive gives no notices.
    CannotTell,
}

/// One watched folder.
/// Dropping it ends the thread and the watch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DriveWatch implements Disposable { path: string; notices: MessagePort }
/// ```
pub(crate) struct DriveWatch {
    /// The folder whose drive is watched.
    pub(crate) path: PathBuf,
    /// Notices not yet taken.
    pub(crate) notices: Receiver<DriveNotice>,
    /// Set when the folder is left.
    stop: Arc<AtomicBool>,
}

/// Ending the watch.
impl Drop for DriveWatch {
    /// Tell the thread to end.
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
    }
}

/// How a watch is started:
/// the real one,
/// or a test's played one.
/// What:
///     `type` gives a long type a short name.
///     `dyn FnMut` is a function that may change what it captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartWatch = (path: string) => DriveWatch;
/// ```
pub(crate) type StartWatch = Box<dyn FnMut(&Path) -> DriveWatch>;

/// A watch whose notices a test sends itself.
#[cfg(test)]
pub(crate) fn played(path: &Path) -> (DriveWatch, mpsc::Sender<DriveNotice>) {
    let (sender, notices) = mpsc::channel::<DriveNotice>();
    let watch = DriveWatch {
        // What: `to_path_buf` copies the borrowed path into an owned one.
        path: path.to_path_buf(),
        notices,
        // What: `Arc::new` makes the shared flag.
        stop: Arc::new(AtomicBool::new(false)),
    };
    return (watch, sender);
}

/// Watch the drive of `path` with the system's notices and wake `wake` for each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchTheDrive(path: string, wake: () => void): DriveWatch
/// ```
pub(crate) fn watch_the_drive(
    path: &Path,
    wake: Thread,
) -> DriveWatch {
    let (sender, notices) = mpsc::channel::<DriveNotice>();
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    // What: `Arc::clone` makes a second holder of the same flag.
    let stopped: Arc<AtomicBool> = Arc::clone(&stop);
    let watched: PathBuf = path.to_path_buf();
    // What: `move ||` is an arrow function that takes what it captures with it into the new thread.
    let _detached = std::thread::spawn(move || {
        let watch = monochromatic_drive_unmount_notice::watch_volume(&watched, SYSTEM_WAITS);
        while !stopped.load(Ordering::Acquire) {
            let asleep_since: Instant = Instant::now();
            // What: `let ... else` leaves early when there is no value.
            let Some(notice) = watch.next_notice_within(LOOK_AT_STOP) else {
                // A queue that can give no more answers at once, and asking again would spin.
                if asleep_since.elapsed() < LOOK_AT_STOP / 2 {
                    break;
                }
                continue;
            };
            let Some(told) = as_the_player_hears_it(notice) else {
                continue;
            };
            // What: `is_err` is true when the controller dropped this watch.
            if sender.send(told).is_err() {
                break;
            }
            wake.unpark();
        }
    });
    return DriveWatch {
        path: path.to_path_buf(),
        notices,
        stop,
    };
}

/// The package's notice in the player's words;
/// `None` for one the player does nothing about.
/// What:
///     `match` picks the arm that fits the kind of the value,
///     and `{ .. }` ignores its fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asThePlayerHearsIt(notice: Notice): DriveNotice | undefined
/// ```
fn as_the_player_hears_it(
    notice: monochromatic_drive_unmount_notice::Notice
) -> Option<DriveNotice> {
    /// What:
    ///     `use` shortens the long name inside this function.
    use monochromatic_drive_unmount_notice::Notice;
    tracing::info!(?notice, "a notice about the drive of the opened folder");
    return match notice {
        // What: `Some` says there is a value.
        Notice::UnmountRequested {
            answer,
            ..
        } => {
            #[cfg_attr(
                dylint_lib = "monochromatic_lint_closure",
                expect(
                    avoidable_closure,
                    reason = "the answer is moved to the thread that gives it, so the function must hold it"
                )
            )]
            let answer_once: Box<dyn FnOnce() + Send> = Box::new(move || return answer.closed());
            Some(DriveNotice::UnmountRequested {
                asked: Instant::now(),
                answer: answer_once,
            })
        }
        Notice::RemovalCancelled {
            ..
        } => Some(DriveNotice::RemovalCancelled),
        Notice::Removed {
            ..
        } => Some(DriveNotice::Removed),
        Notice::Mounted {
            ..
        } => Some(DriveNotice::Mounted),
        Notice::CannotTell {
            ..
        } => Some(DriveNotice::CannotTell),
        // The deadline passed: a cancel or a removal follows.
        Notice::LetGoWithoutAnswer {
            ..
        } => None,
    };
}
