//! What:
//!  The crate-loop reading and command checked against the captured TypeScript corpus.
//! Why:
//!  The committed fixtures are the durable oracle for every reading,
//!  printed line and command outcome,
//!  and each test builds its own disposable tree under the package target folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-from-the-tree.unit.test.ts
//! ```

use monochromatic_empty_home as _;

#[path = "crate_loop_test_support/mod.rs"]
mod support;

#[path = "crate_loop_test_support/crate_loop_pure_scan_tests.rs"]
mod pure_scan;

#[path = "crate_loop_test_support/crate_loop_graph_vector_tests.rs"]
mod graph_vectors;

#[path = "crate_loop_test_support/crate_loop_folder_vector_tests.rs"]
mod folder_vectors;

#[path = "crate_loop_test_support/crate_loop_pair_vector_tests.rs"]
mod pair_vectors;

#[path = "crate_loop_test_support/crate_loop_resolution_vector_tests.rs"]
mod resolution_vectors;

#[path = "crate_loop_test_support/crate_loop_step_vector_tests.rs"]
mod step_vectors;

#[path = "crate_loop_test_support/crate_loop_placement_vector_tests.rs"]
mod placement_vectors;

#[path = "crate_loop_test_support/crate_loop_command_edge_tests.rs"]
mod command_edge;

use git_policy_cli_container_tests::crate_loop_command::{
    CommandOutcome,
    run_command,
};
use git_policy_cli_container_tests::crate_loop_printed::lines_of;
use git_policy_cli_container_tests::crate_loop_reading::read_loops;
use git_policy_cli_container_tests::crate_loop_reading_shapes::LoopsReading;
use serde_json::Value;
use std::path::{
    Path,
    PathBuf,
};

// Turn a JSON string array into a Rust string vector.
fn strings_of(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("expected a list of strings")
        .iter()
        .map(|item| return item.as_str().expect("list item is text").to_string())
        .collect();
}

// Verify every committed fixture file matches the digest and size in index.json.
#[test]
fn fixture_index_digests_match_the_committed_files() {
    let index: Value = support::read_fixture_json("index.json");
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    for item in fixtures {
        let path_text: &str = item["path"].as_str().expect("fixture path is text");
        let expected_sha: &str = item["sha256"].as_str().expect("digest is text");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        let full: PathBuf = support::fixture_root().join(path_text);
        let content: Vec<u8> = std::fs::read(&full).expect("fixture file is readable");
        let actual: String =
            git_policy_cli_container_tests::container_image_sha256::sha256_hex(&content);
        assert_eq!(actual, expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
}

// Verify one captured tree reading and its printed lines.
fn check_reading(
    tree_name: &str,
    case_name: &str,
) {
    let group: Option<Value> = support::group_override_for(case_name);
    let (_temporary, root) = support::write_tree(tree_name, group.as_ref());
    let reading = read_loops(&root).expect("fixture tree reads");
    let expected: Value = support::read_fixture_json(&format!("cases/readings/{case_name}.json"));
    let actual_reading: Value = serde_json::to_value(&reading).expect("reading serializes as JSON");
    assert_eq!(actual_reading, expected["reading"], "reading {case_name}");
    let actual_lines: Vec<String> = lines_of(&reading);
    assert_eq!(
        actual_lines,
        strings_of(&expected["lines"]),
        "lines {case_name}"
    );
}

#[test]
fn baseline_reading_matches_the_capture() {
    check_reading("baseline", "baseline");
}

#[test]
fn one_folder_reading_matches_the_capture() {
    check_reading("one-folder", "one-folder");
}

#[test]
fn cut_reading_matches_the_capture() {
    check_reading("cut", "cut");
}

#[test]
fn group_stands_reading_matches_the_capture() {
    check_reading("baseline", "group-stands");
}

#[test]
fn group_target_reading_matches_the_capture() {
    check_reading("baseline", "group-target");
}

#[test]
fn edge_reading_matches_the_capture() {
    check_reading("edge", "edge");
}

// Run one command case and compare its status, stdout and stderr.
fn check_command_case(
    arguments: &[String],
    root: &Path,
    expected: &Value,
    name: &str,
) -> CommandOutcome {
    let outcome: CommandOutcome = run_command(arguments, root, root);
    // Each case names its own disposable checkout or refuses before opening one.
    let process = std::process::Command::new(env!("CARGO_BIN_EXE_read_crate_loops"))
        .args(arguments)
        .current_dir(root)
        .env("HOME", root)
        .output()
        .expect("start the compiled loop reader");
    assert_eq!(
        process.status.code(),
        Some(outcome.status),
        "binary status {name}"
    );
    assert_eq!(
        process.stdout,
        outcome.stdout.as_bytes(),
        "binary stdout {name}"
    );
    assert_eq!(
        process.stderr,
        outcome.stderr.as_bytes(),
        "binary stderr {name}"
    );
    assert_eq!(
        outcome.status,
        expected["status"].as_i64().expect("status is a number") as i32,
        "status {name}"
    );
    assert_eq!(
        outcome.stdout,
        expected["stdout"].as_str().expect("stdout is text"),
        "stdout {name}"
    );
    assert_eq!(
        outcome.stderr,
        expected["stderr"].as_str().expect("stderr is text"),
        "stderr {name}"
    );
    return outcome;
}

#[test]
fn command_accepted_and_rejected_cases_match_the_capture() {
    let cli: Value = support::read_fixture_json("cases/cli.json");
    let (_base_temporary, base_root) = support::write_tree("baseline", None);
    let (_one_temporary, one_root) = support::write_tree("one-folder", None);
    let base_text: String = base_root.to_string_lossy().into_owned();
    let one_text: String = one_root.to_string_lossy().into_owned();
    let base_args: Vec<String> = vec!["--repository".to_string(), base_text.clone()];
    let base_outcome: CommandOutcome =
        check_command_case(&base_args, &base_root, &cli["baseline"], "baseline");
    assert_eq!(base_outcome.status, 1);
    let one_args: Vec<String> = vec!["--repository".to_string(), one_text];
    let one_outcome: CommandOutcome =
        check_command_case(&one_args, &one_root, &cli["one_folder"], "one_folder");
    assert_eq!(one_outcome.status, 0);
    let unknown_args: Vec<String> = vec!["--nope".to_string()];
    let _ = check_command_case(
        &unknown_args,
        &base_root,
        &cli["unknown_option"],
        "unknown_option",
    );
    let positional_args: Vec<String> = vec!["extra".to_string()];
    let _ = check_command_case(
        &positional_args,
        &base_root,
        &cli["positional"],
        "positional",
    );
    let repeated_args: Vec<String> = vec![
        "--repository".to_string(),
        base_text.clone(),
        "--repository".to_string(),
        support::fixture_root().to_string_lossy().into_owned(),
    ];
    let _ = check_command_case(&repeated_args, &base_root, &cli["repeated"], "repeated");
    let missing_repo_args: Vec<String> = vec!["--repository".to_string()];
    let _ = check_command_case(
        &missing_repo_args,
        &base_root,
        &cli["missing_repository_value"],
        "missing_repository_value",
    );
    let missing_json_args: Vec<String> = vec!["--json".to_string()];
    let _ = check_command_case(
        &missing_json_args,
        &base_root,
        &cli["missing_json_value"],
        "missing_json_value",
    );
    let after_separator: Vec<String> = vec!["--".to_string(), "--repository".to_string()];
    let _ = check_command_case(
        &after_separator,
        &base_root,
        &cli["positional_after_separator"],
        "positional_after_separator",
    );
    let unknown_first: Vec<String> =
        vec!["--nope".to_string(), "--repository".to_string(), base_text];
    let _ = check_command_case(
        &unknown_first,
        &base_root,
        &cli["unknown_before_repository"],
        "unknown_before_repository",
    );
}

#[test]
fn printed_edge_case_lines_match_the_capture() {
    let cases: Value = support::read_fixture_json("cases/printed-edge-cases.json");
    let entries = cases.as_object().expect("printed cases are an object");
    for (name, item) in entries {
        let reading: LoopsReading =
            serde_json::from_value(item["reading"].clone()).expect("captured reading parses");
        assert_eq!(
            lines_of(&reading),
            strings_of(&item["lines"]),
            "printed lines {name}"
        );
    }
}

#[test]
fn command_json_output_matches_the_capture_bytes() {
    let cli: Value = support::read_fixture_json("cases/cli.json");
    let (_base_temporary, base_root) = support::write_tree("baseline", None);
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    let out_dir = tempfile::tempdir_in(&target).expect("json output folder is created");
    let json_path: PathBuf = out_dir.path().join("the-loops.json");
    let args: Vec<String> = vec![
        "--repository".to_string(),
        base_root.to_string_lossy().into_owned(),
        "--json".to_string(),
        json_path.to_string_lossy().into_owned(),
    ];
    let outcome: CommandOutcome = run_command(&args, &base_root, &base_root);
    let expected: &Value = &cli["json_output"];
    assert_eq!(
        outcome.status,
        expected["status"].as_i64().expect("status is a number") as i32
    );
    assert_eq!(
        outcome.stderr,
        expected["stderr"].as_str().expect("stderr is text")
    );
    let expected_stdout: &str = expected["stdout"].as_str().expect("stdout is text");
    let expected_lines: Vec<&str> = expected_stdout.lines().collect();
    let actual_lines: Vec<&str> = outcome.stdout.lines().collect();
    assert_eq!(actual_lines.len(), expected_lines.len());
    for (at, line) in actual_lines.iter().enumerate() {
        if at + 1 == actual_lines.len() {
            assert_eq!(
                *line,
                format!("the whole reading as data: {}", json_path.display()),
                "json summary line"
            );
            continue;
        }
        assert_eq!(*line, expected_lines[at], "json stdout line {at}");
    }
    let expected_json: &str = expected["written"].as_str().expect("written JSON is text");
    let actual_json: String =
        std::fs::read_to_string(&json_path).expect("json output file is readable");
    assert_eq!(
        actual_json.as_bytes(),
        expected_json.as_bytes(),
        "json output bytes"
    );
}
