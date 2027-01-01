//! The read end of the sample ring,
//! lent to an output and given back when the output closes,
//! so the next output goes on with the very next sample.

/// What:
///     `use std::sync::{Arc, Mutex};`.
///     `Arc` is a pointer several owners share,
///     counted safely across threads (its sibling `Rc` stays on one).
///     `Mutex` lets one thread at a time use the value inside.
/// Why:
///     The worker and the output's function both reach the place the read end comes home to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // nothing to import: an object reference is shared
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// What:
///     `use ringbuf::HeapCons;`.
///     The read ("consumer") end of a fixed-size queue of samples kept on the heap.
/// Why:
///     It is what is lent and given back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the reading side of a queue
/// ```
use ringbuf::HeapCons;

/// What:
///     `Arc<Mutex<Option<HeapCons<f32>>>>`:
///     a shared,
///     locked slot that holds the read end or nothing (`None`).
///     `f32` is a 32-bit float,
///     the sample format of the output (its sibling `i16` is a 16-bit integer).
/// Why:
///     The lock is taken when a stream closes and when one opens,
///     both on the worker's thread,
///     never while the audio thread fills a block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RingHome = { consumer: Consumer | undefined };
/// ```
pub type RingHome = Arc<Mutex<Option<HeapCons<f32>>>>;

/// What:
///     A record holding the read end while an output uses it,
///     and the slot it returns to.
/// Why:
///     The output owns the function that holds this record;
///     closing the output destroys the function,
///     which sends the read end home with every sample not yet played.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LentRing = { consumer: Consumer | undefined; home: RingHome };
/// ```
pub struct LentRing {
    /// The read end,
    /// or `None` once it has been sent home.
    pub consumer: Option<HeapCons<f32>>,
    /// Where it goes back to.
    home: RingHome,
}

/// The read end an output borrowed,
/// reached by the function that fills the output.
/// Taking the read end out of its home.
impl LentRing {
    /// What:
    ///     `home.lock()` waits for the lock and `.take()` moves the value out,
    ///     leaving `None`.
    ///     `.ok()` turns the lock's success-or-failure into present-or-absent,
    ///     `and_then` chains the two.
    /// Why:
    ///     `None` means there is no ring to give to a new output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static borrow(home: RingHome): LentRing | undefined
    /// ```
    #[must_use]
    pub fn borrow(home: &RingHome) -> Option<LentRing> {
        let Ok(mut slot) = home.lock() else {
            return None;
        };
        let consumer = slot.take()?;
        // What:     `Some(...)` is the "there is one" form of an optional value.
        // Why:      The ring was home and is now lent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { consumer, home };
        // ```
        return Some(LentRing {
            consumer: Some(consumer),
            home: Arc::clone(home),
        });
    }
}

/// What:
///     `impl Drop` gives the record a destructor,
///     run when its owner lets go of it.
/// Why:
///     Closing a stream,
///     or failing to open one,
///     returns the read end with no further call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { this.home.consumer = this.consumer; }
/// ```
impl Drop for LentRing {
    /// Puts the read end back.
    fn drop(&mut self) {
        // What:     `if let Ok(mut slot) = ...` runs the body only when the lock is usable.
        //           `*slot = ...` writes into the locked place.
        // Why:      A lock is unusable only after a panic, and then nothing reopens anyway.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // home.consumer = this.consumer;
        // ```
        if let Ok(mut slot) = self.home.lock() {
            *slot = self.consumer.take();
        }
    }
}

/// The read end goes out and comes home.
#[cfg(test)]
#[path = "lent_ring_tests.rs"]
mod tests;
