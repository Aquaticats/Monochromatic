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

use crate::commit_invariants_observation::{
    ExpectationObservation,
    FsckObservation,
    RunObservation,
};
use crate::commit_shape_trace::CommitShapeTrace;
use crate::concurrent_catalog_consumer::ConcurrentCatalogSuiteRunner;
use crate::concurrent_catalog_scenario_lifecycle::{
    ConcurrentCatalogFuture,
    ConcurrentCatalogScenarioRuntime,
    ScenarioHookChecks,
};
use crate::concurrent_catalog_scenario_types::{
    Expectations,
    ScenarioContext,
    ScenarioDefinition,
};
use crate::concurrent_report_ledger::WorkloadLedger;
use crate::seeded_random::SeededRandom;
use std::collections::BTreeMap;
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

impl ConcurrentCatalogScenarioRuntime for SuiteFake {
    type RepositoryOptions = String;
    type Service = u8;
    type Repository = TestRepository;

    fn repository_options(
        &self,
        definition: &ScenarioDefinition,
        _random: SeededRandom,
    ) -> Result<Self::RepositoryOptions, String> {
        return Ok(definition.name.clone());
    }

    fn hook_checks(&self, _options: &Self::RepositoryOptions) -> ScenarioHookChecks {
        return ScenarioHookChecks {
            editor_trailer: false,
            after_commit_records: false,
            signature: false,
        };
    }

    fn start_service<'a>(
        &'a self,
        _root: &'a Path,
    ) -> ConcurrentCatalogFuture<'a, Result<Self::Service, String>> {
        return Box::pin(async { return Ok(0); });
    }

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

    fn run_workload<'a>(
        &'a self,
        _definition: &'a ScenarioDefinition,
        _context: ScenarioContext<'a, Self::Repository>,
    ) -> crate::concurrent_catalog_scenario_runtime::WorkloadFuture<'a> {
        return Box::pin(async { return Ok(Vec::new()); });
    }

    fn ensure_service_running<'a>(
        &'a self,
        _service: &'a Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>> {
        return Box::pin(async { return Ok(()); });
    }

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

    fn stop_service<'a>(
        &'a self,
        _service: Self::Service,
    ) -> ConcurrentCatalogFuture<'a, Result<(), String>> {
        return Box::pin(async { return Ok(()); });
    }

    fn kill_active_groups(&self) {}
}

impl ConcurrentCatalogSuiteRunner for SuiteFake {
    fn verify_wrapper<'a>(&'a self) -> ConcurrentCatalogFuture<'a, Result<String, String>> {
        let result: Result<String, String> = self.wrapper.clone();
        return Box::pin(async move { return result; });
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
        failing: failing.iter().map(|name| return (*name).to_owned()).collect(),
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
