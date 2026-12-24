//! The native owners Kotlin names by number.
//!
//! What:
//! Kotlin holds a number that is never used twice,
//! and each native call looks the owner up and keeps its own share of it for the length of the call.
//! Why:
//! a call that runs while `close()` releases the owner,
//! or that comes after it,
//! must never reach freed memory:
//! it finds a living owner or none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const owners = new Map<number, Owner>();
//! ```

/// A sorted map from number to owner;
/// TS would use a `Map`.
use std::collections::BTreeMap;
/// The counter giving each owner its number without a lock.
use std::sync::atomic::{
    AtomicI64,
    Ordering,
};
/// `Arc` is a shared reference that frees the value when its last holder lets go;
/// the lock guards the map,
/// which calls from several threads read and change.
use std::sync::{
    Arc,
    Mutex,
    PoisonError,
};
/// The owner type.
use crate::music_folder_library_worker::MusicFolderLibraryWorker;

/// The living owners.
static OWNERS: Mutex<BTreeMap<i64, Arc<MusicFolderLibraryWorker>>> = Mutex::new(BTreeMap::new());
/// The number the next owner gets;
/// 0 means "no owner" to Kotlin.
static NEXT_NUMBER: AtomicI64 = AtomicI64::new(1);

/// Keep one owner and give its number.
pub(crate) fn register(owner: MusicFolderLibraryWorker) -> i64 {
    let number: i64 = NEXT_NUMBER.fetch_add(1, Ordering::Relaxed);
    OWNERS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(number, Arc::new(owner));
    return number;
}

/// Share the owner with this number,
/// or `None` when it was released.
pub(crate) fn owner(number: i64) -> Option<Arc<MusicFolderLibraryWorker>> {
    // What:     `cloned` copies the shared reference, not the owner.
    return OWNERS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&number)
        .cloned();
}

/// Close the owner with this number and forget it.
/// A second release does nothing.
pub(crate) fn release(number: i64) {
    let removed: Option<Arc<MusicFolderLibraryWorker>> = OWNERS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(&number);
    if let Some(gone) = removed {
        gone.close();
    }
}
