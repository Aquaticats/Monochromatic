//! The `Default` implementation of the ring producer,
//! kept beside its own file.
//!
//! What:
//! `Default` builds the same empty producer as `new`.
//! Why:
//! Rust's lint expects `new` beside a `Default` implementation,
//! and moving this small block out keeps `ring_producer.rs` within its code-line budget.

/// Import the producer whose default this block builds.
/// What:
///     `RingProducer` is the write end of the sample ring.
/// Why:
///     The `impl Default` block names the type it fills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RingProducer } from "./ring_producer";
/// ```
use crate::RingProducer;

/// What:
///     `impl Default for RingProducer` builds the same value as `new`.
/// Why:
///     Rust's lint expects `new` beside a `Default` implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static default(): RingProducer { return RingProducer.new(); }
/// ```
impl Default for RingProducer {
    /// What:
    ///     `fn default() -> RingProducer` calls `new`.
    /// Why:
    ///     Lets callers build the part with `Default`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static default(): RingProducer { return RingProducer.new(); }
    /// ```
    fn default() -> RingProducer {
        return RingProducer::new();
    }
}
