//! What:
//!  The btrfs controls a wrapper release waits for:
//!  judgement of one run,
//!  the gate around it and the printed verdict.
//! Why:
//!  A green run is judged by every required control's passing status line,
//!  and a failure outside those controls is a notice rather than a refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function judgeHostControlRun(run) { ... }
//! export async function runHostControlGate({ filters, runHostControls, print }) { ... }
//! ```

/// What:
///  Imports the typed run records and the runner error the gate catches.
///  The sibling types are the requirement constants and the runner's process
///  start;
///  neither carries one run's ending and output together.
/// Why:
///  The judge reads one `HostControlRun` and the gate handles a typed
///  `HostControlRunError`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HostControlRun } from './native-release-host-control-run.ts';
/// ```
use crate::smoke_execution_host_control_records::{
    HostControlEnding,
    HostControlName,
    HostControlRun,
    HostControlRunError,
};
/// What:
///  Imports the requirement readers and constants.
///  `required_host_controls` is a function rather than a constant because its
///  entries own `String` fields;
///  the sibling table of borrowed pairs is private to that module.
/// Why:
///  The gate compares observed lines against the same required table and prints
///  its task and deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostControlLimitSeconds, hostControlTask, namesIn, ... } from './native-release-host-control-requirements.ts';
/// ```
use crate::smoke_execution_host_control_requirements::{
    FAILING_TAG,
    HOST_CONTROL_LIMIT_SECONDS,
    HOST_CONTROL_TASK,
    MEASURED_FULL_RUN_DATE,
    MEASURED_FULL_RUN_SECONDS,
    PASSING_TAG,
    last_lines,
    names_in,
    needs_another_filesystem,
    not_run_lines,
    required_host_controls,
};
/// What:
///  Imports `BTreeSet` to count distinct passing tests.
///  Its sibling `HashSet` also counts unique keys,
///  but `BTreeSet` needs no hasher state and keeps one deterministic
///  collection type across this module.
/// Why:
///  Nextest prints a passing line twice in a summary,
///  so the count must deduplicate binary and test pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Set(passed.map(test => `${test.suite} ${test.test}`)).size
/// ```
use std::collections::BTreeSet;

/// What:
///  `refusal_exit_code` is the status a refused gate returns.
///  `i32` matches Rust's process status width and the TypeScript number;
///  the sibling `u8` would restrict callers to one byte.
/// Why:
///  The command returns this status and tests compare it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusalExitCode = 1;
/// ```
const REFUSAL_EXIT_CODE: i32 = 1;

/// What:
///  `REFUSAL_OPENING` is the first line of every refused gate report.
///  `&'static str` is fixed text and needs no allocation;
///  the sibling `String` would own a copy for one constant.
/// Why:
///  A release log names the refused release and that nothing was dispatched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusalOpening = 'REFUSED the wrapper release: ...';
/// ```
const REFUSAL_OPENING: &str =
    "REFUSED the wrapper release: the btrfs controls on this host did not pass, so nothing was dispatched.";

/// What:
///  `REFUSAL_REMEDIES` holds the two next-step sentences printed after every
///  refusal.
///  `&'static str` slices avoid allocating on each report;
///  the sibling `Vec<String>` would own constant text.
/// Why:
///  A person sees the host requirement and the dry-run alternative in the
///  refusal itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusalRemedies: readonly string[] = [ ... ];
/// ```
const REFUSAL_REMEDIES: [&str; 2] = [
    "If this host has no btrfs filesystem, use a host with a writable directory on a mounted Btrfs filesystem. Point CLI_GIT_TEST_ROOT at that directory and retry with CLI_GIT_TEST_ROOT=/mnt/the-mounted-btrfs pants --no-pantsd run //package/git-policy/cli:native.release -- <from> <to> <note>.",
    "A --dry-run of the release skips these controls and starts the workflow's dry run instead, which proves nothing about them.",
];

/// What:
///  `OUTSIDE_FAILURES_NOTE` explains why failures outside the required controls
///  do not hold the release.
///  `&'static str` is the fixed owner sentence printed once above notices;
///  the sibling `String` would allocate for one constant.
/// Why:
///  A green run with a flaky test names the policy beside the notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outsideFailuresNote = 'These tests failed outside the btrfs controls ...';
/// ```
const OUTSIDE_FAILURES_NOTE: &str =
    "These tests failed outside the btrfs controls this gate requires, so they do not hold the release: the container release gate judges the whole suite, and the owner set on 2026-11-10 \"Standing rule. Alphas don't even have to resolve all flakes.\"";

/// What:
///  `HostControlVerdict` is what the gate decided about one run:
///  green with the distinct test count and notices,
///  or refused with every reason line.
///  An enum keeps the two shapes exclusive;
///  the sibling struct with optional fields would allow a green verdict with
///  refusal lines.
/// Why:
///  The report prints notices before the pass,
///  and prints every refusal line on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostControlVerdict =
///   | { kind: 'green'; testsRun: number; notices: readonly string[] }
///   | { kind: 'refused'; lines: readonly string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HostControlVerdict {
    /// Every required control passed.
    Green {
        /// Number of distinct passing tests the run named.
        tests_run: usize,
        /// Notices printed before the pass line.
        notices: Vec<String>,
    },
    /// The run is not evidence for the release.
    Refused {
        /// Every refusal line in report order.
        lines: Vec<String>,
    },
}

/// What:
///  `is_required_control` tells whether one observed test is in the required
///  table.
///  `&HostControlName` borrows the observed pair because the table comparison
///  only reads it.
/// Why:
///  A required failure refuses while another failure is only a notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRequiredControl(test) {
///   return requiredHostControls.some(required => required.suite === test.suite && required.test === test.test);
/// }
/// ```
fn is_required_control(test: &HostControlName) -> bool {
    // `required_host_controls` rebuilds the owned table for one comparison.
    let required: Vec<HostControlName> = required_host_controls();
    // `any` checks whether one required pair matches the observed pair.
    return required
        .iter()
        .any(|entry| return entry.suite == test.suite && entry.test == test.test);
}

/// What:
///  `distinct_failures` returns each failing test the run named once,
///  keeping the first occurrence order.
///  `Vec` owns the copied pairs because the same list is filtered into notices
///  and failures;
///  the sibling borrowed list would tie callers to one output borrow.
/// Why:
///  Nextest prints a failing line again in its summary,
///  so counts and notices must not repeat it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function distinctFailures(run) {
///   const byKey = new Map(namesIn({ output: run.output, tag: failingTag }).map(t => [`${t.suite} ${t.test}`, t]));
///   return [...byKey.values()];
/// }
/// ```
fn distinct_failures(run: &HostControlRun) -> Vec<HostControlName> {
    // `names_in` reads every failing status line in output order.
    let observed: Vec<HostControlName> = names_in(run.output.as_str(), FAILING_TAG);
    // `Vec::new` collects the first occurrence of each pair.
    let mut distinct: Vec<HostControlName> = Vec::new();
    for candidate in observed {
        // `any` checks whether this pair was already kept.
        let already_seen: bool = distinct
            .iter()
            .any(|entry| return entry.suite == candidate.suite && entry.test == candidate.test);
        if already_seen {
            continue;
        }
        // `push` keeps the first occurrence and its order.
        distinct.push(candidate);
    }
    // `distinct` holds each failing pair once.
    return distinct;
}

/// What:
///  `failure_reasons` gives the reasons a failed run says nothing about the
///  controls,
///  excluding failures outside the required table.
///  `Vec<String>` owns the lines because the caller combines them into the
///  refusal;
///  the sibling borrowed slices would point into temporary formatted text.
/// Why:
///  The deadline,
///  signal ending,
///  required failure and missing failure line are different refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failureReasons(run) { ... }
/// ```
fn failure_reasons(run: &HostControlRun) -> Vec<String> {
    if run.timed_out {
        // `format!` quotes the limit and the measured run beside it.
        let line: String = format!(
            "The run was stopped after {HOST_CONTROL_LIMIT_SECONDS} seconds, the deadline this gate gives it. The full run took {MEASURED_FULL_RUN_SECONDS} seconds on {MEASURED_FULL_RUN_DATE}, which is what the deadline is sized from."
        );
        // `vec!` returns that one refusal line.
        return vec![line];
    }
    // `match` reads the ending that stopped or exited the run.
    match run.ending {
        HostControlEnding::Stopped {
            ref signal,
        } => {
            // `format!` names the signal that ended the run.
            let line: String = format!(
                "The run was ended by {signal} before it finished, so it says nothing about the controls."
            );
            // `vec!` returns the signal refusal line.
            return vec![line];
        }
        HostControlEnding::Exited {
            status,
        } => {
            if status == 0 {
                // `Vec::new` is the empty reason list for a clean exit.
                return Vec::new();
            }
            // `distinct_failures` lists each failing test once.
            let failed: Vec<HostControlName> = distinct_failures(run);
            if !failed.is_empty() {
                // `Vec::new` collects only required failures.
                let mut required_failures: Vec<String> = Vec::new();
                for test in failed {
                    if !is_required_control(&test) {
                        continue;
                    }
                    // `format!` names the required control and its binary.
                    required_failures.push(format!(
                        "This required control failed: {} {}",
                        test.suite, test.test
                    ));
                }
                // `required_failures` may be empty when only outside tests failed.
                return required_failures;
            }
            // `join` quotes the last ten non-empty lines of the run's answer.
            let tail: String = last_lines(run.output.as_str()).join(" | ");
            // `format!` names the status and the tail.
            let line: String = format!(
                "The run ended with status {status} and named no failing test. Its last lines were: {tail}"
            );
            // `vec!` returns that status refusal line.
            return vec![line];
        }
    }
}

/// What:
///  `notices_of` returns the policy note and one line per failing test outside
///  the required controls.
///  `Vec<String>` owns the notice lines for the green verdict;
///  the sibling borrowed slices would borrow temporary formatted text.
/// Why:
///  Those failures print before the pass line and never refuse the release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticesOf(run) {
///   const outside = distinctFailures(run).filter(test => !isRequiredControl(test));
///   if (outside.length === 0) return [];
///   return [outsideFailuresNote, ...outside.map(test => `This test failed: ${test.suite} ${test.test}`)];
/// }
/// ```
fn notices_of(run: &HostControlRun) -> Vec<String> {
    // `distinct_failures` lists each failing test once.
    let failed: Vec<HostControlName> = distinct_failures(run);
    // `Vec::new` collects the outside failures.
    let mut outside: Vec<HostControlName> = Vec::new();
    for test in failed {
        if is_required_control(&test) {
            continue;
        }
        // `push` keeps an outside failure for its notice.
        outside.push(test);
    }
    if outside.is_empty() {
        // `Vec::new` means no notice is printed.
        return Vec::new();
    }
    // `vec!` opens with the owner's policy sentence.
    let mut notices: Vec<String> = vec![OUTSIDE_FAILURES_NOTE.to_owned()];
    for test in outside {
        // `format!` names the failing test and its binary.
        notices.push(format!(
            "This test failed: {} {}",
            test.suite, test.test
        ));
    }
    // `notices` holds the note and one line per outside failure.
    return notices;
}

/// What:
///  `problems_of` gives every reason one run is no evidence,
///  in the order a person fixes them:
///  failures,
///  other not-run lines and missing required controls.
///  `Vec<String>` owns every reason line for the refusal;
///  the sibling borrowed slices would borrow temporary text.
/// Why:
///  One refusal names all missing evidence rather than only the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function problemsOf(run) { ... }
/// ```
fn problems_of(run: &HostControlRun) -> Vec<String> {
    // `Vec::new` collects every refusal reason in order.
    let mut problems: Vec<String> = Vec::new();
    // `extend` adds failure reasons first.
    problems.extend(failure_reasons(run));
    for line in not_run_lines(run.output.as_str()) {
        if needs_another_filesystem(line.as_str()) {
            continue;
        }
        // `format!` quotes the control's own not-run line.
        problems.push(format!("This control did not run: {line}"));
    }
    // `passed` holds every passing status line.
    let passed: Vec<HostControlName> = names_in(run.output.as_str(), PASSING_TAG);
    // `required_host_controls` rebuilds the required table for the missing check.
    let required: Vec<HostControlName> = required_host_controls();
    for entry in required {
        // `any` checks whether a passing line named this required control.
        let ran: bool = passed
            .iter()
            .any(|test| return test.suite == entry.suite && test.test == entry.test);
        if ran {
            continue;
        }
        // `format!` names the required control whose passing line was absent.
        problems.push(format!(
            "The run printed no passing status line for {} {}, so this run is not evidence that the control ran.",
            entry.suite, entry.test
        ));
    }
    // `problems` holds every reason the run is not evidence.
    return problems;
}

/// What:
///  `distinct_test_count` counts distinct passing status pairs.
///  `&[HostControlName]` borrows the passing list because counting only reads
///  it.
/// Why:
///  Nextest prints a passing line again in its summary,
///  so counting lines would overstate the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function distinctTestCount(passed) {
///   return new Set(passed.map(test => `${test.suite} ${test.test}`)).size;
/// }
/// ```
fn distinct_test_count(passed: &[HostControlName]) -> usize {
    // `BTreeSet::new` collects one key per distinct pair.
    let mut keys: BTreeSet<String> = BTreeSet::new();
    for test in passed {
        // `format!` builds the same space-separated key the TypeScript uses.
        keys.insert(format!("{} {}", test.suite, test.test));
    }
    // `len` counts the distinct passing tests.
    return keys.len();
}

/// What:
///  `judge_host_control_run` decides whether one run is the evidence a release
///  waits for.
///  `&HostControlRun` borrows the finished run because judging only reads it.
/// Why:
///  The gate and the captured cases call this one decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function judgeHostControlRun(run) {
///   const problems = problemsOf(run);
///   if (problems.length > 0) return { kind: 'refused', lines: [refusalOpening, ...problems, ...refusalRemedies] };
///   return { kind: 'green', testsRun: distinctTestCount(namesIn({ output: run.output, tag: passingTag })), notices: noticesOf(run) };
/// }
/// ```
pub fn judge_host_control_run(run: &HostControlRun) -> HostControlVerdict {
    // `problems_of` collects every reason the run is not evidence.
    let problems: Vec<String> = problems_of(run);
    if !problems.is_empty() {
        // `Vec::new` builds the refusal lines in report order.
        let mut lines: Vec<String> = vec![REFUSAL_OPENING.to_owned()];
        // `extend` adds every reason after the opening.
        lines.extend(problems);
        for remedy in REFUSAL_REMEDIES {
            // `.to_owned()` owns each constant remedy in the line list.
            lines.push(remedy.to_owned());
        }
        // `Err`-style refusal carries every line.
        return HostControlVerdict::Refused {
            lines,
        };
    }
    // `names_in` reads the passing status lines for the test count.
    let passed: Vec<HostControlName> = names_in(run.output.as_str(), PASSING_TAG);
    // `Ok`-style green verdict carries the count and notices.
    return HostControlVerdict::Green {
        tests_run: distinct_test_count(passed.as_slice()),
        notices: notices_of(run),
    };
}

/// What:
///  `waiting_line` names what the release waits for and what that run costs.
///  The returned `String` owns the interpolated task and numbers;
///  the sibling `&'static str` cannot hold formatted text.
/// Why:
///  The gate prints this line before starting the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitingLine() {
///   return `Waiting for the btrfs controls on this host: pants --no-pantsd run ${hostControlTask} (deadline ${hostControlLimitSeconds} seconds; the full run took ${measuredFullRunSeconds} seconds on ${measuredFullRunDate}).`;
/// }
/// ```
fn waiting_line() -> String {
    // `format!` joins the task, deadline and measured run into one line.
    return format!(
        "Waiting for the btrfs controls on this host: pants --no-pantsd run {HOST_CONTROL_TASK} (deadline {HOST_CONTROL_LIMIT_SECONDS} seconds; the full run took {MEASURED_FULL_RUN_SECONDS} seconds on {MEASURED_FULL_RUN_DATE})."
    );
}

/// What:
///  `report_verdict` prints what the gate decided and answers its exit status.
///  `&mut dyn FnMut(&str)` calls the caller's printer instead of owning output;
///  the sibling concrete `println!` would make tests capture process output.
/// Why:
///  The gate's printed lines are the product and its status is the verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportVerdict({ run, print }) {
///   const verdict = judgeHostControlRun(run);
///   if (verdict.kind === 'green') { for (const notice of verdict.notices) print(notice); print(`BTRFS CONTROLS PASSED ...`); return 0; }
///   for (const line of verdict.lines) print(line); return refusalExitCode;
/// }
/// ```
fn report_verdict(
    run: &HostControlRun,
    print: &mut dyn FnMut(&str),
) -> i32 {
    // `judge_host_control_run` decides green or refused.
    let verdict: HostControlVerdict = judge_host_control_run(run);
    match verdict {
        HostControlVerdict::Green {
            tests_run,
            notices,
        } => {
            for notice in notices {
                // `print` emits one notice line before the pass line.
                print(notice.as_str());
            }
            // `required_host_controls` supplies the count the pass line names.
            let required_count: usize = required_host_controls().len();
            // `format!` builds the green pass line.
            let pass_line: String = format!(
                "BTRFS CONTROLS PASSED {tests_run} tests ran here, and the {required_count} controls this gate requires each printed their passing status line."
            );
            // `print` emits the pass line last.
            print(pass_line.as_str());
            // `0` is the green exit status.
            return 0;
        }
        HostControlVerdict::Refused {
            lines,
        } => {
            for line in lines {
                // `print` emits each refusal line in order.
                print(line.as_str());
            }
            // `REFUSAL_EXIT_CODE` is the refused exit status.
            return REFUSAL_EXIT_CODE;
        }
    }
}

/// What:
///  `run_host_control_gate` says what it waits for,
///  calls the injected runner with the filters and reports the verdict.
///  `&mut dyn FnMut(&[String]) -> Result<...>` injects the runner because the
///  concrete runner starts `pants`;
///  the sibling hard-coded call would start the real task in every test.
/// Why:
///  The release calls one gate over either the full run or a narrowed filter
///  list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function runHostControlGate({ filters, runHostControls, print }) {
///   print(waitingLine());
///   try { return reportVerdict({ run: await runHostControls(filters), print }); }
///   catch (error) {
///     print(refusalOpening);
///     print(`The run could not start: ${caughtValueText(error)}`);
///     for (const remedy of refusalRemedies) print(remedy);
///     return refusalExitCode;
///   }
/// }
/// ```
pub fn run_host_control_gate(
    filters: &[String],
    run_host_controls: &mut dyn FnMut(&[String]) -> Result<HostControlRun, HostControlRunError>,
    print: &mut dyn FnMut(&str),
) -> i32 {
    // `waiting_line` names the task and its cost before the run starts.
    let opening: String = waiting_line();
    // `print` emits the waiting line.
    print(opening.as_str());
    // `match` turns a finished run or a start failure into the gate's answer.
    match run_host_controls(filters) {
        Ok(run) => {
            // `report_verdict` prints the verdict and answers its status.
            return report_verdict(&run, print);
        }
        Err(error) => {
            // `print` emits the refusal opening.
            print(REFUSAL_OPENING);
            // `format!` names the failure sentence after the opening.
            let start_line: String = format!("The run could not start: {error}");
            // `print` emits the start failure line.
            print(start_line.as_str());
            for remedy in REFUSAL_REMEDIES {
                // `print` emits each remedy in order.
                print(remedy);
            }
            // `REFUSAL_EXIT_CODE` is the refused exit status.
            return REFUSAL_EXIT_CODE;
        }
    }
}

/// What:
///  Declares the sibling tests for the captured judgement and gate cases.
/// Why:
///  Every verdict and printed gate line is held by that fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './native-release-host-controls.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "smoke_execution_host_controls_tests.rs"]
mod smoke_execution_host_controls_tests;
