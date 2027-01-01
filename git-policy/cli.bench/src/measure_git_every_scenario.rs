//! What:
//!  The measuring of every scenario one run asks for:
//!  the commit services it needs,
//!  the read commands,
//!  the commits and the evidence they leave.
//! Why:
//!  setting a run up and removing it again is another job,
//!  which `measure_git_program.rs` does around this one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export async function measureAll(context: MeasureContext): Promise<Evidence>
//! ```

/// What:
///  `LatencyRecord` keeps failures and reports in run order.
/// Why:
///  the program records each scenario measurement as it finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { record, recorded } from './native-perf-record.ts';
/// ```
use crate::latency_recording::LatencyRecord;
/// What:
///  `report_line` prints one scenario's figures.
/// Why:
///  the program prints those lines before deciding the verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { reportLine } from './native-perf-lines.ts';
/// ```
use crate::latency_report_lines::report_line;
/// What:
///  `scenario_report` types and `ScenarioKind` classify each scenario.
/// Why:
///  forwarded and commit scenarios feed the existing report calculations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioKind } from './native-perf-measure.ts';
/// ```
use crate::latency_scenario_report::ScenarioKind;
/// What:
///  `MeasureGitError` is the shared failure of the run before its verdict.
/// Why:
///  setup,
///  measurement and cleanup failures return through one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `collect_evidence` reads the timing records and service landings before cleanup.
/// Why:
///  the report document embeds that evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectEvidence } from './native-perf-evidence.ts';
/// ```
use crate::measure_git_evidence::collect_evidence;
/// What:
///  `MonotonicClock` tells how much time has passed,
///  whatever the calendar clock does meanwhile.
/// Why:
///  every sample is timed with it,
///  and a test hands in one with fixed answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use crate::measure_git_git::MonotonicClock;
/// What:
///  `measure`,
///  `PrepareSample` and `ScenarioSetting` run one scenario's paired samples.
/// Why:
///  forwarded commands and commit arms share one measure loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { measure, type ScenarioMeasurement } from './native-perf-measure.ts';
/// ```
use crate::measure_git_measure::{
    PrepareSample,
    ScenarioSetting,
    measure,
};
/// What:
///  `ProgramOptions` holds the validated command line of this run.
/// Why:
///  every path and flag is read from one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const values = parsed options
/// ```
use crate::measure_git_options::ProgramOptions;
/// What:
///  `forwarded_scenarios` lists the forwarded read commands in measurement order.
/// Why:
///  the run filters and measures them in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forwarded } from './native-perf-scenarios.ts';
/// ```
use crate::measure_git_scenarios::forwarded_scenarios;
/// What:
///  `PerfService` is the running commit service of this run.
/// Why:
///  a commit scenario asks it to serve its repository before the first sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PerfService } from './native-perf-service.ts';
/// ```
use crate::measure_git_service::PerfService;
/// What:
///  `assert_service_answers` asks a running commit service for its answers and fails when it does not answer as one.
/// Why:
///  a served repository counts as measured only after this check passes,
///  so a dead service is recorded as a setup error instead of skewing timings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertServiceAnswers } from './native-perf-service-checks.ts';
/// ```
use crate::measure_git_service_checks::assert_service_answers;
/// What:
///  `prepare_signed_pair` makes the disposable SSH key and the two repositories that sign with it.
/// Why:
///  the signed commit scenario needs a key it owns,
///  and the returned folder must stay alive until that scenario has finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { prepareSignedPair } from './native-perf-signed-pair.ts';
/// ```
use crate::measure_git_signed_pair::prepare_signed_pair;
/// What:
///  `Path` is a borrowed name of a place on disk and `PathBuf` one that this code owns.
/// Why:
///  the fixture repositories stand at known names below the root of the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  `Arc` shares the edits record and random source between callbacks.
/// Why:
///  one edits record supplies both the commit command and the preparation callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // closures capture edits
/// ```
use std::sync::Arc;

/// What:
///  `MeasureContext` gathers the state one run needs while it measures scenarios.
/// Why:
///  the measure function takes one borrowed context instead of many separate arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // closures inside measureAll capture the run state
/// ```
pub(crate) struct MeasureContext<'a> {
    /// Validated command-line options.
    pub(crate) options: &'a ProgramOptions,
    /// Scratch root of this run.
    pub(crate) root: &'a Path,
    /// Wrapped repository of the unsigned commit scenario.
    pub(crate) wrapped_repository: &'a Path,
    /// The signing program is needed only when the signed scenario is selected.
    pub(crate) keygen_program: &'a str,
    /// Shared commit sample edits and preparation.
    pub(crate) edits: &'a Arc<crate::measure_git_sample_edits::SampleEdits>,
    /// Service handle serving wanted wrapped repositories.
    pub(crate) service: &'a mut PerfService,
    /// Monotonic clock for every sample.
    pub(crate) clock: &'a dyn MonotonicClock,
}

/// What:
///  Serve and measure every wanted scenario and collect the evidence.
/// Why:
///  the program runs forwarded scenarios first and commit arms after them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function measureAll(): Promise<Evidence>
/// ```
pub(crate) async fn measure_all(
    context: &mut MeasureContext<'_>
) -> Result<
    (
        crate::latency_recording::RecordedScenarios,
        crate::measure_git_evidence::Evidence,
    ),
    MeasureGitError,
> {
    // What: Borrow each context field under its local name.
    // Why:  the loop code reads like the reference function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { options, root, service } = context;
    // ```
    let options: &ProgramOptions = context.options;
    let root: &Path = context.root;
    let wrapped_repository: &Path = context.wrapped_repository;
    let wrapped_signed_repository = root.join("wrapped-signed-repo");
    let edits: &Arc<crate::measure_git_sample_edits::SampleEdits> = context.edits;
    let service: &mut PerfService = context.service;
    let clock: &dyn MonotonicClock = context.clock;
    // What: `served` lists each commit scenario and its wrapped repository.
    // Why:  only wanted commit arms start and check their services.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const served = [{ name: 'commit-service', directory: wrappedRepository }, { name: 'commit-signed-service', directory: wrappedSignedRepository }];
    // ```
    let mut setup_errors = Vec::new();
    let mut prepared = Vec::new();
    let mut signing = None;
    let served: [(&str, &Path); 2] = [
        ("commit-service", wrapped_repository),
        ("commit-signed-service", wrapped_signed_repository.as_path()),
    ];
    for (name, directory) in served {
        if !options.wanted(name) {
            continue;
        }
        if name == "commit-signed-service" {
            match prepare_signed_pair(options, root, context.keygen_program).await {
                Ok(keys) => signing = Some(keys),
                Err(error) => {
                    setup_errors.push(format!("{name} could not prepare SSH signing ({error})"));
                    continue;
                }
            }
        }
        // A failed service prevents measurements only in the repository it serves.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await service.serve(join(directory, '.git')); await assertServiceAnswers({ root, runtime: service.runtime, directory });
        // ```
        let git_directory: PathBuf = directory.join(".git");
        let start = async {
            service.serve(git_directory.as_path()).await?;
            return assert_service_answers(root, service.runtime.as_path(), directory, clock).await;
        }
        .await;
        match start {
            Ok(()) => prepared.push(name),
            Err(error) => setup_errors.push(format!(
                "{name} could not start its commit service ({error})"
            )),
        }
    }
    // What: `recorder` keeps failures and reports in scenario order.
    // Why:  the document and verdict read the run's complete state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorder = ...; record(measurement);
    // ```
    let mut recorder: LatencyRecord = LatencyRecord::new();
    for scenario in forwarded_scenarios() {
        if !options.wanted(scenario.name.as_str()) {
            continue;
        }
        // What: Capture the forwarded scenario's command array for its callback.
        // Why:  the measure setting owns a callback that builds arguments per round.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command() { return scenario.arguments_; }
        // ```
        let arguments: Vec<String> = scenario.arguments.clone();
        let setting: ScenarioSetting = ScenarioSetting {
            name: scenario.name,
            prepare: None,
            command: Arc::new(move |_sample: i64| {
                return arguments.clone();
            }),
            kind: ScenarioKind::Forwarded,
            samples: options.samples,
            root: root.to_path_buf(),
            direct_repository: root.join("direct-repo"),
            wrapped_repository: root.join("wrapped-repo"),
            runtime: None,
            trace_directory: options.trace_directory.clone(),
            cold: options.cold,
            pause_milliseconds: options.pause_milliseconds,
        };
        // What: Measure this forwarded scenario and record its result.
        // Why:  failures and reports append in scenario order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // yield measure({ name: scenario.name, ... });
        // ```
        let measured = measure(&setting, clock).await?;
        recorder.record(measured);
    }
    // What: `arms` lists the commit scenarios in measurement order.
    // Why:  the direct and wrapped signed repositories differ only by signing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arms = [{ name: 'commit-service', direct: directRepository, wrapped: wrappedRepository }, { name: 'commit-signed-service', direct: directSignedRepository, wrapped: wrappedSignedRepository }];
    // ```
    let arms: [(&str, PathBuf, PathBuf); 2] = [
        (
            "commit-service",
            root.join("direct-repo"),
            wrapped_repository.to_path_buf(),
        ),
        (
            "commit-signed-service",
            root.join("direct-signed-repo"),
            wrapped_signed_repository.to_path_buf(),
        ),
    ];
    for (name, direct, wrapped) in arms {
        if !prepared.contains(&name) {
            continue;
        }
        // What: Share the edits record between the command builder and prepare callback.
        // Why:  committed paths and prepared files describe the same sample.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // prepare: edits.prepare, command({ sample }) { return ['commit', '--quiet', `--message=perf ${String(sample)}`, '--', ...edits.pathsOf(sample)]; }
        // ```
        let command_edits: Arc<crate::measure_git_sample_edits::SampleEdits> = Arc::clone(edits);
        let prepare_edits: Arc<dyn PrepareSample> = Arc::clone(edits) as Arc<dyn PrepareSample>;
        let setting: ScenarioSetting = ScenarioSetting {
            name: String::from(name),
            prepare: Some(prepare_edits),
            command: Arc::new(move |sample: i64| {
                // What: Build the recorded commit command for one sample.
                // Why:  the message names the sample and the paths follow `--`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return ['commit', '--quiet', `--message=perf ${String(sample)}`, '--', ...edits.pathsOf(sample)];
                // ```
                let mut arguments: Vec<String> = vec![
                    String::from("commit"),
                    String::from("--quiet"),
                    format!("--message=perf {sample}"),
                    String::from("--"),
                ];
                arguments.extend(command_edits.paths_of(sample));
                return arguments;
            }),
            kind: ScenarioKind::Commit,
            samples: options.samples,
            root: root.to_path_buf(),
            direct_repository: direct,
            wrapped_repository: wrapped,
            runtime: Some(service.runtime.clone()),
            trace_directory: options.trace_directory.clone(),
            cold: options.cold,
            pause_milliseconds: options.pause_milliseconds,
        };
        let measured = measure(&setting, clock).await?;
        recorder.record(measured);
    }
    // What: Collect evidence from both wrapped commit repositories and the service log.
    // Why:  the report document embeds the records before the root is removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await collectEvidence({ root, repositories: { 'commit-service': wrappedRepository, 'commit-signed-service': wrappedSignedRepository } });
    // ```
    let evidence = collect_evidence(
        root,
        &[
            (
                String::from("commit-service"),
                wrapped_repository.to_path_buf(),
            ),
            (
                String::from("commit-signed-service"),
                wrapped_signed_repository.to_path_buf(),
            ),
        ],
    )
    .await?;
    drop(signing);
    let recorded_state = recorder.recorded();
    if !setup_errors.is_empty() {
        // A setup error is not a sample. Keep successful measurements visible without issuing a complete report.
        setup_errors.extend(recorded_state.report.iter().map(report_line));
        for failure in &recorded_state.failures {
            setup_errors.push(format!(
                "{} round {} failed ({})",
                failure.scenario, failure.sample, failure.stderr
            ));
        }
        return Err(MeasureGitError::message(setup_errors.join("\n")));
    }
    return Ok((recorded_state, evidence));
}
