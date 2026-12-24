//! What:
//!  The rows of the concurrency scenarios of the catalog,
//!  in report order.
//! Why:
//!  The rows are committed data,
//!  one file for each family keeps each readable on its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const CONCURRENCY_ROWS: CatalogRow[] = [...];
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
///  The concurrency scenarios in report order.
/// Why:
///  The order mirrors the TypeScript catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONCURRENCY_ROWS = [...];
/// ```
pub(super) const CONCURRENCY_ROWS: [CatalogRow; 29] = [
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
