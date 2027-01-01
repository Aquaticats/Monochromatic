//! What:
//!  Replays the captured planted-control scenarios and input copy checks against the Rust port.
//! Why:
//!  Every accepted run,
//!  evidence file,
//!  invocation and console line must match the TypeScript capture,
//!  and the snapshot copy failure must count every missing entry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const scenario of plantedCases) compare(runPlantedControlsInCopy(scenario), scenario.expected);
//! ```

use crate::fuzz_controls_support::{
    array,
    disposable,
    field,
    fixture,
    path_text,
    replace_strings,
    replace_text,
    string,
};
use crate::fuzz_controls_support_fixtures::{
    apply_overrides,
    materialize_plant_repository,
    read_invocations,
    write_stand_in,
};
use git_policy_cli_container_tests::fuzz_controls_planted_inputs::{
    OWN_INPUTS,
    copy_planted_inputs,
    own_input_entries,
};
use git_policy_cli_container_tests::fuzz_controls_planted_run::SupervisedGeneratorControls;
use git_policy_cli_container_tests::fuzz_controls_planted_workflow::run_planted_controls_in_copy;
use git_policy_cli_container_tests::fuzz_options_snapshot::wrapper_snapshot_entries;
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  `evidence_files` reads every file of one evidence folder into a sorted JSON object.
/// Why:
///  The captured evidence map compares every artifact name and normalized content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = Object.fromEntries((await readdir(evidence)).sort().map(...));
/// ```
fn evidence_files(
    evidence: &Path,
    replacements: &[(String, String)],
) -> Value {
    let entries = match fs::read_dir(evidence) {
        Ok(read) => read,
        Err(error) => panic!("read evidence folder {}: {error}", evidence.display()),
    };
    let mut names: Vec<String> = Vec::<String>::new();
    for entry_result in entries {
        let entry = match entry_result {
            Ok(found) => found,
            Err(error) => panic!("read evidence entry: {error}"),
        };
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    let mut object = serde_json::Map::new();
    for name in names {
        let path: PathBuf = evidence.join(&name);
        let content: String = match fs::read_to_string(path.as_path()) {
            Ok(text) => text,
            Err(error) => panic!("read evidence file {}: {error}", path.display()),
        };
        object.insert(
            name,
            Value::String(replace_text(content.as_str(), replacements)),
        );
    }
    return Value::Object(object);
}

/// What:
///  `lines_stdout` renders the console lines with the trailing newline each print adds.
/// Why:
///  The captured stdout holds lines with a final newline and is empty for no lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lines.length === 0 ? '' : lines.join('\n') + '\n';
/// ```
fn lines_stdout(lines: &[String]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    return format!("{}\n", lines.join("\n"));
}

#[test]
fn fuzz_controls_planted_cases_match_capture() {
    // What: `fixture_value` holds all six full planted-control scenarios.
    // Why:  Each accepted and rejected path is compared with the captured live TypeScript run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = JSON.parse(readFileSync('fixtures/fuzz-controls/planted-cases.json', 'utf8'));
    // ```
    let fixture_value: Value = fixture("planted-cases.json");
    for case_value in array(field(&fixture_value, "cases")) {
        let case_id: &str = string(field(case_value, "id"));
        let parent = disposable("fuzz-controls-planted-");
        let repo: PathBuf = parent.path().join("repo");
        if let Err(error) = fs::create_dir_all(repo.as_path()) {
            panic!("{case_id}: create fixture repo: {error}");
        }
        materialize_plant_repository(repo.as_path());
        apply_overrides(repo.as_path(), array(field(case_value, "overrides")));
        let root: PathBuf = parent.path().join("root");
        if let Err(error) = fs::create_dir_all(root.as_path()) {
            panic!("{case_id}: create copy root: {error}");
        }
        let evidence: PathBuf = parent.path().join("evidence");
        if let Err(error) = fs::create_dir_all(evidence.as_path()) {
            panic!("{case_id}: create evidence folder: {error}");
        }
        if let Err(error) = copy_planted_inputs(repo.as_path(), root.as_path()) {
            panic!("{case_id}: copy inputs failed: {error}");
        }
        let program_directory: PathBuf = parent.path().join("bin");
        let program: PathBuf =
            write_stand_in(program_directory.as_path(), field(case_value, "outcomes"));
        let program_text: &str = match program.to_str() {
            Some(text) => text,
            None => panic!("{case_id}: stand-in path is UTF-8"),
        };
        let controls: SupervisedGeneratorControls =
            SupervisedGeneratorControls::program(program_text, Duration::from_secs(30));
        let result = run_planted_controls_in_copy(root.as_path(), evidence.as_path(), &controls);
        let expected: &Value = field(case_value, "expected");
        let expected_status: i64 = match field(expected, "status").as_i64() {
            Some(status) => status,
            None => panic!("{case_id}: expected status is a number"),
        };
        let root_text: String = path_text(root.as_path());
        let evidence_text: String = path_text(evidence.as_path());
        let replacements: Vec<(String, String)> = vec![
            (root_text, String::from("<root>")),
            (evidence_text, String::from("<evidence>")),
        ];
        let actual_lines: Vec<String> = match &result {
            Ok(report) => report.lines.clone(),
            Err(failure) => failure.lines.clone(),
        };
        let normalized_stdout: String = replace_text(
            lines_stdout(actual_lines.as_slice()).as_str(),
            &replacements,
        );
        assert_eq!(
            normalized_stdout,
            string(field(expected, "stdout")),
            "{case_id}"
        );
        if expected_status == 0 {
            // What: A zero status is a successful report with no error.
            // Why:  The evidence and invocation maps still compare below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert.equal(result.ok, true);
            // ```
            match &result {
                Ok(_) => {}
                Err(failure) => panic!("{case_id}: expected success, got {}", failure.error),
            }
            assert!(
                field(expected, "error").is_null(),
                "{case_id}: successful case records no error"
            );
        } else {
            // What: A nonzero status carries the typed error name and normalized message.
            // Why:  Rejected edit,
            //  baseline and notice paths are user-facing sentences.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert.equal(result.error.name, expected.error.name);
            // assert.equal(result.error.message, expected.error.message);
            // ```
            let failure = match &result {
                Ok(_) => panic!("{case_id}: expected rejection"),
                Err(caught) => caught,
            };
            let expected_error: &Value = field(expected, "error");
            assert_eq!(
                failure.error.name(),
                string(field(expected_error, "name")),
                "{case_id}"
            );
            let normalized_message: String =
                replace_text(failure.error.to_string().as_str(), &replacements);
            assert_eq!(
                normalized_message,
                string(field(expected_error, "message")),
                "{case_id}"
            );
        }
        // What: Compare every evidence file's name and normalized text.
        // Why:  results.json and each planted log are durable artifacts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.deepEqual(await evidenceFiles(evidence), expected.evidenceFiles);
        // ```
        assert_eq!(
            evidence_files(evidence.as_path(), &replacements),
            crate::captured_results_at_current_locations::with_current_locations(field(
                expected,
                "evidenceFiles"
            )),
            "{case_id}"
        );
        // What: Compare every stand-in invocation after replacing the disposable root.
        // Why:  Arguments,
        //  cwd,
        //  CARGO_TARGET_DIR and copied inputs are part of the behavior.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert.deepEqual(await readInvocations(programDir), expected.invocations);
        // ```
        let invocations: Vec<Value> = read_invocations(program_directory.as_path());
        let mut normalized: Vec<Value> = Vec::<Value>::new();
        for invocation in &invocations {
            normalized.push(replace_strings(invocation, &replacements));
        }
        assert_eq!(
            Value::Array(normalized),
            *field(expected, "invocations"),
            "{case_id}"
        );
    }
}

#[test]
fn fuzz_controls_input_lists_and_copy_match() {
    // What: `repository` is a disposable fixture repository and `context` a fresh copy root.
    // Why:  The own input entry mapping and snapshot copy are tested directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = ownInputs.map((input) => ({ from: join(repository, input), to: join(context, input) }));
    // ```
    let repository = disposable("fuzz-controls-input-repo-");
    let context = disposable("fuzz-controls-input-context-");
    materialize_plant_repository(repository.path());
    let entries = own_input_entries(repository.path(), context.path());
    assert_eq!(entries.len(), OWN_INPUTS.len());
    for (index, entry) in entries.iter().enumerate() {
        let input: &str = match OWN_INPUTS.get(index) {
            Some(value) => value,
            None => panic!("own input index {index} is listed"),
        };
        assert_eq!(entry.from, repository.path().join(input));
        assert_eq!(entry.to, context.path().join(input));
    }
    // What: Copy the snapshot entries and own inputs into the fresh context.
    // Why:  Every own input and a wrapper manifest must arrive at the same relative path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await copySnapshotEntries({ context, entries: [...wrapperSnapshotEntries({ context }), ...ownInputs] });
    // ```
    if let Err(error) = copy_planted_inputs(repository.path(), context.path()) {
        panic!("copy planted inputs failed: {error}");
    }
    for input in OWN_INPUTS {
        let copied: PathBuf = context.path().join(input);
        if !copied.exists() {
            panic!("copied own input {} exists", copied.display());
        }
    }
    let wrapper_manifest: PathBuf = context
        .path()
        .join("package")
        .join("git-policy")
        .join("cli")
        .join("Cargo.toml");
    assert!(wrapper_manifest.exists(), "wrapper manifest copied");
    let verification_manifest: PathBuf = context
        .path()
        .join("package")
        .join("git-policy")
        .join("cli.e2e")
        .join("Cargo.toml");
    assert!(
        verification_manifest.exists(),
        "verification manifest copied"
    );
    let verification_asset: PathBuf = context
        .path()
        .join("package")
        .join("git-policy")
        .join("cli.e2e")
        .join("fixtures")
        .join("concurrent-commit-suite")
        .join("current-service")
        .join("catalog.json");
    assert!(
        verification_asset.exists(),
        "verification compile asset copied"
    );
}

#[test]
fn fuzz_controls_copy_failure_counts_every_missing_entry() {
    // What: `repository` has no files and `context` is a fresh copy root.
    // Why:  Every missing snapshot and own input entry must count in one typed copy refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await copySnapshotEntries({ context, entries }); // throws when entries fail
    // ```
    let repository = disposable("fuzz-controls-copy-missing-repo-");
    let context = disposable("fuzz-controls-copy-missing-context-");
    let expected_wrapper =
        wrapper_snapshot_entries(repository.path().join("package").as_path(), context.path());
    let expected_count: usize = expected_wrapper.len() + OWN_INPUTS.len();
    let error: git_policy_cli_container_tests::fuzz_options_inputs::FuzzInputsError =
        match copy_planted_inputs(repository.path(), context.path()) {
            Ok(()) => panic!("empty repository must fail to copy"),
            Err(caught) => caught,
        };
    assert_eq!(error.name(), "NativeVerificationError");
    let expected_message: String = format!(
        "Copying {expected_count} snapshot entries into {} failed.",
        path_text(context.path())
    );
    assert_eq!(error.to_string(), expected_message);
}

#[test]
fn fuzz_controls_copy_refuses_a_missing_verification_entry() {
    let repository = disposable("fuzz-controls-missing-verification-repo-");
    let context = disposable("fuzz-controls-missing-verification-context-");
    materialize_plant_repository(repository.path());
    let missing: PathBuf = repository
        .path()
        .join("package")
        .join("git-policy")
        .join("cli.e2e")
        .join("fixtures")
        .join("concurrent-commit-suite")
        .join("current-service")
        .join("catalog.json");
    if let Err(error) = fs::remove_file(missing.as_path()) {
        panic!(
            "remove verification compile asset {}: {error}",
            missing.display()
        );
    }
    let error: git_policy_cli_container_tests::fuzz_options_inputs::FuzzInputsError =
        match copy_planted_inputs(repository.path(), context.path()) {
            Ok(()) => panic!("missing verification entry must fail to copy"),
            Err(caught) => caught,
        };
    assert_eq!(error.name(), "NativeVerificationError");
    assert_eq!(
        error.to_string(),
        format!(
            "Copying 1 snapshot entries into {} failed.",
            path_text(context.path())
        )
    );
}
