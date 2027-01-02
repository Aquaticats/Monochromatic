//! The queue and the callback shared by the systems that receive opens while the program runs.
//!
//! An open that arrives before the program has registered its callback waits in a queue.
//! The program calls [`DeliveryState::deliver_to`];
//! the queued opens are handed to that callback in arrival order,
//! then every later open directly.
//!
//! The callback runs one call at a time,
//! so it must return without calling `deliver_to` again.

/// Imports the double-ended queue.
/// What:
///     `VecDeque` is a growable queue that pushes and pops at either end,
///     the sibling of the plain `Vec` and the borrowed slice `&[T]`.
/// Why:
///     Opens that arrive before the program is ready wait in first-in-first-out order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VecDeque<T> = T[];
/// ```
use std::collections::VecDeque;
/// Imports the shared owner,
/// the lock and the lock guard.
/// What:
///     `Arc` counts the owners of one value across threads,
///     the sibling of the single-thread `Rc`;
///     `Mutex` gives its holders turns;
///     `MutexGuard` is the borrow a lock hands back.
/// Why:
///     The thread that receives an open and the program's thread share the queue and the callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference and the queue runs on one thread.
/// ```
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
};

/// Imports what one received open call says.
/// What:
///     `Opened` holds the paths and the activation token of one open.
/// Why:
///     The queue and the callback carry this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Opened } from './lib';
/// ```
use crate::Opened;

/// What:
///     `Callback` is a shared function that takes one `Opened` and may be called from any thread.
/// Why:
///     The program registers the callback,
///     and `Arc` lets the receiving thread call it later,
///     after the registration returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Callback = (opened: Opened) => void;
/// ```
type Callback = Arc<dyn Fn(Opened) + Send + Sync>;

/// What:
///     `Waiting` is the callback when one is registered and the opens that came before it.
/// Why:
///     The program registers its callback after the receiver is created;
///     an open in between waits here instead of being lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Waiting = { queued: Opened[]; callback?: Callback };
/// ```
struct Waiting {
    /// The opens that arrived before a callback was registered.
    queued: VecDeque<Opened>,
    /// The registered callback,
    /// or `None` while the program has not registered one.
    callback: Option<Callback>,
}

/// What:
///     `DeliveryState` is the queue and the callback of one receiver,
///     shared between the receiving thread and the program's thread.
/// Why:
///     The Linux served object and the macOS delegate method both push opens here,
///     and the holder both hands the state to the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DeliveryState { order: Mutex<()>; state: Mutex<Waiting>; }
/// ```
pub(crate) struct DeliveryState {
    /// One turn at a time for handing an open over,
    /// so the queue's order is the callback's order.
    order: Mutex<()>,
    /// The queue and the callback behind their lock.
    state: Mutex<Waiting>,
}

/// What:
///     `lock_recovering` takes `mutex`'s guard,
///     also after a panic poisoned the lock,
///     and hands the state inside back.
///     `T` is the guarded type.
/// Why:
///     A panicking callback must not make the holder answer no opens at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockRecovering<T>(mutex: Mutex<T>): T {
///   try { return mutex.lock(); } catch (poisoned) { return poisoned.inner; }
/// }
/// ```
pub(crate) fn lock_recovering<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // What:     `mutex.lock()` is `Ok(guard)` or `Err(poisoned)`;
    //           `into_inner()` takes the state out of the poison error.
    // Why:      Every holder here guards a queue or a callback that stays usable after a panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mutex.lock(); // a JS lock has no poison state
    // ```
    return match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
}

/// Methods of `DeliveryState`.
impl DeliveryState {
    /// What:
    ///     `new` builds a state with an empty queue and no callback.
    /// Why:
    ///     The holder starts with neither and registers the callback once the program exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): DeliveryState { return new DeliveryState(mutex(), mutex({ queued: [], callback: undefined })); }
    /// ```
    pub(crate) fn new() -> DeliveryState {
        // What:     `Mutex::new(())` is a lock that guards no value of its own;
        //           `VecDeque::new()` is an empty queue;
        //           `Mutex::new(Waiting { .. })` guards both fields.
        // Why:      Nothing waits and no callback exists yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new DeliveryState(mutex(), mutex({ queued: [], callback: undefined }));
        // ```
        return DeliveryState {
            order: Mutex::new(()),
            state: Mutex::new(Waiting {
                queued: VecDeque::new(),
                callback: None,
            }),
        };
    }

    /// What:
    ///     `open_received` takes one answered open:
    ///     to the callback when one is registered,
    ///     otherwise into the waiting queue.
    /// Why:
    ///     The receiving thread calls this while answering the open,
    ///     so the open is stored at once and the program's work happens later.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openReceived(opened: Opened): void {
    ///   using _ = this.order.lock();
    ///   const callback = this.state.lock().callback;
    ///   if (callback) callback(opened); else this.state.lock().queued.push(opened);
    /// }
    /// ```
    pub(crate) fn open_received(
        &self,
        opened: Opened,
    ) {
        // What:     `lock_recovering(&self.order)` takes the one delivery turn and holds it
        //           until this function returns, so no two opens are handed over out of order.
        // Why:      The callback must see the opens in the order they arrived.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const turn = this.order.lock();
        // ```
        let _turn: MutexGuard<'_, ()> = lock_recovering(&self.order);
        // What:     `registered` is a copy of the registered function's shared owner, or `None`;
        //           the state's lock is given back at the end of this block.
        // Why:      The callback is called without the state's lock held,
        //           so it may take other locks of the program freely.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const callback = this.state.lock().callback;
        // ```
        let registered: Option<Callback> = {
            let waiting: MutexGuard<'_, Waiting> = lock_recovering(&self.state);
            match waiting.callback.as_ref() {
                Some(found) => Some(Arc::clone(found)),
                None => None,
            }
        };
        // What:     `match` calls the callback when there is one and queues the open otherwise.
        // Why:      An open that arrives before the wiring waits for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (registered) registered(opened); else { this.state.lock().queued.push(opened); }
        // ```
        match registered {
            Some(callback) => callback(opened),
            None => {
                let mut waiting: MutexGuard<'_, Waiting> = lock_recovering(&self.state);
                waiting.queued.push_back(opened);
            }
        }
    }

    /// What:
    ///     `deliver_to` registers `callback` and hands it every open that arrived before,
    ///     in arrival order.
    /// Why:
    ///     `deliver` is the program's callback;
    ///     the program calls this once the engine can take the opens;
    ///     an open that came while the window was being built is not lost;
    ///     the callback runs during the call,
    ///     so it hands the songs on and returns at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// deliverTo(callback: Callback): void {
    ///   using _ = this.order.lock();
    ///   const waiting = this.state.lock(); waiting.callback = callback;
    ///   const queued = waiting.queued.splice(0);
    ///   for (const opened of queued) callback(opened);
    /// }
    /// ```
    pub(crate) fn deliver_to(
        &self,
        deliver: impl Fn(Opened) + Send + Sync + 'static,
    ) {
        // What:     `Arc::new(deliver)` puts the function behind a shared owner that the
        //           receiving thread can clone; its type is the alias `Callback`.
        // Why:      Every later open gets a clone of this one shared owner.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const callback: Callback = (opened) => deliver(opened);
        // ```
        let callback: Callback = Arc::new(deliver);
        // What:     The turn keeps the queue's drain and every later open in one order.
        // Why:      Otherwise an open could jump ahead of the queued ones.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const turn = this.order.lock();
        // ```
        let _turn: MutexGuard<'_, ()> = lock_recovering(&self.order);
        // What:     Under the state's lock, `std::mem::take` replaces the queue with an empty one
        //           and gives the old queue back; the callback is stored for later opens.
        // Why:      The queued opens are called outside the state's lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waiting = this.state.lock(); waiting.callback = callback;
        // const queued = waiting.queued.splice(0); // state lock released here
        // ```
        let queued: VecDeque<Opened> = {
            let mut waiting: MutexGuard<'_, Waiting> = lock_recovering(&self.state);
            waiting.callback = Some(Arc::clone(&callback));
            std::mem::take(&mut waiting.queued)
        };
        // The loop hands each queued open over in the order it arrived.
        for opened in queued {
            callback(opened);
        }
    }
}
