//! What:
//!  Replays the committed release metadata and version cases against the Rust port.
//! Why:
//!  Every captured comparison,
//!  version line,
//!  root-mode answer and rejection is the durable oracle from TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Replay release-version.json cases through the ported functions.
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
    expected,
    expected_error,
    expected_value,
    load_fixture,
    operation,
    string_field,
};
/// Import the release metadata and version functions under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compare_releases, wrapper_version_line, ... } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::installation_gate_error::InstallationGateError;
use git_policy_cli_container_tests::installation_release_version::{
    ROOT_MODES_FIRST_RELEASE,
    ROOT_MODES_RELEASES,
    compare_releases,
    release_answers_the_root_modes,
    root_modes_version_line,
    wrapper_version_line,
};
/// Import the JSON value type for fixture comparisons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The fixture values are JSON trees.
/// ```
use serde_json::Value;
/// Import `Ordering` for the typed comparison result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // compareReleases returns a number whose sign is the ordering.
/// ```
use std::cmp::Ordering;

/// What:
///  `sign_of` converts a typed ordering into the captured comparator sign.
/// Why:
///  The TypeScript returns negative,
///  zero or positive,
///  and the fixture records `Math.sign`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signOf(order: Ordering): number { return order < 0 ? -1 : order > 0 ? 1 : 0; }
/// ```
fn sign_of(order: Ordering) -> i32 {
    // What: Match on the ordering's three variants.
    // Why:  Rust has no numeric sign on `Ordering`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return order < 0 ? -1 : order > 0 ? 1 : 0;
    // ```
    return match order {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    };
}

/// What:
///  `assert_rejection` compares a produced refusal with the captured name and message.
/// Why:
///  Captured malformed releases must keep both the error class and exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertRejection(error: NativeGateError, item: Value): void { ... }
/// ```
fn assert_rejection(
    error: &InstallationGateError,
    item: &Value,
) {
    // What: `name` and `message` are the recorded refusal fields.
    // Why:  The TS assertion checks the same pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [expectedName, expectedMessage] = expectedError(item);
    // ```
    let (expected_name, expected_message): (&str, &str) = expected_error(item);
    // What: The ported error name must match the captured class name.
    // Why:  Callers distinguish NativeGateError from unrelated failures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.name).toBe(expectedName);
    // ```
    assert_eq!(error.name(), expected_name, "{}", case_name(item));
    // What: The full sentence must match the captured refusal.
    // Why:  A changed sentence would fail the oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.message).toBe(expectedMessage);
    // ```
    assert_eq!(error.message(), expected_message, "{}", case_name(item));
}

/// What:
///  `replay_case` runs one release-version fixture case through the matching function.
/// Why:
///  One dispatch covers all captured operations and rejection branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replayCase(item: Value): void { ... }
/// ```
fn replay_case(item: &Value) {
    // What: `input` borrows the captured case input.
    // Why:  Every operation reads fields from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = item.input;
    // ```
    let input: &Value = case_input(item);
    // What: `which` names the captured operation.
    // Why:  The test dispatches to the ported function for that operation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const which = item.operation;
    // ```
    let which: &str = operation(item);
    // What: `wrapper-version-line` builds and compares the installed wrapper line.
    // Why:  This is the first captured operation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'wrapper-version-line') { ... }
    // ```
    if which == "wrapper-version-line" {
        // What: `version` borrows the captured version text.
        // Why:  The function inserts it into the captured line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const version = input.version;
        // ```
        let version: &str = string_field(input, "version");
        // What: `actual` owns the produced line.
        // Why:  JSON comparison reads the produced text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = wrapperVersionLine({ version });
        // ```
        let actual: String = wrapper_version_line(version);
        // What: Compare the produced text with the recorded JSON string.
        // Why:  The fixture is the oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toBe(item.expected.value);
        // ```
        assert_eq!(
            Value::from(actual),
            *expected_value(item),
            "{}",
            case_name(item)
        );
        return;
    }
    // What: `root-modes-version-line` builds the installed handler's version line.
    // Why:  This is the second captured version-line operation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'root-modes-version-line') { ... }
    // ```
    if which == "root-modes-version-line" {
        // What: `version` borrows the captured version text.
        // Why:  The function inserts it after the root-mode words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const version = input.version;
        // ```
        let version: &str = string_field(input, "version");
        // What: `actual` owns the produced handler line.
        // Why:  JSON comparison reads the produced text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = rootModesVersionLine({ version });
        // ```
        let actual: String = root_modes_version_line(version);
        // What: Compare the produced text with the recorded JSON string.
        // Why:  The fixture is the oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toBe(item.expected.value);
        // ```
        assert_eq!(
            Value::from(actual),
            *expected_value(item),
            "{}",
            case_name(item)
        );
        return;
    }
    // What: `compare-releases` covers ordering and malformed comparison inputs.
    // Why:  One operation has both success and rejection branches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'compare-releases') { ... }
    // ```
    if which == "compare-releases" {
        // What: `left` and `right` borrow the two captured release texts.
        // Why:  Both are passed to the comparison.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const left = input.left; const right = input.right;
        // ```
        let left: &str = string_field(input, "left");
        let right: &str = string_field(input, "right");
        // What: `actual` is the Result of comparing the two releases.
        // Why:  The match below separates success and rejection cases.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = compareReleases({ left, right });
        // ```
        let actual: Result<Ordering, InstallationGateError> = compare_releases(left, right);
        // What: Match the result to compare either its sign or its refusal.
        // Why:  Captured cases include both shapes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ('error' in expected) { ... } else { ... }
        // ```
        match actual {
            Ok(order) => {
                // What: Compare `Math.sign` of the ordering with the recorded sign.
                // Why:  The captured TS control records only the sign.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(Math.sign(actual)).toBe(item.expected.value);
                // ```
                assert_eq!(
                    Value::from(sign_of(order)),
                    *expected_value(item),
                    "{}",
                    case_name(item)
                );
            }
            Err(error) => {
                // What: Check the captured refusal fields.
                // Why:  Malformed releases are captured rejections.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // assertRejection(error, item);
                // ```
                assert_rejection(&error, item);
            }
        }
        return;
    }
    // What: `release-answers-the-root-modes` covers boolean answers and refusals.
    // Why:  The root-mode floor decision is captured with both outcomes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (which === 'release-answers-the-root-modes') { ... }
    // ```
    if which == "release-answers-the-root-modes" {
        // What: `version` borrows the captured release text.
        // Why:  It is passed to the root-mode answer function.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const version = input.version;
        // ```
        let version: &str = string_field(input, "version");
        // What: `actual` is the Result of asking whether the build answers.
        // Why:  The operation may answer or refuse a malformed release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = releaseAnswersTheRootModes({ version });
        // ```
        let actual: Result<bool, InstallationGateError> = release_answers_the_root_modes(version);
        // What: Match the result to compare either its bool or its refusal.
        // Why:  Captured cases include both.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ('error' in expected) { ... } else { ... }
        // ```
        match actual {
            Ok(answers) => {
                // What: Compare the boolean answer with the recorded value.
                // Why:  The fixture decides which releases answer the words.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // expect(answers).toBe(item.expected.value);
                // ```
                assert_eq!(
                    Value::from(answers),
                    *expected_value(item),
                    "{}",
                    case_name(item)
                );
            }
            Err(error) => {
                // What: Check the captured refusal fields.
                // Why:  Malformed releases are captured rejections.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // assertRejection(error, item);
                // ```
                assert_rejection(&error, item);
            }
        }
        return;
    }
    // What:
    //  Reaching here means the fixture names an operation this replay does not implement.
    // Why:
    //  An unknown operation must fail loudly instead of passing silently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`unknown operation ${which}`);
    // ```
    panic!("compare the captured release operation {which}");
}

/// What:
///  `captured_release_version_cases_match_the_typescript_oracle` replays every captured case.
/// Why:
///  The fixture corpus covers comparisons,
///  version lines,
///  root-mode answers and refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const item of fixture.cases) replayCase(item);
/// ```
#[test]
fn captured_release_version_cases_match_the_typescript_oracle() {
    // What: `fixture` is the parsed release-version fixture.
    // Why:  It holds all captured cases and constants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('release-version.json');
    // ```
    let fixture: Value = load_fixture("release-version.json");
    // What: `constants` borrows the captured metadata values.
    // Why:  The ported constants must equal the captured TypeScript values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const constants = fixture.constants;
    // ```
    let constants: &Value = fixture.get("constants").expect("fixture holds constants");
    // What: Compare each exported release constant against its captured value.
    // Why:  Captured release metadata resolution starts with these constants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(constants.wrapperToolName).toBe(wrapperToolName);
    // ```
    assert_eq!(
        Value::from(
            git_policy_cli_container_tests::installation_release_version::WRAPPER_TOOL_NAME
        ),
        constants["wrapperToolName"]
    );
    assert_eq!(
        Value::from(git_policy_cli_container_tests::installation_release_version::LOCK_FILE_NAME),
        constants["lockFileName"]
    );
    assert_eq!(
        Value::from(
            git_policy_cli_container_tests::installation_release_version::COMMIT_TIMING_FILE_NAME
        ),
        constants["commitTimingFileName"]
    );
    assert_eq!(
        Value::from(
            git_policy_cli_container_tests::installation_release_version::SUMMARY_LINE_LIMIT as u64
        ),
        constants["summaryLineLimit"]
    );
    assert_eq!(
        serde_json::to_value(
            git_policy_cli_container_tests::installation_release_version::JOURNAL_IDENTIFIERS
                .as_slice()
        )
        .expect("journal identifiers serialize"),
        constants["journalIdentifiers"]
    );
    assert_eq!(
        serde_json::to_value(
            git_policy_cli_container_tests::installation_release_version::ROOT_MODE_WORDS
                .as_slice()
        )
        .expect("root mode words serialize"),
        constants["rootModeWords"]
    );
    assert_eq!(
        Value::from(ROOT_MODES_FIRST_RELEASE),
        constants["rootModesFirstRelease"]
    );
    assert_eq!(
        serde_json::to_value(ROOT_MODES_RELEASES.as_slice()).expect("root mode releases serialize"),
        constants["rootModesReleases"]
    );
    // What: `for` replays each captured case.
    // Why:  Every case must match the TypeScript output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of fixture.cases) replayCase(item);
    // ```
    for item in cases(&fixture) {
        // What: Replay one captured operation and assert its oracle.
        // Why:  The replay function compares each operation's result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // replayCase(item);
        // ```
        replay_case(item);
    }
}

/// What:
///  `names_the_release_text_an_installed_wrapper_prints` checks the captured wrapper line.
/// Why:
///  This replaces the first pure TypeScript unit test of the install module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(wrapperVersionLine({ version: '0.6.1-alpha.10' })).toBe('monochromatic-git-policy-cli 0.6.1-alpha.10,');
/// ```
#[test]
fn names_the_release_text_an_installed_wrapper_prints() {
    // What: Compare the wrapper line for the captured release.
    // Why:  The install refuses unless this text appears.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(wrapperVersionLine({ version: '0.6.1-alpha.10' })).toBe('monochromatic-git-policy-cli 0.6.1-alpha.10,');
    // ```
    assert_eq!(
        wrapper_version_line("0.6.1-alpha.10"),
        "monochromatic-git-policy-cli 0.6.1-alpha.10,"
    );
}

/// What:
///  `names_the_release_text_the_installed_handler_prints` checks the captured root-mode line.
/// Why:
///  This replaces the second pure TypeScript unit test of the install module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(rootModesVersionLine({ version: '0.6.1-alpha.10' })).toBe('monochromatic-git-policy-cli zfs-root 0.6.1-alpha.10');
/// ```
#[test]
fn names_the_release_text_the_installed_handler_prints() {
    // What: Compare the root-mode version line for the captured release.
    // Why:  The install checks this text from releases at or after the floor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(rootModesVersionLine({ version: '0.6.1-alpha.10' })).toBe('monochromatic-git-policy-cli zfs-root 0.6.1-alpha.10');
    // ```
    assert_eq!(
        root_modes_version_line("0.6.1-alpha.10"),
        "monochromatic-git-policy-cli zfs-root 0.6.1-alpha.10"
    );
}

/// What:
///  `asks_the_root_modes_of_every_release_from_the_first_one_that_answers_them_and_of_none_before_it`
///  checks all captured root-mode answers.
/// Why:
///  This replaces the TypeScript control that loops the captured release list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [version, answers] of rootModesAnswers) expect(releaseAnswersTheRootModes({ version })).toBe(answers);
/// ```
#[test]
fn asks_the_root_modes_of_every_release_from_the_first_one_that_answers_them_and_of_none_before_it()
{
    // What: `fixture` holds the captured root-mode answers.
    // Why:  The loop checks every captured release against its answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('release-version.json');
    // ```
    let fixture: Value = load_fixture("release-version.json");
    // What: `seen_false` records that a release before the floor answered false.
    // Why:
    //  Both outcomes must occur so the test cannot pass with a constant function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seenFalse = false;
    // ```
    let mut seen_false: bool = false;
    // What: `seen_true` records that a release at or after the floor answered true.
    // Why:
    //  Both outcomes must occur.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seenTrue = false;
    // ```
    let mut seen_true: bool = false;
    // What: `for` visits each captured root-mode answer case.
    // Why:
    //  The test checks every release in the captured table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of cases(fixture)) { ... }
    // ```
    for item in cases(&fixture) {
        // What: Only root-mode answer cases carry the operation under test.
        // Why:
        //  Other captured operations belong to other tests.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (operation(item) !== 'release-answers-the-root-modes') continue;
        // ```
        if operation(item) != "release-answers-the-root-modes" {
            continue;
        }
        // What:
        //  A rejected case is already checked by the corpus replay.
        // Why:
        //  This named test covers the accepted answer table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (expected(item).error) continue;
        // ```
        if expected(item).get("error").is_some() {
            continue;
        }
        // What: `version` borrows the captured release text.
        // Why:
        //  The function is called with the same input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const version = caseInput(item).version;
        // ```
        let version: &str = string_field(case_input(item), "version");
        // What: `answers` is the produced boolean answer.
        // Why:
        //  It must match the captured expected value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answers = releaseAnswersTheRootModes({ version });
        // ```
        let answers: bool = release_answers_the_root_modes(version)
            .expect("captured accepted release is orderable");
        // What: Compare the answer with the captured boolean.
        // Why:
        //  Each release has a fixed expected answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(answers).toBe(item.expected.value);
        // ```
        assert_eq!(
            Value::from(answers),
            *expected_value(item),
            "{}",
            case_name(item)
        );
        // What: Update whether false and true answers were both observed.
        // Why:
        //  Both must occur for this control to be meaningful.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (answers) seenTrue = true; else seenFalse = true;
        // ```
        if answers {
            seen_true = true;
        } else {
            seen_false = true;
        }
    }
    // What: Assert both outcomes appeared.
    // Why:
    //  A constant answer would fail this positive/negative requirement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(seenFalse && seenTrue).toBe(true);
    // ```
    assert!(seen_false && seen_true);
}

/// What:
///  `orders_releases_the_way_a_rollback_moves_prereleases_by_their_identifiers_and_a_release_above_its_prereleases`
///  checks every adjacent captured release pair in both directions and equal to itself.
/// Why:
///  This replaces the TypeScript rollback ordering control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let index = 0; index < ascending.length - 1; index += 1) {
///   expect(Math.sign(compareReleases({ left: older, right: newer }))).toBe(-1);
/// }
/// ```
#[test]
fn orders_releases_the_way_a_rollback_moves_prereleases_by_their_identifiers_and_a_release_above_its_prereleases()
 {
    // What: `ascending` lists releases oldest first from the captured TypeScript control.
    // Why:
    //  Each adjacent pair and its reverse exercises prerelease identifier and core ordering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ascending = ['0.6.1-alpha.9', '0.6.1-alpha.10', ...];
    // ```
    let ascending: [&str; 8] = [
        "0.6.1-alpha.9",
        "0.6.1-alpha.10",
        "0.6.1-alpha.46",
        "0.6.1-alpha.46.beta",
        "0.6.1-beta.1",
        "0.6.1",
        "0.6.2-alpha.1",
        "0.7.0",
    ];
    // What: `index` walks every adjacent release pair.
    // Why:
    //  Each pair must compare lower forward, higher backward and equal to itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < ascending.length - 1; index += 1) { ... }
    // ```
    let mut index: usize = 0;
    while index < ascending.len() - 1 {
        // What: `older` and `newer` borrow the adjacent captured releases.
        // Why:
        //  Both comparison directions use the pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const older = ascending[index]; const newer = ascending[index + 1];
        // ```
        let older: &str = ascending[index];
        let newer: &str = ascending[index + 1];
        // What: The older release compares lower than the newer one.
        // Why:
        //  Rollback moves from newer to older on this order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(signOf(compareReleases({ left: older, right: newer }))).toBe(-1);
        // ```
        assert_eq!(
            sign_of(compare_releases(older, newer).expect("older release is orderable")),
            -1,
            "{older} against {newer}"
        );
        // What: The newer release compares higher than the older one.
        // Why:
        //  Comparison must be antisymmetric.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(signOf(compareReleases({ left: newer, right: older }))).toBe(1);
        // ```
        assert_eq!(
            sign_of(compare_releases(newer, older).expect("newer release is orderable")),
            1,
            "{newer} against {older}"
        );
        // What: The older release compares equal to itself.
        // Why:
        //  Equality must hold before ties are used by the lock planner.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(signOf(compareReleases({ left: older, right: older }))).toBe(0);
        // ```
        assert_eq!(
            sign_of(compare_releases(older, older).expect("same release is orderable")),
            0,
            "{older} against itself"
        );
        index += 1;
    }
}

/// What:
///  `keeps_the_first_release_that_answers_the_root_modes_in_step_with_the_release_list`
///  checks the captured floor against its release witness list.
/// Why:
///  This replaces the TypeScript control that compares the floor with every listed release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(rootModesReleases[0]).toBe(rootModesFirstRelease);
/// for (const release of rootModesReleases) expect(releaseAnswersTheRootModes({ version: release })).toBe(true);
/// ```
#[test]
fn keeps_the_first_release_that_answers_the_root_modes_in_step_with_the_release_list() {
    // What: The witness list must contain at least one release.
    // Why:
    //  An empty list would make the checks vacuous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(rootModesReleases.length).toBeGreaterThan(0);
    // ```
    assert!(!ROOT_MODES_RELEASES.is_empty());
    // What: The oldest entry must equal the captured floor release.
    // Why:
    //  The floor and the list are kept in step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(rootModesReleases[0]).toBe(rootModesFirstRelease);
    // ```
    assert_eq!(ROOT_MODES_RELEASES[0], ROOT_MODES_FIRST_RELEASE);
    // What: `before_floor` is the captured release just below the floor.
    // Why:
    //  The list entries must compare above it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beforeFloor = '0.6.1-alpha.45';
    // ```
    let before_floor: &str = "0.6.1-alpha.45";
    // What: `for` visits every witness release in the list.
    // Why:
    //  Each entry must answer the root modes and lie above the release before the floor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const release of rootModesReleases) { ... }
    // ```
    for release in ROOT_MODES_RELEASES {
        // What: Each listed release must answer the root modes.
        // Why:
        //  The list is a witness of releases whose builds answer the words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(releaseAnswersTheRootModes({ version: release })).toBe(true);
        // ```
        assert!(
            release_answers_the_root_modes(release).expect("listed release is orderable"),
            "{release}"
        );
        // What: Each listed release must compare above the release before the floor.
        // Why:
        //  The list starts at the floor and moves older-to-newer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(compareReleases({ left: release, right: beforeFloor }) > 0).toBe(true);
        // ```
        assert_eq!(
            compare_releases(release, before_floor).expect("listed release is orderable"),
            Ordering::Greater,
            "{release} against {before_floor}"
        );
    }
}

/// What:
///  `says_the_floor_decides_and_the_list_never_does_so_a_release_no_round_adds_is_answered_by_its_place`
///  checks that an unlisted release above the floor still answers the root modes.
/// Why:
///  This replaces the TypeScript control that tests a release newer than every list entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aboveTheList = '0.6.1-alpha.99';
/// expect(releaseAnswersTheRootModes({ version: aboveTheList })).toBe(true);
/// expect(rootModesReleases).not.toContain(aboveTheList);
/// ```
#[test]
fn says_the_floor_decides_and_the_list_never_does_so_a_release_no_round_adds_is_answered_by_its_place()
 {
    // What: `above_the_list` is a release newer than every witness list entry.
    // Why:
    //  Its answer must come from its place against the floor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aboveTheList = '0.6.1-alpha.99';
    // ```
    let above_the_list: &str = "0.6.1-alpha.99";
    // What: The unlisted release must answer the root modes.
    // Why:
    //  The floor alone decides the skip, not membership in the witness list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(releaseAnswersTheRootModes({ version: aboveTheList })).toBe(true);
    // ```
    assert!(
        release_answers_the_root_modes(above_the_list).expect("release is orderable"),
        "{above_the_list}"
    );
    // What: The witness list must not contain that release.
    // Why:
    //  The test proves the answer does not depend on list membership.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(rootModesReleases).not.toContain(aboveTheList);
    // ```
    assert!(!ROOT_MODES_RELEASES.contains(&above_the_list));
}

/// What:
///  `rejects_malformed_releases_and_names_the_typed_text` checks every captured malformed version.
/// Why:
///  This replaces the TypeScript control that refuses versions it cannot order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const version of notReleaseVersions) {
///   const refusal = refusalOfVersion({ version });
///   expect(refusal.includes(JSON.stringify(version))).toBe(true);
/// }
/// ```
#[test]
fn refuses_a_version_that_is_not_a_release_it_can_order_naming_what_was_typed() {
    // What: `fixture` holds the captured malformed versions and refusals.
    // Why:
    //  Each rejection is checked with the typed version in its sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = loadFixture('release-version.json');
    // ```
    let fixture: Value = load_fixture("release-version.json");
    // What: `seen` counts rejected captured versions.
    // Why:
    //  The loop must actually see malformed inputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seen = 0;
    // ```
    let mut seen: usize = 0;
    // What: `for` visits every captured release-mode answer case.
    // Why:
    //  Only those cases record refusal sentences for malformed versions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const item of cases(fixture)) { ... }
    // ```
    for item in cases(&fixture) {
        // What: Skip non-answer cases and accepted cases.
        // Why:
        //  This test is about rejections of asked versions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (operation(item) !== 'release-answers-the-root-modes' || !expected(item).error) continue;
        // ```
        if operation(item) != "release-answers-the-root-modes"
            || expected(item).get("error").is_none()
        {
            continue;
        }
        // What: `version` borrows the malformed release text.
        // Why:
        //  The refusal must quote what was typed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const version = caseInput(item).version;
        // ```
        let version: &str = string_field(case_input(item), "version");
        // What: `actual` is the produced refusal for the malformed release.
        // Why:
        //  A refusal must not unexpectedly succeed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = releaseAnswersTheRootModes({ version });
        // ```
        let actual: Result<bool, InstallationGateError> = release_answers_the_root_modes(version);
        // What: `error` is the refusal from the Err variant, or a panic if it passed.
        // Why:
        //  The test asserts rejection and the error text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!(actual instanceof Error)) throw ...;
        // ```
        let error: InstallationGateError = match actual {
            Ok(_answers) => {
                panic!("{version} was ordered, and no release of this wrapper has that shape")
            }
            Err(error) => error,
        };
        // What: Check the refusal sentence and class against the fixture.
        // Why:
        //  Both the message and the error name are captured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assertRejection(error, item);
        // ```
        assert_rejection(&error, item);
        // What: `quoted` is the captured JSON spelling of the typed version.
        // Why:
        //  JavaScript `JSON.stringify(version)` quotes and escapes the text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const quoted = JSON.stringify(version);
        // ```
        let quoted: String = Value::from(version).to_string();
        // What: The refusal sentence must contain the quoted text.
        // Why:
        //  A person must see what was rejected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(error.message.includes(quoted)).toBe(true);
        // ```
        assert!(error.message().contains(quoted.as_str()), "{version}");
        // What: Count one observed rejection.
        // Why:
        //  At least one malformed version must be checked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // seen += 1;
        // ```
        seen += 1;
    }
    // What: Assert the fixture contained rejected versions.
    // Why:
    //  A missing rejection case would make this test vacuous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(seen).toBeGreaterThan(0);
    // ```
    assert!(seen > 0);
}
