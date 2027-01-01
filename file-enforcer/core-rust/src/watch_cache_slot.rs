//! What:
//!  Registers one watch connection's cache in the server state and removes it when the watch ends.
//! Why:
//!  Client requests share the cache only while a watch is attached;
//!  when the last watch leaves,
//!  the server keeps no cached copies for later requests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class WatchCacheSlot { constructor(shared: Shared, cache: Arc<Mutex<WatchCache>>); close(): void }
//! ```

/// Imports `Shared` from `crate::server`.
use crate::server::Shared;
/// Imports `WatchCache` from `crate::watch_cache`.
use crate::watch_cache::WatchCache;
/// Imports `Arc`,
/// `Mutex` from `std::sync`,
/// the shared pointer and lock that let a client request read the same cache.
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///  Registers one watch connection's cache in the server state and removes it when the watch ends.
/// Why:
///  Client requests share the cache only while a watch is attached;
///  when the last watch leaves,
///  the server keeps no cached copies for later requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchCacheSlot { constructor(shared: Shared, cache: Arc<Mutex<WatchCache>>); close(): void }
/// ```
pub(super) struct WatchCacheSlot<'a> {
    /// The shared server state whose slot names the cache.
    shared: &'a Shared,
}

/// What:
///  Building and dropping the registration.
/// Why:
///  The registration must happen before the first cycle and go on every return path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchCacheSlot { static register(shared, cache): WatchCacheSlot }
/// ```
impl<'a> WatchCacheSlot<'a> {
    /// What:
    ///  Publish the cache handle to the server state.
    /// Why:
    ///  A client request clones it under the run lock and validates the same cached facts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function register(shared: Shared, cache: Arc<Mutex<WatchCache>>): WatchCacheSlot
    /// ```
    pub(super) fn register(
        shared: &'a Shared,
        cache: Arc<Mutex<WatchCache>>,
    ) -> WatchCacheSlot<'a> {
        // What: Put the cache handle in the shared slot when the slot can be locked.
        // Why: A poisoned slot leaves clients on the ordinary full-scan path instead of failing.
        if let Ok(mut slot) = shared.watch_cache.lock() {
            *slot = Some(cache);
        }
        return WatchCacheSlot {
            shared,
        };
    }
}

/// What:
///  Dropping the registration.
/// Why:
///  The slot goes and the shared state releases its last handle when this watch returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WatchCacheSlot { close(): void }
/// ```
impl Drop for WatchCacheSlot<'_> {
    /// Clear the shared slot;
    /// a poisoned slot is already unusable.
    fn drop(&mut self) {
        if let Ok(mut slot) = self.shared.watch_cache.lock() {
            *slot = None;
        }
    }
}
