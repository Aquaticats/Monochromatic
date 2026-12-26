//! How a drive wait reports and how an opening is told to have been given up.

/// What:
///     `Update` is the enum of messages the engine sends to the window,
///     including
///     `DriveNotAnswering`.
/// Why:
///     `UpdateDelivery` and `CallbackDelivery` carry one update from the watchdog thread to
///     the window's callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Update } from './command';
/// ```
use crate::command::Update;
/// What:
///     `PlayerError` is the desktop player's one error type;
///     its `Io` variant carries an
///     `std::io::Error`.
/// Why:
///     A wait ended by a newer command is reported as `PlayerError::Io` with the interrupted
///     kind,
///     so callers can tell that case from a broken song.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlayerError } from './error';
/// ```
use crate::error::PlayerError;
/// What:
///     `Error` is the operating system error value,
///     and `ErrorKind` classifies it;
///     `ErrorKind::Interrupted` is the kind this file uses for a wait ended by a newer command.
/// Why:
///     `wait_ended_error` builds `Error::new(ErrorKind::Interrupted, ...)`,
///     and
///     `is_wait_ended` checks that kind to recognise the same error after it travels as a
///     `PlayerError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no Node equivalent: an Error with a string code such as 'ABORT_ERR'
/// ```
use std::io::{
    Error,
    ErrorKind,
};
/// What:
///     `Arc` shares the delivery callback between the window and the watchdog thread
///     (sibling `Rc` cannot cross threads);
///     `Mutex` lets only one thread call the boxed callback at a time;
///     `PoisonError` recovers the lock if a callback panicked.
/// Why:
///     The watchdog holds its own reference to the delivery,
///     and each notice must reach the
///     window's callback without two threads entering it at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a shared callback plus a mutex; JS callbacks are shared without a lock
/// ```
use std::sync::{
    Arc,
    Mutex,
    PoisonError,
};

/// Where an update from the watchdog is delivered.
pub(crate) trait UpdateDelivery: Send + Sync {
    /// Deliver one update to the window.
    fn send_update(
        &self,
        update: Update,
    );
}

/// Wraps a controller callback so the watchdog thread can deliver through it.
struct CallbackDelivery {
    /// The callback behind a lock.
    callback: Mutex<Box<dyn Fn(Update) + Send>>,
}

/// Delivering through the locked callback.
impl UpdateDelivery for CallbackDelivery {
    /// Call the callback under the lock.
    fn send_update(
        &self,
        update: Update,
    ) {
        let callback = self.callback.lock().unwrap_or_else(PoisonError::into_inner);
        (*callback)(update);
    }
}

/// Split a controller callback into the shared delivery and an equally behaving callback.
pub(crate) fn callback_and_delivery(
    on_update: Box<dyn Fn(Update) + Send>
) -> (Arc<dyn UpdateDelivery>, Box<dyn Fn(Update) + Send>) {
    let delivery: Arc<dyn UpdateDelivery> = Arc::new(CallbackDelivery {
        callback: Mutex::new(on_update),
    });
    let for_callback = Arc::clone(&delivery);
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "the controller stores a boxed dyn Fn callback and no named function can implement Fn without a closure"
        )
    )]
    let callback: Box<dyn Fn(Update) + Send> =
        Box::new(move |update| for_callback.send_update(update));
    return (delivery, callback);
}

/// Words of the error that an opening given up for a newer command carries.
const WAIT_ENDED_WORDS: &str = "a newer command ended the wait for the drive";

/// The error an opening carries when a newer command ended its wait.
pub(crate) fn wait_ended_error() -> PlayerError {
    return PlayerError::Io(Error::new(ErrorKind::Interrupted, WAIT_ENDED_WORDS));
}

/// Whether `error` says a newer command ended the wait.
pub(crate) fn is_wait_ended(error: &PlayerError) -> bool {
    return matches!(
        error,
        PlayerError::Io(cause)
            if cause.kind() == ErrorKind::Interrupted && cause.to_string() == WAIT_ENDED_WORDS
    );
}
