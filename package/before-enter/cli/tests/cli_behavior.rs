//! What:
//! The `check` and `explain` command lines:
//! output shape,
//! exit codes,
//! mistake memory and notifications.
//! Why:
//! The hook depends on the exact layout of the answer,
//! and on every failure meaning that the line runs as typed.

mod common;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// The tests write rule files,
/// change them,
/// and read what a stand-in program left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the file modes of Unix.
/// What:
/// `PermissionsExt` is a trait that adds the numeric modes of Unix,
/// such as `0o755`,
/// to the file permissions of the standard library.
/// Rust keeps it apart because Windows has no such modes.
/// Why:
/// The stand-in for `notify-send` has to be made executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The paths of rule folders and stand-in programs are put together here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the result of a finished program.
/// What:
/// `Output` is the exit code together with everything the program wrote to its two outputs.
/// They are bytes and not text,
/// because a program may print anything.
/// Why:
/// Every test compares the exact answer and the exit code of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it.
/// It never goes through a shell,
/// so no argument has to be quoted.
/// Why:
/// One test has to stop reading early,
/// which the shared helper never does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the choice of where a started program reads and writes.
/// What:
/// `Stdio` says for each of the three standard streams whether a started program shares ours,
/// talks to us through a pipe,
/// or gets none.
/// Why:
/// A pipe can be closed by the test while the program still writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// spawn(name, words, { stdio: 'ignore' }); // or 'pipe'
/// ```
use std::process::Stdio;

/// Import the length of time.
/// What:
/// `Duration` is a length of time with its unit built in,
/// so seconds cannot be taken for milliseconds.
/// Why:
/// The notification is started without waiting,
/// so the test gives it a limited time to show up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a plain number of milliseconds.
/// const limit = 3_000;
/// ```
use std::time::Duration;

/// Import the stopwatch.
/// What:
/// `Instant` is a moment on a clock that only runs forward,
/// also when the time of the computer is set back.
/// Its sibling `SystemTime` is the time of day.
/// Why:
/// Says when that time is over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const started = performance.now();
/// ```
use std::time::Instant;

fn owner_warn_rule() -> &'static str {
    return r#"{"rules":[{"name":"atop-without-sudo","when":"^atop(?:\\s|$)","warn":"atop needs sudo","hold":true}]}"#;
}

/// This is the whole agreement between the program and a hook.
#[test]
fn check_prints_a_word_then_the_messages_and_the_line() {
    let output: Output = common::run_cli(&["check", "--shell=bash"], "echo hi", &[], &[]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(common::stdout_text(&output), "run 0\necho hi\n");
    assert!(common::stderr_text(&output).is_empty());
    let held: Output = common::run_cli(
        &["check", "--shell=fish"],
        "atop",
        &[("r.jsonc", owner_warn_rule())],
        &[],
    );
    assert_eq!(held.status.code(), Some(0));
    assert_eq!(
        common::stdout_text(&held),
        "run 1\nbefore-enter: rule \"atop-without-sudo\": atop needs sudo\natop\n"
    );
    assert!(common::stderr_text(&held).is_empty());
}

/// A wrong count would make the hook run a piece of a message.
#[test]
fn a_message_of_several_lines_is_counted_by_its_lines() {
    let rules = r#"{"rules":[{"name":"long","when":"^atop(?:\\s|$)","warn":"first\nsecond"}]}"#;
    let output: Output = common::run_cli(
        &["check", "--shell=bash"],
        "atop",
        &[("r.jsonc", rules)],
        &[],
    );
    assert_eq!(
        common::stdout_text(&output),
        "run 2\nbefore-enter: rule \"long\": first\nsecond\natop\n"
    );
}

/// The earlier lines are still on the screen.
#[test]
fn only_the_newest_line_of_an_unfinished_command_is_shown_as_typed() {
    let rules = r#"{"rules":[{"name":"npm","when":"^npm(?:\\s|$)","rewrite":{"replace":"^npm","with":"pnpm"}}]}"#;
    let output: Output = common::run_cli(
        &["check", "--shell=bash", "--earlier-lines=1"],
        "for i in 1 2; do\nnpm i",
        &[("r.jsonc", rules)],
        &[],
    );
    assert_eq!(
        common::stdout_text(&output),
        "run 1\nbefore-enter: you typed: npm i\nfor i in 1 2; do\npnpm i\n"
    );
}

/// A hook for the wrong shell would print errors at every start.
#[test]
fn init_prints_a_hook_for_each_shell_and_refuses_another() {
    for shell in ["bash", "zsh", "fish"] {
        let output: Output = common::run_cli(&["init", shell], "", &[], &[]);
        assert_eq!(output.status.code(), Some(0));
        let hook: String = common::stdout_text(&output);
        assert!(
            hook.contains(&format!("before-enter check --shell={shell}")),
            "{hook}"
        );
    }
    let other: Output = common::run_cli(&["init", "ksh"], "", &[], &[]);
    assert_eq!(other.status.code(), Some(2));
    assert!(common::stdout_text(&other).is_empty());
}

/// A line that stays without a word looks like a broken shell.
#[test]
fn a_hold_only_rule_says_which_rule_held_the_line() {
    let rules = r#"{"rules":[{"name":"quiet-hold","when":"^atop(?:\\s|$)","hold":true}]}"#;
    let output: Output = common::run_cli(
        &["check", "--shell=bash"],
        "atop",
        &[("r.jsonc", rules)],
        &[],
    );
    assert_eq!(
        common::stdout_text(&output),
        "run 1\nbefore-enter: rule \"quiet-hold\" held the line\natop\n"
    );
}

/// A pattern built from named strings can only be checked by a person when they see it joined.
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

/// A rule without `when` looks at every line.
/// Saying it matched would send a person looking for a mistake in the wrong place.
#[test]
fn explain_says_when_the_replace_of_a_rule_is_not_in_the_line() {
    let rules = r#"{"rules":[{"name":"npm-to-pnpm","rewrite":{"replace":"^npm","with":"pnpm"}}]}"#;
    let output: Output = common::run_cli(
        &["explain", "--shell=bash"],
        "ls",
        &[("r.jsonc", rules)],
        &[],
    );
    let stdout: String = common::stdout_text(&output);
    assert!(
        stdout.contains("action: none, its \"replace\" is not in this line"),
        "{stdout}"
    );
    assert!(!stdout.contains("matched"), "{stdout}");
    assert!(stdout.contains("final line: ls"), "{stdout}");
}

/// A hook takes any code but 0 as "run the line as typed",
/// so asking for help must not look like a failure and a mistake must.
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

/// The memory lies in a file,
/// so this holds only if that file is written and read the same way.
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
    let first_answer: String = common::stdout_text(&first);
    assert!(first_answer.starts_with("run 2\n"), "{first_answer}");
    assert!(first_answer.contains("a-broken.jsonc"), "{first_answer}");
    assert!(first_answer.contains("not valid .jsonc"), "{first_answer}");
    assert!(
        first_answer
            .ends_with("before-enter: you typed: npm i --secret-token\npnpm i --secret-token\n"),
        "{first_answer}"
    );
    let second: Output =
        common::run_cli_in_home(&["check", "--shell=bash"], "npm i", home.path(), &[]);
    assert_eq!(
        common::stdout_text(&second),
        "run 1\nbefore-enter: you typed: npm i\npnpm i\n"
    );
    let zsh: Output = common::run_cli_in_home(&["check", "--shell=zsh"], "npm i", home.path(), &[]);
    assert!(common::stdout_text(&zsh).contains("a-broken.jsonc"));
    fs::write(folder.join("a-broken.jsonc"), "{different bad").expect("change broken file");
    let changed: Output =
        common::run_cli_in_home(&["check", "--shell=bash"], "npm i", home.path(), &[]);
    assert!(common::stdout_text(&changed).contains("a-broken.jsonc"));
    for entry_result in fs::read_dir(home.path().join("state")).expect("read state") {
        let entry = entry_result.expect("state entry");
        if entry.path().is_file() {
            let text: String = fs::read_to_string(entry.path()).expect("read state file");
            assert!(!text.contains("secret-token"), "typed line was stored");
        }
    }
}

/// It is the way out when a rule file does harm.
#[test]
fn exported_before_enter_off_turns_the_tool_off() {
    let output: Output = common::run_cli(
        &["check", "--shell=bash"],
        "atop",
        &[("r.jsonc", owner_warn_rule())],
        &[("BEFORE_ENTER", "off")],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(common::stdout_text(&output), "run 0\natop\n");
    assert!(common::stderr_text(&output).is_empty());
}

/// A desktop that answers slowly must not keep the command waiting.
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
    assert!(common::stdout_text(&output).contains("look up"));
    let deadline = Instant::now() + Duration::from_secs(2);
    // The shell makes the file before anything is in it,
    // so the test waits for the last word and not for the file.
    let mut notified: String = String::new();
    while Instant::now() < deadline && !notified.contains("look up") {
        std::thread::sleep(Duration::from_millis(20));
        notified = fs::read_to_string(&marker).unwrap_or_default();
    }
    assert!(notified.contains("--app-name=before-enter"), "{notified}");
    assert!(notified.contains("notifier"), "{notified}");
    assert!(notified.contains("look up"), "{notified}");
}

/// What is exported in the shell is what the command will see.
#[test]
fn a_condition_sees_an_exported_variable() {
    let rules = r#"{"rules":[{"name":"exported","when":{"env":"MY_EXPORT","matches":"^yes$"},"rewrite":{"replace":"^echo","with":"say"}}]}"#;
    let with_export: Output = common::run_cli(
        &["check", "--shell=bash"],
        "echo hi",
        &[("r.jsonc", rules)],
        &[("MY_EXPORT", "yes")],
    );
    assert_eq!(
        common::stdout_text(&with_export),
        "run 1\nbefore-enter: you typed: echo hi\nsay hi\n"
    );
    let without_export: Output = common::run_cli(
        &["check", "--shell=bash"],
        "echo hi",
        &[("r.jsonc", rules)],
        &[],
    );
    assert_eq!(common::stdout_text(&without_export), "run 0\necho hi\n");
}

/// Without a home there is no rule folder,
/// and a guess could read the rules of someone else.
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

/// Nothing of a pasted or recalled command has run yet,
/// and only the shell knows which lines it has taken already.
#[test]
fn every_line_counts_unless_the_shell_has_taken_it() {
    let rules =
        r#"{"rules":[{"name":"npm","when":"^npm","rewrite":{"replace":"^npm","with":"pnpm"}}]}"#;
    for shell in ["--shell=bash", "--shell=zsh"] {
        let pasted: Output = common::run_cli(
            &["check", shell],
            "npm a\nnpm b\nnpm c",
            &[("r.jsonc", rules)],
            &[],
        );
        assert!(
            common::stdout_text(&pasted).ends_with("\npnpm a\npnpm b\npnpm c\n"),
            "{}",
            common::stdout_text(&pasted)
        );
        let continued: Output = common::run_cli(
            &["check", shell, "--earlier-lines=1"],
            "npm a\nnpm b\nnpm c",
            &[("r.jsonc", rules)],
            &[],
        );
        assert!(
            common::stdout_text(&continued).ends_with("\nnpm a\npnpm b\npnpm c\n"),
            "{}",
            common::stdout_text(&continued)
        );
    }
}

/// A person asks `explain` because a rule seems dead,
/// and the mistake in it is the answer every time.
#[test]
fn explain_lists_every_mistake_each_time_and_leaves_nothing_behind() {
    let (home, _rules) = common::home_with_rules(&[("broken.jsonc", "{not json")]);
    for _ in 0..2 {
        let output: Output =
            common::run_cli_in_home(&["explain", "--shell=bash"], "npm i", home.path(), &[]);
        assert!(
            common::stderr_text(&output).contains("broken.jsonc"),
            "{}",
            common::stderr_text(&output)
        );
    }
    let first_check: Output =
        common::run_cli_in_home(&["check", "--shell=bash"], "npm i", home.path(), &[]);
    assert!(common::stdout_text(&first_check).contains("broken.jsonc"));
}

/// `before-enter explain | head` stops reading early,
/// which is no failure.
#[test]
fn a_reader_that_leaves_early_is_no_failure() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_before-enter"))
        .args(["init", "bash"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the program");
    drop(child.stdout.take());
    let output: Output = child.wait_with_output().expect("wait for the program");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(common::stderr_text(&output), "");
}

/// Without `--ask` the person cannot be asked,
/// and a change that nobody agreed to must not run.
#[test]
fn a_held_rewrite_without_a_question_runs_as_typed() {
    let rules =
        r#"{"rules":[{"name":"a","when":"^a","rewrite":{"replace":"^a","with":"b"},"hold":true}]}"#;
    let output: Output =
        common::run_cli(&["check", "--shell=bash"], "a", &[("r.jsonc", rules)], &[]);
    assert_eq!(
        common::stdout_text(&output),
        "run 1\nbefore-enter: rule \"a\" held the line\na\n"
    );
}

/// A shell keeps the hook it loaded when the program is updated,
/// and then the two may no longer understand each other.
#[test]
fn a_hook_from_before_an_update_is_mentioned_once() {
    let home: tempfile::TempDir = common::scratch();
    let init: Output = common::run_cli(&["init", "bash"], "", &[], &[]);
    let hook: String = common::stdout_text(&init);
    let mark: String = hook
        .split_whitespace()
        .find(|word| return word.starts_with("--hook="))
        .expect("the hook passes its mark")
        .to_string();
    assert!(!mark.contains("HOOK_MARK"), "{mark}");
    let session = "--session=1-1";
    // The mark,
    // and whether the person should be told.
    let calls: [(&[&str], bool); 5] = [
        (&["check", "--shell=bash", session, &mark], false),
        (&["check", "--shell=bash", session, "--hook=other"], true),
        (&["check", "--shell=bash", session, "--hook=other"], false),
        (&["check", "--shell=bash", "--session=1-2"], true),
        (&["check", "--shell=bash"], false),
    ];
    for (arguments, is_told) in calls {
        let output: Output = common::run_cli_in_home(arguments, "echo hi", home.path(), &[]);
        assert_eq!(
            common::stdout_text(&output).contains("open a new terminal"),
            is_told,
            "{arguments:?}: {}",
            common::stdout_text(&output)
        );
    }
}
