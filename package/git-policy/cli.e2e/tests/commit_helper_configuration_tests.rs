pub mod commit_helper_fixture_runner;

use commit_helper_fixture_runner::{
    configuration_fixture,
    fresh_scratch,
    install_binaries,
    installation_fixture,
    string_list,
};
use git_policy_cli_e2e::commit_helper_editor_attempt::editor_options;
use git_policy_cli_e2e::commit_helper_hook_program::{
    HOLDING_EDITOR_FILE_NAME,
    HOOK_PROGRAM_FILE_NAME,
    HookEvent,
    SCRIPTED_EDITOR_FILE_NAME,
    config_hook_arguments,
    config_hook_name,
    hook_disable_arguments,
};
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

fn events_from_words(words: &[String]) -> Vec<HookEvent> {
    return words
        .iter()
        .map(|word| return HookEvent::from_word(word).expect("a captured hook event word is known"))
        .collect();
}

#[test]
fn hook_config_names_and_argument_rows_match_captured_vectors() {
    let root: Value = configuration_fixture();
    let accepted: &Vec<Value> = root["configHookName"]["accepted"]
        .as_array()
        .expect("accepted hook names");
    for row in accepted {
        let event: &str = row["event"].as_str().expect("event word");
        let expected: &str = row["result"].as_str().expect("named hook");
        assert_eq!(config_hook_name(event), expected);
        let typed = HookEvent::from_word(event).expect("accepted word is typed");
        assert_eq!(typed.word(), event);
        assert_eq!(config_hook_name(typed.word()), expected);
    }
    let passthrough: &Vec<Value> = root["configHookName"]["runtimePassthrough"]
        .as_array()
        .expect("runtime passthrough rows");
    for row in passthrough {
        let word: &str = row["event"].as_str().expect("runtime word");
        let expected: &str = row["result"].as_str().expect("formatted name");
        assert_eq!(config_hook_name(word), expected);
        assert_eq!(HookEvent::from_word(word), None);
    }
    for row in root["hookDisableArguments"]["rows"]
        .as_array()
        .expect("disable rows")
    {
        let events: Vec<String> = string_list(&row["events"]);
        let typed: Vec<HookEvent> = events_from_words(&events);
        assert_eq!(hook_disable_arguments(&typed), string_list(&row["args"]));
    }
    for row in root["configHookArguments"]["rows"]
        .as_array()
        .expect("config rows")
    {
        let events: Vec<String> = string_list(&row["events"]);
        let typed: Vec<HookEvent> = events_from_words(&events);
        let program: &str = row["hookProgram"].as_str().expect("hook program");
        let expected: Vec<Vec<String>> = row["arguments"]
            .as_array()
            .expect("argument rows")
            .iter()
            .map(string_list)
            .collect();
        assert_eq!(
            config_hook_arguments(Path::new(program), &typed),
            expected
        );
    }
    assert_eq!(
        HookEvent::ALL.map(HookEvent::word),
        [
            "pre-commit",
            "prepare-commit-msg",
            "commit-msg",
            "post-commit"
        ]
    );
}

#[test]
fn editor_options_match_captured_trailer_rows() {
    let root: Value = configuration_fixture();
    for row in root["editorOptions"]["rows"]
        .as_array()
        .expect("editor option rows")
    {
        let program: String = row["scriptedEditorProgram"]
            .as_str()
            .expect("scripted editor program")
            .to_owned();
        let trailer: bool = row["trailer"].as_bool().expect("trailer flag");
        let options = editor_options(Path::new(&program), trailer);
        let expected = &row["result"];
        assert_eq!(options.extra_arguments, string_list(&expected["extraArgs"]));
        let expected_environment = expected["env"]
            .as_object()
            .expect("captured environment is an object");
        assert_eq!(options.environment.len(), expected_environment.len());
        assert_eq!(options.environment[0].0, "GIT_EDITOR");
        assert_eq!(options.environment[0].1.to_string_lossy(), program);
        assert_eq!(
            options.environment[0].1.to_string_lossy(),
            expected_environment["GIT_EDITOR"]
                .as_str()
                .expect("GIT_EDITOR captured value")
        );
        match expected_environment.get("E2E_EDITOR_TRAILER") {
            Some(value) => {
                assert_eq!(options.environment.len(), 2);
                assert_eq!(options.environment[1].0, "E2E_EDITOR_TRAILER");
                assert_eq!(
                    options.environment[1].1.to_string_lossy(),
                    value.as_str().expect("trailer captured value")
                );
            }
            None => assert_eq!(options.environment.len(), 1),
        }
    }
}

#[test]
fn installed_program_names_modes_and_layout_match_capture() {
    let root: Value = installation_fixture();
    let expected_names: Vec<String> = root["installed"]
        .as_array()
        .expect("installed files")
        .iter()
        .map(|row| {
            return row["name"].as_str().expect("installed name").to_owned();
        })
        .collect();
    assert_eq!(
        expected_names,
        [
            "e2e-hook.cjs",
            "holding-editor.cjs",
            "scripted-editor.cjs"
        ]
    );
    let mut captured_mode: Option<u32> = None;
    for row in root["installed"].as_array().expect("installed files") {
        let mode_text: &str = row["mode"].as_str().expect("captured mode text");
        let mode: u32 = u32::from_str_radix(mode_text, 8).expect("captured mode is octal");
        assert_eq!(captured_mode.unwrap_or(mode), mode);
        captured_mode = Some(mode);
        assert_eq!(row["isFile"].as_bool(), Some(true));
    }
    let expected_mode: u32 = captured_mode.expect("a captured installed mode exists");
    assert_eq!(root["names"]["hook"].as_str(), Some("tools/e2e-hook.cjs"));
    assert_eq!(
        root["names"]["editor"].as_str(),
        Some("tools/holding-editor.cjs")
    );
    assert_eq!(
        root["names"]["scriptedEditor"].as_str(),
        Some("tools/scripted-editor.cjs")
    );
    let scratch = fresh_scratch("commit-helper-install-");
    let tools: std::path::PathBuf = scratch.path().join("tools");
    let installed = install_binaries(&tools);
    assert_eq!(
        installed.hook.file_name().and_then(|name| return name.to_str()),
        Some(HOOK_PROGRAM_FILE_NAME)
    );
    assert_eq!(
        installed
            .holding_editor
            .file_name()
            .and_then(|name| return name.to_str()),
        Some(HOLDING_EDITOR_FILE_NAME)
    );
    assert_eq!(
        installed
            .scripted_editor
            .file_name()
            .and_then(|name| return name.to_str()),
        Some(SCRIPTED_EDITOR_FILE_NAME)
    );
    for path in [
        &installed.hook,
        &installed.holding_editor,
        &installed.scripted_editor,
    ] {
        assert!(path.is_absolute());
        let metadata = fs::metadata(path).expect("an installed program exists");
        assert!(metadata.is_file());
        assert_eq!(metadata.permissions().mode() & 0o777, expected_mode);
    }
    let second_scratch = fresh_scratch("commit-helper-install-again-");
    let second = install_binaries(&second_scratch.path().join("tools"));
    for (left, right) in [
        (&installed.hook, &second.hook),
        (&installed.holding_editor, &second.holding_editor),
        (&installed.scripted_editor, &second.scripted_editor),
    ] {
        let left_bytes = fs::read(left).expect("installed program bytes");
        let right_bytes = fs::read(right).expect("second installed program bytes");
        assert_eq!(left_bytes, right_bytes);
    }
}
