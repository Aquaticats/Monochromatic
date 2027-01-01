//! Test-only replay of the captured printer and folder-report cases.

use crate::source_move_sweep_support_command::folder_report_of;
use crate::source_move_sweep_support_fixture::fixture_root;
use crate::source_move_sweep_support_fixture::materialize_base;
use crate::source_move_sweep_support_fixture::read_json;
use crate::source_move_sweep_support_report::TestMoveReport;
use crate::source_move_sweep_support_report_parse::parse_move_report;
use git_policy_cli_container_tests::source_move_sweep_boundary::LayoutNames;
use git_policy_cli_container_tests::source_move_sweep_boundary::LayoutRequest;
use git_policy_cli_container_tests::source_move_sweep_file_report::MovedFolderReport;
use git_policy_cli_container_tests::source_move_sweep_file_report::print_source_file_report;
use git_policy_cli_container_tests::source_move_sweep_folder_report::print_source_folder_report;
use git_policy_cli_container_tests::source_move_sweep_options::SweepWords;
use git_policy_cli_container_tests::source_move_sweep_printing::SweepPrintInput;
use git_policy_cli_container_tests::source_move_sweep_printing::print_sweep;
use git_policy_cli_container_tests::source_move_sweep_printing::print_the_stops;
use git_policy_cli_container_tests::source_move_sweep_printing::the_run_failed;
use git_policy_cli_container_tests::source_move_sweep_reading::read_the_sweep;
use git_policy_cli_container_tests::source_move_sweep_walk::AFolderAtItsTarget;
use git_policy_cli_container_tests::source_move_sweep_walk::AttemptedFolder;
use git_policy_cli_container_tests::source_move_sweep_walk::TheStop;
use serde_json::Value;

fn strings_of(value: &Value) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            texts.push(item.as_str().unwrap_or("").to_string());
        }
    }
    return texts;
}

fn stops_of(value: &Value) -> Vec<TheStop> {
    let mut stops: Vec<TheStop> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            stops.push(TheStop {
                folder: item
                    .get("folder")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                message: item
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            });
        }
    }
    return stops;
}

fn already_of(value: &Value) -> Vec<AFolderAtItsTarget> {
    let mut already: Vec<AFolderAtItsTarget> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            already.push(AFolderAtItsTarget {
                folder: item
                    .get("folder")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                files: usize::try_from(item.get("files").and_then(Value::as_u64).unwrap_or(0))
                    .unwrap_or(0),
            });
        }
    }
    return already;
}

fn attempted_of(value: &Value) -> Vec<AttemptedFolder<TestMoveReport>> {
    let mut attempts: Vec<AttemptedFolder<TestMoveReport>> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            attempts.push(AttemptedFolder {
                folder: item
                    .get("folder")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                report: parse_move_report(item.get("report").unwrap_or(&Value::Null)),
            });
        }
    }
    return attempts;
}

fn moved_of(value: &Value) -> Vec<MovedFolderReport<TestMoveReport>> {
    let mut moved: Vec<MovedFolderReport<TestMoveReport>> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            moved.push(MovedFolderReport {
                folder: item
                    .get("folder")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                report: parse_move_report(item.get("report").unwrap_or(&Value::Null)),
            });
        }
    }
    return moved;
}

fn text_of(bytes: Vec<u8>) -> String {
    return String::from_utf8(bytes).expect("printed output is UTF-8");
}

fn run_print_case(case: &Value) {
    let name: &str = case
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("unnamed");
    let operation: &str = case
        .get("operation")
        .and_then(Value::as_str)
        .expect("print operation");
    let input: &Value = case.get("input").unwrap_or(&Value::Null);
    let expected: &Value = case.get("expected").unwrap_or(&Value::Null);
    match operation {
        "printSourceFileReport" => {
            let moved = moved_of(input.get("moved").unwrap_or(&Value::Null));
            let nothing: Vec<String> =
                strings_of(input.get("nothingToMove").unwrap_or(&Value::Null));
            let dry_run: bool = input
                .get("dryRun")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let mut out: Vec<u8> = Vec::new();
            print_source_file_report(&moved, &nothing, dry_run, &mut out)
                .expect("file report writes");
            let actual = serde_json::Value::Object({
                let mut map = serde_json::Map::new();
                let _prior_stdout = map.insert("stdout".to_string(), Value::String(text_of(out)));
                let _prior_stderr = map.insert("stderr".to_string(), Value::String(String::new()));
                map
            });
            assert_eq!(&actual, expected, "print case {name} differs");
        }
        "printSweepAndStops" => {
            let attempted = attempted_of(input.get("attempted").unwrap_or(&Value::Null));
            let missing: Vec<String> = strings_of(input.get("missing").unwrap_or(&Value::Null));
            let left: Vec<String> = strings_of(input.get("left").unwrap_or(&Value::Null));
            let stops = stops_of(input.get("stops").unwrap_or(&Value::Null));
            let refused = stops_of(input.get("refusedFolders").unwrap_or(&Value::Null));
            let already = already_of(input.get("already").unwrap_or(&Value::Null));
            let unnamed: Vec<String> = strings_of(input.get("unnamed").unwrap_or(&Value::Null));
            let dry_run: bool = input
                .get("dryRun")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let mut out: Vec<u8> = Vec::new();
            let mut err: Vec<u8> = Vec::new();
            let print_input = SweepPrintInput {
                attempted: attempted.as_slice(),
                missing: missing.as_slice(),
                left: left.as_slice(),
                stops: stops.as_slice(),
                refused_folders: refused.as_slice(),
                already: already.as_slice(),
                unnamed: unnamed.as_slice(),
                dry_run,
            };
            print_sweep(&print_input, &mut out).expect("sweep report writes");
            print_the_stops(stops.as_slice(), &mut err).expect("stop lines write");
            let actual = serde_json::Value::Object({
                let mut map = serde_json::Map::new();
                let _prior_stdout = map.insert("stdout".to_string(), Value::String(text_of(out)));
                let _prior_stderr = map.insert("stderr".to_string(), Value::String(text_of(err)));
                map
            });
            assert_eq!(&actual, expected, "print case {name} differs");
        }
        "theRunFailed" => {
            let stops = stops_of(input.get("stops").unwrap_or(&Value::Null));
            let refused = stops_of(input.get("refusedFolders").unwrap_or(&Value::Null));
            let unnamed: Vec<String> = strings_of(input.get("unnamed").unwrap_or(&Value::Null));
            let failed: bool =
                the_run_failed(stops.as_slice(), refused.as_slice(), unnamed.as_slice());
            assert_eq!(&Value::Bool(failed), expected, "print case {name} differs");
        }
        _other => panic!("unknown print operation {operation}"),
    }
}

pub fn run_print_named(name: &str) {
    let cases_path = fixture_root().join("cases/print-cases.json");
    let corpus: Value = read_json(&cases_path);
    let cases: &Vec<Value> = corpus
        .get("cases")
        .and_then(Value::as_array)
        .expect("print cases list");
    let mut found: Option<&Value> = None;
    for case in cases {
        if case.get("name").and_then(Value::as_str) == Some(name) {
            found = Some(case);
            break;
        }
    }
    let case: &Value = found.unwrap_or_else(|| panic!("print case {name} is present"));
    run_print_case(case);
}

pub fn assert_folder_report_case(case_name: &str) {
    let report: TestMoveReport = folder_report_of(case_name)
        .unwrap_or_else(|| panic!("folder case {case_name} has a report"));
    let case_path = fixture_root()
        .join("cases")
        .join(case_name)
        .join("case.json");
    let case: Value = read_json(&case_path);
    let expected_stdout: &str = case
        .get("expected")
        .and_then(|expected| return expected.get("stdout"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let mut out: Vec<u8> = Vec::new();
    print_source_folder_report(&report, &mut out).expect("folder report writes");
    assert_eq!(
        text_of(out),
        expected_stdout,
        "folder report case {case_name} differs"
    );
}

pub fn assert_missing_group_warning() {
    let temp = materialize_base("main");
    let group_path = temp.path().join("the-group-of-each-target-folder.json");
    std::fs::remove_file(&group_path).expect("fixture group file is removed");
    let root_text: String = temp.path().to_string_lossy().into_owned();
    let words = SweepWords {
        crate_root: root_text.clone(),
        repository_root: root_text.clone(),
        data: temp.path().join("data.json").to_string_lossy().into_owned(),
        decided: temp.path().join("decided").to_string_lossy().into_owned(),
        target_tree_files: temp
            .path()
            .join("target-tree.md")
            .to_string_lossy()
            .into_owned(),
        lifts: Some(
            temp.path()
                .join("lifts.json")
                .to_string_lossy()
                .into_owned(),
        ),
        group: None,
        beside_the_crate: Vec::new(),
        dry_run: true,
        check_command: None,
        message_prefix: "refactor".to_string(),
    };
    let mut read_layout = |_request: &LayoutRequest<'_>| -> Result<
        LayoutNames,
        git_policy_cli_container_tests::source_move_sweep_failure::SweepFailure,
    > {
        return Ok(LayoutNames {
            program_crate: "cli".to_string(),
            source_folder: "native".to_string(),
        });
    };
    let mut stderr: Vec<u8> = Vec::new();
    let reading = read_the_sweep(&words, &mut read_layout, &mut stderr)
        .expect("sweep reading without group file");
    assert!(!reading.ordered.is_empty(), "the sweep still reads folders");
    let default_group_path = temp
        .path()
        .join("layout-placement")
        .join("the-group-of-each-target-folder.json");
    let expected: String = format!(
        "native-move-every-source-folder: no group file stands at '{}', so this walk names each target as a folder of the source root and no shelf\n",
        default_group_path.to_string_lossy()
    );
    assert_eq!(text_of(stderr), expected);
}
