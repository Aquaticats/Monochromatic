//! At most one owner of one cache folder works at a time in this process.
//!
//! What:
//! an owner claims its folder's key before it reads the writer number or any file,
//! and gives the claim back when its thread ends.
//! A second owner of the same folder waits on its own thread.
//! Why:
//! every owner of one process writes under the same writer number,
//! so two at once would mix their records in one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claim = await locks.acquire(folderKey, { signal });
//! ```

/// A sorted set of the claimed keys;
/// TS would use a `Set`.
use std::collections::BTreeSet;
/// The lock around the set and the signal a waiting owner sleeps on.
use std::sync::{
    Condvar,
    Mutex,
    PoisonError,
};

/// Keys claimed now.
/// The lock is needed because claiming is "look,
/// then add" and a waiter sleeps until a key is freed.
static HELD: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
/// Signalled when a key is freed or a waiting owner was closed.
static FREED: Condvar = Condvar::new();

/// One folder's claim,
/// given back when this value is dropped (also while a panic unwinds).
pub(crate) struct FolderClaim {
    /// The claimed key.
    key: String,
}

/// Give the claim back.
impl Drop for FolderClaim {
    /// Free the key and wake the owners waiting for it.
    fn drop(&mut self) {
        HELD.lock().unwrap_or_else(PoisonError::into_inner).remove(&self.key);
        FREED.notify_all();
    }
}

/// Gives the answer whether a waiting claim's caller is still wanted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface GiveUp { giveUp(): boolean; }
/// ```
pub(crate) trait GiveUp {
    /// Answer true when the caller was closed or ended and wants no claim.
    fn give_up(&self) -> bool;
}

/// Claim one folder,
/// waiting while another owner holds it,
/// or `None` once `give_up` says the caller is no longer wanted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function claim(key: string, giveUp: GiveUp): Promise<FolderClaim | undefined>
/// ```
pub(crate) fn claim(
    key: &str,
    give_up: impl GiveUp,
) -> Option<FolderClaim> {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    loop {
        if give_up.give_up() {
            return None;
        }
        // What:     `insert` answers true only when the key was not there yet.
        if held.insert(key.to_owned()) {
            return Some(FolderClaim { key: key.to_owned() });
        }
        tracing::info!("waiting for the music folder's earlier owner to finish");
        held = FREED.wait(held).unwrap_or_else(PoisonError::into_inner);
    }
}

/// Wake every waiting claim so it asks its `GiveUp` again.
pub(crate) fn wake_waiting_claims() {
    // Taking the lock first means no waiter is between its `give_up` question and its sleep.
    let held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    FREED.notify_all();
    drop(held);
}
