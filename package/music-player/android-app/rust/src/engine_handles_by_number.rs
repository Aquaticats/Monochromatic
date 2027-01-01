//! The playing engines Kotlin names by number.
//!
//! What:
//! Kotlin holds a number that is never used twice,
//! and each call looks the engine up while holding a share of it for the length of the call.
//! Why:
//! a call that arrives after `nativeEngineRelease`,
//! or that races it on another thread,
//! must never reach freed memory:
//! it finds a living engine or none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const engines = new Map<number, { lock(): Mutex<Engine> }>();
//! ```

/// What:
///      `use crate::engine::Engine;` names the sibling module's playing engine,
///      the value a handle stands for.
/// Why:
///      The table stores living engines and returns one borrowed through its lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Engine } from "./engine";
/// ```
use crate::engine::Engine;
/// A sorted map from number to engine;
/// TS would use a `Map`.
use std::collections::BTreeMap;
/// The counter giving each engine its number without a lock.
use std::sync::atomic::{
    AtomicI64,
    Ordering,
};
/// What:
///      `Arc` is a shared reference that frees the engine when its last holder lets go;
///      `Mutex` guards the engine so two callers never hold its mutable methods at once;
///      `MutexGuard` is the temporary owner of that guard;
///      `PoisonError::into_inner` recovers the guard after a panicking caller.
/// Why:
///      A call and a release on different threads can hold the same entry,
///      and two callers of one engine need their calls to take turns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arc, Mutex, MutexGuard, PoisonError } from "std/sync";
/// ```
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
    PoisonError,
};

/// The living engines,
/// guarded by the lock the map's readers and writers share.
static ENGINES: Mutex<BTreeMap<i64, Arc<Mutex<Engine>>>> = Mutex::new(BTreeMap::new());
/// The number the next engine gets;
/// zero means "no engine" to Kotlin,
/// so counting starts at one.
static NEXT_NUMBER: AtomicI64 = AtomicI64::new(1);

/// One engine a call has found living,
/// held so a release on another thread cannot free it before the call ends.
pub(crate) struct HeldEngine {
    /// The shared engine behind the number this call looked up.
    engine: Arc<Mutex<Engine>>,
}

/// Keep one engine and give its number.
pub(crate) fn register(engine: Engine) -> i64 {
    // What:     `NEXT_NUMBER.fetch_add(1, Ordering::Relaxed)` takes the next unused number.
    // Why:      A released number must never name a later engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = nextNumber++;
    // ```
    let number: i64 = NEXT_NUMBER.fetch_add(1, Ordering::Relaxed);
    // What:     `Arc::new(Mutex::new(engine))` puts the engine behind a shared, locked cell.
    // Why:      Calls on several threads share it, and its mutable methods need one caller at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = new Mutex(engine);
    // ```
    let held: Arc<Mutex<Engine>> = Arc::new(Mutex::new(engine));
    // What:     Lock the table and insert the new entry under its number.
    // Why:      Every later call finds the engine by that number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // engines.lock().set(number, held);
    // ```
    ENGINES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(number, held);
    return number;
}

/// Share the engine with this number,
/// or `None` when the number is zero or was released.
pub(crate) fn held_engine(number: i64) -> Option<HeldEngine> {
    // What:     Lock the table and clone the `Arc` stored under this number.
    // Why:      The clone keeps the engine alive after the table lock is let go,
    //           and a missing number answers `None`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const engine = engines.lock().get(number)?.clone();
    // ```
    let found: Option<Arc<Mutex<Engine>>> = ENGINES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&number)
        .cloned();
    // What:     `found?` yields the shared engine, or returns `None` from this function when absent.
    // Why:      Zero and a released number must find no engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (found === undefined) return undefined;
    // ```
    let engine: Arc<Mutex<Engine>> = found?;
    // What:     Wrap the shared engine in its caller's hold.
    // Why:      The call locks the engine from this value, which outlives its own lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { engine };
    // ```
    return Some(HeldEngine {
        engine,
    });
}

/// What a call does with the engine it found.
impl HeldEngine {
    /// Lock the engine for this call.
    pub(crate) fn lock(&self) -> MutexGuard<'_, Engine> {
        // What:     Take the engine lock, recovering it if a past caller panicked while holding it.
        // Why:      Two threads calling one engine must take turns,
        //           and one bad call must not leave every later call refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.engine.lock(PoisonError.intoInner);
        // ```
        return self.engine.lock().unwrap_or_else(PoisonError::into_inner);
    }
}

/// Forget the engine with this number and drop it when no call still holds it.
/// A second release,
/// or zero,
/// does nothing.
pub(crate) fn release(number: i64) {
    // What:     Remove the entry while the table lock is held, then let the lock go before dropping it.
    // Why:      Dropping the engine joins its worker thread,
    //           which must not happen while the table blocks every other call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removed = engines.lock().delete(number);
    // ```
    let removed: Option<Arc<Mutex<Engine>>> = {
        let mut engines = ENGINES.lock().unwrap_or_else(PoisonError::into_inner);
        engines.remove(&number)
    };
    if let Some(engine) = removed {
        // What:     Drop the table's share; the engine frees now unless a call still holds a clone.
        // Why:      A call that already found it goes on safely, and a later call finds nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // engine.release();
        // ```
        drop(engine);
    }
}
