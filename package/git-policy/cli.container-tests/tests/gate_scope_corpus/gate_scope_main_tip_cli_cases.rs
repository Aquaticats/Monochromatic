//! Captured main tip CLI cases for the gate scope port.

use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use crate::gate_scope_fixture_support::{
    NormalizeContext,
    ThrowawayCheckout,
    case_name,
    create_throwaway_checkout,
    create_throwaway_checkout_with_environment,
    default_git_environment,
    entries_if_exists,
    fixture_cases,
    fixture_environment,
    git_output_with_environment,
    git_run,
    install_stand_in,
    normalize_value,
    prepare_base,
    read_fixture,
    read_if_exists,
    read_json_lines,
    replace_root,
    run_program,
    scratch_dir,
    string_list,
    string_map,
};
use crate::gate_scope_json_support::{
    object,
    text,
    text_list,
};
use git_policy_cli_container_tests::git_not_a_repository_sentence::normalize_git_not_a_repository_sentence;

use serde_json::Value;

fn main_tip_environment(
    root: &Path,
    stand_in_directory: &Path,
    definition: &Value,
) -> BTreeMap<String, String> {
    let path_value: String = format!(
        "{}:/usr/bin:/bin",
        stand_in_directory.to_string_lossy()
    );
    let mut environment: BTreeMap<String, String> = fixture_environment(root, path_value.as_str());
    environment.insert(
        String::from("GATE_STAND_IN_DIR"),
        stand_in_directory.to_string_lossy().into_owned(),
    );
    if let Some(named) = definition["env"].as_object() {
        for (name, value) in named {
            environment.insert(
                name.clone(),
                replace_root(value.as_str().expect("environment value"), root),
            );
        }
    }
    for (name, value) in string_map(&definition["extraEnvironment"]) {
        environment.insert(name, replace_root(value.as_str(), root));
    }
    return environment;
}

#[test]
fn main_tip_cli_fixture_cases_match() {
    let fixture: Value = read_fixture("main-tip.json");
    let binary: &str = env!("CARGO_BIN_EXE_gate_scope_main_tip");
    for case in fixture_cases(&fixture) {
        let name: &str = case_name(case);
        let definition: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let scratch = scratch_dir("main-tip-cli");
        prepare_base(scratch.path());
        let scenario: &str = definition["scenario"].as_str().expect("scenario");
        let checkout: Option<ThrowawayCheckout> = if scenario == "no-repository" {
            None
        } else {
            let created = create_throwaway_checkout(scratch.path());
            if scenario == "dirty" {
                fs::write(
                    created.worktree_path.join("uncommitted.txt"),
                    "not to be thrown away\n",
                )
                .expect("dirty file is written");
            }
            Some(created)
        };
        // What: `checkout` holds the fixture repository when this scenario has one.
        // Why:  the fixture precondition is that main is one commit ahead of the gate worktree.
        if let Some(created) = &checkout {
            assert_ne!(
                created.main_sha, created.gate_sha,
                "{name}: main must be one commit ahead of the gate worktree"
            );
        }
        let stand_in_directory: PathBuf = scratch.path().join("stand-in");
        let _installed: PathBuf =
            install_stand_in(stand_in_directory.as_path(), "systemd-run");
        let environment: BTreeMap<String, String> =
            main_tip_environment(scratch.path(), stand_in_directory.as_path(), definition);
        let arguments: Vec<String> = string_list(&definition["args"])
            .iter()
            .map(|argument| return replace_root(argument.as_str(), scratch.path()))
            .collect();
        let output = run_program(binary, arguments.as_slice(), &environment, scratch.path());
        let starts = read_json_lines(stand_in_directory.join("systemd-run.jsonl").as_path());
        let log_directory: PathBuf = scratch.path().join("logs");
        // What: `starts` holds both unit starts when the gate and checks were both asked for.
        // Why:  each normalizes to its own `<stamp>`, so only a raw comparison proves they share one.
        if starts.len() == 2 {
            // What: `gate_arguments` and `checks_arguments` are the two recorded argument arrays.
            // Why:  the checks unit is named from the gate unit plus its suffix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [gateArguments, checksArguments] = starts;
            // ```
            let gate_arguments: &Vec<Value> = starts[0]
                .as_array()
                .expect("the gate start arguments are a list");
            let checks_arguments: &Vec<Value> = starts[1]
                .as_array()
                .expect("the checks start arguments are a list");
            // What: `gate_unit_argument` is the gate start's `--unit=...` word.
            // Why:  both units share its gate label and its own stamp.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const gateUnitArgument = gateArguments.find((word) => word.startsWith('--unit='));
            // ```
            let gate_unit_argument: String = gate_arguments
                .iter()
                .filter_map(|word| return word.as_str())
                .find(|word| return word.starts_with("--unit="))
                .expect("the gate start names its unit")
                .to_owned();
            // What: `gate_unit` is the unit word without its `--unit=` option.
            // Why:  the checks unit and its start record must carry this whole text plus their suffix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const gateUnit = gateUnitArgument.slice('--unit='.length);
            // ```
            let gate_unit: &str = gate_unit_argument
                .strip_prefix("--unit=")
                .expect("the gate unit word starts with its option");
            // What: `checks_unit_argument` is the checks start's `--unit=...` word.
            // Why:  a different stamp in it would pass the normalized fixture comparison.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const checksUnitArgument = checksArguments.find((word) => word.startsWith('--unit='));
            // ```
            let checks_unit_argument: String = checks_arguments
                .iter()
                .filter_map(|word| return word.as_str())
                .find(|word| return word.starts_with("--unit="))
                .expect("the checks start names its unit")
                .to_owned();
            // What: `expected_checks_unit` is the gate unit text with the checks suffix.
            // Why:  it is the one checks unit name both starts and the record must carry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const expectedChecksUnit = `${gateUnit}-ts-checks`;
            // ```
            let expected_checks_unit: String = format!("{gate_unit}-ts-checks");
            assert_eq!(
                checks_unit_argument,
                format!("--unit={expected_checks_unit}"),
                "{name}: the checks unit shares the gate unit's stamp"
            );
            // What: `started_path` is the started record written beside the checks log.
            // Why:  the record's unit field must name the same checks unit with the gate's stamp.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const startedPath = join(logDirectory, expectedChecksUnit, 'started.json');
            // ```
            let started_path: PathBuf = log_directory
                .join(expected_checks_unit.as_str())
                .join("started.json");
            let started_text: String = read_if_exists(started_path.as_path())
                .expect("the checks start record is written");
            // What: `started_record` is the parsed start record JSON.
            // Why:  its `unit` field is compared raw against the gate unit plus the suffix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const startedRecord = JSON.parse(startedText);
            // ```
            let started_record: Value = serde_json::from_str(started_text.as_str())
                .expect("the checks start record is JSON");
            assert_eq!(
                started_record["unit"].as_str(),
                Some(expected_checks_unit.as_str()),
                "{name}: the started record names the checks unit with the gate's stamp"
            );
        }
        let entries: Vec<String> = entries_if_exists(log_directory.as_path());
        let mut started_records: Vec<Value> = Vec::new();
        for entry in &entries {
            if !entry.ends_with("-ts-checks") {
                continue;
            }
            let started_path: PathBuf = log_directory.join(entry).join("started.json");
            if let Some(started_text) = read_if_exists(started_path.as_path()) {
                started_records.push(object(vec![
                    ("entry", text(entry.as_str())),
                    ("startedRecordText", text(started_text.as_str())),
                ]));
            }
        }
        let worktree_head: Value = match &checkout {
            Some(found) => {
                let rev_arguments: Vec<String> = vec![
                    String::from("rev-parse"),
                    String::from("--short=10"),
                    String::from("HEAD"),
                ];
                let head: String = git_run(
                    scratch.path(),
                    found.worktree_path.as_path(),
                    rev_arguments.as_slice(),
                );
                text(head.trim())
            }
            None => Value::Null,
        };
        let actual = object(vec![
            (
                "status",
                Value::from(output.status.code().unwrap_or(-1)),
            ),
            ("signal", Value::Null),
            (
                "stdout",
                text(String::from_utf8_lossy(output.stdout.as_slice()).as_ref()),
            ),
            (
                "stderr",
                text(String::from_utf8_lossy(output.stderr.as_slice()).as_ref()),
            ),
            ("starts", Value::Array(starts)),
            ("worktreeHead", worktree_head),
            ("logDirectoryExists", Value::Bool(log_directory.exists())),
            ("logDirectoryEntries", text_list(entries.as_slice())),
            ("startedRecords", Value::Array(started_records)),
        ]);
        let mut context = NormalizeContext::root(scratch.path());
        if let Some(found) = &checkout {
            context.main_sha = Some(found.main_sha.clone());
            context.gate_sha = Some(found.gate_sha.clone());
        }
        // What: `expected_comparable` and `actual_comparable` hold both sides of the comparison.
        // Why:  Git's not-a-repository sentence depends on the file system layout, so both recorded and actual stderr are folded.
        let mut expected_comparable: Value = expected.clone();
        let mut actual_comparable: Value = normalize_value(&actual, &context);
        for comparable in [&mut expected_comparable, &mut actual_comparable] {
            if let Some(Value::String(stderr)) = comparable.get_mut("stderr") {
                let folded: String = normalize_git_not_a_repository_sentence(stderr.as_str());
                *stderr = folded;
            }
        }
        assert_eq!(expected_comparable, actual_comparable, "{name}");
    }
}

/// What:
///  Runs the throwaway checkout fixture with a recording Git stand-in first on its search path.
/// Why:
///  the fixture's Git calls must carry no bus address,
///  carry the fixture runtime directory and find the standing Git rather than the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = await recordedGitCalls({ log: recording.log });
/// expect(calls.every((call) => call.bus === undefined)).toBe(true);
/// ```
#[test]
fn throwaway_checkout_git_calls_use_the_standing_git_with_no_session_place() {
    let scratch = scratch_dir("main-tip-git-environment");
    prepare_base(scratch.path());
    // What: `recording_directory` holds the stand-in executable and its call log.
    // Why:  the stand-in sits first on the fixture's search path while the fixture makes its commits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recording = await createRecordingGit();
    // ```
    let recording_directory: PathBuf = scratch.path().join("recording-git");
    let search_directory: PathBuf = recording_directory.join("path");
    fs::create_dir_all(search_directory.as_path()).expect("the recording git folder is made");
    let program_path: PathBuf = search_directory.join("git");
    std::os::unix::fs::symlink(
        env!("CARGO_BIN_EXE_gate_scope_recording_git_stand_in"),
        program_path.as_path(),
    )
    .expect("the recording git link is made");
    let log_path: PathBuf = recording_directory.join("git.jsonl");
    // What: `search_path` puts the stand-in first and the system directories after it.
    // Why:  Git children find the stand-in and then the standing Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const searchPath = `${recording.searchDirectory}:/usr/bin:/bin`;
    // ```
    let search_path: String = format!(
        "{}:/usr/bin:/bin",
        search_directory.to_string_lossy()
    );
    let mut environment: BTreeMap<String, String> =
        fixture_environment(scratch.path(), search_path.as_str());
    environment.insert(
        String::from("GATE_SCOPE_RECORDING_GIT_LOG"),
        log_path.to_string_lossy().into_owned(),
    );
    environment.insert(
        String::from("GATE_SCOPE_RECORDING_GIT_STANDING_PATH"),
        String::from("/usr/bin:/bin"),
    );
    let checkout: ThrowawayCheckout =
        create_throwaway_checkout_with_environment(scratch.path(), &environment);
    let calls: Vec<Value> = read_json_lines(log_path.as_path());
    assert!(
        !calls.is_empty(),
        "the fixture made Git calls through its stand-in"
    );
    // What: `expected_runtime` is the fixture's own runtime directory.
    // Why:  every Git call must be given this directory and never the session's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedRuntime = join(scratch.path, 'runtime');
    // ```
    let expected_runtime: String = scratch.path().join("runtime").to_string_lossy().into_owned();
    for call in &calls {
        assert!(
            call["bus"].is_null(),
            "no Git call carries a bus address: {call}"
        );
        assert_eq!(
            call["runtime"].as_str(),
            Some(expected_runtime.as_str()),
            "every Git call carries the fixture runtime directory: {call}"
        );
    }
    // What: `default_environment` is what the fixture hands Git when no control overrides it.
    // Why:  its restricted search path holds no directory a wrapper install writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultEnvironment = fixtureGitEnvironment();
    // ```
    let default_environment: BTreeMap<String, String> =
        default_git_environment(scratch.path());
    // What: `version` is the default fixture Git's own version answer.
    // Why:  the fixture's default Git is the standing Git and never the wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = await git({ directory: checkout.repository, args: ['--version'] });
    // ```
    let version = git_output_with_environment(
        checkout.repository.as_path(),
        &[String::from("--version")],
        &default_environment,
    );
    // What: `version_stdout` and `version_stderr` are both streams of the version call.
    // Why:  the wrapper reports its shadow line on standard error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = version.stdout; const stderr = version.stderr;
    // ```
    let version_stdout: String = String::from_utf8_lossy(version.stdout.as_slice()).into_owned();
    let version_stderr: String = String::from_utf8_lossy(version.stderr.as_slice()).into_owned();
    assert!(
        version_stdout.contains("git version"),
        "the standing Git answered: {version_stdout}"
    );
    assert!(
        !version_stdout.contains("monochromatic-git-policy-cli")
            && !version_stderr.contains("monochromatic-git-policy-cli"),
        "the fixture's Git is no wrapper: {version_stdout} {version_stderr}"
    );
    let default_path: &str = default_environment
        .get("PATH")
        .expect("the fixture Git search path is set");
    assert_eq!(default_path, "/usr/bin:/bin");
    assert!(
        !default_path
            .split(':')
            .any(|directory| return directory.contains("monochromatic-git-policy-cli")),
        "no wrapper install directory is on the fixture's Git search path"
    );
    assert_eq!(
        default_environment.get("DBUS_SESSION_BUS_ADDRESS"),
        None,
        "the fixture Git environment names no session bus"
    );
    assert_eq!(
        default_environment.get("XDG_RUNTIME_DIR").map(String::as_str),
        Some(expected_runtime.as_str()),
        "the fixture Git environment names the fixture's runtime directory"
    );
}
