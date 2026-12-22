//! Replay the captured ZFS step 21 guest driver cases against the Rust module.
//! Why:
//!  The corpus records the live TypeScript driver's argv,
//!  stream text,
//!  errors,
//!  calls,
//!  log paths and log trees,
//!  including every rejected input,
//!  so these tests prove the Rust binding answers the same records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of driverCases.cases) {
//!   const actual = await runStep21Case(testCase.input);
//!   expect(actual).toEqual(testCase.expected);
//! }
//! ```

/// Declare the shared fixture support module from its file.
/// What:
///  The path attribute loads the sibling support source (sibling module directory would add a folder).
/// Why:
///  The test keeps its helpers beside it under the assigned prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support.ts';
/// ```
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_fixture_support.rs"]
mod support_fixture;
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_case_folder_support.rs"]
mod support_case_folder;
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_argv_support.rs"]
mod support_argv;
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_recording_support.rs"]
mod support_recording;
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_snapshot_support.rs"]
mod support_snapshot;
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_tree_support.rs"]
mod support_tree;

/// Import the driver command selection and complete step dispatcher.
/// What:
///  `select_step21_command` resolves argv,
///  defaults and backend;
///  `run_selected_step` runs the chosen step over the recording runner.
/// Why:
///  The replay exercises the same selection and dispatch the binary uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = selectStep21Command(argv);
/// await runSelectedStep(chosen);
/// ```
use git_policy_cli_e2e::check_guest_zfs_step_21_cli::{
    CliSelectionError,
    select_step21_command,
};
use git_policy_cli_e2e::check_guest_zfs_step_21_constants::{
    ARM_LOG,
    ARM_STEP_LOG,
    ARM_TIMEOUT_MILLISECONDS,
    BUILD_LOG,
    CHECKOUT,
    CRATE_BUILD_TIMEOUT_MILLISECONDS,
    CRATE_DIRECTORY,
    DEFAULT_GUEST_NAME,
    EXPECTED_MARKERS,
    FINISH_MARGIN_MILLISECONDS,
    FIXTURE_ROOT,
    GUEST_VARIABLE,
    OPEN_ZFS_PATH,
    OPEN_ZFS_PATH_WITH_TOOLS,
    OPEN_ZFS_SBIN,
    POOL,
    POOL_LOG,
    POOL_TIMEOUT_MILLISECONDS,
    POOL_VARIABLE,
    ROOT_VARIABLE,
    SBIN_VARIABLE,
    STAMP_NAME,
    TOOLS_LOG,
    TOOLS_TIMEOUT_MILLISECONDS,
    default_log_folder,
    package_root,
};
use git_policy_cli_e2e::check_guest_zfs_step_21_steps::run_selected_step;
/// Import JSON value and filesystem helpers.
/// What:
///  `Value` compares semantic records and the filesystem writes precreated case files (sibling hard-coded values would be brittle).
/// Why:
///  Every fixture case is materialized into its own disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use serde_json::Value;
use std::fs::{
    DirBuilder,
    write,
};
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;

/// Replace one text with another throughout a JSON value.
/// What:
///  `replace_strings` walks every nested string and swaps one literal (sibling top-level replacement would miss nested call arguments).
/// Why:
///  The one default-folder case substitutes its disposable default log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(value).replaceAll(from, to));
/// ```
fn replace_strings(
    value: &Value,
    from: &str,
    to: &str,
) -> Value {
    // Handle each JSON kind recursively.
    // Why: The default log folder appears in call args and the log directory field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof value === 'string') return value.replaceAll(from, to);
    // ```
    match value {
        // Replace the literal inside one string.
        // Why: Paths appear as plain text fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value.split(from).join(to);
        // ```
        Value::String(text) => {
            // Split and join the literal replacement.
            // Why: Plain text replacement avoids regex syntax.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return text.split(from).join(to);
            // ```
            let replaced: String = text
                .split(from)
                .collect::<Vec<&str>>()
                .join(to);
            return Value::String(replaced);
        }
        // Replace inside each array element.
        // Why: Call arrays hold argument words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value.map((item) => replaceStrings(item, from, to));
        // ```
        Value::Array(items) => {
            // Build the replaced list.
            // Why: Order stays unchanged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const out = [];
            // ```
            let mut replaced: Vec<Value> = Vec::new();
            for item in items {
                replaced.push(replace_strings(item, from, to));
            }
            return Value::Array(replaced);
        }
        // Replace inside each object member.
        // Why: Nested records carry path fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Object.fromEntries(Object.entries(value).map(([k, v]) => [k, replaceStrings(v, from, to)]));
        // ```
        Value::Object(members) => {
            // Build the replaced member map.
            // Why: Field names stay unchanged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const out = {};
            // ```
            let mut replaced: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, item) in members {
                replaced.insert(key.clone(), replace_strings(item, from, to));
            }
            return Value::Object(replaced);
        }
        // Return numbers,
        // booleans and null unchanged.
        // Why: They hold no path text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        _ => return value.clone(),
    }
}

/// Derive the run's log folder from argv and a default.
/// What:
///  `log_dir_from_argv` reads the first `--log-dir` value after the step or returns the default (sibling clap parse would need a valid selection).
/// Why:
///  A backend refusal happens before selection but its fixture still records the would-be log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = runArguments({ argv }); const logDir = flagWord({ read, flag: '--log-dir', fallback: defaultLogDir });
/// ```
fn log_dir_from_argv(
    argv: &[String],
    default_log_dir: &str,
) -> String {
    // Scan words after the first for the first `--log-dir` value.
    // Why: The captured driver applies the same first-occurrence rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 1; i < argv.length; i += 1) if (argv[i] === '--log-dir' && argv[i + 1] !== undefined) return argv[i + 1];
    // ```
    let mut at: usize = 1;
    while at < argv.len() {
        if argv[at] == "--log-dir" && at + 1 < argv.len() {
            return argv[at + 1].clone();
        }
        at += 1;
    }
    return default_log_dir.to_owned();
}

/// Check the step 21 fixture constants against the captured file.
/// What:
///  `step_21_fixture_constants_match_captured_file` compares every constant and default path (sibling selected-field checks would miss a drift).
/// Why:
///  Scripts and tests share these names and bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(constants).toEqual(fixture.constants);
/// ```
#[test]
fn step_21_fixture_constants_match_captured_file() {
    // Load the fixture constants document.
    // Why: It is the durable oracle for names,
    // bounds and markers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = fixture('step-21-fixture.json');
    // ```
    let document: Value = support_fixture::fixture("step-21-fixture.json");
    // Build JSON arrays for the marker list.
    // Why: `Value::Array` compares each captured marker string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markers = expectedMarkers.map((marker) => Value.String(marker));
    // ```
    let mut markers: Vec<Value> = Vec::new();
    for marker in EXPECTED_MARKERS {
        markers.push(Value::String(marker.to_owned()));
    }
    // Build the full actual constants record.
    // Why: One semantic comparison covers every exported constant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(actual).toEqual(document.constants);
    // ```
    let actual: Value = support_fixture::object_of(vec![
        ("crateDirectory", Value::from(CRATE_DIRECTORY)),
        ("pool", Value::from(POOL)),
        ("fixtureRoot", Value::from(FIXTURE_ROOT)),
        ("checkout", Value::from(CHECKOUT)),
        ("openZfsSbin", Value::from(OPEN_ZFS_SBIN)),
        ("openZfsPath", Value::from(OPEN_ZFS_PATH)),
        ("openZfsPathWithTools", Value::from(OPEN_ZFS_PATH_WITH_TOOLS)),
        ("guestVariable", Value::from(GUEST_VARIABLE)),
        ("poolVariable", Value::from(POOL_VARIABLE)),
        ("sbinVariable", Value::from(SBIN_VARIABLE)),
        ("rootVariable", Value::from(ROOT_VARIABLE)),
        ("stampName", Value::from(STAMP_NAME)),
        ("armLog", Value::from(ARM_LOG)),
        ("buildLog", Value::from(BUILD_LOG)),
        ("toolsLog", Value::from(TOOLS_LOG)),
        ("expectedMarkers", Value::Array(markers)),
        (
            "crateBuildTimeoutMilliseconds",
            Value::from(CRATE_BUILD_TIMEOUT_MILLISECONDS),
        ),
        (
            "toolsTimeoutMilliseconds",
            Value::from(TOOLS_TIMEOUT_MILLISECONDS),
        ),
        (
            "poolTimeoutMilliseconds",
            Value::from(POOL_TIMEOUT_MILLISECONDS),
        ),
        ("armTimeoutMilliseconds", Value::from(ARM_TIMEOUT_MILLISECONDS)),
        (
            "finishMarginMilliseconds",
            Value::from(FINISH_MARGIN_MILLISECONDS),
        ),
    ]);
    assert_eq!(actual, document["constants"], "step 21 fixture constants");
    // Check the captures also name the two step logs and default paths.
    // Why: Those names appear in the driver's log paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect([POOL_LOG, ARM_STEP_LOG]).toEqual(['step-21-pool.log', 'step-21-arms-step.log']);
    // ```
    assert_eq!(POOL_LOG, "step-21-pool.log", "pool log name");
    assert_eq!(ARM_STEP_LOG, "step-21-arms-step.log", "arm step log name");
    // Check the default paths against the repository layout.
    // Why: The TypeScript default resolves into the sibling CLI package's target folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(defaultLogFolder()).toBe(join(repoRoot, 'package/git-policy/cli/target/step-21-guest-logs'));
    // ```
    let expected_log_folder: String = format!(
        "{}/package/git-policy/cli/target/step-21-guest-logs",
        support_fixture::repo_root().to_string_lossy()
    );
    assert_eq!(
        default_log_folder(),
        expected_log_folder,
        "default log folder"
    );
    // Check the package root used for snapshot copies.
    // Why: Snapshot entries resolve below the package folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(packageRoot()).toBe(join(repoRoot, 'package'));
    // ```
    assert_eq!(
        package_root(),
        support_fixture::repo_root().join("package"),
        "package root"
    );
}

/// Replay every captured driver case against the Rust module.
/// What:
///  `driver_cases_match_captured_outcomes` builds each case folder,
///  runs the selected step with the recording runner and compares calls,
///  streams,
///  error,
///  log folder and log tree.
/// Why:
///  It proves the port keeps the captured behavior including all rejections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of fixture('driver-cases.json').cases) expect(await runCase(c)).toEqual(c.expected);
/// ```
#[test]
fn driver_cases_match_captured_outcomes() {
    // Load the driver corpus.
    // Why: Every captured case is replayed against the Rust implementation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const corpus = fixture('driver-cases.json');
    // ```
    let corpus: Value = support_fixture::fixture("driver-cases.json");
    let cases: &Vec<Value> = corpus["cases"]
        .as_array()
        .expect("driver cases are an array");
    // Guard against an empty corpus proving nothing.
    // Why: The capture holds many cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cases.length === 0) throw new Error('empty corpus');
    // ```
    assert!(!cases.is_empty(), "driver corpus has cases");
    for test_case in cases {
        // Read the case name and input record.
        // Why: Failure messages name the case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = test_case.name; const input = test_case.input;
        // ```
        let name: &str = test_case["name"].as_str().expect("case name");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        // Create the disposable case folder.
        // Why: Each replay starts from empty logs and paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = freshCase();
        // ```
        let scratch: tempfile::TempDir = support_case_folder::fresh_case();
        let case_dir: &Path = scratch.path();
        // Materialize the command line words.
        // Why: The corpus spells `<case>` and `<repo>` as logical placeholders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const argv = input.argv.map((word) => materializeText(word, caseDir));
        // ```
        let mut argv: Vec<String> = Vec::new();
        for word in support_argv::string_array(&input["argv"]) {
            argv.push(support_fixture::materialize_text(word.as_str(), case_dir));
        }
        // Materialize any precreated files such as the fake archive.
        // Why: The build digest reads that exact path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const file of input.precreate ?? []) writeFileSync(materialize(file.path), file.content);
        // ```
        if let Some(precreate) = input["precreate"].as_array() {
            for entry in precreate {
                // Build the real target path and content.
                // Why: Only the case prefix is a placeholder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const target = materializeText(entry.path, caseDir);
                // ```
                let target_text: String = support_fixture::materialize_text(
                    entry["path"].as_str().expect("precreate path"),
                    case_dir,
                );
                let target: &Path = Path::new(target_text.as_str());
                // Make the parent log folder owner-only.
                // Why: The driver's `mkdir` would leave an existing folder's mode unchanged.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // mkdirSync(dirname(target), { recursive: true, mode: 0o700 });
                // ```
                if let Some(parent) = target.parent() {
                    let _created = DirBuilder::new()
                        .recursive(true)
                        .mode(0o700)
                        .create(parent);
                }
                // Write the precreated content with the default file mode.
                // Why: The fixture recorded the Node writeFile mode.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // writeFileSync(target, entry.content);
                // ```
                let _written = write(
                    target,
                    entry["content"].as_str().expect("precreate content"),
                );
            }
        }
        // Select the command through the shared clap and backend path.
        // Why: Missing and unknown backend cases refuse here before any step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const selected = select(argv, env.MVM_BACKEND);
        // ```
        let environment: Vec<(String, String)> = support_fixture::environment_pairs(&input["env"]);
        let env_word: Option<&str> = environment
            .iter()
            .find(|(key, _value)| return key == "MVM_BACKEND")
            .map(|(_key, value)| return value.as_str());
        let default_log_dir: String =
            git_policy_cli_container_tests::guest_script_host_paths::join_posix(&[
                case_dir.to_string_lossy().into_owned(),
                String::from("default-logs"),
            ]);
        // Create the recording runner from this case's answers.
        // Why: It replays exact statuses,
        // output and pulled files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const runner = new RecordingRunner(caseDir, input.answers);
        // ```
        let mut runner: support_recording::RecordingRunner =
            support_recording::RecordingRunner::new(&input["answers"]);
        // Create the line-collecting reporter.
        // Why: Lifecycle output is compared with stdout and stderr.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reporter = new CollectingReporter();
        // ```
        let mut reporter: support_recording::CollectingReporter = support_recording::CollectingReporter::default();
        // Hold the selection result or refusal.
        // Why: Both paths produce one comparable record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let result;
        // ```
        let result: Result<(), git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal>;
        // Hold the selected or derived log folder.
        // Why: Refused selection still needs the would-be folder's absence check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let logDir;
        // ```
        let chosen_log_dir: String;
        match select_step21_command(
            argv.as_slice(),
            env_word,
            DEFAULT_GUEST_NAME,
            default_log_dir.as_str(),
        ) {
            // A selected command runs through the complete dispatcher.
            // Why: Step validation,
            // folder creation and ordering match the binary.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // logDir = selected.chosen.logDir;
            // result = await runSelectedStep(selected, runner, reporter);
            // ```
            Ok(selected) => {
                chosen_log_dir = selected.chosen.log_dir.clone();
                let package_root: std::path::PathBuf = support_snapshot::write_tiny_package_root(case_dir);
                let provider_directory: std::path::PathBuf =
                    case_dir.join("provider-records");
                result = run_selected_step(
                    &selected.options,
                    &selected.backend,
                    package_root.as_path(),
                    provider_directory.as_path(),
                    &mut runner,
                    &mut reporter,
                );
            }
            // A backend refusal is the case's result.
            // Why: It matches the captured plain Error outcome.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // result = { ok: false, error: selectionError };
            // ```
            Err(CliSelectionError::Refusal(refusal)) => {
                chosen_log_dir = log_dir_from_argv(argv.as_slice(), default_log_dir.as_str());
                result = Err(refusal);
            }
            // A clap error would be a new validation path not in the TS corpus.
            // Why: These fixture lines are all parseable by the shared grammar.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('unexpected clap error');
            // ```
            Err(CliSelectionError::Clap(error)) => {
                panic!("case {name} unexpectedly refused by clap: {error}");
            }
        }
        // Build the error record or null.
        // Why: The fixture records name and normalized message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const error = result.ok ? null : { name: result.error.name, message: normalize(result.error.message) };
        // ```
        let error_value: Value = match &result {
            Ok(()) => Value::Null,
            Err(refusal) => support_fixture::object_of(vec![
                ("name", Value::from(refusal.name())),
                (
                    "message",
                    Value::String(support_fixture::normalize_text(
                        refusal.message(),
                        case_dir,
                    )),
                ),
            ]),
        };
        // Build the complete actual outcome record.
        // Why: It is compared semantically with the captured expected object.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = { exitCode, error, stdout, stderr, calls, logDirectory, logs };
        // ```
        let mut combined_stdout: String = runner.visible_stdout.clone();
        combined_stdout.push_str(reporter.stdout_text().as_str());
        let mut combined_stderr: String = runner.visible_stderr.clone();
        combined_stderr.push_str(reporter.stderr_text().as_str());
        let actual: Value = support_fixture::object_of(vec![
            (
                "exitCode",
                Value::from(if result.is_ok() { 0 } else { 1 }),
            ),
            ("error", error_value),
            (
                "stdout",
                Value::String(support_fixture::normalize_text(
                    combined_stdout.as_str(),
                    case_dir,
                )),
            ),
            (
                "stderr",
                Value::String(support_fixture::normalize_text(
                    combined_stderr.as_str(),
                    case_dir,
                )),
            ),
            (
                "calls",
                support_tree::calls_value(runner.calls.as_slice(), case_dir),
            ),
            (
                "logDirectory",
                Value::String(support_fixture::normalize_text(
                    chosen_log_dir.as_str(),
                    case_dir,
                )),
            ),
            (
                "logs",
                support_tree::capture_tree(Path::new(chosen_log_dir.as_str()), case_dir),
            ),
        ]);
        // Adjust the one default-log-folder expectation to the disposable default.
        // Why: The test passes a disposable default folder so it never writes the package target;
        // the default path itself is checked in the constants test.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = argv.includes('--log-dir') ? test_case.expected : replaceStrings(test_case.expected, '<repo>/package/git-policy/cli/target/step-21-guest-logs', '<case>/default-logs');
        // ```
        let expected_record: Value = if argv.iter().any(|word| return word == "--log-dir") {
            expected.clone()
        } else {
            replace_strings(
                expected,
                "<repo>/package/git-policy/cli/target/step-21-guest-logs",
                "<case>/default-logs",
            )
        };
        // Compare the whole record with the captured expected one.
        // Why: One assertion covers output,
        // errors,
        // calls,
        // paths and files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actual).toEqual(expected_record);
        // ```
        assert_eq!(actual, expected_record, "driver case {name}");
    }
}
