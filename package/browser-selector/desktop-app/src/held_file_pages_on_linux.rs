//! Holds in memory the server's present file pages in mappings that are not writable,
//! by starting helper programs of this package and telling them which file ranges to lock.
//!
//! Each helper locks up to its own process's lock limit (`RLIMIT_MEMLOCK`),
//! and as many helpers are started as the pages need,
//! up to a stated cap.
//! The ranges are offered in order:
//! the server's own program file first,
//! then fonts and caches,
//! then other files,
//! and libraries last.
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
/// An open file.
/// What:
///     `File` is a file this value owns and closes when it goes out of use.
/// Why:
///     `/proc/self/pagemap` stays open while the pages of many mappings are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;
/// The standard library's input and output,
/// and its buffered reader.
/// What:
///     `io` carries `Read`,
/// `Write`,
/// `Result` and `Error`;
///     `BufReader` reads a helper's answers in blocks;
///     `BufWriter` would buffer writes,
/// which is not used here.
/// Why:
///     The conversation over the helper's pipes can fail,
///     and an answer arrives in small pieces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io::{
    self,
    BufReader,
    Write,
};
/// The device and inode of a file on Unix.
/// What:
///     `MetadataExt` adds `dev` and `ino` to file metadata.
/// Why:
///     The server compares the file at a mapping's path with the device and inode the kernel listed for the
///     mapping before it asks a helper for its pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::os::unix::fs::MetadataExt;
/// Starting another program with control over its files.
/// What:
///     `CommandExt` adds `pre_exec`,
///     which runs a closure in the child before it execs the helper.
/// Why:
///     The helper must inherit no other file of the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `spawn` options close other descriptors.
/// ```
use std::os::unix::process::CommandExt;
/// A borrowed path and an owned path.
/// What:
///     `Path` is a path someone else owns;
///     `PathBuf` owns its text.
/// Why:
///     The helper's program stands beside the server's own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// A started program and its streams.
/// What:
///     `Child` is the handle of a started helper;
///     `ChildStdin` and `ChildStdout` are the pipes of its conversation;
///     `Command` describes a program before starting it;
///     `Stdio` names where its streams go.
/// Why:
///     The server writes requests and reads answers over the helper's pipes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    ChildStdin,
    ChildStdout,
    Command,
    Stdio,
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
///     `FileRangeAnswer` and `HoldingOutcome` are its answer;
///     `write_request`,
/// `read_answers` are the two directions;
///     `self` names the module itself so the call sites read as a conversation.
/// Why:
///     The helper reads and writes the same format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as conversation from '@monochromatic-dev/browser-selector-shared/file-pages-asked-of-a-helper';
/// ```
use browser_selector_shared_by_client_and_server::file_pages_asked_of_a_helper::{
    self as conversation,
    FileRangeAnswer,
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
///     One part of one file that the server asks helpers to hold.
///     `device` and `inode` name the file the server mapped;
///     `offset` and `length` are bytes in it;
///     `open_path` is where a helper opens the file;
///     `log_path` is the file's name as the log shows it;
///     `priority` puts the server's program file before fonts and caches,
///     other files next and libraries last.
/// Why:
///     One range carries both the name to open and the name to log,
///     because the server's own file is opened through `/proc/<pid>/exe`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilePageRange = { device: number; inode: number; offset: number; length: number; openPath: string; logPath: string; priority: number };
/// ```
#[derive(Clone, Debug)]
struct FilePageRange {
    /// The device number of the file.
    device: u64,
    /// The inode number of the file.
    inode: u64,
    /// The first byte of the range in the file.
    offset: u64,
    /// The range's byte length.
    length: u64,
    /// The path a helper opens.
    open_path: String,
    /// The path the log names.
    log_path: String,
    /// Lower numbers are offered before higher numbers.
    priority: u8,
}

/// What:
///     One started helper program and its pipes.
///     `child` keeps the started program and reaps it on drop;
///     `stdin` and `stdout` carry the conversation;
///     `remaining` is how many bytes this helper can still lock.
/// Why:
///     Each helper has its own lock limit and stays alive to hold what it locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Helper = { child: ChildProcess; stdin: ChildStdin; stdout: BufReader<ChildStdout>; remaining: number };
/// ```
struct Helper {
    /// The started helper program.
    child: Child,
    /// The pipe the helper reads requests from.
    stdin: ChildStdin,
    /// The pipe the helper writes answers to.
    stdout: BufReader<ChildStdout>,
    /// How many bytes this helper may still lock.
    remaining: u64,
}

/// What:
///     Ends a helper that is dropped,
///     killing and reaping it if it still runs.
/// Why:
///     A helper whose pipe broke must leave no process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { this.child.kill(); this.child.wait(); }
/// ```
impl Drop for Helper {
    /// What:
    ///     Kills the helper and waits for it;
    ///     both calls fail only when it already ended.
    /// Why:
    ///     The server keeps no abandoned child.
    fn drop(&mut self) {
        // `let _ = self.child.kill();` ends the helper; `let _ = self.child.wait();` reaps it.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What:
///     What one pass of the file page keeper did:
///     how many bytes this pass newly got held,
///     how many bytes helpers hold in all,
///     and how many helpers are running.
/// Why:
///     The pass summary line in the log states the helpers' answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldFilePagesOutcome = { newlyHeldBytes: number; totalHeldBytes: number; helperCount: number };
/// ```
pub(crate) struct HeldFilePagesOutcome {
    /// The bytes this pass got newly held.
    pub(crate) newly_held_bytes: u64,
    /// The bytes all helpers hold now.
    pub(crate) total_held_bytes: u64,
    /// The number of running helpers.
    pub(crate) helper_count: usize,
}

/// What:
///     The server's file page keeper:
///     the paths it finds files by,
///     its running helpers,
///     the ranges helpers already hold,
///     the ranges left out because a helper with room could not hold them,
///     the files that cannot be held,
///     and the lines it already wrote.
/// Why:
///     One record lives for the server's whole life and follows each closed window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HeldFilePages { serverPid: number; serverProgram: string; clientProgram: string; helperProgram: string; helpers: Helper[]; held: Map<string, [number, number][]>; leftOut: Map<string, [number, number][]>; unholdable: Set<string>; reportedPaths: Set<string>; reportedShortfall: boolean; helperUnavailable: boolean; helperCapacity: number; }
/// ```
pub(crate) struct HeldFilePages {
    /// The server's process number,
    /// which names `/proc/<pid>/exe` for the server's own program file.
    server_pid: u32,
    /// The server program's path as `/proc/self/maps` writes it.
    server_program_path: String,
    /// The client program's path beside it.
    client_program_path: String,
    /// The helper program's path beside the server.
    helper_program: PathBuf,
    /// The running helpers.
    helpers: Vec<Helper>,
    /// The file offsets helpers hold,
    /// by the file's device and inode,
    /// as sorted non-overlapping intervals.
    held_intervals: BTreeMap<(u64, u64), Vec<(u64, u64)>>,
    /// File offsets a helper with room could not hold at all,
    /// by the file's device and inode,
    /// as sorted non-overlapping intervals.
    left_out_intervals: BTreeMap<(u64, u64), Vec<(u64, u64)>>,
    /// Files whose pages cannot be held because the path now names another file.
    unholdable: BTreeSet<(u64, u64)>,
    /// Paths already named in a log line about left-out pages.
    reported_paths: BTreeSet<String>,
    /// Whether the one shortfall line was written.
    reported_shortfall: bool,
    /// Whether the helper program was missing and no more starts are tried.
    helpers_unavailable: bool,
    /// How many bytes one helper can lock,
    /// read with `getrlimit`.
    helper_capacity: u64,
}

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
    fn hold_pages_attempt(&mut self, attempt: u8) -> io::Result<HeldFilePagesOutcome> {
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
        // What:     `VecDeque::from(self.scan_present_file_ranges()?)` turns the list of ranges to offer into
        //           the waiting queue; `?` returns a scan failure at once.
        // Why:      The loop takes ranges from the front and puts a remainder back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pending = this.scanPresentFileRanges();
        // ```
        let mut pending = VecDeque::from(self.scan_present_file_ranges()?);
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
                    // What:     `match self.spawn_helper()` takes `Ok(helper)` and pushes it into the list, or
                    //           `Err(error)` and reports why no helper could start.
                    // Why:      A missing helper program is said once and the server runs on.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let helper; try { helper = this.spawnHelper(); } catch (error) { this.reportShortfall(...); if (error.code === 'ENOENT') this.helpersUnavailable = true; break; }
                    // this.helpers.push(helper); continue;
                    // ```
                    match self.spawn_helper() {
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
                self.report_shortfall("the file pages helper program answered the wrong number of ranges");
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
                self.helpers[index].remaining = self.helpers[index].remaining.saturating_sub(locked_here);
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
    ///     Finds the present file pages the server should hold and subtracts what helpers already hold
    ///     and what cannot be held.
    ///     The ranges come in priority order.
    /// Why:
    ///     This is what each closed window changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scanPresentFileRanges(): FilePageRange[];
    /// ```
    fn scan_present_file_ranges(&mut self) -> io::Result<Vec<FilePageRange>> {
        // Reads the mappings, opens the pagemap and reads the page size.
        let mappings = mapped_pages::read_mappings()?;
        let pagemap = File::open("/proc/self/pagemap")?;
        let page = mapped_pages::page_size_bytes();
        // What:     `BTreeMap::new()` groups runs by file, open path, log path and priority.
        // Why:      Pages of one file in several mappings merge into long ranges.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const grouped = new Map();
        // ```
        let mut grouped: BTreeMap<(u64, u64, String, String, u8), Vec<(u64, u64)>> = BTreeMap::new();
        // `for mapping in &mappings` visits each mapping.
        for mapping in &mappings {
            // `if !mapping.path.starts_with('/') { continue; }` keeps only file mappings.
            if !mapping.path.starts_with('/') {
                continue;
            }
            // What:     `if mapping.permissions.contains('w') { continue; }` skips writable mappings, whose
            //           private written pages the server locks itself; the path checks skip memfd, device,
            //           proc and sys mappings.
            // Why:      Shared memory and memfd carry the same pagemap mark as file pages and must never be
            //           locked by helpers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (mapping.permissions.includes('w')) continue;
            // if (mapping.path.startsWith('/memfd:') || mapping.path.startsWith('/dev/') || mapping.path.startsWith('/proc/') || mapping.path.startsWith('/sys/')) continue;
            // ```
            if mapping.permissions.contains('w') {
                continue;
            }
            if mapping.path.starts_with("/memfd:")
                || mapping.path.starts_with("/dev/")
                || mapping.path.starts_with("/proc/")
                || mapping.path.starts_with("/sys/")
            {
                continue;
            }
            // What:     `mapping.path.strip_suffix(" (deleted)").unwrap_or(&mapping.path)` gives the path without
            //           the kernel's suffix for an unlinked mapped file.
            // Why:      A replaced library's mapping shows that suffix,
            //           and the helper must open the path to see the mismatch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stripped = mapping.path.endsWith(' (deleted)') ? mapping.path.slice(0, -' (deleted)'.length) : mapping.path;
            // ```
            let stripped = mapping
                .path
                .strip_suffix(" (deleted)")
                .unwrap_or(&mapping.path);
            // `if stripped == self.client_program_path { continue; }` skips the client file the server holds.
            if stripped == self.client_program_path {
                continue;
            }
            // What:     `let (open_path, priority) = if stripped == self.server_program_path { ... } else { ... };`
            //           opens the server's own program file through `/proc/<pid>/exe` and puts it first;
            //           every other file opens by its stripped path and gets its kind's priority.
            // Why:      The server's program file is always reachable through `/proc/<pid>/exe`,
            //           even after a newer build replaced it on disk.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let openPath; let priority;
            // if (stripped === this.serverProgramPath) { openPath = `/proc/${this.serverPid}/exe`; priority = 0; }
            // else { openPath = stripped; priority = filePagePriority(stripped); }
            // ```
            let (open_path, priority) = if stripped == self.server_program_path {
                (format!("/proc/{}/exe", self.server_pid), 0_u8)
            } else {
                (stripped.to_owned(), file_page_priority(stripped))
            };
            // What:     `std::fs::metadata(&open_path)` reads the file's metadata through the path a helper opens;
            //           `match` on the `Result` takes `Ok(metadata)` or `Err(error)`.
            // Why:      On overlayfs the device `/proc/self/maps` lists is the mapped file's own filesystem's,
            //           while `stat` of the same path reports the overlay's device; the inode is the same.
            //           Sending the device `stat` reports makes the helper's comparison match that file, while a
            //           replaced file still differs by its inode.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let metadata; try { metadata = statSync(openPath); } catch (error) { ... }
            // ```
            let metadata = match std::fs::metadata(&open_path) {
                Ok(metadata) => metadata,
                Err(error) => {
                    self.report_file_failure(
                        stripped,
                        &format!("the file at the path could not be read: {error}"),
                    );
                    continue;
                }
            };
            // What:     `if metadata.ino() != mapping.inode` runs when the path now names another file than the
            //           one the server mapped; `metadata.ino()` is the file's inode.
            // Why:      A library replaced on disk since the server mapped it must be left out and named in the
            //           log.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (metadata.ino !== mapping.inode) { this.reportFileFailure(stripped, `...`); continue; }
            // ```
            if metadata.ino() != mapping.inode {
                self.report_file_failure(
                    stripped,
                    &format!(
                        "the file at the path is not the one the server mapped (inode {}, not inode {})",
                        metadata.ino(),
                        mapping.inode
                    ),
                );
                continue;
            }
            // What:     `let (stat_device, stat_inode) = (metadata.dev(), metadata.ino());` are the identity the
            //           request carries to the helper.
            // Why:      Both the server's scan and the helper's open see the same `stat` device.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const statDevice = metadata.dev; const statInode = metadata.ino;
            // ```
            let (stat_device, stat_inode) = (metadata.dev(), metadata.ino());
            // `mapped_pages::present_pages(mapping.start, mapping.end, &pagemap, true)?` returns the present
            // file pages' addresses.
            let pages = mapped_pages::present_pages(mapping.start, mapping.end, &pagemap, true)?;
            // `if pages.is_empty() { continue; }` skips a mapping with no present file pages.
            if pages.is_empty() {
                continue;
            }
            // What:     `let mut run_start: Option<u64> = None;` and `let mut run_end: Option<u64> = None;`
            //           hold the file offsets of the run being built.
            // Why:      Present pages become contiguous byte ranges in the file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let runStart: number | undefined; let runEnd: number | undefined;
            // ```
            let mut run_start: Option<u64> = None;
            let mut run_end: Option<u64> = None;
            // `for address in pages` visits each present page's address in order.
            for address in pages {
                // What:     `mapping.offset + (address - mapping.start)` is the page's byte offset in its file.
                // Why:      Helpers map ranges by file offset, not by the server's address.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const fileOffset = mapping.offset + (address - mapping.start);
                // ```
                let file_offset = mapping.offset + (address - mapping.start);
                // What:     `match run_end` continues the run when the page follows it, and otherwise saves the
                //           old run and starts a new one.
                // Why:      A gap between present pages ends one range.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (runEnd !== undefined && fileOffset === runEnd) runEnd = fileOffset + page; else { if (runStart !== undefined) grouped.get(key).push([runStart, runEnd]); runStart = fileOffset; runEnd = fileOffset + page; }
                // ```
                match run_end {
                    Some(end) if file_offset == end => {
                        run_end = Some(file_offset + page);
                    }
                    _ => {
                        // `if let (Some(start), Some(end)) = (run_start.take(), run_end.take())` saves the old run;
                        // `.take()` empties each slot and hands over its value.
                        if let (Some(start), Some(end)) = (run_start.take(), run_end.take()) {
                            // What:     `.entry((...)).or_default().push((start, end))` appends the run to its file's
                            //           list, making the list if needed.
                            // Why:      The same file's runs are merged later.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const key = `${mapping.device}:${mapping.inode}:${openPath}:${stripped}:${priority}`;
                            // grouped.get(key).push([start, end]);
                            // ```
                            grouped
                                .entry((
                                    stat_device,
                                    stat_inode,
                                    open_path.clone(),
                                    stripped.to_owned(),
                                    priority,
                                ))
                                .or_default()
                                .push((start, end));
                        }
                        run_start = Some(file_offset);
                        run_end = Some(file_offset + page);
                    }
                }
            }
            // What:     `if let (Some(start), Some(end)) = (run_start.take(), run_end.take())` saves the last run of
            //           this mapping.
            // Why:      The loop does not close it.
            if let (Some(start), Some(end)) = (run_start.take(), run_end.take()) {
                grouped
                    .entry((
                        stat_device,
                        stat_inode,
                        open_path.clone(),
                        stripped.to_owned(),
                        priority,
                    ))
                    .or_default()
                    .push((start, end));
            }
        }
        // `let mut ranges: Vec<FilePageRange> = Vec::new();` holds the ranges to offer.
        let mut ranges: Vec<FilePageRange> = Vec::new();
        // What:     `for ((device, inode, open_path, log_path, priority), mut intervals) in grouped` visits each
        //           file's runs by value; `mut intervals` allows sorting them in place.
        // Why:      Runs of one file are merged and the file's held parts subtracted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [[device, inode, openPath, logPath, priority], intervals] of grouped) { ... }
        // ```
        for ((device, inode, open_path, log_path, priority), mut intervals) in grouped {
            // `if self.unholdable.contains(&(device, inode)) { continue; }` skips a file already known not to match.
            if self.unholdable.contains(&(device, inode)) {
                continue;
            }
            // `intervals.sort_unstable()` sorts the runs by their start offset.
            intervals.sort_unstable();
            // `let mut merged: Vec<(u64, u64)> = Vec::new();` holds the merged runs.
            let mut merged: Vec<(u64, u64)> = Vec::new();
            // `for (start, end) in intervals` visits each run.
            for (start, end) in intervals {
                // What:     `match merged.last_mut()` takes the last merged run to change; a run that starts at or
                //           before its end joins it, and any other run is pushed as a new one.
                // Why:      Two mappings can cover the same or adjacent file pages.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const last = merged[merged.length - 1]; if (last && start <= last[1]) last[1] = Math.max(last[1], end); else merged.push([start, end]);
                // ```
                match merged.last_mut() {
                    Some((_last_start, last_end)) if start <= *last_end => {
                        if end > *last_end {
                            *last_end = end;
                        }
                    }
                    _ => {
                        merged.push((start, end));
                    }
                }
            }
            // `let held_intervals = self.held_intervals.get(&(device, inode));` gets the file's held intervals
            // or nothing; `let left_out_intervals = self.left_out_intervals.get(&(device, inode));` gets the
            // ranges already refused by a helper with room.
            let held_intervals = self.held_intervals.get(&(device, inode));
            let left_out_intervals = self.left_out_intervals.get(&(device, inode));
            // `for (start, end) in merged` visits each merged run.
            for (start, end) in merged {
                // `let not_held = match held_intervals { Some(intervals) => subtract_intervals(intervals, start, end), None => vec![(start, end)] };`
                // gives the parts of this run helpers do not hold yet.
                let not_held = match held_intervals {
                    Some(file_intervals) => subtract_intervals(file_intervals, start, end),
                    None => vec![(start, end)],
                };
                // `for (part_start, part_end) in not_held` visits each unheld part.
                for (part_start, part_end) in not_held {
                    // What:     `let still_wanted = match left_out_intervals { ... }` subtracts the ranges left out
                    //           from this unheld part.
                    // Why:      A range a helper with room could not hold is not asked for again in later passes.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const stillWanted = leftOutIntervals ? subtractIntervals(leftOutIntervals, partStart, partEnd) : [[partStart, partEnd]];
                    // ```
                    let still_wanted = match left_out_intervals {
                        Some(file_intervals) => subtract_intervals(file_intervals, part_start, part_end),
                        None => vec![(part_start, part_end)],
                    };
                    // `for (wanted_start, wanted_end) in still_wanted` visits each part not left out.
                    for (wanted_start, wanted_end) in still_wanted {
                        // What:     `ranges.push(FilePageRange { ... })` adds the part with its file's numbers and
                        //           names; `open_path.clone()` and `log_path.clone()` copy the two names for it.
                        // Why:      The helper is told this part and the log still knows the file's name.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // ranges.push({ device, inode, offset: wantedStart, length: wantedEnd - wantedStart, openPath, logPath, priority });
                        // ```
                        ranges.push(FilePageRange {
                            device,
                            inode,
                            offset: wanted_start,
                            length: wanted_end - wanted_start,
                            open_path: open_path.clone(),
                            log_path: log_path.clone(),
                            priority,
                        });
                    }
                }
            }
        }
        // What:     `ranges.sort_by_key(|range| (range.priority, range.open_path.clone(), range.device, range.inode,
        //           range.offset))` orders the ranges: program file first, fonts and caches next, other files,
        //           libraries last; within one kind by file and offset.
        // Why:      The lock limit is spent in that order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ranges.sort((a, b) => a.priority - b.priority || a.openPath.localeCompare(b.openPath) || a.device - b.device || a.inode - b.inode || a.offset - b.offset);
        // ```
        ranges.sort_by_key(|range| {
            return (
                range.priority,
                range.open_path.clone(),
                range.device,
                range.inode,
                range.offset,
            );
        });
        // `Ok(ranges)` is the tail expression; it carries the ordered ranges to the caller.
        return Ok(ranges);
    }

    /// What:
    ///     Starts one helper program beside the server,
    ///     with its standard input and output as pipes and its standard error discarded,
    ///     and with every other file closed before it execs.
    /// Why:
    ///     The helper inherits no other file:
    ///     not the listening socket,
    ///     not the Wayland connection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spawnHelper(): Helper;
    /// ```
    fn spawn_helper(&self) -> io::Result<Helper> {
        // What:     `Command::new(&self.helper_program)` describes the helper program; `&` lends the path.
        //           `.stdin(Stdio::piped())` and `.stdout(Stdio::piped())` make its two pipes;
        //           `.stderr(Stdio::null())` discards its error output; `.env_clear()` gives it no environment.
        // Why:      The server talks to the helper over the two pipes only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = spawn(this.helperProgram, [], { stdio: ['pipe', 'pipe', 'ignore'], env: {} });
        // ```
        let mut command = Command::new(&self.helper_program);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .env_clear();
        // What:     `unsafe { command.pre_exec(|| { ... }) }` sets a closure that runs in the child after `fork`
        //           and before `exec`; it is unsafe because only a few operations are safe at that moment.
        //           Inside it, `libc::syscall(libc::SYS_close_range, 3_u32, u32::MAX, 0_u32)` closes every
        //           descriptor above standard error in one call; when that call fails, a loop closes descriptors
        //           3 to 1024 one by one.
        // Why:      The child inherits the server's descriptors across `fork`, and without this it would keep the
        //           listening socket and the Wayland connection open. `CLOSE_RANGE_CLOEXEC` marks them to be closed
        //           by the exec, which leaves the pipe open through which `std::process::Command` learns that
        //           exec failed; closing that pipe would hide a missing helper program.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // There is no Node equivalent that runs before exec; `spawn` with `detached` closes nothing by itself.
        // ```
        unsafe {
            command.pre_exec(|| {
                let marked = libc::syscall(
                    libc::SYS_close_range,
                    3_u32,
                    u32::MAX,
                    libc::CLOSE_RANGE_CLOEXEC,
                );
                if marked != 0 {
                    for descriptor in 3..=1024 {
                        let _ = libc::fcntl(descriptor, libc::F_SETFD, libc::FD_CLOEXEC);
                    }
                }
                return Ok(());
            });
        }
        // What:     `command.spawn()?` starts the helper; `child.stdin.take()` and `child.stdout.take()` take
        //           its two pipe ends out of the handle; `.ok_or_else(|| ...)` turns a missing pipe into a
        //           failure; `?` returns a failure at once.
        // Why:      The server keeps both pipe ends for the conversation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = spawn(command); const stdin = child.stdin; const stdout = child.stdout;
        // ```
        let mut child = command.spawn()?;
        let stdin = child.stdin.take().ok_or_else(|| {
            return io::Error::other("the helper program has no pipe for requests");
        })?;
        let stdout = child.stdout.take().ok_or_else(|| {
            return io::Error::other("the helper program has no pipe for answers");
        })?;
        // `Ok(Helper { ... })` is the tail expression; `remaining` starts at the helper's lock limit.
        return Ok(Helper {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            remaining: self.helper_capacity,
        });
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

/// What:
///     Writes one request to a helper and reads its answers.
///     `helper` is lent to change,
///     and `ranges` are lent to read.
/// Why:
///     The conversation has one request and its answers in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askHelper(helper: Helper, ranges: FileRangeToHold[]): FileRangeAnswer[];
/// ```
fn ask_helper(
    helper: &mut Helper,
    ranges: &[FileRangeToHold],
) -> io::Result<Vec<FileRangeAnswer>> {
    // What:     `conversation::write_request(&mut helper.stdin, ranges)?` writes the request; `&mut` lends the
    //           pipe to write; `?` returns a failure at once. `helper.stdin.flush()?` sends it.
    // Why:      The helper sleeps in a read and answers only after a whole request arrives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeRequest(helper.stdin, ranges); helper.stdin.flush();
    // ```
    conversation::write_request(&mut helper.stdin, ranges)?;
    helper.stdin.flush()?;
    // What:     `conversation::read_answers(&mut helper.stdout)` reads one answer for each range; `&mut` lends
    //           the pipe to read.
    // Why:      The answers say what was held and why less was held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return readAnswers(helper.stdout);
    // ```
    return conversation::read_answers(&mut helper.stdout);
}

/// What:
///     Adds a byte interval to sorted non-overlapping intervals,
///     merging any it touches or overlaps.
///     `intervals` is lent to change;
///     `start` and `end` are the new interval's ends.
/// Why:
///     The held ranges of one file stay sorted and disjoint so subtracting them is simple.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addInterval(intervals: [number, number][], start: number, end: number): void;
/// ```
fn add_interval(
    intervals: &mut Vec<(u64, u64)>,
    start: u64,
    end: u64,
) {
    // What:     `let mut merged_start = start; let mut merged_end = end;` are the interval being inserted;
    //           `let mut kept: Vec<(u64, u64)> = Vec::new();` holds intervals that do not touch it.
    // Why:      An interval may bridge several existing ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let mergedStart = start; let mergedEnd = end; const kept = [];
    // ```
    let mut merged_start = start;
    let mut merged_end = end;
    let mut kept: Vec<(u64, u64)> = Vec::new();
    // `for &(held_start, held_end) in intervals.iter()` visits the existing intervals.
    for &(held_start, held_end) in intervals.iter() {
        // What:     `if held_end < merged_start || held_start > merged_end` keeps an interval that is wholly
        //           before or after the new one; otherwise it touches, so the new one is widened to cover both.
        // Why:      Touching intervals merge into one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (heldEnd < mergedStart || heldStart > mergedEnd) kept.push([heldStart, heldEnd]);
        // else { mergedStart = Math.min(mergedStart, heldStart); mergedEnd = Math.max(mergedEnd, heldEnd); }
        // ```
        if held_end < merged_start || held_start > merged_end {
            kept.push((held_start, held_end));
        } else {
            merged_start = std::cmp::min(merged_start, held_start);
            merged_end = std::cmp::max(merged_end, held_end);
        }
    }
    // What:     `kept.push((merged_start, merged_end)); kept.sort_unstable();` adds the merged interval and sorts
    //           the list; `*intervals = kept;` replaces the old list.
    // Why:      Later subtractions expect sorted intervals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // kept.push([mergedStart, mergedEnd]); kept.sort((a, b) => a[0] - b[0]); intervals.splice(0, intervals.length, ...kept);
    // ```
    kept.push((merged_start, merged_end));
    kept.sort_unstable();
    *intervals = kept;
}

/// What:
///     Answers the parts of `start..end` that `held` does not cover.
///     `held` is a sorted list of intervals and `start` and `end` are the queried interval's ends.
///     Answers pairs of an unheld part's start and end.
/// Why:
///     Only file pages no helper holds yet are asked for again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subtractIntervals(held: [number, number][], start: number, end: number): [number, number][];
/// ```
fn subtract_intervals(
    held: &[(u64, u64)],
    start: u64,
    end: u64,
) -> Vec<(u64, u64)> {
    // What:     `let mut parts = Vec::new();` holds the unheld parts; `let mut cursor = start;` is where the
    //           next part would begin.
    // Why:      The held intervals are walked in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = []; let cursor = start;
    // ```
    let mut parts = Vec::new();
    let mut cursor = start;
    // `for &(held_start, held_end) in held` visits each held interval.
    for &(held_start, held_end) in held {
        // `if held_end <= cursor { continue; }` skips an interval that ends before the cursor.
        if held_end <= cursor {
            continue;
        }
        // `if held_start >= end { break; }` stops at an interval past the queried one.
        if held_start >= end {
            break;
        }
        // What:     `if held_start > cursor` records the gap before the held interval, ending at the interval's
        //           start or the queried end, whichever is earlier; then the cursor moves past the held interval
        //           or to the queried end.
        // Why:      What lies between held intervals is what helpers do not hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (heldStart > cursor) parts.push([cursor, Math.min(heldStart, end)]);
        // cursor = Math.max(cursor, Math.min(heldEnd, end));
        // ```
        if held_start > cursor {
            parts.push((cursor, std::cmp::min(held_start, end)));
        }
        cursor = std::cmp::max(cursor, std::cmp::min(held_end, end));
        // `if cursor >= end { break; }` stops when the queried interval is covered.
        if cursor >= end {
            break;
        }
    }
    // `if cursor < end` records the last gap.
    if cursor < end {
        parts.push((cursor, end));
    }
    return parts;
}

/// What:
///     Gives the priority number of a file's pages by its path:
///     zero for the program file (handled by its caller),
///     one for fonts,
///     two for caches,
///     three for other files,
///     and four for libraries.
/// Why:
///     The lock limit is spent on the server's program file first,
///     then fonts and caches,
///     and libraries last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filePagePriority(path: string): number { if (isFontPath(path)) return 1; if (isCachePath(path)) return 2; if (isLibraryPath(path)) return 4; return 3; }
/// ```
fn file_page_priority(path: &str) -> u8 {
    // `if is_font_path(path) { return 1; }` puts fonts before caches and other files.
    if is_font_path(path) {
        return 1;
    }
    // `if is_cache_path(path) { return 2; }` puts caches next.
    if is_cache_path(path) {
        return 2;
    }
    // `if is_library_path(path) { return 4; }` puts libraries last.
    if is_library_path(path) {
        return 4;
    }
    // Three is every other file.
    return 3;
}

/// What:
///     Whether `path` looks like a font file,
///     as the measurement page's script classified them.
/// Why:
///     Fonts come before libraries when the lock limit is short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFontPath(path: string): boolean;
/// ```
fn is_font_path(path: &str) -> bool {
    // `path.to_lowercase()` copies the path in lower case for the extension check; the rest are substring tests.
    let lower = path.to_lowercase();
    return path.contains("/share/fonts/")
        || path.starts_with("/usr/share/fonts")
        || path.starts_with("/usr/local/share/fonts")
        || path.contains("/.local/share/fonts/")
        || lower.ends_with(".ttf")
        || lower.ends_with(".otf")
        || lower.ends_with(".ttc")
        || lower.ends_with(".pfb")
        || lower.ends_with(".pcf")
        || lower.ends_with(".pcf.gz");
}

/// What:
///     Whether `path` looks like a font cache file,
///     as the measurement page's script classified them.
/// Why:
///     Caches come before libraries when the lock limit is short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isCachePath(path: string): boolean;
/// ```
fn is_cache_path(path: &str) -> bool {
    // `path.contains` and `path.starts_with` are substring and prefix tests.
    return path.contains("/cache/")
        || path.contains("/.cache/")
        || path.contains("fontconfig");
}

/// What:
///     Whether `path` looks like a library file,
///     as the measurement page's script classified them.
/// Why:
///     Libraries are offered last when the lock limit is short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLibraryPath(path: string): boolean;
/// ```
fn is_library_path(path: &str) -> bool {
    // What:     `path.rsplit('/').next().unwrap_or(path)` takes the file's name, or the whole path if it has no
    //           slash; `&` lends the borrowed name.
    // Why:      A library's name ends in `.so` or begins with `lib` and has `.so` in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = path.slice(path.lastIndexOf('/') + 1);
    // ```
    let base = path.rsplit('/').next().unwrap_or(path);
    return path.starts_with("/lib/")
        || path.starts_with("/lib64/")
        || path.starts_with("/usr/lib/")
        || base.contains(".so");
}

/// What:
///     Reads this process's soft `RLIMIT_MEMLOCK` with `getrlimit`,
///     answering `u64::MAX` when it is unlimited.
/// Why:
///     Each helper inherits this limit,
///     and the server starts as many helpers as the pages need at this size each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockLimitBytes(): number;
/// ```
fn lock_limit_bytes() -> u64 {
    // `libc::rlimit { rlim_cur: 0, rlim_max: 0 }` is the record `getrlimit` fills.
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // What:     `unsafe { libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut limit) }` asks for the lock limit; it is
    //           unsafe because it is a C call and `&mut limit` lends the record to fill.
    // Why:      The helper's capacity is this process's limit, which the helper inherits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = getrlimit(RLIMIT_MEMLOCK, limit);
    // ```
    let answered = unsafe { libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut limit) };
    // A failed call counts as no allowance; the infinite value counts as unlimited.
    if answered != 0 {
        return 0;
    }
    if limit.rlim_cur == libc::RLIM_INFINITY {
        return u64::MAX;
    }
    // `limit.rlim_cur as u64` views the soft limit as a 64-bit unsigned number.
    return limit.rlim_cur as u64;
}
