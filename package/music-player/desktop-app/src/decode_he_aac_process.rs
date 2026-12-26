//! The FFmpeg child process of a HE-AAC decode,
//! owned and reaped on drop.

/// Import the child process handle the FFmpeg process owns.
use std::process::Child;

/// Own the child even while its first packet is being validated.
/// Close on track change,
/// error and quit.
pub(super) struct Process(
    /// The spawned FFmpeg child process.
    pub(super) Child,
    /// Counted until the program is ended and collected.
    #[allow(dead_code, reason = "held only for what dropping it does")]
    pub(super) crate::files_on_the_drive::OpenOnTheDrive,
);

/// Stop and reap the FFmpeg child when playback releases it.
impl Drop for Process {
    /// Stops and reaps FFmpeg unless it already exited.
    fn drop(&mut self) {
        if let Ok(Some(_)) = self.0.try_wait() {
            return;
        }
        if let Err(error) = self.0.kill() {
            tracing::debug!(%error, "FFmpeg exited while stopping playback");
        }
        if let Err(error) = self.0.wait() {
            tracing::warn!(%error, "could not collect the FFmpeg exit status");
        }
    }
}
