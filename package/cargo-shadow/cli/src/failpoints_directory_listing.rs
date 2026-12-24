//! What:
//! A switch that makes one entry of one folder's listing fail,
//! as a listing that fails part of the way does.
//! Why:
//! No folder of a test's own can be made to open and then fail at a later entry,
//! so the control of that answer needs the failure put into the listing itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function armListingThatFailsAt(directory: string, entry: string): void
//! ```

/// What:
///     `RefCell` is a box whose content can be changed through a shared reference,
///     with the borrow checked while the program runs.
///     Its sibling `Cell` only swaps whole values in and out.
/// Why:
///     The armed switch holds two owned strings,
///     which are taken out in place rather than copied as `Cell` would need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a module-level `let` can be reassigned.
/// ```
use std::cell::RefCell;
/// What:
///     `OsString` is an owned file name as the operating system writes it,
///     which need not be valid text (its sibling `String` must be).
/// Why:
///     A directory entry's name is compared as the file system holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string
/// ```
use std::ffi::OsString;
/// What:
///     `fs` is the standard library's file system module,
///     whose `DirEntry` is one entry of a listing.
/// Why:
///     The switch stands between the listing and the code that reads its entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Dirent } from 'node:fs'
/// ```
use std::fs;
/// What:
///     `io` is the module of input and output errors.
/// Why:
///     The armed entry is answered as the error a real listing would give.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
/// ```
use std::io;
/// What:
///     `Path` is a borrowed file system path and `PathBuf` an owned one.
/// Why:
///     The folder to fail is named by the caller and kept until its listing comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

// What: `thread_local! { static ...: RefCell<Option<(PathBuf, OsString)>> }` is one variable per thread, holding the armed folder
// and entry name, or `None` when nothing is armed. `thread_local!` is a macro of the standard library.
// Why: tests run beside each other on threads of their own, and one test's switch must not fail another's listing.
//
// In TS you'd write (pseudocode):
// ```ts
// let armed: [string, string] | undefined
// ```
thread_local! {
    static ARMED: RefCell<Option<(PathBuf, OsString)>> = const { RefCell::new(None) };
}

/// What:
///     `arm_listing_that_fails_at` makes the next listing of `directory` on this thread fail when it reaches the entry named `entry`.
/// Why:
///     The control of a listing that fails part of the way arms it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function armListingThatFailsAt(directory: string, entry: string): void
/// ```
pub(crate) fn arm_listing_that_fails_at(
    directory: &Path,
    entry: &str,
) {
    // What: `ARMED.with(|slot| ...)` lends this thread's variable to a closure, Rust's arrow function written `|x| body`,
    // and `*slot.borrow_mut() = Some(..)` writes into the box. `to_path_buf` and `OsString::from` copy the borrowed texts.
    // Why: the switch outlives the call that arms it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // armed = [directory, entry]
    // ```
    ARMED.with(|slot| {
        *slot.borrow_mut() = Some((directory.to_path_buf(), OsString::from(entry)));
    });
}

// What: `Cell<usize>` is a per-thread box holding a count that is read and replaced whole; `usize` is an unsigned whole number
// wide enough to count anything in memory (its siblings `u32` and `u64` have a width of their own).
// Why: a step that lists one folder twice needs the failure in the second listing.
//
// In TS you'd write (pseudocode):
// ```ts
// let listingsBefore = 0
// ```
thread_local! {
    static LISTINGS_BEFORE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What:
///     `arm_listing_that_fails_at_after` arms the same failure for the listing of `directory` that comes after `listings` whole ones.
/// Why:
///     The toolchain step lists the process table for the environments and again for the uses,
///     and the control of the second one has to let the first through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function armListingThatFailsAtAfter(directory: string, entry: string, listings: number): void
/// ```
pub(crate) fn arm_listing_that_fails_at_after(
    directory: &Path,
    entry: &str,
    listings: usize,
) {
    arm_listing_that_fails_at(directory, entry);
    // `set` replaces the count.
    LISTINGS_BEFORE.with(|left| left.set(listings));
}

/// What:
///     `is_this_listing` says whether this listing of the armed folder is the one to fail,
///     counting down the ones to let through.
/// Why:
///     The countdown is read where the switch is taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isThisListing = (): boolean => listingsBefore === 0 ? true : (listingsBefore -= 1, false)
/// ```
fn is_this_listing() -> bool {
    // What: `with` lends the box to the closure, `get` reads it, and the closure's last value is the answer.
    // Why: one call both reads and counts down.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (listingsBefore === 0) return true; listingsBefore -= 1; return false
    // ```
    return LISTINGS_BEFORE.with(|left| {
        if left.get() == 0 {
            return true;
        }
        left.set(left.get() - 1);
        return false;
    });
}

/// What:
///     `with_the_armed_failure` is the listing of `directory` as `entries` gives it,
///     with the armed entry turned into an error.
///     `impl Iterator<Item = ...>` means "some sequence of these",
///     without naming its type.
/// Why:
///     The listing under test then runs its own error arm on a real folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function* withTheArmedFailure(directory: string, entries: Iterable<Dirent>): Iterable<Dirent | Error>
/// ```
pub(crate) fn with_the_armed_failure(
    directory: &Path,
    entries: fs::ReadDir,
) -> impl Iterator<Item = io::Result<fs::DirEntry>> {
    // What: `take_if` empties the box and answers its content only when the closure says yes; `.map(..)` then keeps the
    // entry name of the pair. `Option` is Rust's "value or nothing".
    // Why: the switch fires once and only for its own folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = armed?.[0] === directory ? armed[1] : undefined
    // ```
    let refused: Option<OsString> = ARMED.with(|slot| {
        return slot
            .borrow_mut()
            .take_if(|(armed, _entry)| return armed == directory && is_this_listing())
            .map(|(_armed, entry)| return entry);
    });
    // What: `entries.map(move |listing| ...)` rewrites each entry as it is read. `move` gives the closure its own `refused`,
    // `?` hands an error of the real listing through unchanged, and `Err(io::Error::other(..))` is the failure this makes.
    // Why: only the armed entry differs from a real listing.
    // Gotcha: the entry is read lazily, when the caller asks for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entries.map((entry) => entry.name === refused ? new Error(...) : entry)
    // ```
    return entries.map(move |listing| {
        let entry: fs::DirEntry = listing?;
        if refused.as_deref() == Some(entry.file_name().as_os_str()) {
            return Err(io::Error::other(format!(
                "the entry {:?} was refused",
                entry.file_name()
            )));
        }
        return Ok(entry);
    });
}
