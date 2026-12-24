//! Opening a lost sound output again:
//! the rules both music players share.
//!
//! Files in dependency order:
//! `recovery.rs`,
//! `lent_ring.rs`;
//! neither uses the other.
//!
//! In TypeScript terms:
//! a package index that re-exports two small modules.

/// What:
///     `mod recovery;` compiles `recovery.rs` as a private part of this crate.
/// Why:
///     The waits and the telling are one subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as recovery from "./recovery";
/// ```
mod recovery;

/// What:
///     `mod lent_ring;` compiles `lent_ring.rs`.
/// Why:
///     The ring's read end is the other subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as lentRing from "./lent_ring";
/// ```
mod lent_ring;

/// What:
///     `pub use` makes names of a private module part of the crate's public surface.
/// Why:
///     Callers write `sound_output_recovery::Recovery`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./recovery";
/// ```
pub use self::recovery::{
    FIRST_RETRY_WAIT,
    LONGEST_RETRY_WAIT,
    PAUSED_LONGEST_RETRY_WAIT,
    Recovery,
    SETTLE_AFTER_LOSS,
    TELL_AFTER,
};

/// What:
///     The same re-export for the ring.
/// Why:
///     Both players lend the read end to their output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./lent_ring";
/// ```
pub use self::lent_ring::{
    LentRing,
    RingHome,
};
