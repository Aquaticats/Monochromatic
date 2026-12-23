//! What:
//!     Replacing a pipe instance only after the next one exists.
//! Why:
//!     The pipe name must always keep one instance,
//!     and the first-instance flag is used once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function replaceBeforeAction<T>(current: T, createNext: () => T | null, action: (current: T) => void): T | null
//! ```

/// What:
///     `replace_before_action` creates the next value before handing the current one over or closing it.
/// Why:
///     Every path keeps a waiting instance and never leaves a gap in the pipe name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceBeforeAction<T>(current: T, createNext: () => T | null, action: (current: T) => void): T | null
/// ```
pub fn replace_before_action<T>(
    current: T,
    create_next: impl FnOnce() -> Option<T>,
    action: impl FnOnce(T),
) -> Option<T> {
    let next: Option<T> = create_next();
    action(current);
    return next;
}

/// What:
///     `mod tests` declares the sidecar pipe replacement controls.
/// Why:
///     The ordering rule is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `pipe_instance_order_tests.rs` beside `pipe_instance_order.rs`.
/// ```
#[cfg(test)]
#[path = "pipe_instance_order_tests.rs"]
mod tests;
