//! What:
//!  Reads one rented gate's image-build,
//!  compile,
//!  suite and Clippy spans,
//!  and its highest memory.
//! Why:
//!  The summary prints each stage or says it is not shown,
//!  and the two container stages overlap so neither may be added to another.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateStagesOf, highestMemoryMibOf } from './native-rented-gate-timeline.ts';
//! ```

/// What:
///  `MachineSample` is one sample the timeline reads containers and memory from.
/// Why:
///  Container lifetimes use container names and memory peak uses the MiB readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { MachineSample } from './rented_options_log_lines.rs';
/// ```
use crate::rented_options_log_lines::MachineSample;
/// What:
///  `TimedLine` is one stamped gate log line the timeline searches for markers.
/// Why:
///  Build steps,
///  commits and the gate end are found by text prefixes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { TimedLine } from './rented_options_log_lines.rs';
/// ```
use crate::rented_options_log_lines::TimedLine;
/// What:
///  `GATE_END_MARK` is the prefix of the line that ends the gate.
/// Why:
///  The timeline bounds the gate at its own end line rather than the checks that follow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GATE_END_MARK } from './rented_options_shared_constants.rs';
/// ```
use crate::rented_options_shared_constants::GATE_END_MARK;
/// What:
///  `seconds_rounded` turns a millisecond span into printed seconds.
/// Why:
///  Every stage span and the summary's wall time uses the same rounding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { seconds_rounded } from './rented_options_step_seconds.rs';
/// ```
use crate::rented_options_step_seconds::seconds_rounded;

/// What:
///  `COMMIT_MARK` starts the line that ends one image build.
/// Why:
///  The two image builds are told apart by the repository name after this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMIT_MARK = 'COMMIT ';
/// ```
const COMMIT_MARK: &str = "COMMIT ";
/// What:
///  `STEP_MARK` starts every build-step line.
/// Why:
///  The base build starts at the first step line and the test build at the first step after the base commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP_MARK = 'STEP ';
/// ```
const STEP_MARK: &str = "STEP ";
/// What:
///  `DERIVED_BASE_REPOSITORY` is the repository prefix of the derived base image commit.
/// Why:
///  A machine that already held the base prints no commit for it and has no image-build stage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DERIVED_BASE_REPOSITORY = 'localhost/git-policy-native-test-base:';
/// ```
const DERIVED_BASE_REPOSITORY: &str = "localhost/git-policy-native-test-base:";
/// What:
///  `TEST_IMAGE_REPOSITORY` is the repository prefix of the test image commit.
/// Why:
///  The compile stage ends at this commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_IMAGE_REPOSITORY = 'localhost/git-policy-native-test:';
/// ```
const TEST_IMAGE_REPOSITORY: &str = "localhost/git-policy-native-test:";
/// What:
///  `SUITE_CONTAINER_SUFFIX` is the end of the gate suite container's name.
/// Why:
///  Container lifetimes are matched by this suffix inside each sample's names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUITE_CONTAINER_SUFFIX = '-suite';
/// ```
const SUITE_CONTAINER_SUFFIX: &str = "-suite";
/// What:
///  `CLIPPY_CONTAINER_SUFFIX` is the end of the Clippy container's name.
/// Why:
///  The Clippy stage is read from samples that name a container ending in this suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLIPPY_CONTAINER_SUFFIX = '-clippy';
/// ```
const CLIPPY_CONTAINER_SUFFIX: &str = "-clippy";

/// What:
///  `StageSpan` is one stage's first clock,
///  last clock and rounded length.
/// Why:
///  The summary prints the length and the wall time reads the gate's first and last clocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StageSpan = { readonly startMilliseconds: number; readonly endMilliseconds: number; readonly seconds: number };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct StageSpan {
    /// What:
    ///  `start_milliseconds: f64` is the machine's clock at the stage's first line or sample.
    /// Why:
    ///  Stage length is end minus start on the machine's own clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly startMilliseconds: number;
    /// ```
    pub start_milliseconds: f64,
    /// What:
    ///  `end_milliseconds: f64` is the machine's clock at the stage's last line or sample.
    /// Why:
    ///  It also supplies the gate's end clock for wall time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly endMilliseconds: number;
    /// ```
    pub end_milliseconds: f64,
    /// What:
    ///  `seconds: f64` is the rounded length printed beside the stage name.
    /// Why:
    ///  The captured lines print whole or two-decimal seconds from this value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly seconds: number;
    /// ```
    pub seconds: f64,
}

/// What:
///  `GateStages` holds the optional clocks and spans one log and samples file show.
/// Why:
///  An absent stage must stay absent rather than become a zero length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateStages = {
///   readonly startMilliseconds?: number;
///   readonly endMilliseconds?: number;
///   readonly imageBuild?: StageSpan;
///   readonly compile?: StageSpan;
///   readonly suite?: StageSpan;
///   readonly clippy?: StageSpan;
/// };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct GateStages {
    /// What:
    ///  `start_milliseconds: Option<f64>` is the clock of the gate's first stamped line.
    /// Why:
    ///  Wall time is absent when the log has no line at all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly startMilliseconds?: number;
    /// ```
    pub start_milliseconds: Option<f64>,
    /// What:
    ///  `end_milliseconds: Option<f64>` is the clock of the line starting with `GATE-END=`.
    /// Why:
    ///  Checks may follow the gate's own end and must not stretch its wall time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly endMilliseconds?: number;
    /// ```
    pub end_milliseconds: Option<f64>,
    /// What:
    ///  `image_build: Option<StageSpan>` is the derived base image build,
    ///  absent when the base already stood.
    /// Why:
    ///  The summary reports an absent build rather than a zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly imageBuild?: StageSpan;
    /// ```
    pub image_build: Option<StageSpan>,
    /// What:
    ///  `compile: Option<StageSpan>` is the test image build that holds the compile.
    /// Why:
    ///  A log that ended before the test commit shows no compile stage.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly compile?: StageSpan;
    /// ```
    pub compile: Option<StageSpan>,
    /// What:
    ///  `suite: Option<StageSpan>` is the suite container's sampled life.
    /// Why:
    ///  The sampler's first and last samples naming the suite container define it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly suite?: StageSpan;
    /// ```
    pub suite: Option<StageSpan>,
    /// What:
    ///  `clippy: Option<StageSpan>` is Clippy's sampled container life.
    /// Why:
    ///  Clippy overlaps the suite and is printed without being added to it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly clippy?: StageSpan;
    /// ```
    pub clippy: Option<StageSpan>,
}

/// What:
///  `MemoryPeak` is either a found highest reading or the absence of any reading.
/// Why:
///  A sample with no `/proc/meminfo` reading must not be printed as zero MiB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MemoryPeak = { readonly found: true; readonly peakMib: number } | { readonly found: false };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub enum MemoryPeak {
    /// What:
    ///  `Found` wraps the highest MiB reading found in at least one sample.
    /// Why:
    ///  The summary prints this number after `highest memory in use:`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { readonly found: true; readonly peakMib: number };
    /// ```
    Found {
        /// What:
        ///  `peak_mib: f64` is the highest reading in MiB.
        /// Why:
        ///  JavaScript numbers are binary64 and readings compare as numbers.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly peakMib: number;
        /// ```
        peak_mib: f64,
    },
    /// What:
    ///  `NotFound` marks a samples file whose lines held no memory reading.
    /// Why:
    ///  The summary says the peak is not shown rather than printing zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { readonly found: false };
    /// ```
    NotFound,
}

/// What:
///  `LinePosition` is a found line or the absence of a marker.
/// Why:
///  A missing step or commit line must be distinguishable from a line at clock zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinePosition = { kind: 'found'; line: TimedLine } | { kind: 'absent' };
/// ```
enum LinePosition<'log> {
    /// What:
    ///  `Found` borrows the first line that begins with the marker.
    /// Why:
    ///  Its clock becomes the start or end of a stage span.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'found'; line: TimedLine };
    /// ```
    Found {
        /// What:
        ///  `line: &'log TimedLine` borrows the matched line from the log slice.
        /// Why:
        ///  the helper returns a view without copying the line.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly line: TimedLine;
        /// ```
        line: &'log TimedLine,
    },
    /// What:
    ///  `Absent` marks a log holding no line with the marker.
    /// Why:
    ///  An absent marker makes its stage absent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'absent' };
    /// ```
    Absent,
}

/// What:
///  `span_of` builds a `StageSpan` from two clocks with rounded seconds.
/// Why:
///  Every stage span uses the same difference and rounding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spanOf({ startMilliseconds, endMilliseconds }) {
///   return { startMilliseconds, endMilliseconds, seconds: secondsRounded({ milliseconds: endMilliseconds - startMilliseconds }) };
/// }
/// ```
fn span_of(
    start_milliseconds: f64,
    end_milliseconds: f64,
) -> StageSpan {
    // What: `end_milliseconds - start_milliseconds` computes the span in milliseconds.
    // Why:  the rounding helper expects milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // secondsRounded({ milliseconds: endMilliseconds - startMilliseconds });
    // ```
    let milliseconds: f64 = end_milliseconds - start_milliseconds;
    return StageSpan {
        start_milliseconds,
        end_milliseconds,
        seconds: seconds_rounded(milliseconds),
    };
}

/// What:
///  `line_index_of` finds the first line beginning with a marker,
///  optionally at or after another line's clock.
/// Why:
///  The timeline locates build steps and commits by text marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineIndexOf({ lines, marker, after }) {
///   const found = lines.find((line) => (!after || line.atMilliseconds >= after.atMilliseconds) && line.text.startsWith(marker));
///   return found ? { kind: 'found', line: found } : { kind: 'absent' };
/// }
/// ```
fn line_index_of<'log>(
    lines: &'log [TimedLine],
    marker: &str,
    after: Option<&TimedLine>,
) -> LinePosition<'log> {
    for line in lines {
        if let Some(previous) = after
            && line.at_milliseconds < previous.at_milliseconds
        {
            continue;
        }
        // What: `line.text.starts_with(marker)` borrows the line text for a prefix check.
        // Why:  the TypeScript finder checks `startsWith`, not containment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.text.startsWith(marker)) return { kind: 'found', line };
        // ```
        if line.text.starts_with(marker) {
            return LinePosition::Found {
                line,
            };
        }
    }
    // What: `LinePosition::Absent` records that no line held the marker.
    // Why:  the caller turns it into an absent stage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'absent' };
    // ```
    return LinePosition::Absent;
}

/// What:
///  `span_of_positions` builds a span only when both its start and end lines were found.
/// Why:
///  A stage missing either boundary is absent rather than guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spanOfPositions({ start, end }) {
///   if (start.kind === 'absent' || end.kind === 'absent') return undefined;
///   return spanOf({ startMilliseconds: start.line.atMilliseconds, endMilliseconds: end.line.atMilliseconds });
/// }
/// ```
fn span_of_positions(
    start: &LinePosition<'_>,
    end: &LinePosition<'_>,
) -> Option<StageSpan> {
    // What: the tuple pattern matches both found variants at once.
    // Why:  both clocks are needed before a span exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (start.kind !== 'found' || end.kind !== 'found') return undefined;
    // ```
    let (LinePosition::Found {
        line: start_line,
    }, LinePosition::Found {
        line: end_line,
    }) = (start, end)
    else {
        return None;
    };
    return Some(span_of(
        start_line.at_milliseconds,
        end_line.at_milliseconds,
    ));
}

/// What:
///  `container_life_of` returns the first and last sample that named a container with the suffix.
/// Why:
///  The sampler sees a container from its start through its end,
///  and a name is matched anywhere inside a sample's container names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerLifeOf({ samples, suffix }) {
///   const named = samples.filter((sample) => sample.containers.some((name) => name.includes(suffix)));
///   if (named.length === 0) return undefined;
///   return spanOf({ startMilliseconds: named[0].atMilliseconds, endMilliseconds: named[named.length - 1].atMilliseconds });
/// }
/// ```
fn container_life_of(
    samples: &[MachineSample],
    suffix: &str,
) -> Option<StageSpan> {
    let mut first: Option<&MachineSample> = None;
    let mut last: Option<&MachineSample> = None;
    for sample in samples {
        let mut names_it: bool = false;
        for name in &sample.containers {
            if name.contains(suffix) {
                names_it = true;
                break;
            }
        }
        if !names_it {
            continue;
        }
        if first.is_none() {
            first = Some(sample);
        }
        last = Some(sample);
    }
    let first_sample: &MachineSample = first?;
    let last_sample: &MachineSample = last?;
    return Some(span_of(
        first_sample.at_milliseconds,
        last_sample.at_milliseconds,
    ));
}

/// What:
///  `gate_stages_of` reads the gate clocks and each stage from a log and a samples file.
/// Why:
///  The gate summary prints these stages and wall time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateStagesOf({ lines, samples }) { /* marker searches and container lives */ }
/// ```
pub fn gate_stages_of(
    lines: &[TimedLine],
    samples: &[MachineSample],
) -> GateStages {
    let start_milliseconds: Option<f64> = lines
        .first()
        .map(|first| return first.at_milliseconds);
    let mut end_milliseconds: Option<f64> = None;
    for line in lines {
        if line.text.starts_with(GATE_END_MARK) {
            end_milliseconds = Some(line.at_milliseconds);
            break;
        }
    }
    // What: `line_index_of` finds the derived base image commit line by its full marker.
    // Why:  the base build ends there when the machine built it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseCommit = lineIndexOf({ lines, marker: `${COMMIT_MARK}${DERIVED_BASE_REPOSITORY}` });
    // ```
    let base_commit: LinePosition<'_> = line_index_of(
        lines,
        &format!("{COMMIT_MARK}{DERIVED_BASE_REPOSITORY}"),
        None,
    );
    // What: `line_index_of` finds the test image commit that ends the compile.
    // Why:  a log without this commit has no compile stage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const testCommit = lineIndexOf({ lines, marker: `${COMMIT_MARK}${TEST_IMAGE_REPOSITORY}` });
    // ```
    let test_commit: LinePosition<'_> = line_index_of(
        lines,
        &format!("{COMMIT_MARK}{TEST_IMAGE_REPOSITORY}"),
        None,
    );
    // What: `line_index_of` finds the first build step line.
    // Why:  the derived base build starts at the first step of all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseStart = lineIndexOf({ lines, marker: STEP_MARK });
    // ```
    let base_start: LinePosition<'_> = line_index_of(lines, STEP_MARK, None);
    // What: `match` supplies the base commit as the optional clock bound for the compile start.
    // Why:  compile begins at the first step line at or after the base commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compileStart = lineIndexOf({ lines, marker: STEP_MARK, ...(baseCommit.kind === 'found' ? { after: baseCommit.line } : {}) });
    // ```
    let compile_start: LinePosition<'_> = match &base_commit {
        LinePosition::Found {
            line,
        } => {
            line_index_of(lines, STEP_MARK, Some(line))
        }
        LinePosition::Absent => {
            line_index_of(lines, STEP_MARK, None)
        }
    };
    let image_build: Option<StageSpan> = span_of_positions(&base_start, &base_commit);
    let compile: Option<StageSpan> = span_of_positions(&compile_start, &test_commit);
    let suite: Option<StageSpan> = container_life_of(samples, SUITE_CONTAINER_SUFFIX);
    let clippy: Option<StageSpan> = container_life_of(samples, CLIPPY_CONTAINER_SUFFIX);
    return GateStages {
        start_milliseconds,
        end_milliseconds,
        image_build,
        compile,
        suite,
        clippy,
    };
}

/// What:
///  `highest_memory_mib_of` returns the highest non-negative memory reading in the samples.
/// Why:
///  The gate summary prints the highest memory the machine had in use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function highestMemoryMibOf({ samples }) {
///   const readings = samples.map((s) => s.usedMib ?? -1).filter((r) => r >= 0);
///   if (readings.length === 0) return { found: false };
///   return { found: true, peakMib: readings.reduce((high, r) => Math.max(high, r)) };
/// }
/// ```
pub fn highest_memory_mib_of(samples: &[MachineSample]) -> MemoryPeak {
    let mut found: bool = false;
    let mut highest: f64 = 0.0;
    for sample in samples {
        let Some(reading) = sample.used_mib else {
            continue;
        };
        if !(reading >= 0.0) {
            continue;
        }
        if !found || reading > highest {
            highest = reading;
            found = true;
        }
    }
    if !found {
        return MemoryPeak::NotFound;
    }
    return MemoryPeak::Found {
        peak_mib: highest,
    };
}
