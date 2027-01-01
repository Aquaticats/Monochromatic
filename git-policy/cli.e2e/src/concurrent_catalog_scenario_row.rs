//! What:
//!  The shape of one static row of the scenario catalog.
//! Why:
//!  The row files hold data and the catalog file holds the rules,
//!  and both read one shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type CatalogRow = Readonly<{ name; group; summary; minimumGit?; replayPlumbing?; expectedViolations? }>;
//! ```

/// Import the replay plumbing dependency enum.
/// What:
///     `ReplayPlumbingDependency` stores required,
///     unused or absent.
/// Why:
///     Catalog rows keep the optional dependency value without strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReplayPlumbingDependency = 'absent' | 'required' | 'unused';
/// ```
use crate::concurrent_catalog_git_version::ReplayPlumbingDependency;
/// Import the scenario family enum used by catalog rows.
/// What:
///     `ScenarioGroup` has baseline and concurrency variants.
/// Why:
///     Each row states its family directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioGroup = 'baseline' | 'concurrency';
/// ```
use crate::concurrent_report_model::ScenarioGroup;

/// What:
///  One static catalog row before conversion to owned strings.
/// Why:
///  All metadata is fixed text,
///  so a const table keeps the real catalog compact and lossless.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CatalogRow = Readonly<{ name; group; summary; minimumGit?; replayPlumbing?; expectedViolations? }>;
/// ```
pub(super) struct CatalogRow {
    /// Unique scenario name.
    pub(super) name: &'static str,
    /// Scenario family.
    pub(super) group: ScenarioGroup,
    /// One-line summary.
    pub(super) summary: &'static str,
    /// Oldest Git release,
    /// when newer than the suite minimum.
    pub(super) minimum_git: Option<&'static str>,
    /// Replay plumbing dependency,
    /// absent when the scenario uses the required default.
    pub(super) replay_plumbing: Option<ReplayPlumbingDependency>,
    /// Planted invariant names for a positive control.
    pub(super) expected_violations: Option<&'static [&'static str]>,
}
