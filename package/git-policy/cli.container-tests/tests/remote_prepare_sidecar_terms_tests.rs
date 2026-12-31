//! TypeScript sidecar-check unit-test terms,
//! checked in Rust.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::fuzz_options_inputs::SnapshotEntry;
use git_policy_cli_container_tests::remote_prepare_sidecar_check::{
    RENTED_SIDECAR_DIR,
    RentedAction,
    SIDECAR_CHECK_WORDS,
    action_after_cargo_lines_of,
    sidecar_check_lines_of,
};
use git_policy_cli_container_tests::remote_prepare_snapshot_entries::{
    rented_snapshot_entries,
    snapshot_entry_names,
};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("crate sits three folders below repository root")
        .to_path_buf();
}

fn target_words_of(
    text: &str,
    target: &str,
) -> Vec<String> {
    // The formatter puts each item of a long list on its own line; this puts the list back on one.
    let joined: String = text
        .replace(",\n    ]", "]")
        .replace("\n    ]", "]")
        .replace("\n        \"", " \"")
        .replace("\n        '", " '");
    let lines: Vec<&str> = joined.split('\n').collect();
    let name_line: String = format!("name=\"{target}\",");
    let at: usize = lines
        .iter()
        .position(|line| return line.trim() == name_line)
        .expect("target exists");
    let close: usize = lines
        .iter()
        .enumerate()
        .skip(at + 1)
        .find(|(_index, line)| return **line == ")")
        .map(|(index, _line)| return index)
        .unwrap_or(lines.len());
    let block: &[&str] = &lines[at..close];
    let runnable_line: &str = block
        .iter()
        .find(|line| return line.trim().starts_with("runnable="))
        .expect("runnable");
    let runnable: &str = runnable_line.split('"').nth(1).expect("runnable text");
    let program: String = match runnable {
        "//:cargo" => String::from("cargo"),
        "//:node" => String::from("node"),
        other => other.to_owned(),
    };
    let args_line: &str = block
        .iter()
        .find(|line| return line.trim().starts_with("args="))
        .expect("args");
    let raw_args: &str = args_line
        .split_once("args=")
        .expect("args= prefix")
        .1
        .trim();
    let args_text: &str = match raw_args.strip_suffix(',') {
        Some(stripped) => stripped,
        None => raw_args,
    };
    let parsed: Value = serde_json::from_str(args_text).expect("args list JSON");
    let mut words: Vec<String> = vec![program];
    for item in parsed.as_array().expect("args array") {
        words.push(item.as_str().expect("arg text").to_owned());
    }
    return words;
}

#[test]
fn sidecar_words_and_action_lines_match_the_flag_terms() {
    let root: PathBuf = repository_root();
    let build_text: String =
        fs::read_to_string(root.join("package/git-policy/cli.fuzz/BUILD")).expect("sidecar BUILD");
    let target_words: Vec<String> = target_words_of(build_text.as_str(), "_lint.types_step_0");
    assert_eq!(target_words, SIDECAR_CHECK_WORDS.to_vec());
    let lines: Vec<String> = sidecar_check_lines_of();
    assert_eq!(lines[0], format!("cd '{}'", RENTED_SIDECAR_DIR));
    assert_eq!(lines[1], "cargo fetch --locked");
    assert_eq!(
        lines[2],
        "'cargo' 'check' '--all-targets' '--locked' '--offline'"
    );
    assert_eq!(action_after_cargo_lines_of(RentedAction::Check), lines);
    for action in [
        RentedAction::Clippy,
        RentedAction::Test,
        RentedAction::TestBinary,
    ] {
        assert!(action_after_cargo_lines_of(action).is_empty());
    }
}

#[test]
fn sidecar_entries_and_manifest_match_the_snapshot_terms() {
    let root: PathBuf = repository_root();
    let entries: Vec<SnapshotEntry> =
        rented_snapshot_entries(root.as_path()).expect("rented entries");
    let names: Vec<String> =
        snapshot_entry_names(root.as_path(), entries.as_slice()).expect("entry names");
    let wanted: [&str; 6] = [
        "package/git-policy/cli.fuzz/Cargo.lock",
        "package/git-policy/cli.fuzz/Cargo.toml",
        "package/git-policy/cli.fuzz/examples",
        "package/git-policy/cli.fuzz/fuzz_targets",
        "package/git-policy/cli.fuzz/seed",
        "package/git-policy/cli.fuzz/src",
    ];
    for name in wanted {
        assert!(names.contains(&name.to_owned()), "snapshot names {name}");
        assert!(Path::new(&root).join(name).exists(), "{name} exists");
    }
    assert!(names.contains(&String::from("package/git-policy/cli.fuzz/Cargo.toml")));
    let manifest_text: String =
        fs::read_to_string(root.join("package/git-policy/cli.fuzz/Cargo.toml"))
            .expect("sidecar manifest");
    assert!(manifest_text.contains("monochromatic-git-policy-cli = { path = \"../cli\""));
}
