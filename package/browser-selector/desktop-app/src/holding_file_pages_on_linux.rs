//! Holds file pages in memory for a waiting picker server,
//! as Linux does it:
//! reads a request from the pipe on standard input,
//! opens each named file,
//! checks that its device and inode are the ones the server mapped,
//! maps the range read-only and shared,
//! locks it with plain `mlock`,
//! and writes an answer for each range.
//!
//! The helper holds no lock it was not asked for,
//! starts no thread and sets no timer:
//! between requests it sleeps in a read on its pipe.

/// The request and answer records of the conversation with the server.
/// What:
///     `FileRangeToHold` is one range the server asks for;
///     `FileRangeAnswer`,
/// `HoldingOutcome`,
/// `read_request` and `write_answers` are the conversation.
/// Why:
///     The server writes the same format through the crate both programs share.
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
/// Making a file's memory mapping and locking it.
/// What:
///     `rustix::mm` holds `mmap`,
/// `mlock` and `munmap`;
///     the sibling `std::fs::read` copies the file's bytes into a heap buffer instead.
/// Why:
///     Locking a read-only mapping of the file's own pages is what keeps them in memory for the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: the operating system maps the executable file itself.
/// ```
use rustix::mm;
/// The size of one memory page.
/// What:
///     `rustix::param::page_size` reads the kernel's page size in bytes.
/// Why:
///     The lock limit and every range are counted in whole pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `os.constants` has no page size.
/// ```
use rustix::param::page_size;
/// An owned text of the operating system.
/// What:
///     `OsString` is text which need not be valid Unicode.
///     Its sibling `String` is UTF-8 text.
/// Why:
///     A path arrives as bytes and becomes an operating system path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// An open file.
/// What:
///     `File` is a file this value owns and closes when it goes out of use.
/// Why:
///     The range is mapped from an open file,
/// which can then be closed while the mapping stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;
/// The standard library's input and output failures.
/// What:
///     `io::Result` is "a value,
/// or why the conversation failed".
/// Why:
///     Reading the pipe and writing an answer can fail.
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
///     The helper compares the opened file's device and inode with the server's mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::os::unix::fs::MetadataExt;
/// The method that flushes a stream.
/// What:
///     `Write` is the standard trait with `flush` and `write_all`.
/// Why:
///     An answer must leave the helper before the server reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A write to a pipe is not buffered without asking.
/// ```
use std::io::Write;
/// Turning bytes into an operating system string.
/// What:
///     `OsStringExt` adds `from_vec`,
/// which takes bytes as a path's text.
/// Why:
///     The request carries a path as the operating system's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `Buffer` to a string with the file system's encoding.
/// ```
use std::os::unix::ffi::OsStringExt;
/// Where a file stands.
/// What:
///     `PathBuf` is a path this value owns.
///     Its sibling `&Path` only borrows one.
/// Why:
///     `File::open` takes a path to open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;

/// What:
///     One mapping the helper keeps alive so its locked pages stay locked.
///     `address` is where it starts and `length` is its byte length.
/// Why:
///     Locking a mapping and then removing it unlocks its pages;
///     the mapping must outlive every request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldMapping = { address: number; length: number };
/// ```
struct HeldMapping {
    /// The numeric address `mmap` answered.
    address: usize,
    /// The mapping's length in bytes.
    length: usize,
}

/// What:
///     What the helper holds and what its lock limit allows.
///     `limit` is the soft `RLIMIT_MEMLOCK` in bytes;
///     `locked_total` is the bytes this helper locked so far;
///     `mappings` keeps every mapping whose pages are locked.
/// Why:
///     The lock limit counts for this process alone,
///     and each helper holds up to its own limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HelperState = { limit: number; lockedTotal: number; mappings: HeldMapping[] };
/// ```
struct HelperState {
    /// The soft `RLIMIT_MEMLOCK` in bytes,
    /// or `u64::MAX` when it is unlimited.
    limit: u64,
    /// The bytes this helper has locked.
    locked_total: u64,
    /// The mappings whose pages are locked.
    mappings: Vec<HeldMapping>,
}

/// What:
///     Reads the pipe until it closes and answers each request.
///     Returns success when the server closed the pipe before a request.
/// Why:
///     This is the helper's whole life.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(): void;
/// ```
pub(crate) fn run() -> io::Result<()> {
    // What:     `io::stdin()` is this program's standard input; `.lock()` claims it for reading alone.
    // Why:      The server's requests arrive there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdin = process.stdin;
    // ```
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    // `io::stdout()` is standard output; `.lock()` claims it for writing alone.
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    // `lock_limit_bytes()` reads `RLIMIT_MEMLOCK` with `getrlimit`.
    let limit = lock_limit_bytes();
    // `HelperState { ... }` starts with nothing locked and no mappings.
    let mut state = HelperState {
        limit,
        locked_total: 0,
        mappings: Vec::new(),
    };
    // What:     `loop { ... }` repeats until a `return`.
    // Why:      One helper answers every pass the server makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { ... }
    // ```
    loop {
        // What:     `match conversation::read_request(&mut reader)` takes `Ok(Some(ranges))` for a request,
        //           `Ok(None)` for the pipe's clean end, and `Err(error)` for a broken request.
        //           `&mut reader` lends the reader to be changed.
        // Why:      The pipe's end is when the server ended, however it ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let request; try { request = readRequest(reader); } catch (error) { throw error; }
        // if (request === undefined) return;
        // ```
        let request = match conversation::read_request(&mut reader) {
            Ok(Some(ranges)) => ranges,
            Ok(None) => return Ok(()),
            Err(error) => return Err(error),
        };
        // `state.hold(&request)` locks what it may for each range and answers each.
        let answers = state.hold(&request);
        // What:     `conversation::write_answers(&mut writer, &answers)` writes the answers; a broken pipe
        //           means the server ended, which is a clean end for this helper.
        // Why:      The server reads the answers from its end of the pipe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { writeAnswers(writer, answers); } catch (error) { if (error.code === 'EPIPE') return; throw error; }
        // ```
        match conversation::write_answers(&mut writer, &answers) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => return Ok(()),
            Err(error) => return Err(error),
        }
        // What:     `writer.flush()?` sends every buffered byte to the pipe; `?` returns a failure at once.
        // Why:      The server waits for the answer before it records what is held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writer.flush();
        // ```
        writer.flush()?;
    }
}

/// What:
///     Reads this process's soft `RLIMIT_MEMLOCK` with `getrlimit`,
///     answering `u64::MAX` when it is unlimited.
/// Why:
///     Each helper may lock up to its own process limit,
///     which Linux reads with `getrlimit`.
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
    //           limit; it is unsafe because it is a C call, and `&mut limit` lends the record to fill.
    // Why:      The helper must know how many bytes its process may lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = getrlimit(RLIMIT_MEMLOCK, limit);
    // ```
    let answered = unsafe { libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut limit) };
    // What:     `if answered != 0 { return 0; }` treats a failure as no allowance; `if limit.rlim_cur ==
    //           libc::RLIM_INFINITY { return u64::MAX; }` treats the kernel's infinite value as unlimited.
    // Why:      Both are the safe answers for a failed or unlimited limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answered !== 0) return 0; if (limit.soft === RLIM_INFINITY) return Number.MAX_SAFE_INTEGER;
    // ```
    if answered != 0 {
        return 0;
    }
    if limit.rlim_cur == libc::RLIM_INFINITY {
        return u64::MAX;
    }
    // `limit.rlim_cur as u64` views the soft limit as an unsigned 64-bit number.
    return limit.rlim_cur as u64;
}

/// What:
///     How the helper holds one requested file range and answers for it.
/// Why:
///     One function keeps the open,
///     the identity check,
///     the map and the lock in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HelperState { holdOne(range: FileRangeToHold): FileRangeAnswer; hold(ranges: FileRangeToHold[]): FileRangeAnswer[]; }
/// ```
impl HelperState {
    /// What:
    ///     Holds what it may of every range in `ranges` and answers each in the same order.
    ///     `&[FileRangeToHold]` lends the list the request holds.
    /// Why:
    ///     The server sends many ranges in one request and reads one answer for each.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hold(ranges: FileRangeToHold[]): FileRangeAnswer[];
    /// ```
    fn hold(
        &mut self,
        ranges: &[FileRangeToHold],
    ) -> Vec<FileRangeAnswer> {
        // What:     `Vec::with_capacity(ranges.len())` reserves room for one answer per range.
        // Why:      The answers come out in the request's order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answers = [];
        // ```
        let mut answers = Vec::with_capacity(ranges.len());
        // `for range in ranges` visits each range in order.
        for range in ranges {
            // What:     `self.hold_one(range)` holds one range; `answers.push(...)` appends its answer.
            //           `&mut self` gives the call the right to change what the helper holds.
            // Why:      The request's ranges come one after another.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const range of ranges) answers.push(this.holdOne(range));
            // ```
            answers.push(self.hold_one(range));
        }
        // `answers` is the tail expression, returned to the caller.
        return answers;
    }

    /// What:
    ///     Opens the range's file,
    ///     checks its device and inode against the server's,
    ///     maps the range read-only and shared,
    ///     and locks as much as the lock limit allows.
    ///     `range` is the range and its file's name.
    /// Why:
    ///     A file replaced on disk must not have another file's pages locked under its old name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holdOne(range: FileRangeToHold): FileRangeAnswer;
    /// ```
    fn hold_one(
        &mut self,
        range: &FileRangeToHold,
    ) -> FileRangeAnswer {
        // What:     This temporary red-run line makes the helper hold nothing, for the red evidence without
        //           the helpers; it is restored by the next commit.
        // Why:      The test must fail with many major faults when no helper holds file pages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { heldBytes: 0, outcome: 'not-held-file-changed', reason: 'red run without helpers holding file pages' };
        // ```
        return FileRangeAnswer {
            held_bytes: 0,
            outcome: HoldingOutcome::NotHeldFileChanged,
            reason: String::from("red run without helpers holding file pages"),
        };
        // What:     `OsString::from_vec(range.path.clone())` turns the path's bytes into operating system
        //           text; `.into()` makes a `PathBuf`; `.clone()` copies the bytes out of the borrowed range.
        // Why:      Opening a file takes a path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = Buffer.from(range.path);
        // ```
        let path = PathBuf::from(OsString::from_vec(range.path.clone()));
        // What:     `File::open(&path)` opens the file for reading; `match` on the `Result` takes `Ok(file)` or
        //           `Err(error)`, and `&path` lends the path.
        // Why:      A missing file is a reason to answer that nothing was held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let file; try { file = openSync(path, 'r'); } catch (error) { return { heldBytes: 0, outcome: 'not-held-file-changed', reason: `could not be opened: ${error.message}` }; }
        // ```
        let file = match File::open(&path) {
            Ok(file) => file,
            Err(error) => {
                // `FileRangeAnswer { ... }` is the tail expression of this failure branch.
                return FileRangeAnswer {
                    held_bytes: 0,
                    outcome: HoldingOutcome::NotHeldFileChanged,
                    reason: format!("the file could not be opened: {error}"),
                };
            }
        };
        // What:     `.metadata()` asks the open file for its metadata; `Err(error)` answers the failure branch.
        // Why:      Its device, inode and length decide whether and how much to lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let metadata; try { metadata = fstatSync(file); } catch (error) { return { heldBytes: 0, outcome: 'not-held-file-changed', reason: ... }; }
        // ```
        let metadata = match file.metadata() {
            Ok(metadata) => metadata,
            Err(error) => {
                return FileRangeAnswer {
                    held_bytes: 0,
                    outcome: HoldingOutcome::NotHeldFileChanged,
                    reason: format!("the file's details could not be read: {error}"),
                };
            }
        };
        // What:     `metadata.dev() == range.device && metadata.ino() == range.inode` checks that the file at
        //           the path is the very file the server mapped; `&&` is "and".
        // Why:      An update replaces a library with another inode, so its old pages must be left out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (metadata.dev !== range.device || metadata.ino !== range.inode) return { heldBytes: 0, outcome: 'not-held-file-changed', reason: ... };
        // ```
        if metadata.dev() != range.device || metadata.ino() != range.inode {
            // What:     The answer names the file's device and inode and the ones the server mapped.
            // Why:      A person reading the server's log learns which file was replaced.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { heldBytes: 0, outcome: 'not-held-file-changed', reason: `the file is not the one the server mapped (device ${metadata.dev} inode ${metadata.ino}, not device ${range.device} inode ${range.inode})` };
            // ```
            return FileRangeAnswer {
                held_bytes: 0,
                outcome: HoldingOutcome::NotHeldFileChanged,
                reason: format!(
                    "the file is not the one the server mapped (device {} inode {}, not device {} inode {})",
                    metadata.dev(),
                    metadata.ino(),
                    range.device,
                    range.inode
                ),
            };
        }
        // What:     `range.offset.checked_add(range.length)` adds the range's end without wrapping; `match` on
        //           the `Option` takes `Some(end)` or `None` for an impossible sum.
        // Why:      A range past the file's end must not be mapped, lest a page fault hit beyond it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = range.offset + range.length;
        // ```
        let end = match range.offset.checked_add(range.length) {
            Some(end) => end,
            None => {
                return FileRangeAnswer {
                    held_bytes: 0,
                    outcome: HoldingOutcome::NotHeldFileChanged,
                    reason: String::from("the range's end is beyond what a number can hold"),
                };
            }
        };
        // What:     `page_size() as u64` is one page's byte length as a 64-bit number;
        //           `metadata.len().div_ceil(page_size_bytes) * page_size_bytes` rounds the file's length up
        //           to whole pages.
        // Why:      A file's last mapping covers its last partial page, whose end lies past the file's length;
        //           that page is still a file page the mapper can hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = pageSizeBytes(); const filePagesEnd = Math.ceil(metadata.size / page) * page;
        // ```
        let page_size_bytes = page_size() as u64;
        let file_pages_end = metadata.len().div_ceil(page_size_bytes) * page_size_bytes;
        // `if end > file_pages_end` checks the range lies within the file's own pages.
        if end > file_pages_end {
            return FileRangeAnswer {
                held_bytes: 0,
                outcome: HoldingOutcome::NotHeldFileChanged,
                reason: format!(
                    "the file is {} bytes long, shorter than the range's end at {end}",
                    metadata.len()
                ),
            };
        }
        // What:     `if range.length == 0` answers success for an empty range.
        // Why:      Nothing has to be mapped or locked for zero bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (range.length === 0) return { heldBytes: 0, outcome: 'held-all', reason: '' };
        // ```
        if range.length == 0 {
            return FileRangeAnswer {
                held_bytes: 0,
                outcome: HoldingOutcome::HeldAll,
                reason: String::new(),
            };
        }
        // What:     `if self.limit == u64::MAX` takes the unlimited branch; otherwise `self.limit -
        //           self.locked_total` is left, rounded down to whole pages.
        // Why:      The helper locks whole pages up to its remaining limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const room = this.limit === Number.MAX_SAFE_INTEGER ? range.length : Math.floor((this.limit - this.lockedTotal) / page) * page;
        // ```
        let room = if self.limit == u64::MAX {
            range.length
        } else {
            let left = self.limit.saturating_sub(self.locked_total);
            (left / page_size_bytes).saturating_mul(page_size_bytes)
        };
        // `let lock_length = std::cmp::min(range.length, room);` is how many bytes of the range this helper
        // can try to lock now.
        let lock_length = std::cmp::min(range.length, room);
        // What:     `if lock_length == 0` answers that the limit is reached and nothing was held.
        // Why:      The server then starts another helper for the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (lock_length === 0) return { heldBytes: 0, outcome: 'held-less-lock-refused', reason: `the helper's lock limit of ${this.limit} bytes is reached` };
        // ```
        if lock_length == 0 {
            return FileRangeAnswer {
                held_bytes: 0,
                outcome: HoldingOutcome::HeldLessLockRefused,
                reason: format!("the helper's lock limit of {} bytes is reached", self.limit),
            };
        }
        // What:     `unsafe { mm::mmap(null_mut(), lock_length as usize, ProtFlags::READ, MapFlags::SHARED,
        //           &file, range.offset) }` maps the range read-only and shared from the open file at its file
        //           offset; it is unsafe because it returns a raw address. `match` on the `Result` takes the
        //           address or the failure.
        // Why:      A shared read-only mapping is the file's own pages, the same pages the server mapped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let address; try { address = mmap(null, lock_length, PROT_READ, MAP_SHARED, file, range.offset); } catch (error) { return { heldBytes: 0, outcome: 'not-held-file-changed', reason: `the range could not be mapped: ${error.message}` }; }
        // ```
        let address = match unsafe {
            mm::mmap(
                std::ptr::null_mut(),
                lock_length as usize,
                mm::ProtFlags::READ,
                mm::MapFlags::SHARED,
                &file,
                range.offset,
            )
        } {
            Ok(address) => address,
            Err(error) => {
                return FileRangeAnswer {
                    held_bytes: 0,
                    outcome: HoldingOutcome::NotHeldFileChanged,
                    reason: format!("the range could not be mapped: {error}"),
                };
            }
        };
        // What:     `drop(file)` closes the open file now; the mapping keeps the file's pages alive without it.
        // Why:      A helper needs no open file for each mapping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // closeSync(file);
        // ```
        drop(file);
        // What:     `unsafe { mm::mlock(address, lock_length as usize) }` locks the mapped pages with plain
        //           `mlock`; it is unsafe because it takes a raw address. `match` on the `Result` takes success
        //           or the kernel's refusal.
        // Why:      Plain `mlock` touches every page and locks it, where `MLOCK_ONFAULT` would lock none it had
        //           not touched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let locked; try { mlock(address, lock_length); locked = true; } catch (error) { locked = false; }
        // ```
        match unsafe { mm::mlock(address, lock_length as usize) } {
            Ok(()) => {
                // What:     Records the locked bytes and keeps the mapping alive; both are what the helper
                //           holds for the rest of its life.
                // Why:      The server's next window touches these file pages, so they must stay locked.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.lockedTotal += lock_length; this.mappings.push({ address, length: lock_length });
                // ```
                self.locked_total += lock_length;
                self.mappings.push(HeldMapping {
                    address: address as usize,
                    length: lock_length as usize,
                });
                // `if lock_length < range.length` answers that the limit held fewer bytes; otherwise all held.
                if lock_length < range.length {
                    return FileRangeAnswer {
                        held_bytes: lock_length,
                        outcome: HoldingOutcome::HeldLessLockRefused,
                        reason: format!(
                            "the helper's lock limit holds {lock_length} of the {} bytes asked for",
                            range.length
                        ),
                    };
                }
                return FileRangeAnswer {
                    held_bytes: lock_length,
                    outcome: HoldingOutcome::HeldAll,
                    reason: String::new(),
                };
            }
            Err(error) => {
                // What:     The whole range was refused, so pages are tried one at a time from the start;
                //           `locked_pages` counts those the kernel took and `first_refusal` keeps the first
                //           failure. `(lock_length / page_size_bytes) as usize` is the page count.
                // Why:      The kernel may allow part of the range and refuse the rest when the limit is near.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let lockedPages = 0; let firstRefusal = error;
                // const pages = lock_length / page;
                // for (let index = 0; index < pages; index++) { try { mlock(address + index * page, page); lockedPages++; } catch (pageError) { firstRefusal = pageError; break; } }
                // ```
                let mut locked_pages = 0_u64;
                let page_count = (lock_length / page_size_bytes) as usize;
                // `for index in 0..page_count` visits each page of the range in order.
                for index in 0..page_count {
                    // What:     `(address as usize) + index * page_size_bytes as usize` is the page's address;
                    //           `mm::mlock(... as *mut c_void, page_size_bytes as usize)` tries that one page.
                    // Why:      Each page that succeeds is held.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const pageAddress = address + index * page;
                    // ```
                    let page_address = (address as usize) + index * page_size_bytes as usize;
                    // `match` takes `Ok(())` for a locked page or `Err` for the refusal that ends the walk.
                    match unsafe { mm::mlock(page_address as *mut std::ffi::c_void, page_size_bytes as usize) } {
                        Ok(()) => locked_pages += 1,
                        Err(_page_error) => break,
                    }
                }
                // What:     `locked_pages * page_size_bytes` is the bytes actually locked;
                //           `if locked_bytes > 0` keeps the mapping and the bytes, else removes the mapping.
                // Why:      A mapping with no locked page must not stay.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const lockedBytes = lockedPages * page;
                // if (lockedBytes > 0) { this.lockedTotal += lockedBytes; this.mappings.push({ address, length: lock_length }); } else { munmap(address, lock_length); }
                // ```
                let locked_bytes = locked_pages * page_size_bytes;
                if locked_bytes > 0 {
                    self.locked_total += locked_bytes;
                    self.mappings.push(HeldMapping {
                        address: address as usize,
                        length: lock_length as usize,
                    });
                } else {
                    // `let _ = unsafe { mm::munmap(address, lock_length as usize) };` discards the answer; the refusal
                    // is the reason returned.
                    let _ = unsafe { mm::munmap(address, lock_length as usize) };
                }
                // `FileRangeAnswer { ... }` tells the server how many bytes were held and why fewer were.
                return FileRangeAnswer {
                    held_bytes: locked_bytes,
                    outcome: HoldingOutcome::HeldLessLockRefused,
                    reason: format!(
                        "locking {locked_bytes} of the {lock_length} bytes in memory was refused: {error}"
                    ),
                };
            }
        }
    }
}

/// What:
///     Removes the helper's mappings when it ends,
///     so its locked pages are released.
/// Why:
///     Every mapping must be removed by the program that made it before it exits;
///     the operating system would do it anyway,
///     and removing them keeps the helper's own cleanup complete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { for (const mapping of this.mappings) munmap(mapping.address, mapping.length); }
/// ```
impl Drop for HelperState {
    /// What:
    ///     Removes every mapping in `self.mappings`.
    /// Why:
    ///     The helper leaves nothing locked behind it.
    fn drop(&mut self) {
        // `for mapping in &self.mappings` visits each held mapping.
        for mapping in &self.mappings {
            // What:     `unsafe { mm::munmap(mapping.address as *mut c_void, mapping.length) }` removes the
            //           mapping; it is unsafe because the address is raw. `let _` discards the answer.
            // Why:      The mapping's locked pages can then leave memory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // munmap(mapping.address, mapping.length);
            // ```
            let _ = unsafe { mm::munmap(mapping.address as *mut std::ffi::c_void, mapping.length) };
        }
    }
}
