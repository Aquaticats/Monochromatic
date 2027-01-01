//! What:
//!     The state words the three backends' listing printers write.
//! Why:
//!     A kept listing is read by the printer's own states,
//!     never by a guess.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // listing-states.ts
//! ```

/// What:
///     Every state word any backend's printer writes.
/// Why:
///     A listing line must carry one of these states after its label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// LISTING_STATES.has('in shutdown'); // true
/// ```
pub(crate) const LISTING_STATES: [&str; 48] = [
    "no state",
    "running",
    "idle",
    "paused",
    "in shutdown",
    "shut off",
    "crashed",
    "pmsuspended",
    "active",
    "build",
    "building",
    "deleted",
    "deleting",
    "error",
    "hard_reboot",
    "migrating",
    "password",
    "reboot",
    "rebuild",
    "rescue",
    "rescued",
    "rescuing",
    "resize",
    "resized",
    "resuming",
    "revert_resize",
    "shelved",
    "shelved_offloaded",
    "shelving",
    "shutoff",
    "snapshotting",
    "soft_deleted",
    "stopped",
    "suspended",
    "unknown",
    "unrescuing",
    "unshelving",
    "verify_resize",
    "initializing",
    "starting",
    "stopping",
    "off",
    "migrating",
    "rebuilding",
    "unknown",
    "running",
    "deleting",
    "paused",
];

/// What:
///     The state words the matcher carried from `main` knew.
/// Why:
///     The second net reads a line the way that older matcher did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// THE_WORDS_THE_MATCHER_ON_MAIN_KNOWS.includes('active'); // true
/// ```
pub(crate) const THE_WORDS_THE_MATCHER_ON_MAIN_KNOWS: [&str; 17] = [
    "active",
    "building",
    "crashed",
    "deleted",
    "deleting",
    "dying",
    "error",
    "in",
    "paused",
    "pmsuspended",
    "queued",
    "reboot",
    "running",
    "shut",
    "starting",
    "stopping",
    "suspended",
];
