//! What:
//!  Scenario names and repository input paths of the client death and lock-gc workloads.
//! Why:
//!  One table maps the TypeScript scenario names to their kill points,
//!  seed paths and after-commit record flag so dispatch and option capture agree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scenario names from scenario-sigkill-fixture-the-kill-scenarios.ts and scenario-lock-gc-fixture.ts
//! ```

/// Import the kill point type the SIGKILL scenarios dispatch on.
/// What:
///     `KillPoint` names the four client-side commit points and the seeded offset.
/// Why:
///     Scenario names map directly to one kill point in the workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KillPoint } from './scenario-sigkill-fixture-the-kill-points.ts';
/// ```
use super::kill_points::KillPoint;

/// What:
///  How many explicit-path bystander workers the interference scenarios run.
/// Why:
///  Seed paths,
///  plans and workers share the TypeScript `BYSTANDERS` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYSTANDERS = 3;
/// ```
pub(crate) const BYSTANDERS: usize = 3;

/// What:
///  Prefix of the bystander worker file names.
/// Why:
///  Every worker path is `<prefix>-<index>.txt`,
///  matching the TypeScript `workerPaths` call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// prefix: 'w'
/// ```
const WORKER_PREFIX: &str = "w";

/// What:
///  The scenario group and parameter one assigned scenario name selects.
/// Why:
///  Dispatch and repository option capture read one typed decision instead of string branches in two places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kind = { kind: 'sigkill'; point: KillPoint } | { kind: 'foreign-lock' } | { kind: 'gc-prune' };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ClientDeathScenario {
    /// One SIGKILL scenario for the named kill point.
    Sigkill(
        /// The kill point whose hold the victim is stopped at.
        KillPoint,
    ),
    /// The foreign `index.lock` holder scenario.
    ForeignLock,
    /// The `gc --prune=now` during queued commits scenario.
    GcPrune,
}

/// What:
///  Parse one scenario name into its typed dispatch decision.
/// Why:
///  Unknown names must be rejected before any repository or process action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (name) {
///   case 'sigkill-editor-open': return { kind: 'sigkill', point: 'editor-open' };
///   ...
///   default: throw new Error(`unknown workload_client_death scenario: ${name}`);
/// }
/// ```
pub(crate) fn scenario_of(name: &str) -> Result<ClientDeathScenario, String> {
    // What: Match each assigned TypeScript scenario name exactly.
    // Why: Similar prefixes belong to other workload modules and must stay rejected here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scenarios = new Map([[name, kind], ...]);
    // ```
    return match name {
        "sigkill-editor-open" => Ok(ClientDeathScenario::Sigkill(KillPoint::EditorOpen)),
        "sigkill-editor-written" => Ok(ClientDeathScenario::Sigkill(KillPoint::EditorWritten)),
        "sigkill-queued" => Ok(ClientDeathScenario::Sigkill(KillPoint::Queued)),
        "sigkill-after-landing" => Ok(ClientDeathScenario::Sigkill(KillPoint::AfterLanding)),
        "sigkill-offset" => Ok(ClientDeathScenario::Sigkill(KillPoint::Offset)),
        "foreign-index-lock-holder" => Ok(ClientDeathScenario::ForeignLock),
        "gc-prune-during-commits" => Ok(ClientDeathScenario::GcPrune),
        other => Err(format!("unknown workload_client_death scenario: {other}")),
    };
}

/// What:
///  The repository seed file paths of one scenario.
/// Why:
///  `repository_options` must synthesize the same files in the same order as the TypeScript definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sigkill: ['victim.txt', 'bystander.txt', 'follow-up.txt'];
/// foreign: [...workerPaths({ prefix: 'w', count: 3 }), 'foreign.txt'];
/// gc: [...workerPaths({ prefix: 'w', count: 3 }), 'held.txt'];
/// ```
pub(crate) fn repository_paths(scenario: ClientDeathScenario) -> Vec<String> {
    // What: Collect paths for the selected scenario shape.
    // Why: Each scenario declares its own fixed seed list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = matchScenario(scenario);
    // ```
    return match scenario {
        ClientDeathScenario::Sigkill(_) => ["victim.txt", "bystander.txt", "follow-up.txt"]
            .iter()
            .map(|path| return (*path).to_owned())
            .collect(),
        ClientDeathScenario::ForeignLock => {
            let mut paths: Vec<String> =
                crate::scenario_worker_plans::worker_paths(WORKER_PREFIX, BYSTANDERS as f64);
            paths.push(String::from("foreign.txt"));
            paths
        }
        ClientDeathScenario::GcPrune => {
            let mut paths: Vec<String> =
                crate::scenario_worker_plans::worker_paths(WORKER_PREFIX, BYSTANDERS as f64);
            paths.push(String::from("held.txt"));
            paths
        }
    };
}

/// What:
///  The `afterCommitRecords` override of one scenario.
/// Why:
///  Only the SIGKILL scenarios require one settled push record per landed commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return scenario.kind === 'sigkill' ? true : undefined;
/// ```
pub(crate) fn after_commit_records(scenario: ClientDeathScenario) -> Option<bool> {
    // What: Turn on record checking for SIGKILL scenarios only.
    // Why: The lock and gc definitions omit the override.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return isSigkill ? true : undefined;
    // ```
    return match scenario {
        ClientDeathScenario::Sigkill(_) => Some(true),
        ClientDeathScenario::ForeignLock | ClientDeathScenario::GcPrune => None,
    };
}

/// What:
///  Worker plans of the lock-gc and foreign-lock bystanders.
/// Why:
///  Both scenarios use `disjointPlans(BYSTANDERS)` with the same labels and paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// disjointPlans(BYSTANDERS)
/// ```
pub(crate) fn bystander_plans() -> Vec<crate::scenario_worker_plans::WorkerPlan> {
    // What: Build one plan per worker with the shared count.
    // Why: Plans feed rewrite paths and jittered starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return disjointPlans(3);
    // ```
    return crate::scenario_worker_plans::disjoint_plans(BYSTANDERS as f64);
}
