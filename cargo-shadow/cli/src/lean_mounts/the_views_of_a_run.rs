//! What:
//! The mount readings a run has made,
//! oldest first,
//! of which every judgement is asked of the newest.
//! Why:
//! A run takes a quarter of an hour and worktrees are removed while it runs,
//! so the mounts are read again when the pins are judged (issue 7267).
//! One reading serves all the steps that judge together.
//! An older reading stays where it is,
//! because a loan of it may still be in use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const views: MountTable[] = []
//! export const newest = (): MountTable | undefined => views.at(-1)
//! export const add = (mounts: MountTable): MountTable => { views.push(mounts); return mounts }
//! ```

/// Import the cell that is filled once.
/// What:
///     `OnceLock` is the standard library's cell that any thread may read and that takes a value one time;
///     `Mutex` and `RwLock` are its locking siblings.
/// Why:
///     A chain of such cells grows by one reading at a time and needs no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a variable that is assigned once.
/// ```
use std::sync::OnceLock;

/// Import the three readings.
/// What:
///     The type each link of the chain holds.
/// Why:
///     It is what a judgement is asked of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MountTable } from '../lean_mounts.ts'
/// ```
use super::MountTable;

/// What:
///     `struct View` is one reading and the cell for the one made after it.
///     `Box<View>` is an owned value on the heap;
///     a `View` cannot hold a `View` directly,
///     since it would have no size.
/// Why:
///     The newest reading is found by walking the chain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type View = { mounts: MountTable; newer?: View }
/// ```
struct View {
    /// The mounts as they were read.
    mounts: MountTable,
    /// The reading made after this one,
    /// when there is one.
    newer: OnceLock<Box<View>>,
}

/// The first reading of this process.
/// What:
///     `static` is one value for the whole process.
static FIRST: OnceLock<View> = OnceLock::new();

/// What:
///     `fn newest_view` is the last link of the chain,
///     or `None` before the first reading.
///     The `?` returns `None` at once when the first cell is empty.
/// Why:
///     Reading and adding both start there.
///     A run makes a reading where judging begins,
///     so the walk is a few steps long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newestView = (): View | undefined => { let view = first; while (view?.newer) view = view.newer; return view }
/// ```
fn newest_view() -> Option<&'static View> {
    let mut view: &'static View = FIRST.get()?;
    // `while let Some(newer)` goes on as long as there is a newer link.
    while let Some(newer) = view.newer.get() {
        view = newer;
    }
    // `Some(view)` is the present case of `Option`.
    return Some(view);
}

/// What:
///     `pub(super) fn newest` lends the newest reading,
///     or `None` when there is none.
///     `&'static` is a loan that lasts as long as the process.
/// Why:
///     Every judgement of a path is asked of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newest = (): MountTable | undefined => newestView()?.mounts
/// ```
pub(super) fn newest() -> Option<&'static MountTable> {
    // `match` takes the view out, lends its reading, and keeps the absent case absent.
    return match newest_view() {
        Some(view) => Some(&view.mounts),
        None => None,
    };
}

/// What:
///     `pub(super) fn add` makes `mounts` the newest reading.
///     `set` fills an empty cell and answers an error when it is full,
///     and `assert!` ends the program then.
/// Why:
///     A run adds one where judging begins,
///     always from its one main thread,
///     so the cell it fills is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const add = (mounts: MountTable): MountTable => { const view = { mounts }; const last = newestView(); last ? (last.newer = view) : (first = view); return mounts }
/// ```
pub(super) fn add(mounts: MountTable) -> &'static MountTable {
    // What: `View { .. }` builds the link with an empty cell for the next one.
    // Why: both branches below store it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const view: View = { mounts }
    // ```
    let view: View = View {
        mounts,
        newer: OnceLock::new(),
    };
    // What: `match` picks the cell after the last link, or the first cell; `Box::new` moves the link to the heap for the
    // chain to own.
    // Why: the reading has to stay where loans of it point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // last ? (last.newer = view) : (first = view)
    // ```
    let filled: bool = match newest_view() {
        Some(last) => last.newer.set(Box::new(view)).is_ok(),
        None => FIRST.set(view).is_ok(),
    };
    assert!(filled, "two threads made a reading of the mounts at once");
    // `expect` takes the reading out, since one was just stored.
    return newest().expect("a reading of the mounts was just made");
}
