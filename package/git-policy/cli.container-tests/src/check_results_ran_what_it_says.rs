//! What:
//!  The line a check that passed prints to say what it ran,
//!  and the refusal when its own output cannot say.
//! Why:
//!  A green test run counts only when its output holds the expected suite and test names.
//!  A suite that is never awaited exits zero having run nothing,
//!  so a passing check's output is held against the package's unit test files
//!  or against the nextest summary lines a Rust package prints.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await ranWhatItSaysOf({ task, output, worktree });
//! ```

/// Import the named expectation parser and its record types.
///
/// What:
///     `ExpectedRanNames` and `missing_expected_names_of` check complete named suite lines.
///     Their sibling the count alone cannot prove an expected suite or test name ran.
/// Why:
///     the extension verifies success requires every expected named suite and test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { missingExpectedNamesOf } from './native-check-ran-what-it-says-named-expectations.ts';
/// ```
use crate::check_results_named_expectations::{
    ExpectedRanNames,
    missing_expected_names_of,
};
/// Import the task expectation reader and its discovered file list.
///
/// What:
///     `RanExpectation`,
///     `expectation_of_task`,
///     `unit_test_files_of`,
///     `package_holds_rust_manifest`,
///     `NextestRunSummary` and `nextest_summaries_of` choose the sentences and count files or nextest summaries.
///     Their sibling duplicate path and output parsing logic would drift from the captured cases.
/// Why:
///     one passing test task is judged from its task name and the package's files or nextest output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectationOfTask, unitTestFilesOf } from './native-check-ran-what-it-says-the-ran-expectations.ts';
/// ```
use crate::check_results_ran_expectations::{
    NextestRunSummary,
    RanExpectation,
    expectation_of_task,
    nextest_summaries_of,
    package_holds_rust_manifest,
};
/// Import the shared refusal type.
///
/// What:
///     `NativeGateError` is the sentence a caller receives when a folder cannot be examined.
/// Why:
///     the TypeScript expectation throws its gate error for a path that is there and unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the sentence count helper shared by scope messages.
///
/// What:
///     `counted_text` formats a count with singular or plural words.
///     Its sibling a fresh format would let these sentences drift from the bound lines.
/// Why:
///     the TypeScript refusal and success lines use the same helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { countedText } from './native-check-scope-bound-lines.ts';
/// ```
use crate::scope_accounting_bound_lines::counted_text;

/// Re-export the unit test file pattern and discovery helpers the TypeScript module exports.
///
/// What:
///     publishes `UNIT_TEST_FILE_PATTERN`,
///     `unit_test_files_of` and `suite_pass_count_of`.
///     Its sibling repeating the definitions would let the fixture and the caller use different code.
/// Why:
///     the TypeScript module re-exports these three names beside its main function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { suitePassCountOf, unitTestFilePattern, unitTestFilesOf } from './native-check-ran-what-it-says-the-ran-expectations.ts';
/// ```
pub use crate::check_results_ran_expectations::{
    UNIT_TEST_FILE_PATTERN,
    suite_pass_count_of,
    unit_test_files_of,
};

/// What a passing check's output says it ran and whether the run counts as passed.
///
/// What:
///     `RanLines` owns the printed lines and the refused flag.
///     Its sibling a tuple would hide which side is the verdict.
/// Why:
///     `native:ts-checks` prints these lines under the check's status and turns a refusal into a failed check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RanLines = { lines: string[]; refused: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RanLines {
    /// The lines the check prints under its status.
    pub lines: Vec<String>,
    /// Whether the output cannot say what the check ran.
    pub refused: bool,
}

/// Build a refused answer from its lines.
///
/// What:
///     wraps the lines in `RanLines` with `refused` true.
///     Its sibling an early return at each refusal would repeat the flag.
/// Why:
///     every refusal branch returns the same typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalOf({ lines }): RanLines { return { lines, refused: true }; }
/// ```
fn refusal_of(lines: Vec<String>) -> RanLines {
    // What: construct the refused record with its owned line list.
    // Why:  the caller refuses the check whatever its exit status was.
    return RanLines {
        lines,
        refused: true,
    };
}

/// The lines a passing type check prints about the count it cannot report.
///
/// What:
///     returns the sentences naming the task,
///     the `Checking` and `Finished` lines a passing `cargo check` prints,
///     and the absence of a flag that reports a file count.
/// Why:
///     a passing `cargo check` reports no count of the files it checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function typeCheckCountLines({ task }): string[] {
///   return [
///     `${task}: cargo check reports no count of the files it checked`,
///     `${task}: a passing cargo check prints a Checking line for each crate it checks and a Finished line naming the profile and its duration`,
///     `${task}: cargo check --help lists no flag that reports a count of the files it checked, and lint.types passes only --all-targets --locked --offline`,
///   ];
/// }
/// ```
fn type_check_count_lines(task: &str) -> Vec<String> {
    // What: `vec!` builds the owned sentences in the order they print.
    // Why:  the statement names what `cargo check` prints and what it cannot count.
    return vec![
        format!("{task}: cargo check reports no count of the files it checked"),
        format!(
            "{task}: a passing cargo check prints a Checking line for each crate it checks and a Finished line naming the profile and its duration"
        ),
        format!(
            "{task}: cargo check --help lists no flag that reports a count of the files it checked, and lint.types passes only --all-targets --locked --offline"
        ),
    ];
}

/// The lines a passing Rust package unit test run prints and the refusal when its output proves no test ran.
///
/// What:
///     counts the nextest summary lines this output holds and the tests they report,
///     refusing output with no summary line,
///     a summary that reports no test run,
///     or a summary whose passed count is below the tests it ran.
/// Why:
///     each nextest run prints one summary line,
///     so a passing check's output proves what ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextestUnitTestLines({ task, output }): RanLines {
///   const summaries = nextestSummariesOf({ output });
///   if (summaries.length === 0) return refusalOf({ lines: [...] });
///   let passed = 0;
///   for (const summary of summaries) { ... check non-zero and all passed ...; passed += summary.passed; }
///   return { lines: [`${task}: ${runs} reported ${tests} passed`], refused: false };
/// }
/// ```
fn nextest_unit_test_lines(
    task: &str,
    output: &str,
) -> RanLines {
    // What: `nextest_summaries_of` lists every complete nextest summary line's counts.
    // Why:  a passing Rust test.unit check must prove its runs ran tests.
    let summaries: Vec<NextestRunSummary> = nextest_summaries_of(output);
    if summaries.is_empty() {
        // What: `refusal_of(vec![...])` returns the no-summary refusal.
        // Why:  a log with no nextest summary line proves no test ran.
        return refusal_of(vec![
            format!(
                "{task}: exit 0, but its output holds no nextest summary line, so this check ran no test"
            ),
            format!("{task}: this run does not count as passed"),
        ]);
    }
    // What: `0usize` starts the total of passed tests across the summaries.
    // Why:  the success line names how many tests the runs reported passing.
    let mut passed_total: usize = 0;
    for summary in &summaries {
        if summary.tests_run == 0 || summary.passed == 0 {
            // What: `refusal_of(vec![...])` returns the no-test-run refusal.
            // Why:  a summary that reports no test proves nothing ran.
            return refusal_of(vec![
                format!(
                    "{task}: exit 0, but a nextest summary reports no test run, so this check ran no test"
                ),
                format!("{task}: this run does not count as passed"),
            ]);
        }
        if summary.passed < summary.tests_run {
            // What: `refusal_of(vec![...])` returns the not-all-passed refusal.
            // Why:  a summary with fewer passed tests than tests run is not a completely green run.
            return refusal_of(vec![
                format!(
                    "{task}: exit 0, but a nextest summary reports {} passed of {} tests run, so this run does not count as passed",
                    summary.passed,
                    summary.tests_run
                ),
                format!(
                    "{task}: a passing check's nextest summaries report every test they ran as passed"
                ),
            ]);
        }
        // What: `passed_total += summary.passed` adds this summary's passing tests.
        // Why:  the success line names the whole run's passing tests.
        passed_total += summary.passed;
    }
    // What: `counted_text` formats the number of nextest runs with singular or plural words.
    // Why:  the success line names each nextest run the check started.
    let runs_word: String = counted_text(summaries.len() as i64, "nextest run", "nextest runs");
    // What: `counted_text` formats the passing test count with singular or plural words.
    // Why:  the success line names what the runs proved.
    let tests_word: String = counted_text(passed_total as i64, "test", "tests");
    // What: return the one success line marked not refused.
    // Why:  every summary proves a run and its passing tests.
    return RanLines {
        lines: vec![format!("{task}: {runs_word} reported {tests_word} passed")],
        refused: false,
    };
}

/// The lines a passing package unit test run prints and the refusal when it reports too few suites.
///
/// What:
///     counts the package's unit test files and the output's suite pass lines,
///     refusing no files,
///     no suites,
///     or fewer suites than files,
///     and naming both counts in the success line.
/// Why:
///     a passing check must show how many suites it ran against the files the package holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function packageUnitTestLines({ task, output, packageDirectory }): Promise<RanLines> { ... }
/// ```
fn package_unit_test_lines(
    task: &str,
    output: &str,
    package_directory: &str,
) -> Result<RanLines, NativeGateError> {
    // What: `package_holds_rust_manifest` says whether this package is a Rust package.
    // Why:  a Rust package's unit tests print nextest summary lines instead of suite lines.
    if package_holds_rust_manifest(package_directory)? {
        // What: return the nextest summary answer for this Rust package.
        // Why:  its task starts nextest rather than the TypeScript harness.
        return Ok(nextest_unit_test_lines(task, output));
    }
    // What: `unit_test_files_of` returns the files the harness would run.
    // Why:  their count is the minimum suite count the run must report.
    let files: Vec<String> = unit_test_files_of(package_directory)?;
    // What: `suite_pass_count_of` counts info suite pass lines in the output.
    // Why:  the count checks that the run actually reported suites.
    let suites: usize = suite_pass_count_of(output);
    // What: `counted_text` formats the file count with its singular or plural words.
    // Why:  the refusal and success sentences name the count as a sentence needs it.
    let expected: String = counted_text(files.len() as i64, "unit test file", "unit test files");
    if files.is_empty() {
        // What: `refusal_of(vec![...])` returns the no-unit-test-file refusal.
        // Why:  a package with nothing to run cannot pass a green check.
        return Ok(refusal_of(vec![
            format!(
                "{task}: exit 0, but the package holds no unit test file, so this check ran no test"
            ),
            format!("{task}: this run does not count as passed"),
        ]));
    }
    // What: `format!` states the least a real run reports and what a refusal says next.
    // Why:  both refusal branches name the count the package holds.
    let expectation: String = format!(
        "{task}: the harness prints a [PASS] line for each suite it runs, so a real run of {expected} reports at least {}, and this run does not count as passed",
        files.len()
    );
    if suites == 0 {
        // What: `refusal_of(vec![...])` returns the no-suite-line refusal.
        // Why:  exit zero with no suite line means the run reported nothing.
        return Ok(refusal_of(vec![
            format!(
                "{task}: exit 0, but its output holds no [PASS] suite line, where the package holds {expected}"
            ),
            expectation,
        ]));
    }
    if suites < files.len() {
        // What: `counted_text` formats how many suites the output reported.
        // Why:  the refusal names the number it saw beside the number it expected.
        let reported: String = counted_text(suites as i64, "suite reported", "suites reported");
        // What: `refusal_of(vec![...])` returns the too-few-suites refusal.
        // Why:  fewer suites than files is not a whole passing run.
        return Ok(refusal_of(vec![
            format!("{task}: exit 0, but {reported} [PASS], where the package holds {expected}"),
            expectation,
        ]));
    }
    // What: `counted_text` formats the suite count in plural or singular words.
    // Why:  the success line names the files and the suites that reported a pass.
    let suite_words: String = counted_text(suites as i64, "suite", "suites");
    // What: return the one success line marked not refused.
    // Why:  the check passed and its output says what it ran.
    return Ok(RanLines {
        lines: vec![format!(
            "{task}: {expected}, and {suite_words} reported [PASS]"
        )],
        refused: false,
    });
}

/// The lines a passing `test.unit` task that names no package prints.
///
/// What:
///     counts suite pass lines and refuses zero suites,
///     otherwise reports the count and that no file count is derived.
/// Why:
///     a repository task names no package whose unit test files could be counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitTestsOfNoPackageLines({ task, output }): RanLines { ... }
/// ```
fn unit_tests_of_no_package_lines(
    task: &str,
    output: &str,
) -> RanLines {
    // What: `suite_pass_count_of` counts info suite pass lines in the output.
    // Why:  a repository unit run can still prove it reported suites.
    let suites: usize = suite_pass_count_of(output);
    if suites == 0 {
        // What: `refusal_of(vec![...])` returns the no-suite refusal for a repository task.
        // Why:  a run that reported nothing does not count as passed.
        return refusal_of(vec![
            format!(
                "{task}: exit 0, but its output holds no [PASS] suite line, so it checked nothing"
            ),
            format!("{task}: this run does not count as passed"),
        ]);
    }
    // What: `counted_text` formats the suite count as a sentence needs it.
    // Why:  the success line names how many suites reported passing.
    let reported: String = counted_text(suites as i64, "suite reported", "suites reported");
    // What: return the success line marked not refused.
    // Why:  the repository task's status and suite count are all its output can say.
    return RanLines {
        lines: vec![format!(
            "{task}: {reported} [PASS], and no count of unit test files is derived for a task that names no package"
        )],
        refused: false,
    };
}

/// The lines a check that passed prints to say what it ran,
/// and the refusal when its own output cannot say.
///
/// What:
///     reads the task's expectation and returns no lines for an unstated task,
///     the cargo check statement for a type check,
///     a package refusal,
///     nextest summary answer or suite count for unit test tasks,
///     and the package-not-found refusal.
/// Why:
///     a passing check's output must prove what it ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ranWhatItSaysOf({ task, output, worktree });
/// ```
pub fn ran_what_it_says_of(
    task: &str,
    output: &str,
    worktree: &str,
) -> Result<RanLines, NativeGateError> {
    // What: `expectation_of_task` reads the task's path and name and looks up its package folder.
    // Why:  the expectation selects which lines the check earns.
    let expectation: RanExpectation = expectation_of_task(task, worktree)?;
    // What: `match` handles each expectation variant in its own branch.
    // Why:  each kind of check answers a different sentence or refusal.
    return match expectation {
        RanExpectation::Unstated => {
            // What: return empty lines marked not refused.
            // Why:  a task other than a unit run or type check prints its status alone.
            Ok(RanLines {
                lines: Vec::new(),
                refused: false,
            })
        }
        RanExpectation::TypeCheck => {
            // What: return the type checker's statement marked not refused.
            // Why:  a passing type check earns these three lines.
            Ok(RanLines {
                lines: type_check_count_lines(task),
                refused: false,
            })
        }
        RanExpectation::UnitTestsOfNoPackage => {
            // What: return the repository task's suite count or refusal.
            // Why:  no package directory is read for this task.
            Ok(unit_tests_of_no_package_lines(task, output))
        }
        RanExpectation::PackageNotFound {
            path,
        } => {
            // What: return the refusal naming the worktree and absent path.
            // Why:  no folder at or above the run's folder held the task's package path.
            Ok(refusal_of(vec![
                format!(
                    "{task}: exit 0, but no folder at or above {worktree} holds the path {path} the task names"
                ),
                format!("{task}: this run does not count as passed"),
            ]))
        }
        RanExpectation::PackageUnitTests {
            package_directory,
        } => {
            // What: `?` returns a folder lookup refusal to the caller.
            // Why:  an unreadable package folder stops the count.
            return package_unit_test_lines(task, output, package_directory.as_str());
        }
    };
}

/// The lines a check prints when its output lacks an expected suite or test name.
///
/// What:
///     calls `ran_what_it_says_of`,
///     then checks every expected name against the complete passing suite lines,
///     and refuses with the missing names when any lacks an occurrence.
///     Its sibling the plain function keeps the TypeScript count behavior alone.
/// Why:
///     success requires every expected named suite and test,
///     not only a count of suite lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ranWhatItSaysOfWithExpected({ task, output, worktree, expected });
/// ```
pub fn ran_what_it_says_of_with_expected(
    task: &str,
    output: &str,
    worktree: &str,
    expected: &ExpectedRanNames,
) -> Result<RanLines, NativeGateError> {
    // What: `ran_what_it_says_of` returns the plain count and status answer.
    // Why:  a run already refused by count stays refused with its own lines.
    let ran: RanLines = ran_what_it_says_of(task, output, worktree)?;
    if ran.refused {
        // What: return the existing refusal unchanged.
        // Why:  its lines already name the missing suites or files.
        return Ok(ran);
    }
    // What: `missing_expected_names_of` lists expected names no complete pass supplied.
    // Why:  success requires every expected named suite and test.
    let missing: Vec<String> = missing_expected_names_of(output, expected);
    if missing.is_empty() {
        // What: return the plain passing answer.
        // Why:  every expected name reported and the count check passed.
        return Ok(ran);
    }
    // What: return the named-expectation refusal marked refused.
    // Why:  the check does not count as passed without every expected name.
    return Ok(refusal_of(vec![
        format!(
            "{task}: exit 0, but its output lacks the expected suite or test names: {}",
            missing.join(", ")
        ),
        format!("{task}: this run does not count as passed"),
    ]));
}
