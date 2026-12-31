//! Compare the ported bounds,
//! options and listing lookups with the captured TypeScript fixtures.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('mvm-guest options fixtures', () => { ... });
//! ```

use monochromatic_empty_home as _;

// Share fixture loading and JSON summary helpers.
pub mod guest_options_support;

// Import the bounds constants under test.
use git_policy_cli_container_tests::guest_options_bounds::{
    FOLDER_MODE,
    GUEST_TIMEOUT_MARGIN_SECONDS,
    HOST_COMMAND_TIMEOUT_MS,
    LOG_FILE_MODE,
    MILLISECONDS_PER_SECOND,
    POLL_INTERVAL_MS,
    RECIPE_STEP_TIMEOUT_MS,
    STEP_START_RECORD_POLL_SECONDS,
    STEP_START_RECORD_WAIT_SECONDS,
    SWAP_GIBIBYTES,
};
// Import the listing lookups under test.
use git_policy_cli_container_tests::guest_options_listing::{
    holds_guest_name,
    names_of_the_prefix_in_a_listing,
};
// Import the command line scan and shared options under test.
use git_policy_cli_container_tests::guest_options_options::{
    flag_word,
    guest_driver_options,
    run_arguments,
};
// Import the exported status and boot-id constants compared by the constants fixture.
use git_policy_cli_container_tests::guest_options_command_line::STEP_START_NEVER_RECORDED_STATUS;
use git_policy_cli_container_tests::guest_options_reboot_request::{
    BOOT_ID_PATH,
    SHOWN_BOOT_ID_CHARACTERS,
};
// Import the backend environment variable name recorded by the constants fixture.
use git_policy_cli_container_tests::guest_options_backend::GUEST_BACKEND_ENV_VAR;
// Import the shared test helpers.
use guest_options_support::{
    fixture,
    object_of,
    string_array,
    string_list,
};
// Import Value for semantic JSON comparisons against fixtures.
use serde_json::Value;

/// The constants fixture matches every exported bound and status constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertEquals(actualConstants, fixture.constants);
/// ```
#[test]
fn constants_match_the_captured_type_script_values() {
    // Load the constants fixture.
    let document: Value = fixture("constants.json");
    // Build one JSON object from every exported constant.
    let actual: Value = object_of(vec![
        ("hostCommandTimeoutMs", Value::from(HOST_COMMAND_TIMEOUT_MS)),
        (
            "guestTimeoutMarginSeconds",
            Value::from(GUEST_TIMEOUT_MARGIN_SECONDS),
        ),
        ("pollIntervalMs", Value::from(POLL_INTERVAL_MS)),
        ("swapGibibytes", Value::from(SWAP_GIBIBYTES)),
        ("recipeStepTimeoutMs", Value::from(RECIPE_STEP_TIMEOUT_MS)),
        (
            "millisecondsPerSecond",
            Value::from(MILLISECONDS_PER_SECOND),
        ),
        (
            "stepStartRecordWaitSeconds",
            Value::from(STEP_START_RECORD_WAIT_SECONDS),
        ),
        (
            "stepStartRecordPollSeconds",
            Value::from(STEP_START_RECORD_POLL_SECONDS),
        ),
        ("folderMode", Value::from(FOLDER_MODE)),
        ("logFileMode", Value::from(LOG_FILE_MODE)),
        ("guestBackendEnvVar", Value::from(GUEST_BACKEND_ENV_VAR)),
        (
            "stepStartNeverRecordedStatus",
            Value::from(STEP_START_NEVER_RECORDED_STATUS),
        ),
        ("bootIdPath", Value::from(BOOT_ID_PATH)),
        (
            "shownBootIdCharacters",
            Value::from(SHOWN_BOOT_ID_CHARACTERS),
        ),
    ]);
    // Compare semantically with the fixture's constants object.
    assert_eq!(actual, document["constants"], "constants fixture");
}

/// Every captured runArguments line produces the recorded step,
/// values and flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases) assertEquals(summarize(runArguments(c.input)), c.expected);
/// ```
#[test]
fn run_arguments_matches_captured_command_lines() {
    // Load the options fixture and borrow its runArguments cases.
    let document: Value = fixture("options.json");
    let cases: &Vec<Value> = document["runArgumentsCases"]
        .as_array()
        .expect("runArguments cases");
    // Guard against an empty fixture proving nothing.
    assert!(!cases.is_empty(), "options fixture has cases");
    // Check every captured line.
    for case in cases {
        // Copy the captured argv words.
        let argv: Vec<String> = string_array(&case["input"]["argv"]);
        // Scan the line into its typed parts.
        let read = run_arguments(&argv);
        // Compare the step word.
        assert_eq!(
            Value::from(read.step.as_str()),
            case["expected"]["step"],
            "runArguments step {}",
            case["name"]
        );
        // Compare flag values as a map: the TypeScript Map and Rust BTreeMap
        // differ only in iteration order, not in which flag maps to which word.
        let expected_values: &Vec<Value> = case["expected"]["values"]
            .as_array()
            .expect("expected values");
        let mut expected_map: std::collections::BTreeMap<String, String> =
            std::collections::BTreeMap::new();
        for pair in expected_values {
            let entries: &Vec<Value> = pair.as_array().expect("value pair");
            assert_eq!(entries.len(), 2, "value pair size {}", case["name"]);
            expected_map.insert(
                entries[0].as_str().expect("flag").to_owned(),
                entries[1].as_str().expect("flag value").to_owned(),
            );
        }
        assert_eq!(
            read.values, expected_map,
            "runArguments values {}",
            case["name"]
        );
        // Compare bare flags as a set: insertion and sorted order differ only.
        let expected_flags: &Vec<Value> = case["expected"]["flags"]
            .as_array()
            .expect("expected flags");
        let expected_set: std::collections::BTreeSet<String> = expected_flags
            .iter()
            .map(|word| return word.as_str().expect("flag word").to_owned())
            .collect();
        assert_eq!(
            read.flags, expected_set,
            "runArguments flags {}",
            case["name"]
        );
    }
}

/// Every captured flagWord and guestDriverOptions case produces its recorded value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of flagWordCases) expect(flagWord(...)).toBe(c.expected);
/// ```
#[test]
fn flag_word_and_guest_driver_options_match_captured_cases() {
    // Load the options fixture and check each flag lookup.
    let document: Value = fixture("options.json");
    let flag_cases: &Vec<Value> = document["flagWordCases"]
        .as_array()
        .expect("flagWord cases");
    assert!(!flag_cases.is_empty(), "flagWord fixture has cases");
    for case in flag_cases {
        // Copy argv and borrow flag and fallback texts.
        let argv: Vec<String> = string_array(&case["input"]["argv"]);
        let read = run_arguments(&argv);
        let flag: &str = case["input"]["flag"].as_str().expect("flag text");
        let fallback: &str = case["input"]["fallback"].as_str().expect("fallback text");
        // Compare the looked-up word.
        let actual: String = flag_word(&read, flag, fallback);
        assert_eq!(
            Value::from(actual.as_str()),
            case["expected"],
            "flagWord case {}",
            case["name"]
        );
    }
    // Check each shared driver options case.
    let driver_cases: &Vec<Value> = document["guestDriverOptionsCases"]
        .as_array()
        .expect("guestDriverOptions cases");
    assert!(
        !driver_cases.is_empty(),
        "guestDriverOptions fixture has cases"
    );
    for case in driver_cases {
        // Copy argv and borrow the two defaults.
        let argv: Vec<String> = string_array(&case["input"]["argv"]);
        let default_name: &str = case["input"]["defaultName"].as_str().expect("default name");
        let default_log_dir: &str = case["input"]["defaultLogDir"]
            .as_str()
            .expect("default log dir");
        // Build the typed options record.
        let actual = guest_driver_options(&argv, default_name, default_log_dir);
        // Compare all four options under the fixture's camelCase names.
        let value: Value = object_of(vec![
            ("step", Value::from(actual.step.as_str())),
            ("name", Value::from(actual.name.as_str())),
            ("logDir", Value::from(actual.log_dir.as_str())),
            ("keepGuest", Value::Bool(actual.keep_guest)),
        ]);
        assert_eq!(
            value, case["expected"],
            "guestDriverOptions case {}",
            case["name"]
        );
    }
}

/// Every captured listing case matches holdsGuestName and namesOfThePrefixInAListing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of holdsCases) expect(holdsGuestName(c.input)).toBe(c.expected);
/// ```
#[test]
fn listing_lookups_match_captured_cases() {
    // Load the listing fixture and check each guest-name check.
    let document: Value = fixture("listing.json");
    let holds_cases: &Vec<Value> = document["holdsGuestNameCases"]
        .as_array()
        .expect("holdsGuestName cases");
    assert!(!holds_cases.is_empty(), "holdsGuestName fixture has cases");
    for case in holds_cases {
        let listing: &str = case["input"]["listing"].as_str().expect("listing text");
        let name: &str = case["input"]["name"].as_str().expect("guest name");
        let actual: bool = holds_guest_name(listing, name);
        assert_eq!(
            Value::Bool(actual),
            case["expected"],
            "holdsGuestName case {}",
            case["name"]
        );
    }
    // Check each prefix extraction case.
    let prefix_cases: &Vec<Value> = document["namesOfThePrefixCases"]
        .as_array()
        .expect("prefix cases");
    assert!(!prefix_cases.is_empty(), "prefix fixture has cases");
    for case in prefix_cases {
        let listing: &str = case["input"]["listing"].as_str().expect("listing text");
        let prefix: &str = case["input"]["prefix"].as_str().expect("prefix text");
        let actual: Vec<String> = names_of_the_prefix_in_a_listing(listing, prefix);
        assert_eq!(
            string_list(&actual),
            case["expected"],
            "prefix case {}",
            case["name"]
        );
    }
}
