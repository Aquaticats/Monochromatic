//! What:
//!  The rows of the baseline scenarios of the catalog,
//!  in report order.
//! Why:
//!  The rows are committed data,
//!  one file for each family keeps each readable on its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const BASELINE_ROWS: CatalogRow[] = [...];
//! ```

/// Import the row shape.
///
/// What:
///     `super` is the catalog module that declares both this file and the shape's.
/// Why:
///     every entry below is one row of that shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CatalogRow } from './concurrent_catalog_scenario_row.ts';
/// ```
use super::row::CatalogRow;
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
///  The baseline scenarios in report order.
/// Why:
///  The order mirrors the TypeScript catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASELINE_ROWS = [...];
/// ```
pub(super) const BASELINE_ROWS: [CatalogRow; 10] = [
    CatalogRow {
        name: "baseline-explicit-commit",
        group: ScenarioGroup::Baseline,
        summary: "modify, add, and delete one path each through sequential explicit-path commits",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "baseline-index-commit",
        group: ScenarioGroup::Baseline,
        summary: "git add two paths, keep an unrelated unstaged edit, commit --no-only",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "baseline-trace-sequential",
        group: ScenarioGroup::Baseline,
        summary: "replay 12 consecutive trace commits one at a time",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "baseline-amend",
        group: ScenarioGroup::Baseline,
        summary: "amend a setup commit with new bytes for its path",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "baseline-lint-staged",
        group: ScenarioGroup::Baseline,
        summary: "lint-staged backup stash and hide-unstaged hook on one partially staged index commit (linked worktree)",
        minimum_git: Some("2.54.0"),
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "baseline-hooks-config",
        group: ScenarioGroup::Baseline,
        summary: "configured hooks are not run and are warned about; the commits land and settle one push record each",
        minimum_git: Some("2.54.0"),
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "baseline-ssh-signing",
        group: ScenarioGroup::Baseline,
        summary: "two sequential SSH-signed commits",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "baseline-checker-positive-control",
        group: ScenarioGroup::Baseline,
        summary: "land one commit, then tamper with real Git; the checker must report exactly the planted violations",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: Some(&[
            "index-no-revert",
            "landed-bytes",
            "no-leftovers",
            "remote-contains",
            "worktree-preserved",
        ]),
    },
    CatalogRow {
        name: "baseline-editor-trailer",
        group: ScenarioGroup::Baseline,
        summary: "two sequential commits whose message editor appends a trailer; the landed messages carry it and settle one push record each",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "baseline-sigkill-after-landing",
        group: ScenarioGroup::Baseline,
        summary: "SIGKILL one commit once it landed and its push record exists, run git status to recover, commit again",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
];
