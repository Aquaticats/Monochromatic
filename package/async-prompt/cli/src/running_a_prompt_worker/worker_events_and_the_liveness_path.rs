//! What:
//! The events one worker's main loop waits for and the owner of its fish liveness named-pipe path.
//! Why:
//! Segment finishes and the liveness pipe's closure arrive on one channel,
//! so whichever happens first wakes the main thread without polling,
//! and the named-pipe path is removed on every way the worker ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WorkerEvent =
//!   | { kind: 'segment'; segmentName: string; text: string | undefined }
//!   | { kind: 'result-acknowledged' }
//!   | { kind: 'pipe-closed' };
//! class LivenessPathToRemove { path: string | undefined; removeNow(): void }
//! ```

/// Imports the owned path type.
/// What:
/// `PathBuf` owns its text and can grow;
/// its sibling `Path` only borrows a path.
/// Why:
/// The worker keeps the named-pipe path it removes when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// Owns the fish liveness named-pipe path and removes it when the worker ends.
/// Why:
/// Fish writes one byte to that path to end the worker;
/// removing it on every way the worker ends keeps the runtime folder clean and stops a later write blocking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LivenessPathToRemove {
///   path: string | undefined;
///   removeNow(): void;
///   // a finalizer removes the file when the object is collected
/// }
/// ```
pub(super) struct LivenessPathToRemove {
    /// The named-pipe path still to remove,
    /// or `None` after removal.
    pub(super) path: Option<PathBuf>,
}

/// What:
///  The methods that remove the owned named-pipe path early.
/// Why:
///  The worker removes the path before ending its process group,
///  where a drop step cannot run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LivenessPathToRemove { removeNow(): void }
/// ```
impl LivenessPathToRemove {
    /// What:
    /// Removes the named-pipe path now when it has not been removed yet.
    /// Why:
    /// The worker calls this before ending its group,
    /// where a drop step cannot run after SIGKILL.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// removeNow(): void {
    ///   if (this.path === undefined) return;
    ///   const path = this.path;
    ///   this.path = undefined;
    ///   try { unlinkSync(path); } catch {}
    /// }
    /// ```
    pub(super) fn remove_now(&mut self) {
        // `if let Some(path) = self.path.take()` moves the path out only when one remains.
        if let Some(path) = self.path.take() {
            // `std::fs::remove_file(&path)` deletes the named pipe;
            // `let _ = ...` ignores a missing path because another end may have removed it first.
            let _remove_result: Result<(), std::io::Error> = std::fs::remove_file(&path);
        }
    }
}

/// What:
///  The release step that removes the named-pipe path whenever the owner value is dropped.
/// Why:
///  Every ordinary return,
///  early error and finished prompt must leave no pipe path behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no direct TS equivalent; a finalizer removes the file when the object is collected
/// ```
impl Drop for LivenessPathToRemove {
    /// What:
    /// Removes the named-pipe path when the owner value is dropped.
    /// Why:
    /// The worker removes it on every ordinary return,
    /// including an early error and a finished prompt.
    fn drop(&mut self) {
        self.remove_now();
    }
}

/// What:
/// The events the worker's main loop waits for.
/// Why:
/// Segment finishes and the liveness pipe's closure arrive on one channel,
/// so whichever happens first wakes the main thread without polling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkerEvent =
///   | { kind: 'segment'; segmentName: string; text: string | undefined }
///   | { kind: 'result-acknowledged' }
///   | { kind: 'pipe-closed' };
/// ```
pub(super) enum WorkerEvent {
    /// One slow segment reached its answer,
    /// or finished without one.
    SegmentFinished {
        /// The configured segment name whose result this is.
        segment_name: String,
        /// The rewritten,
        /// visible text to show (empty when the check found nothing),
        /// or `None` when the segment failed to run and its old value stays.
        text: Option<String>,
    },
    /// The shell finished drawing one result it was notified of.
    #[cfg(unix)]
    ResultAcknowledged,
    /// The shell's end of the liveness pipe closed,
    /// or its standard input on Windows reached end of file.
    PipeClosed,
}
