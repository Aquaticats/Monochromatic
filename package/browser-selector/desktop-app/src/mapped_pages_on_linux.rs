//! Reading this process's memory mappings and which of their pages are present,
//! as Linux reports them in `/proc/self/maps` and `/proc/self/pagemap`.
//!
//! The pagemap entry of a page has one bit that says the page is present
//! and one that says it is a file page or shared memory;
//! a page with the present bit set and the file-page bit clear is anonymous private memory,
//! which includes pages a process wrote into a private file mapping.

/// An open file.
/// What:
///     `File` is a file this value owns and closes when it goes out of use.
///     Its sibling `&File` only lends one.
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
///     Reading the process's own maps and pages can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// Reading at a position in a file.
/// What:
///     `FileExt::read_exact_at` fills a buffer from a file at a byte position without moving its cursor.
///     Its sibling `read` reads from the cursor.
/// Why:
///     A page's entry in `/proc/self/pagemap` is found by the page's number times eight bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSync } from 'node:fs';
/// ```
use std::os::unix::fs::FileExt;
/// The kernel's page size.
/// What:
///     `rustix::param::page_size` answers the page size in bytes.
/// Why:
///     Mapping addresses and page counts are computed in whole pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent: `os.constants` has no page size.
/// ```
use rustix::param::page_size;

/// What:
///     The bit of a pagemap entry that says the page is in memory now.
///     `u64` is a 64-bit unsigned whole number,
///     the sibling of `u32` and `usize`;
///     a pagemap entry is 64 bits wide.
/// Why:
///     A page that is not present has no memory to lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRESENT_BIT = 1n << 63n;
/// ```
const PRESENT_BIT: u64 = 1_u64 << 63;

/// What:
///     The bit of a pagemap entry that says the page is a file page or shared memory,
///     and clear for anonymous private memory.
/// Why:
///     The server locks private pages itself and asks helpers only for file pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_PAGE_BIT = 1n << 61n;
/// ```
const FILE_PAGE_BIT: u64 = 1_u64 << 61;

/// What:
///     One memory mapping of this process,
///     from one line of `/proc/self/maps`.
///     `start` and `end` are its addresses;
///     `permissions` is the field such as `r-xp`;
///     `offset` is its byte offset in its file;
///     `device` and `inode` name the file;
///     `path` is its name,
///     empty for anonymous memory.
/// Why:
///     The keeper decides what a mapping is by its permissions,
///     its file and its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Mapping = { start: number; end: number; permissions: string; offset: number; device: number; inode: number; path: string };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct Mapping {
    /// The address of the mapping's first byte.
    pub(crate) start: u64,
    /// The address just past the mapping's last byte.
    pub(crate) end: u64,
    /// The permission letters and the private or shared letter.
    pub(crate) permissions: String,
    /// The mapping's byte offset in its file.
    pub(crate) offset: u64,
    /// The device number of the file,
    /// zero for anonymous memory.
    pub(crate) device: u64,
    /// The inode number of the file,
    /// zero for anonymous memory.
    pub(crate) inode: u64,
    /// The file's path or a kernel name in square brackets,
    /// empty for unnamed anonymous memory.
    pub(crate) path: String,
}

/// What:
///     The size of one memory page in bytes,
///     as a 64-bit unsigned number (`u64`,
///     not `usize` or `u32`).
/// Why:
///     Addresses and lengths in this module are 64-bit numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pageSize = (): number => pageSizeBytesFromKernel();
/// ```
pub(crate) fn page_size_bytes() -> u64 {
    // `as u64` widens the kernel's `usize` page size.
    return page_size() as u64;
}

/// What:
///     Parses one number written in hexadecimal text.
///     `text` is the borrowed digits.
/// Why:
///     Addresses,
///     offsets and the device's two parts are hexadecimal in `/proc/self/maps`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hexadecimal(text: string): number;
/// ```
fn hexadecimal(text: &str) -> io::Result<u64> {
    // What:     `u64::from_str_radix(text, 16)` parses the digits; `.map_err(|_| ...)` turns a bad number
    //           into an input error; `?` returns it at once.
    // Why:      A malformed maps line must not silently name a wrong address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseInt(text, 16);
    // ```
    let number = u64::from_str_radix(text, 16).map_err(|_| {
        return io::Error::new(
            io::ErrorKind::InvalidData,
            format!("the maps line holds {text:?}, which is not a hexadecimal number"),
        );
    })?;
    return Ok(number);
}

/// What:
///     Reads this process's memory mappings from `/proc/self/maps`,
///     in the order the kernel lists them.
/// Why:
///     The keeper finds both private pages and file pages from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMappings(): Mapping[];
/// ```
pub(crate) fn read_mappings() -> io::Result<Vec<Mapping>> {
    // What:     `std::fs::read_to_string("/proc/self/maps")?` reads the whole list or returns its failure.
    // Why:      Each line is one mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync('/proc/self/maps', 'utf8');
    // ```
    let text = std::fs::read_to_string("/proc/self/maps")?;
    // `Vec::new()` is an empty list of mappings.
    let mut mappings = Vec::new();
    // `for line in text.lines()` visits each mapping's line.
    for line in text.lines() {
        // What:     `line.splitn(6, ' ')` cuts the line into at most six fields,
        //           the last holding the path with any spaces it has.
        // Why:      The maps format is five fields and then an optional path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fields = line.split(' ', 6);
        // ```
        let mut fields = line.splitn(6, ' ');
        // What:     `let Some(range) = fields.next() else { continue; };` takes the address range or skips a line
        //           without one. `.next()` takes the next field as an `Option`.
        // Why:      An empty trailing line is skipped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const range = fields.next(); if (range === undefined) continue;
        // ```
        let Some(range) = fields.next() else {
            continue;
        };
        // `let Some(permissions) = fields.next() else { continue; };` takes the permission field.
        let Some(permissions) = fields.next() else {
            continue;
        };
        // `let Some(offset_text) = fields.next() else { continue; };` takes the offset field.
        let Some(offset_text) = fields.next() else {
            continue;
        };
        // `let Some(device_text) = fields.next() else { continue; };` takes the device field.
        let Some(device_text) = fields.next() else {
            continue;
        };
        // `let Some(inode_text) = fields.next() else { continue; };` takes the inode field.
        let Some(inode_text) = fields.next() else {
            continue;
        };
        // What:     `range.split_once('-')` cuts the address range at its hyphen into start and end text.
        // Why:      The two addresses are written as one field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [startText, endText] = range.split('-');
        // ```
        let Some((start_text, end_text)) = range.split_once('-') else {
            continue;
        };
        // Parses the start address, the end address and the file offset in hexadecimal.
        let start = hexadecimal(start_text)?;
        let end = hexadecimal(end_text)?;
        let offset = hexadecimal(offset_text)?;
        // What:     `device_text.split_once(':')` cuts the device field into its major and minor parts.
        // Why:      Linux writes a device as `major:minor` in hexadecimal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [majorText, minorText] = deviceText.split(':');
        // ```
        let Some((major_text, minor_text)) = device_text.split_once(':') else {
            continue;
        };
        // Parses the device's parts and turns them into the device number a file's metadata reports.
        let major = hexadecimal(major_text)?;
        let minor = hexadecimal(minor_text)?;
        let major_u32 = u32::try_from(major).map_err(|_| {
            return io::Error::new(io::ErrorKind::InvalidData, "a device's major number is too wide");
        })?;
        let minor_u32 = u32::try_from(minor).map_err(|_| {
            return io::Error::new(io::ErrorKind::InvalidData, "a device's minor number is too wide");
        })?;
        // `rustix::fs::makedev(major_u32, minor_u32)` builds the device number the same way file metadata does.
        let device = rustix::fs::makedev(major_u32, minor_u32);
        // Parses the inode number from its decimal text.
        let inode = inode_text.parse::<u64>().map_err(|_| {
            return io::Error::new(io::ErrorKind::InvalidData, "an inode in the maps line is not a number");
        })?;
        // What:     `fields.next().unwrap_or("")` takes the path field if there is one, and
        //           `.trim_start()` drops the spaces the kernel pads the column with before the path;
        //           `.to_owned()` copies the text.
        // Why:      Anonymous mappings have no path, and a padded path must still start with its own first
        //           character for the filters to see `/dev/` or `/memfd:`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = (fields.next() ?? '').trimStart();
        // ```
        let path = fields.next().unwrap_or("").trim_start().to_owned();
        // Appends the mapping with its fields.
        mappings.push(Mapping {
            start,
            end,
            permissions: permissions.to_owned(),
            offset,
            device,
            inode,
            path,
        });
    }
    // `Ok(mappings)` is the tail expression; it hands the list to the caller.
    return Ok(mappings);
}

/// What:
///     Whether a mapping is one of the kernel's special mappings that cannot be locked.
///     `mapping` is lent to be read.
/// Why:
///     `[vdso]`,
///     `[vvar]`,
///     `[vsyscall]` and `[uprobes]` are not ordinary memory,
///     and `mlock` refuses or ignores them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isKernelSpecial(mapping: Mapping): boolean;
/// ```
pub(crate) fn is_kernel_special(mapping: &Mapping) -> bool {
    // `mapping.path.starts_with(...)` is true for each of the four kernel names; `||` is "or".
    return mapping.path.starts_with("[vdso]")
        || mapping.path.starts_with("[vvar]")
        || mapping.path.starts_with("[vsyscall]")
        || mapping.path.starts_with("[uprobes]");
}

/// What:
///     The addresses of the pages in `start..end` that are present and whose file-page bit is
///     `file_page` (true for a file page,
///     false for anonymous private memory).
///     `pagemap` is the open `/proc/self/pagemap` lent to read.
/// Why:
///     Only present pages can be locked without first reading cold neighbor pages from storage,
///     and the bit tells private pages from file pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentPages(start: number, end: number, pagemap: FileHandle, filePage: boolean): number[];
/// ```
pub(crate) fn present_pages(
    start: u64,
    end: u64,
    pagemap: &File,
    file_page: bool,
) -> io::Result<Vec<u64>> {
    // What:     `page_size_bytes()` is one page's length; `first_page = start / page_size_bytes` is the
    //           number of the first page; `page_count` counts the pages of the range.
    // Why:      Each page has one eight-byte entry in the pagemap file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const page = pageSizeBytes(); const firstPage = start / page; const pageCount = (end - start) / page;
    // ```
    let page = page_size_bytes();
    let first_page = start / page;
    let page_count = (end.saturating_sub(start)) / page;
    // `Vec::new()` holds the addresses of the pages found.
    let mut addresses = Vec::new();
    // What:     The loop walks the range in chunks of `CHUNK_PAGES` pages.
    //           `let chunk_pages = 4096_usize;` is the chunk's page count;
    //           `let mut index = 0_u64;` is the number of pages visited so far.
    // Why:      A chunk bounds the buffer, so a huge mapping does not allocate a huge vector.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chunkPages = 4096; let index = 0;
    // ```
    let chunk_pages = 4096_usize;
    let mut index = 0_u64;
    // What:     `while index < page_count` visits each chunk until the range's pages are done.
    // Why:      The range's pages are read in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (index < page_count) { ... }
    // ```
    while index < page_count {
        // What:     `u64::try_from(chunk_pages).unwrap_or(u64::MAX)` views the chunk size as 64-bit;
        //           `std::cmp::min(chunk_pages_u64, page_count - index)` is this chunk's page count;
        //           `as usize` turns it into a count for the buffer.
        // Why:      The last chunk is shorter than the others.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const want = Math.min(chunkPages, pageCount - index);
        // ```
        let want_pages = std::cmp::min(chunk_pages as u64, page_count - index);
        let want = want_pages as usize;
        // `vec![0_u8; want * 8]` is the buffer for the chunk's eight-byte entries.
        let mut raw = vec![0_u8; want * 8];
        // What:     `pagemap.read_exact_at(&mut raw, (first_page + index) * 8)?` reads the entries at their
        //           byte position; `&mut raw` lends the buffer to fill, and `?` returns failure at once.
        // Why:      Each page's entry is eight bytes from the file's start times its page number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pread(pagemap, raw, 0, (firstPage + index) * 8);
        // ```
        pagemap.read_exact_at(&mut raw, (first_page + index) * 8)?;
        // `for entry_index in 0..want` visits each entry of the chunk.
        for entry_index in 0..want {
            // What:     `&raw[entry_index * 8..entry_index * 8 + 8]` is the entry's eight bytes;
            //           `u64::from_ne_bytes` reads them in the processor's byte order; `try_into` converts the
            //           slice to a fixed eight-byte array, or `unwrap_or([0; 8])` substitutes zeroes.
            // Why:      `/proc/self/pagemap` writes each entry in the processor's own byte order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const bytes = raw.subarray(i * 8, i * 8 + 8); const entry = bytes.readBigUInt64LE();
            // ```
            let entry_bytes: [u8; 8] = raw[entry_index * 8..entry_index * 8 + 8]
                .try_into()
                .unwrap_or([0_u8; 8]);
            let entry = u64::from_ne_bytes(entry_bytes);
            // What:     `(entry & PRESENT_BIT) != 0` is true when the page is present;
            //           `(entry & FILE_PAGE_BIT) != 0` is its file-page bit; `== file_page` asks whether that
            //           bit is the one wanted.
            // Why:      Present file pages and present private pages are kept apart by this bit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const present = (entry & PRESENT_BIT) !== 0n; const isFile = (entry & FILE_PAGE_BIT) !== 0n;
            // if (present && isFile === filePage) addresses.push(start + (index + i) * page);
            // ```
            let present = (entry & PRESENT_BIT) != 0;
            let is_file = (entry & FILE_PAGE_BIT) != 0;
            if present && is_file == file_page {
                addresses.push(start + (index + u64::try_from(entry_index).unwrap_or(0)) * page);
            }
        }
        // `index += want_pages` moves past this chunk.
        index += want_pages;
    }
    // `Ok(addresses)` is the tail expression; it carries the addresses to the caller.
    return Ok(addresses);
}

/// What:
///     Groups sorted page addresses into the longest runs of consecutive pages.
///     `pages` are sorted addresses and `page` is one page's byte length.
///     Answers pairs of a run's first address and its byte length.
/// Why:
///     One `mlock` call for a run of pages is cheaper than one call per page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function coalescePages(pages: number[], page: number): [number, number][];
/// ```
pub(crate) fn coalesce_pages(
    pages: &[u64],
    page: u64,
) -> Vec<(u64, u64)> {
    // `Vec::new()` holds the runs; `let mut current: Option<(u64, u64)> = None;` is the run being built.
    let mut runs: Vec<(u64, u64)> = Vec::new();
    let mut current: Option<(u64, u64)> = None;
    // `for address in pages.iter().copied()` visits each address by value.
    for address in pages.iter().copied() {
        // What:     `match current` checks whether the run continues at this page; the guard
        //           `address == start + length` tests that the page follows the run's last page; `_` is
        //           every other case, which starts a new run.
        // Why:      Adjacent pages share one lock call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (current && address === current[0] + current[1]) current[1] += page; else { ... }
        // ```
        match current {
            Some((start, length)) if address == start + length => {
                current = Some((start, length + page));
            }
            _ => {
                // What:     `if let Some(previous) = current.take()` saves the old run; `.take()` empties the
                //           slot and hands over the run; then a new run starts at this address.
                // Why:      The old run ended before this address.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (current) runs.push(current); current = [address, page];
                // ```
                if let Some(previous) = current.take() {
                    runs.push(previous);
                }
                current = Some((address, page));
            }
        }
    }
    // `if let Some(last) = current { runs.push(last); }` saves the final run.
    if let Some(last) = current {
        runs.push(last);
    }
    // `runs` is the tail expression, returned to the caller.
    return runs;
}
