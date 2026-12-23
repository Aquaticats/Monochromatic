//! What:
//!     Counting active pipe connection places globally and per user.
//! Why:
//!     One user must not take every place,
//!     and a refused connection must not change any count.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class ConnectionLimits { tryAcquire(user: string): ConnectionSlot | null }
//! ```

/// What:
///     `std::collections::HashMap` counts places per user.
/// Why:
///     Each user gets their own small number of simultaneous connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map().
/// ```
use std::collections::HashMap;
/// What:
///     `std::sync::{ Arc, Mutex, atomic::{ AtomicUsize, Ordering } }` share the counts between the listener and worker.
/// Why:
///     A slot returned by the listener releases its counts when its worker drops it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared connection counters.
/// ```
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicUsize,
        Ordering,
    },
};

/// What:
///     `ConnectionLimits` holds the global and per-user connection caps.
/// Why:
///     The pipe listener asks it for one slot before serving a client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConnectionLimits { constructor(maxActive: number, maxPerUser: number) }
/// ```
pub struct ConnectionLimits {
    /// Active connections on all users.
    active: Arc<AtomicUsize>,
    /// Active connections per user key.
    per_user: Arc<Mutex<HashMap<String, usize>>>,
    /// Global connection cap.
    max_active: usize,
    /// Per-user connection cap.
    max_per_user: usize,
}

/// What:
///     `ConnectionSlot` owns one acquired connection place and releases it on drop.
/// Why:
///     A slot adds counts only when acquired and always takes the same counts off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConnectionSlot { drop(): void }
/// ```
pub struct ConnectionSlot {
    /// Shared global counter.
    active: Arc<AtomicUsize>,
    /// Shared per-user map.
    per_user: Arc<Mutex<HashMap<String, usize>>>,
    /// The user this slot belongs to.
    user: String,
}

/// What:
///     `impl Drop for ConnectionSlot` releases the global place and the user's place once.
/// Why:
///     A worker that ends releases its counts even on panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// drop(): void { ... }
/// ```
impl Drop for ConnectionSlot {
    /// What:
    ///     `drop` decrements both counts.
    /// Why:
    ///     Counts stay exact across every acquire and release.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drop(): void
    /// ```
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::SeqCst);
        if let Ok(mut map) = self.per_user.lock() {
            let count: &mut usize = map.entry(self.user.clone()).or_insert(0);
            *count = count.saturating_sub(1);
        }
    }
}

/// The acquire operation of `ConnectionLimits`.
impl ConnectionLimits {
    /// What:
    ///     `new` builds limits with the given global and per-user caps.
    /// Why:
    ///     The listener sets the caps once at startup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(maxActive: number, maxPerUser: number)
    /// ```
    pub fn new(
        max_active: usize,
        max_per_user: usize,
    ) -> Self {
        return Self {
            active: Arc::new(AtomicUsize::new(0)),
            per_user: Arc::new(Mutex::new(HashMap::new())),
            max_active,
            max_per_user,
        };
    }

    /// What:
    ///     `try_acquire` returns a slot when both caps allow one more connection.
    /// Why:
    ///     A refused connection leaves every count unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tryAcquire(user: string): ConnectionSlot | null
    /// ```
    pub fn try_acquire(
        &self,
        user: &str,
    ) -> Option<ConnectionSlot> {
        let mut map = self.per_user.lock().ok()?;
        let already: usize = *map.get(user).unwrap_or(&0);
        let cap: usize = crate::connection_keys::cap_for_key(user, self.max_per_user);
        if self.active.load(Ordering::SeqCst) >= self.max_active || already >= cap {
            return None;
        }
        self.active.fetch_add(1, Ordering::SeqCst);
        map.insert(user.to_string(), already.saturating_add(1));
        return Some(ConnectionSlot {
            active: self.active.clone(),
            per_user: self.per_user.clone(),
            user: user.to_string(),
        });
    }
}

/// What:
///     `mod tests` declares the sidecar connection limit controls.
/// Why:
///     The overcommit bugs are pure count logic tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `connection_limits_tests.rs` beside `connection_limits.rs`.
/// ```
#[cfg(test)]
#[path = "connection_limits_tests.rs"]
mod tests;
