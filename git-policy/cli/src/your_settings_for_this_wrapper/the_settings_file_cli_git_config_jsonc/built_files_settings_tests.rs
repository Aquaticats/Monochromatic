//! Controls of the `builtFiles` configuration section.

use super::{
    BuiltFileEntry,
    compile_pattern,
    parse_built_files,
    pattern_matches,
};
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::turning_settings_text_into_typed_settings::parse_config;
use monochromatic_jsonc_edit::parse_jsonc;

#[test]
fn the_repository_configuration_can_list_built_files_and_their_tasks() {
    let config = parse_config(
        r#"{ "builtFiles": [
          { "pattern": "package/claude-code-plugin/demo/bundle/**", "task": "//package/claude-code-plugin/demo:build" },
          { "pattern": "dist/final/node/**", "task": "//package/demo:build" }
        ] }"#,
    )
    .expect("a builtFiles section");
    assert_eq!(
        config.built_files,
        vec![
            BuiltFileEntry {
                pattern: String::from("package/claude-code-plugin/demo/bundle/**"),
                task: String::from("//package/claude-code-plugin/demo:build"),
            },
            BuiltFileEntry {
                pattern: String::from("dist/final/node/**"),
                task: String::from("//package/demo:build"),
            },
        ]
    );
}

#[test]
fn a_missing_section_lists_no_built_files() {
    let config = parse_config("{}").expect("defaults");
    assert!(config.built_files.is_empty());
}

#[test]
fn a_built_file_pattern_matches_its_files_and_nothing_outside() {
    let matcher = compile_pattern("package/demo/bundle/**").expect("pattern compiles");
    assert!(pattern_matches(
        &matcher,
        "package/demo/bundle/node/index.mjs"
    ));
    assert!(!pattern_matches(&matcher, "package/demo/src/index.ts"));
    assert!(!pattern_matches(&matcher, "package/other/bundle/index.mjs"));
}

#[test]
fn every_malformed_built_files_value_is_rejected_by_key() {
    let cases: &[(&str, &str)] = &[
        (
            r#"{ "builtFiles": {} }"#,
            "Configuration key builtFiles must be an array of built-file entries, found an object.",
        ),
        (
            r#"{ "builtFiles": [ "x" ] }"#,
            "Configuration key builtFiles[0] must be an object with pattern and task, found a string.",
        ),
        (
            r#"{ "builtFiles": [ { "pattern": "a/**" } ] }"#,
            "Configuration key builtFiles[0] names no task.",
        ),
        (
            r#"{ "builtFiles": [ { "task": "//a:build" } ] }"#,
            "Configuration key builtFiles[0] names no pattern.",
        ),
        (
            r#"{ "builtFiles": [ { "pattern": "", "task": "//a:build" } ] }"#,
            "Configuration key builtFiles[0].pattern must not be empty.",
        ),
        (
            r#"{ "builtFiles": [ { "pattern": "a/**", "task": "" } ] }"#,
            "Configuration key builtFiles[0].task must not be empty.",
        ),
        (
            r#"{ "builtFiles": [ { "pattern": "!a/**", "task": "//a:build" } ] }"#,
            "Configuration key builtFiles[0].pattern must name built files, not a negated ignore pattern: \"!a/**\".",
        ),
        (
            r#"{ "builtFiles": [ { "pattern": "a/**", "task": "//a:build", "other": 1 } ] }"#,
            "Unknown configuration key: builtFiles[0].other. The accepted keys under one builtFiles entry are pattern, task.",
        ),
        (
            r#"{ "builtFiles": [ { "pattern": "a/**", "task": "//a:build" }, { "pattern": "a/**", "task": "//b:build" } ] }"#,
            "Configuration key builtFiles[1].pattern repeats the pattern \"a/**\".",
        ),
        (
            r#"{ "builtFiles": [ { "pattern": 1, "task": "//a:build" } ] }"#,
            "Configuration key builtFiles[0].pattern must be a string, found a number.",
        ),
    ];
    for (text, expected) in cases {
        let error = parse_config(text).expect_err(text);
        assert_eq!(error.message, *expected);
    }
}

#[test]
fn a_pattern_parse_failure_names_the_entry_and_key() {
    let document = parse_jsonc(r#"["a"]"#).expect("JSON");
    assert!(parse_built_files(&document).is_err());
}
