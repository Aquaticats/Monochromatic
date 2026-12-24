//! What is known about the one watched drive,
//! and which notice each change produces.
//! Every system's code feeds this,
//! so a test can play any system by calling it.

/// Import what a caller is told and the word it gives back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Answer, type Notice } from './notice.ts';
/// ```
use crate::notice::{
    Answer,
    Notice,
};
/// Import the owned path type.
/// What:
///     `PathBuf` is a file path that owns its bytes (borrowed sibling:
/// `&Path`).
/// Why:
///     The state remembers where the drive is between events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Import the queue between threads.
/// What:
///     `mpsc::channel` makes a sending and a receiving end.
/// Why:
///     Notices go to the caller through a queue,
/// so a caller that is stuck cannot stop the watcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { port1, port2 } = new MessageChannel();
/// ```
use std::sync::mpsc::{
    self,
    Sender,
};
/// Import points in time and lengths of time.
/// What:
///     `Instant` is a reading of a clock that never goes back;
/// `Duration` is a length of time.
/// Why:
///     A removal that does not happen is told after a quiet while,
/// and a silent caller after a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Instant = ReturnType<typeof performance.now>; type Duration = number;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// How long after an announced removal was refused or granted the drive may still be mounted
/// before the removal counts as called off.
/// GNOME's "volume is busy" dialog retries an unmount every two seconds (gvfsudisks2mount.c,
/// lines 747 to 768),
/// so this spans two retries;
/// a shorter time would make the caller reopen files just before a retry.
/// macOS says nothing when a granted unmount fails,
/// so the same while serves there.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) const RETRY_QUIET: Duration = Duration::from_secs(5);

/// What:
///     A record of the watched drive.
///     `Option<X>` is `X | undefined`,
///     spelled `Some(x)` or `None`.
/// Why:
///     Notices are about changes,
///     so the last state has to be kept.
pub(crate) struct Watched {
    /// The queue to the caller.
    notices: Sender<Notice>,
    /// How long a system that waits is kept waiting.
    answer_deadline: Duration,
    /// Where the drive is mounted now;
    /// `None` while it is away.
    mounted_at: Option<PathBuf>,
    /// Whether the caller was asked to close and neither a removal nor a cancellation followed yet.
    asked: bool,
    /// When an asked removal counts as not happening,
    /// unless the drive goes first.
    #[cfg_attr(
        windows,
        allow(dead_code, reason = "Windows says when a removal is called off")
    )]
    cancel_at: Option<Instant>,
}

/// The changes a system can report.
impl Watched {
    /// What:
    ///     `-> Self` returns a new record;
    ///     `Self` is the type of this `impl` block.
    /// Why:
    ///     A watch starts on a mounted drive.
    pub(crate) fn new(
        notices: Sender<Notice>,
        answer_deadline: Duration,
        mounted_at: PathBuf,
    ) -> Self {
        // What: a struct literal; a bare name fills the field of the same name. No `;`, so it is returned.
        // Why: nothing has been asked yet.
        return Self {
            notices,
            answer_deadline,
            // What: `Some(x)` is the "there is a value" side of `Option`.
            // Why: the drive is mounted when the watch starts.
            mounted_at: Some(mounted_at),
            asked: false,
            // What: `None` is the "no value" side.
            // Why: no removal is pending.
            cancel_at: None,
        };
    }

    /// Where the drive is mounted now.
    /// What:
    ///     `&self` lends the record read-only;
    /// `Option<&PathBuf>` lends the path inside if there is one.
    /// Why:
    ///     A system's code asks about the mount point it has to match.
    pub(crate) fn mounted_at(&self) -> Option<&PathBuf> {
        // What: `as_ref` turns a lent `Option<PathBuf>` into an `Option` of a lent path.
        // Why: the caller must not take the path out of the record.
        return self.mounted_at.as_ref();
    }

    /// Queue a notice.
    /// A caller that dropped the watch no longer reads;
    /// that is logged,
    /// not an error.
    fn tell(
        &self,
        notice: Notice,
    ) {
        // What: `tracing::info!` is a macro that logs; `?notice` prints the value in its debug form.
        // Why: each notice is a decision a reader of the log may have to reconstruct.
        tracing::info!(tag = "driveUnmountNotice", ?notice, "telling");
        // What: `is_err` is true when the receiving end is gone.
        // Why: nothing is left to do for a caller that left.
        if self.notices.send(notice).is_err() {
            tracing::debug!(
                tag = "driveUnmountNotice",
                "nobody reads the notices any more"
            );
        }
    }

    /// Ask the caller to close everything because the drive is about to go.
    /// What:
    ///     `&mut self` lends the record for changing.
    ///     `system_waits` true makes this call block until the caller answers or the deadline passes.
    /// Why:
    ///     The system's approval is given when this returns.
    pub(crate) fn removal_asked(
        &mut self,
        system_waits: bool,
    ) {
        // What: `let ... else` takes the value out of `Some`, or runs the block, which must leave the function.
        // Why: a drive that is away has nothing open on it.
        let Some(mount_point) = self.mounted_at.clone() else {
            return;
        };
        // What: `clone` above copied the path so the record keeps its own. A second question within the quiet
        // while (a desktop's retry, or an eject right after an unmount) only postpones the cancellation.
        // Why: the caller already closed; asking again would make it do nothing twice.
        self.cancel_at = None;
        if self.asked {
            return;
        }
        self.asked = true;
        // What: `channel::<()>` makes a queue of empty messages; the two ends are taken apart by name.
        // Why: one queue per question, so a late answer to an old one cannot answer this one.
        let (reply, answered) = mpsc::channel::<()>();
        self.tell(Notice::UnmountRequested {
            // What: a second `clone`: the notice owns its copy.
            // Why: the path is needed again below.
            mount_point: mount_point.clone(),
            system_waits,
            answer: Answer {
                reply,
            },
        });
        if !system_waits {
            return;
        }
        // What: `recv_timeout` waits for a message at most this long. It fails both when time runs out and
        // when the `Answer` was dropped.
        // Why: a silent or forgetful caller must not block the person who is ejecting.
        if answered.recv_timeout(self.answer_deadline).is_err() {
            self.tell(Notice::LetGoWithoutAnswer {
                mount_point,
            });
        }
    }

    /// The system will say nothing more about this question unless the drive goes:
    /// count it as cancelled after `quiet`.
    #[cfg(any(target_os = "linux", target_os = "macos", test))]
    pub(crate) fn expect_gone_within(
        &mut self,
        quiet: Duration,
        now: Instant,
    ) {
        if self.asked {
            self.cancel_at = Some(now + quiet);
        }
    }

    /// The system said the removal was called off.
    pub(crate) fn removal_cancelled(&mut self) {
        self.cancel_at = None;
        // What: `&&` with `let` runs the block only when both hold, binding the path.
        // Why: only an asked question of a still mounted drive can be cancelled.
        if self.asked
            && let Some(mount_point) = self.mounted_at.clone()
        {
            self.asked = false;
            self.tell(Notice::RemovalCancelled {
                mount_point,
            });
        }
    }

    /// How long until [`Watched::time_passed`] has something to do;
    /// `None` when it has not.
    #[cfg(any(target_os = "linux", target_os = "macos", test))]
    pub(crate) fn wait_for(
        &self,
        now: Instant,
    ) -> Option<Duration> {
        // What: `map` changes the value inside `Some` and leaves `None`; `|at|` is an arrow function.
        // `saturating_duration_since` gives zero rather than failing for a time already past.
        // Why: the caller of this sleeps exactly that long.
        return self
            .cancel_at
            .map(|at| return at.saturating_duration_since(now));
    }

    /// Tell a cancellation whose quiet while has passed.
    #[cfg(any(target_os = "linux", target_os = "macos", test))]
    pub(crate) fn time_passed(
        &mut self,
        now: Instant,
    ) {
        // What: `is_some_and` is true when there is a value and it passes the test.
        // Why: nothing is pending most of the time.
        if self.cancel_at.is_some_and(|at| return now >= at) {
            self.removal_cancelled();
        }
    }

    /// The system shows where the drive is mounted now,
    /// or that it is not.
    pub(crate) fn seen_at(
        &mut self,
        now_at: Option<PathBuf>,
    ) {
        if now_at == self.mounted_at {
            return;
        }
        // What: `take` moves the old value out and leaves `None`.
        // Why: the old mount point is what the removal notice names.
        if let Some(mount_point) = self.mounted_at.take() {
            self.asked = false;
            self.cancel_at = None;
            self.tell(Notice::Removed {
                mount_point,
            });
        }
        if let Some(mount_point) = now_at {
            self.mounted_at = Some(mount_point.clone());
            self.tell(Notice::Mounted {
                mount_point,
            });
        }
    }
}
