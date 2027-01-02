//! The handle another thread keeps to stop a Unix listener.
//! Why:
//!  The accepting thread blocks in the kernel and must be woken,
//! and whoever stops waits for the socket to close.

/// The address a listener binds and a client connects to.
/// What:
///     `Address` is the platform address shape the stop connection goes to.
/// Why:
///     Stopping wakes the accepting thread by connecting to the listener's own address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Address } from './connection_address_on_unix.ts';
/// ```
use crate::connection_address_on_unix::Address;
/// Share a value between threads.
/// What:
///     `Arc` is a counted reference,
/// freed when the last clone goes.
/// Why:
///     The stopping thread and the accepting thread share the stop flag and its signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: every object is a shared reference.
/// ```
use std::sync::Arc;
/// A value that is set once and can be waited for.
/// What:
///     `OnceLock` holds nothing until set,
/// and `wait` blocks a thread until then.
/// Why:
///     Whoever stops the listener waits until its socket is closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A promise with its resolver: `Promise.withResolvers<void>()`.
/// ```
use std::sync::OnceLock;
/// A true or false that threads can change safely.
/// What:
///     `AtomicBool` is a boolean several threads may read and write at once.
/// Why:
///     One flag needs no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `let asked = false`.
/// ```
use std::sync::atomic::AtomicBool;
/// How strongly a change to a shared flag is ordered.
/// What:
///     `Ordering` says what other threads must see together with the change.
/// Why:
///     The accepting thread must see the flag set when its waking connection arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: JavaScript runs one thread on a value.
/// ```
use std::sync::atomic::Ordering;

/// What:
///     A handle another thread keeps to stop the accepting.
///     Each field is shared (`Arc`) with the listener.
/// Why:
///     The accepting thread is blocked in the kernel and has to be woken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Stop = { asked: { value: boolean }; closed: PromiseWithResolvers<void>; address: Address };
/// ```
#[derive(Clone)]
pub struct Stop {
    /// Set when somebody wants no more connections accepted.
    pub(crate) asked: Arc<AtomicBool>,
    /// Set once the listening socket is closed.
    pub(crate) closed: Arc<OnceLock<()>>,
    /// Where to connect to wake the accepting thread.
    address: Address,
}

/// Stopping the listener.
impl Stop {
    /// What:
    ///     Asks the listener to close its socket and returns once it is closed.
    /// Why:
    ///     A server of a newer build can take the address as soon as this returns.
    /// Gotcha:
    ///     The listener must be serving on another thread,
    ///     or this waits for good.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async stopAndWait(): Promise<void>
    /// ```
    pub fn stop_and_wait(&self) {
        // `.get()` answers `Some` once set; a second stop finds the work done.
        if self.closed.get().is_some() {
            return;
        }
        // `store(true, SeqCst)` sets the shared flag the accepting thread reads.
        self.asked.store(true, Ordering::SeqCst);
        // A connection to the listener's own address wakes the accepting thread; its answer is discarded.
        let _ = crate::connection_on_unix::connect_raw(&self.address);
        // `.wait()` blocks this thread until the value is set.
        self.closed.wait();
    }
}
