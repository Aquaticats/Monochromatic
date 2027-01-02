//! What:
//!     Holds the shared sizes settings and the floors a size listing reads.
//! Why:
//!     Both the gcloud and beam size listings use the same floors.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `sizes_settings.rs`:
//!   Holds the size floors and marks every size listing reads.
//!   The gcloud and beam size listings write...
//! - `size_floors.rs`:
//!   Reads the floors in effect for a Google Cloud sizes listing and describes them in today's words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prices_and_sizes/index.ts: one export per file in this folder.
//! ```

/// Reads the floors in effect for a Google Cloud sizes listing and describes them in today's words.
pub(crate) mod size_floors;
/// Holds the size floors and marks every size listing reads.
/// The gcloud and beam size listings write...
pub(crate) mod sizes_settings;
