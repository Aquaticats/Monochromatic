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
///  `ReportDocument`,
///  `build_document` and `serialize_document` build the report artifact.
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
///  `measure_all` measures every wanted scenario with what `MeasureContext` holds.
/// Why:
///  this file sets the run up around it and removes it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { measureAll } from './native-perf-every-scenario.ts';
/// ```
use crate::measure_git_every_scenario::{
    MeasureContext,
    measure_all,
};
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
///  `make_service`,
///  `PerfService`,
///  `assert_service_answers` and `make_signing_key` handle services and signing.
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
    let root: PathBuf = make_root(
        scratch_parent.as_path(),
        options.binary.as_path(),
        options.tools.as_slice(),
    )?;
    let result = measure_in_root(
        &options,
        clock,
        random,
        &root,
        &scratch_parent,
        keygen_program,
    )
    .await;
    let removal = remove_scratch_root(root.as_path(), None).await;
    let (recorded_state, evidence) =
        after_cleanup(result, removal, "remove disposable repositories")?;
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

/// Retain both the original diagnostic and the cleanup failure when they occur together.
fn after_cleanup<T>(
    outcome: Result<T, MeasureGitError>,
    cleanup: Result<(), MeasureGitError>,
    action: &str,
) -> Result<T, MeasureGitError> {
    return match (outcome, cleanup) {
        (measured, Ok(())) => measured,
        (Ok(_), Err(error)) => Err(error),
        (Err(error), Err(cleanup_error)) => Err(MeasureGitError::message(format!(
            "{error}\nCould not {action} ({cleanup_error})"
        ))),
    };
}

/// Separate fixture setup from the caller that owns cleanup so every early return retires the workspace.
async fn measure_in_root(
    options: &ProgramOptions,
    clock: &dyn MonotonicClock,
    random: Arc<dyn RandomSource + Send + Sync>,
    root: &Path,
    scratch_parent: &Path,
    keygen_program: &str,
) -> Result<
    (
        crate::latency_recording::RecordedScenarios,
        crate::measure_git_evidence::Evidence,
    ),
    MeasureGitError,
> {
    // What: Create the forwarding fixture repositories.
    // Why:  forwarded samples run in these two repositories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directRepository = await fixture('direct-repo'); const wrappedRepository = await fixture('wrapped-repo');
    // ```
    let shape: Option<&Path> = options.shape.as_deref();
    let hooks_from: Option<&Path> = options.hooks_from.as_deref();
    let direct_repository: PathBuf = make_fixture(root, "direct-repo", shape, hooks_from).await?;
    let wrapped_repository: PathBuf = make_fixture(root, "wrapped-repo", shape, hooks_from).await?;
    // What: Resolve the tracked files and preparation record for commit samples.
    // Why:  the same names hold in both fixture repositories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const edits = await sampleEditsOf({ ... });
    // ```
    let edits_record = sample_edits_of_with_random(
        root,
        options.shape.is_some(),
        direct_repository.as_path(),
        options.files.as_deref(),
        options.new_files.as_deref(),
        options.change_rules,
        random,
    )
    .await?;
    let edits: Arc<crate::measure_git_sample_edits::SampleEdits> = Arc::new(edits_record);
    // What: Make the service runtime directory and handle.
    // Why:  commit scenarios start one service per wrapped repository inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = await makeService({ program: resolve(values.binary), root, scratchParent, traceDirectory });
    // ```
    let mut service: PerfService = make_service(
        options.binary.as_path(),
        root,
        scratch_parent,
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
        options,
        root,
        wrapped_repository: wrapped_repository.as_path(),
        keygen_program,
        edits: &edits,
        service: &mut service,
        clock,
    })
    .await;
    let stopped = service.stop().await;
    return after_cleanup(measured, stopped, "stop the benchmark services");
}
