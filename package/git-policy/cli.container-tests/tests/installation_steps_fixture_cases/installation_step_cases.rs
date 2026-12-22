//! What:
//!  Replays the committed install-step,
//!  timing and journal cases against the Rust port.
//! Why:
//!  The captured summary filters,
//!  timing reports,
//!  UTC timestamp spellings and step plans are the oracle from TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Replay steps.json cases through the ported functions.
//! ```

/// Import the shared fixture helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadFixture, cases, ... } from './support.ts';
/// ```
use crate::installation_fixture_support::{
    case_input,
    case_name,
    cases,
    expected_value,
    load_fixture,
    operation,
    string_field,
};
/// Import the install step and timing functions under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { install_steps, newest_timing_line, summary_lines_of, ... } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::installation_steps::{
    InstallStep,
    TimingRecord,
    install_steps,
    newest_timing_line,
    step_name_of,
    summary_lines_of,
    timing_report_line,
};
/// Import the journal timestamp formatter under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journal_since } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::installation_journal_since::journal_since;
/// Import `Value` for reading fixture fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON fixture values.
/// ```
use serde_json::Value;

/// What:
///  `string_list` reads a captured JSON array of strings into owned `Vec<String>`.
/// Why:
///  Summary markers and expected line lists are captured as string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stringList(value: Value): string[] { return value.map(String); }
/// ```
fn string_list(value: &Value) -> Vec<String> {
    // What: `array` borrows the JSON array value.
    // Why:
    //  Each element is read as a string and copied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const array = value;
    // ```
    let array: &Vec<Value> = value.as_array().expect("fixture field is a string array");
    // What: `items` owns the copied strings.
    // Why:
    //  The ported functions take owned markers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const items: string[] = [];
    // ```
    let mut items: Vec<String> = Vec::new();
    // What: `for` visits each captured string element.
    // Why:
    //  A missing or non-string element must fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const element of array) items.push(element);
    // ```
    for element in array {
        // What: Push the string's owned copy.
        // Why:  The result outlives the JSON value borrow only if owned; here borrow lives enough.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // items.push(element);
        // ```
        items.push(
            element
                .as_str()
                .expect("fixture string array element is a string")
                .to_owned(),
        );
    }
    // What: Return the owned list.
    // Why:
    //  The replay passes it to the function under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return items;
    // ```
    return items;
}

/// What:
///  `replay_step_case` runs one captured step operation and compares its result.
/// Why:
///  All step,
///  timing and journal cases share one fixture dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replayStepCase(item: Value): void { ... }
/// ```
fn replay_step_case(item: &Value) {
    // What: `input` borrows the captured operation input.
    // Why:
    //  Each operation reads its fields from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = item.input;
    // ```
    let input: &Value = case_input(item);
    // What: `which` names the captured operation.
    // Why:
    //  Dispatch selects the matching ported function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const which = item.operation;
    // ```
    let which: &str = operation(item);
    // What: `summary-lines-of` runs the captured summary filter.
    // Why:
    //  It has both accepted line filters and limit cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'summary-lines-of') { ... }
    // ```
    if which == "summary-lines-of" {
        // What: `output` borrows the captured command output.
        // Why:  The filter scans it for markers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = input.output;
        // ```
        let output: &str = string_field(input, "output");
        // What: `markers` owns the captured summary words.
        // Why:  The filter tests substring membership.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const markers = input.markers;
        // ```
        let markers: Vec<String> = string_list(input.get("markers").expect("markers list"));
        // What: `actual` owns the kept summary lines.
        // Why:  The fixture records the exact list and order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = summaryLinesOf({ output, markers });
        // ```
        let actual: Vec<String> = summary_lines_of(output, markers.as_slice());
        // What: Compare produced lines with the captured JSON array.
        // Why:  This checks the filter and forty-line cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(item.expected.value);
        // ```
        assert_eq!(
            serde_json::to_value(actual.as_slice()).expect("summary lines serialize"),
            *expected_value(item),
            "{}",
            case_name(item)
        );
        return;
    }
    // What: `newest-timing-line` reads the record's newest non-empty line and count.
    // Why:
    //  The install reports both values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'newest-timing-line') { ... }
    // ```
    if which == "newest-timing-line" {
        // What: `text` borrows the captured timing record text.
        // Why:  The reader splits and trims it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = input.text;
        // ```
        let text: &str = string_field(input, "text");
        // What: `actual` is the produced timing record.
        // Why:  The fixture records its line and count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = newestTimingLine({ text });
        // ```
        let actual: TimingRecord = newest_timing_line(text);
        // What: `expected` is the captured record decoded into the typed record.
        // Why:
        //  A typed comparison checks both fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = item.expected.value;
        // ```
        let expected: TimingRecord = serde_json::from_value(expected_value(item).clone())
            .expect("captured timing record has line and count");
        // What: Compare the produced timing record with the oracle.
        // Why:
        //  A changed count or newest line fails the test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(expected);
        // ```
        assert_eq!(actual, expected, "{}", case_name(item));
        return;
    }
    // What: `timing-report-line` prints either the empty sentence or newest line.
    // Why:
    //  Both branches are captured with zero and positive counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'timing-report-line') { ... }
    // ```
    if which == "timing-report-line" {
        // What: `timing` is the captured input timing record.
        // Why:  The report function reads its count and newest line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const timing = input.timing;
        // ```
        let timing: TimingRecord = serde_json::from_value(
            input.get("timing").expect("timing input record").clone(),
        )
        .expect("captured timing input has line and count");
        // What: `actual` owns the produced report line.
        // Why:  The fixture records the exact sentence and spacing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = timingReportLine({ timing });
        // ```
        let actual: String = timing_report_line(&timing);
        // What: Compare the produced line with the captured JSON string.
        // Why:
        //  Both the empty sentence and newest-line heading are exact.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(item.expected.value);
        // ```
        assert_eq!(
            Value::from(actual),
            *expected_value(item),
            "{}",
            case_name(item)
        );
        return;
    }
    // What: `journal-since` formats one unix millisecond moment.
    // Why:
    //  The fixture records UTC dates around the epoch and leap years.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'journal-since') { ... }
    // ```
    if which == "journal-since" {
        // What: `unix_milliseconds` reads the captured integer moment.
        // Why:  The Rust port takes an integer instead of a JavaScript Date.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unixMilliseconds = input.unixMilliseconds;
        // ```
        let unix_milliseconds: i64 = input
            .get("unixMilliseconds")
            .and_then(Value::as_i64)
            .expect("captured moment is an integer");
        // What: `actual` is the formatted UTC timestamp.
        // Why:  The fixture records the exact journalctl spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = journalSince({ moment: new Date(unixMilliseconds) });
        // ```
        let actual: String = journal_since(unix_milliseconds)
            .expect("captured moment is formattable");
        // What: Compare the timestamp with the captured string.
        // Why:
        //  A wrong date, padding or time zone fails here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(item.expected.value);
        // ```
        assert_eq!(
            Value::from(actual),
            *expected_value(item),
            "{}",
            case_name(item)
        );
        return;
    }
    // What: `step-name-of` names one captured install step.
    // Why:
    //  The fixture covers empty arguments and non-ASCII repository paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'step-name-of') { ... }
    // ```
    if which == "step-name-of" {
        // What: `step` decodes the captured step record.
        // Why:  The naming function reads its program and arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const step = input.step;
        // ```
        let step: InstallStep = serde_json::from_value(
            input.get("step").expect("step input record").clone(),
        )
        .expect("captured step record has program, args, repository and markers");
        // What: `actual` owns the produced step name.
        // Why:  The fixture records the exact joined words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = stepNameOf({ step });
        // ```
        let actual: String = step_name_of(&step);
        // What: Compare the produced name with the captured JSON string.
        // Why:
        //  This checks separators and trailing spaces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(item.expected.value);
        // ```
        assert_eq!(
            Value::from(actual),
            *expected_value(item),
            "{}",
            case_name(item)
        );
        return;
    }
    // What: `install-steps` plans the three install steps.
    // Why:
    //  The fixture records the complete step arrays and markers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'install-steps') { ... }
    // ```
    if which == "install-steps" {
        // What: `repository` and `version` borrow the captured inputs.
        // Why:  Both are inserted into the planned steps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const repository = input.repository; const version = input.version;
        // ```
        let repository: &str = string_field(input, "repository");
        let version: &str = string_field(input, "version");
        // What: `actual` is the produced three-step array.
        // Why:  The fixture records each program, argument, checkout and marker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = installSteps({ repository, version });
        // ```
        let actual: Vec<InstallStep> = install_steps(repository, version).to_vec();
        // What: `expected` decodes the captured step array.
        // Why:
        //  A typed compare checks every field in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = item.expected.value;
        // ```
        let expected: Vec<InstallStep> =
            serde_json::from_value(expected_value(item).clone())
                .expect("captured install steps have the step fields");
        // What: Compare the produced steps with the oracle.
        // Why:
        //  A changed command, order or marker fails the test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(expected);
        // ```
        assert_eq!(actual, expected, "{}", case_name(item));
        return;
    }
    // What:
    //  An unknown captured operation must fail loudly.
    // Why:
    //  Otherwise a fixture edit could silently stop being replayed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`unknown operation ${which}`);
    // ```
    panic!("compare the captured step operation {which}");
}

/// What:
///  `replay_operation` runs every captured step case with one operation name.
/// Why:
///  Named tests reuse the same replay code as the whole-corpus control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replayOperation(which: string): number { ... }
/// ```
fn replay_operation(which: &str) -> usize {
    // What: `fixture` parses the captured steps file.
    // Why:
    //  It holds all operations and their cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('steps.json');
    // ```
    let fixture: Value = load_fixture("steps.json");
    // What: `seen` counts cases replayed for this operation.
    // Why:
    //  Zero would mean the filter matched nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seen = 0;
    // ```
    let mut seen: usize = 0;
    // What: `for` visits each captured case in the file.
    // Why:
    //  Only the requested operation is replayed here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of cases(fixture)) { ... }
    // ```
    for item in cases(&fixture) {
        // What: Skip a case belonging to another operation.
        // Why:
        //  Each named test checks its own operation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (operation(item) !== which) continue;
        // ```
        if operation(item) != which {
            continue;
        }
        // What: Replay this captured case.
        // Why:
        //  It asserts the expected value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // replayStepCase(item);
        // ```
        replay_step_case(item);
        // What: Count one replayed case.
        // Why:
        //  The caller asserts the filter was not empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // seen += 1;
        // ```
        seen += 1;
    }
    // What: Return how many cases matched.
    // Why:
    //  The caller checks for a nonempty operation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seen;
    // ```
    return seen;
}

/// What:
///  `captured_step_cases_match_the_typescript_oracle` replays every captured step case.
/// Why:
///  The committed fixture must not contain an unreplayed operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const item of cases(loadFixture('steps.json'))) replayStepCase(item);
/// ```
#[test]
fn captured_step_cases_match_the_typescript_oracle() {
    // What: `fixture` parses the captured steps file.
    // Why:
    //  The loop covers every operation in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('steps.json');
    // ```
    let fixture: Value = load_fixture("steps.json");
    // What: `count` counts replayed cases.
    // Why:
    //  The fixture must not be empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let count = 0;
    // ```
    let mut count: usize = 0;
    // What: `for` replays each captured case.
    // Why:
    //  Every case must match its oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of cases(fixture)) { replayStepCase(item); count += 1; }
    // ```
    for item in cases(&fixture) {
        // What: Replay one captured case.
        // Why:  It asserts the expected output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // replayStepCase(item);
        // ```
        replay_step_case(item);
        count += 1;
    }
    // What: Assert the fixture held cases.
    // Why:
    //  Empty capture would make replay vacuous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(count).toBeGreaterThan(0);
    // ```
    assert!(count > 0);
}

/// What:
///  `keeps_only_the_lines_of_a_step_that_carry_its_summary_and_never_more_than_a_screenful`
///  checks captured summary filtering and its cap.
/// Why:
///  This replaces the TypeScript summary-lines control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(summaryLinesOf({ output, markers })).toEqual([...]);
/// ```
#[test]
fn keeps_only_the_lines_of_a_step_that_carry_its_summary_and_never_more_than_a_screenful() {
    // What: Replaying this operation checks both noisy output and the forty-line cap.
    // Why:
    //  The fixture holds both cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(replayOperation('summary-lines-of')).toBeGreaterThan(0);
    // ```
    assert!(replay_operation("summary-lines-of") > 0);
}

/// What:
///  `reads_the_newest_line_of_a_timing_record_and_says_so_when_it_holds_none`
///  checks captured timing reading and report lines.
/// Why:
///  This replaces the TypeScript timing-record control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(newestTimingLine({ text: '' })).toEqual({ line: '', count: 0 });
/// expect(timingReportLine(...)).toContain(...);
/// ```
#[test]
fn reads_the_newest_line_of_a_timing_record_and_says_so_when_it_holds_none() {
    // What: Replay both captured timing operations.
    // Why:
    //  Each fixture case checks a branch or whitespace edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(replayOperation('newest-timing-line')).toBeGreaterThan(0);
    // expect(replayOperation('timing-report-line')).toBeGreaterThan(0);
    // ```
    assert!(replay_operation("newest-timing-line") > 0);
    assert!(replay_operation("timing-report-line") > 0);
}

/// What:
///  `writes_the_moment_the_journal_is_read_from_as_journalctl_reads_it` checks every captured UTC timestamp.
/// Why:
///  This replaces the TypeScript journal timestamp control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(journalSince({ moment: new Date('2026-11-11T18:37:02.123Z') })).toBe('2026-11-11 18:37:02 UTC');
/// ```
#[test]
fn writes_the_moment_the_journal_is_read_from_as_journalctl_reads_it() {
    // What: Replay all captured journal timestamps.
    // Why:
    //  The fixture includes epoch, pre-epoch, leap year and extreme four-digit years.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(replayOperation('journal-since')).toBeGreaterThan(0);
    // ```
    assert!(replay_operation("journal-since") > 0);
}

/// What:
///  `rejects_a_moment_outside_the_captured_utc_journal_format`
///  checks the Rust port's refusal branch for years outside four digits.
/// Why:
///  JavaScript's ISO layout changes width outside the captured range,
///  and the port must not print a misleading slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A moment beyond year 9999 cannot keep the captured YYYY layout.
/// ```
#[test]
fn rejects_a_moment_outside_the_captured_utc_journal_format() {
    // What: `actual` formats an extreme i64 millisecond moment.
    // Why:
    //  Its year lies well outside the captured four-digit range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actual = journalSince({ moment: ... });
    // ```
    let actual: Result<String, _> = journal_since(i64::MAX);
    // What: Assert the formatter refuses instead of surprising with a wider year.
    // Why:
    //  The refusal branch must be covered and preserve the error class.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actual).toBeInstanceOf(NativeGateError);
    // ```
    assert!(actual.is_err(), "extreme moment must be refused");
    // What: `error` extracts the refusal for its class-name check.
    // Why:
    //  The port reports typed gate refusals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = actual as NativeGateError;
    // ```
    let error = actual.expect_err("extreme moment is refused");
    // What: Check the refusal class name.
    // Why:
    //  Callers distinguish this gate refusal from unrelated errors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.name).toBe('NativeGateError');
    // ```
    assert_eq!(error.name(), "NativeGateError");
}

/// What:
///  `plans_the_release_resolution_the_install_and_then_the_lock_commit_and_names_each_step`
///  checks every captured step name and three-step plan.
/// Why:
///  This replaces the TypeScript install-step planning control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(installSteps({ repository: '/repo', version: releaseVersion }).map(stepNameOf)).toEqual([...]);
/// ```
#[test]
fn plans_the_release_resolution_the_install_and_then_the_lock_commit_and_names_each_step() {
    // What: Replay step-name and install-step operations.
    // Why:
    //  The fixtures cover each program, argument, repository and marker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(replayOperation('step-name-of')).toBeGreaterThan(0);
    // expect(replayOperation('install-steps')).toBeGreaterThan(0);
    // ```
    assert!(replay_operation("step-name-of") > 0);
    assert!(replay_operation("install-steps") > 0);
}
