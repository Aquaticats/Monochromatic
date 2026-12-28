//! How the handle is closed and how long its worker is waited for

/// Import the wait of the app,
/// which a test replaces by its own.
#[cfg(not(test))]
use super::SHUTDOWN_WAIT;
/// Import the handle and the waits of its module.
use super::{
    MusicFolderLibrary,
    SHUTDOWN_POLL,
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
    pub(crate) fn say_when_written(
        &self,
        reached: std::sync::mpsc::Sender<()>,
    ) -> std::io::Result<()> {
        return self.send(super::worker::Request::Barrier {
            reached,
        });
    }

    /// Close the handle and wait at most `wait` for the worker to write what was asked of it.
    /// A quit gives it longer than a change of folder does.
    /// The thread is not waited for while it frees the library it held,
    /// which takes long for a large one and which the end of the process does anyway.
    pub(crate) fn close_within(
        mut self,
        wait: Duration,
    ) {
        self.sender.take();
        // What:     `take` moves the thread's handle out, so dropping `self` waits for nothing.
        //           `recv_timeout` waits at most `wait`; the channel closing is the worker's word.
        let _detached = self.join.take();
        if self.served.recv_timeout(wait) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
            self.say_left_running(wait);
        }
    }

    /// For a measurement:
    /// the shared cell that names the request the worker handles now.
    #[cfg(test)]
    pub(crate) fn work_slot_in_a_test(&self) -> std::sync::Arc<std::sync::Mutex<&'static str>> {
        return std::sync::Arc::clone(&self.current_work);
    }

    /// Log that the worker is left running,
    /// and at what.
    fn say_left_running(
        &self,
        wait: Duration,
    ) {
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

    /// For a test:
    /// the cell that records the thread that drops this handle.
    #[cfg(test)]
    pub(crate) fn closing_thread_in_a_test(
        &self
    ) -> std::sync::Arc<std::sync::Mutex<Option<std::thread::ThreadId>>> {
        return std::sync::Arc::clone(&self.closed_on);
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
        self.say_left_running(wait);
    }
}

/// Stop the worker and release its writer-number lock when the handle drops.
impl Drop for MusicFolderLibrary {
    /// Drop the sender,
    /// wait a bounded time for the thread,
    /// and log what was left when it is still running.
    fn drop(&mut self) {
        #[cfg(test)]
        if let Ok(mut closed_on) = self.closed_on.lock() {
            *closed_on = Some(thread::current().id());
        }
        #[cfg(not(test))]
        let wait: Duration = SHUTDOWN_WAIT;
        #[cfg(test)]
        let wait: Duration = self.drop_wait;
        self.stop_within(wait);
    }
}
