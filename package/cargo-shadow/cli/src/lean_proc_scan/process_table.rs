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
///     `UnreadTable` says the process table was not read whole:
///     it could not be listed at all,
///     or its listing broke off.
///     It is the error side of the scan's `Result`,
///     the sibling of `ScanReport`.
/// Why:
///     A process the listing never reached may use anything,
///     so no report exists then.
///     Code that wants one has to say what it does without it,
///     which an empty list of uses with a mark beside it did not make it do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnreadTable = { why: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnreadTable {
    /// The sentence a report prints:
    /// what could not be read,
    /// and the kernel's reason.
    pub why: String,
}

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
    // What: `match` takes the two sides of the `Result`; `return Err(..)` leaves at once with the refusal.
    // Why: a folder that cannot be opened answers for no process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let opened; try { opened = fs.opendirSync(procRoot) } catch (error) { throw new UnreadTable(...) }
    // ```
    let opened: fs::ReadDir = match fs::read_dir(proc_root) {
        Ok(found) => found,
        Err(error) => {
            return Err(UnreadTable {
                why: format!(
                    "the process table could not be listed ({}: {error})",
                    proc_root.display()
                ),
            });
        }
    };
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
    let mut found: Vec<fs::DirEntry> = Vec::new();
    for listing in entries {
        // What: each entry of a listing is itself a `Result`.
        // Why: skipping a failed one would answer a table with processes missing from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (listing instanceof Error) throw new UnreadTable(...)
        // ```
        match listing {
            Ok(entry) => found.push(entry),
            Err(error) => {
                return Err(UnreadTable {
                    why: format!(
                        "the process table could be read only in part (the listing of {} broke off: {error})",
                        proc_root.display()
                    ),
                });
            }
        }
    }
    return Ok(found);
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
