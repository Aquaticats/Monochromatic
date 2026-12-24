//! What a press of a button calls,
//! the same on every system.

/// Imports the shared pointer through which a listener holds the callback.
use std::sync::Arc;

/// What a press of a button calls,
/// with the button's key.
/// `Arc<dyn Fn(&str) ...>` is a shared function that threads may call.
pub type OnPress = Arc<dyn Fn(&str) + Send + Sync + 'static>;

/// Make an `OnPress` of a function.
/// `'static` says the function keeps nothing borrowed,
/// because it is called after this call returned.
pub fn on_press(call: impl Fn(&str) + Send + Sync + 'static) -> OnPress {
    return Arc::new(call);
}
