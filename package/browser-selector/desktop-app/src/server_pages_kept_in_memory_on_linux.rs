//! Keeps the pages a waiting picker server's next window needs in memory,
//! as Linux does it:
//! after a window closes a thread of its own
//! locks the server's own private pages
//! and offers the server's present file pages to helper programs that lock them.
//!
//! The work runs on a thread of its own and never on the event loop,
//! so a link that arrives while a pass runs is answered without waiting for it.
//! The thread wakes only when a window closes.

/// The keeper that offers file pages to helper programs.
/// What:
///     `HeldFilePages` scans the server's present non-writable file pages and talks to the helpers.
/// Why:
///     A helper process's lock limit holds pages another process could not lock inside the server's limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HeldFilePages, HeldFilePagesOutcome } from './held_file_pages_on_linux.ts';
/// ```
use crate::held_file_pages::{
    HeldFilePages,
    HeldFilePagesOutcome,
};
/// The set of private pages the server locks in itself.
/// What:
///     `PrivatePages` scans the server's own anonymous and privately written pages and locks them.
/// Why:
///     Only the server itself can lock its private pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PrivatePages } from './server_private_pages_on_linux.ts';
/// ```
use crate::server_private_pages::{
    PrivateLockingOutcome,
    PrivatePages,
};
/// A program's own lines.
/// What:
///     `write_line` writes one line to standard error and never ends the program over it.
/// Why:
///     The pass summary and the one shortfall line go to the server's log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector-shared/lines';
/// ```
use browser_selector_shared_by_client_and_server::lines_written_to_standard_error::write_line;
/// The standard library's input and output failures.
/// What:
///     `io::Result` is "a value,
/// or why a thread could not start".
/// Why:
///     Starting the keeper thread can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// A borrowed path and an owned path.
/// What:
///     `Path` is a path someone else owns;
///     `PathBuf` owns its text.
/// Why:
///     The keeper thread owns the server program's path for the server's life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// A one-time slot and a channel between threads.
/// What:
///     `OnceLock` holds the sender once it is set;
///     `mpsc::Sender` sends a message to the keeper thread.
/// Why:
///     The event loop tells the keeper after a window closes without waiting for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from 'node:worker_threads';
/// ```
use std::sync::{
    OnceLock,
    mpsc,
};
/// Starting a thread.
/// What:
///     `thread::Builder` names a thread and reports why one could not start.
/// Why:
///     The pass must run off the event loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;
/// A moment on a clock that only goes forward.
/// What:
///     `Instant` measures a span of time.
/// Why:
///     The summary line states how long the pass took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;

/// What:
///     The words the server logs when a pass kept pages for the next window.
///     The test waits for one such line after each window closes.
/// Why:
///     One constant keeps the log and the test from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEEPING_THE_PAGES = 'keeping the pages a window needs in memory';
/// ```
pub(crate) const KEEPING_THE_PAGES: &str = "keeping the pages a window needs in memory";

/// What:
///     The sending end of the keeper thread's channel,
///     set once the thread runs.
/// Why:
///     A window closing on the event loop wakes the keeper with one message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let windowClosedSender: MessagePort | undefined = undefined;
/// ```
static WINDOW_CLOSED_SENDER: OnceLock<mpsc::Sender<()>> = OnceLock::new();

/// What:
///     Starts the keeper thread and returns at once.
///     `this_program` is the server's own file,
///     beside which the helper program stands.
/// Why:
///     A waiting server must hold its next window's pages before a link arrives,
///     and a pass must not delay a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(thisProgram: string): void;
/// ```
pub(crate) fn start(this_program: &Path) -> io::Result<()> {
    // What:     `mpsc::channel()` makes the sender and receiver of the keeper's channel.
    // Why:      Each message asks for one pass after a window closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { port1: sender, port2: receiver } = new MessageChannel();
    // ```
    let (sender, receiver) = mpsc::channel();
    // `this_program.to_path_buf()` copies the path into owned text for the thread.
    let program = this_program.to_path_buf();
    // What:     `thread::Builder::new().name(...).spawn(closure)?` starts a thread with a name; `move` gives
    //           the closure the path and receiver; `?` returns at once when no thread could start.
    // Why:      The thread lives for the server's life and sleeps in the channel between windows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(() => { const keeper = new Keeper(program); for await (const _ of receiver) keeper.afterWindowClosed(); });
    // ```
    thread::Builder::new()
        .name("pages in memory".into())
        .spawn(move || {
            // `Keeper::new(program)` builds the record for this thread.
            let mut keeper = Keeper::new(program);
            // What:     `for _ in receiver.iter()` waits for each message until the sender is gone; each message
            //           runs `keeper.after_window_closed()`.
            // Why:      The thread wakes for nothing while the server waits between windows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for await (const _ of receiver) keeper.afterWindowClosed();
            // ```
            for _ in receiver.iter() {
                keeper.after_window_closed();
            }
        })?;
    // What:     `let _ = WINDOW_CLOSED_SENDER.set(sender);` stores the sending end for the event loop to use;
    //           the answer is discarded because a server starts once.
    // Why:      A window closing reaches the sender through this slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // windowClosedSender = sender;
    // ```
    let _ = WINDOW_CLOSED_SENDER.set(sender);
    // `Ok(())` is the tail expression; it reports that the keeper thread started.
    return Ok(());
}

/// What:
///     Tells the keeper thread to look again at which pages the server needs,
///     whatever the reason,
///     without waiting for its pass.
/// Why:
///     A closed window is one reason and reading the browser list again is another;
///     the pass must not hold up the next link or the thread that asks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookAgain(): void { windowClosedSender?.postMessage(undefined); }
/// ```
pub(crate) fn look_again() {
    // What:     `if let Some(sender) = WINDOW_CLOSED_SENDER.get()` takes the sender once it is set;
    //           `let _ = sender.send(())` queues one pass and discards a failure when the thread is gone.
    // Why:      A keeper that failed to start leaves nothing to tell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // windowClosedSender?.postMessage(undefined);
    // ```
    if let Some(sender) = WINDOW_CLOSED_SENDER.get() {
        let _ = sender.send(());
    }
}

/// What:
///     The keeper thread's state:
///     the private pages keeper,
///     the file pages keeper,
///     the bytes each held at the last pass,
///     and whether a failure of either was already logged.
/// Why:
///     One record follows the server's whole life on the keeper thread,
///     and its last totals show whether a pass lost pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Keeper = { privatePages: PrivatePages; filePages: HeldFilePages; privateBytesLocked: number; fileBytesHeld: number; reportedPrivateFailure: boolean; reportedFileScanFailure: boolean };
/// ```
pub(crate) struct Keeper {
    /// The server's own private pages.
    private_pages: PrivatePages,
    /// The helpers and the file pages they hold.
    file_pages: HeldFilePages,
    /// The bytes the process locked at the last pass.
    private_bytes_locked: u64,
    /// The file bytes helpers held at the last pass.
    file_bytes_held: u64,
    /// Whether the private pages' failure or shortfall line was written.
    reported_private_failure: bool,
    /// Whether a failure to scan the file pages was written.
    reported_file_scan_failure: bool,
}

/// What:
///     Makes a keeper and runs one pass after each closed window.
/// Why:
///     The keeper thread calls only these two operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Keeper { static new(serverProgram: string): Keeper; afterWindowClosed(): void; }
/// ```
impl Keeper {
    /// What:
    ///     Makes a keeper for the server whose own program is `this_program`.
    /// Why:
    ///     Each server starts with no private pages locked by this keeper and no helpers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(thisProgram: string): Keeper;
    /// ```
    pub(crate) fn new(this_program: PathBuf) -> Self {
        // `HeldFilePages::new(&this_program)` builds the file keeper; `&` lends the path.
        let file_pages = HeldFilePages::new(&this_program);
        // `PrivatePages::new()` builds the private keeper with nothing locked.
        let private_pages = PrivatePages::new();
        // `Self { ... }` returns the keeper with both failure flags unset.
        return Self {
            private_pages,
            file_pages,
            private_bytes_locked: 0,
            file_bytes_held: 0,
            reported_private_failure: false,
            reported_file_scan_failure: false,
        };
    }

    /// What:
    ///     Writes the line about the server's private pages once,
    ///     naming the reason.
    ///     `reason` is lent to read.
    /// Why:
    ///     A shortfall or refusal is said once and the server runs on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportPrivateFailure(reason: string): void { if (this.reportedPrivateFailure) return; this.reportedPrivateFailure = true; writeLine(`picker server: the server's private pages are not all kept in memory: ${reason}`); }
    /// ```
    fn report_private_failure(
        &mut self,
        reason: &str,
    ) {
        // `if self.reported_private_failure { return; }` leaves after the one line.
        if self.reported_private_failure {
            return;
        }
        // `self.reported_private_failure = true;` records that the line was written.
        self.reported_private_failure = true;
        // `write_line(&format!(...))` writes the line.
        write_line(&format!(
            "picker server: the server's private pages are not all kept in memory: {reason}"
        ));
    }

    /// What:
    ///     Runs one pass after a window closed:
    ///     locks the server's present private pages,
    ///     offers new file pages to helpers,
    ///     and writes one summary line with the numbers and the pass's time
    ///     only when the pass held something new or lost something held.
    /// Why:
    ///     This follows the server and keeps its next window's pages in memory,
    ///     without growing the in-memory log on a pass that changed nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// afterWindowClosed(): void;
    /// ```
    pub(crate) fn after_window_closed(&mut self) {
        // `Instant::now()` starts the pass's clock.
        let started = Instant::now();
        // What:     `match self.private_pages.lock_present_private_pages()` takes `Ok(outcome)` for the pass's
        //           numbers, and `Err(error)` reports it once and treats the pass as locking nothing.
        // Why:      A failure to read `/proc` must not end the server.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let outcome; try { outcome = this.privatePages.lockPresentPrivatePages(); } catch (error) { this.reportPrivateFailure(String(error)); outcome = { newlyLockedBytes: 0, totalLockedBytes: this.privateBytesLocked, shortfall: undefined }; }
        // ```
        let private_outcome: PrivateLockingOutcome =
            match self.private_pages.lock_present_private_pages() {
                Ok(outcome) => outcome,
                Err(error) => {
                    self.report_private_failure(&error.to_string());
                    PrivateLockingOutcome {
                        newly_locked_bytes: 0,
                        total_locked_bytes: self.private_bytes_locked,
                        shortfall: None,
                    }
                }
            };
        // What:     `if let Some(reason) = private_outcome.shortfall` reports the shortfall once; `&reason`
        //           lends the text.
        // Why:      The system refuses or allows fewer private pages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (privateOutcome.shortfall !== undefined) this.reportPrivateFailure(privateOutcome.shortfall);
        // ```
        if let Some(reason) = private_outcome.shortfall {
            self.report_private_failure(&reason);
        }
        // What:     `match self.file_pages.hold_new_pages()` takes `Ok(outcome)` for the file pass's numbers,
        //           and `Err(error)` writes one line the first time and treats the pass as holding nothing.
        // Why:      A scan failure must not end the server, and the summary line still appears.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let fileOutcome; try { fileOutcome = this.filePages.holdNewPages(); } catch (error) { if (!this.reportedFileScanFailure) { this.reportedFileScanFailure = true; writeLine(`picker server: the file pages could not be scanned: ${error}`); } fileOutcome = { newlyHeldBytes: 0, totalHeldBytes: this.fileBytesHeld, helperCount: 0 }; }
        // ```
        let file_outcome: HeldFilePagesOutcome = match self.file_pages.hold_new_pages() {
            Ok(outcome) => outcome,
            Err(error) => {
                if !self.reported_file_scan_failure {
                    self.reported_file_scan_failure = true;
                    write_line(&format!(
                        "picker server: the file pages could not be scanned: {error}"
                    ));
                }
                HeldFilePagesOutcome {
                    newly_held_bytes: 0,
                    total_held_bytes: self.file_bytes_held,
                    helper_count: 0,
                }
            }
        };
        // What:     `private_changed` is true when this pass newly locked private bytes or the process locks fewer
        //           than last pass; `file_changed` is true when helpers newly held bytes or hold fewer than last pass.
        // Why:      A pass that held nothing new and lost nothing writes no line, so the in-memory log stays fixed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const privateChanged = privateOutcome.newlyLockedBytes > 0 || privateOutcome.totalLockedBytes < this.privateBytesLocked;
        // this.privateBytesLocked = privateOutcome.totalLockedBytes;
        // const fileChanged = fileOutcome.newlyHeldBytes > 0 || fileOutcome.totalHeldBytes < this.fileBytesHeld;
        // this.fileBytesHeld = fileOutcome.totalHeldBytes;
        // ```
        let private_changed = private_outcome.newly_locked_bytes > 0
            || private_outcome.total_locked_bytes < self.private_bytes_locked;
        self.private_bytes_locked = private_outcome.total_locked_bytes;
        let file_changed = file_outcome.newly_held_bytes > 0
            || file_outcome.total_held_bytes < self.file_bytes_held;
        self.file_bytes_held = file_outcome.total_held_bytes;
        // What:     `if private_changed || file_changed` writes the summary line only when the pass changed what is held.
        // Why:      The test waits for this line after a window that added or lost pages, and a quiet pass writes none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (privateChanged || fileChanged) writeLine(`picker server: ${KEEPING_THE_PAGES} (${privateOutcome.newlyLockedBytes} private bytes locked, ${fileOutcome.newlyHeldBytes} new file bytes held, ${fileOutcome.totalHeldBytes} file bytes held by ${fileOutcome.helperCount} helpers, ${started.elapsed().as_millis()} ms)`);
        // ```
        if private_changed || file_changed {
            write_line(&format!(
                "picker server: {KEEPING_THE_PAGES} ({} private bytes locked, {} new file bytes held, {} file bytes held by {} helpers, {} ms)",
                private_outcome.newly_locked_bytes,
                file_outcome.newly_held_bytes,
                file_outcome.total_held_bytes,
                file_outcome.helper_count,
                started.elapsed().as_millis()
            ));
        }
    }
}
