//! What:
//!  The optional test pauses between claim listing,
//!  publication and the newer-generation check.
//! Why:
//!  The TypeScript options let a control let another claimant act at those exact points.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! { afterListing?: () => Promise<void>; afterPublishing?: () => Promise<void> };
//! ```

/// Import the typed failure returned by an injected pause.
use crate::campaign_files_errors::CampaignFilesError;

/// What:
///  `ClaimHooks` carries the optional test pauses of one claim call.
/// Why:
///  Each pause can create,
///  release or replace another claim between the production steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { afterListing?: () => Promise<void>; afterPublishing?: () => Promise<void> };
/// ```
pub struct ClaimHooks<'a> {
    /// Runs after each generation listing where a test may act.
    pub after_listing: Option<&'a mut dyn FnMut() -> Result<(), CampaignFilesError>>,
    /// Runs after a publication succeeds where a test may act.
    pub after_publishing: Option<&'a mut dyn FnMut() -> Result<(), CampaignFilesError>>,
}

/// What:
///  `impl ClaimHooks` builds hooks that pause nowhere.
/// Why:
///  Production claim calls take the same path as tests without an injected pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// {};
/// ```
impl<'a> ClaimHooks<'a> {
    /// What:
    ///  `none()` builds hooks that do nothing.
    /// Why:
    ///  Production calls take the same path without a test pause.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// {};
    /// ```
    pub fn none() -> Self {
        return Self {
            after_listing: None,
            after_publishing: None,
        };
    }
}
