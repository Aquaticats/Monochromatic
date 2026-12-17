//! What:
//! The `check` and `explain` command lines:
//! output shape,
//! exit codes,
//! mistake memory and notifications.
//! Why:
//! The hook depends on the two output lines and on every failure meaning the line runs as typed.

mod common;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Output;
use std::time::Duration;
use std::time::Instant;

fn owner_warn_rule() -> &'static str {
    return r#"{"rules":[{"name":"atop-without-sudo","when":"^atop(?:\\s|$)","warn":"atop needs sudo","hold":true}]}"#;
}

#[test]
fn check_prints_run_or_hold_then_the_line() {
    let output: Output = common::run_cli(&["check", "--shell=bash"], "echo hi", &[], &[]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(common::stdout_text(&output), "run\necho hi\n");
    assert!(common::stderr_text(&output).is_empty());
    let held: Output = common::run_cli(
        &["check", "--shell=fish"],
        "atop",
        &[("r.jsonc", owner_warn_rule())],
        &[],
    );
    assert_eq!(held.status.code(), Some(0));
    assert_eq!(common::stdout_text(&held), "hold\natop\n");
    let stderr: String = common::stderr_text(&held);
    assert!(stderr.contains("atop-without-sudo"), "{stderr}");
    assert!(stderr.contains("atop needs sudo"), "{stderr}");
}

#[test]
fn a_hold_only_rule_says_which_rule_held_the_line() {
    let rules = r#"{"rules":[{"name":"quiet-hold","when":"^atop(?:\\s|$)","hold":true}]}"#;
    let output: Output = common::run_cli(
        &["check", "--shell=bash"],
        "atop",
        &[("r.jsonc", rules)],
        &[],
    );
    assert_eq!(common::stdout_text(&output), "hold\natop\n");
    let stderr: String = common::stderr_text(&output);
    assert!(stderr.contains("quiet-hold"), "{stderr}");
    assert!(stderr.contains("held the line"), "{stderr}");
}

#[test]
fn explain_prints_matched_rules_joined_patterns_and_actions() {
    let rules = r#"{"strings":{"p":"^npm"},"rules":[{"name":"npm-to-pnpm","when":{"concat":[{ "string": "p" },"(?:\\s|$)"]},"rewrite":{"replace":{"string":"p"},"with":"pnpm"}}]}"#;
    let output: Output = common::run_cli(
        &["explain", "--shell=bash"],
        "npm i",
        &[("r.jsonc", rules)],
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
    let stdout: String = common::stdout_text(&output);
    assert!(stdout.contains("rule npm-to-pnpm on command:"), "{stdout}");
    assert!(stdout.contains("pattern: ^npm(?:\\s|$)"), "{stdout}");
    assert!(
        stdout.contains("action: rewrite: replace \"^npm\" with \"pnpm\""),
        "{stdout}"
    );
    assert!(stdout.contains("final line: pnpm i"), "{stdout}");
    assert!(stdout.contains("hold: no"), "{stdout}");
}

#[test]
fn help_version_and_bad_usage_follow_the_exit_code_rules() {
    let help: Output = common::run_cli(&["--help"], "", &[], &[]);
    assert_eq!(help.status.code(), Some(0));
    let help_text: String = common::stdout_text(&help);
    assert!(help_text.contains("check"), "{help_text}");
    assert!(help_text.contains("explain"), "{help_text}");
    let check_help: Output = common::run_cli(&["check", "--help"], "", &[], &[]);
    assert_eq!(check_help.status.code(), Some(0));
    assert!(common::stdout_text(&check_help).contains("--shell"));
    let version: Output = common::run_cli(&["--version"], "", &[], &[]);
    assert_eq!(version.status.code(), Some(0));
    assert!(common::stdout_text(&version).contains(env!("CARGO_PKG_VERSION")));
    let missing_shell: Output = common::run_cli(&["check"], "", &[], &[]);
    assert_eq!(missing_shell.status.code(), Some(2));
    assert!(common::stdout_text(&missing_shell).is_empty());
    assert!(common::stderr_text(&missing_shell).contains("Usage:"));
    let bad_shell: Output = common::run_cli(&["check", "--shell=ksh"], "", &[], &[]);
    assert_eq!(bad_shell.status.code(), Some(2));
    assert!(common::stdout_text(&bad_shell).is_empty());
    assert!(common::stderr_text(&bad_shell).contains("--shell"));
}

#[test]
fn a_mistake_is_reported_once_per_shell_and_again_when_its_file_changes() {
    let good = r#"{"rules":[{"name":"npm","when":"^npm(?:\\s|$)","rewrite":{"replace":"^npm","with":"pnpm"}}]}"#;
    let home: tempfile::TempDir = common::scratch();
    let folder: PathBuf = home
        .path()
        .join("config")
        .join("monochromatic-dev")
        .join("before-enter");
    fs::create_dir_all(&folder).expect("make rule folder");
    fs::write(folder.join("a-broken.jsonc"), "{not json").expect("write broken");
    fs::write(folder.join("b-good.jsonc"), good).expect("write good");
    let first: Output = common::run_cli_in_home(
        &["check", "--shell=bash"],
        "npm i --secret-token",
        home.path(),
        &[],
    );
    assert_eq!(first.status.code(), Some(0));
    assert_eq!(common::stdout_text(&first), "run\npnpm i --secret-token\n");
    let first_stderr: String = common::stderr_text(&first);
    assert!(first_stderr.contains("a-broken.jsonc"), "{first_stderr}");
    assert!(first_stderr.contains("not valid .jsonc"), "{first_stderr}");
    let second: Output =
        common::run_cli_in_home(&["check", "--shell=bash"], "npm i", home.path(), &[]);
    assert_eq!(common::stderr_text(&second), "");
    let zsh: Output = common::run_cli_in_home(&["check", "--shell=zsh"], "npm i", home.path(), &[]);
    assert!(common::stderr_text(&zsh).contains("a-broken.jsonc"));
    fs::write(folder.join("a-broken.jsonc"), "{different bad").expect("change broken file");
    let changed: Output =
        common::run_cli_in_home(&["check", "--shell=bash"], "npm i", home.path(), &[]);
    assert!(common::stderr_text(&changed).contains("a-broken.jsonc"));
    for entry_result in fs::read_dir(home.path().join("state")).expect("read state") {
        let entry = entry_result.expect("state entry");
        if entry.path().is_file() {
            let text: String = fs::read_to_string(entry.path()).expect("read state file");
            assert!(!text.contains("secret-token"), "typed line was stored");
        }
    }
}

#[test]
fn exported_before_enter_off_turns_the_tool_off() {
    let output: Output = common::run_cli(
        &["check", "--shell=bash"],
        "atop",
        &[("r.jsonc", owner_warn_rule())],
        &[("BEFORE_ENTER", "off")],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(common::stdout_text(&output), "run\natop\n");
    assert!(common::stderr_text(&output).is_empty());
}

#[test]
fn notify_starts_notify_send_without_waiting_for_it() {
    let rules =
        r#"{"rules":[{"name":"notifier","when":"^echo(?:\\s|$)","warn":"look up","notify":true}]}"#;
    let (home, _folder): (tempfile::TempDir, PathBuf) =
        common::home_with_rules(&[("r.jsonc", rules)]);
    let bin: PathBuf = home.path().join("bin");
    fs::create_dir_all(&bin).expect("make bin");
    let marker: PathBuf = home.path().join("notified");
    let script: PathBuf = bin.join("notify-send");
    fs::write(
        &script,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"{}\"\n",
            marker.display()
        ),
    )
    .expect("write notify-send");
    let mut permissions = fs::metadata(&script).expect("stat script").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script, permissions).expect("make executable");
    let path_value: String = format!("{}:/usr/bin:/bin", bin.display());
    let output: Output = common::run_cli_in_home(
        &["check", "--shell=bash"],
        "echo hi",
        home.path(),
        &[("PATH", &path_value)],
    );
    assert_eq!(output.status.code(), Some(0));
    assert!(common::stderr_text(&output).contains("look up"));
    let deadline = Instant::now() + Duration::from_secs(2);
    while Instant::now() < deadline && !marker.exists() {
        std::thread::sleep(Duration::from_millis(20));
    }
    let notified: String = fs::read_to_string(&marker).expect("notification ran");
    assert!(notified.contains("--app-name=before-enter"), "{notified}");
    assert!(notified.contains("notifier"), "{notified}");
    assert!(notified.contains("look up"), "{notified}");
}

#[test]
fn a_condition_sees_an_exported_variable() {
    let rules = r#"{"rules":[{"name":"exported","when":{"env":"MY_EXPORT","matches":"^yes$"},"rewrite":{"replace":"^echo","with":"say"}}]}"#;
    let with_export: Output = common::run_cli(
        &["check", "--shell=bash"],
        "echo hi",
        &[("r.jsonc", rules)],
        &[("MY_EXPORT", "yes")],
    );
    assert_eq!(common::stdout_text(&with_export), "run\nsay hi\n");
    let without_export: Output = common::run_cli(
        &["check", "--shell=bash"],
        "echo hi",
        &[("r.jsonc", rules)],
        &[],
    );
    assert_eq!(common::stdout_text(&without_export), "run\necho hi\n");
}

#[test]
fn missing_home_is_an_operation_failure() {
    let output: Output = std::process::Command::new(env!("CARGO_BIN_EXE_before-enter"))
        .args(["check", "--shell=bash"])
        .env_remove("HOME")
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("XDG_STATE_HOME")
        .env_remove("BEFORE_ENTER")
        .stdin(std::process::Stdio::null())
        .output()
        .expect("run before-enter");
    assert_eq!(output.status.code(), Some(1));
    assert!(common::stdout_text(&output).is_empty());
    assert!(common::stderr_text(&output).contains("HOME"));
}
