//! What:
//!  The scenario catalog entry,
//!  context,
//!  constants and verdict types.
//! Why:
//!  Catalog metadata drives filtering and skip decisions,
//!  while repository and workload behavior stays behind the lifecycle runtime trait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import type { ScenarioDefinition, ScenarioContext, Expectations } from './scenario-model-fixture.ts';
//! ```

/// Import the expectation record returned by workloads.
/// What:
///     `ExpectationObservation` is one named holds flag and detail.
/// Why:
///     Scenario-specific expectations use the observation model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectations = RunObservation['expectations'];
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the shared scenario family,
/// result status and verdict types.
/// What:
///     `ScenarioGroup` names baseline or concurrency,
///     and `judge` decides pass or fail from invariant violations.
/// Why:
///     The runner reuses the report and verdict models rather than defining duplicate shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioGroup } from './report-fixture.ts';
/// import { judge } from './scenario-model-fixture-the-scenario-types.ts';
/// ```
pub use crate::commit_invariants_verdict::{
    Verdict,
    VerdictDefinition,
    judge,
};
/// Import the commit-shape trace passed to workloads.
/// What:
///     `CommitShapeTrace` is the committed trace document shape.
/// Why:
///     Trace replay scenarios receive the same typed trace as the TypeScript runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShapeTrace } from './commit-shape-trace-fixture.ts';
/// ```
use crate::commit_shape_trace::CommitShapeTrace;
/// Import replay plumbing metadata and its skip decision.
/// What:
///     `ReplayPlumbingDependency`,
///     `compare_versions`,
///     `replay_plumbing_skip` and `ReplayPlumbingSkip` decide old-Git applicability.
/// Why:
///     Catalog entries store the dependency and the skip matrix evaluates it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareVersions, replayPlumbingSkip } from './git-version-fixture.ts';
/// ```
use crate::concurrent_catalog_git_version::{
    ReplayPlumbingDependency,
    ReplayPlumbingSkip,
    compare_versions,
    replay_plumbing_skip,
};
/// Import the mutable scenario ledger.
/// What:
///     `WorkloadLedger` records worktree writes,
///     staged paths,
///     attempts and auxiliaries.
/// Why:
///     Workloads and observation share this ledger record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// Import the scenario family used by catalog entries.
/// What:
///     `ScenarioGroup` distinguishes baseline from concurrency scenarios.
/// Why:
///     Catalog metadata and reports share one group enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioGroup = 'baseline' | 'concurrency';
/// ```
use crate::concurrent_report_model::ScenarioGroup;
/// Import the seeded random source.
/// What:
///     `SeededRandom` is the scenario-local deterministic source.
/// Why:
///     Workloads fork and draw from it without shifting other scenarios.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// Import serialization for captured catalog metadata.
/// What:
///     `Deserialize` and `Serialize` keep catalog entries comparable with the fixture.
/// Why:
///     The committed catalog fixture is the oracle for names and metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(catalogText)
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///  Longest note the report prints for an attempt that failed.
/// Why:
///  Failure notes keep the first diagnostic line bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const NOTE_LENGTH = 400;
/// ```
pub const NOTE_LENGTH: usize = 400;

/// What:
///  Upper bound for one scenario's workload in milliseconds.
/// Why:
///  The runner kills active process groups when a workload overruns this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SCENARIO_TIMEOUT_MS = 180_000;
/// ```
pub const SCENARIO_TIMEOUT_MS: u64 = 180_000;

/// What:
///  Scenario-specific expectations returned by a workload.
/// Why:
///  The TypeScript alias names `RunObservation['expectations']`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectations = RunObservation['expectations'];
/// ```
pub type Expectations = Vec<ExpectationObservation>;

/// What:
///  One catalog entry's metadata.
/// Why:
///  Names,
///  groups,
///  summaries,
///  minimum Git,
///  replay plumbing and planted violations live in the committed catalog,
///  while repository and workload behavior comes from the runtime trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioDefinition = { name; group; summary; minimumGit?; replayPlumbing?; expectedViolations?; repository; run };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScenarioDefinition {
    /// Unique name,
    /// usable as a filter.
    pub name: String,
    /// Scenario family.
    pub group: ScenarioGroup,
    /// One-line description for the report.
    pub summary: String,
    /// Oldest Git version the scenario needs,
    /// when newer than the suite minimum.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_git: Option<String>,
    /// How the scenario depends on replay plumbing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replay_plumbing: Option<ReplayPlumbingDependency>,
    /// Invariant names a positive-control scenario must violate,
    /// exactly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_violations: Option<Vec<String>>,
}

/// What:
///  Build the verdict definition from catalog metadata.
/// Why:
///  The shared judge reads only the planted expected violation list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// judge({ definition, violations })
/// ```
impl ScenarioDefinition {
    /// What:
    ///  Return the verdict input with this entry's planted expected list.
    /// Why:
    ///  The lifecycle passes the result to the shared judge without copying its logic.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { expectedViolations: definition.expectedViolations }
    /// ```
    pub fn verdict_definition(&self) -> VerdictDefinition {
        return VerdictDefinition {
            expected_violations: self.expected_violations.clone(),
        };
    }
}

/// What:
///  Handles a scenario workload receives.
/// Why:
///  Workloads read the scenario repository,
///  ledger,
///  seeded source,
///  trace and Git version through one typed context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioContext = ScenarioActors & { random; trace; gitVersion };
/// ```
pub struct ScenarioContext<'a, Repository> {
    /// Scenario repository handle.
    pub repository: &'a Repository,
    /// Scenario ledger shared with observation.
    pub ledger: &'a mut WorkloadLedger,
    /// Scenario-local seeded source for workload decisions.
    pub random: &'a mut SeededRandom,
    /// Committed commit-shape trace.
    pub trace: &'a CommitShapeTrace,
    /// Git version under test.
    pub git_version: &'a str,
}

/// What:
///  Why a catalog entry does or does not run on a Git release.
/// Why:
///  The skip checks happen before any repository or service starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: 'skip', detail } | { status: 'run' }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScenarioGitFit {
    /// The scenario runs on this Git version.
    Runs,
    /// The scenario is skipped with this exact detail sentence.
    Skipped(
        /// The sentence the skip prints,
        /// owned so the skip outlives the version check that decided it.
        String,
    ),
}

/// What:
///  Decide whether a scenario's Git constraints skip a release.
/// Why:
///  The minimum Git check runs before the replay plumbing check,
///  as the TypeScript runner does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (minimumGit !== undefined && compareVersions(...) < 0) return skip;
/// if (replaySkip !== FITS) return skip;
/// return run;
/// ```
pub fn scenario_git_fit(
    definition: &ScenarioDefinition,
    git_version: &str,
) -> ScenarioGitFit {
    if let Some(minimum_git) = definition.minimum_git.as_deref()
        && compare_versions(git_version, minimum_git) < 0.0
    {
        return ScenarioGitFit::Skipped(format!("requires Git {minimum_git}"));
    }
    let dependency: ReplayPlumbingDependency = definition
        .replay_plumbing
        .unwrap_or(ReplayPlumbingDependency::Required);
    match replay_plumbing_skip(dependency, git_version) {
        ReplayPlumbingSkip::Fits => {
            return ScenarioGitFit::Runs;
        }
        ReplayPlumbingSkip::Skip(reason) => {
            return ScenarioGitFit::Skipped(reason);
        }
    }
}
