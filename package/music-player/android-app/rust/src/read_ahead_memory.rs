//! The memory accounting behind the Android player's held files:
//! the chosen memory limit,
//! the room a held track may take,
//! and the weakly held list of files read for what is heard.
//! It lives apart from the held-file logic so each file stays within the code-line budget.

/// What:
///      `use monochromatic_file_read_ahead::{HeldFile, WeakHeldFile};`.
///  From the shared file-read-ahead crate:
///  `HeldFile` is one file being read ahead,
///  and `WeakHeldFile` points at one without keeping it alive.
///  Their siblings are the owning held-file handle and its reader type,
///  which the other read-ahead files use directly.
/// Why:
///      The list of heard files must hold weak pointers so it never keeps a finished file in memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HeldFile, WeakHeldFile } from "file-read-ahead";
/// ```
use monochromatic_file_read_ahead::{
    HeldFile,
    WeakHeldFile,
};
/// The rule that turns a memory limit into room for passing use.
/// What:
///      `use truepeak_core::cache_budget;`.
///  The shared rule that turns a memory limit into room for passing use.
/// Why:
///      This crate uses the desktop player's memory budget rather than a second formula of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cacheBudget } from "./cache_budget";
/// ```
use truepeak_core::cache_budget;
/// Numbers that threads change together without a lock.
/// What:
///      `use std::sync::atomic::{AtomicUsize, Ordering};`.
///  `AtomicUsize` is a pointer-width unsigned integer that threads change without a lock;
///  its siblings are `AtomicU32`/`AtomicU64`/`AtomicI32`;
///  pointer-width fits the byte counts this module stores.
///  `Ordering` picks how strongly an atomic access synchronizes with other threads.
/// Why:
///      The memory limit and the measured bytes are read and changed by several threads at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: shared numbers use Atomics with JS's own ordering names.
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// A lock over the list of files read for what is heard.
/// What:
///      `use std::sync::{Mutex, PoisonError};`.
///  `Mutex<T>` lets one thread at a time use a `T`;
///  its sibling `RwLock<T>` allows many readers,
///  which this short list does not need.
///  `PoisonError` is the error a lock returns after its holder panicked.
/// Why:
///      The list of heard files is shared by the worker and the measuring threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: no lock is needed on a single JS thread.
/// ```
use std::sync::{
    Mutex,
    PoisonError,
};

/// The chosen memory limit in bytes,
/// or zero while it is the automatic one.
static CHOSEN_CAP: AtomicUsize = AtomicUsize::new(0);

/// Bytes the tracks being measured hold between them.
pub(super) static MEASURING: AtomicUsize = AtomicUsize::new(0);

/// The files read for what is heard or for the track that follows,
/// held weakly so a list entry never keeps a file alive.
static HEARD_HELD: Mutex<Vec<WeakHeldFile>> = Mutex::new(Vec::new());

/// Lists `file` among the files read for what is heard,
/// forgetting the ones nobody holds any more.
pub(super) fn list_heard(file: &HeldFile) {
    let mut held = HEARD_HELD.lock().unwrap_or_else(PoisonError::into_inner);
    // `retain` keeps only the entries that still point at a file.
    held.retain(|weak| return weak.upgrade().is_some());
    held.push(file.downgrade());
}

/// The bytes the files read for what is heard hold now,
/// the playing one and the next one together.
pub(super) fn heard_held_bytes() -> usize {
    let held = HEARD_HELD.lock().unwrap_or_else(PoisonError::into_inner);
    let mut total = 0_usize;
    for weak in held.iter() {
        if let Some(file) = weak.upgrade() {
            total = total.saturating_add(file.held_bytes());
        }
    }
    return total;
}

/// Takes note of the memory limit as it was last chosen,
/// in whole megabytes;
/// nothing means automatic.
pub(crate) fn note_memory_limit(megabytes: Option<usize>) {
    let cap = megabytes.map_or(0, cache_budget::chosen_cap);
    CHOSEN_CAP.store(cap, Ordering::Relaxed);
}

/// The bytes a held track may take now.
pub(crate) fn room_bytes() -> usize {
    let cap = match CHOSEN_CAP.load(Ordering::Relaxed) {
        0 => cache_budget::automatic_cap(),
        chosen => chosen,
    };
    return cache_budget::transient_for_cap(cap);
}
