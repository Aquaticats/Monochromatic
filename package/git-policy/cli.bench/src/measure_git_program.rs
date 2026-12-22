//! What:
//!  The latency program's orchestration:
//!  fixtures,
//!  signing key,
//!  services,
//!  scenario loop,
//!  evidence,
//!  document and cleanup.
//! Why:
//!  the executable stays a thin entry point while the run logic is testable with fixed clocks and paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await using held = scratch; const evidence = await measureAll(); const recordedState = recorded(); ... assertPerfVerdict(...);
//! ```

/// What:
///  `Judge` and `judge` compute broken requirements from the recorded report.
/// Why:
///  the run builds its document and verdict from the same pure judge as the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { judge } from './native-perf-judge.ts';
/// ```
use crate::latency_judging::judge;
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
///  `assert_perf_verdict` and `PerfVerdictError` decide a finished run's status.
/// Why:
///  failed samples win over broken bounds and the binary exits nonzero on either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertPerfVerdict } from './native-perf-verdict.ts';
/// ```
use crate::latency_verdict::{
    PerfVerdictError,
    assert_perf_verdict,
};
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
///  setup, measurement and cleanup failures return through one type.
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
///  `enable_ssh_signing` configures the signed fixture repositories.
/// Why:
///  signed commit scenarios sign every commit over SSH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { enableSshSigning } from './native-perf-git.ts';
/// ```
use crate::measure_git_git::{
    MonotonicClock,
    enable_ssh_signing,
};
/// What:
///  `measure`, `PrepareSample` and `ScenarioSetting` run one scenario's paired samples.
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
///  `make_root` copies the wrapper and builds the scratch directory layout.
/// Why:
///  no sample races a rebuild and every fixture stays in the run's scratch tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeRoot } from './native-perf-root.ts';
/// ```
use crate::measure_git_root::make_root;
/// What:
///  `RandomSource` supplies the edit lines' decimals and `sample_edits_of_with_random` checks file counts.
/// Why:
///  tests inject a fixed random source while production reads system randomness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sampleEditsOf } from './native-perf-shape.ts';
/// ```
use crate::measure_git_sample_edits::{
    RandomSource,
    sample_edits_of_with_random,
};
/// What:
///  `remove_scratch_root` removes the scratch tree after the services stop.
/// Why:
///  cleanup waits for any process still writing in the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeScratchRoot } from './native-perf-scratch.ts';
/// ```
use crate::measure_git_scratch::remove_scratch_root;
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
///  `make_service`, `PerfService`, `assert_service_answers` and `make_signing_key` handle services and signing.
/// Why:
///  commit scenarios need their services checked before samples start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertServiceAnswers, makeService, makeSigningKey } from './native-perf-service.ts';
/// ```
use crate::measure_git_service::{
    PerfService,
    make_service,
};
use crate::measure_git_service_checks::{
    assert_service_answers,
    make_signing_key_with_program,
};
/// What:
///  `make_fixture` makes default or shaped fixture repositories.
/// Why:
///  the run creates four fixture repositories from one entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makeFixture } from './native-perf-shape.ts';
/// ```
use crate::measure_git_shape::make_fixture;
/// What:
///  `ReportDocument`, `build_document` and `serialize_document` build the report artifact.
/// Why:
///  the program returns the document and its printed lines for the binary to emit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const document = { schemaVersion: 3, ... };
/// ```
use crate::measure_git_document::{
    ReportDocument,
    build_document,
};
/// What:
///  `Path` and `PathBuf` name the scratch tree and fixtures.
/// Why:
///  the run owns the paths it creates and removes.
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
///  `DirBuilderExt` makes the scratch parent private.
/// Why:
///  the reference creates `~/temp/agent` with mode 0700.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(scratchParent, { recursive: true, mode: 0o700 });
/// ```
use std::os::unix::fs::DirBuilderExt;

/// What:
///  `RunOutput` holds the document,
///  printed report lines and the verdict error of one finished run.
/// Why:
///  the binary writes and prints the result while tests inspect it with fixed clocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunOutput = { document: ReportDocument; reportLines: string[]; verdict: PerfVerdictError | undefined };
/// ```
pub struct RunOutput {
    /// Report document built after evidence collection.
    pub document: ReportDocument,
    /// Human report lines in scenario order.
    pub report_lines: Vec<String>,
    /// Verdict failure when samples failed or a bound broke.
    pub verdict: Result<(), PerfVerdictError>,
}

/// What:
///  Return this user's home directory from the injected `HOME` variable.
/// Why:
///  tests isolate the scratch tree by giving the process its own home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// homedir()
/// ```
fn home_directory() -> Result<PathBuf, MeasureGitError> {
    // What: Read the optional HOME variable.
    // Why:  the scratch root is always built below the caller's home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // homedir()
    // ```
    return match std::env::var_os("HOME") {
        Some(home) => Ok(PathBuf::from(home)),
        None => Err(MeasureGitError::message("HOME is not set")),
    };
}

/// What:
///  Create the private scratch parent directory.
/// Why:
///  `makeRoot` expects its parent to exist and the directory belongs to this user only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(scratchParent, { recursive: true, mode: PRIVATE_DIRECTORY_MODE });
/// ```
fn make_scratch_parent(scratch_parent: &Path) -> Result<(), MeasureGitError> {
    // What: Build a recursive directory builder with private permissions.
    // Why:  only this user should reach the run's fixtures and services.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(scratchParent, { recursive: true, mode: 0o700 });
    // ```
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    builder.mode(0o700);
    builder.create(scratch_parent)?;
    return Ok(());
}

/// What:
///  `MeasureContext` gathers the state one run needs while it measures scenarios.
/// Why:
///  the measure function takes one borrowed context instead of many separate arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // closures inside measureAll capture the run state
/// ```
struct MeasureContext<'a> {
    /// Validated command-line options.
    options: &'a ProgramOptions,
    /// Scratch root of this run.
    root: &'a Path,
    /// Wrapped repository of the unsigned commit scenario.
    wrapped_repository: &'a Path,
    /// Wrapped repository of the signed commit scenario.
    wrapped_signed_repository: &'a Path,
    /// Shared commit sample edits and preparation.
    edits: &'a Arc<crate::measure_git_sample_edits::SampleEdits>,
    /// Service handle serving wanted wrapped repositories.
    service: &'a mut PerfService,
    /// Monotonic clock for every sample.
    clock: &'a dyn MonotonicClock,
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
async fn measure_all(
    context: &mut MeasureContext<'_>,
) -> Result<(crate::latency_recording::RecordedScenarios, crate::measure_git_evidence::Evidence), MeasureGitError> {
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
    let wrapped_signed_repository: &Path = context.wrapped_signed_repository;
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
    let served: [(&str, &Path); 2] = [
        ("commit-service", wrapped_repository),
        ("commit-signed-service", wrapped_signed_repository),
    ];
    for (name, directory) in served {
        if !options.wanted(name) {
            continue;
        }
        // What: Start the service of this wrapped repository and ask whether it answers.
        // Why:  a service that cannot be reached fails once before any sample runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await service.serve(join(directory, '.git')); await assertServiceAnswers({ root, runtime: service.runtime, directory });
        // ```
        let git_directory: PathBuf = directory.join(".git");
        service.serve(git_directory.as_path()).await?;
        assert_service_answers(root, service.runtime.as_path(), directory, clock).await?;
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
            command: Arc::new(move |_sample: i64| { return arguments.clone(); }),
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
        if !options.wanted(name) {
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
            (String::from("commit-service"), wrapped_repository.to_path_buf()),
            (
                String::from("commit-signed-service"),
                wrapped_signed_repository.to_path_buf(),
            ),
        ],
    )
    .await?;
    let recorded_state = recorder.recorded();
    return Ok((recorded_state, evidence));
}

/// What:
///  Run one complete latency program with fixed clocks,
///  random source and timestamp.
/// Why:
///  the binary supplies production sources and tests supply fixed ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main() { ... }
/// ```
pub async fn measure_program(
    options: ProgramOptions,
    clock: &dyn MonotonicClock,
    random: Arc<dyn RandomSource + Send + Sync>,
    timestamp: String,
    keygen_program: &str,
) -> Result<RunOutput, MeasureGitError> {
    // What: Build the private scratch parent path under the user's home.
    // Why:  every fixture and service directory lives below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratchParent = join(homedir(), 'temp', 'agent');
    // ```
    let scratch_parent: PathBuf = home_directory()?.join("temp").join("agent");
    make_scratch_parent(scratch_parent.as_path())?;
    // What: Make the scratch root with the wrapper copy and linked tools.
    // Why:
    //  the run measures a stable copy of the binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = await makeRoot({ scratchParent, binary: resolve(values.binary), tools: values.tool ?? [] });
    // ```
    let root: PathBuf = make_root(scratch_parent.as_path(), options.binary.as_path(), options.tools.as_slice())?;
    // What: Create the forwarding fixture repositories.
    // Why:  forwarded samples run in these two repositories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directRepository = await fixture('direct-repo'); const wrappedRepository = await fixture('wrapped-repo');
    // ```
    let shape: Option<&Path> = options.shape.as_deref();
    let hooks_from: Option<&Path> = options.hooks_from.as_deref();
    let direct_repository: PathBuf =
        make_fixture(root.as_path(), "direct-repo", shape, hooks_from).await?;
    let wrapped_repository: PathBuf =
        make_fixture(root.as_path(), "wrapped-repo", shape, hooks_from).await?;
    // What: Resolve the tracked files and preparation record for commit samples.
    // Why:  the same names hold in both fixture repositories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const edits = await sampleEditsOf({ ... });
    // ```
    let edits_record = sample_edits_of_with_random(
        root.as_path(),
        options.shape.is_some(),
        direct_repository.as_path(),
        options.files.as_deref(),
        options.new_files.as_deref(),
        options.change_rules,
        random,
    )
    .await?;
    let edits: Arc<crate::measure_git_sample_edits::SampleEdits> = Arc::new(edits_record);
    // What: Make the throwaway signing key in the scratch root.
    // Why:  signed fixtures never use the person's key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signing = await makeSigningKey({ root });
    // ```
    let signing = make_signing_key_with_program(root.as_path(), keygen_program).await?;
    // What: Create the signed fixture repositories.
    // Why:  signed commit samples run in their own repositories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directSignedRepository = await fixture('direct-signed-repo'); const wrappedSignedRepository = await fixture('wrapped-signed-repo');
    // ```
    let direct_signed_repository: PathBuf =
        make_fixture(root.as_path(), "direct-signed-repo", shape, hooks_from).await?;
    let wrapped_signed_repository: PathBuf =
        make_fixture(root.as_path(), "wrapped-signed-repo", shape, hooks_from).await?;
    // What: Enable SSH signing in both signed repositories.
    // Why:  their commits sign with the throwaway key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await Promise.all([directSignedRepository, wrappedSignedRepository].map((directory) => enableSshSigning({ root, directory, ...signing })));
    // ```
    enable_ssh_signing(
        root.as_path(),
        direct_signed_repository.as_path(),
        signing.key.as_path(),
        signing.allowed_signers.as_path(),
    )
    .await?;
    enable_ssh_signing(
        root.as_path(),
        wrapped_signed_repository.as_path(),
        signing.key.as_path(),
        signing.allowed_signers.as_path(),
    )
    .await?;
    // What: Make the service runtime directory and handle.
    // Why:  commit scenarios start one service per wrapped repository inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = await makeService({ program: resolve(values.binary), root, scratchParent, traceDirectory });
    // ```
    let mut service: PerfService = make_service(
        options.binary.as_path(),
        root.as_path(),
        scratch_parent.as_path(),
        options.trace_directory.as_deref(),
    )?;
    // What: Run every wanted scenario and collect the evidence while holding the service.
    // Why:  cleanup still runs when measurement fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await using held = scratch; const evidence = await measureAll();
    // ```
    let measured = measure_all(&mut MeasureContext {
        options: &options,
        root: root.as_path(),
        wrapped_repository: wrapped_repository.as_path(),
        wrapped_signed_repository: wrapped_signed_repository.as_path(),
        edits: &edits,
        service: &mut service,
        clock,
    })
    .await;
    // What: Stop the services and remove the scratch tree on both success and failure.
    // Why:
    //  no service or detached process is left writing in a removed or kept tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await service.stop(); await removeScratchRoot({ root });
    // ```
    let stopped = service.stop().await;
    let removed = remove_scratch_root(root.as_path(), None).await;
    // What: Return the measurement error first when one occurred.
    // Why:  a failed run reports its own reason after cleaning up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // disposal errors do not hide the measurement error
    // ```
    let (recorded_state, evidence) = match measured {
        Err(error) => {
            return Err(error);
        }
        Ok(result) => {
            stopped?;
            removed?;
            result
        }
    };
    // What: Judge the recorded reports through the shared requirement function.
    // Why:  every forwarded p95 and every commit round bound is checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const violations = judge(recordedState.report);
    // ```
    let violations = judge(recorded_state.report.as_slice());
    // What: Build the report document with the caller's injected timestamp.
    // Why:  the document is written before the verdict error is returned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = { schemaVersion: 3, date: new Date().toISOString(), ... };
    // ```
    let document: ReportDocument = build_document(
        timestamp,
        options.binary.as_path(),
        options.samples,
        recorded_state.failures,
        recorded_state.report,
        evidence,
    );
    // What: Build one printed line per recorded scenario report.
    // Why:  the report lines are the run's printed evidence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reportLines = recordedState.report.map(reportLine);
    // ```
    let report_lines: Vec<String> = document
        .report
        .iter()
        .map(report_line)
        .collect::<Vec<String>>();
    // What: Decide the verdict from the recorded failures and violations.
    // Why:  failed samples win over broken bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assertPerfVerdict({ failures: recordedState.failures, violations });
    // ```
    let verdict: Result<(), PerfVerdictError> =
        assert_perf_verdict(document.failures.as_slice(), violations.as_slice());
    // What: Return the document, lines and verdict to the binary.
    // Why:  the binary writes the artifact, prints lines and chooses its exit status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { document, reportLines, verdict };
    // ```
    return Ok(RunOutput {
        document,
        report_lines,
        verdict,
    });
}
