//! Page listing chunks and display-order page groups for the desktop peak cache.
//!
//! What:
//! `page_listing_chunks_for_folder` turns one completed folder's scan entries into per-page listing rows;
//! `page_groups` turns a queue's display names into page orderings of queue indices.
//! Why:
//! the cache stores a page's size+time records together,
//! so it needs the page's full listing before it can derive cluster keys and look up one view;
//! the sweep also needs the player's page order,
//! and both must agree with the window's pagination.

/// Import the page index that owns the canonical page grouping and order.
use crate::page_index::PageIndex;
/// Import the folder listing entries reported by the scan walk.
use crate::scan_stream::FolderEntry;
/// Import the path component type and path types for stripping the scan root.
use std::path::{
    Component,
    Path,
    PathBuf,
};
/// Import the listed-file record shared with the cache crate.
use truepeak_core::PrivacyCacheListed;

/// What:
///     `pub(crate) struct PageListingRow` pairs one track's absolute path with the cache listing record
///     (relative folder components,
///     file name,
///     size,
///     mtime and btime).
/// Why:
///     The actor derives cluster keys from the listing and finds each file later under its page,
///     while the desktop keeps using the absolute path for file reads and UI updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PageListingRow = { path: string; listed: PrivacyCacheListed };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct PageListingRow {
    /// Absolute path of the track on disk.
    pub(crate) path: PathBuf,
    /// Listing metadata and relative folder components given to the cache.
    pub(crate) listed: PrivacyCacheListed,
}

/// What:
///     `pub(crate) struct PageListingChunk` carries rows that belong to one page.
/// Why:
///     A folder's own files may cover several root-letter pages (loose files) or one folder page,
///     so rows are grouped by page identity before the actor appends them to that page in walk order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PageListingChunk = { identity: string; rows: PageListingRow[] };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct PageListingChunk {
    /// Stable page identity as `PageIndex` formats it:
    /// `folder:<label>` or `root:<label>`.
    pub(crate) identity: String,
    /// Rows of this page in the order the walk listed them.
    pub(crate) rows: Vec<PageListingRow>,
}

/// What:
///     `impl Drop for PageListingChunk` runs `drop` when the last owner lets go of a chunk;
///     `#[cfg(test)]` builds it in test builds only,
///     and `crate::walked::note` adds the rows to the running thread's count.
/// Why:
///     A test sees on which thread the rows are freed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the garbage collector frees; there is nothing to hook
/// ```
#[cfg(test)]
impl Drop for PageListingChunk {
    /// One count for each row.
    fn drop(&mut self) {
        crate::walked::note(self.rows.len());
    }
}

/// What:
///     `pub(crate) fn relative_folder_parts(root: &Path, folder: &Path) -> Vec<String>` returns the named path
///     components of `folder` below `root`.
/// Why:
///     The cache listing's `folder` field is the folder path relative to the opened root,
///     used only in memory to group a page's files into folder clusters and to name a finished folder for locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const relativeFolderParts = (root: string, folder: string): string[] => {
///   const relative = folder.startsWith(root) ? folder.slice(root.length) : folder;
///   return relative.split("/").filter(Boolean);
/// };
/// ```
pub(crate) fn relative_folder_parts(
    root: &Path,
    folder: &Path,
) -> Vec<String> {
    // What:     Strip the scan root from the folder path, falling back to the whole path when it lies outside.
    // Why:      Every walked directory lies under the root, and a defensive fallback keeps the folder grouping non-empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relative = folder.stripPrefix(root) ?? folder;
    // ```
    let relative: &Path = folder.strip_prefix(root).unwrap_or(folder);
    // What:     Collect the named components as owned strings, skipping root and dot components.
    // Why:      `PrivacyCacheListed.folder` stores the relative folder names as a `Vec<String>`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: string[] = [];
    // for (const component of relative) if (component is a normal name) parts.push(component);
    // ```
    let mut parts: Vec<String> = Vec::new();
    for component in relative.components() {
        if let Component::Normal(name) = component {
            parts.push(name.to_string_lossy().into_owned());
        }
    }
    return parts;
}

/// What:
///     `pub(crate) fn page_listing_chunks_for_folder(root, folder, entries) -> Vec<PageListingChunk>` converts one
///     completed folder's entries into per-page listing chunks.
/// Why:
///     Page rows are appended as each folder completes (its own files before its subfolders),
///     so a page's listing grows in walk order while its first folder's page key stays fixed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pageListingChunksForFolder = (root, folder, entries) => {
///   const folderParts = relativeFolderParts(root, folder);
///   const chunks: PageListingChunk[] = [];
///   ...
///   return chunks;
/// };
/// ```
pub(crate) fn page_listing_chunks_for_folder(
    root: &Path,
    folder: &Path,
    entries: &[FolderEntry],
) -> Vec<PageListingChunk> {
    // What:     Compute the folder path components relative to the opened root once for every row in the folder.
    // Why:      All files listed in this directory share the same folder component list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folderParts = relativeFolderParts(root, folder);
    // ```
    let folder_parts: Vec<String> = relative_folder_parts(root, folder);
    // What:     Keep each page's chunk in first-appearance order and find its slot by identity.
    // Why:      The walk reports folders in walk order, so appending through one slot map preserves each page's order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chunks: PageListingChunk[] = [];
    // const slots = new Map<string, number>();
    // ```
    let mut chunks: Vec<PageListingChunk> = Vec::new();
    let mut slots: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    // What:     For a root-level folder (no relative components), build a page index from its loose file names so
    //           each file gets the canonical A-Z or `#` page identity.
    // Why:      Loose files at the root split across letter pages rather than one folder page, exactly as the UI paginates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootPages = folderParts.length === 0 ? buildPageIndex(entries.map((e) => basename(e.path))) : null;
    // ```
    let root_pages: Option<PageIndex> = if folder_parts.is_empty() {
        let mut names: Vec<String> = Vec::with_capacity(entries.len());
        for entry in entries {
            let name: String = match entry.path.file_name() {
                Some(name) => name.to_string_lossy().into_owned(),
                None => String::new(),
            };
            names.push(name);
        }
        Some(PageIndex::build(&names))
    } else {
        None
    };
    // What:     Walk every entry of the completed folder and append its row to its page's chunk.
    // Why:      Each entry becomes one `PrivacyCacheListed` carrying the folder components and listing metadata.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // entries.forEach((entry, index) => {
    //   const identity = rootPages ? rootPages.identityAt(rootPages.pageOfIndex(index)) : `folder:${folderParts[0]}`;
    //   const name = basename(entry.path);
    //   const listed = { folder: folderParts, name, size: entry.size, mtimeNs: entry.mtimeNs, btimeNs: entry.btimeNs };
    //   append(chunks, slots, identity, { path: entry.path, listed });
    // });
    // ```
    for (index, entry) in entries.iter().enumerate() {
        // What:     Resolve this row's page identity: the root letter page for a loose file, or the top folder page.
        // Why:      Folder pages group every subfolder of a top-level folder, while loose files group by first letter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const identity = rootPages
        //   ? (rootPages.identityAt(rootPages.pageOfIndex(index)) ?? "")
        //   : `folder:${folderParts[0]}`;
        // ```
        let identity: String = match &root_pages {
            Some(pages) => {
                let mut found: String = String::new();
                if let Some(position) = pages.page_of_index(index)
                    && let Some(page) = pages.page(position)
                {
                    found = page.identity.clone();
                }
                found
            }
            None => format!("folder:{}", folder_parts[0]),
        };
        // What:     Read the file's name for the cache's size+name record and delete-record input.
        // Why:      The `Listed.name` is the bare file name, without any directory part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = basename(entry.path);
        // ```
        let name: String = match entry.path.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => String::new(),
        };
        // What:     Build the cache listing record from the scan metadata and relative folder components.
        // Why:      The cache derives stat IDs and cluster keys from exactly these fields, never from the path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed: PrivacyCacheListed = {
        //   folder: folderParts, name, size: entry.size, mtimeNs: entry.mtimeNs, btimeNs: entry.btimeNs,
        // };
        // ```
        let listed: PrivacyCacheListed = PrivacyCacheListed {
            folder: folder_parts.clone(),
            name,
            size: entry.size,
            mtime_ns: entry.mtime_ns,
            btime_ns: entry.btime_ns,
        };
        // What:     Find or create this page's chunk slot.
        // Why:      One folder's loose files may belong to several letter pages, while folder files share one page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let slot = slots.get(identity);
        // if (slot === undefined) { slot = chunks.length; slots.set(identity, slot); chunks.push({ identity, rows: [] }); }
        // ```
        let slot: usize = match slots.get(&identity).copied() {
            Some(slot) => slot,
            None => {
                let slot: usize = chunks.len();
                slots.insert(identity.clone(), slot);
                chunks.push(PageListingChunk {
                    identity,
                    rows: Vec::new(),
                });
                slot
            }
        };
        // What:     Append this file's row to its page chunk.
        // Why:      The walk's file order inside the folder becomes the page's row order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // chunks[slot]!.rows.push({ path: entry.path.clone(), listed });
        // ```
        chunks[slot].rows.push(PageListingRow {
            path: entry.path.clone(),
            listed,
        });
    }
    return chunks;
}

/// What:
///     `pub(crate) fn page_groups(display_names: &[String]) -> Vec<Vec<usize>>` returns every page's queue indices
///     in page display order.
/// Why:
///     The sweep walks pages in the order the user sees them,
///     so the first page's rows are filled before later pages,
///     and each group is one page lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pageGroups = (displayNames: string[]): number[][] => {
///   const index = PageIndex.build(displayNames);
///   return [...index.pages()].map((page) => [...page.indices()]);
/// };
/// ```
pub(crate) fn page_groups(display_names: &[String]) -> Vec<Vec<usize>> {
    // What:     Build the canonical page index once from the display names.
    // Why:      It owns the folder/letter bucketing and the display order the window uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = PageIndex.build(displayNames);
    // ```
    let index: PageIndex = PageIndex::build(display_names);
    // What:     Collect one owned index vector per page in display order.
    // Why:      The sweep needs indices into the queue, not copies of every path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const groups: number[][] = [];
    // for (const page of index.pages()) groups.push([...page.indices()]);
    // return groups;
    // ```
    let mut groups: Vec<Vec<usize>> = Vec::with_capacity(index.page_count());
    for page in index.pages() {
        let mut indices: Vec<usize> = Vec::with_capacity(page.indices().len());
        for queue_index in page.indices() {
            indices.push(*queue_index as usize);
        }
        groups.push(indices);
    }
    return groups;
}
