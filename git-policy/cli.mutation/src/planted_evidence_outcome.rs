//! Verdict of one planted guard removal read from nextest output.
//!
//! What:
//!  Turns both output streams and the exit status of a planted run into noticed,
//!  not noticed or build failed,
//!  with compiler error lines kept for a build failure.
//! Why:
//!  A suite that never started because the planted source did not compile says nothing about the guard.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-outcome.ts: judgePlantedRun
//! ```

/// Most compiler error lines kept in a build failure detail.
///
/// What:
///  A `usize` count for the slice limit;
///  siblings `u32` and `u8` would need casts at `take`.
/// Why:
///  A log full of cascading errors stays readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maxDetailLines = 8;
/// ```
const MAX_DETAIL_LINES: usize = 8;

/// What one planted guard removal's run showed.
///
/// What:
///  `PlantedRunVerdict` separates a noticed failure,
///  an unnoticed run and a build failure carrying its error lines.
/// Why:
///  A build failure says nothing about whether the guard was noticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedRunVerdict =
///   | { kind: 'noticed' }
///   | { kind: 'not-noticed' }
///   | { kind: 'build-failed'; detail: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlantedRunVerdict {
    /// The named test failed or was stopped by its slow timeout.
    Noticed,
    /// The run neither stopped at a compile error nor reported the named test as failed.
    NotNoticed,
    /// Cargo stopped the build,
    /// so no test ran.
    BuildFailed {
        /// Up to the first eight compiler error lines,
        /// joined with newlines,
        /// owned because the verdict outlives the output text.
        detail: String,
    },
}

/// Inputs of one planted run judge call.
///
/// What:
///  `PlantedRunInput` borrows both output streams,
///  the optional exit status and the test name that must fail.
/// Why:
///  The judge reads all three without taking ownership of the captured output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { output: string; status?: number; failing: string }
/// ```
#[derive(Debug, Clone, Copy)]
pub struct PlantedRunInput<'a> {
    /// Both output streams of the run.
    pub output: &'a str,
    /// Exit status of the run,
    /// absent when a signal ended it.
    pub status: Option<i32>,
    /// Test name the planted removal must fail.
    pub failing: &'a str,
}

/// Whether one output line is Cargo's compile stop line.
///
/// What:
///  Matches a line starting at the first column with `error: could not compile`.
/// Why:
///  Its presence means no test ran against the planted source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.startsWith('error: could not compile')
/// ```
fn is_compile_stop(line: &str) -> bool {
    return line.starts_with("error: could not compile");
}

/// Whether one output line is a compiler error diagnostic.
///
/// What:
///  Accepts first-column `error[E` or `error: ` lines except Cargo's `error: command ` repetition.
/// Why:
///  The build failure detail must name compiler errors,
///  not the command Cargo ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.startsWith('error[E') || (line.startsWith('error: ') && !line.startsWith('error: command '))
/// ```
fn is_compiler_error(line: &str) -> bool {
    if line.starts_with("error[E") {
        return true;
    }
    if line.starts_with("error: ") && !line.starts_with("error: command ") {
        return true;
    }
    return false;
}

/// Whether nextest reported the named test as failed or stopped for running too long.
///
/// What:
///  Checks a padded `FAIL ` or `TIMEOUT ` line holding a bracketed duration and ending with the exact test name.
/// Why:
///  Another test's failure or a longer name sharing the ending must not count as noticed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reported = line.trimStart();
/// return (reported.startsWith('FAIL ') || reported.startsWith('TIMEOUT '))
///   && line.includes('[') && line.trimEnd().endsWith(` ${failing}`);
/// ```
fn reports_failure(
    line: &str,
    failing: &str,
) -> bool {
    let reported: &str = line.trim_start();
    let starts_result: bool = reported.starts_with("FAIL ") || reported.starts_with("TIMEOUT ");
    if !starts_result {
        return false;
    }
    if !line.contains('[') {
        return false;
    }
    let wanted_ending: String = format!(" {failing}");
    return line.trim_end().ends_with(wanted_ending.as_str());
}

/// Decide what a planted removal's suite run showed.
///
/// What:
///  Returns a build failure first,
///  then noticed only when the status is a failure and a nextest line reports the named test.
/// Why:
///  The campaign must stop on a missed guard and must not mistake a stale image for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// judgePlantedRun({ output, status, failing }): PlantedRunVerdict
/// ```
pub fn judge_planted_run(input: &PlantedRunInput<'_>) -> PlantedRunVerdict {
    let lines: Vec<&str> = input.output.split('\n').collect();
    let compiled_failed: bool = lines.iter().any(|line| return is_compile_stop(line));
    if compiled_failed {
        let mut errors: Vec<&str> = Vec::new();
        for line in lines.iter() {
            if is_compiler_error(line) {
                errors.push(*line);
                if errors.len() >= MAX_DETAIL_LINES {
                    break;
                }
            }
        }
        return PlantedRunVerdict::BuildFailed {
            detail: errors.join("\n"),
        };
    }
    let status_failed: bool = match input.status {
        Some(status) => status != 0,
        None => false,
    };
    if status_failed
        && lines
            .iter()
            .any(|line| return reports_failure(line, input.failing))
    {
        return PlantedRunVerdict::Noticed;
    }
    return PlantedRunVerdict::NotNoticed;
}
