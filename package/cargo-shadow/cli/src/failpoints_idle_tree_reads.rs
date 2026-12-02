//! What:
//! The test-only switches of the idle-trees pass's own reads:
//! a listing that refuses one entry by name,
//! a clock a control moves between two trees,
//! and a dependency-information file that changes while it is read.
//! Why:
//! None of the three can be produced from outside a test build:
//! a folder's modes refuse a whole listing rather than part of it,
//! an `Instant` cannot be made to pass at a chosen point of a walk,
//! and no test can time a build script's write to the moment between a read and the stamp after it.
//! They sit in a file of their own
//! because `src/failpoints.rs` has no code line left (`rust/max-lines`,
//! 300),
//! and they are declared from there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // idle-tree-reads.failpoints.ts (test builds only)
//! export function armListingThatFailsAt(directory: string, entry: string): void
//! export function armLeanClockAfterTrees(trees: number): void
//! export function armAFileThatChangesWhileItIsRead(path: string): void
//! ```

/// What:
/// `use std::cell::Cell;` imports the single-threaded mutable slot type.
/// Why:
/// Each switch is one value that the thread that armed it reads back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let armed: unknown = undefined
/// ```
use std::cell::Cell;
/// What:
/// `use std::cell::RefCell;` imports the slot a value that is not `Copy` is kept in.
/// Why:
/// A directory and an entry's name are paths,
/// and a switch names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let armedPaths: string[] | undefined = undefined
/// ```
use std::cell::RefCell;
/// What:
/// `use std::io::Write;` imports the write the one armed change makes.
/// Why:
/// The change is a byte appended to a real file,
/// so the reader's own comparison sees it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync } from 'node:fs'
/// ```
use std::io::Write;
/// What:
/// `use std::path::Path;` imports the borrowed path type the arms name.
/// Why:
/// Every arm names the one entry its fault reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;

thread_local! {
    /// The one directory whose next listing on this thread refuses one entry by name,
    /// when a control armed one,
    /// or `None` on an ordinary run.
    static LISTING_FAILS_AT_OF: RefCell<Option<(std::path::PathBuf, std::ffi::OsString)>> =
        const { RefCell::new(None) };
    /// The one dependency-information file whose next read on this thread has one byte appended to it while it is read,
    /// when a control armed one,
    /// or `None` on an ordinary run.
    static FILE_CHANGES_WHILE_READ: RefCell<Option<std::path::PathBuf>> = const { RefCell::new(None) };
    /// How many trees the idle-trees pass has read and how many it must read before the clock reads as past its deadline,
    /// when a control armed the clock (`arm_lean_clock_after_trees`),
    /// or `None` on an ordinary run.
    static LEAN_CLOCK_TREES: Cell<Option<(usize, usize)>> = const { Cell::new(None) };
    /// Whether the file system the rule asked about has left by the time the removal of the tree it qualified begins,
    /// when a control armed it (`arm_a_file_system_leaving_at_the_removal`),
    /// or `false` on an ordinary run.
    static A_FILE_SYSTEM_LEAVES_AT_THE_REMOVAL: Cell<bool> = const { Cell::new(false) };
}

/// What:
/// `pub(crate) fn arm_listing_that_fails_at(directory: &Path, entry: &OsStr)` makes the next listing of exactly this directory on this
/// thread report an error at this entry's name instead of the entry,
/// as a listing that fails part of the way does.
/// Why:
/// A listing that fails after some of its entries cannot be produced from outside a test build:
/// the entries come from a directory whose modes a plain user can set,
/// and setting them refuses the whole listing rather than a part of it.
/// The arm names the entry so the control knows which files were read before the failure,
/// which the file system's own listing order would not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armListingThatFailsAt(directory: string, entry: string): void
/// ```
pub(crate) fn arm_listing_that_fails_at(
    directory: &Path,
    entry: &std::ffi::OsStr,
) {
    LISTING_FAILS_AT_OF.with(|slot| {
        *slot.borrow_mut() = Some((directory.to_path_buf(), entry.to_os_string()));
    });
}

/// What:
/// `pub(crate) fn listing_that_fails_at(directory: &Path) -> Option<std::ffi::OsString>` takes the entry a control armed for this
/// directory,
/// and `None` when none was armed for it.
/// Why:
/// The arm reaches one listing of one directory and no other,
/// so a reader that lists many directories cannot be refused by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listingThatFailsAt(directory: string): string | undefined
/// ```
pub(crate) fn listing_that_fails_at(directory: &Path) -> Option<std::ffi::OsString> {
    return LISTING_FAILS_AT_OF.with(|slot| {
        let mut pending = slot.borrow_mut();
        let matches: bool = pending
            .as_ref()
            .is_some_and(|(armed, _entry)| return armed == directory);
        if !matches {
            return None;
        }
        return pending.take().map(|(_armed, entry)| return entry);
    });
}

/// What:
/// `pub(crate) fn arm_lean_clock_after_trees(trees: usize)` makes the idle-trees pass's clock read as past its deadline once this many
/// trees have been read,
/// and `a_tree_was_read` counts them.
/// Why:
/// The deadline is an `Instant`,
/// and no test can make one pass at a chosen point of a walk:
/// a pass that spends its deadline reading is the state Medium 2 of the alpha.22 read found,
/// and it must be reachable without a fixture of thousands of files.
/// Counting trees rather than deadline checks keeps the control independent of how many times a read asks the clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armLeanClockAfterTrees(trees: number): void
/// ```
pub(crate) fn arm_lean_clock_after_trees(trees: usize) {
    LEAN_CLOCK_TREES.with(|slot| {
        slot.set(Some((0, trees)));
    });
}

/// What:
/// `pub(crate) fn disarm_lean_clock()` puts the idle-trees pass's clock back to the wall clock.
/// Why:
/// An armed clock reads as past its deadline for the rest of the thread,
/// so a control that runs a second pass has to put it back or it measures its own arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function disarmLeanClock(): void
/// ```
pub(crate) fn disarm_lean_clock() {
    LEAN_CLOCK_TREES.with(|slot| {
        slot.set(None);
    });
}

/// What:
/// `pub(crate) fn a_tree_was_read()` counts one more tree read by the pass whose clock a control armed.
/// Why:
/// It is the count the armed clock reads,
/// and an unarmed clock counts nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function aTreeWasRead(): void
/// ```
pub(crate) fn a_tree_was_read() {
    LEAN_CLOCK_TREES.with(|slot| {
        if let Some((read, after)) = slot.get() {
            slot.set(Some((read + 1, after)));
        }
    });
}

/// What:
/// `pub(crate) fn lean_clock_has_moved() -> Option<bool>` says whether a control's clock reads as past its deadline,
/// and `None` when no control armed one.
/// Why:
/// The idle-trees pass's deadline asks this before it asks the wall clock,
/// so one arm moves the whole pass's clock and no other pass of the same test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leanClockHasMoved(): boolean | undefined
/// ```
pub(crate) fn lean_clock_has_moved() -> Option<bool> {
    return LEAN_CLOCK_TREES.with(Cell::get).map(|(read, after)| {
        return read >= after;
    });
}

/// What:
/// `pub(crate) fn arm_a_file_system_leaving_at_the_removal()` makes the file system the rule asked about leave at the moment the
/// removal of the tree it qualified begins.
/// Why:
/// The window between the rule's question and the removal's last look is the state issue 6856 is about,
/// and no control can time an unmount into it:
/// the two moments are one protocol apart,
/// and a control may not mount anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armAFileSystemLeavingAtTheRemoval(): void
/// ```
pub(crate) fn arm_a_file_system_leaving_at_the_removal() {
    A_FILE_SYSTEM_LEAVES_AT_THE_REMOVAL.with(|slot| {
        slot.set(true);
    });
}

/// What:
/// `pub(crate) fn the_removal_of_a_qualified_tree_begins()` makes the file system the rule asked about leave,
/// when a control armed that departure.
/// Why:
/// The answer about mounts now is what the removal's last look reads,
/// so the one moment a control needs to reach is the start of that protocol,
/// which is after the rule's question and before the rename.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theRemovalOfAQualifiedTreeBegins(): void
/// ```
pub(crate) fn the_removal_of_a_qualified_tree_begins() {
    let armed: bool = A_FILE_SYSTEM_LEAVES_AT_THE_REMOVAL.with(Cell::take);
    if !armed {
        return;
    }
    crate::lean_mounts::the_file_system_leaves_now();
}

/// What:
/// `pub(crate) fn arm_a_file_that_changes_while_it_is_read(path: &Path)` makes the next read of exactly this file on this thread append
/// one byte to it after the bytes were read and before their stamp is read again.
/// Why:
/// A build script rewriting a dependency-information file while the pass reads it cannot be timed from outside a test build,
/// and the reader has to answer that it did not read the file whole.
/// The arm writes to the file,
/// so the control measures the read's own comparison rather than a flag beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armAFileThatChangesWhileItIsRead(path: string): void
/// ```
pub(crate) fn arm_a_file_that_changes_while_it_is_read(path: &Path) {
    FILE_CHANGES_WHILE_READ.with(|slot| {
        *slot.borrow_mut() = Some(path.to_path_buf());
    });
}

/// What:
/// `pub(crate) fn change_the_file_during_its_read(path: &Path)` appends one byte to the file a control armed,
/// and disarms it.
/// Why:
/// The change has to land between the read and the stamp that follows it,
/// which is the only place the reader can see it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function changeTheFileDuringItsRead(path: string): void
/// ```
pub(crate) fn change_the_file_during_its_read(path: &Path) {
    let armed: Option<std::path::PathBuf> = FILE_CHANGES_WHILE_READ.with(|slot| {
        let mut pending = slot.borrow_mut();
        let matches: bool = pending.as_deref() == Some(path);
        if matches {
            return pending.take();
        }
        return None;
    });
    let Some(target) = armed else {
        return;
    };
    let Ok(mut file) = std::fs::OpenOptions::new()
        .append(true)
        .open(&target)
    else {
        return;
    };
    let _ = file.write_all(b" ");
}
