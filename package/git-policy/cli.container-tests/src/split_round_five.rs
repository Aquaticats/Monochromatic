//! What:
//!  The public surface of split round five:
//!  the round reading,
//!  the shared typed records and the refusal type.
//! Why:
//!  Follow-up CLI bindings import one path for round five,
//!  while the implementation stays in small flat sibling files.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-round-five.ts`
//!  and `the-crate-split-rounds-left-round-five-the-reading.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { roundFive } from './the-crate-split-rounds-left-round-five.ts';
//! ```

/// Re-export the round five refusal.
pub use crate::split_round_five_error::RoundFiveError;
/// Re-export the counted file record.
pub use crate::split_round_five_files::NamedPaths;
/// Re-export the found record.
pub use crate::split_round_five_found::RoundFiveFound;
/// Re-export the placed file and module lookup records.
pub use crate::split_round_five_known::{
    KnownFile,
    KnownFiles,
};
/// Re-export the reason constants and helpers.
pub use crate::split_round_five_reason::{
    SOURCE_PLACES,
    UNREAD_STAND_ALONE,
    done_of,
    reason_of,
};
/// Re-export round five itself.
pub use crate::split_round_five_reading::round_five;
