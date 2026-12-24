//! How the handle is closed and how long its worker is waited for

/// Import the handle and the waits of its module.
use super::{
    MusicFolderLibrary,
    SHUTDOWN_POLL,
    SHUTDOWN_WAIT,
};
/// Import threads for the rest between two looks.
use std::thread;
/// Import the clock types.
use std::time::{
    Duration,
    Instant,
};

/// Closing the handle and waiting for its worker.
impl MusicFolderLibrary {
    /// Say through `reached` when everything sent so far is written.
    pub(crate) fn say_when_written(&self, reached: std::sync::mpsc::Sender<()>) -> std::io::Result<()> {
        return self.send(super::worker::Request::Barrier {
            reached,
        });
    }

    /// Close the handle and wait at most `wait` for the worker to write what was asked of it.
    /// A quit gives it longer than a change of folder does.
    pub(crate) fn close_within(
        mut self,
        wait: Duration,
    ) {
        self.stop_within(wait);
    }

    /// Ask the worker to end and wait at most `wait`,
    /// then leave it running.
    /// A second call does nothing.
    fn stop_within(
        &mut self,
        wait: Duration,
    ) {
        self.sender.take();
        let Some(join) = self.join.take() else {
            return;
        };
        let deadline: Instant = Instant::now() + wait;
        while !join.is_finished() && Instant::now() < deadline {
            thread::sleep(SHUTDOWN_POLL);
        }
        if join.is_finished() {
            let _ = join.join();
            return;
        }
        let work: &'static str = match self.current_work.lock() {
            Ok(guard) => *guard,
            Err(_) => "unknown",
        };
        tracing::warn!(
            left_operation = work,
            wait_ms = wait.as_millis(),
            "music-folder worker did not stop in time; leaving it running"
        );
    }
}

/// Stop the worker and release its writer-number lock when the handle drops.
impl Drop for MusicFolderLibrary {
    /// Drop the sender,
    /// wait a bounded time for the thread,
    /// and log what was left when it is still running.
    fn drop(&mut self) {
        self.stop_within(SHUTDOWN_WAIT);
    }
}
