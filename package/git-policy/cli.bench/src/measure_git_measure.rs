//! What:
//!  Paired direct-versus-wrapped sampling for one latency scenario.
//! Why:
//!  every round alternates which side runs first,
//!  prepares each side before its timer,
//!  and keeps failures and successful samples in the captured order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { measure } from './native-perf-measure.ts';
//! ```

/// What:
///  `MeasureGitError` is the shared failure returned by measurement.
/// Why:
///  preparation,
///  eviction,
///  timing and report construction share one error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `timed` and the timed setting run one sample through the reference runner.
/// Why:
///  the measure loop uses the same timing function as direct calls and fixture replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { timed } from './native-perf-git.ts';
/// ```
use crate::measure_git_git::{
    MonotonicClock,
    TimedResult,
    TimedSetting,
    timed,
};
/// What:
///  `evict_repository_cache` drops the fixture's clean file pages before a cold sample.
/// Why:
///  both sides can be measured with the same cache state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { evictRepositoryCache } from './native-perf-shape.ts';
/// ```
use crate::measure_git_shape::evict_repository_cache;
/// What:
///  `RoundSample`,
///  `paired_rounds` and the report records come from the shared pure modules.
/// Why:
///  the measure loop feeds the existing statistics and verdict inputs without duplicate formulas.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pairedRounds, type RoundSample } from './native-perf-statistics.ts';
/// import { scenarioReport, type ScenarioKind, type ScenarioMeasurement, type SampleFailure } from './native-perf-measure.ts';
/// ```
use crate::latency_scenario_report::{
    SampleFailure,
    ScenarioKind,
    ScenarioMeasurement,
    scenario_report,
};
/// What:
///  `RoundSample` and `paired_rounds` check whether any round has both sides successful.
/// Why:
///  a scenario with no paired round reports only its failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pairedRounds, type RoundSample } from './native-perf-statistics.ts';
/// ```
use crate::latency_statistics::{
    RoundSample,
    paired_rounds,
};
/// What:
///  `Future`,
///  `Pin`,
///  `Fn`,
///  `Path`,
///  `PathBuf`,
///  `Arc` and `Duration` describe the callbacks and timing.
/// Why:
///  the setting carries a type-erased prepare callback and a command closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// import { setTimeout as pause } from 'node:timers/promises';
/// ```
use std::future::Future;
/// What:
///  `Path` and `PathBuf` name the fixture repositories and trace directory.
/// Why:
///  each sample runs in one side's repository.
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
///  `Pin` holds a boxed future without moving it.
/// Why:
///  the prepare trait returns one trait object future with the caller's lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promise<void>
/// ```
use std::pin::Pin;
/// What:
///  `Arc` shares the prepare and command callbacks with the setting.
/// Why:
///  the program uses one edits record from both its command and prepare functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // closures capture edits
/// ```
use std::sync::Arc;
/// What:
///  `Duration` is the post-sample pause length.
/// Why:
///  the reference timers accept milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setTimeout as pause } from 'node:timers/promises';
/// ```
use std::time::Duration;

/// What:
///  `PrepareFuture` is the boxed future one prepare callback returns.
/// Why:
///  the setting stores prepare callbacks of different concrete types behind one trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PrepareFuture = Promise<void>;
/// ```
pub type PrepareFuture<'a> = Pin<
    Box<dyn Future<Output = Result<(), MeasureGitError>> + Send + 'a>,
>;

/// What:
///  `PrepareSample` prepares one side's repository before its timer starts.
/// Why:
///  commit samples edit files while forwarded scenarios do no preparation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Prepare = (request: { directory: string; sample: number }) => Promise<void>;
/// ```
pub trait PrepareSample: Send + Sync {
    /// What:
    ///  Run the scenario's preparation for one directory and round.
    /// Why:
    ///  preparation happens before the timer and never counts as latency.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prepare({ directory, sample });
    /// ```
    fn prepare<'a>(
        &'a self,
        directory: &'a Path,
        sample: i64,
    ) -> PrepareFuture<'a>;
}

/// What:
///  `ScenarioSetting` is everything one scenario needs to run its samples.
/// Why:
///  the program builds forwarded and commit settings with the same typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioSetting = { name: string; prepare?: Prepare; command: (request: { sample: number }) => readonly string[]; kind: ScenarioKind; samples: number; root: string; directRepository: string; wrappedRepository: string; runtime?: string; traceDirectory?: string; cold?: boolean; pauseMilliseconds?: number };
/// ```
#[derive(Clone)]
pub struct ScenarioSetting {
    /// Scenario name used in failures and reports.
    pub name: String,
    /// Optional per-side preparation callback.
    pub prepare: Option<Arc<dyn PrepareSample>>,
    /// Callback building the Git arguments for one round.
    pub command: Arc<dyn Fn(i64) -> Vec<String> + Send + Sync>,
    /// Which latency requirement applies.
    pub kind: ScenarioKind,
    /// Number of rounds to sample.
    pub samples: i64,
    /// Scratch root that holds the wrapper copy and home.
    pub root: PathBuf,
    /// Repository of the direct arm.
    pub direct_repository: PathBuf,
    /// Repository of the wrapped arm.
    pub wrapped_repository: PathBuf,
    /// Runtime directory of the commit service;
    /// absent for forwarded scenarios.
    pub runtime: Option<PathBuf>,
    /// Directory receiving one trace file per sample;
    /// absent runs untraced.
    pub trace_directory: Option<PathBuf>,
    /// Whether to evict each repository's cached pages before every sample.
    pub cold: bool,
    /// Milliseconds to wait after each sample;
    /// absent starts the next sample immediately.
    pub pause_milliseconds: Option<f64>,
}

/// What:
///  `TimedSample` pairs one timed result with its arm and round number.
/// Why:
///  the measure loop records the round on the side that produced it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TimedSample = { wrapped: boolean; sample: number; result: TimedResult };
/// ```
struct TimedSample {
    /// Whether the wrapped arm ran.
    wrapped: bool,
    /// Round number of the sample.
    sample: i64,
    /// Measured duration and exit outcome.
    result: TimedResult,
}

/// What:
///  Run one sample's preparation,
///  optional cache eviction,
///  timed command and post-sample pause.
/// Why:
///  each side's work settles before the next timed command starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runSample(...): Promise<TimedSample>
/// ```
async fn run_sample(
    setting: &ScenarioSetting,
    wrapped: bool,
    sample: i64,
    clock: &dyn MonotonicClock,
) -> Result<TimedSample, MeasureGitError> {
    // What: `directory` is the repository of the side that runs.
    // Why:  direct and wrapped arms never share index state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = wrapped ? wrappedRepository : directRepository;
    // ```
    let directory: &Path = if wrapped {
        setting.wrapped_repository.as_path()
    } else {
        setting.direct_repository.as_path()
    };
    if let Some(prepare) = setting.prepare.as_ref() {
        // What: Await the optional preparation callback with this side's directory.
        // Why:  its edits finish before the timer starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await prepare?.({ directory, sample });
        // ```
        prepare.prepare(directory, sample).await?;
    }
    if setting.cold {
        // What: Evict the repository's cached pages before this sample.
        // Why:  both arms read from disk under the same cache state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await evictRepositoryCache(directory);
        // ```
        evict_repository_cache(directory).await?;
    }
    // What: `trace_path` names this sample's trace file when tracing is enabled.
    // Why:  the file name names the scenario, round and side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trace = traceDirectory === undefined ? undefined : join(traceDirectory, `${name}-${String(sample)}-${wrapped ? 'wrapped' : 'direct'}.strace`);
    // ```
    let trace_path: Option<PathBuf> = match setting.trace_directory.as_ref() {
        Some(trace_directory) => {
            // What: Choose the side word printed in the trace file name.
            // Why:  direct and wrapped traces stay distinguishable.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const side = wrapped ? 'wrapped' : 'direct';
            // ```
            let side: &str = if wrapped { "wrapped" } else { "direct" };
            Some(
                trace_directory.join(format!("{}-{sample}-{side}.strace", setting.name)),
            )
        }
        None => None,
    };
    // What: `arguments` is the Git argument array for this round.
    // Why:  the scenario's command callback may name the sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments_ = command({ sample });
    // ```
    let arguments: Vec<String> = (setting.command)(sample);
    // What: `timed_setting` carries the side's repository, trace and runtime.
    // Why:  the shared timed function runs the executable and environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await timed({ root, wrapped, runtime, directory, arguments_, trace });
    // ```
    let timed_setting: TimedSetting = TimedSetting {
        root: setting.root.clone(),
        wrapped,
        runtime: setting.runtime.clone(),
        directory: directory.to_path_buf(),
        arguments,
        trace: trace_path,
    };
    let result: TimedResult = timed(&timed_setting, clock).await?;
    if let Some(pause_value) = setting.pause_milliseconds {
        // What: Compute the pause length in whole milliseconds.
        // Why:  a non-positive or non-finite value waits zero milliseconds as the reference timer does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await pause(pauseMilliseconds);
        // ```
        let milliseconds: u64 = if pause_value.is_finite() && pause_value > 0.0 {
            pause_value.trunc() as u64
        } else {
            0
        };
        tokio::time::sleep(Duration::from_millis(milliseconds)).await;
    }
    // What: Return the timed sample with its arm and round.
    // Why:  the caller records its success or failure in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { wrapped, sample, result };
    // ```
    return Ok(TimedSample {
        wrapped,
        sample,
        result,
    });
}

/// What:
///  Measure every sample of one scenario and build its report when a paired round exists.
/// Why:
///  the program and fixture replay get failures and the same report records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function measure(setting, clock): Promise<ScenarioMeasurement>
/// ```
pub async fn measure(
    setting: &ScenarioSetting,
    clock: &dyn MonotonicClock,
) -> Result<ScenarioMeasurement, MeasureGitError> {
    // What: `direct_samples` keeps successful direct rounds in measurement order.
    // Why:  the report's raw direct list follows the rounds that succeeded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const direct: RoundSample[] = [];
    // ```
    let mut direct_samples: Vec<RoundSample> = Vec::new();
    // What: `wrapped_samples` keeps successful wrapped rounds in measurement order.
    // Why:  pairing looks up wrapped rounds in wrapped order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrappedSamples: RoundSample[] = [];
    // ```
    let mut wrapped_samples: Vec<RoundSample> = Vec::new();
    // What: `failures` keeps every nonzero sample in run order.
    // Why:  the verdict reports failures before any bound violation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures: SampleFailure[] = [];
    // ```
    let mut failures: Vec<SampleFailure> = Vec::new();
    for sample in 0..setting.samples {
        // What: Choose the side order for this round, flipping every round.
        // Why:  alternating the first side cancels cache order effects.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const order = (sample % 2) === 0 ? [false, true] : [true, false];
        // ```
        let order: [bool; 2] = if sample % 2 == 0 {
            [false, true]
        } else {
            [true, false]
        };
        for wrapped in order {
            // `wrapped` copies the arm flag for this one sample.
            let timed_sample: TimedSample = run_sample(setting, wrapped, sample, clock).await?;
            if timed_sample.result.status != Some(0) {
                // What: Record the failed sample with its optional status and stderr.
                // Why:  a failed sample contributes no statistics but reaches the verdict.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // failures.push({ scenario: name, wrapped, sample, ...(status === undefined ? {} : { status }), stderr });
                // ```
                failures.push(SampleFailure {
                    scenario: setting.name.clone(),
                    wrapped: timed_sample.wrapped,
                    sample: timed_sample.sample,
                    status: timed_sample.result.status.map(i64::from),
                    stderr: timed_sample.result.stderr,
                });
                continue;
            }
            // What: Build the successful round record from the elapsed time.
            // Why:  both statistics and pairing read the round and elapsed fields.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // { sample, elapsed: result.elapsed }
            // ```
            let round: RoundSample = RoundSample {
                sample: timed_sample.sample,
                elapsed: timed_sample.result.elapsed,
            };
            if timed_sample.wrapped {
                wrapped_samples.push(round);
            } else {
                direct_samples.push(round);
            }
        }
    }
    // What: Pair the successful samples by round number.
    // Why:  a scenario with no paired round has no report to judge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paired = pairedRounds({ direct, wrapped: wrappedSamples });
    // ```
    let paired = paired_rounds(direct_samples.as_slice(), wrapped_samples.as_slice());
    if paired.is_empty() {
        // What: Return only the recorded failures.
        // Why:  the measurement omits its report entry when no round paired.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { failures };
        // ```
        return Ok(ScenarioMeasurement {
            failures,
            entry: None,
        });
    }
    // What: Build the scenario report through the shared pure report function.
    // Why:  statistics and raw lists use the captured calculations once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { failures, entry: scenarioReport({ scenario: name, kind, direct, wrapped: wrappedSamples }) };
    // ```
    let entry = scenario_report(
        setting.name.as_str(),
        setting.kind,
        direct_samples.as_slice(),
        wrapped_samples.as_slice(),
    )?;
    return Ok(ScenarioMeasurement {
        failures,
        entry: Some(entry),
    });
}
