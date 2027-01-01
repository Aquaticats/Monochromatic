//! Which levels were forgotten and not yet dropped by the peak cache's thread.
//!
//! The controller tells that thread to forget a level and does not wait.
//! Until the thread has done it,
//! its table still holds the old level,
//! so this record keeps that level from coming back.

/// Import TS's `Map` under its Rust name.
/// What:
///     `HashMap<K, V>` maps keys to values.
/// Why:
///     Each forgotten path is stored with the number of the message that forgot it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Map.
/// ```
use std::collections::HashMap;
/// Import paths.
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one.
/// Why:
///     The record is keyed by track path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import what two threads can share.
/// What:
///     `Arc` is a counted shared pointer (its sibling `Rc` stays on one thread),
///     `Mutex` lets one thread at a time into its value,
///     and `AtomicU64` is a number several threads read and write without a lock.
/// Why:
///     Clones of the cache handle see one record,
///     and the cache's thread says how far it got without taking the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has one thread, so plain fields would do.
/// ```
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicU64,
        Ordering,
    },
};

/// What:
///     The paths waiting and the number of the last message sent.
///     `u64` is a 64-bit count (its sibling `u32` could wrap in a long run).
/// Why:
///     Both change together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Waiting = { sent: bigint; paths: Map<string, bigint> };
/// ```
#[derive(Default)]
struct Waiting {
    /// Number of the last forget message.
    sent: u64,
    /// Each forgotten path and the number of the message that forgot it.
    paths: HashMap<PathBuf, u64>,
}

/// The shared record of levels forgotten but not yet dropped.
/// What:
///     `#[derive(Clone, Default)]` writes the copying and the empty value for us;
///     a clone shares the same record.
/// Why:
///     Every clone of the cache handle must answer alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ForgottenLevels { done: bigint; waiting: Waiting }
/// ```
#[derive(Clone, Default)]
pub(crate) struct ForgottenLevels {
    /// The record itself,
    /// held only for a few map lookups and never across a wait.
    waiting: Arc<Mutex<Waiting>>,
    /// Number of the last forget message the cache's thread has carried out.
    pub(crate) done: Arc<AtomicU64>,
}

/// What:
///     `impl ForgottenLevels` holds its methods.
/// Why:
///     The handle notes paths and asks about them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of class ForgottenLevels.
/// ```
impl ForgottenLevels {
    /// Note paths about to be forgotten and give the number their message carries.
    /// What:
    ///     `&[PathBuf]` lends the paths.
    /// Why:
    ///     The cache's thread reports this number when it is done.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// note(paths: string[]): bigint
    /// ```
    pub(crate) fn note(
        &self,
        paths: &[PathBuf],
    ) -> u64 {
        // `unwrap_or_else` takes the lock even after another thread failed while holding it.
        let mut waiting = self
            .waiting
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        waiting.sent += 1;
        // `let` copies the number out so that the loop below may change the map.
        let ticket: u64 = waiting.sent;
        for path in paths {
            waiting.paths.insert(path.clone(), ticket);
        }
        // The tail expression is the return value.
        return ticket;
    }

    /// Whether the table may still hold a level of this path that was forgotten.
    /// What:
    ///     `&Path` lends the path;
    /// `bool` is TS's `boolean`.
    /// Why:
    ///     Such a level must not start a track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isPending(path: string): boolean
    /// ```
    pub(crate) fn is_pending(
        &self,
        path: &Path,
    ) -> bool {
        let mut waiting = self
            .waiting
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // `Ordering::Acquire` makes what the cache's thread did before storing the number visible here.
        let done: u64 = self.done.load(Ordering::Acquire);
        // What:     All messages were carried out, so the whole record goes.
        // Why:      It stays as small as what is on its way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (done >= waiting.sent) { waiting.paths.clear(); return false; }
        // ```
        if done >= waiting.sent {
            waiting.paths.clear();
            return false;
        }
        // `match` asks whether the path is there with a number not yet reached.
        return match waiting.paths.get(path) {
            Some(ticket) => *ticket > done,
            None => false,
        };
    }
}
