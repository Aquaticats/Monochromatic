//! Holds in memory the server's present file pages in mappings that are not writable,
//! by starting helper programs of this package and telling them which file ranges to lock.
//!
//! Each helper locks up to its own process's lock limit (`RLIMIT_MEMLOCK`),
//! and as many helpers are started as the pages need,
//! up to a stated cap.
//! The scan of present pages,
//! the helper process and the interval arithmetic
//! stand in the files this one uses;
//! this file runs the passes and writes the log lines.
//! Shared memory and memfd mappings are never asked for;
//! the window's picture buffer is one of them.
//! The client's file is left out because the server already holds it.

/// An ordered map.
/// What:
///     `BTreeMap` is Rust's ordered map from a key to a value.
///     Its sibling `HashMap` keeps no order.
/// Why:
///     Held ranges are looked up by file,
/// and ranges are yielded in priority order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Map()`.
/// ```
use std::collections::BTreeMap;
/// An ordered set.
/// What:
///     `BTreeSet` is Rust's ordered set.
/// Why:
///     Files that changed and were reported are remembered once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Set()`.
/// ```
use std::collections::BTreeSet;
/// A list whose first element is taken and put back.
/// What:
///     `VecDeque` is a double-ended queue.
/// Why:
///     Ranges wait to be offered and a partly filled range goes back to its front.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: an array with `shift` and `unshift`.
/// ```
use std::collections::VecDeque;
/// The standard library's input and output failure type.
/// What:
///     `io` carries `Result` and `Error`,
///     and `ErrorKind` names why a call failed.
/// Why:
///     Starting a helper or asking it can fail,
///     and a missing helper program is told apart from another failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
///     Its sibling `PathBuf` owns its text.
/// Why:
///     The keeper receives the server's own path from its caller as a borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;

/// Adding a byte interval to a file's sorted intervals.
/// What:
///     `add_interval` inserts one byte interval into a sorted list of disjoint intervals,
///     merging any it touches or overlaps.
/// Why:
///     The held and left-out ranges of one file stay sorted and disjoint so subtracting them is simple.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addInterval } from './byte_intervals.ts';
/// ```
use crate::byte_intervals::add_interval;
/// The client program's file name beside the server.
/// What:
///     `CLIENT_PROGRAM_NAME` names the client file the server holds with its own keeper.
/// Why:
///     The client's pages are already locked,
/// so helpers must not ask for them again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLIENT_PROGRAM_NAME } from './client_file_kept_in_memory_on_linux.ts';
/// ```
use crate::client_file_kept_in_memory::CLIENT_PROGRAM_NAME;
/// One helper process and its conversation.
/// What:
///     `ask_helper` writes a request to a helper and reads its answers;
///     `spawn_helper` starts one helper beside the server;
///     `lock_limit_bytes` reads this process's lock limit for the helpers.
/// Why:
///     Each helper has its own lock limit and stays alive to hold what it locked;
///     this file decides how many to start and which pages each gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askHelper, lockLimitBytes, spawnHelper } from './file_pages_helper_on_linux.ts';
/// ```
use crate::file_pages_helper::{
    ask_helper,
    lock_limit_bytes,
    spawn_helper,
};
/// The keeper record and its pass outcome.
/// What:
///     `HeldFilePages` is the record of one server's file page keeper;
///     `HeldFilePagesOutcome` says what one pass did.
/// Why:
///     This file implements the keeper's operations,
///     and the record itself stands in its own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { HeldFilePages, HeldFilePagesOutcome } from './held_file_pages_record_on_linux.ts';
/// ```
pub(crate) use crate::held_file_pages_record::{
    HeldFilePages,
    HeldFilePagesOutcome,
};
/// The mappings and page helpers of this package.
/// What:
///     `mapped_pages` reads `/proc/self/maps` and `/proc/self/pagemap` and coalesces pages.
/// Why:
///     Both the private pages and the file pages are found the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mappedPages from './mapped_pages_on_linux.ts';
/// ```
use crate::mapped_pages;
/// The present file pages and their ranges.
/// What:
///     `FilePageRange` is one part of one file to hold;
///     `scan_present_file_ranges` finds the ranges and the files whose paths cannot be read.
/// Why:
///     This file offers the ranges the scan finds to helpers in priority order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FilePageRange, scanPresentFileRanges } from './present_file_pages_on_linux.ts';
/// ```
use crate::present_file_pages::{
    FilePageRange,
    scan_present_file_ranges,
};
/// The helper program's file name.
/// What:
///     A fixed text of the crate the client and the server share.
/// Why:
///     The server finds the helper beside its own program file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FILE_PAGES_HELPER_PROGRAM_NAME } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::FILE_PAGES_HELPER_PROGRAM_NAME;
/// The conversation with a helper.
/// What:
///     `FileRangeToHold` is one requested range;
///     `HoldingOutcome` says whether the helper held it all;
/// Why:
///     The helper reads and writes the same format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileRangeToHold, HoldingOutcome } from '@monochromatic-dev/browser-selector-shared/file-pages-asked-of-a-helper';
/// ```
use browser_selector_shared_by_client_and_server::file_pages_asked_of_a_helper::{
    FileRangeToHold,
    HoldingOutcome,
};
/// A program's own lines.
/// What:
///     `write_line` writes one line to standard error and never ends the program over it.
/// Why:
///     The server says once in its log when helper pages are missing or fewer were held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector-shared/lines';
/// ```
use browser_selector_shared_by_client_and_server::lines_written_to_standard_error::write_line;

/// What:
///     The most helpers the server starts in its life.
///     `usize` is the type list lengths and counts are indexed with (not `u32` or `i64`).
/// Why:
///     After the first window the measured server held 22,260 kB:
///     12,480 kB of its program file,
///     7,140 kB of libraries,
///     492 kB of fonts,
///     344 kB of caches and 1,816 kB of private memory,
///     so its file pages other than the client's 921,600 bytes came to about 20.4 MB in about 160 ranges.
///     At the measured 8 MiB lock limit that is three helpers;
///     this cap of eight helpers (64 MiB) leaves room for another computer's more fonts,
///     which the measurement's eight DejaVu fonts do not show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_COUNT_CAP = 8;
/// ```
const HELPER_COUNT_CAP: usize = 8;

/// What:
///     The server's file page keeper builds,
///     scans the present file pages and offers new ones to helpers.
/// Why:
///     These are the operations the keeper thread performs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HeldFilePages { static new(serverProgram: Path): HeldFilePages; holdNewPages(): HeldFilePagesOutcome; }
/// ```
impl HeldFilePages {
    /// What:
    ///     Makes a keeper for the server whose own program is `this_program`.
    ///     `this_program` is the server's own file,
    ///     beside which the client and the helper programs stand.
    /// Why:
    ///     Each server has one keeper for its life.
    pub(crate) fn new(this_program: &Path) -> Self {
        // What:     `.to_string_lossy().into_owned()` turns the program's path into owned text;
        //           `.with_file_name(CLIENT_PROGRAM_NAME)` replaces the last part with the client's name.
        // Why:      Maps' path text names the server program and the client file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const serverProgram = serverPath.toString(); const clientProgram = join(dirname(serverPath), CLIENT_PROGRAM_NAME);
        // ```
        let server_program_path = this_program.to_string_lossy().into_owned();
        let client_program_path = this_program
            .with_file_name(CLIENT_PROGRAM_NAME)
            .to_string_lossy()
            .into_owned();
        // `this_program.with_file_name(FILE_PAGES_HELPER_PROGRAM_NAME)` is the helper's path beside the server.
        let helper_program = this_program.with_file_name(FILE_PAGES_HELPER_PROGRAM_NAME);
        // `lock_limit_bytes()` reads this process's soft `RLIMIT_MEMLOCK`, which helpers inherit.
        let helper_capacity = lock_limit_bytes();
        // `Self { ... }` builds the record with no helpers and nothing held or reported yet.
        return Self {
            server_pid: std::process::id(),
            server_program_path,
            client_program_path,
            helper_program,
            helpers: Vec::new(),
            held_intervals: BTreeMap::new(),
            left_out_intervals: BTreeMap::new(),
            unholdable: BTreeSet::new(),
            reported_paths: BTreeSet::new(),
            reported_shortfall: false,
            helpers_unavailable: false,
            helper_capacity,
        };
    }

    /// What:
    ///     Scans the server's present non-writable file pages,
    ///     leaves out those helpers already hold or that cannot be held,
    ///     and offers the rest to helpers in priority order.
    ///     Returns how many bytes were newly held and the totals.
    /// Why:
    ///     After every closed window the server looks again and tells a helper only new pages.
    pub(crate) fn hold_new_pages(&mut self) -> io::Result<HeldFilePagesOutcome> {
        // What:     `self.drop_ended_helpers_and_held_pages();` checks each helper with `try_wait` and, when one
        //           ended, forgets what was held and restarts the helpers.
        // Why:      A helper killed by the system releases its locked pages, so the pages it held must be
        //           offered again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.dropEndedHelpersAndHeldPages();
        // ```
        self.drop_ended_helpers_and_held_pages();
        return self.hold_pages_attempt(0);
    }

    /// What:
    ///     Checks each helper with `try_wait` and,
    ///     when one ended,
    ///     drops every helper and forgets every held interval.
    /// Why:
    ///     A helper's locked pages leave memory when it dies;
    ///     restarting all helpers is less code than
    ///     remembering which pages each one held.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dropEndedHelpersAndHeldPages(): void;
    /// ```
    fn drop_ended_helpers_and_held_pages(&mut self) {
        // `let mut ended = false;` records whether any helper has ended.
        let mut ended = false;
        // `for helper in &mut self.helpers` visits each helper, lent to change for `try_wait`.
        for helper in &mut self.helpers {
            // What:     `helper.child.try_wait()` answers `Ok(Some(status))` when the helper ended,
            //           `Ok(None)` while it still runs and `Err(_)` when it cannot be asked.
            // Why:      A helper killed when the system ran out of memory ends without being asked.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const status = tryWait(helper.child); if (status !== undefined || errored) ended = true;
            // ```
            match helper.child.try_wait() {
                Ok(Some(_status)) => ended = true,
                Ok(None) => {}
                Err(_error) => ended = true,
            }
        }
        // `if ended { self.restart_helpers(); }` forgets the held pages and drops the helpers.
        if ended {
            self.restart_helpers();
        }
    }

    /// What:
    ///     Drops every helper and forgets every interval they held.
    /// Why:
    ///     The pages must be offered again to new helpers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function restartHelpers(): void { this.heldIntervals.clear(); this.helpers.length = 0; }
    /// ```
    fn restart_helpers(&mut self) {
        self.held_intervals.clear();
        // `while let Some(helper) = self.helpers.pop()` takes each helper and drops it, which kills and reaps it.
        while let Some(helper) = self.helpers.pop() {
            drop(helper);
        }
    }

    /// What:
    ///     Runs one pass of offering file pages to helpers,
    ///     retrying once from a fresh scan when a helper does not answer.
    ///     `attempt` is 0 for the first try.
    /// Why:
    ///     A helper that died mid-pass must not leave its pages counted as held.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function holdPagesAttempt(attempt: number): HeldFilePagesOutcome;
    /// ```
    fn hold_pages_attempt(
        &mut self,
        attempt: u8,
    ) -> io::Result<HeldFilePagesOutcome> {
        // What:     `let page = mapped_pages::page_size_bytes();` is one page's length.
        // Why:      Only whole pages can be locked, and a helper with less room than a page holds none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = pageSizeBytes();
        // ```
        let page = mapped_pages::page_size_bytes();
        // `if self.helper_capacity < page` reports that the limit allows no page and answers nothing held.
        if self.helper_capacity < page {
            self.report_shortfall(&format!(
                "the lock limit of {} bytes is smaller than one page",
                self.helper_capacity
            ));
            return Ok(HeldFilePagesOutcome {
                newly_held_bytes: 0,
                total_held_bytes: self.total_held_bytes(),
                helper_count: self.helpers.len(),
            });
        }
        // What:     `scan_present_file_ranges(...)` reads the mappings and answers the ranges to offer
        //           together with the files whose paths could not be read; `?` returns a scan failure at once;
        //           `for failure in failures` reports each failed file in the order the scan met it;
        //           `VecDeque::from(ranges)` turns the ranges into the waiting queue.
        // Why:      The loop takes ranges from the front and puts a remainder back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { ranges, failures } = scanPresentFileRanges(this.serverPid, this.serverProgramPath, this.clientProgramPath, this.unholdable, this.heldIntervals, this.leftOutIntervals);
        // for (const failure of failures) this.reportFileFailure(failure.path, failure.reason);
        // const pending = [...ranges];
        // ```
        let (ranges, failures) = scan_present_file_ranges(
            self.server_pid,
            &self.server_program_path,
            &self.client_program_path,
            &self.unholdable,
            &self.held_intervals,
            &self.left_out_intervals,
        )?;
        for failure in failures {
            self.report_file_failure(&failure.path, &failure.reason);
        }
        let mut pending = VecDeque::from(ranges);
        // `let mut newly_held_bytes = 0_u64;` counts what this pass got locked.
        let mut newly_held_bytes = 0_u64;
        // `loop { ... }` repeats until every range is offered or no helper can take more.
        loop {
            // `if pending.is_empty() { break; }` ends when no range is left.
            if pending.is_empty() {
                break;
            }
            // What:     `available_index` holds the index of the first helper with room for a page, or nothing;
            //           `for (index, helper) in self.helpers.iter().enumerate()` visits each helper with its
            //           index; `|helper|` is a closure without parameters and `|(index, helper)|` isn't used here.
            // Why:      An existing helper with room is told before a new one starts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let availableIndex; for (let index = 0; index < this.helpers.length; index++) { if (this.helpers[index].remaining >= page) { availableIndex = index; break; } }
            // ```
            let mut available_index: Option<usize> = None;
            for (index, helper) in self.helpers.iter().enumerate() {
                if helper.remaining >= page {
                    available_index = Some(index);
                    break;
                }
            }
            // What:     `match available_index` picks the helper index or runs the branch that starts one;
            //           `continue` goes back to the loop's top with the new helper.
            // Why:      A helper starts only when pages came that no helper holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let index; if (availableIndex === undefined) { ... start a helper ...; continue; } else index = availableIndex;
            // ```
            let index = match available_index {
                Some(index) => index,
                None => {
                    // `if self.helpers_unavailable` stops when the helper program was missing.
                    if self.helpers_unavailable {
                        self.report_shortfall("the helper program is missing");
                        break;
                    }
                    // `if self.helpers.len() >= HELPER_COUNT_CAP` stops at the stated cap.
                    if self.helpers.len() >= HELPER_COUNT_CAP {
                        self.report_shortfall(&format!(
                            "the cap of {HELPER_COUNT_CAP} helpers holds no more file pages"
                        ));
                        break;
                    }
                    // What:     `match spawn_helper(&self.helper_program, self.helper_capacity)` takes `Ok(helper)`
                    //           and pushes it into the list, or `Err(error)` and reports why no helper could start.
                    // Why:      A missing helper program is said once and the server runs on.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let helper; try { helper = spawnHelper(this.helperProgram, this.helperCapacity); } catch (error) { this.reportShortfall(...); if (error.code === 'ENOENT') this.helpersUnavailable = true; break; }
                    // this.helpers.push(helper); continue;
                    // ```
                    match spawn_helper(&self.helper_program, self.helper_capacity) {
                        Ok(helper) => {
                            self.helpers.push(helper);
                            continue;
                        }
                        Err(error) => {
                            let missing = error.kind() == io::ErrorKind::NotFound;
                            self.report_shortfall(&format!(
                                "the helper program {} could not be started: {error}",
                                self.helper_program.display()
                            ));
                            if missing {
                                self.helpers_unavailable = true;
                            }
                            break;
                        }
                    }
                }
            };
            // What:     `let mut batch = Vec::new();` collects the request ranges for this helper;
            //           `let mut sent = Vec::new();` keeps each range and its names beside its answer;
            //           `let mut room = self.helpers[index].remaining;` is how many bytes fit this helper.
            // Why:      A helper is told only what its own lock limit can take.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const batch = []; const sent = []; let room = this.helpers[index].remaining;
            // ```
            let mut batch: Vec<FileRangeToHold> = Vec::new();
            let mut sent: Vec<FilePageRange> = Vec::new();
            let mut room = self.helpers[index].remaining;
            // `while room >= page` fills the helper while it has room for another page.
            while room >= page {
                // What:     `let Some(mut item) = pending.pop_front() else { break; };` takes the next range or
                //           leaves the fill loop when the queue is empty; `let mut` allows changing it.
                // Why:      Ranges are offered in priority order.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const item = pending.shift(); if (item === undefined) break;
                // ```
                let Some(mut item) = pending.pop_front() else {
                    break;
                };
                // What:     `(room / page).saturating_mul(page)` rounds the helper's room down to whole pages;
                //           `std::cmp::min(item.length, ...)` is the part of this range that fits.
                // Why:      A lock covers whole pages only.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const take = Math.min(item.length, Math.floor(room / page) * page);
                // ```
                let take = std::cmp::min(item.length, (room / page).saturating_mul(page));
                // `if take == 0 { pending.push_front(item); break; }` puts the range back when none fits.
                if take == 0 {
                    pending.push_front(item);
                    break;
                }
                // What:     A copy of the range with `length` set to `take` goes into `sent`; the range itself
                //           goes into `batch` as the protocol's record, its path made bytes with `.as_bytes()`.
                // Why:      The answer lines up with the range that was asked for.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // sent.push({ ...item, length: take });
                // batch.push({ device: item.device, inode: item.inode, offset: item.offset, length: take, path: Buffer.from(item.openPath) });
                // ```
                let mut part = item.clone();
                part.length = take;
                sent.push(part);
                batch.push(FileRangeToHold {
                    device: item.device,
                    inode: item.inode,
                    offset: item.offset,
                    length: take,
                    path: item.open_path.as_bytes().to_vec(),
                });
                // `if take < item.length` puts the rest of the range back at the front for the next helper.
                if take < item.length {
                    item.offset += take;
                    item.length -= take;
                    pending.push_front(item);
                }
                // `room -= take` records the helper's room used by this batch.
                room -= take;
            }
            // `if batch.is_empty() { break; }` stops if nothing was gathered.
            if batch.is_empty() {
                break;
            }
            // What:     `ask_helper(&mut self.helpers[index], &batch)` sends the request and reads the answers;
            //           `match` on its `Result` either takes `Ok(answers)` or on `Err(error)` reports the broken
            //           helper, removes it and goes on with the next.
            // Why:      A helper that died must not stop the pass.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let answers; try { answers = askHelper(this.helpers[index], batch); } catch (error) { this.reportShortfall(...); this.helpers.splice(index, 1); continue; }
            // ```
            let answers = match ask_helper(&mut self.helpers[index], &batch) {
                Ok(answers) => answers,
                Err(error) => {
                    self.report_shortfall(&format!(
                        "the file pages helper program did not answer: {error}"
                    ));
                    if attempt == 0 {
                        self.restart_helpers();
                        return self.hold_pages_attempt(1);
                    }
                    self.restart_helpers();
                    break;
                }
            };
            // `if answers.len() != sent.len()` treats a mismatched answer list as a broken helper.
            if answers.len() != sent.len() {
                self.report_shortfall(
                    "the file pages helper program answered the wrong number of ranges",
                );
                if attempt == 0 {
                    self.restart_helpers();
                    return self.hold_pages_attempt(1);
                }
                self.restart_helpers();
                break;
            }
            // What:     `let mut locked_here = 0_u64;` counts this batch's locked bytes.
            // Why:      The helper's remaining room drops by what it locked.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let lockedHere = 0;
            // ```
            let mut locked_here = 0_u64;
            // What:     `for (item, answer) in sent.iter().zip(answers.iter())` visits each sent range with its
            //           answer; `.iter()` lends each list, `.zip` pairs them in order.
            // Why:      The helper answers in the request's order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < sent.length; i++) { const item = sent[i]; const answer = answers[i]; ... }
            // ```
            for (item, answer) in sent.iter().zip(answers.iter()) {
                // What:     `let held = std::cmp::min(answer.held_bytes, item.length);` is the bytes the helper
                //           holds of this range, never more than asked; `locked_here += held` and
                //           `newly_held_bytes += held` add them to the pass's counts.
                // Why:      The intervals recorded must match what is locked.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const held = Math.min(answer.heldBytes, item.length); lockedHere += held; newlyHeldBytes += held;
                // ```
                let held = std::cmp::min(answer.held_bytes, item.length);
                locked_here += held;
                newly_held_bytes += held;
                // `if held > 0` records the locked interval for the file.
                if held > 0 {
                    // What:     `self.held_intervals.entry((item.device, item.inode)).or_default()` finds the
                    //           file's interval list or makes an empty one; `add_interval` inserts the range.
                    // Why:      The next pass subtracts it so the range is not asked again.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // addInterval(this.heldIntervals.get(key), item.offset, item.offset + held);
                    // ```
                    let intervals = self
                        .held_intervals
                        .entry((item.device, item.inode))
                        .or_default();
                    add_interval(intervals, item.offset, item.offset + held);
                }
                // What:     `match answer.outcome` acts on each of the three outcomes: `HeldAll` needs nothing;
                //           `NotHeldFileChanged` marks the file unholdable and names it once in the log;
                //           `HeldLessLockRefused` reports the shortfall and puts the unheld remainder back.
                // Why:      A replaced library is left out and named; a limit shortfall is retried with another
                //           helper.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // switch (answer.outcome) { case 'held-all': break; case 'not-held-file-changed': ...; case 'held-less-lock-refused': ...; }
                // ```
                match answer.outcome {
                    HoldingOutcome::HeldAll => {}
                    HoldingOutcome::NotHeldFileChanged => {
                        // What:     `self.unholdable.insert((item.device, item.inode))` remembers this file
                        //           cannot be held; `self.report_file_failure(&item.log_path, &answer.reason)`
                        //           names it in the log once; `&` lends both texts.
                        // Why:      A file replaced on disk never matches its old inode again.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // this.unholdable.add(key); this.reportFileFailure(item.logPath, answer.reason);
                        // ```
                        self.unholdable.insert((item.device, item.inode));
                        self.report_file_failure(&item.log_path, &answer.reason);
                    }
                    HoldingOutcome::HeldLessLockRefused => {
                        // What:     `if held == 0` runs when the helper locked none of the range it was asked for.
                        // Why:      A range a helper with room could not hold at all is left out and named once,
                        //           not asked again to a new helper for good.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (held === 0) { addInterval(this.leftOutIntervals.get(key), item.offset, item.offset + item.length); this.reportFileFailure(item.logPath, answer.reason); }
                        // ```
                        if held == 0 {
                            let intervals = self
                                .left_out_intervals
                                .entry((item.device, item.inode))
                                .or_default();
                            add_interval(intervals, item.offset, item.offset + item.length);
                            self.report_file_failure(&item.log_path, &answer.reason);
                        } else {
                            self.report_shortfall(&answer.reason);
                            // `if held < item.length` puts the unheld suffix at the front of the queue.
                            if held < item.length {
                                // `item.clone()` copies the range's names and numbers; `..item.clone()` fills the
                                // rest of the struct from that copy.
                                let mut rest = item.clone();
                                rest.offset += held;
                                rest.length -= held;
                                pending.push_front(rest);
                            }
                        }
                    }
                }
            }
            // `if locked_here > 0` lowers the helper's remaining room by what it locked.
            if locked_here > 0 {
                self.helpers[index].remaining =
                    self.helpers[index].remaining.saturating_sub(locked_here);
            }
        }
        // `HeldFilePagesOutcome { ... }` returns what this pass did.
        return Ok(HeldFilePagesOutcome {
            newly_held_bytes,
            total_held_bytes: self.total_held_bytes(),
            helper_count: self.helpers.len(),
        });
    }

    /// What:
    ///     The bytes all helpers hold now,
    ///     summed over every file's intervals.
    /// Why:
    ///     The pass summary line states what the helpers hold.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// totalHeldBytes(): number { let total = 0; for (const intervals of this.heldIntervals.values()) for (const [start, end] of intervals) total += end - start; return total; }
    /// ```
    fn total_held_bytes(&self) -> u64 {
        // `let mut total = 0_u64;` is the sum.
        let mut total = 0_u64;
        // `for intervals in self.held_intervals.values()` visits each file's list.
        for intervals in self.held_intervals.values() {
            // `for &(start, end) in intervals` visits each interval by value.
            for &(start, end) in intervals {
                total += end - start;
            }
        }
        return total;
    }

    /// What:
    ///     Writes one shortfall line the first time something keeps file pages from being held.
    ///     `reason` is the words to write,
    ///     lent to read.
    /// Why:
    ///     The brief asks for one line in the log when the system refuses or allows less.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportShortfall(reason: string): void { if (this.reportedShortfall) return; this.reportedShortfall = true; writeLine(`picker server: the file pages are not all kept in memory: ${reason}`); }
    /// ```
    fn report_shortfall(
        &mut self,
        reason: &str,
    ) {
        // `if self.reported_shortfall { return; }` leaves after the one line.
        if self.reported_shortfall {
            return;
        }
        // `self.reported_shortfall = true;` records that the line was written.
        self.reported_shortfall = true;
        // `write_line(&format!(...))` writes the line once; `format!` builds the text.
        write_line(&format!(
            "picker server: the file pages are not all kept in memory: {reason}"
        ));
    }

    /// What:
    ///     Names a file's left-out pages in the log,
    ///     the first time only.
    ///     `path` is the file's name and `reason` the helper's words about it.
    /// Why:
    ///     A library replaced on disk since the server mapped it is left out and named in the log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reportFileFailure(path: string, reason: string): void { if (!this.reportedPaths.add(path)) return; writeLine(`picker server: the pages of ${path} are left out: ${reason}`); }
    /// ```
    fn report_file_failure(
        &mut self,
        path: &str,
        reason: &str,
    ) {
        // What:     `self.reported_paths.insert(path.to_owned())` remembers the path and answers whether it is
        //           new; `if !... { return; }` leaves when the path was already named.
        // Why:      Each file is named once, not once per window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.reportedPaths.add(path)) return;
        // ```
        if !self.reported_paths.insert(path.to_owned()) {
            return;
        }
        // `write_line(&format!(...))` writes the line with the file's name and the helper's reason.
        write_line(&format!(
            "picker server: the pages of {path} are left out: {reason}"
        ));
    }
}
