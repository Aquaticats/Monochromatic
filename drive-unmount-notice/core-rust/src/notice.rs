//! What a caller is told,
//! and the word it gives back.

/// Import the path type that owns its text.
/// What:
///     `PathBuf` is a growable file path that owns its bytes;
///     its borrowed sibling is `&Path`.
/// Why:
///     A notice outlives the call that made it,
///     so it carries its own copy of the mount point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Import the sending end of a one-way queue between threads.
/// What:
///     `mpsc` is the standard library's "many producers,
/// single consumer" channel.
///     `Sender` is the writing end.
/// Why:
///     The caller's word "closed" travels from its thread to the waiting watcher thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { port1, port2 } = new MessageChannel();
/// ```
use std::sync::mpsc::Sender;

/// What:
///     `struct Answer` holds the sending end of one question's reply queue.
///     `#[derive(Debug)]` makes it printable in logs.
///     `()` is the empty value,
///     TypeScript's `undefined`:
///     the message means something only by arriving.
/// Why:
///     The system waits for the program's word that every file on the drive is closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Answer { closed(): void }
/// ```
#[derive(Debug)]
pub struct Answer {
    /// The reply queue of the one question this answers.
    pub(crate) reply: Sender<()>,
}

/// What:
///     `impl` attaches methods to the type,
///     like a class body.
/// Why:
///     The one thing a caller does with an answer is give it.
impl Answer {
    /// Say that every file and folder on the drive is closed.
    /// What:
    ///     `self` (not `&self`) takes the answer away from the caller,
    /// so it is given once.
    /// Why:
    ///     Dropping the answer without calling this counts as no answer,
    /// at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// closed(): void { this.reply.postMessage(undefined); }
    /// ```
    pub fn closed(self) {
        // What: `is_err` is true when nobody is waiting any more (the deadline passed).
        // Why: a late answer is normal; it is logged and dropped.
        if self.reply.send(()).is_err() {
            tracing::info!(
                tag = "driveUnmountNotice",
                "answer arrived after the wait ended"
            );
        }
    }
}

/// What:
///     `enum` is a tagged union:
///     a value is exactly one of the listed shapes.
/// Why:
///     One queue carries everything a caller can be told about its drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Notice =
///   | { kind: 'unmountRequested'; mountPoint: string; systemWaits: boolean; answer: Answer }
///   | { kind: 'letGoWithoutAnswer' | 'removalCancelled' | 'removed' | 'mounted'; mountPoint: string }
///   | { kind: 'cannotTell'; reason: string };
/// ```
#[derive(Debug)]
pub enum Notice {
    /// The drive is about to be unmounted or ejected:
    /// close everything on it,
    /// then call `answer.closed()`.
    UnmountRequested {
        /// Where the drive is mounted now.
        mount_point: PathBuf,
        /// What:
        /// `bool` is TypeScript's `boolean`.
        /// Why:
        /// true on macOS and Windows,
        /// where the system holds the unmount until the answer or the deadline;
        /// false on Linux,
        /// where UDisks goes on without asking.
        system_waits: bool,
        /// The word to give back.
        answer: Answer,
    },
    /// The deadline passed (or the answer was dropped) and the system was told to go on.
    LetGoWithoutAnswer {
        /// The mount point that was asked about.
        mount_point: PathBuf,
    },
    /// An announced removal did not happen:
    /// the drive is still mounted and may be opened again.
    RemovalCancelled {
        /// Where the drive still is.
        mount_point: PathBuf,
    },
    /// The drive is no longer mounted there,
    /// announced or not.
    Removed {
        /// Where it was.
        mount_point: PathBuf,
    },
    /// The same drive is mounted again.
    Mounted {
        /// Where it is now,
        /// which may differ from before.
        mount_point: PathBuf,
    },
    /// No notice can be had for this path.
    /// Sent once;
    /// nothing follows it.
    CannotTell {
        /// What:
        /// `String` is an owned,
        /// growable text;
        /// its borrowed sibling is `&str`.
        /// Why:
        /// the reason is built at run time from the failure.
        reason: String,
    },
}
