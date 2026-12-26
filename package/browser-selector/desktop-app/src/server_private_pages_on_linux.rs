//! Locks the picker server's own private pages in memory,
//! as Linux does it:
//! every page that is anonymous or that the server wrote into a private file mapping,
//! which `/proc/self/pagemap` marks as not a file page.
//!
//! These fit in what is left of the process's `RLIMIT_MEMLOCK` after the client's file.
//! They include the heap and the stacks
//! and the written pages of the program file and of the libraries.
//!
//! Every pass locks every present private range and remembers no address:
//! `mlock` on a range already locked costs nothing against the limit,
//! because the kernel subtracts the previously locked pages
//! (`count_mm_mlocked_page_nr` in Linux's `mm/mlock.c`),
//! so a page mapped again at a reused address is locked too.
//! The lowest page of the unbroken run of private mappings that ends in `[stack]` is left unlocked:
//! Linux's `acct_stack_growth` (`mm/vma.c`) asks `mlock_future_ok` (`mm/mmap.c`)
//! whether a growing locked stack would pass `RLIMIT_MEMLOCK`,
//! and refuses the growth when the limit is full,
//! which ends the process with SIGSEGV.
//! Not locking that page splits the stack mapping,
//! and `/proc` names only the mapping holding the stack's start (`vma_is_initial_stack` in
//! `fs/proc/task_mmu.c`),
//! so each pass walks down from `[stack]` over mappings that end where the next begins.
//! The stack guard gap (`stack_guard_gap`,
//! 256 pages in `mm/mmap.c`,
//! checked in `expand_downwards` in `mm/vma.c`)
//! keeps any other mapping from standing directly below it.

/// Locking a mapping in memory.
/// What:
///     `rustix::mm::mlock` asks the kernel to keep a range of pages in memory.
/// Why:
///     Locked private pages cannot be swapped out or reclaimed while the server waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `mlock(address, length)`.
/// ```
use rustix::mm;
/// A raw C pointer,
/// the kind of pointer `mlock` speaks in.
/// What:
///     `c_void` is C's untyped pointer target.
///     Its sibling is Rust's own `u8` or typed pointers such as `*mut u8`.
/// Why:
///     `mlock` takes an address without a Rust type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a numeric address.
/// ```
use std::ffi::c_void;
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
/// The standard library's input and output failures.
/// What:
///     `io::Result` is "a value,
/// or why reading `/proc` failed".
/// Why:
///     Reading the maps and pagemap can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;

/// The mappings and page helpers of this program's package.
/// What:
///     `mapped_pages` reads `/proc/self/maps` and `/proc/self/pagemap`,
///     and coalesces pages into runs.
/// Why:
///     Both the private pages and the file pages are found the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mappedPages from './mapped_pages_on_linux.ts';
/// ```
use crate::mapped_pages;

/// What:
///     How one locking pass went:
///     how many private bytes it newly locked,
///     how many bytes the process locks now,
///     and why it could not lock all it saw,
///     if it could not.
/// Why:
///     The keeper logs one shortfall line and the pass summary needs the bytes;
///     the total shows whether a later pass lost locked pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PrivateLockingOutcome = { newlyLockedBytes: number; totalLockedBytes: number; shortfall: string | undefined };
/// ```
pub(crate) struct PrivateLockingOutcome {
    /// The bytes this pass newly locked.
    pub(crate) newly_locked_bytes: u64,
    /// The bytes this process locks after the pass,
    /// the client's file among them.
    pub(crate) total_locked_bytes: u64,
    /// The reason fewer present private pages were locked than seen,
    /// or nothing when all fit.
    pub(crate) shortfall: Option<String>,
}

/// What:
///     The private pages the server locks,
///     with no remembered addresses.
///     Its sibling is a set of locked addresses,
///     which misses a page mapped again at a reused address.
/// Why:
///     One value spans the server's life;
///     each pass locks every present private range and the kernel's count keeps already locked pages from costing room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PrivatePages {}
/// ```
pub(crate) struct PrivatePages;

/// What:
///     Creates a record with nothing locked yet.
/// Why:
///     Each server starts with only the client file locked by its own keeper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newPrivatePages(): PrivatePages;
/// ```
impl PrivatePages {
    /// What:
    ///     Makes a record with no locked private pages.
    /// Why:
    ///     The first pass locks the server's own pages after the first window closed.
    pub(crate) fn new() -> Self {
        // `Self` builds the record, which holds no addresses.
        return Self;
    }

    /// What:
    ///     Finds the present anonymous private pages of this process and locks every present range,
    ///     leaving the lowest page of the unbroken private run ending in `[stack]` unlocked.
    ///     Answers the bytes newly locked,
    ///     the total locked and any shortfall.
    /// Why:
    ///     Private pages are not shared with another process,
    ///     so only this server can hold them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lockPresentPrivatePages(): PrivateLockingOutcome;
    /// ```
    pub(crate) fn lock_present_private_pages(&mut self) -> io::Result<PrivateLockingOutcome> {
        // Reads this process's mappings and opens its page map.
        let mappings = mapped_pages::read_mappings()?;
        let pagemap = File::open("/proc/self/pagemap")?;
        // What:     `let mut stack_run_lowest_page: Option<u64> = None;` finds the mapping named `[stack]`
        //           and walks down over mappings whose end is the start of the run so far;
        //           `&mappings` lends the list and `index` counts its mappings.
        // Why:      After one pass the stack is split into an unnamed lower mapping and `[stack]`,
        //           and `/proc` names only the mapping holding the stack's start;
        //           the lowest page of that whole run is the one that must stay unlocked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let stackRunLowestPage: number | undefined = undefined;
        // for (let index = 0; index < mappings.length; index++) {
        //   if (mappings[index].path !== '[stack]') continue;
        //   let start = mappings[index].start;
        //   let earlier = index;
        //   while (earlier > 0 && mappings[earlier - 1].end === start) { earlier--; start = mappings[earlier].start; }
        //   stackRunLowestPage = start; break;
        // }
        // ```
        let mut stack_run_lowest_page: Option<u64> = None;
        // `for (index, mapping) in mappings.iter().enumerate()` visits each mapping with its position.
        for (index, mapping) in mappings.iter().enumerate() {
            // What:     `if mapping.path != "[stack]" { continue; }` skips mappings not named as the stack;
            //           `&mapping.path` compares as text.
            // Why:      The walk starts at the mapping `/proc` names `[stack]`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (mapping.path !== '[stack]') continue;
            // ```
            if mapping.path != "[stack]" {
                continue;
            }
            // `let mut start = mapping.start;` is the run's lowest address so far;
            // `let mut earlier = index;` is the mapping whose start it is.
            let mut start = mapping.start;
            let mut earlier = index;
            // What:     `while earlier > 0 && mappings[earlier - 1].end == start` walks down while the previous
            //           mapping ends exactly where this run begins, lowering `start` to that mapping's start.
            // Why:      The split stack pieces stand directly beside each other, and the guard gap keeps any
            //           unrelated mapping from ending at the stack's start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (earlier > 0 && mappings[earlier - 1].end === start) { earlier--; start = mappings[earlier].start; }
            // ```
            while earlier > 0 && mappings[earlier - 1].end == start {
                earlier -= 1;
                start = mappings[earlier].start;
            }
            // `stack_run_lowest_page = Some(start);` records the run's lowest page; `break;` stops the search.
            stack_run_lowest_page = Some(start);
            break;
        }
        // What:     `Vec::new()` holds every present private page now; `mapped_pages::coalesce_pages`
        //           can group them for locking.
        // Why:      Every pass locks every present private range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const present: number[] = [];
        // ```
        let mut present: Vec<u64> = Vec::new();
        // `for mapping in &mappings` visits each mapping.
        for mapping in &mappings {
            // What:     `mapping.permissions.contains('p')` keeps private mappings only;
            //           `!mapping.permissions.contains('r') && !mapping.permissions.contains('w')` skips a
            //           mapping with neither read nor write permission; `mapped_pages::is_kernel_special(mapping)`
            //           skips the kernel's own mappings; the path checks skip devices, proc and sys.
            // Why:      Shared mappings are another process's memory or the window's buffer and files; kernel
            //           specials cannot be locked.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!mapping.permissions.includes('p')) continue;
            // if (!mapping.permissions.includes('r') && !mapping.permissions.includes('w')) continue;
            // if (isKernelSpecial(mapping)) continue;
            // if (mapping.path.startsWith('/dev/') || mapping.path.startsWith('/proc/') || mapping.path.startsWith('/sys/')) continue;
            // ```
            if !mapping.permissions.contains('p') {
                continue;
            }
            if !mapping.permissions.contains('r') && !mapping.permissions.contains('w') {
                continue;
            }
            if mapped_pages::is_kernel_special(mapping) {
                continue;
            }
            if mapping.path.starts_with("/dev/")
                || mapping.path.starts_with("/proc/")
                || mapping.path.starts_with("/sys/")
            {
                continue;
            }
            // What:     `mapped_pages::present_pages(mapping.start, mapping.end, &pagemap, false)?` returns
            //           the addresses of this mapping's present pages whose file-page bit is clear;
            //           `&pagemap` lends the open file.
            // Why:      Those are the anonymous and privately written pages.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pages = presentPages(mapping.start, mapping.end, pagemap, false);
            // ```
            let pages = mapped_pages::present_pages(mapping.start, mapping.end, &pagemap, false)?;
            // `present.extend(pages)` appends the mapping's pages to the list.
            present.extend(pages);
        }
        // What:     `if let Some(lowest) = stack_run_lowest_page { present.retain(|address| *address != lowest); }`
        //           leaves the stack run's lowest page out of the list in every pass.
        // Why:      Locking that page makes the growing stack mapping locked, and Linux refuses to grow it past
        //           a full `RLIMIT_MEMLOCK`; leaving it unlocked keeps the part that grows unlocked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (stackRunLowestPage !== undefined) present = present.filter((address) => address !== stackRunLowestPage);
        // ```
        if let Some(lowest_stack_page) = stack_run_lowest_page {
            present.retain(|address| return *address != lowest_stack_page);
        }
        // What:     `present.sort_unstable(); present.dedup();` puts the addresses in order and removes
        //           duplicates, as a page can be listed once only but this keeps the invariant sure.
        // Why:      Coalescing expects sorted addresses without duplicates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // present.sort((a, b) => a - b); present = [...new Set(present)];
        // ```
        present.sort_unstable();
        present.dedup();
        // What:     `let page = mapped_pages::page_size_bytes();` is one page's byte length;
        //           `let limit = lock_limit_bytes();` is this process's soft `RLIMIT_MEMLOCK`;
        //           `let locked_before = read_locked_bytes();` is the bytes this process locks before the pass,
        //           the client's file among them.
        // Why:      The kernel's own count is how the pass learns its room and what it newly locked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = pageSizeBytes(); const limit = lockLimitBytes(); const lockedBefore = readLockedBytes();
        // ```
        let page = mapped_pages::page_size_bytes();
        let limit = lock_limit_bytes();
        let locked_before = read_locked_bytes();
        // `let mut shortfall: Option<String> = None;` holds the reason fewer were locked,
        // `None` while all fit.
        let mut shortfall: Option<String> = None;
        // What:     `for (start, length) in mapped_pages::coalesce_pages(&present, page)` visits each run of
        //           present private pages; `&present` lends the sorted list.
        // Why:      One lock call covers a run, and an already locked run costs nothing against the limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [start, length] of coalescePages(present, page)) { ... }
        // ```
        for (start, length) in mapped_pages::coalesce_pages(&present, page) {
            // What:     `if shortfall.is_some() { break; }` stops after a refusal.
            // Why:      Once the system refuses, later runs would be refused too.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (shortfall !== undefined) break;
            // ```
            if shortfall.is_some() {
                break;
            }
            // What:     `unsafe { mm::mlock(start as *mut c_void, length as usize) }` locks the whole run;
            //           it is unsafe because the address is raw; `match` on its `Result` takes success or refusal.
            // Why:      Already locked pages of the run cost nothing against the limit,
            //           so a run holding new pages at reused addresses is locked in one call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let locked = true; try { mlock(start, length); } catch (error) { locked = false; ... }
            // ```
            match unsafe { mm::mlock(start as *mut c_void, length as usize) } {
                Ok(()) => {}
                Err(error) => {
                    // What:     The whole run was refused, so pages are tried one at a time from the start;
                    //           `let page_count = (length / page) as usize;` is the run's page count.
                    // Why:      The limit may allow part of the run and refuse the rest.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const pageCount = length / page;
                    // ```
                    let page_count = (length / page) as usize;
                    // `for index in 0..page_count` visits each page of the run in order.
                    for index in 0..page_count {
                        // What:     `start + index as u64 * page` is the page's address;
                        //           `mm::mlock(... as *mut c_void, page as usize)` locks that one page.
                        // Why:      Each page that succeeds is held.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const address = start + index * page;
                        // ```
                        let address = start + (index as u64) * page;
                        // `match` on the lock call takes `Ok(())` for success and `Err(_)` for the refusal that
                        // ends the walk.
                        match unsafe { mm::mlock(address as *mut c_void, page as usize) } {
                            Ok(()) => {}
                            Err(_page_error) => break,
                        }
                    }
                    // `shortfall = Some(format!(...))` records the refusal and the limit's state.
                    shortfall = Some(format!(
                        "locking the process's private pages in memory was refused: {error} (limit {limit} bytes, {locked_before} bytes already locked before the pass)"
                    ));
                }
            }
        }
        // What:     `let locked_after = read_locked_bytes();` reads the kernel's locked byte count after the pass;
        //           `locked_after.saturating_sub(locked_before)` is the bytes this pass newly locked.
        // Why:      The kernel's count includes a page mapped again at a reused address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lockedAfter = readLockedBytes(); const newlyLockedBytes = Math.max(0, lockedAfter - lockedBefore);
        // ```
        let locked_after = read_locked_bytes();
        let newly_locked_bytes = locked_after.saturating_sub(locked_before);
        // What:     `PrivateLockingOutcome { ... }` returns the pass's numbers.
        // Why:      The keeper logs a shortfall once, writes a summary on change, and tracks lost pages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { newlyLockedBytes, totalLockedBytes: lockedAfter, shortfall };
        // ```
        return Ok(PrivateLockingOutcome {
            newly_locked_bytes,
            total_locked_bytes: locked_after,
            shortfall,
        });
    }
}

/// What:
///     Reads this process's soft `RLIMIT_MEMLOCK` with `getrlimit`,
///     answering `u64::MAX` when it is unlimited.
/// Why:
///     The server's private pages and the client's file share one process limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockLimitBytes(): number;
/// ```
fn lock_limit_bytes() -> u64 {
    // What:     `libc::rlimit { rlim_cur: 0, rlim_max: 0 }` is the record `getrlimit` fills.
    // Why:      The kernel writes the soft and hard limits into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limit = { soft: 0, hard: 0 };
    // ```
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // What:     `unsafe { libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut limit) }` asks the kernel for the lock
    //           limit; it is unsafe because it is a C call and `&mut limit` lends the record to fill.
    // Why:      The keeper must know how much room the client's file left.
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

/// What:
///     Reads the bytes this process currently locks from `/proc/self/status`,
///     answering zero if the line is absent or unreadable.
/// Why:
///     The kernel charges every locked page of the process against the lock limit,
///     the client's file among them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLockedBytes(): number;
/// ```
fn read_locked_bytes() -> u64 {
    // What:     `let Ok(text) = std::fs::read_to_string("/proc/self/status") else { return 0; };` reads the
    //           status file or answers zero.
    // Why:      A missing status leaves the allowance as the limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text; try { text = readFileSync('/proc/self/status', 'utf8'); } catch { return 0; }
    // ```
    let Ok(text) = std::fs::read_to_string("/proc/self/status") else {
        return 0;
    };
    // `for line in text.lines()` visits each status line.
    for line in text.lines() {
        // What:     `let Some(rest) = line.strip_prefix("VmLck:") else { continue; };` picks the locked memory
        //           line or skips the line.
        // Why:      Its number is in kilobytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!line.startsWith('VmLck:')) continue; const rest = line.slice(6);
        // ```
        let Some(rest) = line.strip_prefix("VmLck:") else {
            continue;
        };
        // What:     `rest.split_whitespace().next()` takes the number's text; `.and_then(|text|
        //           text.parse::<u64>().ok())` turns it into a number or nothing; `.unwrap_or(0)` substitutes
        //           zero when it cannot be read.
        // Why:      The line reads `VmLck: 1234 kB`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = Number(rest.trim().split(/\s+/)[0]) || 0;
        // ```
        let number = rest
            .split_whitespace()
            .next()
            .and_then(|field_text| return field_text.parse::<u64>().ok())
            .unwrap_or(0);
        // `number * 1024` converts kilobytes to bytes.
        return number * 1024;
    }
    // Zero means the line was not found.
    return 0;
}
