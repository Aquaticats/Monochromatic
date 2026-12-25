//! Finds the pages a picker window touched and marks the server's mappings for tracking them.
//!
//! The kernel reports `Referenced` bytes for each virtual memory area,
//! not for each page.
//! To learn which pages a window touched,
//! the keeper first splits each candidate mapping into small areas
//! by alternating `MADV_DONTDUMP` and `MADV_DODUMP` page by page,
//! then asks the kernel to clear its accessed bits before a window opens,
//! and finally reads `Referenced` and `/proc/self/pagemap` after the window closes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as tracking from './tracking_pages_on_linux.ts';
//! ```

/// A raw C pointer for `madvise`.
/// What:
///     `c_void` is C's untyped pointer target.
/// Why:
///     `madvise` names an address as a raw pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a numeric address.
/// ```
use std::ffi::c_void;
/// An open file.
/// What:
///     `File` owns an open file and closes it when the value goes out of use.
/// Why:
///     The keeper reads `/proc/self/pagemap` while scanning a window's pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;
/// The standard library's input and output failures.
/// What:
///     `io::Result` carries a value or the reason an operation failed.
/// Why:
///     `/proc` reads and page advice can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// Reading at an offset in a file.
/// What:
///     `FileExt::read_exact_at` reads bytes from a file at a position without moving the cursor.
/// Why:
///     `/proc/self/pagemap` is addressed by the page's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSync } from 'node:fs';
/// ```
use std::os::unix::fs::FileExt;
/// File metadata on Unix.
/// What:
///     `MetadataExt` gives a file's `dev` and `ino`.
/// Why:
///     The keeper identifies the server program and the client file by device and inode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::os::unix::fs::MetadataExt;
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
/// The client program's file name beside the server.
/// What:
///     `CLIENT_PROGRAM_NAME` is the shared constant naming that file.
/// Why:
///     The client file is locked by its own keeper and skipped here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLIENT_PROGRAM_NAME } from './client_file_kept_in_memory_on_linux.ts';
/// ```
use crate::client_file_kept_in_memory::CLIENT_PROGRAM_NAME;
/// The kernel's page size and Linux's memory advice calls.
/// What:
///     `rustix::param::page_size` answers the page size in bytes;
///     `rustix::mm::madvise` changes a mapping's advice.
/// Why:
///     Splitting is done in whole pages and marks areas with `MADV_DONTDUMP` and `MADV_DODUMP`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `madvise(MADV_DONTDUMP)`.
/// ```
use rustix::mm;
/// The advice values for splitting a mapping.
/// What:
///     `Advice` names the Linux `madvise` advice values.
/// Why:
///     Alternating two harmless advice values creates area boundaries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: an enum of `madvise` values.
/// ```
use rustix::mm::Advice;
/// The errors of the safe Linux system-call library.
/// What:
///     `Errno` names one kernel failure by its number.
/// Why:
///     A special mapping refuses `MADV_DODUMP` with `EINVAL`,
/// and that mapping is simply skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `error.code === 'EINVAL'`.
/// ```
use rustix::io::Errno;
/// The kernel's page size.
/// What:
///     `page_size()` answers the page size in bytes.
/// Why:
///     Mapping addresses and page counts are computed in pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `os.constants` has no page size.
/// ```
use rustix::param::page_size;

/// What:
///     The identity of one page in the file or anonymous mapping that holds it.
///     `device` and `inode` identify the file;
///     `offset_page` is the page's file offset in pages.
///     An anonymous page has zeros in all three.
/// Why:
///     A replaced library or file changes the identity,
///     so a remembered address no longer names the page that was touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PageIdentity = { device: number; inode: number; offsetPage: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PageIdentity {
    /// Device of the mapped file,
    /// zero for anonymous memory.
    pub(crate) device: u64,
    /// Inode of the mapped file,
    /// zero for anonymous memory.
    pub(crate) inode: u64,
    /// The page's offset in its file,
    /// zero for anonymous memory.
    pub(crate) offset_page: u64,
}

/// What:
///     One page a window touched,
///     with its priority and identity.
/// Why:
///     The keeper decides whether to lock it and remembers what it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TouchedPage = { address: number; priority: number; identity: PageIdentity };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct TouchedPage {
    /// The page's address in bytes.
    pub(crate) address: u64,
    /// Lower numbers are kept before higher numbers.
    pub(crate) priority: u8,
    /// The identity of the file or anonymous mapping that holds it.
    pub(crate) identity: PageIdentity,
}

/// What:
///     The largest file mapping the keeper tracks for a window,
///     64 MiB.
/// Why:
///     The built server program is the largest file a window reads
///     (28,381,360 bytes in the README's measurement),
///     and a larger mapping would create too many tracked areas for the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_FILE_MAPPING_BYTES = 64 * 1024 * 1024;
/// ```
const MAX_FILE_MAPPING_BYTES: u64 = 64 * 1024 * 1024;

/// What:
///     The largest anonymous private mapping the keeper tracks,
///     4 MiB.
/// Why:
///     The measured private resident set after a window was 1,816 kB
///     (the measurement page "What the second window touches"),
///     while a thread stack is 8 MiB and is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_ANONYMOUS_MAPPING_BYTES = 4 * 1024 * 1024;
/// ```
const MAX_ANONYMOUS_MAPPING_BYTES: u64 = 4 * 1024 * 1024;

/// What:
///     The device and inode of the server program and the client file beside it.
///     `&Path` is the server's path lent to read.
/// Why:
///     The server's own pages are kept first,
///     and the client's file belongs to the client file keeper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFiles(serverPath: string): ProgramFiles;
/// ```
pub(crate) fn program_files(server_path: &Path) -> io::Result<super::reading_and_choosing_pages::ProgramFiles> {
    // What:     `std::fs::metadata(server_path)?` reads the server file's metadata or returns its failure;
    //           `.dev()` and `.ino()` are its device and inode.
    // Why:      The server was started as this file and its mappings carry these numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = statSync(serverPath);
    // ```
    let metadata = std::fs::metadata(server_path)?;
    let server_device = metadata.dev();
    let server_inode = metadata.ino();
    // What:     `.with_file_name(CLIENT_PROGRAM_NAME)` puts the client's name in the server's folder;
    //           `let Ok(client_metadata) = ... else { ... }` reads its metadata when it exists.
    // Why:      A server without a client file still runs; the client file is absent in some tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clientPath = join(dirname(serverPath), CLIENT_PROGRAM_NAME);
    // let clientMetadata; try { clientMetadata = statSync(clientPath); } catch { clientMetadata = undefined; }
    // ```
    let client_path = server_path.with_file_name(CLIENT_PROGRAM_NAME);
    let client_metadata = std::fs::metadata(&client_path).ok();
    // What:     `match client_metadata` takes the device and inode or zeroes when it is absent.
    // Why:      A mapping with zero device and inode is never the client file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clientDevice = clientMetadata ? clientMetadata.dev : 0; const clientInode = clientMetadata ? clientMetadata.ino : 0;
    // ```
    let (client_device, client_inode) = match client_metadata {
        Some(client) => (client.dev(), client.ino()),
        None => (0, 0),
    };
    // `Ok(ProgramFiles { ... })` returns the four numbers.
    return Ok(super::reading_and_choosing_pages::ProgramFiles {
        program_device: server_device,
        program_inode: server_inode,
        client_device,
        client_inode,
    });
}

/// What:
///     Whether a mapping is part of the server program's own file,
///     and its priority number otherwise.
///     `mapping` and `files` are lent to read.
/// Why:
///     A file page nothing else holds is kept before a private page,
///     and a kept library is not tracked at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidatePriority(mapping: Mapping, files: ProgramFiles): number | undefined {
///   if (!mapping.permissions.includes('r')) return undefined;
///   if (mapping.path.startsWith('/')) {
///     if (mapping.path.startsWith('/dev/') || mapping.path.startsWith('/proc/') || mapping.path.startsWith('/sys/')) return undefined;
///     if (isHeldByOtherPrograms(mapping.path)) return undefined;
///     if (mapping.end - mapping.start > MAX_FILE_MAPPING_BYTES) return undefined;
///     if (isClientFile(mapping, files)) return undefined;
///     if (mapping.inode !== 0 && mapping.inode === files.programInode && mapping.device === files.programDevice) return 0;
///     return 2;
///   }
///   if (!mapping.permissions.endsWith('p')) return undefined;
///   if (mapping.path.startsWith('[vdso]') || mapping.path.startsWith('[vvar]') || mapping.path.startsWith('[vsyscall]') || mapping.path.startsWith('[uprobes]')) return undefined;
///   if (mapping.end - mapping.start > MAX_ANONYMOUS_MAPPING_BYTES) return undefined;
///   return 1;
/// }
/// ```
pub(crate) fn candidate_priority(
    mapping: &super::reading_and_choosing_pages::Mapping,
    files: &super::reading_and_choosing_pages::ProgramFiles,
) -> Option<u8> {
    // What:     `if !mapping.permissions.contains('r') { return None; }` keeps only readable mappings.
    // Why:      A non-readable guard page cannot hold a window's text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!mapping.permissions.includes('r')) return undefined;
    // ```
    if !mapping.permissions.contains('r') {
        return None;
    }
    // What:     `if mapping.path.starts_with('/')` takes a file mapping; its sibling branch reads anonymous
    //           memory.
    // Why:      File pages are the ones read back from storage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mapping.path.startsWith('/')) { ... } else { ... }
    // ```
    if mapping.path.starts_with('/') {
        // `if mapping.path.starts_with("/dev/") || ... { return None; }` skips device, proc and sys files.
        if mapping.path.starts_with("/dev/")
            || mapping.path.starts_with("/proc/")
            || mapping.path.starts_with("/sys/")
        {
            return None;
        }
        // What:     `if super::...::is_held_by_other_programs(&mapping.path) { return None; }` skips libc and GLib.
        // Why:      The desktop's other programs keep them in use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isHeldByOtherPrograms(mapping.path)) return undefined;
        // ```
        if super::reading_and_choosing_pages::is_held_by_other_programs(&mapping.path) {
            return None;
        }
        // What:     `if mapping.end - mapping.start > MAX_FILE_MAPPING_BYTES { return None; }` skips huge files;
        //           `if is_client_file(...) { return None; }` skips the client file held by its own keeper.
        // Why:      Neither is one a window touches through this tracker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (mapping.end - mapping.start > MAX_FILE_MAPPING_BYTES) return undefined;
        // if (isClientFile(mapping, files)) return undefined;
        // ```
        if mapping.end - mapping.start > MAX_FILE_MAPPING_BYTES {
            return None;
        }
        if super::reading_and_choosing_pages::is_client_file(mapping, files) {
            return None;
        }
        // What:     `if mapping.inode != 0 && ... { return Some(0); }` marks the server's own file first;
        //           `Some(1)` marks an anonymous page second; `Some(2)` marks other file pages last.
        // Why:      The server's own file is largest,
        //           and one swapped anonymous page costs more major faults than a file page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (mapping.inode !== 0 && mapping.inode === files.programInode && mapping.device === files.programDevice) return 0;
        // return 2;
        // ```
        if mapping.inode != 0
            && mapping.inode == files.program_inode
            && mapping.device == files.program_device
        {
            return Some(0);
        }
        return Some(2);
    }
    // What:     `if !mapping.permissions.ends_with('p') { return None; }` keeps private anonymous mappings only.
    // Why:      Shared anonymous mappings are window buffers or another process's shared memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!mapping.permissions.endsWith('p')) return undefined;
    // ```
    if !mapping.permissions.ends_with('p') {
        return None;
    }
    // What:     `if mapping.path.starts_with("[vdso]") || ... { return None; }` skips kernel-provided mappings.
    // Why:      They cannot be locked and are not read from storage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mapping.path.startsWith('[vdso]') || mapping.path.startsWith('[vvar]') || mapping.path.startsWith('[vsyscall]') || mapping.path.startsWith('[uprobes]')) return undefined;
    // ```
    if mapping.path.starts_with("[vdso]")
        || mapping.path.starts_with("[vvar]")
        || mapping.path.starts_with("[vsyscall]")
        || mapping.path.starts_with("[uprobes]")
    {
        return None;
    }
    // What:     `if mapping.end - mapping.start > MAX_ANONYMOUS_MAPPING_BYTES { return None; }` skips thread stacks.
    // Why:      The measured private set is smaller than this bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mapping.end - mapping.start > MAX_ANONYMOUS_MAPPING_BYTES) return undefined;
    // ```
    if mapping.end - mapping.start > MAX_ANONYMOUS_MAPPING_BYTES {
        return None;
    }
    // `Some(1)` marks an anonymous page, kept after the server's own file and before other files.
    return Some(1);
}

/// What:
///     The identity of `address` as a page of `mapping`.
///     `page_size` is one page's byte length.
/// Why:
///     The file offset of a page does not change when its mapping is split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pageIdentity(mapping: Mapping, address: number, pageSize: number): PageIdentity;
/// ```
pub(crate) fn page_identity(
    mapping: &super::reading_and_choosing_pages::Mapping,
    address: u64,
    page_size_bytes: u64,
) -> PageIdentity {
    // What:     `if !mapping.path.starts_with('/') { return PageIdentity { device: 0, inode: 0, offset_page: 0 }; }`
    //           gives anonymous pages an all-zero identity.
    // Why:      Anonymous memory has no file offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!mapping.path.startsWith('/')) return { device: 0, inode: 0, offsetPage: 0 };
    // ```
    if !mapping.path.starts_with('/') {
        return PageIdentity {
            device: 0,
            inode: 0,
            offset_page: 0,
        };
    }
    // What:     `let file_offset = mapping.offset + (address - mapping.start);` is the byte offset in the file;
    //           `file_offset / page_size_bytes` turns it into a page number.
    // Why:      A replaced file has a new inode, so its old page identities no longer match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileOffset = mapping.offset + (address - mapping.start); return { device: mapping.device, inode: mapping.inode, offsetPage: fileOffset / pageSize };
    // ```
    let file_offset = mapping.offset + (address - mapping.start);
    return PageIdentity {
        device: mapping.device,
        inode: mapping.inode,
        offset_page: file_offset / page_size_bytes,
    };
}

/// What:
///     Split each candidate mapping larger than a tracked chunk into chunks,
///     marking odd and even chunks with opposite dump advice so the kernel keeps them as separate areas.
///     `files` identifies the program file.
/// Why:
///     The kernel reports `Referenced` and `Locked` per area,
///     and splitting lets the keeper choose single pages instead of whole mappings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitCandidateMappings(files: ProgramFiles): void;
/// ```
pub(crate) fn split_candidate_mappings(
    files: &super::reading_and_choosing_pages::ProgramFiles,
) -> io::Result<()> {
    // What:     `super::...::read_maps("/proc/self/maps")?` reads the current mapping list or returns failure.
    // Why:      Each mapping's size decides whether it needs splitting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mappings = readMaps('/proc/self/maps');
    // ```
    let mappings = super::reading_and_choosing_pages::read_maps("/proc/self/maps")?;
    // `let page = page_size() as u64;` is one page's byte length.
    let page = page_size() as u64;
    // What:     `let mut first_error: Option<io::Error> = None;` keeps the first failure while later mappings are
    //           still tried; `for mapping in mappings.iter()` visits each mapping.
    // Why:      One unsplittable mapping must not stop the others from being tracked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let firstError; for (const mapping of mappings) { ... }
    // ```
    let mut first_error: Option<io::Error> = None;
    for mapping in mappings.iter() {
        // What:     `if candidate_priority(mapping, files).is_none() { continue; }` skips mappings this tracker
        //           does not use; `if mapping.end - mapping.start <= page { continue; }` skips one-page areas.
        // Why:      A one-page area is already reported as one page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (candidatePriority(mapping, files) === undefined) continue;
        // if (mapping.end - mapping.start <= page) continue;
        // ```
        if candidate_priority(mapping, files).is_none() {
            continue;
        }
        if mapping.end - mapping.start <= page {
            continue;
        }
        // What:     `let mut start = mapping.start; let mut index = 0;` starts the walk at the mapping's first
        //           address; `while start < mapping.end` covers it in chunks.
        // Why:      Each chunk gets alternating advice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let start = mapping.start; let index = 0; while (start < mapping.end) { ... }
        // ```
        let mut start = mapping.start;
        let mut index = 0_usize;
        while start < mapping.end {
            // `let end = std::cmp::min(start + page, mapping.end);` is the page's last address.
            let end = std::cmp::min(start + page, mapping.end);
            // What:     `let advice = if index % 2 == 0 { Advice::LinuxDontDump } else { Advice::LinuxDoDump };`
            //           picks opposite advice for neighboring chunks.
            // Why:      Adjacent areas with different flags cannot merge back into one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const advice = index % 2 === 0 ? MADV_DONTDUMP : MADV_DODUMP;
            // ```
            let advice = if index % 2 == 0 {
                Advice::LinuxDontDump
            } else {
                Advice::LinuxDoDump
            };
            // What:     `unsafe { mm::madvise(start as *mut c_void, (end - start) as usize, advice) }` applies the
            //           advice to the chunk; it is unsafe because the address is raw. `if let Err(error) = ...`
            //           records the first failure.
            // Why:      The kernel splits the mapping at each chunk boundary.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { madvise(start, end - start, advice); } catch (error) { if (!firstError) firstError = error; }
            // ```
            if let Err(error) = unsafe {
                mm::madvise(
                    start as *mut c_void,
                    (end - start) as usize,
                    advice,
                )
            } && error != Errno::INVAL
                && first_error.is_none()
            {
                let converted: io::Error = error.into();
                first_error = Some(converted);
            }
            start = end;
            index += 1;
        }
    }
    // What:     `if let Some(error) = first_error { return Err(error); }` reports the first failure after all
    //           mappings were tried; `Ok(())` is the success case.
    // Why:      The caller logs the failure once and the server runs on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (firstError) throw firstError;
    // ```
    if let Some(error) = first_error {
        return Err(error);
    }
    return Ok(());
}

/// What:
///     Restore the dump advice of every candidate mapping that `split_candidate_mappings` split.
///     `files` identifies the program file.
/// Why:
///     The split areas are only needed while the scan reads `Referenced`,
///     and the next split gives them fresh alternating advice for the following window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreCandidateMappings(files: ProgramFiles): void;
/// ```
pub(crate) fn restore_candidate_mappings(
    files: &super::reading_and_choosing_pages::ProgramFiles,
) -> io::Result<()> {
    // `let mappings = super::...::read_maps("/proc/self/maps")?;` reads the current areas, including split chunks.
    let mappings = super::reading_and_choosing_pages::read_maps("/proc/self/maps")?;
    // What:     `let mut first_error: Option<io::Error> = None;` keeps the first failure.
    // Why:      One mapping that was replaced meanwhile must not stop the others being restored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let firstError;
    // ```
    let mut first_error: Option<io::Error> = None;
    // `for mapping in mappings.iter()` visits each current area.
    for mapping in mappings.iter() {
        // What:     `candidate_priority(mapping, files).is_none()` skips non-candidate mappings.
        // Why:      Only candidate mappings had their advice changed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (candidatePriority(mapping, files) === undefined) continue;
        // ```
        if candidate_priority(mapping, files).is_none() {
            continue;
        }
        // What:     `unsafe { mm::madvise(mapping.start as *mut c_void, (mapping.end - mapping.start) as usize,
        //           Advice::LinuxDoDump) }` gives the whole range back its ordinary dump advice.
        // Why:      Adjacent areas with the same advice merge back into one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { madvise(mapping.start, mapping.end - mapping.start, MADV_DODUMP); } catch (error) { ... }
        // ```
        if let Err(error) = unsafe {
            mm::madvise(
                mapping.start as *mut c_void,
                (mapping.end - mapping.start) as usize,
                Advice::LinuxDoDump,
            )
        } && error != Errno::INVAL
            && first_error.is_none()
        {
            let converted: io::Error = error.into();
            first_error = Some(converted);
        }
    }
    // `if let Some(error) = first_error { return Err(error); } return Ok(());` reports or succeeds.
    if let Some(error) = first_error {
        return Err(error);
    }
    return Ok(());
}

/// What:
///     The addresses of the present pages in `mapping`.
///     `pagemap` is an open `/proc/self/pagemap`;
///     `page_size_bytes` is one page's length.
/// Why:
///     Only present pages can be locked without reading cold neighbor pages from storage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentPages(mapping: Mapping, pagemap: File, pageSize: number): number[];
/// ```
fn present_pages(
    mapping: &super::reading_and_choosing_pages::Mapping,
    pagemap: &File,
    page_size_bytes: u64,
) -> io::Result<Vec<u64>> {
    // What:     `let first_page = mapping.start / page_size_bytes;` is the page number of the mapping's first
    //           page; `let page_count = ((mapping.end - mapping.start) / page_size_bytes) as usize;` counts them.
    // Why:      `/proc/self/pagemap` has one 8-byte entry per page of the address space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstPage = mapping.start / pageSize; const pageCount = (mapping.end - mapping.start) / pageSize;
    // ```
    let first_page = mapping.start / page_size_bytes;
    let page_count = ((mapping.end - mapping.start) / page_size_bytes) as usize;
    // What:     `let mut raw = vec![0_u8; page_count * 8];` allocates bytes for the entries;
    //           `pagemap.read_exact_at(&mut raw, first_page * 8)?` reads them at that file position.
    // Why:      The present bit is bit 63 of each 8-byte entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = Buffer.alloc(pageCount * 8); pread(pagemap, raw, firstPage * 8);
    // ```
    let mut raw = vec![0_u8; page_count * 8];
    pagemap.read_exact_at(&mut raw, first_page * 8)?;
    // What:     `let mut pages = Vec::new();` holds the addresses; `for index in 0..page_count` visits each entry.
    // Why:      Each set present bit adds one page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pages = []; for (let index = 0; index < pageCount; index++) { ... }
    // ```
    let mut pages = Vec::new();
    for index in 0..page_count {
        // What:     `let start = index * 8;` is the entry's byte offset; `let mut entry_bytes = [0_u8; 8];` is one
        //           entry; `entry_bytes.copy_from_slice(&raw[start..start + 8]);` fills it.
        // Why:      `u64::from_ne_bytes` reads the machine's byte order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entryBytes = raw.subarray(index * 8, index * 8 + 8); const entry = entryBytes.readBigUInt64LE();
        // ```
        let start = index * 8;
        let mut entry_bytes = [0_u8; 8];
        entry_bytes.copy_from_slice(&raw[start..start + 8]);
        let entry = u64::from_ne_bytes(entry_bytes);
        // What:     `if (entry & (1_u64 << 63)) != 0` tests bit 63, the present bit.
        // Why:      A non-present page has no memory to lock yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((entry & (1n << 63n)) !== 0n) pages.push(mapping.start + index * pageSize);
        // ```
        if (entry & (1_u64 << 63)) != 0 {
            pages.push(mapping.start + index as u64 * page_size_bytes);
        }
    }
    return Ok(pages);
}

/// What:
///     The pages a window touched since the references were cleared,
///     as `/proc/self/smaps` and `/proc/self/pagemap` report them.
///     `files` identifies the program file and client file.
/// Why:
///     Only pages the window actually touched are worth locking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanTouchedPages(files: ProgramFiles): TouchedPage[];
/// ```
pub(crate) fn scan_touched_pages(
    files: &super::reading_and_choosing_pages::ProgramFiles,
) -> io::Result<Vec<TouchedPage>> {
    // What:     `read_smaps("/proc/self/smaps")?` reads every mapping's referenced bytes;
    //           `File::open("/proc/self/pagemap")?` opens the page map.
    // Why:      The first says which areas were touched, the second which pages of them are present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mappings = readSmaps('/proc/self/smaps'); const pagemap = openSync('/proc/self/pagemap', 'r');
    // ```
    let mappings = super::reading_and_choosing_pages::read_smaps("/proc/self/smaps")?;
    let pagemap = File::open("/proc/self/pagemap")?;
    // What:     `let page = page_size() as u64;` is the page size; `let mut touched = Vec::new();` holds the
    //           answer.
    // Why:      Each touched area contributes its present pages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const page = pageSize(); const touched = [];
    // ```
    let page = page_size() as u64;
    let mut touched = Vec::new();
    // `for mapping in mappings.iter()` visits each area.
    for mapping in mappings.iter() {
        // What:     `if mapping.referenced == 0 { continue; }` skips areas no page accessed.
        // Why:      A window touched only areas with referenced bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (mapping.referenced === 0) continue;
        // ```
        if mapping.referenced == 0 {
            continue;
        }
        // What:     `let Some(priority) = candidate_priority(mapping, files) else { continue; };` skips areas this
        //           tracker does not use.
        // Why:      Kept libraries and the client file are not locked here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const priority = candidatePriority(mapping, files); if (priority === undefined) continue;
        // ```
        let Some(priority) = candidate_priority(mapping, files) else {
            continue;
        };
        // `let pages = present_pages(mapping, &pagemap, page)?;` reads which pages of the area are present.
        let pages = present_pages(mapping, &pagemap, page)?;
        // What:     `for address in pages` adds each present page with its identity and priority.
        // Why:      The keeper locks and later validates those pages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const address of pages) touched.push({ address, priority, identity: pageIdentity(mapping, address, page) });
        // ```
        for address in pages {
            touched.push(TouchedPage {
                address,
                priority,
                identity: page_identity(mapping, address, page),
            });
        }
    }
    // `Ok(touched)` returns the list.
    return Ok(touched);
}

/// What:
///     Ask the kernel to clear every page's accessed bit in this process.
///     `&str` is the path of `/proc/self/clear_refs` lent to read.
/// Why:
///     The next window's opened pages are then the only ones marked referenced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearReferencedBits(path: string): void;
/// ```
pub(crate) fn clear_referenced_bits(path: &str) -> io::Result<()> {
    // What:     `std::fs::write(path, "1\n")?` writes `1` with a newline to the proc file or returns failure.
    // Why:      Writing `1` clears accessed and referenced bits for the whole process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(path, '1\n');
    // ```
    std::fs::write(path, "1\n")?;
    return Ok(());
}
