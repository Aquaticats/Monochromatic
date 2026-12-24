//! What:
//!  Stand-in workload runner and output helpers for concurrent suite consumer tests.
//! Why:
//!  Consumer tests replace Git,
//!  repositories and services with deterministic in-memory values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class SuiteFake implements SuiteRunner { ... }
//! ```

/// What:
///  `RunObservation` is everything one finished scenario run reports:
///  attempts,
///  auxiliaries,
///  worktree and staged paths,
///  leftovers,
///  unsettled work,
///  the `fsck` result and the expectations,
///  while `ExpectationObservation` is one named expectation with its holds flag and detail,
///  and `FsckObservation` is the `fsck` exit code and output.
///  Its sibling `empty_observation` below builds a passing one.
/// Why:
///  `SuiteFake::observe_run` below builds this record for its scenario,
///  and `empty_observation` names the two inner types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ExpectationObservation, type FsckObservation, type RunObservation } from './commit-invariants-observation.ts';
/// ```
use crate::commit_invariants_observation::{
    ExpectationObservation,
    FsckObservation,
    RunObservation,
};
/// What:
///  `CommitShapeTrace` is the committed record of one run's commit shapes:
///  its schema version,
///  source,
///  commit and path counts and the commits themselves.
///  Its sibling `empty_trace` below builds the empty one.
/// Why:
///  `empty_trace` below fills the fields of this type,
///  which the fake workload reports as its trace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShapeTrace } from './commit-shape-trace.ts';
/// ```
use crate::commit_shape_trace::CommitShapeTrace;
/// What:
///  `ConcurrentCatalogSuiteRunner` is the runtime trait that also verifies the selected
///  wrapper executable and answers the line describing it.
///  Its sibling `ConcurrentCatalogScenarioRuntime` in another module is the same trait without the wrapper check.
/// Why:
///  the second `impl` block below implements its one `verify_wrapper` method for `SuiteFake`,
///  which the consumer tests drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentCatalogSuiteRunner } from './concurrent-catalog-consumer.ts';
/// ```
use crate::concurrent_catalog_consumer::ConcurrentCatalogSuiteRunner;
/// What:
///  `ConcurrentCatalogScenarioRuntime` is the runtime trait naming the repository,
///  service and workload operations the scenario runner calls,
///  `ConcurrentCatalogFuture` is the boxed future its async methods return,
///  and `ScenarioHookChecks` is the three flags describing the observations one repository setup makes checkable.
///  Its sibling `WorkloadFuture` in another module is the same future shape for one workload.
/// Why:
///  the first `impl` block below implements that trait for `SuiteFake`,
///  `hook_checks` below answers the three flags,
///  and every async method returns the boxed future.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConcurrentCatalogFuture, ConcurrentCatalogScenarioRuntime, ScenarioHookChecks } from './concurrent-catalog-scenario-lifecycle.ts';
/// ```
use crate::concurrent_catalog_scenario_lifecycle::{
    ConcurrentCatalogFuture,
    ConcurrentCatalogScenarioRuntime,
    ScenarioHookChecks,
};
/// What:
///  `ScenarioDefinition` is one catalog entry's metadata:
///  its unique name,
///  group,
///  summary,
///  minimum Git version,
///  replay-plumbing dependency and expected violations.
///  Its sibling `ScenarioContext` is what a workload receives instead.
/// Why:
///  the fake runtime below reads the scenario's name from this definition as its repository options,
///  and its `run_workload` receives the definition too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioContext, ScenarioDefinition } from './concurrent-catalog-scenario-types.ts';
/// ```
use crate::concurrent_catalog_scenario_types::{
    ScenarioContext,
    ScenarioDefinition,
};
/// What:
///  `WorkloadLedger` is the mutable per-scenario ledger a workload records its worktree writes,
///  staging,
///  attempts and auxiliaries in.
///  Its sibling `RunObservation` below is the finished report observation reads.
/// Why:
///  the fake `observe_run` below accepts it as the observer's input,
///  even though this fake records nothing in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './concurrent-report-ledger.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
///  `SeededRandom` is the deterministic random source whose state advances on each draw from one run seed.
///  Its sibling `SeededRandomError` in the same module is the error it raises on a refused draw.
/// Why:
///  the trait's `repository_options` method below takes one of these to derive a
///  scenario's repository shape from the run seed,
///  which this fake ignores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random.ts';
/// ```
use crate::seeded_random::SeededRandom;
/// What:
///  `BTreeMap` is a sorted map from keys to values with no duplicate keys.
///  Its sibling `HashMap` hashes its keys and keeps no order,
///  and `Vec` holds pairs but no lookup by key.
/// Why:
///  the `environment` helper below builds the complete environment the consumer takes
///  as a map,
///  and a sorted map makes the fake's input readable in key order.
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
///  and `work_root` below assembles its target folder as an owned `PathBuf`.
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
///  Empty observation satisfying every invariant.
/// Why:
///  A passing stand-in scenario needs only one clean observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { attempts: [], auxiliaries: [], worktree: [], staged: [], leftovers: [], unsettledWork: [], fsck: { exitCode: 0, output: '' }, expectations: [] }
/// ```
pub(super) fn empty_observation() -> RunObservation {
    return RunObservation {
        attempts: Vec::new(),
        auxiliaries: Vec::new(),
        worktree: Vec::new(),
        staged: Vec::new(),
        leftovers: Vec::new(),
        unsettled_work: Vec::new(),
        fsck: FsckObservation {
            exit_code: 0,
            output: String::new(),
        },
        expectations: Vec::new(),
    };
}

/// What:
///  Repository handle holding its scenario name for observation.
/// Why:
///  observe_run has no scenario argument and reads it from the repository handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string }
/// ```
pub(super) struct TestRepository {
    /// Scenario name this repository belongs to.
    name: String,
}

/// What:
///  Stand-in workload runner and wrapper verifier.
/// Why:
///  The consumer entry is exercised with configured failures and a wrapper line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SuiteFake implements SuiteRunner { ... }
/// ```
pub(super) struct SuiteFake {
    /// Wrapper verification result.
    wrapper: Result<String, String>,
    /// Scenario names whose observation fails one expectation.
    failing: Vec<String>,
}

/// What:
///  This `impl` block makes `SuiteFake` a `ConcurrentCatalogScenarioRuntime`:
///  it answers a scenario name as its repository options,
///  reports no hook checks,
///  starts and stops a dummy service with handle `0`,
///  makes a repository carrying that name,
///  runs a workload that records nothing,
///  and observes one clean observation,
///  or one failed `all-commits-succeed` expectation for a scenario named in `failing`.
/// Why:
///  the consumer tests drive the suite's lifecycle against this one deterministic stand-in,
///  so no real Git repository or service starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SuiteFake implements ConcurrentCatalogScenarioRuntime { ... }
/// ```
impl ConcurrentCatalogScenarioRuntime for SuiteFake {
    /// What:
    ///  `RepositoryOptions` is this fake's repository setup options,
    ///  which is simply the scenario's own name as one `String`.
    ///  Its sibling `Service` is the dummy handle `u8`.
    /// Why:
    ///  the fake `create_repository` below carries the name through the options into the repository handle,
    ///  so `observe_run` knows which scenario it is observing.
    type RepositoryOptions = String;
    /// What:
    ///  `Service` is this fake's service handle,
    ///  the unsigned eight-bit number `u8` (siblings `u16`,
    ///  `u32` and `i32` would be wider than needed),
    ///  and the fake answers `0` for every started service.
    /// Why:
    ///  the consumer tests never talk to a service,
    ///  so the handle only has to be a value the trait accepts.
    type Service = u8;
    /// What:
    ///  `Repository` is this fake's ready repository handle,
    ///  `TestRepository` above,
    ///  which holds only the scenario name it was made for.
    /// Why:
    ///  `observe_run` receives the repository alone and reads the failing scenario name from it.
    type Repository = TestRepository;

    /// What:
    ///  `repository_options` answers the scenario's own name as the repository options,
    ///  ignoring the random source.
    /// Why:
    ///  the consumer tests want each repository to carry its scenario name without deriving any seeded shape.
    fn repository_options(
        &self,
        definition: &ScenarioDefinition,
        _random: SeededRandom,
    ) -> Result<Self::RepositoryOptions, String> {
        return Ok(definition.name.clone());
    }

    /// What:
    ///  `hook_checks` reports all three observation checks off:
    ///  no editor trailer,
    ///  no after-commit records and no signature.
    /// Why:
    ///  the fake scenario's repository sets up no hooks and signs nothing,
    ///  so observation expects none of those three.
    fn hook_checks(
        &self,
        _options: &Self::RepositoryOptions,
    ) -> ScenarioHookChecks {
        return ScenarioHookChecks {
            editor_trailer: false,
            after_commit_records: false,
            signature: false,
        };
    }

    /// What:
    ///  `start_service` answers handle `0` at once without starting any process.
    /// Why:
    ///  the consumer tests need a service handle to pass to the other trait methods
    ///  but run no service.
    fn start_service<'a>(
        &'a self,
        _root: &'a Path,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Service, String>> {
        return Box::pin(async {
            return Ok(0);
        });
    }

    /// What:
    ///  `create_repository` makes a `TestRepository` holding the options string,
    ///  which is the scenario name,
    ///  and ignores the root and the service.
    /// Why:
    ///  `observe_run` gets no scenario argument and reads the name from this handle.
    fn create_repository<'a>(
        &'a self,
        _root: &'a Path,
        options: Self::RepositoryOptions,
        _service: &'a Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Repository, String>> {
        return Box::pin(async move {
            return Ok(TestRepository {
                name: options,
            });
        });
    }

    /// What:
    ///  `run_workload` answers an empty expectation list at once and records nothing in the ledger.
    /// Why:
    ///  the stand-in workload performs no commands,
    ///  so only the observation set up beside it decides the scenario verdict.
    fn run_workload<'a>(
        &'a self,
        _definition: &'a ScenarioDefinition,
        _context: ScenarioContext<'a, Self::Repository>,
    ) -> crate::concurrent_catalog_scenario_runtime::WorkloadFuture<'a> {
        return Box::pin(async {
            return Ok(Vec::new());
        });
    }

    /// What:
    ///  `ensure_service_running` answers success without asking anything,
    ///  because the fake service is always considered up.
    /// Why:
    ///  the lifecycle checks the service is running before a retry,
    ///  and the stand-in never let it go down.
    fn ensure_service_running<'a>(
        &'a self,
        _service: &'a Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>> {
        return Box::pin(async {
            return Ok(());
        });
    }

    /// What:
    ///  `observe_run` returns the clean `empty_observation`,
    ///  except that a repository whose scenario name is in `failing` also gets one
    ///  failed `all-commits-succeed` expectation with detail `failed as designed`.
    /// Why:
    ///  a consumer test asks for one expected failure with this flag rather than by running a real broken workload.
    fn observe_run<'a>(
        &'a self,
        repository: &'a Self::Repository,
        _ledger: &'a mut WorkloadLedger,
        _checks: ScenarioHookChecks,
        _expectations: &'a [ExpectationObservation],
    ) -> ConcurrentCatalogFuture<'a, Result<RunObservation, String>> {
        let failing: bool = self.failing.contains(&repository.name);
        return Box::pin(async move {
            let mut observation: RunObservation = empty_observation();
            if failing {
                observation.expectations = vec![ExpectationObservation {
                    name: String::from("all-commits-succeed"),
                    holds: false,
                    detail: String::from("failed as designed"),
                }];
            }
            return Ok(observation);
        });
    }

    /// What:
    ///  `stop_service` answers success without stopping anything.
    /// Why:
    ///  the stand-in started no process,
    ///  so its teardown has nothing to end.
    fn stop_service<'a>(
        &'a self,
        _service: Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>> {
        return Box::pin(async {
            return Ok(());
        });
    }

    /// What:
    ///  `kill_active_groups` does nothing.
    /// Why:
    ///  the stand-in started no process groups,
    ///  so the lifecycle's kill of leftover groups has nothing to signal.
    fn kill_active_groups(&self) {}
}

/// What:
///  This `impl` block makes `SuiteFake` a `ConcurrentCatalogSuiteRunner`
///  by answering `verify_wrapper` with the wrapper result the fake was built with.
/// Why:
///  a consumer test chooses whether the wrapper check passes or fails when it builds the fake,
///  without running a wrapper executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SuiteFake implements ConcurrentCatalogSuiteRunner {
///   async verifyWrapper() { return this.wrapper; }
/// }
/// ```
impl ConcurrentCatalogSuiteRunner for SuiteFake {
    /// What:
    ///  `verify_wrapper` clones the stored `Result<String, String>` and answers it inside a boxed future.
    /// Why:
    ///  the consumer prints the wrapper line on success or the refusal on failure,
    ///  and each fake answers whichever its test chose.
    fn verify_wrapper<'a>(&'a self) -> ConcurrentCatalogFuture<'a, Result<String, String>> {
        let result: Result<String, String> = self.wrapper.clone();
        return Box::pin(async move {
            return result;
        });
    }
}

/// What:
///  Build one fake runner with a fixed wrapper line and failing scenarios.
/// Why:
///  Each consumer test sets only the wrapper or scenario failure it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new SuiteFake(wrapper, failing)
/// ```
pub(super) fn fake(
    wrapper: Result<String, String>,
    failing: &[&str],
) -> SuiteFake {
    return SuiteFake {
        wrapper,
        failing: failing
            .iter()
            .map(|name| return (*name).to_owned())
            .collect(),
    };
}

/// What:
///  Build an environment map from string pairs.
/// Why:
///  The consumer takes the complete environment as a map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { E2E_SEED: '42', E2E_SCENARIOS: '...' }
/// ```
pub(super) fn environment(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in pairs {
        map.insert((*key).to_owned(), (*value).to_owned());
    }
    return map;
}

/// What:
///  Build an empty committed trace.
/// Why:
///  Stand-in scenarios do not inspect trace commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { schemaVersion: 1, source: '', commitCount: 0, pathCount: 0, commits: [] }
/// ```
pub(super) fn empty_trace() -> CommitShapeTrace {
    return CommitShapeTrace {
        schema_version: 1,
        source: String::new(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
}

/// What:
///  Create a disposable work root under the crate target folder.
/// Why:
///  Scenario roots stay out of the process folder and system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(crateRoot, 'target', 'consumer-'))
/// ```
pub(super) fn work_root() -> tempfile::TempDir {
    let parent: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&parent).expect("the crate target folder exists");
    return tempfile::tempdir_in(parent).expect("a disposable work root is created");
}

/// What:
///  Split captured output lines without a trailing empty entry.
/// Why:
///  Each terminal line ends with a newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output.trimEnd().split('\n')
/// ```
pub(super) fn output_lines(output: &[u8]) -> Vec<String> {
    let text: String = String::from_utf8(output.to_vec()).expect("report output is UTF-8");
    let trimmed: &str = text.strip_suffix('\n').unwrap_or(text.as_str());
    return trimmed.lines().map(str::to_owned).collect();
}
