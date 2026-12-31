//! Opening a lost sound output again:
//! the rules both music players share.
//!
//! Files in dependency order:
//! `recovery.rs`,
//! `lent_ring.rs`,
//! `pull_out.rs`;
//! none uses another.
//!
//! In TypeScript terms:
//! a package index that re-exports two small modules.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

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
///     `mod pull_out;` compiles `pull_out.rs`.
/// Why:
///     Telling a pulled-out output from a moved one is the third subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pullOut from "./pull_out";
/// ```
mod pull_out;

/// What:
///     The same re-export for the watch.
/// Why:
///     Any player of a PipeWire system can feed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./pull_out";
/// ```
pub use self::pull_out::{
    OutputWatch,
    Plugged,
    SETTLE_BEFORE_VERDICT,
    Verdict,
};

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
