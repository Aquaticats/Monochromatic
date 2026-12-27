//! Waiting until the cache actor has written what was queued before the wait.
//!
//! The actor writes on its own thread.
//! It keeps new records in memory for some seconds before it saves them,
//! and builds the locks in slices between other work.
//! Dropping the handles does not wait for either:
//! a process that ends then loses both,
//! and a second opening of the folder meets files that are still being written.

/// Import the handle these methods extend.
use super::CacheHandle;
/// Import the write request that asks the actor to answer.
use super::Write;
/// Import the one-shot channel the answer comes on.
use std::sync::mpsc;
/// Import the clock's length of time.
use std::time::Duration;

/// The waits for the actor's writes.
impl CacheHandle {
    /// What:
    ///     `pub(crate) fn finish_writes_within(&self, wait: Duration) -> bool` asks the actor to finish
    ///     every earlier write,
    ///     the locks being built included,
    ///     and to save,
    ///     and waits at most `wait` for it.
    ///     `false` says the time ran out or the actor is gone.
    /// Why:
    ///     A quit ends the process:
    ///     what is only in memory then is measured again at a later start,
    ///     and without a keystore locks that were not built leave the whole cache unreadable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishWritesWithin(waitMs: number): boolean
    /// ```
    pub(crate) fn finish_writes_within(
        &self,
        wait: Duration,
    ) -> bool {
        // What:     Create the one-shot reply channel the actor answers on.
        // Why:      The actor runs on another thread, so its answer crosses this bounded channel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [replyTx, replyRx] = oneShot();
        // ```
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        // A sleeping cache is asked too: it may hold records from before it fell asleep.
        self.write_tx.send_even_asleep(Write::Barrier {
            save: true,
            reply: reply_tx,
        });
        // `is_ok` says the answer came in time.
        return reply_rx.recv_timeout(wait).is_ok();
    }

    /// What:
    ///     `pub(crate) fn wait_for_writes(&self)` blocks until the actor handled every earlier queued write,
    ///     without asking it to save.
    /// Why:
    ///     tests need a stable moment after a sweep's queued relock before reading the written locks or opened files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitForWrites(): void { sendWrite({ kind: "barrier", save: false, reply }); reply.receive(); }
    /// ```
    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn wait_for_writes(&self) {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        // What:     Queue the barrier behind every earlier write and wait for its answer.
        // Why:      The write queue is first-in first-out, so this reply proves the relock before it finished.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.writeTx.send({ kind: "barrier", reply: replyTx })) replyRx.receive();
        // ```
        if self.write_tx.send(Write::Barrier {
            save: false,
            reply: reply_tx,
        }) {
            let _ = reply_rx.recv();
        }
    }

    /// What:
    ///     `pub(crate) fn close(self)` drops this handle
    ///     and returns once the actor thread has saved and ended.
    ///     It takes `self` by value,
    ///     so the handle cannot be used afterwards.
    /// Why:
    ///     Dropping a handle only tells the actor to end.
    ///     A test that opens the same folder again must not meet the first actor still writing there:
    ///     a second opening removes the files its manifests do not list yet.
    ///     Every other clone of the handle must be gone,
    ///     else this fails after its wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async close(): Promise<void>
    /// ```
    #[cfg(test)]
    pub(crate) fn close(self) {
        // The queues live as long as the actor thread or any sender:
        // `Weak` watches them without keeping them alive.
        let queues = self.read_tx.watch_queues();
        drop(self);
        let deadline = std::time::Instant::now() + monochromatic_waiting_in_tests::A_HANG;
        while queues.strong_count() > 0 {
            assert!(
                std::time::Instant::now() < deadline,
                "the cache actor did not end: another clone of its handle still lives"
            );
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}
