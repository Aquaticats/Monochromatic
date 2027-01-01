//! What:
//! The two Google Cloud values this piece reads:
//! the active account and the active compute region.
//! Each is present only when `gcloud` would report a value for it.
//! Why:
//! A later piece masks the account and lays the segment out;
//! this piece reports the two texts as the files and variables give them,
//! and neither prints nor logs them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type GoogleCloudAccountAndRegion = { account?: string; region?: string };
//! ```

/// What:
/// The resolved Google Cloud account and compute region,
/// each held only when one is known.
/// Why:
/// One configuration can name an account and no region,
/// or a region and no account,
/// so each value has to stand on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GoogleCloudAccountAndRegion = { account: string | undefined; region: string | undefined };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GoogleCloudAccountAndRegion {
    /// What:
    /// `account` is either no account at all (`None`),
    /// or the account text as `gcloud` resolves it (`Some`).
    /// `Option<String>` is the family of a present-or-absent value holding owned text;
    /// its siblings are `Result<String, Error>` for a failure that carries a reason
    /// and a plain `String` for a value that must always exist.
    /// The inner `String` owns its bytes;
    /// its sibling `&str` could not outlive the file text this was parsed from.
    /// Why:
    /// An unset account is ordinary,
    /// not an error,
    /// and the caller has to tell "no account" apart from an account whose text is empty.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// account: string | undefined;
    /// ```
    pub account: Option<String>,
    /// What:
    /// `region` is either no compute region (`None`),
    /// or the region text as `gcloud` resolves it (`Some`).
    /// `Option<String>` is the family of a present-or-absent value holding owned text;
    /// its siblings are `Result<String, Error>` for a failure that carries a reason
    /// and a plain `String` for a value that must always exist.
    /// The inner `String` owns its bytes;
    /// its sibling `&str` could not outlive the file text this was parsed from.
    /// Why:
    /// A configuration often sets only one of the two properties,
    /// and the segment shows only the value that is known.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// region: string | undefined;
    /// ```
    pub region: Option<String>,
}
