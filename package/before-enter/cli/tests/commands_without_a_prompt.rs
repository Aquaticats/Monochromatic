//! What:
//! Commands that a program hands to a shell,
//! as `bash -c`,
//! with the hook that `BASH_ENV` names.
//! Why:
//! Nobody presses Enter there and nobody can be asked,
//! so a held line must not run,
//! and every other command must run exactly as without the hook.

use monochromatic_empty_home as _;

mod common;

/// What:
/// The functions for files.
/// Why:
/// The hook and the stand-in program are written into the home of each test.
use std::fs;

/// What:
/// The rights of a file.
/// Why:
/// The stand-in program has to be one that can be started.
use std::os::unix::fs::PermissionsExt;

/// What:
/// A program to start and what came out of it.
/// Why:
/// Every test starts a real bash.
use std::process::{
    Command,
    Output,
};

/// The program that the rules of these tests hold.
/// It only says that it was started.
const STAND_IN: &str = "#!/bin/sh\necho \"started $*\"\n";

/// Holds the stand-in,
/// and changes `old` without a question.
const RULES: &str = r#"{"rules":[
  {"name":"held","when":"^(?:timeout\\s+\\S+\\s+)?stand-in\\s+--held(?:\\s|$)","warn":"this is held","hold":true},
  {"name":"better","rewrite":{"replace":"^risky(?<rest>\\s|$)","with":"safe${rest}"},"hold":true},
  {"name":"changed","rewrite":{"replace":"^old(?<rest>\\s|$)","with":"new${rest}"}}
]}"#;

/// What:
/// Runs bash with the given words,
/// with or without the hook.
/// Why:
/// A command that no rule holds has to give the same with and without it.
fn run_bash(
    words: &[&str],
    with_hook: bool,
) -> Output {
    let (home, _rules) = common::home_with_rules(&[("r.jsonc", RULES)]);
    let printed: Output = common::run_cli(&["init", "bash", "--without-a-prompt"], "", &[], &[]);
    assert_eq!(
        printed.status.code(),
        Some(0),
        "{}",
        common::stderr_text(&printed)
    );
    let hook = home.path().join("hook.bash");
    fs::write(&hook, &printed.stdout).expect("write the hook");
    let programs = home.path().join("bin");
    fs::create_dir(&programs).expect("make the folder of the stand-in");
    let stand_in = programs.join("stand-in");
    fs::write(&stand_in, STAND_IN).expect("write the stand-in");
    fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755)).expect("let it be started");
    fs::write(home.path().join("script.sh"), "stand-in --held\n").expect("write a script");
    let binary = std::path::PathBuf::from(env!("CARGO_BIN_EXE_before-enter"));
    let path = format!(
        "{}:{}:/usr/bin:/bin",
        programs.display(),
        binary
            .parent()
            .expect("the folder of before-enter")
            .display()
    );
    let mut command = Command::new("bash");
    command
        .args(words)
        .current_dir(home.path())
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_STATE_HOME", home.path().join("state"))
        .env("PATH", path)
        .env_remove("BEFORE_ENTER")
        .env_remove("BASH_ENV");
    if with_hook {
        command.env("BASH_ENV", &hook);
    }
    return command.output().expect("start bash");
}

/// This is what the hook is for.
#[test]
fn a_held_command_does_not_start() {
    for line in [
        "stand-in --held",
        "FOO=1 stand-in --held & wait",
        "cd / && timeout 3 stand-in --held; echo after",
    ] {
        let output: Output = run_bash(&["-c", line], true);
        assert_eq!(output.status.code(), Some(126), "{line}");
        assert_eq!(common::stdout_text(&output), "", "{line}");
        assert_eq!(
            common::stderr_text(&output),
            "before-enter: rule \"held\": this is held\n\
             before-enter: the command did not run, because nobody can be asked here\n",
            "{line}"
        );
        // The same line without the hook shows that the rule is what stopped it.
        let free: Output = run_bash(&["-c", line], false);
        assert!(
            common::stdout_text(&free).contains("started --held"),
            "{line}"
        );
    }
}

/// Whoever reads the refusal learns what to run.
#[test]
fn a_held_command_names_the_better_line() {
    let output: Output = run_bash(&["-c", "risky thing"], true);
    assert_eq!(output.status.code(), Some(126));
    let told: String = common::stderr_text(&output);
    assert!(
        told.ends_with("before-enter: the rules would make it: safe thing\n"),
        "{told}"
    );
}

/// Programs rely on all of this.
#[test]
fn a_command_that_no_rule_matches_runs_as_without_the_hook() {
    for words in [
        vec!["-c", "echo \"$0 $* $-\"; exit 7", "name", "one", "two"],
        vec![
            "-euo",
            "pipefail",
            "-c",
            "echo \"$-\"; shopt -o pipefail; false; echo not reached",
        ],
        vec!["-c", "trap 'echo trap' EXIT; echo body; exit 3"],
        vec![
            "-c",
            "compgen -v __before_enter; echo \"[$BASH_EXECUTION_STRING]\"",
        ],
        vec!["-c", "stand-in --free"],
        vec!["-c", ""],
        vec!["-c", "\n\n"],
        vec!["-c", "echo one\n\n\n"],
        vec!["-c", "echo first\n# a comment without a line end"],
    ] {
        let with: Output = run_bash(&words, true);
        let without: Output = run_bash(&words, false);
        assert_eq!(with.status.code(), without.status.code(), "{words:?}");
        assert_eq!(
            common::stdout_text(&with),
            common::stdout_text(&without),
            "{words:?}"
        );
        assert_eq!(
            common::stderr_text(&with),
            common::stderr_text(&without),
            "{words:?}"
        );
    }
}

/// The changed line runs in the same shell,
/// and bash has `-e` switched off while it reads the hook.
#[test]
fn a_changed_command_keeps_its_arguments_options_and_exit_code() {
    let define = "new() { echo \"new $* in $0\"; return 7; }; export -f new; ";
    let output: Output = run_bash(
        &[
            "-c",
            &format!("{define}exec bash -c 'old \"$1\"' name 'one two'"),
        ],
        true,
    );
    assert_eq!(common::stdout_text(&output), "new one two in name\n");
    assert_eq!(output.status.code(), Some(7));
    let strict: Output = run_bash(
        &[
            "-c",
            &format!("{define}exec bash -ec 'old x; echo not reached'"),
        ],
        true,
    );
    assert_eq!(common::stdout_text(&strict), "new x in bash\n");
    assert_eq!(strict.status.code(), Some(7));
}

/// A script file is a program of its own and not a command somebody gave.
#[test]
fn a_script_file_is_not_checked() {
    let output: Output = run_bash(&["script.sh"], true);
    assert_eq!(common::stdout_text(&output), "started --held\n");
    assert_eq!(output.status.code(), Some(0));
}

/// The command stays out of the record,
/// because it can hold a password.
#[test]
fn a_stopped_command_is_recorded_with_its_program_and_rule() {
    let (home, _rules) = common::home_with_rules(&[("r.jsonc", RULES)]);
    let hook: Output = common::run_cli(&["init", "bash", "--without-a-prompt"], "", &[], &[]);
    fs::write(home.path().join("hook.bash"), &hook.stdout).expect("write the hook");
    let binary = std::path::PathBuf::from(env!("CARGO_BIN_EXE_before-enter"));
    let output: Output = Command::new("bash")
        .args(["-c", "stand-in --held my-password"])
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_STATE_HOME", home.path().join("state"))
        .env(
            "PATH",
            format!(
                "{}:/usr/bin:/bin",
                binary.parent().expect("its folder").display()
            ),
        )
        .env("BASH_ENV", home.path().join("hook.bash"))
        .env_remove("BEFORE_ENTER")
        .output()
        .expect("start bash");
    assert_eq!(output.status.code(), Some(126));
    let record: String = fs::read_to_string(
        home.path()
            .join("state/monochromatic-dev/before-enter/stopped-commands.log"),
    )
    .expect("read the record");
    assert_eq!(record.lines().count(), 1, "{record}");
    assert!(
        record.contains(&format!("(process {})", std::process::id())),
        "{record}"
    );
    assert!(
        record.ends_with("; rule \"held\": this is held\n"),
        "{record}"
    );
    assert!(!record.contains("my-password"), "{record}");
}

/// A login can lose the folders a person added to `PATH`,
/// and a missing program must not stop anything.
#[test]
fn the_program_is_found_without_the_search_path_and_may_be_missing() {
    for (is_there, code) in [(true, 126), (false, 127)] {
        let (home, _rules) = common::home_with_rules(&[("r.jsonc", RULES)]);
        let hook: Output = common::run_cli(&["init", "bash", "--without-a-prompt"], "", &[], &[]);
        fs::write(home.path().join("hook.bash"), &hook.stdout).expect("write the hook");
        let usual = home.path().join(".local/bin");
        fs::create_dir_all(&usual).expect("make the usual folder");
        if is_there {
            std::os::unix::fs::symlink(
                env!("CARGO_BIN_EXE_before-enter"),
                usual.join("before-enter"),
            )
            .expect("put the program there");
        }
        let output: Output = Command::new("bash")
            .args(["-c", "stand-in --held"])
            .env("HOME", home.path())
            .env("XDG_CONFIG_HOME", home.path().join("config"))
            .env("XDG_STATE_HOME", home.path().join("state"))
            .env("PATH", "/usr/bin:/bin")
            .env("BASH_ENV", home.path().join("hook.bash"))
            .env_remove("BEFORE_ENTER")
            .output()
            .expect("start bash");
        // 127 is the code for a command that bash looked for and did not find, so it was run.
        assert_eq!(
            output.status.code(),
            Some(code),
            "{}",
            common::stderr_text(&output)
        );
    }
}

/// Its input never ends here,
/// which is a check that hangs.
#[test]
fn a_check_that_hangs_ends_by_itself() {
    let began = std::time::Instant::now();
    let mut child = Command::new(env!("CARGO_BIN_EXE_before-enter"))
        .args(["check", "--shell=bash", "--nobody-to-ask"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("start before-enter");
    let input = child.stdin.take();
    let ended = child.wait().expect("wait for before-enter");
    drop(input);
    assert_eq!(ended.code(), Some(1));
    assert!(began.elapsed() >= std::time::Duration::from_secs(2));
}
