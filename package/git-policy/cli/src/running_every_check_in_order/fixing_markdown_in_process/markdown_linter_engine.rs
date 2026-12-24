//! What:
//!  The linked linter engine behind `markdown/autofix`:
//!  one guarded run per candidate and the parallel batch of candidate runs,
//!  with the configuration and abandoned state they share.
//! Why:
//!  The public `EmbeddedLinter` owns the policy's interface;
//!  this engine keeps its guarded runs,
//!  parallel workers and repository configuration cache apart
//!  from that interface so both files stay under the package's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const run = engine.lint(request); const batch = engine.lintMany(requests);
//! ```

/// Import the repository-aware linter configuration cache.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_config::RepositoryLinterConfigurations;
/// Import the abandoned reason and guard failure sentences.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_failure_reasons::{
    ABANDONED_REASON,
    guard_failure_reason,
};
/// Import the guarded thread runner.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_guard::{
    GuardFailure,
    GuardLimits,
    NoticeSink,
    run_guarded,
};
/// Import the reading of one run.
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_output::{
    LintRun,
    interpret_embedded_run,
};
/// What:
///  How many workers a batch of candidates uses.
/// Why:
///  The batch divides its candidates among that many threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lintWorkersFor } from './markdown_linter_worker_count';
/// ```
use crate::running_every_check_in_order::fixing_markdown_in_process::markdown_linter_worker_count::lint_workers_for;
/// Import the interface this linter provides.
use crate::running_every_check_in_order::fixing_markdown_in_process::policy_markdown::LintRequest;
/// When a long run prints its notices.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
/// Import the conversion of Git's pathname bytes to a path.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::path_from_git_bytes;
/// The linter library's in-process entry and its types.
use monochromatic_lint::run_embedded::{
    EmbeddedFailure,
    EmbeddedRequest,
    EmbeddedRun,
};
/// The side-by-side runner.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::run_all_side_by_side;
/// The shared abandoned flag.
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// `Duration` is a span of time.
use std::time::Duration;

/// What:
///  A worker's slice of queued candidate indexes and the shared linter settings.
/// Why:
///   Each worker reads the same immutable requests and configurations and records its own results,
///  while the shared abandoned flag stops later candidates after a quiet or ceiling failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LintWorker = { jobs: number[]; requests; configurations; fix; window; ceiling; cadence; usesNotices; abandoned };
/// ```
struct LintWorker<'slice, 'request> {
    /// The candidate indexes this worker runs.
    jobs: Vec<usize>,
    /// Every request of the batch.
    requests: &'slice [LintRequest<'request>],
    /// Each request's configuration or why it could not be built.
    configurations: &'slice [Result<String, String>],
    /// What fixes one source.
    fix: fn(&EmbeddedRequest<'_>) -> Result<EmbeddedRun, EmbeddedFailure>,
    /// The quiet window.
    window: Duration,
    /// The longest one candidate is waited for.
    ceiling: Duration,
    /// When a long run prints its notices.
    cadence: Cadence,
    /// Whether notices go to standard error.
    uses_notices: bool,
    /// Whether an earlier candidate was abandoned.
    abandoned: Arc<AtomicBool>,
}

/// What:
///  Run one worker's candidates in order and answer each with its index.
/// Why:
///   A named function can be handed to the side-by-side thread runner without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lintWorker(worker: LintWorker): [number, Result<LintRun, string>][];
/// ```
fn lint_worker<'slice, 'request>(
    worker: LintWorker<'slice, 'request>
) -> Vec<(usize, Result<LintRun, String>)> {
    let mut engine: LinterEngine = LinterEngine::new(
        worker.fix,
        worker.window,
        worker.ceiling,
        worker.cadence,
        if worker.uses_notices {
            Some(Box::new(std::io::stderr()))
        } else {
            None
        },
    );
    let mut done: Vec<(usize, Result<LintRun, String>)> = Vec::with_capacity(worker.jobs.len());
    for index in worker.jobs {
        if worker.abandoned.load(Ordering::SeqCst) {
            done.push((index, Err(String::from(ABANDONED_REASON))));
            continue;
        }
        let outcome: Result<LintRun, String> = match &worker.configurations[index] {
            Ok(configuration) => {
                engine.lint_with_configuration(&worker.requests[index], configuration.as_str())
            }
            Err(reason) => Err(reason.clone()),
        };
        if engine.abandoned {
            worker.abandoned.store(true, Ordering::SeqCst);
        }
        done.push((index, outcome));
    }
    return done;
}

/// What:
<<<<<<< HEAD
=======
///  The number of workers a batch of `items` candidates uses.
/// Why:
///   One candidate or a host whose budget gives one worker stays on the calling thread;
///  a long run works on several files at once.
///  The memory estimate is two `MAX_FIXED_BYTES` bounds,
///  one for the source and one for the fixed result the linter may produce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lintWorkers = (items) => items <= 1 ? 1 : workerBudget({ items, perItemMemory: 2 * MAX_FIXED_BYTES, host: HostResources.read() });
/// ```
fn lint_workers_for(items: usize) -> usize {
    if items <= 1 {
        return 1;
    }
    let per_item_memory: u64 = (MAX_FIXED_BYTES as u64).saturating_mul(2);
    return worker_budget(&BudgetRequest {
        items,
        per_item_memory,
        ceiling: None,
        cap: None,
        host: &HostResources::read(),
    });
}

/// What:
>>>>>>> fix/git-policy-cli-a-large-ordinary-file-starts-no-lfs-push
///  The linter's engine:
///  what fixes a source,
///  its limits,
///  its notices,
///  its abandoned state and its cached repository configurations.
/// Why:
///   One value owns everything a guarded run and a parallel batch share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LinterEngine { constructor(fix, window, ceiling, cadence, notices) {} lint(request); lintMany(requests); }
/// ```
pub(crate) struct LinterEngine {
    /// What fixes one source.
    fix: fn(&EmbeddedRequest<'_>) -> Result<EmbeddedRun, EmbeddedFailure>,
    /// How long one candidate may show no sign of work.
    window: Duration,
    /// The longest one candidate is waited for,
    /// whatever it shows.
    ceiling: Duration,
    /// When a run that takes long prints its notices.
    cadence: Cadence,
    /// Where those notices go.
    notices: NoticeSink,
    /// Whether an earlier candidate was abandoned.
    abandoned: bool,
    /// The repository linter configurations read so far.
    configurations: RepositoryLinterConfigurations,
}

impl LinterEngine {
    /// What:
    ///  An engine over one fix function and its limits.
    /// Why:
    ///   Both the executable's constructors and each parallel worker build one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new LinterEngine(fix, window, ceiling, cadence, notices)
    /// ```
    pub(crate) fn new(
        fix: fn(&EmbeddedRequest<'_>) -> Result<EmbeddedRun, EmbeddedFailure>,
        window: Duration,
        ceiling: Duration,
        cadence: Cadence,
        notices: NoticeSink,
    ) -> LinterEngine {
        return LinterEngine {
            fix,
            window,
            ceiling,
            cadence,
            notices,
            abandoned: false,
            configurations: RepositoryLinterConfigurations::new(),
        };
    }

    /// The quiet window this engine uses.
    #[cfg(test)]
    pub(crate) fn window(&self) -> Duration {
        return self.window;
    }

    /// Use another ceiling.
    pub(crate) fn set_ceiling(
        &mut self,
        ceiling: Duration,
    ) {
        self.ceiling = ceiling;
    }

    /// Use another notice cadence and sink.
    pub(crate) fn set_notices(
        &mut self,
        cadence: Cadence,
        notices: NoticeSink,
    ) {
        self.cadence = cadence;
        self.notices = notices;
    }

    /// What:
    ///  Lint one candidate in-process.
    /// Why:
    ///   The linter reads `.lfsconfig` and linked images from the worktree,
    ///  so it is given the top level as its working directory
    ///  and the candidate's name relative to it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lint(request: LintRequest): LintRun; // throws string
    /// ```
    pub(crate) fn lint(
        &mut self,
        request: &LintRequest<'_>,
    ) -> Result<LintRun, String> {
        if self.abandoned {
            return Err(String::from(ABANDONED_REASON));
        }
        let configuration: String = self.configuration_for(request)?;
        return self.lint_with_configuration(request, configuration.as_str());
    }

    /// What:
    ///  Lint a batch of candidates,
    ///  in parallel when the host allows it.
    /// Why:
    ///   A long run of files must not be read one after another;
    ///  each worker reuses its own linter for its share and the caller receives the answers in request order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lintMany(requests: LintRequest[]): Result<LintRun, string>[];
    /// ```
    pub(crate) fn lint_many(
        &mut self,
        requests: &[LintRequest<'_>],
    ) -> Vec<Result<LintRun, String>> {
        if self.abandoned {
            return vec![Err(String::from(ABANDONED_REASON)); requests.len()];
        }
        if requests.len() <= 1 {
            let mut answers: Vec<Result<LintRun, String>> = Vec::with_capacity(requests.len());
            for request in requests {
                answers.push(self.lint(request));
            }
            return answers;
        }
        let mut configurations: Vec<Result<String, String>> = Vec::with_capacity(requests.len());
        for request in requests {
            configurations.push(self.configuration_for(request));
        }
        let workers: usize = lint_workers_for(requests.len());
        if workers <= 1 {
            let mut answers: Vec<Result<LintRun, String>> = Vec::with_capacity(requests.len());
            for (index, request) in requests.iter().enumerate() {
                let outcome: Result<LintRun, String> = match &configurations[index] {
                    Ok(configuration) => {
                        self.lint_with_configuration(request, configuration.as_str())
                    }
                    Err(reason) => Err(reason.clone()),
                };
                answers.push(outcome);
            }
            return answers;
        }
        let mut assignments: Vec<Vec<usize>> = vec![Vec::new(); workers];
        for index in 0..requests.len() {
            assignments[index % workers].push(index);
        }
        let abandoned: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let uses_notices: bool = self.notices.is_some();
        let mut states: Vec<LintWorker<'_, '_>> = Vec::with_capacity(workers);
        for jobs in assignments.iter().cloned() {
            states.push(LintWorker {
                jobs,
                requests,
                configurations: configurations.as_slice(),
                fix: self.fix,
                window: self.window,
                ceiling: self.ceiling,
                cadence: self.cadence,
                uses_notices,
                abandoned: Arc::clone(&abandoned),
            });
        }
        let ran: Vec<std::thread::Result<Vec<(usize, Result<LintRun, String>)>>> =
            run_all_side_by_side(states, lint_worker);
        let mut slots: Vec<Option<Result<LintRun, String>>> = vec![None; requests.len()];
        for (worker_index, outcome) in ran.into_iter().enumerate() {
            match outcome {
                Ok(done) => {
                    for (index, result) in done {
                        slots[index] = Some(result);
                    }
                }
                Err(_) => {
                    for index in &assignments[worker_index] {
                        slots[*index] = Some(Err(String::from(
                            "the markdown check worker stopped without a result; this is a defect in monochromatic-git-policy-cli",
                        )));
                    }
                }
            }
        }
        self.abandoned = abandoned.load(Ordering::SeqCst);
        let mut answers: Vec<Result<LintRun, String>> = Vec::with_capacity(requests.len());
        for slot in slots {
            answers.push(match slot {
                Some(result) => result,
                None => Err(String::from(
                    "the markdown check worker left a candidate without a result; this is a defect in monochromatic-git-policy-cli",
                )),
            });
        }
        return answers;
    }

    /// The configuration for one request from the cached repository configuration.
    fn configuration_for(
        &mut self,
        request: &LintRequest<'_>,
    ) -> Result<String, String> {
        return self.configurations.configuration_for(
            request.options.rules.as_slice(),
            request.options.exclude.as_slice(),
            request.top_level,
            request.path,
        );
    }

    /// Lint one candidate under an already built configuration.
    fn lint_with_configuration(
        &mut self,
        request: &LintRequest<'_>,
        configuration: &str,
    ) -> Result<LintRun, String> {
        if self.abandoned {
            return Err(String::from(ABANDONED_REASON));
        }
        let Some(name) = path_from_git_bytes(request.path) else {
            return Err(String::from(
                "monochromatic-git-policy-cli cannot spell this candidate's pathname for monochromatic-lint on this platform",
            ));
        };
        let waiting_for: String = format!("monochromatic-lint to check {}", name.display());
        let checking: String = name.display().to_string();
        let top_level: PathBuf = request.top_level.to_path_buf();
        let owned_configuration: String = String::from(configuration);
        let source: Vec<u8> = request.source.to_vec();
        let fix = self.fix;
        let outcome: Result<Result<EmbeddedRun, EmbeddedFailure>, GuardFailure> = run_guarded(
            move || {
                return fix(&EmbeddedRequest {
                    top_level: top_level.as_path(),
                    configuration: owned_configuration.as_str(),
                    name: Path::new(name.as_os_str()),
                    source: source.as_slice(),
                });
            },
            GuardLimits {
                window: self.window,
                ceiling: self.ceiling,
            },
            self.cadence,
            waiting_for.as_str(),
            &mut self.notices,
        );
        match outcome {
            Ok(finished) => {
                return interpret_embedded_run(
                    request.source,
                    request.options.rules.as_slice(),
                    finished,
                );
            }
            Err(failure) => {
                // A thread that was abandoned may still be running, so no second one starts beside it.
                self.abandoned =
                    matches!(failure, GuardFailure::Quiet(_) | GuardFailure::Ceiling(_));
                // The ceiling's sentence names the file, because a ceiling is reached by a file that works for long.
                if matches!(failure, GuardFailure::Ceiling(_)) {
                    return Err(format!(
                        "monochromatic-lint, checking {checking}: {}",
                        guard_failure_reason(&failure)
                    ));
                }
                return Err(guard_failure_reason(&failure));
            }
        }
    }
}
