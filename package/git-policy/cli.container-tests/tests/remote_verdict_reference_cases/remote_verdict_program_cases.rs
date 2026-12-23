//! Replay of the program fixture group.

use std::fs;
use std::path::Path;

use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_program::{
    GATE_SCRATCH_ROOT,
    scratch_folder_of,
};
use git_policy_cli_container_tests::remote_verdict_script_constants::RENTED_MACHINE_ROOT;
use serde_json::Value;

use crate::remote_verdict_support::{
    scratch_dir,
    strings,
};

fn text(value: &Value, key: &str) -> String {
    return value[key].as_str().expect("string field").to_string();
}

fn replay_program(input: &Value, expected: &Value, operation: &str) {
    match operation {
        "scratchFolderOf" => {
            let scratch = scratch_dir("program");
            let base_relative: String = text(input, "baseRelative");
            let base: std::path::PathBuf = scratch.path().join(base_relative.as_str());
            if expected.get("refused").is_some() {
                assert_eq!(expected["refused"].as_bool(), Some(true));
                if let Some(parent) = base.parent() {
                    fs::create_dir_all(parent).expect("parent exists");
                }
                fs::write(&base, "not a folder\n").expect("blocked file is written");
                let refused = scratch_folder_of(Some(base.as_path()));
                let error: RemoteVerdictError = refused.expect_err("file base is refused");
                assert_eq!(expected["errorName"].as_str(), Some(error.name()));
                return;
            }
            if expected.get("foldersDiffer").is_some() {
                let first = scratch_folder_of(Some(base.as_path())).expect("first folder");
                let second = scratch_folder_of(Some(base.as_path())).expect("second folder");
                assert_eq!(
                    first.parent().expect("first parent").to_path_buf(),
                    base
                );
                assert_eq!(
                    second.parent().expect("second parent").to_path_buf(),
                    base
                );
                let first_name: String = first
                    .file_name()
                    .expect("first name")
                    .to_string_lossy()
                    .into_owned();
                let second_name: String = second
                    .file_name()
                    .expect("second name")
                    .to_string_lossy()
                    .into_owned();
                assert_eq!(
                    expected["firstStartsWithRun"].as_bool(),
                    Some(first_name.starts_with("run-"))
                );
                assert_eq!(
                    expected["secondStartsWithRun"].as_bool(),
                    Some(second_name.starts_with("run-"))
                );
                assert_eq!(expected["firstDirectory"].as_bool(), Some(first.is_dir()));
                assert_eq!(expected["secondDirectory"].as_bool(), Some(second.is_dir()));
                assert_eq!(
                    expected["foldersDiffer"].as_bool(),
                    Some(first != second)
                );
                let first_parent = first
                    .parent()
                    .expect("first parent")
                    .strip_prefix(scratch.path())
                    .expect("under scratch")
                    .to_string_lossy()
                    .into_owned();
                assert_eq!(
                    expected["firstParent"].as_str(),
                    Some(first_parent.as_str())
                );
                let second_parent = second
                    .parent()
                    .expect("second parent")
                    .strip_prefix(scratch.path())
                    .expect("under scratch")
                    .to_string_lossy()
                    .into_owned();
                assert_eq!(
                    expected["secondParent"].as_str(),
                    Some(second_parent.as_str())
                );
                return;
            }
            let nested = scratch_folder_of(Some(base.as_path())).expect("nested folder");
            let name: String = nested
                .file_name()
                .expect("nested name")
                .to_string_lossy()
                .into_owned();
            assert_eq!(
                expected["startsWithRun"].as_bool(),
                Some(name.starts_with("run-"))
            );
            assert_eq!(expected["directory"].as_bool(), Some(nested.is_dir()));
            let parent = nested
                .parent()
                .expect("nested parent")
                .strip_prefix(scratch.path())
                .expect("under scratch")
                .to_string_lossy()
                .into_owned();
            assert_eq!(expected["parent"].as_str(), Some(parent.as_str()));
        }
        "sourceGuard" => {
            let source_path: std::path::PathBuf =
                Path::new(env!("CARGO_MANIFEST_DIR")).join("src/remote_verdict_program.rs");
            let source: String =
                fs::read_to_string(source_path).expect("program source is readable");
            let mut found: Vec<String> = Vec::new();
            for quote in ["'", "\"", "`"] {
                if source.contains(format!("{quote}node_modules").as_str()) {
                    found.push(quote.to_string());
                }
            }
            assert_eq!(found, strings(&expected["foundQuotes"]));
            assert!(
                GATE_SCRATCH_ROOT.starts_with(format!("{RENTED_MACHINE_ROOT}/").as_str())
            );
            assert!(!GATE_SCRATCH_ROOT.contains("node_modules"));
        }
        _other => panic!("unknown program operation {operation}"),
    }
}


/// Replay one program case,
/// answering whether it was handled.
pub fn replay(
    group: &str,
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    if group != "program" {
        return false;
    }
    replay_program(input, expected, operation);
    return true;
}
