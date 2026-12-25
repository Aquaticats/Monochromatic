//! Reads what the kernel records about this process's memory,
//! and chooses which pages of a picker window to keep in memory.
//!
//! The functions here read `/proc/self/maps`,
//! `/proc/self/smaps` and `/proc/self/limits`,
//! classify each mapping by how much another program on the desktop may already hold it,
//! and choose pages by need within the lock budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as memory from './reading_and_choosing_pages_on_linux.ts';
//! ```

/// The standard library's input and output failures.
/// What:
///     `io::Result` carries a value or the reason a file could not be read.
/// Why:
///     Reading `/proc` can fail when a process is gone or a file is unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// A map that keeps its keys in address order.
/// What:
///     `BTreeMap` is Rust's ordered `Map`.
///     Its sibling `HashMap` has no order.
/// Why:
///     A page may appear both as already locked and as touched,
///     and the map keeps one entry per address with the better priority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Map()`.
/// ```
use std::collections::BTreeMap;
/// A set that keeps its values in order.
/// What:
///     `BTreeSet` is Rust's ordered `Set`.
/// Why:
///     Membership tells which chosen pages were already locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Set()`.
/// ```
use std::collections::BTreeSet;

/// What:
///     The permission mode and extent of one mapping in `/proc/self/maps` or `/proc/self/smaps`.
///     `start` and `end` are addresses in bytes,
///     `offset` is the file offset,
///     `device` and `inode` identify the file,
///     `permissions` is the four-letter field such as `r-xp`,
///     and `path` is the mapped file or a bracketed name such as `[heap]`.
/// Why:
///     The classifier decides whether another program can hold a mapping's pages,
///     and the lock selection needs the identity of a locked page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Mapping = { start: number; end: number; permissions: string; offset: number; device: number; inode: number; path: string; referenced: number; locked: number };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mapping {
    /// First address in bytes.
    pub(crate) start: u64,
    /// Address just past the mapping in bytes.
    pub(crate) end: u64,
    /// The four-letter permission field.
    pub(crate) permissions: String,
    /// The file offset of the mapping's first byte.
    pub(crate) offset: u64,
    /// The device number made from major and minor.
    pub(crate) device: u64,
    /// The file's inode number,
    /// or zero for anonymous memory.
    pub(crate) inode: u64,
    /// The mapped file's path,
    /// empty for ordinary anonymous memory.
    pub(crate) path: String,
    /// Bytes marked accessed since the references were cleared.
    pub(crate) referenced: u64,
}

/// What:
///     The identity of the server program and of the client program beside it.
/// Why:
///     Program file pages are needed by this server and nothing else,
///     while the client file is held by its own mapping and must not be touched by this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramFiles = { programDevice: number; programInode: number; clientDevice: number; clientInode: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct ProgramFiles {
    /// Device of the server's own file.
    pub(crate) program_device: u64,
    /// Inode of the server's own file.
    pub(crate) program_inode: u64,
    /// Device of the client file beside the server.
    pub(crate) client_device: u64,
    /// Inode of the client file beside the server.
    pub(crate) client_inode: u64,
}

/// What:
///     One page address with the priority of keeping it,
///     where smaller numbers are kept first.
/// Why:
///     Pages touched by a window but held by a kept mapping come first;
///     pages the desktop's other programs keep in use come last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PagePriority = { address: number; priority: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct PagePriority {
    /// The page's address in bytes.
    pub(crate) address: u64,
    /// Lower numbers are kept first.
    pub(crate) priority: u8,
}

/// What:
///     The change from one lock choice to the next.
/// Why:
///     The keeper unlocks pages the new choice leaves out and locks pages it adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LockChoice = { toLock: number[]; toUnlock: number[] };
/// ```
#[derive(Debug)]
pub(crate) struct LockChoice {
    /// Page addresses to lock now.
    pub(crate) to_lock: Vec<u64>,
    /// Page addresses to unlock now.
    pub(crate) to_unlock: Vec<u64>,
    /// How many distinct pages the window needs before the budget is applied.
    pub(crate) needed_pages: usize,
}

/// What:
///     Split a line into its first five whitespace-separated fields and the rest.
///     `&str` is text lent to read.
/// Why:
///     A mapped file's path may contain spaces,
///     so only the first five fields are split on whitespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstFiveFields(line: string): [string[], string] | undefined;
/// ```
fn first_five_fields(line: &str) -> Option<([&str; 5], &str)> {
    // What:     `let mut fields = ["", "", "", "", ""]` makes an array of five empty strings borrowed from
    //           literals; `let mut rest = line` starts the walk at the beginning of the line.
    // Why:      Each pass cuts one field off the front.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = ['', '', '', '', '']; let rest = line;
    // ```
    let mut fields = ["", "", "", "", ""];
    let mut rest = line;
    // What:     `for field in &mut fields` visits each slot in order.
    // Why:      The header always has five fields before its path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < 5; index++) { ... }
    // ```
    for field in &mut fields {
        // What:     `.trim_start()` removes leading whitespace; `.find(char::is_whitespace)` finds the end of
        //           the first field or answers nothing; `format!` is not needed because the slice is lent.
        // Why:      The fields are separated by one or more spaces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = rest.trimStart(); const end = trimmed.search(/\s/);
        // ```
        let trimmed = rest.trim_start();
        let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
        // What:     `*field = &trimmed[..end]` stores the borrowed first field in the slot;
        //           `rest = &trimmed[end..]` leaves the remainder for the next pass.
        // Why:      The remainder holds the next field and finally the path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fields[index] = trimmed.slice(0, end); rest = trimmed.slice(end);
        // ```
        *field = &trimmed[..end];
        rest = &trimmed[end..];
    }
    // What:     `if fields[0].is_empty() { return None; }` leaves with nothing when the line has fewer than five
    //           fields; `Some((fields, rest.trim()))` returns them with the path.
    // Why:      A malformed or empty line must not be taken for a mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fields[0] === '') return undefined; return [fields, rest.trim()];
    // ```
    if fields[0].is_empty() {
        return None;
    }
    return Some((fields, rest.trim()));
}

/// What:
///     Parse the first line of a mapping entry from `/proc/self/maps`.
///     `line` is one line of text.
/// Why:
///     Both `/proc/self/maps` and `/proc/self/smaps` begin each entry with this line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseMappingHeader(line: string): Mapping | undefined;
/// ```
fn parse_mapping_header(line: &str) -> Option<Mapping> {
    // What:     `first_five_fields(line)?` returns the five fields or leaves with nothing;
    //           `[range, permissions, offset, device, inode]` unpacks the array.
    // Why:      The header fields are fixed by the kernel's format.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = firstFiveFields(line); if (!parsed) return undefined;
    // const [range, permissions, offset, device, inode] = parsed[0];
    // ```
    let (fields, path) = first_five_fields(line)?;
    let [range, permissions, offset, device, inode] = fields;
    // What:     `.split_once('-')?` splits the address range at its hyphen; `u64::from_str_radix(..., 16)`
    //           parses hexadecimal addresses; `.ok()?` leaves with nothing when parsing fails.
    // Why:      `/proc` writes addresses and the offset in hex.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [startText, endText] = range.split('-'); const start = parseInt(startText, 16);
    // ```
    let (start_text, end_text) = range.split_once('-')?;
    let start = u64::from_str_radix(start_text, 16).ok()?;
    let end = u64::from_str_radix(end_text, 16).ok()?;
    let offset_number = u64::from_str_radix(offset, 16).ok()?;
    // What:     `.split_once(':')?` splits the device's major and minor hex numbers;
    //           `u32::from_str_radix(..., 16).ok()?` parses each; `<< 20 |` packs them as Linux does.
    // Why:      The keeper compares device and inode to recognize a replaced file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [majorText, minorText] = device.split(':'); const deviceNumber = (parseInt(majorText, 16) << 20) | parseInt(minorText, 16);
    // ```
    let (major_text, minor_text) = device.split_once(':')?;
    let major = u64::from(u32::from_str_radix(major_text, 16).ok()?);
    let minor = u64::from(u32::from_str_radix(minor_text, 16).ok()?);
    let device_number = (major << 20) | minor;
    // What:     `inode.parse::<u64>().ok()?` reads the decimal inode; `if end <= start { return None; }` rejects
    //           an empty or inverted range; `Some(Mapping { ... })` builds the entry with zero usage fields.
    // Why:      A valid mapping covers at least one byte and starts before its end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inodeNumber = Number(inode); if (end <= start) return undefined;
    // return { start, end, permissions, offset, device: deviceNumber, inode: inodeNumber, path, referenced: 0, locked: 0 };
    // ```
    let inode_number = inode.parse::<u64>().ok()?;
    if end <= start {
        return None;
    }
    return Some(Mapping {
        start,
        end,
        permissions: permissions.to_owned(),
        offset: offset_number,
        device: device_number,
        inode: inode_number,
        path: path.to_owned(),
        referenced: 0,
    });
}

/// What:
///     Read `/proc/self/maps`.
///     `&str` is the file's path lent to read.
/// Why:
///     The keeper needs each mapping's permissions,
///     file identity and address range before splitting pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMaps(path: string): Mapping[];
/// ```
pub(crate) fn read_maps(path: &str) -> io::Result<Vec<Mapping>> {
    // What:     `std::fs::read_to_string(path)?` reads the whole file as text or returns its failure.
    // Why:      `/proc/self/maps` is small and read in one piece.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(path, 'utf8');
    // ```
    let text = std::fs::read_to_string(path)?;
    // What:     `Vec::new()` makes an empty list; `for line in text.lines()` visits each line.
    // Why:      Every line that parses is one mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mappings = []; for (const line of text.split('\n')) { ... }
    // ```
    let mut mappings = Vec::new();
    for line in text.lines() {
        // What:     `if let Some(mapping) = parse_mapping_header(line)` runs when the line is a mapping header.
        // Why:      Blank or unparseable lines are skipped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mapping = parseMappingHeader(line); if (mapping) mappings.push(mapping);
        // ```
        if let Some(mapping) = parse_mapping_header(line) {
            mappings.push(mapping);
        }
    }
    // What:     `Ok(mappings)` returns the list as a success.
    // Why:      The caller needs the mappings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mappings;
    // ```
    return Ok(mappings);
}

/// What:
///     Read a byte-valued `key: N kB` line of `/proc/self/smaps` into bytes.
///     `line` is one line of text.
/// Why:
///     `Referenced` and `Locked` are reported in kilobytes with a unit on the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function smapsBytes(line: string): [string, number] | undefined;
/// ```
fn smaps_bytes(line: &str) -> Option<(&str, u64)> {
    // What:     `.split_once(':')?` splits the label from its value; `value.split_whitespace().next()?` takes
    //           the number; `.parse::<u64>().ok()?` turns it into a whole number; `checked_mul(1024)?` converts
    //           kilobytes to bytes.
    // Why:      The parser only cares about the `Referenced` and `Locked` fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [key, value] = line.split(':'); const number = Number(value.trim().split(/\s+/)[0]); return [key.trim(), number * 1024];
    // ```
    let (key, value) = line.split_once(':')?;
    let number_text = value.split_whitespace().next()?;
    let number = number_text.parse::<u64>().ok()?;
    return Some((key.trim(), number.checked_mul(1024)?));
}

/// What:
///     Read `/proc/self/smaps`,
///     including each mapping's `Referenced` and `Locked` bytes.
///     `&str` is the file's path lent to read.
/// Why:
///     The whole used amount decides how much of the lock budget the client file leaves,
///     and the per-mapping amounts tell which pages the window touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSmaps(path: string): Mapping[];
/// ```
pub(crate) fn read_smaps(path: &str) -> io::Result<Vec<Mapping>> {
    // `std::fs::read_to_string(path)?` reads the file's text or returns the failure.
    let text = std::fs::read_to_string(path)?;
    // What:     `let mut mappings: Vec<Mapping> = Vec::new(); let mut current: Option<Mapping> = None;` starts
    //           an empty result and no entry being read.
    // Why:      A mapping's fields follow its header line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mappings = []; let current = undefined;
    // ```
    let mut mappings: Vec<Mapping> = Vec::new();
    let mut current: Option<Mapping> = None;
    // `for line in text.lines()` visits each line in order.
    for line in text.lines() {
        // What:     `if let Some(header) = parse_mapping_header(line)` recognizes a new entry's header.
        // Why:      A header ends the previous entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const header = parseMappingHeader(line); if (header) { ... }
        // ```
        if let Some(header) = parse_mapping_header(line) {
            // What:     `if let Some(previous) = current.take() { mappings.push(previous); }` finishes the previous
            //           entry; `current = Some(header)` starts the new one.
            // Why:      Each entry is pushed once its fields were read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (current) mappings.push(current); current = header;
            // ```
            if let Some(previous) = current.take() {
                mappings.push(previous);
            }
            current = Some(header);
            continue;
        }
        // What:     `if let Some(mapping) = current.as_mut()` borrows the entry being read for changing;
        //           `if let Some((key, bytes)) = smaps_bytes(line)` reads a byte field.
        // Why:      Other lines such as `Rss:` are ignored here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const field = smapsBytes(line); if (current && field) { ... }
        // ```
        if let Some(mapping) = current.as_mut()
            && let Some((key, bytes)) = smaps_bytes(line)
        {
            // What:     `if key == "Referenced"` stores the referenced byte count.
            // Why:      Only that field is read from this line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (key === 'Referenced') mapping.referenced = bytes;
            // ```
            if key == "Referenced" {
                mapping.referenced = bytes;
            }
        }
    }
    // What:     `if let Some(last) = current { mappings.push(last); }` saves the final entry.
    // Why:      No following header pushes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (current) mappings.push(current);
    // ```
    if let Some(last) = current {
        mappings.push(last);
    }
    // `Ok(mappings)` returns the list as a success.
    return Ok(mappings);
}

/// What:
///     Read the soft `Max locked memory` limit in bytes from `/proc/self/limits`.
///     `&str` is the file's path lent to read.
///     Answers nothing for an unlimited limit or an unreadable file.
/// Why:
///     The server must choose pages up to the amount the kernel allows,
///     and this file reports it without a new dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLockLimit(path: string): number | undefined;
/// ```
pub(crate) fn read_lock_limit(path: &str) -> Option<u64> {
    // What:     `let Ok(text) = std::fs::read_to_string(path) else { return None; };` reads the file or answers
    //           nothing on failure.
    // Why:      An unreadable limit cannot bound the lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text; try { text = readFileSync(path, 'utf8'); } catch { return undefined; }
    // ```
    let Ok(text) = std::fs::read_to_string(path) else {
        return None;
    };
    // `for line in text.lines()` visits each limit's line.
    for line in text.lines() {
        // What:     `let Some(rest) = line.strip_prefix("Max locked memory") else { continue; };` takes the rest
        //           of the named line and skips all others.
        // Why:      The soft limit is the first number after the label.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!line.startsWith('Max locked memory')) continue; const rest = line.slice('Max locked memory'.length);
        // ```
        let Some(rest) = line.strip_prefix("Max locked memory") else {
            continue;
        };
        // What:     `let mut fields = rest.split_whitespace(); let soft = fields.next()?;` takes the soft limit
        //           as text.
        // Why:      The hard limit and the unit follow it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const soft = rest.trim().split(/\s+/)[0];
        // ```
        let mut fields = rest.split_whitespace();
        let soft = fields.next()?;
        // What:     `if soft == "unlimited" { return None; }` answers nothing for no limit;
        //           `soft.parse::<u64>().ok()` answers the bytes when it is a number.
        // Why:      Both forms mean no cap on what may be locked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (soft === 'unlimited') return undefined; return Number(soft);
        // ```
        if soft == "unlimited" {
            return None;
        }
        return soft.parse::<u64>().ok();
    }
    // `None` means no such line was found.
    return None;
}

/// What:
///     Whether the desktop's other programs are assumed to keep this mapped file in use.
///     `&str` is a path lent to read.
/// Why:
///     The C library and GLib are mapped by nearly every program on the desktop,
///     so the server locks their pages after the pages no other program holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isHeldByOtherPrograms(path: string): boolean {
///   const name = path.slice(path.lastIndexOf('/') + 1);
///   return name.startsWith('libc.so.') || name.startsWith('libglib-2.0.so') || name.startsWith('libgio-2.0.so') || name.startsWith('libgobject-2.0.so') || name.startsWith('libgmodule-2.0.so');
/// }
/// ```
pub(crate) fn is_held_by_other_programs(path: &str) -> bool {
    // What:     `path.rsplit('/').next().unwrap_or(path)` takes the file's base name;
    //           `starts_with` tests each family prefix.
    // Why:      Version numbers follow the library names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = path.split('/').pop() ?? path;
    // return name.startsWith('libc.so.') || name.startsWith('libglib-2.0.so') || name.startsWith('libgio-2.0.so') || name.startsWith('libgobject-2.0.so') || name.startsWith('libgmodule-2.0.so');
    // ```
    let name = path.rsplit('/').next().unwrap_or(path);
    return name.starts_with("libc.so.")
        || name.starts_with("libglib-2.0.so")
        || name.starts_with("libgio-2.0.so")
        || name.starts_with("libgobject-2.0.so")
        || name.starts_with("libgmodule-2.0.so");
}

/// What:
///     Whether a mapping is the server's client file beside the server program.
///     `mapping` and `files` are lent to read.
/// Why:
///     The client file is locked by its own keeper and must not be unlocked or counted as a window page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isClientFile(mapping: Mapping, files: ProgramFiles): boolean {
///   return (mapping.inode !== 0 && mapping.inode === files.clientInode && mapping.device === files.clientDevice);
/// }
/// ```
pub(crate) fn is_client_file(
    mapping: &Mapping,
    files: &ProgramFiles,
) -> bool {
    // What:     `mapping.inode != 0 && mapping.inode == files.client_inode && mapping.device == files.client_device`
    //           compares the file identity, ignoring anonymous mappings whose inode is zero.
    // Why:      The file's name can stay the same while an install replaces its inode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mapping.inode !== 0 && mapping.inode === files.clientInode && mapping.device === files.clientDevice;
    // ```
    return mapping.inode != 0
        && mapping.inode == files.client_inode
        && mapping.device == files.client_device;
}

/// What:
///     Choose which pages to keep from all remembered pages within `allowed_pages` pages,
///     and which currently locked pages to unlock.
///     `pages` lists every page a window touched with its priority;
///     `currently_locked` lists the page addresses already locked;
///     smaller priority numbers come first.
/// Why:
///     The lock budget may not hold all touched pages,
///     and a later window may touch new pages or a new mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choosePages(pages: PagePriority[], currentlyLocked: number[], allowedPages: number): LockChoice;
/// ```
pub(crate) fn choose_pages(
    pages: &[PagePriority],
    currently_locked: &[u64],
    allowed_pages: usize,
) -> LockChoice {
    // What:     `let mut priorities: BTreeMap<u64, u8> = BTreeMap::new();` makes an ordered map from address to
    //           priority; `for page in pages` visits every page.
    // Why:      A page may appear twice with different priorities, and the smaller one wins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const priorities = new Map();
    // ```
    let mut priorities: BTreeMap<u64, u8> = BTreeMap::new();
    for page in pages {
        // What:     `priorities.entry(page.address).and_modify(...).or_insert(page.priority)` updates an existing
        //           entry to the smaller priority or inserts a new one.
        // Why:      Lower numbers are kept first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const old = priorities.get(page.address);
        // priorities.set(page.address, old === undefined ? page.priority : Math.min(old, page.priority));
        // ```
        priorities
            .entry(page.address)
            .and_modify(|priority| *priority = (*priority).min(page.priority))
            .or_insert(page.priority);
    }
    // What:     `.into_iter().map(...).collect()` turns the map into a list;
    //           `.sort_by_key(...)` puts smaller priority numbers first.
    // Why:      The first pages in this order are the ones to keep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidates = [...priorities.entries()]
    //   .map(([address, priority]) => ({ address, priority }))
    //   .sort((a, b) => a.priority - b.priority || a.address - b.address);
    // ```
    let mut candidates: Vec<PagePriority> = priorities
        .into_iter()
        .map(|(address, priority)| return PagePriority { address, priority })
        .collect();
    candidates.sort_by_key(|page| return (page.priority, page.address));
    // `let needed_pages = candidates.len();` counts the pages windows need before the budget is applied.
    let needed_pages = candidates.len();
    // What:     `let selected: BTreeSet<u64> = ...take(allowed_pages).map(...).collect();` takes up to the
    //           budget's pages and collects their addresses.
    // Why:      A prefix keeps the most valuable pages.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const selected = new Set(candidates.slice(0, allowedPages).map((page) => page.address));
    // ```
    let selected: BTreeSet<u64> = candidates
        .iter()
        .take(allowed_pages)
        .map(|page| return page.address)
        .collect();
    // What:     `let mut existing: BTreeSet<u64> = currently_locked.iter().copied().collect();` copies the
    //           already locked addresses.
    // Why:      Only changes are passed to the kernel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const existing = new Set(currentlyLocked);
    // ```
    let existing: BTreeSet<u64> = currently_locked.iter().copied().collect();
    // What:     `selected.iter().filter(...).copied().collect()` lists selected pages not already locked;
    //           `existing.iter().filter(...).copied().collect()` lists locked pages no longer selected.
    // Why:      The keeper only changes the pages whose state differs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toLock = [...selected].filter((address) => !existing.has(address));
    // const toUnlock = [...existing].filter((address) => !selected.has(address));
    // ```
    let mut to_lock: Vec<u64> = selected
        .iter()
        .filter(|address| return !existing.contains(address))
        .copied()
        .collect();
    let to_unlock: Vec<u64> = existing
        .iter()
        .filter(|address| return !selected.contains(address))
        .copied()
        .collect();
    // What:     `to_lock.sort_unstable(); to_lock.dedup();` puts the pages in address order without duplicates.
    // Why:      `coalesce_pages` expects sorted addresses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // toLock.sort((a, b) => a - b);
    // toLock = [...new Set(toLock)];
    // ```
    to_lock.sort_unstable();
    to_lock.dedup();
    // What:     `LockChoice { to_lock, to_unlock, needed_pages }` returns the change; no trailing `;` makes it the
    //           answer.
    // Why:      The keeper applies it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { toLock, toUnlock, neededPages: needed_pages };
    // ```
    return LockChoice {
        to_lock,
        to_unlock,
        needed_pages,
    };
}

/// What:
///     Group sorted page addresses into the longest runs of consecutive pages.
///     `pages` is a list of page addresses;
///     `page_size` is one page's byte length.
///     Answers pairs of a range's first address and its byte length.
/// Why:
///     One lock call for a run of pages is cheaper than one call per page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function coalescePages(pages: number[], pageSize: number): [number, number][];
/// ```
pub(crate) fn coalesce_pages(
    pages: &[u64],
    page_size: u64,
) -> Vec<(u64, u64)> {
    // What:     `let mut ranges: Vec<(u64, u64)> = Vec::new();` makes the list of `[start, length]` pairs;
    //           `let mut current: Option<(u64, u64)> = None;` holds the run being extended.
    // Why:      Consecutive pages can share one kernel call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ranges = []; let current = undefined;
    // ```
    let mut ranges: Vec<(u64, u64)> = Vec::new();
    let mut current: Option<(u64, u64)> = None;
    // What:     `for address in pages.iter().copied()` visits each page address in sorted order.
    // Why:      The grouping compares neighbours.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const address of pages) { ... }
    // ```
    for address in pages.iter().copied() {
        // What:     `match current` checks whether the previous run continues at this page.
        // Why:      A gap starts a new run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (current && address === current.start + current.length) { current.length += pageSize; } else { ... }
        // ```
        match current {
            Some((start, length)) if address == start + length => {
                // `current = Some((start, length + page_size));` extends the run by one page.
                current = Some((start, length + page_size));
            }
            _ => {
                // What:     `if let Some(previous) = current.take() { ranges.push(previous); }` saves the old run;
                //           `current = Some((address, page_size))` starts a new one.
                // Why:      The old run ended before this address.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (current) ranges.push(current); current = { start: address, length: pageSize };
                // ```
                if let Some(previous) = current.take() {
                    ranges.push(previous);
                }
                current = Some((address, page_size));
            }
        }
    }
    // What:     `if let Some(last) = current { ranges.push(last); }` saves the final run.
    // Why:      The loop does not close it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (current) ranges.push(current);
    // ```
    if let Some(last) = current {
        ranges.push(last);
    }
    // `ranges` is the answer.
    return ranges;
}
