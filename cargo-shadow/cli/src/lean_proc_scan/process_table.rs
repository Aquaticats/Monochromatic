//! What:
//! The one listing of the process table,
//! the refusal a table that was not read whole answers,
//! and the line a step prints for what it then kept.
//! Why:
//! Every removal that rests on "no process uses this" asks through here,
//! so none of them takes a table it could not read for an empty or a shorter one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function listProcessTable(procRoot: string): fs.Dirent[] // throws UnreadTable
//! ```

/// What:
/// `pub use monochromatic_old_leftover_removal::process_table::UnreadTable;` names the refusal of a table that was not read whole.
/// Why:
/// The steps of this crate name it from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { UnreadTable } from 'old-leftover-removal';
/// ```
pub use monochromatic_old_leftover_removal::process_table::UnreadTable;

/// What:
/// `use monochromatic_old_leftover_removal::process_table::{open_process_table, whole_listing};` imports the opening of the table and the collecting of its entries,
/// shared with the Podman program.
/// Why:
/// This crate puts its test switch between the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openProcessTable, wholeListing } from 'old-leftover-removal';
/// ```
use monochromatic_old_leftover_removal::process_table::{
    open_process_table,
    whole_listing,
};

/// What:
///     `fs` is the standard library's file system module.
/// Why:
///     The process table is a folder,
///     and this file lists it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs'
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed file system path (its sibling `PathBuf` owns its text).
/// Why:
///     The listing only looks at the path it is lent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;

/// What:
///     `list_process_table` reads every entry of the procfs at `proc_root`,
///     or answers why it could not.
///     `Result<Vec<fs::DirEntry>, UnreadTable>` is either the whole list or the refusal,
///     never a shorter list.
/// Why:
///     Every question a removal asks the process table goes through this one listing,
///     so a listing that breaks off is never taken for a shorter table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listProcessTable(procRoot: string): fs.Dirent[] // throws UnreadTable
/// ```
pub(crate) fn list_process_table(proc_root: &Path) -> Result<Vec<fs::DirEntry>, UnreadTable> {
    let opened: fs::ReadDir = open_process_table(proc_root)?;
    // What: `#[cfg(not(test))]` and `#[cfg(test)]` compile one of the two lines: the shipped program reads the listing as it is,
    // and a test build reads it through the switch that makes one entry fail.
    // Why: no real folder can be made to break off in the middle of its listing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = underTest ? withTheArmedFailure(procRoot, opened) : opened
    // ```
    #[cfg(not(test))]
    let entries: fs::ReadDir = opened;
    #[cfg(test)]
    let entries = crate::failpoints::directory_listing::with_the_armed_failure(proc_root, opened);
    return whole_listing(proc_root, entries);
}

/// What:
///     `unread_table_line` is the one line a step prints for everything it kept because the process table was not read.
///     `&[UnreadTable]` borrows one refusal for each thing kept (its sibling `Vec` would take the list over),
///     and `Option<String>` is that line or nothing.
/// Why:
///     A step says once that the table could not be read and that what was due stays,
///     with how many stayed,
///     and says nothing when nothing did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unreadTableLine = (unread: UnreadTable[], stay: string): string | undefined =>
///     unread[0] && `  ${unread[0].why}, so ${unread.length} ${stay}`
/// ```
pub(crate) fn unread_table_line(
    unread: &[UnreadTable],
    stay: &str,
) -> Option<String> {
    // What: `first()?` answers the first entry, or returns nothing from this function when the list is empty.
    // Why: the reason is the same sentence for every one of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = unread[0]; if (first === undefined) return undefined
    // ```
    let first: &UnreadTable = unread.first()?;
    return Some(format!("  {}, so {} {stay}", first.why, unread.len()));
}
