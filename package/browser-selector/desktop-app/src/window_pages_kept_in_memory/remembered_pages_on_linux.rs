//! Remembers the pages windows touched and forgets pages whose mapping went away.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as remembered from './remembered_pages_on_linux.ts';
//! ```

/// A map that keeps page addresses in order.
/// What:
///     `BTreeMap` is Rust's ordered `Map`.
/// Why:
///     Each address has one remembered page,
/// and the keeper walks them in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Map()`.
/// ```
use std::collections::BTreeMap;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The candidate check needs the server program's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A mapping from `/proc/self/maps`.
/// What:
///     `Mapping` is one virtual memory area.
/// Why:
///     A remembered page is kept only while its mapping still matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Mapping } from './reading_and_choosing_pages_on_linux.ts';
/// ```
use super::reading_and_choosing_pages::Mapping;
/// The program and client file identities.
/// What:
///     `ProgramFiles` names the server program and client file by device and inode.
/// Why:
///     The candidate check skips the client file and recognizes the server program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProgramFiles } from './reading_and_choosing_pages_on_linux.ts';
/// ```
use super::reading_and_choosing_pages::ProgramFiles;
/// One page a window touched.
/// What:
///     `TouchedPage` carries the address,
/// priority and identity.
/// Why:
///     The keeper copies each into the remembered map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TouchedPage } from './tracking_pages_on_linux.ts';
/// ```
use super::tracking_pages_on_linux::TouchedPage;
/// The identity of a page.
/// What:
///     `PageIdentity` names the file and file page,
/// or zeroes for anonymous memory.
/// Why:
///     A replaced file has another inode,
/// so its old pages are forgotten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PageIdentity } from './tracking_pages_on_linux.ts';
/// ```
use super::tracking_pages_on_linux::PageIdentity;

/// What:
///     One remembered page:
///     where it was,
///     which file or anonymous mapping held it,
///     its base priority,
///     and the pass in which a window last touched it.
/// Why:
///     The next lock pass needs all three to keep the page only while it still exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RememberedPage = { identity: PageIdentity; basePriority: number; generation: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub(crate) struct RememberedPage {
    /// The file and file page that held it,
    /// or zeroes for anonymous memory.
    pub(crate) identity: PageIdentity,
    /// Zero for a file page and one for an anonymous page.
    pub(crate) base_priority: u8,
    /// The pass in which a window last touched it.
    pub(crate) generation: u64,
}

/// What:
///     Adds or refreshes every touched page in the map with the current pass number.
///     `remembered` is the map to change;
///     `touched` is the list from the scan;
///     `generation` is the pass number.
/// Why:
///     A page touched again by a later window gets its newer pass and priority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remember(remembered: Map<number, RememberedPage>, touched: TouchedPage[], generation: number): void;
/// ```
pub(crate) fn remember(
    remembered: &mut BTreeMap<u64, RememberedPage>,
    touched: &[TouchedPage],
    generation: u64,
) {
    // What:     `for page in touched` visits each touched page; `.insert(page.address, RememberedPage { ... })`
    //           writes or replaces the map entry for the address.
    // Why:      Replacing a page from an earlier pass moves it to the current pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const page of touched) remembered.set(page.address, { identity: page.identity, basePriority: page.priority, generation });
    // ```
    for page in touched {
        remembered.insert(
            page.address,
            RememberedPage {
                identity: page.identity,
                base_priority: page.priority,
                generation,
            },
        );
    }
}

/// What:
///     Finds the mapping that contains `address`,
///     or nothing when no mapping does.
///     `mappings` is sorted by address as `/proc/self/maps` lists them.
/// Why:
///     A remembered page is kept only while a mapping still covers its address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mappingContaining(mappings: Mapping[], address: number): Mapping | undefined;
/// ```
fn mapping_containing(
    mappings: &[Mapping],
    address: u64,
) -> Option<&Mapping> {
    // What:     `mappings.partition_point(|mapping| mapping.start <= address)` finds the first mapping that
    //           starts after the address; `if index == 0 { return None; }` leaves when none starts before it;
    //           `let mapping = &mappings[index - 1];` takes the one before.
    // Why:      `/proc/self/maps` is sorted by start address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0; while (index < mappings.length && mappings[index].start <= address) index++;
    // if (index === 0) return undefined; const mapping = mappings[index - 1];
    // ```
    let index = mappings.partition_point(|mapping| return mapping.start <= address);
    if index == 0 {
        return None;
    }
    let mapping = &mappings[index - 1];
    // What:     `(address < mapping.end).then_some(mapping)` answers the mapping only when the address is inside it.
    // Why:      An address in a gap between mappings has no mapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return address < mapping.end ? mapping : undefined;
    // ```
    return (address < mapping.end).then_some(mapping);
}

/// What:
///     Whether any current mapping covers `address`.
///     `mappings` is sorted by address as `/proc/self/maps` lists them.
/// Why:
///     A locked page whose mapping is gone was unlocked by the kernel already,
///     and its address must not be passed to `munlock` again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pageIsMapped(mappings: Mapping[], address: number): boolean;
/// ```
pub(crate) fn page_is_mapped(
    mappings: &[Mapping],
    address: u64,
) -> bool {
    // `mapping_containing(mappings, address).is_some()` is true when a mapping covers the address.
    return mapping_containing(mappings, address).is_some();
}

/// What:
///     Removes remembered pages whose mapping is gone or now names another file page.
///     `remembered` is the map to prune;
///     `mappings` is the current map list;
///     `files` identifies the program and client file.
/// Why:
///     A replaced library or a freed heap page must not keep a stale address in the lock list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retainMapped(remembered: Map<number, RememberedPage>, mappings: Mapping[], files: ProgramFiles): void;
/// ```
pub(crate) fn retain_mapped(
    remembered: &mut BTreeMap<u64, RememberedPage>,
    mappings: &[Mapping],
    files: &ProgramFiles,
    page_size_bytes: u64,
) {
    // What:     `remembered.retain(|&address, page| ...)` keeps entries for which the closure answers true;
    //           the closure borrows address and page and maps them to a boolean.
    // Why:      Entries that fail the check are dropped before the selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [address, page] of remembered) { if (!matches(address, page)) remembered.delete(address); }
    // ```
    remembered.retain(|&address, page| {
        // What:     `let Some(mapping) = mapping_containing(mappings, address) else { return false; };` finds the
        //           mapping or drops the entry.
        // Why:      An unmapped page cannot be locked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mapping = mappingContaining(mappings, address); if (!mapping) return false;
        // ```
        let Some(mapping) = mapping_containing(mappings, address) else {
            return false;
        };
        // What:     `let Some(priority) = super::tracking_pages_on_linux::candidate_priority(mapping, files) else
        //           { return false; };` drops pages of mappings this tracker no longer uses.
        // Why:      A mapping changed from candidate to shared or special is not ours to lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const priority = candidatePriority(mapping, files); if (priority === undefined) return false;
        // ```
        let Some(priority) = super::tracking_pages_on_linux::candidate_priority(mapping, files) else {
            return false;
        };
        // What:     `let identity = super::tracking_pages_on_linux::page_identity(mapping, address,
        //           page_size_bytes);` computes the current identity of the address.
        // Why:      A replaced file has another inode and fails the comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const identity = pageIdentity(mapping, address, pageSize);
        // ```
        let identity = super::tracking_pages_on_linux::page_identity(mapping, address, page_size_bytes);
        // `priority == page.base_priority && identity == page.identity` is true when the mapping is unchanged.
        return priority == page.base_priority && identity == page.identity;
    });
}
