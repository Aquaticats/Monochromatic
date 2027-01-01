//! Asynchronous visible-row lookups and the test actor hold on `CacheHandle`.
//!
//! What:
//! `request_page_lookup_with_fit` queues a page lookup and returns the receiver its answer will arrive on,
//! and `hold_actor_for_test` blocks the actor thread until a test releases it.
//! Why:
//! the controller's audio thread reads visible rows without waiting for the cache actor,
//! and a test proves that fact while the actor is held busy.

/// What:
///     `use super::*;` brings the parent handle module's handle type,
///     channel module,
///     request enum and actor service into this child module.
/// Why:
///     this file is another `impl CacheHandle` block and uses the parent's private sender field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as parent from "./peakcacheHandle";
/// ```
use super::*;

/// Methods of `CacheHandle` for non-blocking visible-row lookup and the test actor hold.
impl CacheHandle {
    /// What:
    ///     `pub(crate) fn request_page_lookup_with_fit(&self, paths, wake)` queues the page lookup and returns the
    ///     receiver its answer will arrive on without waiting for the actor.
    /// Why:
    ///     The controller's audio thread must not wait on a busy cache actor for visible rows;
    ///     the actor unparks `wake` after sending the answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// requestPageLookupWithFit(paths: string[], wake: WorkerRef): Receiver<PageLookup> | null {
    ///   const [replyTx, replyRx] = oneShot();
    ///   if (!this.readTx.send({ kind: "lookupPage", paths, reply: replyTx, wake })) return null;
    ///   return replyRx;
    /// }
    /// ```
    pub(crate) fn request_page_lookup_with_fit(
        &self,
        paths: &[PathBuf],
        wake: std::thread::Thread,
    ) -> Option<mpsc::Receiver<service::PageLookup>> {
        // What:     Create the one-shot reply channel for the asynchronous page lookup.
        // Why:      The answer arrives on the controller's loop after the actor handles the request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [replyTx, replyRx] = oneShot();
        // ```
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        // What:     Queue the lookup with the thread to wake and return the receiver.
        // Why:      A closed actor returns `None` so the rows stay unchanged without a blocking wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.readTx.send({ kind: "lookupPage", paths: paths.slice(), reply: replyTx, wake })) return null;
        // return replyRx;
        // ```
        if !self.read_tx.send(Read::LookupPage {
            paths: paths.to_vec(),
            reply: reply_tx,
            wake: Some(wake),
        }) {
            return None;
        }
        return Some(reply_rx);
    }

    /// What:
    ///     `pub(crate) fn hold_actor_for_test(&self)` blocks the cache actor until the returned sender is used or dropped.
    /// Why:
    ///     A test holds the actor busy while it checks that visible-row lookup returns and audio pumping continues.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holdActorForTest(): Sender<void> {
    ///   const [enteredTx, enteredRx] = oneShot();
    ///   const [releaseTx, releaseRx] = channel();
    ///   this.readTx.send({ kind: "holdActorForTest", entered: enteredTx, release: releaseRx });
    ///   enteredRx.receiveWithTimeout(5_000);
    ///   return releaseTx;
    /// }
    /// ```
    #[cfg(test)]
    pub(crate) fn hold_actor_for_test(&self) -> mpsc::Sender<()> {
        // What:     Create the entry signal and the release channel the actor blocks on.
        // Why:      The test must know the actor reached the hold before it starts timing the lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [enteredTx, enteredRx] = oneShot();
        // const [releaseTx, releaseRx] = channel();
        // ```
        let (entered_tx, entered_rx) = mpsc::sync_channel(1);
        let (release_tx, release_rx) = mpsc::channel::<()>();
        // What:     Queue the hold request and wait, with a bound, until the actor entered it.
        // Why:      A closed actor must fail the test rather than leave the assertion racing an unheld actor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.readTx.send({ kind: "holdActorForTest", entered: enteredTx, release: releaseRx });
        // enteredRx.receiveWithTimeout(5_000);
        // ```
        let _ = self.read_tx.send(Read::HoldActorForTest {
            entered: entered_tx,
            release: release_rx,
        });
        let _ = entered_rx.recv_timeout(std::time::Duration::from_secs(5));
        // What:     Hand back the sender whose message or drop releases the actor.
        // Why:      The guard stays in scope through the test's checks and drops on unwind too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return releaseTx;
        // ```
        return release_tx;
    }

    /// What:
    ///     `pub(crate) fn seed_gain_for_test(&self, path, gain)` stores one gain in the actor's in-memory table
    ///     and waits for that write,
    ///     so a test can start a track that already has its table entry.
    /// Why:
    ///     Controller tests of a measured start need a table gain without running the whole fill path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seedGainForTest(path: string, gain: number): void {
    ///   const [replyTx, replyRx] = oneShot();
    ///   this.readTx.send({ kind: "seedGainForTest", path, gain, reply: replyTx });
    ///   replyRx.receive();
    /// }
    /// ```
    #[cfg(test)]
    pub(crate) fn seed_gain_for_test(
        &self,
        path: &Path,
        gain: f32,
    ) {
        // What:     Create the one-shot reply channel and queue the seed request.
        // Why:      Waiting for the reply proves the table already answers this gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [replyTx, replyRx] = oneShot();
        // this.readTx.send({ kind: "seedGainForTest", path, gain, reply: replyTx });
        // ```
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        if !self.read_tx.send(Read::SeedGainForTest {
            path: path.to_path_buf(),
            gain,
            reply: reply_tx,
        }) {
            return;
        }
        // What:     Wait for the actor's reply before returning.
        // Why:      The next table read in the test must see the seeded gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // replyRx.receive();
        // ```
        let _ = reply_rx.recv();
    }
}
