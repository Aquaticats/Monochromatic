//! Locks the picker server's own private pages in memory,
//! as Linux does it:
//! every page that is anonymous or that the server wrote into a private file mapping,
//! which `/proc/self/pagemap` marks as not a file page.
//!
//! These fit in what is left of the process's `RLIMIT_MEMLOCK` after the client's file.
//! They include the heap and the stacks
//! and the written pages of the program file and of the libraries.

/// The set of page addresses the server locks in itself.
/// What:
///     `BTreeMap` keeps its keys in order;
///     `BTreeSet` does the same without values.
/// Why:
///     The keeper remembers which private pages it already locked,
///     so a later pass locks only new ones and never locks the same page twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Set<number>()`.
/// ```
use std::collections::BTreeSet;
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
///     how many private bytes it newly locked and why it could not lock all it saw,
///     if it could not.
/// Why:
///     The keeper logs one shortfall line and the pass summary needs the bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PrivateLockingOutcome = { newlyLockedBytes: number; shortfall: string | undefined };
/// ```
pub(crate) struct PrivateLockingOutcome {
    /// The bytes this pass newly locked.
    pub(crate) newly_locked_bytes: u64,
    /// The reason fewer present private pages were locked than seen,
    /// or nothing when all fit.
    pub(crate) shortfall: Option<String>,
}

/// What:
///     The private pages the server has locked so far.
/// Why:
///     One record spans the server's life,
///     so later windows' new private pages are added without unlocking earlier ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PrivatePages { locked: Set<number>; }
/// ```
pub(crate) struct PrivatePages {
    /// The addresses of the private pages already locked.
    locked_addresses: BTreeSet<u64>,
}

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
        // `Self { locked_addresses: BTreeSet::new() }` builds the record with an empty set.
        return Self {
            locked_addresses: BTreeSet::new(),
        };
    }

    /// What:
    ///     Finds the present anonymous private pages of this process and locks as many new ones as the
    ///     process's lock limit allows.
    ///     Returns the bytes newly locked and any shortfall.
    /// Why:
    ///     Private pages are not shared with another process,
    ///     so only this server can hold them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lockPresentPrivatePages(): PrivateLockingOutcome;
    /// ```
    pub(crate) fn lock_present_private_pages(&mut self) -> io::Result<PrivateLockingOutcome> {
        // What:     This temporary red-run line makes the server lock none of its private pages, for the red
        //           evidence without the server's own locking; it is restored by the next commit.
        // Why:      The test must fail with hundreds of major faults when only file pages are held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { newlyLockedBytes: 0, shortfall: undefined };
        // ```
        return Ok(PrivateLockingOutcome {
            newly_locked_bytes: 0,
            shortfall: None,
        });
        // Reads this process's mappings and opens its page map.
        let mappings = mapped_pages::read_mappings()?;
        let pagemap = File::open("/proc/self/pagemap")?;
        // What:     `Vec::new()` holds every present private page now; `mapped_pages::coalesce_pages`
        //           can group them for locking.
        // Why:      The list also prunes the remembered set of pages that went away.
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
        // What:     `self.locked_addresses.retain(|address| present.binary_search(address).is_ok())` keeps
        //           only remembered pages that are still present private pages; `.binary_search` looks an
        //           address up in the sorted list.
        // Why:      A page the process unmapped no longer counts as locked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const presentSet = new Set(present); this.lockedAddresses = new Set([...this.lockedAddresses].filter((a) => presentSet.has(a)));
        // ```
        self.locked_addresses
            .retain(|address| return present.binary_search(address).is_ok());
        // What:     `present.retain(|address| !self.locked_addresses.contains(address))` leaves only the
        //           present pages not already locked.
        // Why:      Only new pages need a lock call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fresh = present.filter((address) => !this.lockedAddresses.has(address));
        // ```
        present.retain(|address| return !self.locked_addresses.contains(address));
        // What:     `let page = mapped_pages::page_size_bytes();` is one page's byte length;
        //           `let limit = lock_limit_bytes();` is this process's soft `RLIMIT_MEMLOCK`;
        //           `let locked_now = read_locked_bytes();` is the bytes this process locks already,
        //           the client's file among them.
        // Why:      Only the rest of the limit is left for these pages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = pageSizeBytes(); const limit = lockLimitBytes(); const lockedNow = readLockedBytes();
        // ```
        let page = mapped_pages::page_size_bytes();
        let limit = lock_limit_bytes();
        let locked_now = read_locked_bytes();
        // What:     `let allowance = if limit == u64::MAX { u64::MAX } else { limit.saturating_sub(locked_now) };`
        //           is the bytes still allowed; `.saturating_sub` subtracts without going below zero.
        // Why:      The kernel refuses a lock that would pass the limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let allowance = limit === Number.MAX_SAFE_INTEGER ? Number.MAX_SAFE_INTEGER : Math.max(0, limit - lockedNow);
        // ```
        let mut allowance = if limit == u64::MAX {
            u64::MAX
        } else {
            limit.saturating_sub(locked_now)
        };
        // `let mut newly_locked_bytes = 0_u64;` counts the bytes this pass newly locked.
        let mut newly_locked_bytes = 0_u64;
        // `let mut shortfall: Option<String> = None;` holds the reason fewer were locked,
        // `None` while all fit.
        let mut shortfall: Option<String> = None;
        // What:     `for (start, length) in mapped_pages::coalesce_pages(&present, page)` visits each run of
        //           consecutive new pages; `&present` lends the sorted list.
        // Why:      One lock call covers a run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [start, length] of coalescePages(fresh, page)) { ... }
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
            // What:     `allowance / page * page` rounds the allowance down to whole pages;
            //           `std::cmp::min(length, ...)` is how much of this run may be locked;
            //           `if take == 0` records the limit's shortfall and stops.
            // Why:      The kernel charges whole pages and refuses anything over the limit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const take = Math.min(length, Math.floor(allowance / page) * page);
            // if (take === 0) { shortfall = ...; break; }
            // ```
            let take = std::cmp::min(length, (allowance / page).saturating_mul(page));
            if take == 0 {
                shortfall = Some(format!(
                    "the process's lock limit allows no more of its private pages (limit {limit} bytes, {locked_now} bytes already locked)"
                ));
                break;
            }
            // What:     `unsafe { mm::mlock(start as *mut c_void, take as usize) }` locks the run; it is unsafe
            //           because the address is raw; `match` on its `Result` takes success or the refusal.
            // Why:      Locked pages stay in memory while the server waits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let locked = true; try { mlock(start, take); } catch (error) { locked = false; ... }
            // ```
            match unsafe { mm::mlock(start as *mut c_void, take as usize) } {
                Ok(()) => {
                    // What:     Records every page of the locked prefix as locked and moves the allowance past
                    //           them; `.step_by(page as usize)` visits each page address.
                    // Why:      The next pass then skips them.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (let address = start; address < start + take; address += page) this.lockedAddresses.add(address);
                    // newlyLockedBytes += take; allowance -= take;
                    // ```
                    for address in (start..start + take).step_by(page as usize) {
                        self.locked_addresses.insert(address);
                    }
                    newly_locked_bytes += take;
                    allowance = allowance.saturating_sub(take);
                    // `if take < length` records that only a prefix of this run fit.
                    if take < length {
                        shortfall = Some(format!(
                            "the process's lock limit allows no more of its private pages (limit {limit} bytes, {locked_now} bytes already locked)"
                        ));
                    }
                }
                Err(error) => {
                    // What:     The whole run was refused, so pages are tried one at a time from the start;
                    //           `let mut locked_pages = 0_u64;` counts those the kernel took;
                    //           `let page_count = (take / page) as usize;` is the run's page count.
                    // Why:      The limit may allow part of the run and refuse the rest.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let lockedPages = 0; const pageCount = take / page;
                    // ```
                    let mut locked_pages = 0_u64;
                    let page_count = (take / page) as usize;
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
                            Ok(()) => {
                                self.locked_addresses.insert(address);
                                locked_pages += 1;
                            }
                            Err(_page_error) => break,
                        }
                    }
                    // What:     `locked_pages * page` is the bytes of this run now locked.
                    // Why:      They count toward this pass's newly locked bytes and the allowance.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const lockedBytes = lockedPages * page; newlyLockedBytes += lockedBytes; allowance -= lockedBytes;
                    // ```
                    let locked_bytes = locked_pages * page;
                    newly_locked_bytes += locked_bytes;
                    allowance = allowance.saturating_sub(locked_bytes);
                    // `shortfall = Some(format!(...))` records the refusal and the bytes held.
                    shortfall = Some(format!(
                        "locking the process's private pages in memory was refused after {locked_bytes} of {take} bytes: {error}"
                    ));
                }
            }
        }
        // What:     `PrivateLockingOutcome { newly_locked_bytes, shortfall }` returns the pass's numbers.
        // Why:      The keeper logs a shortfall once and sums what is held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { newlyLockedBytes, shortfall };
        // ```
        return Ok(PrivateLockingOutcome {
            newly_locked_bytes,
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
