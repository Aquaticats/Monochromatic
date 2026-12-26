//! The word that says whether a held commit's settlement may clear a reference lock.
//! Why:
//!  A landing that waits for a lock may clear one a proof proves stale,
//! while a command resuming a held commit never removes one;
//!  several folders name this choice,
//! so it lives in a folder of its own below them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Clearing = 'Never' | 'Proved';
//! ```

/// Whether a settlement may remove a reference lock that the judgement proves stale.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Clearing {
    /// Never remove one:
    /// the caller is a command resuming work,
    /// not a landing.
    Never,
    /// Clear the ones a proof reaches,
    /// as the landing that waits for them does.
    Proved,
}
