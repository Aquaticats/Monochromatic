//! What:
//!  The report of what the space guard can actually prune,
//!  measured from its configured dataset,
//!  the snapshot-name prefix it destroys
//!  and whether it recurses.
//! Why:
//!  The project kept the guard's current scope and asked the route to report
//!  its limit
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Space-pressure pruning" under "Project decisions",
//!  answered "Current scope (Recommended)";
//!  plan step 20,
//!  "What it builds":
//!  "the report of the space guard's actual scope").
//!  The guard prunes `<dataset>@autosnap_*` of its one configured dataset and
//!  nothing else,
//!  so it cannot free a descendant dataset's hourlies or the
//!  `git-worktree-clone-origin-` snapshots a living clone pins,
//!  which is the space that fills when home is snapshotted recursively.
//!  A guard that recursed would destroy a living worktree's history before
//!  its expiry,
//!  so that reading is a finding rather than a pass.
//!  The facts are values,
//!  so nothing here runs the guard or reads `/usr/local/sbin`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = checkSpaceGuardScope(facts); // { outcome, lines: ['the guard cannot prune ...'] }
//! ```

use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::{
    check_outcome::CheckOutcome,
    check_outcome::finding,
    check_outcome::pass,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_property_values::CLONE_ORIGIN_SNAPSHOT_PREFIX;

use crate::the_doctor_report_of_your_setup::what_the_coverage_check_compares_and_the_corrections_it_writes::decided_coverage::CoverageDecision;
use crate::the_doctor_report_of_your_setup::what_the_coverage_check_compares_and_the_corrections_it_writes::measured_dataset_tree::MeasuredTree;

/// The check's stable name in a report line.
pub const SCOPE_CHECK_NAME: &str = "space-guard-scope";

/// The stable name of the fact a scope finding names.
pub const FIELD_GUARD_RECURSION: &str = "guard-recursion";

/// The stable name of the fact a configured-dataset finding names.
pub const FIELD_GUARD_DATASET: &str = "guard-dataset";

/// The stable name of the snapshot prefix in a scope finding.
const FIELD_GUARD_PREFIX: &str = "guard-prefix";

/// Space-pressure pruning keeps the installed guard's scope
/// (`doc/runbook/zfs-sanoid-coverage-and-the-space-guard.md`).
const SANOID_SNAPSHOT_PREFIX: &str = "autosnap_";

/// What:
///  What one machine read about its space guard.
/// Why:
///  Three facts decide the scope:
///  which dataset it prunes,
///  which snapshot names it destroys,
///  and whether it descends,
///  and each is read from the guard rather than assumed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SpaceGuardFacts = { configuredDataset: string; prunedPrefix: string; recursive: boolean; decision; tree };
/// ```
pub struct SpaceGuardFacts {
    /// The dataset the guard prunes.
    pub configured_dataset: String,
    /// The snapshot-name prefix the guard destroys.
    pub pruned_prefix: String,
    /// Whether the guard's prune descends into child datasets.
    pub recursive: bool,
    /// The coverage the project decided,
    /// which names the dataset the guard should cover.
    pub decision: CoverageDecision,
    /// The dataset tree the machine measured.
    pub tree: MeasuredTree,
}

/// What:
///  The scope report:
///  the check's answer and every line a person reads to know what the guard
///  cannot free.
/// Why:
///  The answer is one line in the report,
///  and the account of the datasets it cannot reach is what a person deciding
///  about space needs,
///  so both travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeAnswer = { outcome: CheckOutcome; lines: string[] };
/// ```
pub struct ScopeAnswer {
    /// The report's answer for this check.
    pub outcome: CheckOutcome,
    /// What the guard cannot prune,
    /// one dataset class per line.
    pub lines: Vec<String>,
}

/// What:
///  The scope report for one machine.
/// Why:
///  It is the one entry the wiring step calls for this check,
///  and a change to the dataset,
///  recursion or snapshot names invalidates
///  the list of snapshots the decided guard cannot prune.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkSpaceGuardScope(facts); // ScopeAnswer
/// ```
pub fn check_space_guard_scope(facts: &SpaceGuardFacts) -> ScopeAnswer {
    let dataset: &str = facts.configured_dataset.as_str();
    // The list of snapshots this guard leaves alone is true only for the
    // measured scope the project kept. A guard aimed at a child can prune it.
    if facts.recursive {
        let detail = format!(
            "the guard on {dataset} descends into child datasets while pruning. The project kept the current scope of one dataset. Limit the guard to {} itself",
            facts.decision.recursive_root
        );
        return ScopeAnswer {
            outcome: finding(FIELD_GUARD_RECURSION, detail),
            lines: Vec::new(),
        };
    }
    if dataset != facts.decision.recursive_root {
        let detail = format!(
            "the guard prunes {dataset} while the recursive section snapshots {}. Point the guard at the recursive section's root dataset",
            facts.decision.recursive_root
        );
        return ScopeAnswer {
            outcome: finding(FIELD_GUARD_DATASET, detail),
            lines: Vec::new(),
        };
    }
    if facts.pruned_prefix != SANOID_SNAPSHOT_PREFIX {
        let detail = format!(
            "the guard on {dataset} prunes snapshot names beginning with {:?}. Limit pruning to the Sanoid prefix {SANOID_SNAPSHOT_PREFIX:?}",
            facts.pruned_prefix
        );
        return ScopeAnswer {
            outcome: finding(FIELD_GUARD_PREFIX, detail),
            lines: Vec::new(),
        };
    }
    let descendants: Vec<String> = facts
        .tree
        .datasets_under(facts.decision.recursive_root.as_str())
        .iter()
        .filter(|measured| return !facts.decision.excludes(measured.name.as_str()))
        .map(|measured| return measured.name.clone())
        .collect();
    let mut lines: Vec<String> = Vec::new();
    for child in &descendants {
        lines.push(format!("the guard cannot prune a snapshot of {child}, including its {} names and the {CLONE_ORIGIN_SNAPSHOT_PREFIX} snapshots a living clone pins", facts.pruned_prefix));
    }
    lines.push(format!("the guard prunes only names beginning {} on {dataset}, so any other snapshot of {dataset} stays", facts.pruned_prefix));
    let detail: String = format!(
        "the guard prunes only {dataset}@{}* and cannot free the hourlies of {} dataset(s) under it or the {CLONE_ORIGIN_SNAPSHOT_PREFIX} snapshots a living clone pins",
        facts.pruned_prefix,
        descendants.len()
    );
    return ScopeAnswer {
        outcome: pass(detail),
        lines,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "space_guard_scope_tests.rs"]
mod tests;
