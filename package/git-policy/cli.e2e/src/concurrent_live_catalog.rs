//! Drive the concurrent commit catalog inside its private image.
//! One service owns a scenario's Git directory.
//! Its repository,
//! interruption points and final observation use the same service even when the child must restart.

/// Programs copied into each repository for Git itself to run.
use crate::commit_helper_hook_program::{
    HelperProgramSources,
    HOLDING_EDITOR_FILE_NAME,
    HOOK_PROGRAM_FILE_NAME,
    SCRIPTED_EDITOR_FILE_NAME,
};
/// Expected outcomes and the evidence collected after service settlement.
use crate::commit_invariants_observation::{ExpectationObservation, RunObservation};
/// The installed Git path is also the path passed to the background service.
use crate::concurrent_catalog_consumer::{ConcurrentCatalogSuiteRunner, INSTALLED_GIT_PATH};
/// The catalog owns timeout,
/// verdict and cleanup order.
use crate::concurrent_catalog_scenario_runtime::{
    ConcurrentCatalogFuture, ConcurrentCatalogScenarioRuntime, ScenarioHookChecks,
};
/// The workload sees the repository and the seed fork belonging to this scenario.
use crate::concurrent_catalog_scenario_types::{ScenarioContext, ScenarioDefinition};
/// Wait only for service-owned scratch to disappear.
/// The invariant still sees every surviving entry.
use crate::concurrent_leftovers_scratch_age::{scratch_trees_in, wait_for_scratch_trees_collected};
/// Actual repository preparation and tracked worker launches.
use crate::concurrent_live_repository::LiveRepositoryCommands;
use crate::concurrent_live_workloads::Workload;
/// Checks depend on which hooks and signing policy the scenario requested.
use crate::concurrent_observations_attempt_fixture::HookChecks;
use crate::concurrent_observations_observation_fixture::observe_run;
use crate::concurrent_observations_repository_reads::ScenarioRepository as ObservedRepository;
/// Kill only process groups registered by this suite.
use crate::concurrent_process_active_groups::kill_active_groups;
use crate::concurrent_report_ledger::WorkloadLedger;
/// The repository keeps a path for wrapper clients.
/// It does not own the service child.
use crate::concurrent_repository_fixture::create_scenario_repository;
use crate::concurrent_repository_model::{
    RepositoryOptions, ScenarioRepository, ScenarioService as ClientService,
};
use crate::concurrent_repository_wrapper_selection::{
    current_wrapper_kind, verify_wrapper_executable, wrapper_bin,
};
/// The service is bound as soon as the repository's actual Git directory is known.
use crate::concurrent_service::ScenarioService;
use crate::concurrent_service_model::ScenarioServiceConfig;
use crate::concurrent_worker_supervised_process::SupervisedWorkerProcess;
use crate::scenario_claim_settlement::settle_service_work;
use crate::scenario_live_observations_reader::{ScenarioLiveObservationReads, SettleServiceWorkFuture};
use crate::seeded_random::SeededRandom;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The concurrent image installs this program and links the wrapper directory's git to it.
const SERVICE_PROGRAM: &str = "/opt/native/monochromatic-git-policy-cli";

/// The settlement operation reads just this repository's outstanding work.
fn settle(directory: &Path) -> SettleServiceWorkFuture<'_> {
    return Box::pin(async move {
        return settle_service_work(directory).await.map_err(|error| {
            return format!("cannot check work in {}: {error}", directory.display());
        });
    });
}

/// Inputs held for the life of the inner suite.
pub struct LiveCatalog {
    /// The service gets the same image environment as the original consumer.
    environment: BTreeMap<String, String>,
    /// Rust hook and editor executables shipped beside this consumer.
    helpers: HelperProgramSources,
    /// The supervisor registers every running attempt before it can be cancelled.
    process: SupervisedWorkerProcess,
    /// Both amended-commit checks and final collection read real Git state.
    reads: ScenarioLiveObservationReads,
}

impl LiveCatalog {
    /// Sibling executables avoid a second search on the scenario's modified PATH.
    pub fn new(directory: &Path, environment: BTreeMap<String, String>) -> Self {
        return Self {
            environment,
            helpers: HelperProgramSources {
                hook: directory.join(HOOK_PROGRAM_FILE_NAME),
                holding_editor: directory.join(HOLDING_EDITOR_FILE_NAME),
                scripted_editor: directory.join(SCRIPTED_EDITOR_FILE_NAME),
            },
            process: SupervisedWorkerProcess::new(),
            reads: ScenarioLiveObservationReads::new(settle),
        };
    }
}

/// Keep the workload that actually selected the repository inputs.
pub struct PreparedScenario {
    workload: Workload,
    options: RepositoryOptions,
}

/// The service handle lets a fault scenario stop exactly its own service.
pub struct RunningScenario {
    repository: ScenarioRepository,
    service: Arc<ScenarioService>,
    workload: Workload,
}

impl ConcurrentCatalogScenarioRuntime for LiveCatalog {
    type RepositoryOptions = PreparedScenario;
    type Service = Arc<ScenarioService>;
    type Repository = RunningScenario;

    fn repository_options(
        &self,
        definition: &ScenarioDefinition,
        mut random: SeededRandom,
    ) -> Result<Self::RepositoryOptions, String> {
        let workload = Workload::for_name(&definition.name)?;
        let options = workload.options(&definition.name, &mut random)?;
        return Ok(PreparedScenario { workload, options });
    }

    fn hook_checks(&self, prepared: &PreparedScenario) -> ScenarioHookChecks {
        return ScenarioHookChecks {
            editor_trailer: prepared.options.editor_trailer == Some(true),
            after_commit_records: prepared.options.after_commit_records == Some(true),
            signature: prepared.options.signing,
        };
    }

    fn start_service<'a>(
        &'a self,
        root: &'a Path,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Service, String>> {
        return Box::pin(async move {
            let config = ScenarioServiceConfig::new(
                root.to_owned(),
                PathBuf::from(SERVICE_PROGRAM),
                PathBuf::from(INSTALLED_GIT_PATH),
                self.environment.clone(),
            );
            return Ok(Arc::new(ScenarioService::start(config)));
        });
    }

    fn create_repository<'a>(
        &'a self,
        root: &'a Path,
        prepared: PreparedScenario,
        service: &'a Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Repository, String>> {
        return Box::pin(async move {
            let client = ClientService { runtime: service.runtime.clone() };
            let repository = create_scenario_repository(
                &LiveRepositoryCommands,
                root,
                prepared.options,
                client,
                service.as_ref(),
                &self.helpers,
            ).await?;
            return Ok(RunningScenario {
                repository,
                service: Arc::clone(service),
                workload: prepared.workload,
            });
        });
    }

    fn run_workload<'a>(
        &'a self,
        definition: &'a ScenarioDefinition,
        context: ScenarioContext<'a, RunningScenario>,
    ) -> crate::concurrent_catalog_scenario_runtime::WorkloadFuture<'a> {
        return Box::pin(async move {
            let scenario = context.repository;
            let input = ScenarioContext {
                repository: &scenario.repository,
                ledger: context.ledger,
                random: context.random,
                trace: context.trace,
                git_version: context.git_version,
            };
            return scenario.workload.run(
                &definition.name, input, &self.process, &scenario.service, &self.reads,
            ).await;
        });
    }

    fn ensure_service_running<'a>(
        &'a self,
        service: &'a Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>> {
        return Box::pin(service.ensure_running());
    }

    fn observe_run<'a>(
        &'a self,
        scenario: &'a RunningScenario,
        ledger: &'a mut WorkloadLedger,
        checks: ScenarioHookChecks,
        expectations: &'a [ExpectationObservation],
    ) -> ConcurrentCatalogFuture<'a, Result<RunObservation, String>> {
        return Box::pin(async move {
            let repository = ObservedRepository::from(&scenario.repository);
            let hooks = HookChecks {
                editor_trailer: checks.editor_trailer,
                after_commit_records: checks.after_commit_records,
                signature: checks.signature,
            };
            // Released service trees can still be disappearing after the last client exits.
            let pending = scratch_trees_in(&repository.common_dir)?;
            if !pending.is_empty() {
                let started = std::time::Instant::now();
                let standing = wait_for_scratch_trees_collected(&repository.common_dir).await?;
                eprintln!(
                    "checking {} before observing the repository: {} scratch directories, {} remaining after {:?}",
                    repository.root.display(), pending.len(), standing.len(), started.elapsed()
                );
                if !standing.is_empty() {
                    for line in scenario.service.log().lines() {
                        if line.contains("scratch") || line.contains("could not be started") {
                            eprintln!("cleanup from the scenario service: {line}");
                        }
                    }
                }
            }
            return observe_run(&self.reads, &repository, ledger, &hooks, expectations).await;
        });
    }

    fn stop_service<'a>(
        &'a self,
        service: Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>> {
        return Box::pin(async move { return service.dispose().await; });
    }

    fn kill_active_groups(&self) {
        if let Err(error) = kill_active_groups() {
            tracing::error!(%error, "could not stop all active Git workload process groups");
        }
    }
}

impl ConcurrentCatalogSuiteRunner for LiveCatalog {
    fn verify_wrapper<'a>(&'a self) -> ConcurrentCatalogFuture<'a, Result<String, String>> {
        return Box::pin(async {
            let kind = current_wrapper_kind()?;
            return verify_wrapper_executable(kind, Path::new(wrapper_bin(kind))).await;
        });
    }
}
