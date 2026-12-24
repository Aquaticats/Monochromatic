//! The handle for a system whose notifications the player cannot post yet:
//! every message goes to the window,
//! a lasting state once for each time it begins.
//!
//! macOS and Windows use it (D122 left their notification code to a later step).

/// What:
///     `AtomicU8` is a byte that threads change without a lock;
///     `Ordering` says how strictly.
///     Its eight bits are enough for the three states.
/// Why:
///     Copies of the handle share which states hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let holding = new Set<LastingState>();
/// ```
use std::sync::atomic::{
    AtomicU8,
    Ordering,
};
/// What:
///     `Arc` is a pointer to one value that several owners share.
/// Why:
///     Every copy of the handle reads the same byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: objects are shared by reference.
/// ```
use std::sync::Arc;

/// What:
///     The types of the parent module.
/// Why:
///     This handle answers the same calls as the Linux one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ... } from './state_and_event_notification';
/// ```
use super::{
    InApp,
    LastingState,
    NotificationWords,
    StateAndEventNotificationConfig,
};

/// What:
///     The handle;
///     `Clone` copies share the record of the states that hold.
/// Why:
///     The window feeds it as it feeds the Linux one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StateAndEventNotifier { began(state, words) {} ended(state) {} happened(words) {} shutdown() {} }
/// ```
#[derive(Clone)]
pub struct StateAndEventNotifier {
    /// One bit for each lasting state that holds.
    holding: Arc<AtomicU8>,
    /// Shows a message in the window.
    in_app: InApp,
}

/// Methods of this `StateAndEventNotifier`.
impl StateAndEventNotifier {
    /// Build the handle with no state holding.
    pub fn spawn(config: StateAndEventNotificationConfig) -> StateAndEventNotifier {
        return StateAndEventNotifier {
            // `Arc::new` shares the byte among copies.
            holding: Arc::new(AtomicU8::new(0)),
            in_app: config.in_app,
        };
    }

    /// What:
    ///     `began` shows `words` if `state` did not hold before.
    ///     `1 << (state as u8)` is the state's own bit;
    ///     `fetch_or` sets it and returns the byte as it was.
    /// Why:
    ///     A state is told once each time it begins.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (!holding.has(state)) { holding.add(state); inApp(words); }
    /// ```
    pub fn began(
        &self,
        state: LastingState,
        words: NotificationWords,
    ) {
        let bit = 1_u8 << (state as u8);
        // `SeqCst` is the strictest ordering, and nothing here is hot enough to want a looser one.
        if self.holding.fetch_or(bit, Ordering::SeqCst) & bit == 0 {
            (self.in_app)(words);
        }
    }

    /// Note that `state` is over,
    /// so that its next beginning is told.
    pub fn ended(
        &self,
        state: LastingState,
    ) {
        // `!` flips the bits: every bit but this state's stays.
        self.holding.fetch_and(!(1_u8 << (state as u8)), Ordering::SeqCst);
    }

    /// Show what happened once.
    pub fn happened(
        &self,
        words: NotificationWords,
    ) {
        (self.in_app)(words);
    }

    /// There is nothing to take back.
    pub fn shutdown(&self) {}
}
