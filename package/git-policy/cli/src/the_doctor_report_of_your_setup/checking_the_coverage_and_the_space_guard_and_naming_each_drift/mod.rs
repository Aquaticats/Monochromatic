//! Checks one machine's measured datasets and sanoid.conf against the coverage the project decided,
//! answers one finding per drift with the field that failed,
//! what was measured and the line that corrects it,
//! and reports what the space guard can actually prune.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `coverage_finding.rs`:
//!   one drift,
//!   the check's answer and the lines a report prints.
//! - `root_section_findings.rs`:
//!   the recursive ancestor's section,
//!   its recursion and its template.
//! - `exclusion_findings.rs`:
//!   one excluded dataset:
//!   its presence,
//!   its mount point,
//!   its section,
//!   its `autosnap` value and its place in file order.
//! - `store_coverage_finding.rs`:
//!   the dataset whose mount point holds the store,
//!   and the finding when the coverage does not reach it.
//! - `coverage_checks.rs`:
//!   the comparison itself:
//!   the order of the checks and the answer they build.
//! - `space_guard_scope.rs`:
//!   what the space guard can prune and what it cannot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const generated = generatedText(decidedCoverage());
//! const coverage = checkCoverage(facts);   // { outcome, findings, unproved }
//! const scope = checkSpaceGuardScope(guard); // { outcome, lines }
//! ```
/// One drift,
/// the check's answer and its report lines.
pub mod coverage_finding;

/// The recursive ancestor's section,
/// its recursion and its template.
pub mod root_section_findings;

/// One excluded dataset's findings.
pub mod exclusion_findings;

/// The dataset whose mount point holds the store.
pub mod store_coverage_finding;

/// The comparison of a measured tree and configuration with the decision.
pub mod coverage_checks;

/// What the space guard can prune and what it cannot.
pub mod space_guard_scope;

pub use coverage_checks::{
    check_coverage,
    sanoid_report,
};

/// One drift and the check's answer.
pub use coverage_finding::{
    CoverageAnswer,
    CoverageFinding,
    FIELD_EXCLUSION_AUTOSNAP,
    FIELD_EXCLUSION_DATASET,
    FIELD_EXCLUSION_MARKER,
    FIELD_EXCLUSION_MOUNT,
    FIELD_EXCLUSION_SECTION,
    FIELD_RECURSION,
    FIELD_ROOT_SECTION,
    FIELD_SECTION_ORDER,
    FIELD_STORE_COVERAGE,
    FIELD_TEMPLATE,
};

/// What the space guard can prune and what it cannot.
pub use space_guard_scope::{
    FIELD_GUARD_DATASET,
    FIELD_GUARD_RECURSION,
    SCOPE_CHECK_NAME,
    ScopeAnswer,
    SpaceGuardFacts,
    check_space_guard_scope,
};
