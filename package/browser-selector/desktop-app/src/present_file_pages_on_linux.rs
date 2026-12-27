//! Finds the server's present file pages in mappings that are not writable
//! and limits them to what helpers do not already hold.
//!
//! Each range carries the device and inode the server saw,
//! the path a helper opens and the path the log names.
//! Ranges come in priority order:
//! the server's own program file first,
//! then fonts and caches,
//! then other files,
//! and libraries last.
//! A file whose path could not be read or no longer names the mapped file
//! is answered as a failure for the caller to write in the log.
//! Shared memory and memfd mappings are never asked for;
//! the window's picture buffer is one of them.
//! The client's file is left out because the server already holds it.

/// Subtracting held byte intervals from a byte range.
/// What:
///     `subtract_intervals` answers the parts of a range that a sorted list of intervals does not cover.
/// Why:
///     Only file pages no helper holds yet,
/// and none a helper with room refused,
/// are offered again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { subtractIntervals } from './byte_intervals.ts';
/// ```
use crate::byte_intervals::subtract_intervals;
/// The order in which a file's pages are offered.
/// What:
///     `file_page_priority` gives a file's pages their place in the offering order by its path.
/// Why:
///     The lock limit is spent on the server's program file first,
///     then fonts and caches,
///     and libraries last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { filePagePriority } from './file_page_priority_on_linux.ts';
/// ```
use crate::file_page_priority::file_page_priority;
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
/// An ordered map.
/// What:
///     `BTreeMap` is Rust's ordered map from a key to a value.
///     Its sibling `HashMap` keeps no order.
/// Why:
///     Held ranges are looked up by file,
/// and runs of one file are grouped for merging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Map()`.
/// ```
use std::collections::BTreeMap;
/// An ordered set.
/// What:
///     `BTreeSet` is Rust's ordered set.
///     Its sibling `HashSet` keeps no order.
/// Why:
///     Files whose pages cannot be held are looked up by device and inode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Set()`.
/// ```
use std::collections::BTreeSet;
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
/// The standard library's input and output failure type.
/// What:
///     `io` carries `Result` and `Error`,
///     which say whether reading the process's mappings and pages worked or why it did not.
/// Why:
///     Reading `/proc/self/maps` and `/proc/self/pagemap` can fail,
///     and the failure is returned to the caller to log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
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
pub(crate) struct FilePageRange {
    /// The device number of the file.
    pub(crate) device: u64,
    /// The inode number of the file.
    pub(crate) inode: u64,
    /// The first byte of the range in the file.
    pub(crate) offset: u64,
    /// The range's byte length.
    pub(crate) length: u64,
    /// The path a helper opens.
    pub(crate) open_path: String,
    /// The path the log names.
    pub(crate) log_path: String,
    /// Lower numbers are offered before higher numbers.
    pub(crate) priority: u8,
}

/// What:
///     One file whose pages the scan left out,
///     with its log path and the reason it cannot be held.
/// Why:
///     The scan reads and classifies files without writing the log,
///     and the caller reports these failures in scan order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilePageFailure = { path: string; reason: string };
/// ```
pub(crate) struct FilePageFailure {
    /// The path the log names.
    pub(crate) path: String,
    /// The reason the file cannot be held.
    pub(crate) reason: String,
}

/// What:
///     Finds the present file pages the server should hold and subtracts what helpers already hold
///     and what cannot be held.
///     The ranges come in priority order.
///     Also answers the files whose paths could not be read or no longer name the mapped file,
///     in the order they were met.
/// Why:
///     This is what each closed window changes,
///     and returning the failures lets the caller write them to the log in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanPresentFileRanges(serverPid: number, serverProgramPath: string, clientProgramPath: string, unholdable: Set<string>, heldIntervals: Map<string, [number, number][]>, leftOutIntervals: Map<string, [number, number][]>): { ranges: FilePageRange[]; failures: FilePageFailure[] };
/// ```
pub(crate) fn scan_present_file_ranges(
    server_pid: u32,
    server_program_path: &str,
    client_program_path: &str,
    unholdable: &BTreeSet<(u64, u64)>,
    held_intervals_by_file: &BTreeMap<(u64, u64), Vec<(u64, u64)>>,
    left_out_intervals_by_file: &BTreeMap<(u64, u64), Vec<(u64, u64)>>,
) -> io::Result<(Vec<FilePageRange>, Vec<FilePageFailure>)> {
    // Reads the mappings, opens the pagemap and reads the page size.
    let mappings = mapped_pages::read_mappings()?;
    let pagemap = File::open("/proc/self/pagemap")?;
    let page = mapped_pages::page_size_bytes();
    // What:     `let mut failures: Vec<FilePageFailure> = Vec::new();` holds the files whose paths could
    //           not be read or no longer name the mapped file.
    // Why:      The scan must not write to the log itself, so it hands the failures back to its caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures: FilePageFailure[] = [];
    // ```
    let mut failures: Vec<FilePageFailure> = Vec::new();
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
        // `if stripped == client_program_path { continue; }` skips the client file the server holds.
        if stripped == client_program_path {
            continue;
        }
        // What:     `let (open_path, priority) = if stripped == server_program_path { ... } else { ... };`
        //           opens the server's own program file through `/proc/<pid>/exe` and puts it first;
        //           every other file opens by its stripped path and gets its kind's priority.
        // Why:      The server's program file is always reachable through `/proc/<pid>/exe`,
        //           even after a newer build replaced it on disk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let openPath; let priority;
        // if (stripped === serverProgramPath) { openPath = `/proc/${serverPid}/exe`; priority = 0; }
        // else { openPath = stripped; priority = filePagePriority(stripped); }
        // ```
        let (open_path, priority) = if stripped == server_program_path {
            (format!("/proc/{}/exe", server_pid), 0_u8)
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
                failures.push(FilePageFailure {
                    path: stripped.to_owned(),
                    reason: format!("the file at the path could not be read: {error}"),
                });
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
        // if (metadata.ino !== mapping.inode) { failures.push({ path: stripped, reason: `...` }); continue; }
        // ```
        if metadata.ino() != mapping.inode {
            failures.push(FilePageFailure {
                path: stripped.to_owned(),
                reason: format!(
                    "the file at the path is not the one the server mapped (inode {}, not inode {})",
                    metadata.ino(),
                    mapping.inode
                ),
            });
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
        // `if unholdable.contains(&(device, inode)) { continue; }` skips a file already known not to match.
        if unholdable.contains(&(device, inode)) {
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
        // `let held_intervals = held_intervals_by_file.get(&(device, inode));` gets the file's held intervals
        // or nothing; `let left_out_intervals = left_out_intervals_by_file.get(&(device, inode));` gets the
        // ranges already refused by a helper with room.
        let held_intervals = held_intervals_by_file.get(&(device, inode));
        let left_out_intervals = left_out_intervals_by_file.get(&(device, inode));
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
                    Some(file_intervals) => {
                        subtract_intervals(file_intervals, part_start, part_end)
                    }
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
    return Ok((ranges, failures));
}
