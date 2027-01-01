//! A test-only program for the tests in this folder.
//! Started with `--private-pages-on-main-thread`,
//! it runs the server's private-page locking on its main thread,
//! fills the lock limit and uses one mebibyte more stack.
//! Started with `--reused-address-scenario`,
//! it locks a mapping,
//! unmaps it,
//! maps another page at the same address and locks again.
//! Started with `--held-pages-scenario <folder> <mode>`,
//! it runs the file-page keeper against a stand-in helper in that folder.
//! Started with `--keeper-log-scenario <folder>`,
//! it runs the keeper several times and counts the summary lines of each pass.
//! Started with no arguments as a file named `monochromatic-browser-selector-file-pages-holder`,
//! it is a stand-in helper that speaks the helper's pipe protocol.
//! The stand-in answers are written here,
//! not produced by the real helper program.

#![allow(
    dead_code,
    reason = "this test program includes the server's whole memory modules and uses part of each"
)]

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Adding and subtracting byte intervals.
/// What:
///     `byte_intervals` holds the arithmetic on byte ranges the keeper uses.
/// Why:
///     The held-pages module calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as byteIntervals from '../../src/byte_intervals.ts';
/// ```
#[path = "../../src/byte_intervals.rs"]
mod byte_intervals;
/// The client program's file name.
/// What:
///     `client_file_kept_in_memory` holds the constant the held-pages module imports.
/// Why:
///     The held-pages module is written as part of the server program and looks for its sibling module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as clientFile from '../../src/client_file_kept_in_memory_on_linux.ts';
/// ```
#[path = "../../src/client_file_kept_in_memory_on_linux.rs"]
mod client_file_kept_in_memory;
/// Which files are offered to helpers first.
/// What:
///     `file_page_priority` gives a file's pages their offering order.
/// Why:
///     The present-pages scan calls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as filePagePriority from '../../src/file_page_priority_on_linux.ts';
/// ```
#[path = "../../src/file_page_priority_on_linux.rs"]
mod file_page_priority;
/// One helper program and its conversation.
/// What:
///     `file_pages_helper` starts and asks a helper and reads the lock limit.
/// Why:
///     The held-pages module uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as filePagesHelper from '../../src/file_pages_helper_on_linux.ts';
/// ```
#[path = "../../src/file_pages_helper_on_linux.rs"]
mod file_pages_helper;
/// Holding the server's file pages through helper programs.
/// What:
///     `held_file_pages` holds `HeldFilePages`,
/// the code the stand-in helper tests.
/// Why:
///     This program starts it against the stand-in helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as heldFilePages from '../../src/held_file_pages_on_linux.ts';
/// ```
#[path = "../../src/held_file_pages_on_linux.rs"]
mod held_file_pages;
/// The keeper's record and its pass outcome.
/// What:
///     `held_file_pages_record` holds the keeper record's fields.
/// Why:
///     The held-pages module uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as heldFilePagesRecord from '../../src/held_file_pages_record_on_linux.ts';
/// ```
#[path = "../../src/held_file_pages_record_on_linux.rs"]
mod held_file_pages_record;
/// Reading this process's mappings and present pages.
/// What:
///     `mapped_pages` reads `/proc/self/maps` and `/proc/self/pagemap`.
/// Why:
///     The private pages module needs the same page discovery as the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mappedPages from '../../src/mapped_pages_on_linux.ts';
/// ```
#[path = "../../src/mapped_pages_on_linux.rs"]
mod mapped_pages;
/// Finding the server's present file pages.
/// What:
///     `present_file_pages` scans the present file pages and their failures.
/// Why:
///     The held-pages module uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as presentFilePages from '../../src/present_file_pages_on_linux.ts';
/// ```
#[path = "../../src/present_file_pages_on_linux.rs"]
mod present_file_pages;
/// The keeper that runs after each window closes.
/// What:
///     `server_pages_kept_in_memory` holds `Keeper` and the summary line's words.
/// Why:
///     This program counts the lines its passes write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as keptPages from '../../src/server_pages_kept_in_memory_on_linux.rs';
/// ```
#[path = "../../src/server_pages_kept_in_memory_on_linux.rs"]
mod server_pages_kept_in_memory;
/// Locking the server's own private pages.
/// What:
///     `server_private_pages` holds `PrivatePages`,
/// the code this test exercises.
/// Why:
///     The server itself only declares these modules in its own program file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as serverPrivatePages from '../../src/server_private_pages_on_linux.ts';
/// ```
#[path = "../../src/server_private_pages_on_linux.rs"]
mod server_private_pages;

/// The file-page keeper.
/// What:
///     `HeldFilePages` scans present file pages and asks helpers to hold them.
/// Why:
///     The held-pages scenario runs it against the stand-in helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HeldFilePages } from '../../src/held_file_pages_on_linux.ts';
/// ```
use crate::held_file_pages::HeldFilePages;
/// The keeper and its summary words.
/// What:
///     `Keeper` runs a pass and writes its summary line;
///     `KEEPING_THE_PAGES` is the text the tests count.
/// Why:
///     The keeper-log scenario counts those lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Keeper, KEEPING_THE_PAGES } from '../../src/server_pages_kept_in_memory_on_linux.ts';
/// ```
use crate::server_pages_kept_in_memory::{
    KEEPING_THE_PAGES,
    Keeper,
};
/// The private-page keeper.
/// What:
///     `PrivatePages` locks this process's present private pages.
/// Why:
///     The main-thread probe and the reused-address scenario run that locking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PrivatePages } from '../../src/server_private_pages_on_linux.ts';
/// ```
use crate::server_private_pages::PrivatePages;
/// The request and answer conversation of the helper protocol.
/// What:
///     `read_request` reads the server's request,
///     `write_answers` sends the stand-in's answers,
///     `FileRangeAnswer` and `HoldingOutcome` build one answer.
/// Why:
///     The stand-in helper speaks the same protocol the real helper speaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRequest, writeAnswers } from '@monochromatic-dev/browser-selector-shared/file-pages-asked-of-a-helper';
/// ```
use browser_selector_shared_by_client_and_server::file_pages_asked_of_a_helper::{
    FileRangeAnswer,
    HoldingOutcome,
    read_request,
    write_answers,
};
/// The server's line writer.
/// What:
///     `write_line` writes one line to standard error without ending the program if it fails.
/// Why:
///     The stand-in helper reports a broken pipe through the same writer the server uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector-shared/lines';
/// ```
use browser_selector_shared_by_client_and_server::lines_written_to_standard_error::write_line;
/// The page size of this processor.
/// What:
///     `page_size` answers one page's byte length.
/// Why:
///     The mappings and stack probe are measured in whole pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `os.constants` has no page size.
/// ```
use rustix::param::page_size;
/// An open file.
/// What:
///     `File` owns an open file and closes it on drop.
/// Why:
///     The keeper log scenario writes the log to a file and reads it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;
/// Opening a file with chosen options.
/// What:
///     `OpenOptions` describes how to create or open a file.
/// Why:
///     The keeper log is truncated before the scenario starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::OpenOptions;
/// The standard library's input and output and its failure type.
/// What:
///     `io` carries `stdin`,
/// `stdout`,
/// `stderr` and `Error`;
///     `Write` gives `write_all` and `flush`.
/// Why:
///     The stand-in helper reads and writes pipes,
///     and the marker between passes is written to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `process.stdin`, `process.stdout`, `process.stderr`.
/// ```
use std::io::{
    self,
    Write,
};
/// The file descriptor of an open file.
/// What:
///     `AsRawFd` gives the kernel's number for an open file.
/// Why:
///     The keeper log scenario points standard error at the log file with `dup2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::os::fd::AsRawFd;
/// Reading at a byte position without moving a file's cursor.
/// What:
///     `FileExt::read_exact_at` fills a buffer from a file at a byte position.
/// Why:
///     The keeper log scenario reads only the bytes each pass added,
/// into a fixed buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSync } from 'node:fs';
/// ```
use std::os::unix::fs::FileExt;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The scenarios receive their folder as a path argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A process exit code.
/// What:
///     `ExitCode` is 0 for success and 1 for failure.
/// Why:
///     The tests read whether a probe or stand-in helper succeeded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `process.exitCode`.
/// ```
use std::process::ExitCode;

/// What:
///     One mebibyte in bytes.
/// Why:
///     The main-thread probe uses one mebibyte more stack than it did while locking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_MEBIBYTE = 1048576;
/// ```
const ONE_MEBIBYTE: usize = 1_048_576;

/// What:
///     One stack frame's byte array in the main-thread probe.
/// Why:
///     Whole frames of one page each make the probe touch every page it grows into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STACK_FRAME_BYTES = 4096;
/// ```
const STACK_FRAME_BYTES: usize = 4096;

/// What:
///     How much stack the main-thread probe uses between its two locking passes.
/// Why:
///     More than the initial stack mapping,
///     so growth expands the lower mapping split off by the first pass downward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STACK_GROWTH_BETWEEN_PASSES_BYTES = 524288;
/// ```
const STACK_GROWTH_BETWEEN_PASSES_BYTES: usize = 512 * 1024;

/// What:
///     A lock limit large enough for this small probe's private pages.
/// Why:
///     The probe needs the pass to reach the stack before it lowers the limit to what is locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LARGE_LOCK_LIMIT_BYTES = 67108864;
/// ```
const LARGE_LOCK_LIMIT_BYTES: u64 = 64 * 1024 * 1024;

/// What:
///     The uid of the conventional unprivileged account.
/// Why:
///     Root's capability bypasses `RLIMIT_MEMLOCK`,
///     so the probe leaves root before locking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNPRIVILEGED_UID = 65534;
/// ```
const UNPRIVILEGED_UID: libc::uid_t = 65534;

/// What:
///     A low address that no program mapping of a PIE build uses.
/// Why:
///     The reused-address mapping sorts first,
///     so a tight lock limit reaches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOW_UNUSED_MAPPING_ADDRESS = 0x10000000;
/// ```
const LOW_UNUSED_MAPPING_ADDRESS: u64 = 0x1000_0000;

/// What:
///     How many mapped files the held-pages scenario makes.
/// Why:
///     More than one range shows whether a helper refusing one range leaves the others held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAPPED_RANGE_FILES = 3;
/// ```
const MAPPED_RANGE_FILES: usize = 3;

/// What:
///     How many keeper passes the log scenario runs.
/// Why:
///     The keeper's own allocations may add a page after the first pass,
///     so several passes show a later quiet one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEEPER_PASSES = 8;
/// ```
const KEEPER_PASSES: usize = 8;

/// What:
///     The lock limit the keeper-log scenario gives itself before its first pass.
/// Why:
///     It is smaller than the probe's private pages,
///     so the first pass fills it and later passes hold nothing new.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEEPER_LOG_LOCK_LIMIT_BYTES = 65536;
/// ```
const KEEPER_LOG_LOCK_LIMIT_BYTES: u64 = 64 * 1024;

/// What:
///     The kernel's capability version 3 header value.
/// Why:
///     `capset` needs the header and two 32-bit data words for 64 capabilities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINUX_CAPABILITY_VERSION_3 = 0x20080522;
/// ```
const LINUX_CAPABILITY_VERSION_3: u32 = 0x2008_0522;

/// What:
///     The fixed stack buffer one keeper pass's log lines are read into.
/// Why:
///     A growing heap allocation after a pass would add private pages the next pass locks,
///     and the test needs a quiet pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOG_READ_BUFFER_BYTES = 8192;
/// ```
const LOG_READ_BUFFER_BYTES: usize = 8192;

/// What:
///     The operating system starts this function.
///     `-> ExitCode` is the status the program ends with.
/// Why:
///     The scenarios run as separate processes so a segmentation fault or a hang stays inside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): 0 | 1;
/// ```
fn main() -> ExitCode {
    // What:     `std::env::args().skip(1).collect()` skips the program name and collects the arguments.
    // Why:      The first argument chooses the scenario and the next ones name its folder and mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    // What:     `match` on the first argument's text takes the chosen scenario or the stand-in helper when none.
    // Why:      One program serves the tests' probe modes and the copied stand-in helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result;
    // switch (args[0]) { case undefined: result = runStandInHelper(); break; ... }
    // ```
    let result: Result<(), String> = match arguments.first().map(String::as_str) {
        None => run_stand_in_helper(),
        Some("--private-pages-on-main-thread") => run_private_pages_on_main_thread(),
        Some("--reused-address-scenario") => run_reused_address_scenario(),
        Some("--held-pages-scenario") => {
            // What:     `arguments.get(1)` and `arguments.get(2)` take the folder and mode, or fail.
            // Why:      The held-pages scenario needs both arguments.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const folder = args[1]; const mode = args[2]; if (!folder || !mode) return fail('...');
            // ```
            let Some(folder) = arguments.get(1) else {
                return fail("--held-pages-scenario needs a folder");
            };
            let Some(mode) = arguments.get(2) else {
                return fail("--held-pages-scenario needs a mode");
            };
            run_held_pages_scenario(Path::new(folder), mode)
        }
        Some("--keeper-log-scenario") => {
            // `let Some(folder) = arguments.get(1)` takes the log scenario's folder or fails.
            let Some(folder) = arguments.get(1) else {
                return fail("--keeper-log-scenario needs a folder");
            };
            run_keeper_log_scenario(Path::new(folder))
        }
        Some(other) => {
            // What:     `format!` builds the refusal text naming the unknown argument.
            // Why:      A mistyped test argument must fail and say what was wrong.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return fail(`unknown argument ${other}`);
            // ```
            return fail(&format!("unknown argument {other}"));
        }
    };
    // What:     `match result` turns success into status 0 and a failure into one printed line and status 1.
    // Why:      The tests read the status and keep the reason on failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result instanceof Error) { console.error(result.message); return 1; } return 0;
    // ```
    return match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            write_line(&format!("server memory probe: {message}"));
            ExitCode::FAILURE
        }
    };
}

/// What:
///     Writes one failure line mentioning the stand-in helper's role and answers failure.
///     `message` is the text to write.
/// Why:
///     Bad test arguments fail the process and leave a readable line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fail(message: string): 1 { console.error(message); return 1; }
/// ```
fn fail(message: &str) -> ExitCode {
    write_line(&format!("server memory probe: {message}"));
    return ExitCode::FAILURE;
}

/// What:
///     The stand-in helper's pipe loop.
///     It reads requests,
///     answers each range as the mode file beside this program says,
///     and ends when the pipe closes.
/// Why:
///     The tests control the helper's answers without the real helper's locking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runStandInHelper(): void;
/// ```
fn run_stand_in_helper() -> Result<(), String> {
    // What:     `std::env::current_exe()` names this copied program; `.parent()` gives its folder.
    // Why:      The test writes the mode file beside the copied program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exe = fs.realpathSync('/proc/self/exe'); const folder = path.dirname(exe);
    // ```
    let executable = std::env::current_exe()
        .map_err(|error| return format!("the program's path could not be read: {error}"))?;
    let Some(folder) = executable.parent() else {
        return Err(String::from("the program's path has no folder"));
    };
    // What:     `std::fs::read_to_string(folder.join(...))` reads the chosen mode, and `.trim().to_owned()` copies it.
    // Why:      The parent test chooses refusal or acceptance without passing arguments or environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = fs.readFileSync(path.join(folder, 'stand-in-helper-mode'), 'utf8').trim();
    // ```
    let mode = std::fs::read_to_string(folder.join("stand-in-helper-mode"))
        .map_err(|error| {
            return format!("the stand-in helper's mode file could not be read: {error}");
        })?
        .trim()
        .to_owned();
    // What:     `io::stdin().lock()` claims standard input for reading; `io::stdout().lock()` claims standard output.
    // Why:      The server writes requests on standard input and reads answers on standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = process.stdin; const writer = process.stdout;
    // ```
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    // What:     `Option<(u64, u64, u64, u64)>` remembers the one range a refuse-one helper refuses.
    // Why:      The same range is refused on every request, while other ranges are accepted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let refusedKey: [number, number, number, number] | undefined = undefined;
    // ```
    let mut refused_key: Option<(u64, u64, u64, u64)> = None;
    // What:     `loop { ... }` repeats until `read_request` reports a closed pipe.
    // Why:      One stand-in helper answers every pass the keeper makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { ... }
    // ```
    loop {
        // What:     `read_request(&mut reader)` reads one request, `Ok(None)` for the pipe's end, or a failure.
        //           `&mut` lends the reader to change.
        // Why:      The server's request ends when the pipe's writing end closes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const request = readRequest(reader); if (request === undefined) return;
        // ```
        let request = match read_request(&mut reader) {
            Ok(Some(ranges)) => ranges,
            Ok(None) => return Ok(()),
            Err(error) => {
                return Err(format!(
                    "the stand-in helper could not read a request: {error}"
                ));
            }
        };
        // What:     `Vec::with_capacity(request.len())` reserves one answer for each requested range.
        // Why:      The server expects answers in the request's order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answers: FileRangeAnswer[] = [];
        // ```
        let mut answers: Vec<FileRangeAnswer> = Vec::with_capacity(request.len());
        // `for range in request` visits each range by value.
        for range in request {
            // What:     The tuple of device, inode, offset and length names one range across requests.
            // Why:      A refuse-one helper refuses the same range when the server asks it again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const key = [range.device, range.inode, range.offset, range.length];
            // ```
            let range_key = (range.device, range.inode, range.offset, range.length);
            // What:     `match mode.as_str()` chooses whether to refuse this range.
            // Why:      The tests need one helper refusing every range and one refusing a single range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let refuse; switch (mode) { case 'accept-all': refuse = false; break; case 'refuse-all': refuse = true; break; case 'refuse-one': refuse = refusedKey === undefined ? (refusedKey = key, true) : refusedKey.every((v, i) => v === key[i]); break; }
            // ```
            let refuse = match mode.as_str() {
                "accept-all" => false,
                "refuse-all" => true,
                "refuse-one" => match refused_key {
                    Some(key) => key == range_key,
                    None => {
                        refused_key = Some(range_key);
                        true
                    }
                },
                other => return Err(format!("the stand-in helper's mode {other:?} is unknown")),
            };
            // What:     `if refuse` builds a refusal answer; the other branch builds an acceptance answer.
            // Why:      The server sees the stand-in's answer exactly as it sees a real helper's answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // answers.push(refuse ? { heldBytes: 0, outcome: 'held-less-lock-refused', reason: 'the stand-in helper refuses this range' } : { heldBytes: range.length, outcome: 'held-all', reason: '' });
            // ```
            if refuse {
                answers.push(FileRangeAnswer {
                    held_bytes: 0,
                    outcome: HoldingOutcome::HeldLessLockRefused,
                    reason: String::from("the stand-in helper refuses this range"),
                });
            } else {
                answers.push(FileRangeAnswer {
                    held_bytes: range.length,
                    outcome: HoldingOutcome::HeldAll,
                    reason: String::new(),
                });
            }
        }
        // What:     `write_answers(&mut writer, &answers)?` writes one answer for each range and `flush()?` sends it.
        // Why:      The server waits for the answers before it continues.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeAnswers(writer, answers); writer.flush();
        // ```
        write_answers(&mut writer, &answers).map_err(|error| {
            return format!("the stand-in helper could not write answers: {error}");
        })?;
        writer.flush().map_err(|error| {
            return format!("the stand-in helper could not flush answers: {error}");
        })?;
    }
}

/// What:
///     Runs the private-page locking on the main thread,
///     lowers the lock limit to what it locked,
///     and uses one mebibyte more stack.
/// Why:
///     A locked stack cannot grow past a full lock limit;
///     leaving its lowest page unlocked lets it grow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runPrivatePagesOnMainThread(): void;
/// ```
fn run_private_pages_on_main_thread() -> Result<(), String> {
    // What:     `libc::geteuid()` asks for the effective user number; root's `CAP_IPC_LOCK` bypasses `RLIMIT_MEMLOCK`.
    // Why:      The probe drops root so the kernel enforces the lowered lock limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.geteuid() === 0) process.setuid(65534);
    // ```
    let effective_uid = unsafe { libc::geteuid() };
    if effective_uid == 0 {
        // What:     `unsafe { libc::setuid(UNPRIVILEGED_UID) }` changes the process to the unprivileged user;
        //           a nonzero answer is the system's failure.
        // Why:      Without capabilities, the lock limit stops the lock pass and the stack growth.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = setuid(65534); if (answer !== 0) throw new Error('setuid failed');
        // ```
        let answered = unsafe { libc::setuid(UNPRIVILEGED_UID) };
        if answered != 0 {
            let error = io::Error::last_os_error();
            return Err(format!("the probe could not leave root: {error}"));
        }
        // What:     `unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 1, 0, 0, 0) }` makes this process dumpable again
        //           after changing its user; a failure is returned.
        // Why:      Linux hands `/proc/self` to root while a process is not dumpable, hiding its pagemap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (prctl(PR_SET_DUMPABLE, 1, 0, 0, 0) !== 0) throw new Error('prctl failed');
        // ```
        let dumpable = unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 1, 0, 0, 0) };
        if dumpable != 0 {
            let error = io::Error::last_os_error();
            return Err(format!("the probe could not mark itself dumpable: {error}"));
        }
    }
    // What:     `let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };` is the record `getrlimit` fills.
    // Why:      The probe needs the hard limit before it chooses the pass's soft limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limit = { soft: 0, hard: 0 }; getrlimit(RLIMIT_MEMLOCK, limit);
    // ```
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // What:     `unsafe { libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut limit) }` asks the kernel for the lock limit.
    // Why:      A failure leaves no usable limit, and the hard limit bounds the soft limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = getrlimit(RLIMIT_MEMLOCK, limit); if (answer !== 0) throw new Error('getrlimit failed');
    // ```
    let answered = unsafe { libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut limit) };
    if answered != 0 {
        let error = io::Error::last_os_error();
        return Err(format!("the probe could not read its lock limit: {error}"));
    }
    // What:     The initial soft limit is `LARGE_LOCK_LIMIT_BYTES`, capped by a finite hard limit.
    // Why:      The pass must reach the stack before the probe fills the limit to what the pass locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const initial = limit.hard === Infinity ? LARGE_LOCK_LIMIT_BYTES : Math.min(limit.hard, LARGE_LOCK_LIMIT_BYTES);
    // ```
    let initial_limit = if limit.rlim_max == libc::RLIM_INFINITY {
        LARGE_LOCK_LIMIT_BYTES
    } else {
        std::cmp::min(limit.rlim_max as u64, LARGE_LOCK_LIMIT_BYTES)
    };
    set_soft_lock_limit(initial_limit, limit.rlim_max)?;
    // What:     `touch_lowest_stack_page()?` makes the `[stack]` mapping's lowest page present before the pass.
    // Why:      The probe needs the unfixed pass to lock that page, so stack growth must go through the kernel's limit check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // touchLowestStackPage();
    // ```
    touch_lowest_stack_page()?;
    // `let mut pages = PrivatePages::new();` builds the private-page keeper for this process.
    let mut pages = PrivatePages::new();
    // What:     `pages.lock_present_private_pages()` runs the first pass;
    //           `map_err` turns a `/proc` failure into the probe's failure text.
    // Why:      The first pass locks the main thread's stack above its lowest page and splits its mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstOutcome = pages.lockPresentPrivatePages();
    // ```
    let first_outcome = pages
        .lock_present_private_pages()
        .map_err(|error| return format!("the first private-pages pass could not lock: {error}"))?;
    // What:     `if let Some(reason) = first_outcome.shortfall` fails if the chosen initial limit could not lock them all.
    // Why:      A pass that stopped before the stack would make the probe prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (firstOutcome.shortfall !== undefined) throw new Error(`the initial lock limit was too small: ${firstOutcome.shortfall}`);
    // ```
    if let Some(reason) = first_outcome.shortfall {
        return Err(format!("the probe's lock limit was too small: {reason}"));
    }
    // What:     `use_stack_frames(STACK_GROWTH_BETWEEN_PASSES_BYTES / STACK_FRAME_BYTES)` uses some stack between the passes.
    // Why:      The stack grows into the split lower mapping before the second pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useStackFrames(STACK_GROWTH_BETWEEN_PASSES_BYTES / STACK_FRAME_BYTES);
    // ```
    let _growth_checksum = use_stack_frames(STACK_GROWTH_BETWEEN_PASSES_BYTES / STACK_FRAME_BYTES);
    // What:     `pages.lock_present_private_pages()` runs the second pass after that stack growth.
    // Why:      A pass that locks only a mapping named `[stack]` would now lock the unnamed lower mapping's lowest page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondOutcome = pages.lockPresentPrivatePages();
    // ```
    let second_outcome = pages
        .lock_present_private_pages()
        .map_err(|error| return format!("the second private-pages pass could not lock: {error}"))?;
    // `if let Some(reason) = second_outcome.shortfall` fails if the second pass could not lock them all.
    if let Some(reason) = second_outcome.shortfall {
        return Err(format!(
            "the probe's lock limit was too small for the second pass: {reason}"
        ));
    }
    // What:     `read_locked_bytes()?` is the bytes this process locks now, from `VmLck` in `/proc/self/status`.
    // Why:      Lowering the soft limit to exactly this fills the limit at what the two passes locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const locked = readLockedBytes();
    // ```
    let locked_bytes = read_locked_bytes()?;
    set_soft_lock_limit(locked_bytes, limit.rlim_max)?;
    // What:     `use_stack_frames(ONE_MEBIBYTE / STACK_FRAME_BYTES)` runs the recursion that touches one mebibyte more stack.
    // Why:      Without the fix the stack is locked and the kernel refuses to grow it, ending the process with SIGSEGV.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useStackFrames(ONE_MEBIBYTE / STACK_FRAME_BYTES);
    // ```
    let _checksum = use_stack_frames(ONE_MEBIBYTE / STACK_FRAME_BYTES);
    return Ok(());
}

/// What:
///     Touches the lowest page of this process's `[stack]` mapping while keeping its byte.
/// Why:
///     The mapping's lowest page must be present so the unfixed pass locks it and the kernel refuses stack growth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function touchLowestStackPage(): void;
/// ```
fn touch_lowest_stack_page() -> Result<(), String> {
    // What:     `std::fs::read_to_string("/proc/self/maps")` reads this process's mappings.
    // Why:      Its `[stack]` line names the stack mapping's lowest address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maps = fs.readFileSync('/proc/self/maps', 'utf8');
    // ```
    let maps = std::fs::read_to_string("/proc/self/maps")
        .map_err(|error| return format!("the probe could not read its mappings: {error}"))?;
    // `for line in maps.lines()` visits each mapping's line.
    for line in maps.lines() {
        // What:     `if !line.ends_with("[stack]") { continue; }` keeps only the stack mapping's line.
        // Why:      The probe must touch that mapping's lowest page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!line.endsWith('[stack]')) continue;
        // ```
        if !line.ends_with("[stack]") {
            continue;
        }
        // What:     `line.split_whitespace().next()` takes the address range field.
        // Why:      Its first part is the mapping's lowest address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const range = line.split(/\s+/)[0];
        // ```
        let Some(range) = line.split_whitespace().next() else {
            return Err(String::from(
                "the stack mapping's line has no address range",
            ));
        };
        // `range.split_once('-')` cuts the range at its hyphen into start and end text.
        let Some((start_text, _end_text)) = range.split_once('-') else {
            return Err(format!("the stack mapping's range {range:?} has no hyphen"));
        };
        // What:     `u64::from_str_radix(start_text, 16)` reads the lowest address as hexadecimal.
        // Why:      `/proc/self/maps` writes addresses in hexadecimal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = parseInt(startText, 16);
        // ```
        let start = u64::from_str_radix(start_text, 16).map_err(|error| {
            return format!("the stack mapping's start {start_text:?} is not hexadecimal: {error}");
        })?;
        // What:     `let pointer = start as *mut u8;` views the lowest address as a byte pointer;
        //           reading and writing it back with volatile operations makes the page present without changing it.
        // Why:      The stack's lowest page must be present for the pass to lock it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pointer = start;
        // ```
        let pointer = start as *mut u8;
        // `unsafe { let old = std::ptr::read_volatile(pointer); std::ptr::write_volatile(pointer, old); }` touches the page.
        unsafe {
            let old = std::ptr::read_volatile(pointer);
            std::ptr::write_volatile(pointer, old);
        }
        return Ok(());
    }
    return Err(String::from("the maps file has no [stack] mapping"));
}

/// What:
///     One half of the 64-bit capability set `capset` reads.
///     `effective` enables capabilities,
///     `permitted` allows raising them into effective,
///     and `inheritable` passes them to a new program.
/// Why:
///     Clearing all three drops `CAP_IPC_LOCK` so the kernel enforces the lock limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CapabilityData = { effective: number; permitted: number; inheritable: number };
/// ```
#[repr(C)]
struct CapabilityData {
    /// The capabilities active now.
    effective: u32,
    /// The capabilities this process may make effective.
    permitted: u32,
    /// The capabilities a started program inherits.
    inheritable: u32,
}

/// What:
///     The header `capset` reads before its capability data words.
///     `version` names the data layout and `pid` names the process,
///     zero for this one.
/// Why:
///     The kernel reads this record before the two data words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CapabilityHeader = { version: number; pid: number };
/// ```
#[repr(C)]
struct CapabilityHeader {
    /// The kernel's capability layout version.
    version: u32,
    /// The target process,
    /// zero for this one.
    pid: i32,
}

/// What:
///     Drops every capability of this process and sets the soft `RLIMIT_MEMLOCK` to `KEEPER_LOG_LOCK_LIMIT_BYTES`.
/// Why:
///     Without `CAP_IPC_LOCK` the small limit holds,
///     and the first keeper pass fills it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enforceASmallLockLimit(): void;
/// ```
fn enforce_a_small_lock_limit() -> Result<(), String> {
    // What:     `CapabilityHeader { version: LINUX_CAPABILITY_VERSION_3, pid: 0 }` names the layout and this process.
    // Why:      `capset` reads the header before the data words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = { version: LINUX_CAPABILITY_VERSION_3, pid: 0 };
    // ```
    let header = CapabilityHeader {
        version: LINUX_CAPABILITY_VERSION_3,
        pid: 0,
    };
    // What:     `[CapabilityData { ... }, CapabilityData { ... }]` is two all-zero data words for 64 capabilities.
    // Why:      All-zero words drop `CAP_IPC_LOCK` and every other capability.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const data = [{ effective: 0, permitted: 0, inheritable: 0 }, { effective: 0, permitted: 0, inheritable: 0 }];
    // ```
    let data = [
        CapabilityData {
            effective: 0,
            permitted: 0,
            inheritable: 0,
        },
        CapabilityData {
            effective: 0,
            permitted: 0,
            inheritable: 0,
        },
    ];
    // What:     `unsafe { libc::syscall(libc::SYS_capset, &header, data.as_ptr()) }` asks the kernel to set the capability sets.
    // Why:      A nonzero answer is the kernel's refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = syscall(SYS_capset, header, data);
    // ```
    let answered = unsafe { libc::syscall(libc::SYS_capset, &header, data.as_ptr()) };
    if answered != 0 {
        let error = io::Error::last_os_error();
        return Err(format!(
            "the probe could not drop its capabilities: {error}"
        ));
    }
    // What:     `let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };` is the record `getrlimit` fills.
    // Why:      The hard limit bounds the soft limit this scenario sets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limit = { soft: 0, hard: 0 }; getrlimit(RLIMIT_MEMLOCK, limit);
    // ```
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    let read = unsafe { libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut limit) };
    if read != 0 {
        let error = io::Error::last_os_error();
        return Err(format!("the probe could not read its lock limit: {error}"));
    }
    // `let hard_bytes = if limit.rlim_max == libc::RLIM_INFINITY { u64::MAX } else { limit.rlim_max as u64 };` views the hard limit.
    let hard_bytes = if limit.rlim_max == libc::RLIM_INFINITY {
        u64::MAX
    } else {
        limit.rlim_max as u64
    };
    // `std::cmp::min(KEEPER_LOG_LOCK_LIMIT_BYTES, hard_bytes)` is the soft limit, never above the hard limit.
    let soft_bytes = std::cmp::min(KEEPER_LOG_LOCK_LIMIT_BYTES, hard_bytes);
    return set_soft_lock_limit(soft_bytes, limit.rlim_max);
}

/// What:
///     Sets this process's soft `RLIMIT_MEMLOCK` to `soft_bytes`,
///     keeping `hard`.
///     `soft_bytes` and `hard` are the new limit's two numbers.
/// Why:
///     The probe runs its pass under a large limit and then fills the limit at what was locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setSoftLockLimit(softBytes: number, hard: number): void;
/// ```
fn set_soft_lock_limit(
    soft_bytes: u64,
    hard: libc::rlim_t,
) -> Result<(), String> {
    // What:     `libc::rlimit { rlim_cur: soft_bytes as libc::rlim_t, rlim_max: hard }` is the new limit record.
    // Why:      `setrlimit` replaces the soft and hard limits from this record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limit = { soft: softBytes, hard };
    // ```
    let limit = libc::rlimit {
        rlim_cur: soft_bytes as libc::rlim_t,
        rlim_max: hard,
    };
    // What:     `unsafe { libc::setrlimit(libc::RLIMIT_MEMLOCK, &limit) }` applies the record; a nonzero answer is a failure.
    // Why:      The kernel must enforce the exact limit the probe asks for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = setrlimit(RLIMIT_MEMLOCK, limit); if (answer !== 0) throw new Error('setrlimit failed');
    // ```
    let answered = unsafe { libc::setrlimit(libc::RLIMIT_MEMLOCK, &limit) };
    if answered != 0 {
        let error = io::Error::last_os_error();
        return Err(format!(
            "the probe could not set its lock limit to {soft_bytes} bytes: {error}"
        ));
    }
    return Ok(());
}

/// What:
///     Reads `VmLck` from `/proc/self/status`,
///     in bytes.
/// Why:
///     The kernel's own count is the amount it will let the probe lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLockedBytes(): number;
/// ```
fn read_locked_bytes() -> Result<u64, String> {
    // What:     `std::fs::read_to_string("/proc/self/status")` reads the process's status text.
    // Why:      `VmLck` names the bytes the kernel reports as locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = fs.readFileSync('/proc/self/status', 'utf8');
    // ```
    let text = std::fs::read_to_string("/proc/self/status")
        .map_err(|error| return format!("the probe could not read its status: {error}"))?;
    // `for line in text.lines()` visits each status line.
    for line in text.lines() {
        // What:     `let Some(rest) = line.strip_prefix("VmLck:") else { continue; };` takes the locked-memory line.
        // Why:      Only that line carries the locked byte count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!line.startsWith('VmLck:')) continue; const rest = line.slice(6);
        // ```
        let Some(rest) = line.strip_prefix("VmLck:") else {
            continue;
        };
        // What:     `rest.split_whitespace().next()` takes the number's text; `.parse::<u64>()` reads it;
        //           `.map_err(...)` turns a bad number into the probe's failure text.
        // Why:      The line reads `VmLck: 1234 kB`, and the kernel reports kilobytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kilobytes = Number(rest.trim().split(/\s+/)[0]);
        // ```
        let Some(number_text) = rest.split_whitespace().next() else {
            return Err(String::from("the status file's VmLck line has no number"));
        };
        let kilobytes = number_text.parse::<u64>().map_err(|error| {
            return format!("the status file's VmLck number is not a number: {error}");
        })?;
        return Ok(kilobytes * 1024);
    }
    return Err(String::from("the status file has no VmLck line"));
}

/// What:
///     Uses the main thread's stack in recursive frames.
///     `depth` counts the frames still to use.
/// Why:
///     The kernel refuses to grow a fully locked stack,
///     so the final recursion ends an unfixed process with SIGSEGV.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useStackFrames(depth: number): number;
/// ```
#[inline(never)]
fn use_stack_frames(depth: usize) -> u8 {
    // What:     `let mut frame = [0_u8; STACK_FRAME_BYTES];` puts one page on this stack frame.
    // Why:      Each recursive call moves the stack pointer down another page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const frame = new Uint8Array(4096);
    // ```
    let mut frame = [0_u8; STACK_FRAME_BYTES];
    // What:     `let offset = depth % STACK_FRAME_BYTES;` picks one byte of the frame to write.
    // Why:      Writing into the frame makes the kernel map the new stack page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offset = depth % 4096;
    // ```
    let offset = depth % STACK_FRAME_BYTES;
    // `frame[offset] = (depth % 251) as u8;` writes a byte that depends on the frame's depth.
    frame[offset] = (depth % 251) as u8;
    // What:     `std::hint::black_box(frame[offset])` keeps the compiler from removing the store and frame.
    // Why:      An optimized build must not turn the recursion into a loop that uses no stack.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = blackBox(frame[offset]);
    // ```
    let value = std::hint::black_box(frame[offset]);
    // What:     `if depth == 0 { return value; }` ends the recursion.
    // Why:      The last call must unwind without recursing below zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (depth === 0) return value;
    // ```
    if depth == 0 {
        return value;
    }
    // What:     `value ^ use_stack_frames(depth - 1)` returns a value that depends on the recursion.
    // Why:      The XOR after the call prevents tail-call optimization from reusing one frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value ^ useStackFrames(depth - 1);
    // ```
    return value ^ use_stack_frames(depth - 1);
}

/// What:
///     Maps one anonymous page,
///     locks it,
///     unmaps it,
///     maps another at the same address,
///     touches it,
///     locks again,
///     and prints the `Locked:` kilobytes `/proc/self/smaps` reports for that mapping.
/// Why:
///     An address remembered as locked hides a new page mapped at the same address from the next pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runReusedAddressScenario(): void;
/// ```
fn run_reused_address_scenario() -> Result<(), String> {
    // `let page = page_size() as usize;` is one page's byte length for `mmap`.
    let page = page_size() as usize;
    // What:     `libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_FIXED_NOREPLACE` asks for an anonymous private page
    //           at a chosen address only if it is free; `PROT_READ | PROT_WRITE` allows touching it.
    // Why:      The mapping sorts before the heap and libraries, so even a tight lock limit reaches it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flags = MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE;
    // ```
    let map_flags = libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_FIXED_NOREPLACE;
    let protections = libc::PROT_READ | libc::PROT_WRITE;
    // What:     `unsafe { libc::mmap(address as *mut c_void, page, protections, map_flags, -1, 0) }` maps the page.
    // Why:      The scenario needs a known address to reuse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = mmap(LOW_UNUSED_MAPPING_ADDRESS, page, PROT_READ | PROT_WRITE, flags, -1, 0);
    // ```
    let first = unsafe {
        libc::mmap(
            LOW_UNUSED_MAPPING_ADDRESS as *mut libc::c_void,
            page,
            protections,
            map_flags,
            -1,
            0,
        )
    };
    if first == libc::MAP_FAILED {
        let error = io::Error::last_os_error();
        return Err(format!(
            "the reused-address page could not be mapped: {error}"
        ));
    }
    // `let address = first as u64;` views the mapping's address as a number.
    let address = first as u64;
    touch_page(address);
    // `let mut pages = PrivatePages::new();` builds the private-page keeper.
    let mut pages = PrivatePages::new();
    // What:     `pages.lock_present_private_pages()` runs the first pass and holds the page at `address`.
    // Why:      The old keeper remembered this address and skipped it in the next pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pages.lockPresentPrivatePages();
    // ```
    pages
        .lock_present_private_pages()
        .map_err(|error| return format!("the first private-pages pass failed: {error}"))?;
    // What:     `unsafe { libc::munmap(first, page) }` removes the first mapping; a nonzero answer is a failure.
    // Why:      The next mapping takes the same address with a new unlocked page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (munmap(address, page) !== 0) throw new Error('munmap failed');
    // ```
    let unmapped = unsafe { libc::munmap(first, page) };
    if unmapped != 0 {
        let error = io::Error::last_os_error();
        return Err(format!(
            "the first reused-address page could not be unmapped: {error}"
        ));
    }
    // What:     `libc::MAP_FIXED` maps the new page at the exact address just freed.
    // Why:      The test requires the same address, not a free one the kernel picks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = mmap(address, page, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED, -1, 0);
    // ```
    let second = unsafe {
        libc::mmap(
            address as *mut libc::c_void,
            page,
            protections,
            libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_FIXED,
            -1,
            0,
        )
    };
    if second == libc::MAP_FAILED {
        let error = io::Error::last_os_error();
        return Err(format!(
            "the second reused-address page could not be mapped: {error}"
        ));
    }
    touch_page(address);
    pages
        .lock_present_private_pages()
        .map_err(|error| return format!("the second private-pages pass failed: {error}"))?;
    // What:     `locked_kilobytes_of_mapping(address, address + page)?` reads `Locked:` from `/proc/self/smaps`.
    // Why:      The kernel's own report shows whether the new page at the reused address is locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const locked = lockedKilobytesOfMapping(address, address + page);
    // ```
    let locked_kilobytes = locked_kilobytes_of_mapping(address, address + page as u64)?;
    println!("locked_kb={locked_kilobytes}");
    // What:     `unsafe { libc::munmap(second, page) }` removes the mapping before the process ends.
    // Why:      The scenario cleans up its own mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // munmap(second, page);
    // ```
    let _ = unsafe { libc::munmap(second, page) };
    return Ok(());
}

/// What:
///     Writes one byte to the page at `address`.
///     `address` is the mapping's numeric address.
/// Why:
///     Touching the page makes it present in `/proc/self/pagemap` so the pass sees it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function touchPage(address: number): void { new DataView(buffer).setUint8(address, 1); }
/// ```
fn touch_page(address: u64) {
    // What:     `unsafe { std::ptr::write_volatile(address as *mut u8, 1_u8) }` stores one byte at the raw address.
    // Why:      A volatile store cannot be removed and makes the kernel map the page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeVolatile(address, 1);
    // ```
    unsafe {
        std::ptr::write_volatile(address as *mut u8, 1_u8);
    }
}

/// What:
///     Reads the `Locked:` kilobytes of the mapping `start..end` from `/proc/self/smaps`.
///     `start` and `end` are the mapping's byte addresses.
/// Why:
///     The reused-address test judges the kernel's own report of that mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockedKilobytesOfMapping(start: number, end: number): number;
/// ```
fn locked_kilobytes_of_mapping(
    start: u64,
    end: u64,
) -> Result<u64, String> {
    // What:     `std::fs::read_to_string("/proc/self/smaps")` reads the process's detailed mappings.
    // Why:      Each mapping's section carries its `Locked:` line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = fs.readFileSync('/proc/self/smaps', 'utf8');
    // ```
    let text = std::fs::read_to_string("/proc/self/smaps")
        .map_err(|error| return format!("the mappings could not be read: {error}"))?;
    // What:     `format!("{start:x}-{end:x} ")` is the header prefix smaps writes for this mapping.
    // Why:      Only that section answers for the chosen mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = `${start.toString(16)}-${end.toString(16)} `;
    // ```
    let header = format!("{start:x}-{end:x} ");
    // `let mut inside = false;` records whether the chosen mapping's section has begun.
    let mut inside = false;
    // `for line in text.lines()` visits each line of smaps.
    for line in text.lines() {
        // What:     `if !inside && line.starts_with(&header)` starts the chosen section;
        //           `else if inside` looks only inside it.
        // Why:      Another mapping's `Locked:` line must not be read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!inside) { if (line.startsWith(header)) inside = true; continue; } ...
        // ```
        if !inside {
            if line.starts_with(&header) {
                inside = true;
            }
            continue;
        }
        // What:     `let Some(rest) = line.strip_prefix("Locked:") else { continue; };` takes the section's locked line.
        // Why:      The line reads `Locked: 4 kB`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!line.startsWith('Locked:')) continue; const rest = line.slice(7);
        // ```
        let Some(rest) = line.strip_prefix("Locked:") else {
            continue;
        };
        // What:     `rest.split_whitespace().next()` takes the number's text; `.parse::<u64>()` reads it.
        // Why:      The value is in kilobytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Number(rest.trim().split(/\s+/)[0]);
        // ```
        let Some(number_text) = rest.split_whitespace().next() else {
            return Err(String::from("the mapping's Locked line has no number"));
        };
        let kilobytes = number_text.parse::<u64>().map_err(|error| {
            return format!("the mapping's Locked number is not a number: {error}");
        })?;
        return Ok(kilobytes);
    }
    return Err(String::from(
        "the smaps file has no section for the chosen mapping",
    ));
}

/// What:
///     Maps several one-page files,
///     runs the file-page keeper against the stand-in helper twice,
///     prints each pass's numbers and writes a marker to standard error between the passes.
///     `folder` holds the copied stand-in helper and receives the mapped files;
///     `mode` chooses the stand-in's answers.
/// Why:
///     The tests check that a refusing helper does not loop and that held ranges stay held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runHeldPagesScenario(folder: Path, mode: string): void;
/// ```
fn run_held_pages_scenario(
    folder: &Path,
    mode: &str,
) -> Result<(), String> {
    // What:     `std::fs::write(folder.join("stand-in-helper-mode"), mode)` tells the copied stand-in helper how to answer.
    // Why:      The server starts the helper with an empty environment and no arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(path.join(folder, 'stand-in-helper-mode'), mode);
    // ```
    std::fs::write(folder.join("stand-in-helper-mode"), mode).map_err(|error| {
        return format!("the stand-in helper's mode file could not be written: {error}");
    })?;
    // What:     `let page = page_size() as usize;` is one page's byte length.
    // Why:      Each mapped file holds exactly one page so its range is easy to see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const page = pageSizeBytes();
    // ```
    let page = page_size() as usize;
    // What:     `Vec<(*mut libc::c_void, usize)>` keeps every mapping alive until the passes finish.
    // Why:      Removing a mapping would make its file pages absent from the scan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mappings: [number, number][] = [];
    // ```
    let mut mappings: Vec<(*mut libc::c_void, usize)> = Vec::new();
    // `for index in 0..MAPPED_RANGE_FILES` makes several mapped files.
    for index in 0..MAPPED_RANGE_FILES {
        // What:     `folder.join(format!("mapped-range-{index}"))` names one fixture file.
        // Why:      Each file adds a separate range to the keeper's scan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file_path = path.join(folder, `mapped-range-${index}`);
        // ```
        let file_path = folder.join(format!("mapped-range-{index}"));
        // `vec![index as u8 + 1; page]` makes one page of non-zero bytes.
        std::fs::write(&file_path, vec![index as u8 + 1; page]).map_err(|error| {
            return format!("a mapped fixture file could not be written: {error}");
        })?;
        // `File::open(&file_path)?` opens the fixture read-only for mapping.
        let file = File::open(&file_path).map_err(|error| {
            return format!("a mapped fixture file could not be opened: {error}");
        })?;
        // What:     `unsafe { libc::mmap(null_mut(), page, PROT_READ, MAP_SHARED, &file? ...) }` maps the file shared and read-only.
        //           `libc::mmap` takes a file descriptor number, so `file.as_raw_fd()` is passed.
        // Why:      A read-only shared file mapping is what the keeper asks helpers to hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const address = mmap(0, page, PROT_READ, MAP_SHARED, fd, 0);
        // ```
        let mapped = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                page,
                libc::PROT_READ,
                libc::MAP_SHARED,
                file.as_raw_fd(),
                0,
            )
        };
        if mapped == libc::MAP_FAILED {
            let error = io::Error::last_os_error();
            return Err(format!(
                "a mapped fixture file could not be mapped: {error}"
            ));
        }
        // What:     `unsafe { std::ptr::read_volatile(mapped as *const u8) }` touches the file's first page.
        // Why:      Touching makes the page present in the pagemap, so the scan includes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readVolatile(address);
        // ```
        let _byte = unsafe { std::ptr::read_volatile(mapped as *const u8) };
        mappings.push((mapped, page));
    }
    // What:     `folder.join("monochromatic-browser-selector-server")` names a server program path beside the helper copy.
    // Why:      The keeper finds the helper program by replacing the server program's file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server_path = path.join(folder, 'monochromatic-browser-selector-server');
    // ```
    let server_path = folder.join("monochromatic-browser-selector-server");
    // `let mut keeper = HeldFilePages::new(&server_path);` builds the file-page keeper for that path.
    let mut keeper = HeldFilePages::new(&server_path);
    // `let first = keeper.hold_new_pages().map_err(...)?;` runs the first pass.
    let first = keeper
        .hold_new_pages()
        .map_err(|error| return format!("the first held-pages pass failed: {error}"))?;
    println!(
        "first new={} total={} helpers={}",
        first.newly_held_bytes, first.total_held_bytes, first.helper_count
    );
    // What:     `io::stderr().lock().write_all(b"probe-marker-between-passes\n")` writes a marker the parent test splits on.
    // Why:      It separates the two passes' log lines in the captured standard error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stderr.write('probe-marker-between-passes\n');
    // ```
    let mut stderr = io::stderr().lock();
    stderr
        .write_all(b"probe-marker-between-passes\n")
        .map_err(|error| return format!("the marker could not be written: {error}"))?;
    stderr
        .flush()
        .map_err(|error| return format!("the marker could not be flushed: {error}"))?;
    drop(stderr);
    // `let second = keeper.hold_new_pages().map_err(...)?;` runs the second pass.
    let second = keeper
        .hold_new_pages()
        .map_err(|error| return format!("the second held-pages pass failed: {error}"))?;
    println!(
        "second new={} total={} helpers={}",
        second.newly_held_bytes, second.total_held_bytes, second.helper_count
    );
    // What:     `drop(keeper)` drops the keeper, which drops and kills its helpers.
    // Why:      The stand-in helper ends before the scenario process returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // keeper.close();
    // ```
    drop(keeper);
    // What:     `for (address, length) in mappings` removes every fixture mapping.
    // Why:      The scenario cleans up the mappings it made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [address, length] of mappings) munmap(address, length);
    // ```
    for (address, length) in mappings {
        let _ = unsafe { libc::munmap(address, length) };
    }
    return Ok(());
}

/// What:
///     Runs the keeper several times with its standard error pointed at a log file,
///     counts the summary lines each pass adds,
///     and prints the counts.
///     `folder` holds the copied accept-all stand-in helper and receives the log file.
/// Why:
///     A pass that held nothing new and lost nothing must not grow the in-memory log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runKeeperLogScenario(folder: Path): void;
/// ```
fn run_keeper_log_scenario(folder: &Path) -> Result<(), String> {
    // `std::fs::write(folder.join("stand-in-helper-mode"), "accept-all")` makes the stand-in accept every range.
    std::fs::write(folder.join("stand-in-helper-mode"), "accept-all").map_err(|error| {
        return format!("the stand-in helper's mode file could not be written: {error}");
    })?;
    // What:     `enforce_a_small_lock_limit()?` drops every capability and lowers the soft `RLIMIT_MEMLOCK`.
    // Why:      The first pass must fill the limit so later passes hold no new private pages, and root's
    //           `CAP_IPC_LOCK` would bypass the limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // enforceASmallLockLimit();
    // ```
    enforce_a_small_lock_limit()?;
    // What:     `folder.join("keeper-log.txt")` is the file standard error is pointed at.
    // Why:      The parent test counts summary lines from the counts this scenario prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log_path = path.join(folder, 'keeper-log.txt');
    // ```
    let log_path = folder.join("keeper-log.txt");
    // What:     `OpenOptions::new().create(true).truncate(true).write(true).open(&log_path)` makes a fresh log file.
    // Why:      The scenario reads only this run's lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = fs.openSync(logPath, 'w+');
    // ```
    let log_file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&log_path)
        .map_err(|error| return format!("the keeper log could not be opened: {error}"))?;
    // What:     `unsafe { libc::dup2(log_file.as_raw_fd(), 2) }` points the process's standard error at the log file.
    // Why:      `write_line` writes to standard error, so its lines land in the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dup2(file.fd, 2);
    // ```
    let duplicated = unsafe { libc::dup2(log_file.as_raw_fd(), 2) };
    if duplicated < 0 {
        let error = io::Error::last_os_error();
        return Err(format!(
            "standard error could not be pointed at the keeper log: {error}"
        ));
    }
    // `folder.join("monochromatic-browser-selector-server")` names the server path beside the helper copy.
    let server_path = folder.join("monochromatic-browser-selector-server");
    // `let mut keeper = Keeper::new(server_path);` builds the keeper for that path.
    let mut keeper = Keeper::new(server_path);
    // What:     `Vec<usize>` collects the number of summary lines each pass added.
    // Why:      The parent test checks that a later pass adds none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counts: number[] = [];
    // ```
    let mut counts: Vec<usize> = Vec::with_capacity(KEEPER_PASSES);
    // What:     `File::open(&log_path)` opens a reader for the log; `let mut read_buffer = [0_u8; LOG_READ_BUFFER_BYTES];`
    //           is the fixed buffer each pass's new bytes are read into.
    // Why:      Neither grows the heap between passes, so a quiet pass stays quiet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = fs.openSync(logPath, 'r'); const readBuffer = new Uint8Array(8192);
    // ```
    let log_reader = File::open(&log_path).map_err(|error| {
        return format!("the keeper log could not be opened for reading: {error}");
    })?;
    let mut read_buffer = [0_u8; LOG_READ_BUFFER_BYTES];
    // `for _pass in 0..KEEPER_PASSES` runs the keeper several times.
    for _pass in 0..KEEPER_PASSES {
        // What:     `std::fs::metadata(&log_path)?.len()` is the log's byte length before this pass.
        // Why:      Only lines added by this pass are counted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = fs.statSync(logPath).size;
        // ```
        let before = std::fs::metadata(&log_path)
            .map_err(|error| return format!("the keeper log's size could not be read: {error}"))?
            .len();
        keeper.after_window_closed();
        // `let after = std::fs::metadata(&log_path)?.len();` is the log's byte length after this pass.
        let after = std::fs::metadata(&log_path)
            .map_err(|error| return format!("the keeper log's size could not be read: {error}"))?
            .len();
        // What:     `let added_length = usize::try_from(after.saturating_sub(before))?` is how many bytes this pass added.
        // Why:      The fixed buffer holds one pass's lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const addedLength = Math.max(0, after - before);
        // ```
        let added_length = usize::try_from(after.saturating_sub(before)).map_err(|error| {
            return format!("the keeper log's added length is too large: {error}");
        })?;
        if added_length > read_buffer.len() {
            return Err(format!(
                "one pass wrote {added_length} bytes, more than the {LOG_READ_BUFFER_BYTES}-byte reading buffer"
            ));
        }
        // What:     `log_reader.read_exact_at(&mut read_buffer[..added_length], before)?` reads only this pass's bytes.
        // Why:      Counting summary lines in that slice gives this pass's count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readSync(reader, readBuffer.subarray(0, addedLength), before);
        // ```
        log_reader
            .read_exact_at(&mut read_buffer[..added_length], before)
            .map_err(|error| {
                return format!("the keeper log's new bytes could not be read: {error}");
            })?;
        // What:     `std::str::from_utf8(&read_buffer[..added_length])` views the new bytes as text without allocating.
        // Why:      The summary line carries the keeper's words `KEEPING_THE_PAGES`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const addedText = new TextDecoder().decode(readBuffer.subarray(0, addedLength));
        // ```
        let added_text = std::str::from_utf8(&read_buffer[..added_length])
            .map_err(|error| return format!("the keeper log's new bytes are not text: {error}"))?;
        // `added_text.lines().filter(|line| line.contains(KEEPING_THE_PAGES)).count()` counts the summary lines.
        let summary_count = added_text
            .lines()
            .filter(|line| return line.contains(KEEPING_THE_PAGES))
            .count();
        counts.push(summary_count);
    }
    // `drop(keeper)` drops the keeper and kills its stand-in helpers.
    drop(keeper);
    // What:     `counts.iter().map(|count| count.to_string()).collect::<Vec<String>>().join(" ")` builds the printed list.
    // Why:      The parent test reads the per-pass counts from standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`summary_counts=${counts.join(' ')}`);
    // ```
    let count_texts: Vec<String> = counts
        .iter()
        .map(|count| return count.to_string())
        .collect();
    println!("summary_counts={}", count_texts.join(" "));
    return Ok(());
}
