//! Select both halves of a concurrent commit scenario together.
//! The catalog retains its serialized form,
//! including the names of negative controls.
//! A name must resolve before any process is started or a repository is created.

/// Repository setup and workload dispatch receive the same definition.
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
};
/// The queue and trace reader observe workers in this scenario.
use crate::concurrent_live_queue::LiveQueue;
/// Options are the inputs to setup.
/// The resulting repository is the input to the workload.
use crate::concurrent_repository_model::{
    RepositoryOptions,
    ScenarioRepository,
};
/// Two service users can deliberately interrupt the service.
use crate::concurrent_service::ScenarioService;
/// The worker runner also reports processes that need cancellation.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// Amend checks read the same history as the final observation.
use crate::scenario_live_observations_reader::ScenarioLiveObservationReads;
/// Repository and workload randomness come from distinct forks of a scenario seed.
use crate::seeded_random::SeededRandom;
/// The TypeScript scenarios share the disjoint-path start window.
use crate::workload_standard_commits::MAX_JITTER_MS;
/// Keep each workload responsible for its own file choices and assertions.
use crate::{
    workload_amend_and_switch as amend,
    workload_client_death as client,
    workload_editors_and_hooks as editor,
    workload_foreign_and_hooked as foreign,
    workload_index_and_degradation as index,
    workload_service_death as service,
    workload_shared_edits as shared,
    workload_standard_commits as standard,
};

/// Each family implements both repository setup and execution.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Workload {
    /// Explicit path,
    /// index,
    /// disjoint paths and recorded shapes.
    Standard,
    /// Baseline editor,
    /// hook and signature behavior including the planted failure.
    Editor,
    /// Amend and index-preserving branch changes.
    Amend,
    /// Concurrent configured hooks and foreign lock ownership.
    Foreign,
    /// Contested hunks in a single file.
    Shared,
    /// Index writers and the fallback for unavailable replay plumbing.
    Index,
    /// A client dies or a lock holder competes with the wrapper.
    Client,
    /// The service stops at a controlled phase or while work remains.
    Service,
}

/// What:
///  This `impl` block adds the scenario lookup to `Workload`:
///  `for_name` maps a catalog scenario name to the one workload kind that runs it
///  and refuses a name it does not recognise.
/// Why:
///  the live catalog asks for the workload of each scenario by its catalog name,
///  and an unrecognised fault point must never reach a service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Workload.forName(name) // throws on an unknown scenario name
/// ```
impl Workload {
    /// Match exact catalog names.
    /// An unrecognized fault point must never reach a service.
    pub(crate) fn for_name(name: &str) -> Result<Self, String> {
        return match name {
            "baseline-explicit-commit"
            | "baseline-index-commit"
            | "baseline-trace-sequential"
            | "concurrent-disjoint-paths"
            | "concurrent-trace-replay" => Ok(Self::Standard),
            _ if editor::SCENARIO_NAMES.contains(&name) => Ok(Self::Editor),
            "baseline-amend"
            | "baseline-lint-staged"
            | "amend-during-commits"
            | "branch-switch-during-commit" => Ok(Self::Amend),
            "foreign-index-lock-unproven"
            | "hooks-config-concurrent"
            | "ssh-signing-concurrent"
            | "lint-staged-stash-concurrent" => Ok(Self::Foreign),
            "shared-file-non-overlapping-hunks"
            | "shared-file-overlapping-hunks"
            | "shared-file-adjacent-edits" => Ok(Self::Shared),
            "interleaved-index-writers"
            | "replay-unavailable-fails-fast"
            | "replay-unavailable-disjoint-burst" => Ok(Self::Index),
            "foreign-index-lock-holder"
            | "gc-prune-during-commits"
            | "sigkill-editor-open"
            | "sigkill-editor-written"
            | "sigkill-queued"
            | "sigkill-after-landing"
            | "sigkill-offset" => Ok(Self::Client),
            "sigkill-service-after-objects"
            | "sigkill-service-after-intent"
            | "sigkill-service-after-ref"
            | "sigkill-service-after-index"
            | "sigkill-service-before-ack"
            | "sigkill-service-offset"
            | "sigkill-service-during-work"
            | "sigkill-service-then-idle" => Ok(Self::Service),
            _ => Err(format!("no concurrent Git workload for {name:?}")),
        };
    }

    /// Use only the repository seed while selecting tracked files and hooks.
    pub(crate) fn options(
        self,
        name: &str,
        random: &mut SeededRandom,
    ) -> Result<RepositoryOptions, String> {
        return match self {
            Self::Standard => standard::repository_options(name, random),
            Self::Editor => editor::repository_options(name, random),
            Self::Amend => amend::repository_options(name, random),
            Self::Foreign => foreign::repository_options(name, random),
            Self::Shared => shared::repository_options(name, random),
            Self::Index => index::repository_options(name, random),
            Self::Client => client::repository_options(name, random),
            Self::Service => service::repository_options(name, random),
        };
    }

    /// Pass the same live service and worker tracker to every interruption point.
    pub(crate) async fn run(
        self,
        name: &str,
        context: ScenarioContext<'_, ScenarioRepository>,
        process: &dyn ConcurrentWorkerProcess,
        running: &ScenarioService,
        reads: &ScenarioLiveObservationReads,
    ) -> Result<Expectations, String> {
        let queue = LiveQueue {
            process,
        };
        return match self {
            Self::Standard => standard::run(name, context, process).await,
            Self::Editor => editor::run(name, context, process).await,
            Self::Amend => amend::run(name, context, process, reads, MAX_JITTER_MS).await,
            Self::Foreign => foreign::run(name, context, process, MAX_JITTER_MS).await,
            Self::Shared => shared::run(name, context, process, running).await,
            Self::Index => index::run(name, context, process).await,
            Self::Client => {
                client::run(name, context, process, running, &queue, MAX_JITTER_MS).await
            }
            Self::Service => service::run(name, context, process, running, &queue).await,
        };
    }
}

/// Dispatch coverage is independent of the installed Git version.
#[cfg(test)]
#[path = "concurrent_live_workloads_tests.rs"]
mod tests;
