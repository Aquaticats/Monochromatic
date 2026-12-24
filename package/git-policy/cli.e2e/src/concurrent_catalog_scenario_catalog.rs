//! What:
//!  The real concurrent scenario catalog and its filter selection rules.
//! Why:
//!  Names,
//!  groups,
//!  summaries,
//!  minimum Git releases and replay plumbing dependencies are committed data,
//!  independent of workload dispatch and repository setup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { SCENARIO_CATALOG } from './scenario-catalog-fixture.ts';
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
/// Import the catalog entry and family types.
/// What:
///     `ScenarioDefinition` carries one entry's metadata,
///     and `ScenarioGroup` names its family.
/// Why:
///     The catalog builds the same typed entries the runner and report consume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioDefinition } from './scenario-model-fixture.ts';
/// ```
use crate::concurrent_catalog_scenario_types::ScenarioDefinition;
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
struct CatalogRow {
    /// Unique scenario name.
    name: &'static str,
    /// Scenario family.
    group: ScenarioGroup,
    /// One-line summary.
    summary: &'static str,
    /// Oldest Git release,
    /// when newer than the suite minimum.
    minimum_git: Option<&'static str>,
    /// Replay plumbing dependency,
    /// absent when the scenario uses the required default.
    replay_plumbing: Option<ReplayPlumbingDependency>,
    /// Planted invariant names for a positive control.
    expected_violations: Option<&'static [&'static str]>,
}

/// What:
///  Every scenario in report order.
/// Why:
///  The order baseline,
///  concurrency and replay degradation mirrors the TypeScript catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCENARIO_CATALOG = [...];
/// ```
const CATALOG_ROWS: [CatalogRow; 39] = [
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
    CatalogRow {
        name: "concurrent-disjoint-paths",
        group: ScenarioGroup::Concurrency,
        summary: "4 to 8 agents commit disjoint explicit paths at the same time",
        minimum_git: None,
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "concurrent-trace-replay",
        group: ScenarioGroup::Concurrency,
        summary: "replay 16 trace commits with 4 in flight",
        minimum_git: None,
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "shared-file-non-overlapping-hunks",
        group: ScenarioGroup::Concurrency,
        summary: "two agents independently prepare far-apart hunks in one file and the second replays onto the first landing",
        minimum_git: None,
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "shared-file-overlapping-hunks",
        group: ScenarioGroup::Concurrency,
        summary: "two agents independently prepare overlapping hunks in one file; the first lands and the second reports a replay conflict",
        minimum_git: None,
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "shared-file-adjacent-edits",
        group: ScenarioGroup::Concurrency,
        summary: "a second agent edits right next to a first agent's prepared edit; both land, the second with its captured bytes",
        minimum_git: None,
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "interleaved-index-writers",
        group: ScenarioGroup::Concurrency,
        summary: "4 committing agents interleaved with 4 agents staging new files one after another through git add",
        minimum_git: None,
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "hooks-config-concurrent",
        group: ScenarioGroup::Concurrency,
        summary: "4 agents commit at once in a repository that configures all four commit hooks; none runs, each commit warns",
        minimum_git: Some("2.54.0"),
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "ssh-signing-concurrent",
        group: ScenarioGroup::Concurrency,
        summary: "4 agents make SSH-signed commits at once",
        minimum_git: None,
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "lint-staged-stash-concurrent",
        group: ScenarioGroup::Concurrency,
        summary: "lint-staged backup-stash hook while 3 explicit-path agents and 1 partially staged index commit run at once (linked worktree)",
        minimum_git: Some("2.54.0"),
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "amend-during-commits",
        group: ScenarioGroup::Concurrency,
        summary: "one agent amends while 3 agents commit; the amend replaces its base or lands as a new commit on the moved branch",
        minimum_git: None,
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "branch-switch-during-commit",
        group: ScenarioGroup::Concurrency,
        summary: "the checked-out branch changes while a commit is held in its message editor; the commit must not land on the new branch and the repository must stay consistent",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "foreign-index-lock-holder",
        group: ScenarioGroup::Concurrency,
        summary: "real Git by absolute path with core.lockfilePid=true runs commit --all with a waiting editor (holding index.lock) while 3 agents commit",
        minimum_git: Some("2.54.0"),
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "gc-prune-during-commits",
        group: ScenarioGroup::Concurrency,
        summary: "git gc --prune=now runs while one large commit and 3 others are prepared and queued at a frozen service; each lands or reports the prune",
        minimum_git: None,
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "foreign-index-lock-unproven",
        group: ScenarioGroup::Concurrency,
        summary: "real Git by absolute path without core.lockfilePid holds index.lock in its editor for 1.5 s while 3 agents commit",
        minimum_git: None,
        replay_plumbing: None,
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-editor-open",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL one agent while its message editor is open, before anything reaches the service, while another commits, then recover",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-editor-written",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL one agent after its editor wrote the final message, before anything reaches the service, while another commits, then recover",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-queued",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL one agent whose prepared commit waits at a frozen service while another queues behind it, then recover",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-after-landing",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL one agent the instant its commit landed, while another commits, then recover",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-offset",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL one committing agent at a seeded offset while another commits, then recover",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-service-after-objects",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL the commit service at after-objects (the batch's objects exist and nothing is journaled) while two agents commit, restart it, recover",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-service-after-intent",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL the commit service at after-intent (the intent is journaled and the branch has not moved) while two agents commit, restart it, recover",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-service-after-ref",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL the commit service at after-ref (the branch moved and the real index is not updated) while two agents commit, restart it, recover",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-service-after-index",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL the commit service at after-index (the real index is updated and the intent is open) while two agents commit, restart it, recover",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-service-before-ack",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL the commit service at before-ack (everything is done and no client is told) while two agents commit, restart it, recover",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-service-offset",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL the commit service at a seeded offset inside a batch of 6 queued commits, restart it, recover",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-service-during-work",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL the commit service once it claimed a landed commit's push record, restart it, recover, and wait out the claim's lease",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "sigkill-service-then-idle",
        group: ScenarioGroup::Concurrency,
        summary: "SIGKILL the commit service once it claimed a landed commit's push record, restart it, send it nothing, and wait out the claim's lease",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Unused),
        expected_violations: None,
    },
    CatalogRow {
        name: "replay-unavailable-fails-fast",
        group: ScenarioGroup::Concurrency,
        summary: "a commit that loses the landing race on a Git without merge-tree --merge-base fails fast with head-moved",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Absent),
        expected_violations: None,
    },
    CatalogRow {
        name: "replay-unavailable-disjoint-burst",
        group: ScenarioGroup::Concurrency,
        summary: "4 to 8 agents commit disjoint paths on a Git without merge-tree --merge-base; each lands or fails fast",
        minimum_git: None,
        replay_plumbing: Some(ReplayPlumbingDependency::Absent),
        expected_violations: None,
    },
];

/// The checked-in reference is independent of both runtime dispatchers.
/// A count alone cannot detect a swap between groups or a repeated name.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct ExpectedEntry {
    /// The scenario's unique name as the checked-in reference catalog spells it,
    /// so a renamed or missing scenario is caught.
    name: String,
    /// The scenario family the checked-in reference catalog puts that name in,
    /// so a swap between two groups is caught even when the name is still present.
    group: ScenarioGroup,
}

/// Compare the entire catalog before narrowing to the caller's version and name filters.
/// Removing or reordering a scenario cannot turn a full run green.
pub fn verify_complete_catalog(catalog: &[ScenarioDefinition]) -> Result<(), String> {
    validate_scenario_catalog(catalog)?;
    let saved: Vec<ExpectedEntry> = serde_json::from_str(include_str!(
        "../fixtures/concurrent-commit-suite/current-service/catalog.json"
    ))
    .map_err(|error| return format!("cannot read the reference scenario names: {error}"))?;
    for (index, expected) in saved.iter().enumerate() {
        let Some(actual) = catalog.get(index) else {
            return Err(format!("concurrent catalog is missing {}", expected.name));
        };
        if actual.name != expected.name || actual.group != expected.group {
            return Err(format!(
                "concurrent catalog expected {} ({:?}) at position {}, found {} ({:?})",
                expected.name,
                expected.group,
                index + 1,
                actual.name,
                actual.group,
            ));
        }
    }
    if let Some(extra) = catalog.get(saved.len()) {
        return Err(format!("unlisted concurrent scenario {}", extra.name));
    }
    return Ok(());
}

/// What:
///  Convert one static row into an owned catalog entry.
/// Why:
///  Callers filter and clone definitions without borrowing static row storage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function definitionFromRow(row): ScenarioDefinition { return { ...row }; }
/// ```
fn definition_from_row(row: &CatalogRow) -> ScenarioDefinition {
    return ScenarioDefinition {
        name: row.name.to_owned(),
        group: row.group,
        summary: row.summary.to_owned(),
        minimum_git: row.minimum_git.map(str::to_owned),
        replay_plumbing: row.replay_plumbing,
        expected_violations: row.expected_violations.map(|names| {
            return names.iter().map(|name| return (*name).to_owned()).collect();
        }),
    };
}

/// What:
///  Return the complete concurrent scenario catalog in report order.
/// Why:
///  The consumer and report verification share one real catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SCENARIO_CATALOG
/// ```
pub fn scenario_catalog() -> Vec<ScenarioDefinition> {
    let mut catalog: Vec<ScenarioDefinition> = Vec::new();
    for row in &CATALOG_ROWS {
        catalog.push(definition_from_row(row));
    }
    return catalog;
}

/// What:
///  Reject an empty catalog or duplicate scenario names.
/// Why:
///  Duplicate names make filtering ambiguous and hide missing scenarios.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateScenarioCatalog(catalog) { ... }
/// ```
pub fn validate_scenario_catalog(catalog: &[ScenarioDefinition]) -> Result<(), String> {
    if catalog.is_empty() {
        return Err(String::from("scenario catalog is empty"));
    }
    let mut seen: Vec<&str> = Vec::new();
    for definition in catalog {
        if seen.contains(&definition.name.as_str()) {
            return Err(format!(
                "duplicate scenario name in catalog: {}",
                definition.name
            ));
        }
        seen.push(definition.name.as_str());
    }
    return Ok(());
}

/// What:
///  Select catalog entries named by a scenario name filter.
/// Why:
///  Empty filter selects every scenario,
///  missing names and duplicates are refused instead of running nothing vacuously.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SCENARIO_CATALOG.filter(d => filter.length === 0 || filter.includes(d.name))
/// ```
pub fn select_scenarios(
    catalog: &[ScenarioDefinition],
    filter: &[String],
) -> Result<Vec<ScenarioDefinition>, String> {
    validate_scenario_catalog(catalog)?;
    if filter.is_empty() {
        return Ok(catalog.to_vec());
    }
    let mut seen_filter: Vec<&str> = Vec::new();
    for name in filter {
        if seen_filter.contains(&name.as_str()) {
            return Err(format!("duplicate scenario name in filter: {name}"));
        }
        seen_filter.push(name.as_str());
        let present: bool = catalog
            .iter()
            .any(|definition| return definition.name == *name);
        if !present {
            return Err(format!("scenario filter names a missing scenario: {name}"));
        }
    }
    let mut selected: Vec<ScenarioDefinition> = Vec::new();
    for definition in catalog {
        if filter.contains(&definition.name) {
            selected.push(definition.clone());
        }
    }
    if selected.is_empty() {
        return Err(String::from("scenario filter selects no scenarios"));
    }
    return Ok(selected);
}

/// What:
///  Unit controls for catalog metadata,
///  validation and filter selection.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_catalog_scenario_catalog_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_catalog_scenario_catalog_tests.rs"]
mod tests;
