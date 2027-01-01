//! The FFmpeg child process of an FFmpeg decode,
//! owned and reaped on drop.

/// Import the child process handle the FFmpeg process owns.
use std::process::{
    Child,
    ChildStdout,
    ExitStatus,
};
/// Import the join handle of the thread that reads FFmpeg's stderr report.
use std::thread::JoinHandle;

/// Own the child even while its first packet is being validated.
/// Close on track change,
/// error and quit.
pub(super) struct Process {
    /// The spawned FFmpeg child process.
    child: Child,
    /// Counted until the program is ended and collected.
    _open: crate::files_on_the_drive::OpenOnTheDrive,
    /// The thread that drains FFmpeg's stderr,
    /// when its duration report is read.
    stderr_reader: Option<JoinHandle<()>>,
}

/// Construction and ending of the child process.
impl Process {
    /// Own the child and the count opened before it started.
    pub(super) fn new(
        child: Child,
        open: crate::files_on_the_drive::OpenOnTheDrive,
        stderr_reader: Option<JoinHandle<()>>,
    ) -> Self {
        return Self {
            child,
            _open: open,
            stderr_reader,
        };
    }

    /// Take the audio pipe this process writes to.
    pub(super) fn take_stdout(&mut self) -> Option<ChildStdout> {
        return self.child.stdout.take();
    }

    /// Wait for FFmpeg to end and for its stderr reader to finish.
    pub(super) fn wait(&mut self) -> std::io::Result<ExitStatus> {
        let status = self.child.wait()?;
        self.join_stderr();
        return Ok(status);
    }

    /// Let the thread reading FFmpeg's stderr finish after the child closed it.
    fn join_stderr(&mut self) {
        if let Some(reader) = self.stderr_reader.take()
            && let Err(error) = reader.join()
        {
            tracing::debug!(?error, "the FFmpeg stderr reader stopped");
        }
    }
}

/// Stop and reap the FFmpeg child when playback releases it.
impl Drop for Process {
    /// Stops and reaps FFmpeg unless it already exited.
    fn drop(&mut self) {
        if let Ok(Some(_)) = self.child.try_wait() {
            self.join_stderr();
            return;
        }
        if let Err(error) = self.child.kill() {
            tracing::debug!(%error, "FFmpeg exited while stopping playback");
        }
        if let Err(error) = self.child.wait() {
            tracing::warn!(%error, "could not collect the FFmpeg exit status");
        }
        self.join_stderr();
    }
}
