//! What:
//!  The failure lines,
//!  result lines and pass verdict one check earns in the verification-checks command.
//! Why:
//!  A failing check prints why it failed and any bound of its own scope,
//!  while a passing check prints what it actually ran.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { failureLinesOf, resultLinesOf } from './native-ts-checks.ts';
//! ```

/// Import the scope outcome record.
///
/// What:
///     `ScopeOutcome` supplies the check's status,
///     streams,
///     accounting and leftovers.
/// Why:
///     the result lines read all four from one outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScopeOutcome } from './native-capped-scope-command.ts';
/// ```
use crate::bounded_check_command_scope_run::ScopeOutcome;
/// Import the bound-line builder.
///
/// What:
///     `bound_lines_of` returns the refused-fork,
///     memory-kill and CPU-throttle sentences for one scope reading.
/// Why:
///     a bound and not a test is named beside the check's failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { boundLinesOf } from './native-check-scope-bound-lines.ts';
/// ```
use crate::scope_accounting_bound_lines::bound_lines_of;
/// Import the leftover-process sentence builder.
///
/// What:
///     `LeftoverProcessesLine` and `leftover_processes_line` name the processes a check left.
/// Why:
///     a leftover process is reported beside the check's own verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { leftoverProcessesLine } from './native-check-scope-leftover-processes.ts';
/// ```
use crate::scope_accounting_leftover_processes::{
    LeftoverProcessesLine,
    leftover_processes_line,
};
/// Import the "ran what it says" line builder.
///
/// What:
///     `ran_what_it_says_of` checks a passing check's output against its task name and package files.
/// Why:
///     a check that exited zero without reporting suites does not count as passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ranWhatItSaysOf } from './native-check-ran-what-it-says.ts';
/// ```
use crate::check_results_ran_what_it_says::ran_what_it_says_of;
/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is returned when a package folder cannot be examined.
/// Why:
///     the decision of what a passing check ran can refuse through the shared type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;

/// How many failure lines a failing check keeps.
///
/// What:
///     `FAILURE_LINE_LIMIT` is twelve.
/// Why:
///     this is the bound the recorded TypeScript command used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failureLineLimit = 12;
/// ```
const FAILURE_LINE_LIMIT: usize = 12;

/// How many of a failing check's last lines are kept.
///
/// What:
///     `TAIL_LINE_LIMIT` is twelve.
/// Why:
///     the tail names what the check was doing when it stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tailLineLimit = 12;
/// ```
const TAIL_LINE_LIMIT: usize = 12;

/// The lines that mark a failure in a check's output.
///
/// What:
///     `FAILURE_LINE_MARKERS` lists the TypeScript compiler,
///     test harness and test-runner failure markers.
/// Why:
///     a failing check's own account is quoted through these markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failureLineMarkers = ['FAIL', 'error TS', '✖', 'not ok'];
/// ```
const FAILURE_LINE_MARKERS: [&str; 4] = ["FAIL", "error TS", "✖", "not ok"];

/// One check this command runs and what came of it.
///
/// What:
///     `CheckRun` owns the task word,
///     the scope name and the scope outcome;
///     its sibling a tuple would hide which string is the task.
/// Why:
///     the result lines and answer file need all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckRun = { task: string; scope: string; outcome: ScopeOutcome };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckRun {
    /// The task as the command line named it.
    pub task: String,
    /// The scope the check ran in.
    pub scope: String,
    /// How the check ended and what its scope counted.
    pub outcome: ScopeOutcome,
}

/// One check's result:
/// its printed lines and whether the run counts it as passed.
///
/// What:
///     `CheckResult` owns the lines in order and the pass verdict;
///     its sibling the status alone would count a silent green suite as passed.
/// Why:
///     the command prints these lines and writes them into the check's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckResult = { lines: readonly string[]; passed: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckResult {
    /// The lines the check prints,
    /// in order.
    pub lines: Vec<String>,
    /// Whether the run counts the check as passed.
    pub passed: bool,
}

/// The lines of a check's output that say why it did not pass.
///
/// What:
///     selects lines containing a failure marker up to the limit,
///     then appends the last twelve lines of the whole output.
/// Why:
///     a person sees both the named failures and what the check was doing at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function failureLinesOf({ output }): readonly string[]
/// ```
pub fn failure_lines_of(output: &str) -> Vec<String> {
    // What: `split('\n').collect::<Vec<_>>()` splits output into every line including empty ends.
    // Why:  JavaScript's `split('\n')` keeps the same empty end lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = output.split('\n');
    // ```
    let lines: Vec<&str> = output.split('\n').collect();
    // What: `selected` gathers the failure lines up to the limit.
    // Why:  a long check may print many failures and only the first twelve are kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failures = lines.filter((line) => failureLineMarkers.some((marker) => line.includes(marker))).slice(0, failureLineLimit);
    // ```
    let mut selected: Vec<String> = Vec::new();
    // What: `for` scans lines in order until the failure limit is reached.
    // Why:  the first twelve failure lines are what the TypeScript keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of lines) { if (marker && selected.length < limit) selected.push(line); }
    // ```
    for line in &lines {
        // What: `if selected.len() >= ...` stops taking more failures.
        // Why:  the list keeps at most the limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (selected.length >= failureLineLimit) break;
        // ```
        if selected.len() >= FAILURE_LINE_LIMIT {
            break;
        }
        // What: `carries_marker` records whether any marker occurs in this line.
        // Why:  only failure lines are selected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (failureLineMarkers.some((marker) => line.includes(marker))) selected.push(line);
        // ```
        let carries_marker: bool = FAILURE_LINE_MARKERS
            .iter()
            .any(|marker| return line.contains(*marker));
        if carries_marker {
            // What: `.push((*line).to_string())` owns one selected failure line.
            // Why:  the returned list outlives the input text borrow.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // selected.push(line);
            // ```
            selected.push((*line).to_string());
        }
    }
    // What: `tail_start` is where the last twelve lines begin.
    // Why:  a short output starts its tail at zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tail = lines.slice(-tailLineLimit);
    // ```
    let tail_start: usize = lines.len().saturating_sub(TAIL_LINE_LIMIT);
    // What: `for` appends the tail lines after the failure lines.
    // Why:  the order matches the TypeScript spread of failures then tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...failures, ...tail];
    // ```
    for line in &lines[tail_start..] {
        // What: `.push((*line).to_string())` owns one tail line.
        // Why:  the result owns every line it returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // result.push(line);
        // ```
        selected.push((*line).to_string());
    }
    // What: `return selected` hands the failure lines and tail back.
    // Why:  the result lines print them for a failing check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return selected;
    // ```
    return selected;
}

/// The lines one check's result prints,
/// and whether the run counts it as passed.
///
/// What:
///     builds the status line,
///     the failure lines and bound lines for a failed or timed-out check,
///     or the ran-what-it-says lines for a passing check.
/// Why:
///     a bound and a leftover process are printed beside the verdict,
///     never instead of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function resultLinesOf({ check, worktree }): Promise<CheckResult>
/// ```
pub fn result_lines_of(
    check: &CheckRun,
    worktree: &str,
) -> Result<CheckResult, NativeGateError> {
    // What: `passed` is true only for a zero exit that did not time out.
    // Why:  the bound lines and score read this as the check's own verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passed = !check.outcome.timedOut && check.outcome.status === 0;
    // ```
    let passed: bool = !check.outcome.timed_out && check.outcome.status == 0;
    // What: `bound_lines` lists the bound sentences for this scope reading.
    // Why:  a refused fork or memory kill explains a failure beside its own lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boundLines = boundLinesOf({ task: check.task, accounting: check.outcome.accounting, passed });
    // ```
    let bound_lines: Vec<String> = bound_lines_of(
        check.task.as_str(),
        &check.outcome.accounting,
        passed,
    );
    // What: `leftover_lines` holds the leftover sentence only when a process was left.
    // Why:  the check's own status stays what it was while the runner reports what it ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftover = leftoverProcessesLine({ task: check.task, processes: check.outcome.leftoverProcesses });
    // const leftoverLines = leftover === NO_LEFTOVER_PROCESS ? [] : [leftover];
    // ```
    let leftover_lines: Vec<String> = match leftover_processes_line(
        check.task.as_str(),
        check.outcome.leftover_processes.as_slice(),
    ) {
        LeftoverProcessesLine::NoLeftover => Vec::new(),
        LeftoverProcessesLine::Line(line) => vec![line],
    };
    // What: `combined` joins stdout then stderr with one newline.
    // Why:  the TypeScript passes `${stdout}\n${stderr}` to failure and ran checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = `${check.outcome.stdout}\n${check.outcome.stderr}`;
    // ```
    let combined: String = format!(
        "{}\n{}",
        check.outcome.stdout,
        check.outcome.stderr
    );
    // What: `if check.outcome.timed_out` returns the deadline result lines.
    // Why:  a stopped check reports its deadline and why it did not pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (check.outcome.timedOut) return { lines: [...], passed: false };
    // ```
    if check.outcome.timed_out {
        // What: `lines` starts with the deadline sentence.
        // Why:  a person reads the scope name and that the deadline stopped it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = [`${check.task}: stopped at its deadline, so the scope ${check.scope} was ended`];
        // ```
        let mut lines: Vec<String> = vec![format!(
            "{}: stopped at its deadline, so the scope {} was ended",
            check.task, check.scope
        )];
        // What: `.extend(...)` appends the failure lines of the stopped output.
        // Why:  any failure it printed before its deadline stays visible.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(...failureLinesOf({ output }));
        // ```
        lines.extend(failure_lines_of(combined.as_str()));
        // What: `.extend(...)` appends the bound lines.
        // Why:  a bound that failed the check is named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(...boundLines);
        // ```
        lines.extend(bound_lines);
        // What: `.extend(...)` appends any leftover sentence.
        // Why:  a leftover process is reported beside the stop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(...leftoverLines);
        // ```
        lines.extend(leftover_lines);
        // What: `return Ok(CheckResult { lines, passed: false })` refuses the check.
        // Why:  a deadline stop never counts as passed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { lines, passed: false };
        // ```
        return Ok(CheckResult {
            lines,
            passed: false,
        });
    }
    // What: `if !passed` returns the nonzero-exit result lines.
    // Why:  a failed check prints its status and why it failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!passed) return { lines: [...], passed: false };
    // ```
    if !passed {
        // What: `lines` starts with the exit-status sentence.
        // Why:  a person reads the status the check exited with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = [`${check.task}: exit ${check.outcome.status}`];
        // ```
        let mut lines: Vec<String> = vec![format!(
            "{}: exit {}",
            check.task, check.outcome.status
        )];
        // What: `.extend(...)` appends the failure lines.
        // Why:  the failing check's own account is printed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(...failureLinesOf({ output }));
        // ```
        lines.extend(failure_lines_of(combined.as_str()));
        // What: `.extend(...)` appends the bound lines.
        // Why:  a bound that failed the check is named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(...boundLines);
        // ```
        lines.extend(bound_lines);
        // What: `.extend(...)` appends any leftover sentence.
        // Why:  a leftover process is reported beside the verdict.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(...leftoverLines);
        // ```
        lines.extend(leftover_lines);
        // What: `return Ok(CheckResult { lines, passed: false })` refuses the check.
        // Why:  a nonzero exit never counts as passed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { lines, passed: false };
        // ```
        return Ok(CheckResult {
            lines,
            passed: false,
        });
    }
    // What: `ran` is what the passing check's own output says it ran.
    // Why:  exit zero alone may be a suite that never awaited anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ran = await ranWhatItSaysOf({ task: check.task, output, worktree });
    // ```
    let ran = ran_what_it_says_of(
        check.task.as_str(),
        combined.as_str(),
        worktree,
    )?;
    // What: `lines` starts with the exit-zero status sentence.
    // Why:  every passing check prints its status first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = [`${check.task}: exit 0`];
    // ```
    let mut lines: Vec<String> = vec![format!("{}: exit 0", check.task)];
    // What: `.extend(ran.lines)` appends what the check says it ran.
    // Why:  a passing check earns its count or type-check statement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(...ran.lines);
    // ```
    lines.extend(ran.lines);
    // What: `.extend(...)` appends the bound lines.
    // Why:  a memory kill or refused fork is reported even beside a passing status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(...boundLines);
    // ```
    lines.extend(bound_lines);
    // What: `.extend(...)` appends any leftover sentence.
    // Why:  a process the check left is reported beside its verdict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(...leftoverLines);
    // ```
    lines.extend(leftover_lines);
    // What: `return Ok(CheckResult { lines, passed: !ran.refused })` answers the final verdict.
    // Why:  a passing check whose output cannot prove what it ran does not count as passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { lines, passed: !ran.refused };
    // ```
    return Ok(CheckResult {
        lines,
        passed: !ran.refused,
    });
}
