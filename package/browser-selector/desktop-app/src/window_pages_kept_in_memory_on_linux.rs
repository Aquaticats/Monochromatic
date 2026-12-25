//! Keeps in memory the pages a waiting picker server's next window needs,
//! as Linux does it:
//! follows which pages a window touches,
//! locks the ones within the lock budget,
//! and lets the system take the rest with one line in the log.
//!
//! The keeper runs on a thread of its own after a window closes.
//! It never runs on the event loop and never holds a lock the window opening waits on,
//! except while `/proc/self/clear_refs` is written for the next window.
//! A replacement of a library or font changes the file identity of its mappings,
//! so the old pages are forgotten and the new ones are followed.

/// The standard library's input and output failures.
/// What:
///     `io::Result` carries a value or the reason an operation failed.
/// Why:
///     `/proc` reads,
/// page advice and locking can each fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// A map from page address to remembered page.
/// What:
///     `BTreeMap` is Rust's ordered `Map`.
/// Why:
///     The keeper keeps one entry per page address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Map()`.
/// ```
use std::collections::BTreeMap;
/// A raw C pointer for `mlock` and `munlock`.
/// What:
///     `c_void` is C's untyped pointer target.
/// Why:
///     The locking calls take raw addresses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a numeric address.
/// ```
use std::ffi::c_void;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The server's own path is read to find its file identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// An atomic whole number.
/// What:
///     `AtomicUsize` is a number changed safely from several threads.
/// Why:
///     The event loop counts open windows while the keeper checks whether any is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: an `Int32Array` with `Atomics`.
/// ```
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
/// A channel,
/// a one-time slot and a reader-writer lock.
/// What:
///     `mpsc` passes scan requests to the keeper thread;
///     `OnceLock` holds the sender for the process's life;
///     `RwLock` lets the window opening and the reference clearing wait for each other briefly.
/// Why:
///     The keeper thread sleeps between windows and must not lose a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel, Worker } from 'node:worker_threads';
/// ```
use std::sync::{
    OnceLock,
    RwLock,
    mpsc,
};
/// Starting a thread.
/// What:
///     `thread::Builder` names a thread and reports why one could not start.
/// Why:
///     Scanning and locking happen off the event loop.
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
///     The server logs how long a scan and lock pass took for a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `performance.now()`.
/// ```
use std::time::Instant;

/// A program's own lines.
/// What:
///     `write_line` writes one line to standard error.
/// Why:
///     The server says in its log what it kept and what the system refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector/lines';
/// ```
use browser_selector_shared_by_client_and_server::lines_written_to_standard_error::write_line;
/// Linux's memory advice and locking calls.
/// What:
///     `rustix::mm` has `madvise`,
/// `mlock` and `munlock`.
/// Why:
///     The keeper marks mappings for tracking and locks touched pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `mlock` and `munlock`.
/// ```
use rustix::mm;

/// What:
///     Reading and choosing the pages to keep.
///     `#[path = "..."] mod name;` makes the named file a module under that name.
/// Why:
///     Its file name is for Linux and its module name names no system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as readingAndChoosingPages from './window_pages_kept_in_memory/reading_and_choosing_pages_on_linux.ts';
/// ```
#[path = "window_pages_kept_in_memory/reading_and_choosing_pages_on_linux.rs"]
mod reading_and_choosing_pages;
/// What:
///     Remembering touched pages and forgetting replaced mappings.
/// Why:
///     Its file name is for Linux and its module name names no system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as rememberedPages from './window_pages_kept_in_memory/remembered_pages_on_linux.ts';
/// ```
#[path = "window_pages_kept_in_memory/remembered_pages_on_linux.rs"]
mod remembered_pages;
/// What:
///     Finding touched pages and marking candidate mappings.
/// Why:
///     Its file name is for Linux and its module name names no system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as trackingPages from './window_pages_kept_in_memory/tracking_pages_on_linux.ts';
/// ```
#[path = "window_pages_kept_in_memory/tracking_pages_on_linux.rs"]
mod tracking_pages;

/// What:
///     The words the server logs when a pass kept pages for the next window,
///     the words the test waits for.
/// Why:
///     One constant keeps the log and the test from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEEPING_THE_PAGES = 'keeping the pages a window needs in memory';
/// ```
pub(crate) const KEEPING_THE_PAGES: &str = "keeping the pages a window needs in memory";

/// What:
///     The words the server logs once when the system refuses or allows fewer pages than a window needs.
/// Why:
///     The brief asks for one line in the log saying what was not kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAGES_NOT_ALL_KEPT = 'the pages a window needs are not all kept in memory';
/// ```
pub(crate) const PAGES_NOT_ALL_KEPT: &str = "the pages a window needs are not all kept in memory";

/// The path of the process's reference clearing file.
/// What:
///     `/proc/self/clear_refs` is the kernel file that clears accessed bits.
/// Why:
///     Writing it before a window makes the next scan see only that window's touches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLEAR_REFS_PATH = '/proc/self/clear_refs';
/// ```
const CLEAR_REFS_PATH: &str = "/proc/self/clear_refs";

/// The path of the process's memory map list.
/// What:
///     `/proc/self/maps` lists mappings and their permissions.
/// Why:
///     The keeper validates remembered pages and splits mappings through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAPS_PATH = '/proc/self/maps';
/// ```
const MAPS_PATH: &str = "/proc/self/maps";

/// The path of the process's resource limits.
/// What:
///     `/proc/self/limits` reports the soft and hard `Max locked memory` limit.
/// Why:
///     The keeper chooses pages within that limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIMITS_PATH = '/proc/self/limits';
/// ```
const LIMITS_PATH: &str = "/proc/self/limits";

/// The path of the process's status file.
/// What:
///     `/proc/self/status` reports `VmLck`,
/// the bytes locked now.
/// Why:
///     The keeper subtracts other locks from the limit to know its budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATUS_PATH = '/proc/self/status';
/// ```
const STATUS_PATH: &str = "/proc/self/status";

/// What:
///     The sender of scan requests while the keeper thread runs.
/// Why:
///     The event loop signals the keeper after the last window closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOW_PAGES = { sender: undefined as MessagePort | undefined };
/// ```
static WINDOW_PAGES: OnceLock<mpsc::Sender<()>> = OnceLock::new();

/// What:
///     How many windows are open now.
/// Why:
///     The keeper clears accessed bits only while no window is opening or open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_OPEN = { value: 0 };
/// ```
static WINDOWS_OPEN: AtomicUsize = AtomicUsize::new(0);

/// What:
///     Whether the referenced bits were cleared since the last window closed.
/// Why:
///     The next window skips the clear when the keeper already cleared them after the previous window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFERENCES_CLEARED = { value: false };
/// ```
static REFERENCES_CLEARED: AtomicBool = AtomicBool::new(false);

/// What:
///     The gate between opening a window and clearing accessed bits.
/// Why:
///     A window opening takes the read side and the clearing takes the write side,
///     so clearing finishes before a new window touches a page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRACKING_GATE = new RWLock();
/// ```
static TRACKING_GATE: RwLock<()> = RwLock::new(());

/// What:
///     Starts the page keeper thread and returns after it split the mappings and cleared the
///     referenced bits,
///     so a request accepted later is already tracked.
///     `this_program` is the server's own file.
/// Why:
///     A waiting server must hold its next window's pages before a link arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(thisProgram: string): void;
/// ```
pub(crate) fn start(this_program: &Path) -> io::Result<()> {
    // What:     `tracking_pages::program_files(this_program)?` reads the server program's device and inode
    //           and the client file's beside it, or returns the failure.
    // Why:      The program file is kept first and the client file is skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = programFiles(thisProgram);
    // ```
    let files = tracking_pages::program_files(this_program)?;
    // What:     `mpsc::channel()` makes the two ends of a scan-request channel;
    //           `let (ready_sender, ready_receiver) = mpsc::channel();` makes a one-shot line for the thread's
    //           preparation result.
    // Why:      The server waits for the first split and clear before accepting requests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { port1: sender, port2: receiver } = new MessageChannel();
    // const { port1: readySender, port2: readyReceiver } = new MessageChannel();
    // ```
    let (sender, receiver) = mpsc::channel();
    let (ready_sender, ready_receiver) = mpsc::channel();
    // What:     `thread::Builder::new().name(...).spawn(closure)?` starts the keeper thread; `move` gives the
    //           closure the paths and channels; `?` returns the failure when no thread could start.
    // Why:      The keeper must not run on the event loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(() => { ... });
    // ```
    thread::Builder::new()
        .name("window pages".into())
        .spawn(move || {
            // `let mut keeper = Keeper::prepare(files);` runs the first split and clear.
            let mut keeper = Keeper::prepare(files);
            // What:     `if ready_sender.send(()).is_err() { return; }` wakes the starting thread or ends when it
            //           is already gone.
            // Why:      Starting returns only after preparation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!readySender.postMessage(undefined)) return;
            // ```
            if ready_sender.send(()).is_err() {
                return;
            }
            // What:     `for _ in receiver.iter()` waits for each scan request until the sender is dropped;
            //           `keeper.after_window_closed();` runs one pass.
            // Why:      The thread sleeps in the kernel between windows, using no processor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for await (const _ of receiver) keeper.afterWindowClosed();
            // ```
            for _ in receiver.iter() {
                keeper.after_window_closed();
            }
        })?;
    // What:     `if ready_receiver.recv().is_err() { ... }` waits for preparation or fails when the thread ended.
    // Why:      No request may be accepted before the mappings are tracked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await readyReceiver.receive();
    // ```
    if ready_receiver.recv().is_err() {
        return Err(io::Error::other(
            "the page keeper stopped before it started",
        ));
    }
    // What:     `let _ = WINDOW_PAGES.set(sender);` stores the sender for the event loop.
    // Why:      The first server start succeeds; a second start in the same process cannot happen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // WINDOW_PAGES.sender = sender;
    // ```
    let _ = WINDOW_PAGES.set(sender);
    return Ok(());
}

/// What:
///     Clears the referenced bits before a window draws when the keeper did not clear them.
/// Why:
///     The first window's touches must be counted without the server's startup pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearBeforeWindow(): void;
/// ```
pub(crate) fn clear_before_window() {
    // `if REFERENCES_CLEARED.swap(false, Ordering::SeqCst) { return; }` leaves when already cleared.
    if REFERENCES_CLEARED.swap(false, Ordering::SeqCst) {
        return;
    }
    // `let _ = tracking_pages::clear_referenced_bits(CLEAR_REFS_PATH);` clears accessed bits; a failure is retried by the keeper.
    let _ = tracking_pages::clear_referenced_bits(CLEAR_REFS_PATH);
}

/// What:
///     Records that a window is about to open,
///     waiting only for a reference clearing already in progress.
/// Why:
///     A clearing must not erase the accesses of a window that just started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowOpened(): void;
/// ```
pub(crate) fn window_opened() {
    // What:     `TRACKING_GATE.read()` takes the shared side of the gate; `.expect(...)` stops with the words when
    //           a panic poisoned it.
    // Why:      Clearing cannot run while a window is being counted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const guard = TRACKING_GATE.readLock();
    // ```
    let guard = TRACKING_GATE
        .read()
        .expect("the window tracking gate is not poisoned");
    // What:     `REFERENCES_CLEARED.store(false, Ordering::SeqCst)` marks that this window's accesses are
    //           not cleared yet; `WINDOWS_OPEN.fetch_add(1, Ordering::SeqCst)` counts the new window.
    // Why:      The next window opens only after the keeper cleared this window's references.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // REFERENCES_CLEARED.value = false; WINDOWS_OPEN.value += 1;
    // ```
    REFERENCES_CLEARED.store(false, Ordering::SeqCst);
    WINDOWS_OPEN.fetch_add(1, Ordering::SeqCst);
    // What:     `drop(guard)` releases the shared side of the gate before the window draws.
    // Why:      The keeper then skips clearing while this window is open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // guard.release();
    // ```
    drop(guard);
}

/// What:
///     Records that a window closed.
/// Why:
///     The keeper clears accessed bits only when no window is open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowHidden(): void;
/// ```
pub(crate) fn window_hidden() {
    // `WINDOWS_OPEN.fetch_sub(1, Ordering::SeqCst)` counts the closed window.
    WINDOWS_OPEN.fetch_sub(1, Ordering::SeqCst);
}

/// What:
///     Asks the keeper thread for a pass after the last window closed.
/// Why:
///     Locking happens after a window closed,
///     never while it opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanAfterWindowClosed(): void;
/// ```
pub(crate) fn scan_after_window_closed() {
    // What:     `if let Some(sender) = WINDOW_PAGES.get()` takes the sender when the keeper started;
    //           `let _ = sender.send(())` queues one pass.
    // Why:      A start failure leaves nothing to ask.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // WINDOW_PAGES.sender?.postMessage(undefined);
    // ```
    if let Some(sender) = WINDOW_PAGES.get() {
        let _ = sender.send(());
    }
}

/// What:
///     The keeper thread's state:
///     the server's and client file's identities,
///     remembered pages,
///     the pages locked now,
///     the pass number,
///     and whether a refusal or tracking failure was logged.
/// Why:
///     One record follows the server's whole life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Keeper = { files: ProgramFiles; remembered: Map<number, RememberedPage>; locked: number[]; generation: number; reportedRefusal: boolean; reportedTrackingFailure: boolean };
/// ```
struct Keeper {
    /// Device and inode of the server program and client file.
    files: reading_and_choosing_pages::ProgramFiles,
    /// Pages windows touched,
    /// by address.
    remembered: BTreeMap<u64, remembered_pages::RememberedPage>,
    /// The page addresses locked now.
    locked: Vec<u64>,
    /// The last pass's number.
    generation: u64,
    /// Whether the refusal line was logged.
    reported_refusal: bool,
    /// Whether a tracking failure was logged.
    reported_tracking_failure: bool,
}

/// What:
///     Prepares one keeper and runs one pass after a window closes.
/// Why:
///     The keeper thread calls these two operations only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Keeper { static prepare(files: ProgramFiles): Keeper; afterWindowClosed(): void; }
/// ```
impl Keeper {
    /// What:
    ///     Builds a keeper,
    ///     splits the current candidate mappings,
    ///     and clears the referenced bits before the first window.
    /// Why:
    ///     The first window's touches must be visible per area.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static prepare(files: ProgramFiles): Keeper {
    ///   const keeper = new Keeper(files);
    ///   keeper.splitMappings();
    ///   keeper.clearReferences();
    ///   return keeper;
    /// }
    /// ```
    fn prepare(files: reading_and_choosing_pages::ProgramFiles) -> Self {
        // What:     `Self { ... }` builds the record with no remembered or locked pages and the flags unset;
        //           `Vec::new()` makes an empty list.
        // Why:      Each server starts with nothing locked by this keeper.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keeper = { files, remembered: new Map(), locked: [], generation: 0, reportedRefusal: false, reportedTrackingFailure: false };
        // ```
        let keeper = Self {
            files,
            remembered: BTreeMap::new(),
            locked: Vec::new(),
            generation: 0,
            reported_refusal: false,
            reported_tracking_failure: false,
        };
        return keeper;
    }

    /// What:
    ///     Reports a tracking failure once,
    ///     naming the failure.
    ///     `result` is the operation's outcome.
    /// Why:
    ///     The server must run on when tracking fails,
    ///     and say so once in its log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportTrackingFailure(result: Result): void {
    ///   if (!result.ok && !this.reportedTrackingFailure) { this.reportedTrackingFailure = true; writeLine(...); }
    /// }
    /// ```
    fn report_tracking_failure(
        &mut self,
        result: io::Result<()>,
    ) {
        // What:     `let Err(error) = result else { return; };` leaves when the operation succeeded.
        // Why:      Only a failure needs a line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (result.ok) return; const error = result.error;
        // ```
        let Err(error) = result else {
            return;
        };
        // `if self.reported_tracking_failure { return; }` leaves after the first line.
        if self.reported_tracking_failure {
            return;
        }
        // `self.reported_tracking_failure = true;` records that the line is written.
        self.reported_tracking_failure = true;
        // What:     `write_line(&format!(...))` writes one line naming the failure.
        // Why:      The owner sees why pages are not followed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeLine(`picker server: some pages a window needs cannot be tracked: ${error.message}`);
        // ```
        write_line(&format!(
            "picker server: some pages a window needs cannot be tracked: {error}"
        ));
    }

    /// What:
    ///     Splits current candidate mappings,
    ///     logging a failure once.
    /// Why:
    ///     New mappings that appear during a window must be split before the next window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// splitMappings(): void { this.reportTrackingFailure(splitCandidateMappings(this.files)); }
    /// ```
    fn split_mappings(&mut self) {
        // `let result = tracking_pages::split_candidate_mappings(&self.files);` splits the mappings.
        let result = tracking_pages::split_candidate_mappings(&self.files);
        // What:     `self.report_tracking_failure(result);` logs a failure once.
        // Why:      Splitting can hit the mapping area limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.reportTrackingFailure(result);
        // ```
        self.report_tracking_failure(result);
    }

    /// What:
    ///     Clears every page's accessed bit without waiting for a window.
    /// Why:
    ///     The first window opens after this;
    ///     later passes clear under the gate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearReferences(): void { this.reportTrackingFailure(clearReferencedBits(CLEAR_REFS_PATH)); }
    /// ```
    fn clear_references(&mut self) {
        // `let result = tracking_pages::clear_referenced_bits(CLEAR_REFS_PATH);` writes `1` to clear refs.
        let result = tracking_pages::clear_referenced_bits(CLEAR_REFS_PATH);
        // What:     `self.report_tracking_failure(result);` logs a failure once.
        // Why:      A failure to clear means tracking cannot work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.reportTrackingFailure(result);
        // ```
        self.report_tracking_failure(result);
    }

    /// What:
    ///     Clears the referenced bits for the next window only when no window is open,
    ///     waiting for a window opening at the gate.
    /// Why:
    ///     A new window's early accesses must not be erased.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clearReferencesForNextWindow(): void;
    /// ```
    fn clear_references_for_next_window(&mut self) {
        // What:     `TRACKING_GATE.write()` takes the exclusive side of the gate; `.expect(...)` stops on poison.
        // Why:      No window may count itself open while clearing runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = TRACKING_GATE.writeLock();
        // ```
        let guard = TRACKING_GATE
            .write()
            .expect("the window tracking gate is not poisoned");
        // What:     `if WINDOWS_OPEN.load(Ordering::SeqCst) == 0 { self.clear_references(); }` clears when no window
        //           is open; `drop(guard)` releases the gate.
        // Why:      While a window is open, its references stay for the next pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (WINDOWS_OPEN.value === 0) this.clearReferences(); guard.release();
        // ```
        if WINDOWS_OPEN.load(Ordering::SeqCst) == 0 {
            self.clear_references();
        }
        drop(guard);
    }

    /// What:
    ///     Runs one pass after the last window closed:
    ///     scans touched pages,
    ///     updates the remembered set,
    ///     chooses pages within the lock budget,
    ///     unlocks and locks the difference,
    ///     clears references and logs.
    /// Why:
    ///     This follows the server and keeps its next window's pages in memory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// afterWindowClosed(): void;
    /// ```
    fn after_window_closed(&mut self) {
        // What:     `Instant::now()` starts the pass's clock.
        // Why:      The log reports how long the pass took.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = performance.now();
        // ```
        let started = Instant::now();
        // What:     `self.split_mappings();` splits the current candidate mappings page by page while no
        //           window draws, so the kernel reports each page's accessed bit separately.
        // Why:      A split mapping changes fault-around while a window opens, so it is done only after closing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.splitMappings();
        // ```
        self.split_mappings();
        // What:     `let touched = match tracking_pages::scan_touched_pages(&self.files) { Ok(touched) => touched,
        //           Err(error) => { self.report_tracking_failure(Err(error)); return; } };` scans or logs and
        //           leaves.
        // Why:      Without the scan there is nothing to choose.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let touched; try { touched = scanTouchedPages(this.files); } catch (error) { this.reportTrackingFailure(error); return; }
        // ```
        let touched = match tracking_pages::scan_touched_pages(&self.files) {
            Ok(touched) => touched,
            Err(error) => {
                self.report_tracking_failure(Err(error));
                return;
            }
        };
        // What:     `let restore_result = tracking_pages::restore_candidate_mappings(&self.files);` merges the
        //           split areas back and restores their dump advice.
        // Why:      The next split gives them fresh alternating advice for the following window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const restoreResult = restoreCandidateMappings(this.files);
        // ```
        let restore_result = tracking_pages::restore_candidate_mappings(&self.files);
        // `self.report_tracking_failure(restore_result);` logs a failure once.
        self.report_tracking_failure(restore_result);
        // What:     `self.generation += 1; let generation = self.generation;` starts a new pass number.
        // Why:      Newer pages are kept before older pages when the budget is short.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.generation += 1; const generation = this.generation;
        // ```
        self.generation += 1;
        let generation = self.generation;
        // What:     `remembered_pages::remember(&mut self.remembered, &touched, generation);` adds or refreshes the
        //           touched pages.
        // Why:      The remembered set is the union of windows' needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // remember(this.remembered, touched, generation);
        // ```
        remembered_pages::remember(&mut self.remembered, &touched, generation);
        // What:     `let mappings = match reading_and_choosing_pages::read_maps(MAPS_PATH) { Ok(mappings) => mappings,
        //           Err(error) => { self.report_tracking_failure(Err(error)); return; } };` reads current mappings
        //           or logs and leaves.
        // Why:      Remembered pages are checked against the mappings that exist now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let mappings; try { mappings = readMaps(MAPS_PATH); } catch (error) { this.reportTrackingFailure(error); return; }
        // ```
        let mappings = match reading_and_choosing_pages::read_maps(MAPS_PATH) {
            Ok(mappings) => mappings,
            Err(error) => {
                self.report_tracking_failure(Err(error));
                return;
            }
        };
        // What:     `let page_size = rustix::param::page_size() as u64;` is one page's byte length.
        // Why:      Addresses, lengths and budgets are in bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pageSize = pageSizeBytes();
        // ```
        let page_size_bytes = rustix::param::page_size() as u64;
        // What:     `remembered_pages::retain_mapped(&mut self.remembered, &mappings, &self.files, page_size_bytes);`
        //           drops pages whose mapping is gone or names another file page.
        // Why:      A replaced library or font must not keep stale addresses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // retainMapped(this.remembered, mappings, this.files, pageSize);
        // ```
        remembered_pages::retain_mapped(
            &mut self.remembered,
            &mappings,
            &self.files,
            page_size_bytes,
        );
        // What:     `self.locked.retain(|address| remembered_pages::page_is_mapped(&mappings, *address));`
        //           drops locked addresses whose mapping went away; the kernel already unlocked them.
        // Why:      `munlock` on an unmapped address fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.locked = this.locked.filter((address) => pageIsMapped(mappings, address));
        // ```
        let remembered = &self.remembered;
        self.locked.retain(|address| {
            return remembered.contains_key(address)
                && remembered_pages::page_is_mapped(&mappings, *address);
        });
        // What:     `let limit = reading_and_choosing_pages::read_lock_limit(LIMITS_PATH);` reads the soft
        //           `Max locked memory` limit, or nothing for unlimited.
        // Why:      The kernel charges all locked pages of the process against it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const limit = readLockLimit(LIMITS_PATH);
        // ```
        let limit = reading_and_choosing_pages::read_lock_limit(LIMITS_PATH);
        // What:     `let vmlck = read_locked_bytes(STATUS_PATH);` reads the bytes locked now, including the client
        //           file and this keeper's old locks.
        // Why:      Only the rest of the limit is this keeper's budget.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const vmlck = readLockedBytes(STATUS_PATH);
        // ```
        let vmlck = read_locked_bytes(STATUS_PATH);
        // `let our_locked = self.locked.len() as u64 * page_size_bytes;` is this keeper's old lock size.
        let our_locked = self.locked.len() as u64 * page_size_bytes;
        // `let other_locked = vmlck.saturating_sub(our_locked);` subtracts it from the total.
        let other_locked = vmlck.saturating_sub(our_locked);
        // What:     `let allowed_pages = match limit { Some(limit) => (limit.saturating_sub(other_locked) /
        //           page_size_bytes).try_into().unwrap_or(usize::MAX), None => usize::MAX };` turns the remaining
        //           bytes into a page count.
        // Why:      The selection takes pages up to this count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const allowedPages = limit === undefined ? Number.MAX_SAFE_INTEGER : Math.floor(Math.max(0, limit - otherLocked) / pageSize);
        // ```
        let allowed_pages = match limit {
            Some(limit_bytes) => usize::try_from(
                limit_bytes.saturating_sub(other_locked) / page_size_bytes,
            )
            .unwrap_or(usize::MAX),
            None => usize::MAX,
        };
        // What:     `let mut priorities = Vec::new();` builds the page list with each page's priority and
        //           recency; `for (address, page) in &self.remembered` visits each remembered page.
        // Why:      The server's own file comes first, then other files, then anonymous memory, newest first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const priorities = []; for (const [address, page] of this.remembered) { ... }
        // ```
        let mut priorities = Vec::new();
        for (address, page) in &self.remembered {
            // What:     `let newest = page.generation == generation;` marks a page touched by the latest window;
            //           `let priority = page.base_priority * 2 + u8::from(!newest);` combines kind and recency.
            // Why:      A newer page of a kind comes before an older one of the same kind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const newest = page.generation === generation; const priority = page.basePriority * 2 + (newest ? 0 : 1);
            // ```
            let newest = page.generation == generation;
            let priority = page.base_priority * 2 + u8::from(!newest);
            // `priorities.push(PagePriority { address: *address, priority });` adds the page.
            priorities.push(reading_and_choosing_pages::PagePriority {
                address: *address,
                priority,
            });
        }
        // What:     `let choice = reading_and_choosing_pages::choose_pages(&priorities, &self.locked,
        //           allowed_pages);` selects the pages to keep and the lock changes.
        // Why:      The lock budget decides how many pages are kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const choice = choosePages(priorities, this.locked, allowedPages);
        // ```
        let choice = reading_and_choosing_pages::choose_pages(&priorities, &self.locked, allowed_pages);
        // What:     `let mut refusal_reason: Option<String> = None;` holds the reason the system allowed less,
        //           `None` while all needed pages fit.
        // Why:      One line says once what the system refused or allowed less.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let refusalReason: string | undefined = undefined;
        // ```
        let mut refusal_reason: Option<String> = None;
        // What:     `if choice.needed_pages > allowed_pages { refusal_reason = Some(format!(...)); }` records that
        //           the limit holds fewer pages than a window needs.
        // Why:      The system allows less than the window needs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (choice.neededPages > allowedPages) refusalReason = `the system allows ${limit} bytes of locked memory`;
        // ```
        if choice.needed_pages > allowed_pages {
            let limit_text = match limit {
                Some(bytes) => bytes.to_string(),
                None => String::from("no limit"),
            };
            refusal_reason = Some(format!(
                "the system allows {limit_text} bytes of locked memory"
            ));
        }
        // What:     `let unlock_result = unlock_pages(&choice.to_unlock, page_size_bytes);` unlocks pages no
        //           longer kept.
        // Why:      Their pages can leave memory or be swapped again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unlockResult = unlockPages(choice.toUnlock, pageSize);
        // ```
        let unlock_result = unlock_pages(&choice.to_unlock, page_size_bytes);
        // What:     `self.report_tracking_failure(unlock_result);` logs a failure once.
        // Why:      A failed unlock leaves a page counted against the budget.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.reportTrackingFailure(unlockResult);
        // ```
        self.report_tracking_failure(unlock_result);
        // What:     `let mut to_unlock_set: BTreeSet<u64> = choice.to_unlock.iter().copied().collect();` copies
        //           the pages being unlocked; `self.locked.retain(|address| !to_unlock_set.contains(address));`
        //           removes them from the locked list.
        // Why:      The locked list must match what is locked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const toUnlock = new Set(choice.toUnlock); this.locked = this.locked.filter((address) => !toUnlock.has(address));
        // ```
        let to_unlock_set: std::collections::BTreeSet<u64> = choice.to_unlock.iter().copied().collect();
        self.locked
            .retain(|address| return !to_unlock_set.contains(address));
        // What:     `let (newly_locked, lock_failure) = lock_pages(&choice.to_lock, page_size_bytes);` locks pages
        //           not locked before and answers which succeeded and any failure.
        // Why:      The kernel may still refuse a page even within the computed budget.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { locked: newlyLocked, failure: lockFailure } = lockPages(choice.toLock, pageSize);
        // ```
        let (newly_locked, lock_failure) = lock_pages(&choice.to_lock, page_size_bytes);
        // What:     `self.locked.extend(newly_locked); self.locked.sort_unstable(); self.locked.dedup();` adds the
        //           pages locked now and keeps the list in order without duplicates.
        // Why:      The next pass compares against this list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.locked.push(...newlyLocked); this.locked = [...new Set(this.locked)].sort((a, b) => a - b);
        // ```
        self.locked.extend(newly_locked);
        self.locked.sort_unstable();
        self.locked.dedup();
        // What:     `if let Some(failure) = lock_failure && refusal_reason.is_none() { refusal_reason = Some(failure.to_string()); }`
        //           records the kernel's refusal when the budget did not already name one.
        // Why:      The log says why pages were not kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (lockFailure && refusalReason === undefined) refusalReason = lockFailure.message;
        // ```
        if let Some(failure) = lock_failure
            && refusal_reason.is_none()
        {
            refusal_reason = Some(failure.to_string());
        }
        // What:     `if let Some(reason) = refusal_reason && !self.reported_refusal { ... }` logs the refusal once.
        // Why:      The brief asks for one line when the system refuses or allows less.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (refusalReason && !this.reportedRefusal) { ... writeLine(...); this.reportedRefusal = true; }
        // ```
        if let Some(reason) = refusal_reason
            && !self.reported_refusal
        {
            self.reported_refusal = true;
            let locked_bytes = self.locked.len() as u64 * page_size_bytes;
            let needed_bytes = choice.needed_pages as u64 * page_size_bytes;
            write_line(&format!(
                "picker server: {PAGES_NOT_ALL_KEPT} (locked {locked_bytes} of {needed_bytes} bytes): {reason}"
            ));
        }
        // `self.clear_references_for_next_window();` clears accessed bits for the next window before the log line.
        self.clear_references_for_next_window();
        // What:     `let locked_bytes = self.locked.len() as u64 * page_size_bytes;` and
        //           `let needed_bytes = choice.needed_pages as u64 * page_size_bytes;` count the bytes.
        // Why:      The log states what the waiting server holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lockedBytes = this.locked.length * pageSize; const neededBytes = choice.neededPages * pageSize;
        // ```
        let locked_bytes = self.locked.len() as u64 * page_size_bytes;
        let needed_bytes = choice.needed_pages as u64 * page_size_bytes;
        let mut program_pages = 0_u64;
        let mut anonymous_pages = 0_u64;
        let mut other_pages = 0_u64;
        for page in self.remembered.values() {
            match page.base_priority {
                0 => program_pages += 1,
                1 => anonymous_pages += 1,
                _ => other_pages += 1,
            }
        }
        let program_bytes = program_pages * page_size_bytes;
        let anonymous_bytes = anonymous_pages * page_size_bytes;
        let other_bytes = other_pages * page_size_bytes;
        // What:     `write_line(&format!(...))` writes the success line with the elapsed milliseconds.
        // Why:      The test waits for this line, and the log says how long the pass took.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeLine(`picker server: ${KEEPING_THE_PAGES} (${lockedBytes} bytes locked, ${neededBytes} bytes needed, ${elapsed} ms)`);
        // ```
        write_line(&format!(
            "picker server: {KEEPING_THE_PAGES} ({locked_bytes} bytes locked, {needed_bytes} bytes needed: {program_bytes} program, {anonymous_bytes} anonymous, {other_bytes} other, {} ms)",
            started.elapsed().as_millis()
        ));
    }
}

/// What:
///     Reads the bytes locked by this process from `/proc/self/status`.
///     `path` is the status file's path.
///     Answers zero when the line is absent or unreadable.
/// Why:
///     The kernel charges every locked page,
///     including the client file,
///     against the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLockedBytes(path: string): number;
/// ```
fn read_locked_bytes(path: &str) -> u64 {
    // What:     `let Ok(text) = std::fs::read_to_string(path) else { return 0; };` reads the file or answers zero.
    // Why:      A missing status file leaves the budget computed from the limit as if nothing else were locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text; try { text = readFileSync(path, 'utf8'); } catch { return 0; }
    // ```
    let Ok(text) = std::fs::read_to_string(path) else {
        return 0;
    };
    // `for line in text.lines()` visits each status line.
    for line in text.lines() {
        // What:     `let Some(rest) = line.strip_prefix("VmLck:") else { continue; };` picks the locked bytes line.
        // Why:      Its number is in kilobytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!line.startsWith('VmLck:')) continue; const rest = line.slice('VmLck:'.length);
        // ```
        let Some(rest) = line.strip_prefix("VmLck:") else {
            continue;
        };
        // `let number = rest.split_whitespace().next().and_then(|text| text.parse::<u64>().ok()).unwrap_or(0);`
        // reads the number of kilobytes.
        let number = rest
            .split_whitespace()
            .next()
            .and_then(|field_text| return field_text.parse::<u64>().ok())
            .unwrap_or(0);
        // `return number * 1024;` converts kilobytes to bytes.
        return number * 1024;
    }
    // `0` means no line was found.
    return 0;
}

/// What:
///     Unlocks every page in `pages`,
///     grouped into consecutive runs.
///     `page_size_bytes` is one page's length.
///     Returns the first failure,
///     or success.
/// Why:
///     Pages no longer kept must become reclaimable again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unlockPages(pages: number[], pageSize: number): void;
/// ```
fn unlock_pages(
    pages: &[u64],
    page_size_bytes: u64,
) -> io::Result<()> {
    // What:     `reading_and_choosing_pages::coalesce_pages(pages, page_size_bytes)` turns sorted pages into runs;
    //           `for (start, length) in ...` visits each run.
    // Why:      One call unlocks a run of pages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [start, length] of coalescePages(pages, pageSize)) { ... }
    // ```
    for (start, length) in reading_and_choosing_pages::coalesce_pages(pages, page_size_bytes) {
        // What:     `unsafe { mm::munlock(start as *mut c_void, length as usize) }` unlocks the run; it is unsafe
        //           because the address is raw. `if let Err(error) = ...` converts and returns the failure.
        // Why:      A refusal leaves pages counted against the budget.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { munlock(start, length); } catch (error) { throw error; }
        // ```
        if let Err(error) = unsafe { mm::munlock(start as *mut c_void, length as usize) } {
            let converted: io::Error = error.into();
            return Err(converted);
        }
    }
    // `Ok(())` is the success case.
    return Ok(());
}

/// What:
///     Locks every page in `pages`,
///     grouped into consecutive runs,
///     falling back to one page at a time when a run is refused and stopping after the first page refused.
///     `page_size_bytes` is one page's length.
///     Answers the addresses actually locked and the first failure,
///     if any.
/// Why:
///     The server holds what it may when the system refuses part of the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockPages(pages: number[], pageSize: number): { locked: number[]; failure?: Error };
/// ```
fn lock_pages(
    pages: &[u64],
    page_size_bytes: u64,
) -> (Vec<u64>, Option<io::Error>) {
    // What:     `let mut locked = Vec::new();` holds the addresses actually locked;
    //           `let mut failure: Option<io::Error> = None;` holds the first refusal.
    // Why:      The caller records only pages the kernel took.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const locked = []; let failure = undefined;
    // ```
    let mut locked = Vec::new();
    let mut failure: Option<io::Error> = None;
    // `for (start, length) in reading_and_choosing_pages::coalesce_pages(pages, page_size_bytes)` visits each run.
    for (start, length) in reading_and_choosing_pages::coalesce_pages(pages, page_size_bytes) {
        // `if failure.is_some() { break; }` stops after the first refusal.
        if failure.is_some() {
            break;
        }
        // What:     `match unsafe { mm::mlock(start as *mut c_void, length as usize) }` tries the whole run.
        // Why:      A run usually succeeds in one call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let runOk = true; try { mlock(start, length); } catch { runOk = false; }
        // ```
        match unsafe { mm::mlock(start as *mut c_void, length as usize) } {
            Ok(()) => {
                // What:     `for address in (start..start + length).step_by(page_size_bytes as usize) { locked.push(address); }`
                //           records each page of the run.
                // Why:      The next pass needs per-page addresses.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let address = start; address < start + length; address += pageSize) locked.push(address);
                // ```
                for address in (start..start + length).step_by(page_size_bytes as usize) {
                    locked.push(address);
                }
            }
            Err(error) => {
                // What:     `let converted: io::Error = error.into();` converts the kernel error; `failure =
                //           Some(converted);` records it before trying pages one at a time.
                // Why:      The kernel may refuse only part of the run.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // failure = error;
                // ```
                let converted: io::Error = error.into();
                failure = Some(converted);
                // What:     `for address in (start..start + length).step_by(page_size_bytes as usize)` visits each
                //           page of the failed run.
                // Why:      Holding the pages that fit is better than holding none.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let address = start; address < start + length; address += pageSize) { ... }
                // ```
                for address in (start..start + length).step_by(page_size_bytes as usize) {
                    // What:     `match unsafe { mm::mlock(address as *mut c_void, page_size_bytes as usize) }`
                    //           tries one page.
                    // Why:      Each page that succeeds is held.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // try { mlock(address, pageSize); locked.push(address); } catch { break; }
                    // ```
                    match unsafe { mm::mlock(address as *mut c_void, page_size_bytes as usize) } {
                        Ok(()) => locked.push(address),
                        Err(page_error) => {
                            let page_converted: io::Error = page_error.into();
                            failure = Some(page_converted);
                            break;
                        }
                    }
                }
            }
        }
    }
    // `(locked, failure)` returns both; no trailing `;` makes it the answer.
    return (locked, failure);
}
