//! Drive the concurrent commit catalog inside its private image.
//! One service owns a scenario's Git directory.
//! Its repository,
//! interruption points and final observation use the same service even when the child must restart.

/// Programs copied into each repository for Git itself to run.
use crate::commit_helper_hook_program::{
    HOLDING_EDITOR_FILE_NAME,
    HOOK_PROGRAM_FILE_NAME,
    HelperProgramSources,
    SCRIPTED_EDITOR_FILE_NAME,
};
/// Expected outcomes and the evidence collected after service settlement.
use crate::commit_invariants_observation::{
    ExpectationObservation,
    RunObservation,
};
/// The installed Git path is also the path passed to the background service.
use crate::concurrent_catalog_consumer::{
    ConcurrentCatalogSuiteRunner,
    INSTALLED_GIT_PATH,
};
/// The catalog owns timeout,
/// verdict and cleanup order.
use crate::concurrent_catalog_scenario_runtime::{
    ConcurrentCatalogFuture,
    ConcurrentCatalogScenarioRuntime,
    ScenarioHookChecks,
};
/// The workload sees the repository and the seed fork belonging to this scenario.
use crate::concurrent_catalog_scenario_types::{
    ScenarioContext,
    ScenarioDefinition,
};
/// Wait only for service-owned scratch to disappear.
/// The invariant still sees every surviving entry.
use crate::concurrent_leftovers_scratch_age::{
    scratch_trees_in,
    wait_for_scratch_trees_collected,
};
/// Actual repository preparation and tracked worker launches.
use crate::concurrent_live_repository::LiveRepositoryCommands;
/// What:
///  `Workload` is one catalog scenario's workload:
///  it builds the scenario's repository options and runs the scenario's commits against the live service.
///  Its sibling `Workload::for_name` in the same module looks one up by scenario name.
/// Why:
///  `repository_options` below keeps the looked-up workload in `PreparedScenario`,
///  and `run_workload` below runs that one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Workload } from './concurrent-live-workloads.ts';
/// ```
use crate::concurrent_live_workloads::Workload;
/// Checks depend on which hooks and signing policy the scenario requested.
use crate::concurrent_observations_attempt_fixture::HookChecks;
/// What:
///  `observe_run` reads the repository's real Git state and returns the run's observation,
///  and `HookChecks` is the three observation flags the runtime passed on.
///  Its sibling `ScenarioLiveObservationReads` below is the reader set it uses.
/// Why:
///  `observe_run` below builds the three flags and calls this function to get the observation the lifecycle judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observeRun, type HookChecks } from './concurrent-observations-observation-fixture.ts';
/// ```
use crate::concurrent_observations_observation_fixture::observe_run;
/// What:
///  `ScenarioRepository` here is the observation reader's view of one scenario repository:
///  its root,
///  its common Git directory and the paths it reads,
///  built from the live repository handle,
///  aliased `ObservedRepository` so the live model type keeps its name in this file.
///  Its sibling `ScenarioRepository` in the repository model below is the live handle a workload commits into.
/// Why:
///  `observe_run` below converts the live repository into this observed view and reads
///  the common folder's scratch trees from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository as ObservedRepository } from './scenario-live-observations-repository-reads.ts';
/// ```
use crate::concurrent_observations_repository_reads::ScenarioRepository as ObservedRepository;
/// Kill only process groups registered by this suite.
use crate::concurrent_process_active_groups::kill_active_groups;
/// What:
///  `WorkloadLedger` is the mutable per-scenario ledger a workload records its attempts
///  and writes in,
///  and the observation compares it with the real Git state.
///  Its sibling `RunObservation` above is the finished report the lifecycle judges.
/// Why:
///  `observe_run` below hands the caller's ledger on to the shared observation function,
///  so the recorded attempts are compared with what the repository shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './concurrent-report-ledger.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// The repository keeps a path for wrapper clients.
/// It does not own the service child.
use crate::concurrent_repository_fixture::create_scenario_repository;
/// What:
///  `RepositoryOptions` is the captured options a scenario's repository is built from,
///  `ScenarioRepository` is the ready repository handle,
///  and `ScenarioService` is the client's view of the running service.
///  Its sibling `ScenarioService` in `concurrent_service` below is the suite's own handle on that same service.
/// Why:
///  `create_repository` below passes the repository options and the client view to the repository factory,
///  and `observe_run` below builds the observed repository from the ready handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions, ScenarioRepository, ScenarioService } from './concurrent-repository-model.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryOptions,
    ScenarioRepository,
    ScenarioService as ClientService,
};
/// What:
///  `current_wrapper_kind` reads which wrapper kind the run selected,
///  `wrapper_bin` names that kind's executable path,
///  and `verify_wrapper_executable` runs it and answers the line describing it.
///  Its sibling `current_wrapper_kind`'s selection is what the suite prints before it runs.
/// Why:
///  `verify_wrapper` below composes these three to answer the wrapper verification line the catalogue consumer prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { currentWrapperKind, verifyWrapperExecutable, wrapperBin } from './concurrent-repository-wrapper-selection.ts';
/// ```
use crate::concurrent_repository_wrapper_selection::{
    current_wrapper_kind,
    verify_wrapper_executable,
    wrapper_bin,
};
/// What:
///  `ScenarioService` is the suite's own handle on one scenario's started commit service:
///  it starts the service,
///  ensures it is running and disposes it,
///  and its runtime handle is the client's view of the same service.
///  Its sibling `ScenarioServiceConfig` below describes how to start it.
/// Why:
///  `LiveCatalog` keeps one per scenario,
///  so a fault scenario can stop exactly its own service and restart it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioService } from './concurrent-service.ts';
/// ```
use crate::concurrent_service::ScenarioService;
/// What:
///  `ScenarioServiceConfig` is everything needed to start one scenario's commit service:
///  its root folder,
///  the service program and Git paths and the environment.
///  Its sibling `ScenarioService` below is the started service itself.
/// Why:
///  `start_service` below builds this config from the scenario root,
///  the image's service program path and the suite environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScenarioServiceConfig } from './concurrent-service-model.ts';
/// ```
use crate::concurrent_service_model::ScenarioServiceConfig;
/// What:
///  `SupervisedWorkerProcess` is the suite's supervisor of the worker processes its scenarios start:
///  it registers each running attempt so the suite can cancel them.
///  Its sibling `ScenarioService` above is the commit service process it supervises.
/// Why:
///  `LiveCatalog` below holds one such supervisor and hands it to every workload it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SupervisedWorkerProcess } from './concurrent-worker-supervised-process.ts';
/// ```
use crate::concurrent_worker_supervised_process::SupervisedWorkerProcess;
/// What:
///  `settle_service_work` waits until a repository's outstanding service work has
///  settled and answers a refusal on failure.
///  Its sibling `ScenarioLiveObservationReads` below holds it as the settle step of every read set.
/// Why:
///  `settle` below wraps it into the boxed future the read set takes,
///  so observation waits for the service's claims to settle before reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { settleServiceWork } from './scenario-claim-settlement.ts';
/// ```
use crate::scenario_claim_settlement::settle_service_work;
/// What:
///  `ScenarioLiveObservationReads` is the set of readers observation uses for one scenario,
///  and `SettleServiceWorkFuture` is the boxed future its settle step answers.
///  Its sibling `ScenarioLiveObservationReads::new` in the same module takes that settle function.
/// Why:
///  `LiveCatalog` below holds one read set built with `settle` below,
///  and that read set answers the boxed future type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioLiveObservationReads, SettleServiceWorkFuture } from './scenario-live-observations-reader.ts';
/// ```
use crate::scenario_live_observations_reader::{
    ScenarioLiveObservationReads,
    SettleServiceWorkFuture,
};
/// What:
///  `SeededRandom` is the deterministic random source whose state advances on each draw from one run seed.
///  Its sibling `SeededRandomError` in the same module is the error it raises on a refused draw.
/// Why:
///  `repository_options` below takes one of these to derive the scenario's repository shape from the run seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// What:
///  `BTreeMap` is a sorted map from keys to values with no duplicate keys.
///  Its sibling `HashMap` hashes its keys and keeps no order.
/// Why:
///  the suite holds the image environment as one of these maps,
///  which `LiveCatalog` below stores and passes to each started service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = new Map<string, string>();
/// ```
use std::collections::BTreeMap;
/// What:
///  `Path` is a borrowed filesystem path slice and `PathBuf` is an owned,
///  growable path.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  the trait methods below take the scenario root as a borrowed `Path`,
///  and `start_service` below builds owned `PathBuf` values for the service program
///  and Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join, type Path } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Arc` is a reference-counted shared owner whose value is freed when the last handle is dropped.
///  Its sibling `Rc` shares ownership on one thread only,
///  and a plain value cannot be owned by two holders at once.
/// Why:
///  the started service is held by the run handle and by each repository that uses it,
///  so `RunningScenario` below and the trait's service type wrap it in `Arc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JS objects are shared by reference already.
/// ```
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

/// What:
///  This `impl` block gives `LiveCatalog` its constructor,
///  `new`,
///  which takes the scenario root folder and the image environment,
///  locates the three helper executables beside the consumer,
///  and creates the process supervisor and the observation read set.
/// Why:
///  the suite looks the helper programs up beside its own executable once,
///  so a scenario's modified `PATH` never sends Git to another program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new LiveCatalog(directory, environment)
/// ```
impl LiveCatalog {
    /// Sibling executables avoid a second search on the scenario's modified PATH.
    pub fn new(
        directory: &Path,
        environment: BTreeMap<String, String>,
    ) -> Self {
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
    /// The workload that chose the repository inputs from the scenario name.
    workload: Workload,
    /// The repository options that workload derived from the seeded random source.
    options: RepositoryOptions,
}

/// The service handle lets a fault scenario stop exactly its own service.
pub struct RunningScenario {
    /// The ready repository the scenario's workload commits into.
    repository: ScenarioRepository,
    /// The suite's shared handle on the service that owns that repository's Git directory,
    /// kept so a fault scenario stops exactly its own service.
    service: Arc<ScenarioService>,
    /// The workload that runs the scenario's commits against that service.
    workload: Workload,
}

/// What:
///  This `impl` block makes `LiveCatalog` a `ConcurrentCatalogScenarioRuntime`:
///  it resolves a scenario's workload and repository options from the seeded source,
///  starts the real commit service inside the image,
///  builds the repository against it,
///  runs that scenario's workload,
///  observes the real Git state,
///  and disposes the service.
/// Why:
///  the same live catalog drives every commit scenario in the private image,
///  so the suite reaches real Git and a real service instead of a stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LiveCatalog implements ConcurrentCatalogScenarioRuntime { ... }
/// ```
impl ConcurrentCatalogScenarioRuntime for LiveCatalog {
    /// What:
    ///  `RepositoryOptions` is this runtime's prepared scenario:
    ///  the workload looked up by name and the repository options it derived.
    ///  Its sibling `Service` below is the shared service handle.
    /// Why:
    ///  the lifecycle hands this value from `repository_options` to `create_repository` unchanged,
    ///  so the workload that chose the options is the one that runs.
    type RepositoryOptions = PreparedScenario;
    /// What:
    ///  `Service` is this runtime's service handle,
    ///  a shared reference-counted `Arc` around `ScenarioService`
    ///  (sibling of a plain `ScenarioService` value,
    ///  which only one owner could hold).
    /// Why:
    ///  the run's repository and the lifecycle both hold the started service,
    ///  and the scenario's workload reads it too.
    type Service = Arc<ScenarioService>;
    /// What:
    ///  `Repository` is this runtime's ready repository:
    ///  the created repository,
    ///  the shared service handle and the workload to run.
    /// Why:
    ///  the workload and the observation both receive this one handle,
    ///  so observation reads the same repository the workload committed into.
    type Repository = RunningScenario;

    /// What:
    ///  `repository_options` looks the scenario's workload up by name and asks it for the repository options,
    ///  answering a refusal string when the name is unknown or the options refused.
    /// Why:
    ///  the scenario's own workload is the one that knows which repository shape it needs,
    ///  and the lifecycle needs that answer before it can create anything.
    fn repository_options(
        &self,
        definition: &ScenarioDefinition,
        mut random: SeededRandom,
    ) -> Result<Self::RepositoryOptions, String> {
        let workload = Workload::for_name(&definition.name)?;
        let options = workload.options(&definition.name, &mut random)?;
        return Ok(PreparedScenario {
            workload,
            options,
        });
    }

    /// What:
    ///  `hook_checks` turns the prepared options into the three observation flags,
    ///  treating an absent editor-trailer or after-commit-records option as off and reading signing straight through.
    /// Why:
    ///  the observation that judges the run needs to know which hooks and signing policy the scenario asked for.
    fn hook_checks(
        &self,
        prepared: &PreparedScenario,
    ) -> ScenarioHookChecks {
        return ScenarioHookChecks {
            editor_trailer: prepared.options.editor_trailer == Some(true),
            after_commit_records: prepared.options.after_commit_records == Some(true),
            signature: prepared.options.signing,
        };
    }

    /// What:
    ///  `start_service` starts one `ScenarioService` under the scenario root with the
    ///  image's service program and installed Git,
    ///  in the suite environment,
    ///  and answers the shared handle.
    /// Why:
    ///  each scenario owns its own service and Git directory,
    ///  so a fault scenario can stop that service alone.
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

    /// What:
    ///  `create_repository` builds the scenario's repository from the prepared options
    ///  through the shared repository factory,
    ///  with the service client and the three helper programs,
    ///  and answers a `RunningScenario` holding the repository,
    ///  the shared service handle and the prepared workload.
    /// Why:
    ///  the repository must run against this scenario's own service,
    ///  and its handle must still know the workload that chose its options.
    fn create_repository<'a>(
        &'a self,
        root: &'a Path,
        prepared: PreparedScenario,
        service: &'a Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Repository, String>> {
        return Box::pin(async move {
            let client = ClientService {
                runtime: service.runtime.clone(),
            };
            let repository = create_scenario_repository(
                &LiveRepositoryCommands,
                root,
                prepared.options,
                client,
                service.as_ref(),
                &self.helpers,
            )
            .await?;
            return Ok(RunningScenario {
                repository,
                service: Arc::clone(service),
                workload: prepared.workload,
            });
        });
    }

    /// What:
    ///  `run_workload` narrows the context's repository from `RunningScenario` to the
    ///  inner repository and runs the scenario's own workload against it,
    ///  with the supervisor,
    ///  the service and the observation read set.
    /// Why:
    ///  the workload's commits go through the live service,
    ///  and the supervisor registers every attempt so the suite can cancel a hung run.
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
            return scenario
                .workload
                .run(
                    &definition.name,
                    input,
                    &self.process,
                    &scenario.service,
                    &self.reads,
                )
                .await;
        });
    }

    /// What:
    ///  `ensure_service_running` delegates to the service's own `ensure_running` inside a boxed future.
    /// Why:
    ///  a fault scenario that killed its service needs it back before the lifecycle observes the run.
    fn ensure_service_running<'a>(
        &'a self,
        service: &'a Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>> {
        return Box::pin(service.ensure_running());
    }

    /// What:
    ///  `observe_run` waits for the service's Scratch directories inside this repository's common folder to disappear,
    ///  printing a diagnostic line when any is still standing,
    ///  then reads the real Git state through the shared observation function.
    /// Why:
    ///  a released service's scratch tree can still be disappearing after the last client exits,
    ///  and observation would misread that as a leftover of the run.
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
                    repository.root.display(),
                    pending.len(),
                    standing.len(),
                    started.elapsed()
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

    /// What:
    ///  `stop_service` disposes the service the lifecycle passes,
    ///  consuming the shared handle and answering its refusal if it failed.
    /// Why:
    ///  the scenario owns its service and Git directory,
    ///  so the lifecycle takes the service down after the run.
    fn stop_service<'a>(
        &'a self,
        service: Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>> {
        return Box::pin(async move {
            return service.dispose().await;
        });
    }

    /// What:
    ///  `kill_active_groups` kills the process groups the suite registered and logs the error when that fails,
    ///  instead of returning it.
    /// Why:
    ///  the lifecycle calls it on its timeout path,
    ///  where a leftover Git workload must not outlive the scenario.
    fn kill_active_groups(&self) {
        if let Err(error) = kill_active_groups() {
            tracing::error!(%error, "could not stop all active Git workload process groups");
        }
    }
}

/// What:
///  This `impl` block makes `LiveCatalog` a `ConcurrentCatalogSuiteRunner` by verifying the wrapper the run selected.
/// Why:
///  the suite prints the wrapper verification line before it runs any scenario,
///  and this live catalog answers it from the real selected wrapper executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LiveCatalog implements ConcurrentCatalogSuiteRunner {
///   async verifyWrapper() { return verifyWrapperExecutable(currentWrapperKind(), wrapperBin(currentWrapperKind())); }
/// }
/// ```
impl ConcurrentCatalogSuiteRunner for LiveCatalog {
    /// What:
    ///  `verify_wrapper` reads the run's wrapper kind,
    ///  runs that kind's executable through the shared verifier and answers the line it reports or its refusal.
    /// Why:
    ///  the consumer prints this line before the suite starts,
    ///  so a bad wrapper is reported before any scenario spends time.
    fn verify_wrapper<'a>(&'a self) -> ConcurrentCatalogFuture<'a, Result<String, String>> {
        return Box::pin(async {
            let kind = current_wrapper_kind()?;
            return verify_wrapper_executable(kind, Path::new(wrapper_bin(kind))).await;
        });
    }
}
