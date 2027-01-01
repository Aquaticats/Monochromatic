//! What:
//! The shell hooks proven in real bash,
//! zsh and fish through a pseudo-terminal.
//! Why:
//! The design lists every behavior a hook author and a person depend on;
//! each case drives a real shell with a disposable home and counts files a command created.

use monochromatic_empty_home as _;

mod common;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// A command that ran leaves a line in a file,
/// and the tests read those files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// The small helpers here only look at a path,
/// so they are lent one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function loadDirectory(directory: string): ParsedFiles;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// Each test keeps the path of the file its command writes to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it.
/// It never goes through a shell,
/// so no argument has to be quoted.
/// Why:
/// One test is about a shell that nobody types into,
/// which needs no terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the result of a finished program.
/// What:
/// `Output` is the exit code together with everything the program wrote to its two outputs.
/// They are bytes and not text,
/// because a program may print anything.
/// Why:
/// Such a shell should print nothing,
/// and here is what it printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// Import the length of time.
/// What:
/// `Duration` is a length of time with its unit built in,
/// so seconds cannot be taken for milliseconds.
/// Why:
/// A shell answers in its own time,
/// so every wait has a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a plain number of milliseconds.
/// const limit = 3_000;
/// ```
use std::time::Duration;

/// Import the clock that only goes forward.
/// What:
/// `Instant` is a moment read from a clock nobody can set.
/// Its sibling `SystemTime` is the time of day,
/// which jumps when the computer's clock is corrected.
/// Why:
/// A test that waits needs a moment at which it gives up,
/// and a corrected clock must not move it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = performance.now() + 10_000;
/// ```
use std::time::Instant;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Each hook is different code,
/// so every test runs in each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// What:
/// A real shell in a pretend terminal,
/// with a home folder of its own.
/// Why:
/// Whether a hook works can only be seen by typing into a real shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from './common/hooks.ts';
/// ```
use crate::common::hooks::Session;

/// What:
/// A function that gives the path of the program under test.
/// Why:
/// A slow stand-in program starts the real one after a pause,
/// for the test of Ctrl+C.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beforeEnterBinary } from './common/hooks.ts';
/// ```
use crate::common::hooks::before_enter_binary;

/// What:
/// A function that writes a shell function in the language of a shell.
/// Why:
/// The tests need commands that record that they ran,
/// in the language of each shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { functionLine } from './common/hooks.ts';
/// ```
use crate::common::hooks::function_line;

/// What:
/// The line that a person puts into the start file of their shell.
/// Why:
/// A person can load the hook a second time by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hookLine } from './common/hooks.ts';
/// ```
use crate::common::hooks::hook_line;

/// What:
/// A function that finds an installed shell.
/// Why:
/// A shell that is not installed cannot be tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellPath } from './common/hooks.ts';
/// ```
use crate::common::hooks::shell_path;

/// What:
/// A function that words why a test did nothing.
/// Why:
/// A test that did nothing has to say so,
/// or it would look like one that passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { skipMessage } from './common/hooks.ts';
/// ```
use crate::common::hooks::skip_message;

/// The shells that have a hook.
fn all_shells() -> [Shell; 3] {
    return [Shell::Bash, Shell::Zsh, Shell::Fish];
}

/// What:
/// The shells that have a hook and are installed here.
/// Why:
/// A test that leaves a shell out has to say so,
/// or it would look like one that passed.
fn installed_shells(case: &str) -> Vec<Shell> {
    return all_shells()
        .into_iter()
        .filter(|shell| return shell_ready(*shell, case))
        .collect();
}

/// Returns true and prints the skip reason when a shell is missing.
fn shell_ready(
    shell: Shell,
    case: &str,
) -> bool {
    if shell_path(shell).is_some() {
        return true;
    }
    println!("{}", skip_message(shell, case));
    return false;
}

/// A function definition that appends one line to a file under the home.
fn append_function(
    shell: Shell,
    name: &str,
    file: &str,
) -> String {
    return function_line(shell, name, &format!("printf 'ran\\n' >> \"$HOME/{file}\""));
}

/// Counts the lines of a file,
/// treating a missing file as empty.
fn line_count(path: &Path) -> usize {
    return fs::read_to_string(path)
        .map(|text| return text.lines().count())
        .unwrap_or(0);
}

/// Reads a file as text,
/// treating a missing file as empty.
fn file_text(path: &Path) -> String {
    return fs::read_to_string(path).unwrap_or_default();
}

/// What:
/// How long a shell function takes before it writes its file.
/// Why:
/// Longer than the 250 ms of quiet the driver once waited,
/// so only the prompt's return shows that the line ran.
const LATE_ANSWER: Duration = Duration::from_millis(500);

/// Delay injected in the replay in doc/when-the-shell-tests-time-out-after-a-question.md.
const REPLY_DELAY: Duration = Duration::from_micros(4_111_252);

/// The real checker reads the answer and cleans up the terminal.
/// Holding its output pipe open delays the shell's receipt of that result.
#[test]
fn a_late_reply_to_a_held_line_still_runs_the_command() {
    if !shell_ready(
        Shell::Bash,
        "a_late_reply_to_a_held_line_still_runs_the_command",
    ) {
        return;
    }
    let mut session = Session::start_observed(Shell::Bash, &[("r.jsonc", ASK)], &[]);
    std::os::unix::fs::symlink(before_enter_binary(), session.home().join("checker"))
        .expect("link the real checker in the test home");
    session.replace_program(&format!(
        "#!/bin/sh\n\"$HOME/checker\" \"$@\" || exit $?\nsleep {}\n",
        REPLY_DELAY.as_secs_f64()
    ));
    let changed = session.home().join("changed");
    session.type_line("touch typed");
    let started = Instant::now();
    let progress = session
        .answer_until_file("\r", &changed)
        .expect("run the confirmed command");
    assert!(progress.terminal_cleanup.is_some(), "{progress:?}");
    assert!(
        progress
            .hook_received
            .is_some_and(|time| return time >= REPLY_DELAY),
        "{progress:?}"
    );
    assert!(progress.prompt_ready.is_some(), "{progress:?}");
    assert!(progress.file_checked.is_some(), "{progress:?}");
    assert!(started.elapsed() >= REPLY_DELAY);
    assert!(!session.home().join("typed").exists());
}

/// A command which finishes without the expected effect gets a different diagnosis from a hung shell.
#[test]
fn a_completed_command_with_no_file_reports_the_missing_effect() {
    for shell in installed_shells("a_completed_command_with_no_file_reports_the_missing_effect") {
        let mut session = Session::start_observed(shell, &[("r.jsonc", ASK)], &[]);
        session.type_line("touch typed");
        let wrong = session.home().join("absent");
        let error = session
            .answer_until_file("\r", &wrong)
            .expect_err("the command created a different file");
        assert!(session.home().join("changed").exists());
        assert!(
            error.contains("command completed but the expected file is missing"),
            "{error}"
        );
        for event in [
            "input_written",
            "terminal_cleanup",
            "hook_received",
            "prompt_ready",
            "file_checked",
        ] {
            assert!(error.contains(&format!("{event}: Some(")), "{error}");
        }
        assert!(!error.contains("touch typed"), "{error}");
    }
}

/// What:
/// How long the one test waits that waits in vain on purpose.
/// Why:
/// The bound of all others is made for a loaded computer,
/// and this test would take all of it every time.
/// The hook has to have answered within this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIMIT_OF_A_WAIT_THAT_HAS_TO_END_MS = 5_000;
/// ```
const LIMIT_OF_A_WAIT_THAT_HAS_TO_END: Duration = Duration::from_secs(5);

/// The previous prompt and an existing file cannot make a blocked foreground read succeed.
#[test]
fn a_missing_prompt_reports_a_bounded_wait_even_when_the_file_exists() {
    if !shell_ready(
        Shell::Bash,
        "a_missing_prompt_reports_a_bounded_wait_even_when_the_file_exists",
    ) {
        return;
    }
    let mut session = Session::start_observed(Shell::Bash, &[], &[]);
    let made = session.home().join("present");
    session
        .type_line_until_file("touch present", &made)
        .expect("establish an earlier prompt");
    let started = Instant::now();
    let error = session
        .type_line_until_file_within("read -r pending", &made, LIMIT_OF_A_WAIT_THAT_HAS_TO_END)
        .expect_err("no input for read");
    assert!(started.elapsed() >= LIMIT_OF_A_WAIT_THAT_HAS_TO_END);
    assert!(
        error.contains("timed out waiting for a fresh prompt"),
        "{error}"
    );
    assert!(error.contains("hook_received: Some("), "{error}");
    assert!(error.contains("prompt_ready: None"), "{error}");
    assert!(error.contains("file_checked: None"), "{error}");
    assert!(error.contains("Shell running"), "{error}");
    assert!(error.contains("PTY reader connected"), "{error}");
    assert!(!error.contains("read -r pending"), "{error}");
}

/// The reader can see end of file or a PTY read error when the shell exits.
#[test]
fn an_exited_shell_does_not_look_like_a_quiet_terminal() {
    if !shell_ready(
        Shell::Bash,
        "an_exited_shell_does_not_look_like_a_quiet_terminal",
    ) {
        return;
    }
    let mut session = Session::start_observed(Shell::Bash, &[], &[]);
    let missing = session.home().join("absent");
    let error = session
        .type_line_until_file("exit", &missing)
        .expect_err("no prompt after exit");
    assert!(
        error.contains("terminal reader stopped before completion"),
        "{error}"
    );
    assert!(!error.contains("PTY reader connected"), "{error}");
}

/// Neither the previous prompt nor the first write of a foreground command finishes it.
#[test]
fn a_file_written_before_the_prompt_does_not_end_the_wait() {
    for shell in installed_shells("a_file_written_before_the_prompt_does_not_end_the_wait") {
        let command = function_line(
            shell,
            "stamp",
            &format!(
                "echo started > stamp.log; sleep {}; echo finished >> stamp.log",
                LATE_ANSWER.as_secs_f64()
            ),
        );
        let mut session = Session::start_observed(shell, &[], &[command]);
        let stamp = session.home().join("stamp.log");
        session.type_line("true");
        let started = Instant::now();
        session
            .type_line_until_file("stamp", &stamp)
            .expect("foreground command");
        assert_eq!(file_text(&stamp), "started\nfinished\n", "shell {shell:?}");
        assert!(started.elapsed() >= LATE_ANSWER);
    }
}

/// A slow line is waited for until the shell has run it.
#[test]
fn a_line_that_answers_late_is_waited_for() {
    for shell in installed_shells("a_line_that_answers_late_is_waited_for") {
        let extra: Vec<String> = vec![function_line(
            shell,
            "late",
            &format!(
                "sleep {}; printf 'ran\\n' >> \"$HOME/late.log\"",
                LATE_ANSWER.as_secs_f64()
            ),
        )];
        let mut session = Session::start(shell, &[], &extra);
        let log: PathBuf = session.home().join("late.log");
        session.type_line("late");
        assert_eq!(
            file_text(&log),
            "ran\n",
            "shell {shell:?} did not wait for the late line: {}",
            session.output()
        );
    }
}

/// The hook puts a step between Enter and the command,
/// and that step must neither swallow a line nor run it again.
#[test]
fn a_line_runs_exactly_once() {
    for shell in installed_shells("a_line_runs_exactly_once") {
        let extra: Vec<String> = vec![append_function(shell, "counted", "counted.log")];
        let mut session = Session::start(shell, &[], &extra);
        let log_path: PathBuf = session.home().join("counted.log");
        session
            .type_line_until_file("counted", &log_path)
            .expect("foreground command");
        assert_eq!(line_count(&log_path), 1, "shell {shell:?}");
    }
}

/// A hold is worth something only when the command has not run yet,
/// and it is bearable only when one key is enough to go on.
#[test]
fn a_held_line_does_not_run_until_it_is_confirmed() {
    let rules = r#"{"rules":[{"name":"hold-counted","when":"^counted(?:\\s|$)","warn":"held line","hold":true}]}"#;
    for shell in installed_shells("a_held_line_does_not_run_until_it_is_confirmed") {
        let extra: Vec<String> = vec![append_function(shell, "counted", "counted.log")];
        let mut session = Session::start_observed(shell, &[("rules.jsonc", rules)], &extra);
        let log: PathBuf = session.home().join("counted.log");
        session.type_line("counted");
        assert!(
            !log.exists(),
            "shell {shell:?} ran a held line: {}",
            session.output()
        );
        assert!(
            session.output().contains("hold-counted"),
            "shell {shell:?} did not warn: {}",
            session.output()
        );
        session
            .answer_until_file("\r", &log)
            .expect("confirmed command");
        assert_eq!(line_count(&log), 1, "shell {shell:?}");
        session.type_line("counted");
        assert_eq!(
            line_count(&log),
            1,
            "shell {shell:?} later prompt did not check again: {}",
            session.output()
        );
        session
            .answer_until_file("\r", &log)
            .expect("second confirmation");
        assert_eq!(line_count(&log), 2, "shell {shell:?}");
    }
}

/// Nobody can say which change the person wanted,
/// so they have to look at the line.
#[test]
fn a_clash_between_parallel_rules_holds_the_line() {
    let rules = r#"{"rules":[{"parallel":[{"name":"clash-one","when":"^counted(?:\\s|$)","rewrite":{"replace":"^counted","with":"counted-one"}},{"name":"clash-two","when":"^counted(?:\\s|$)","rewrite":{"replace":"^counted","with":"counted-two"}}]}]}"#;
    for shell in installed_shells("a_clash_between_parallel_rules_holds_the_line") {
        let extra: Vec<String> = vec![
            append_function(shell, "counted", "counted.log"),
            append_function(shell, "counted-one", "one.log"),
            append_function(shell, "counted-two", "two.log"),
        ];
        let mut session = Session::start_observed(shell, &[("rules.jsonc", rules)], &extra);
        let log: PathBuf = session.home().join("counted.log");
        session.type_line("counted");
        assert!(
            !log.exists(),
            "shell {shell:?} ran a clashing line: {}",
            session.output()
        );
        assert!(
            session.output().contains("clash-one") && session.output().contains("clash-two"),
            "shell {shell:?} did not name both rules: {}",
            session.output()
        );
        session
            .answer_until_file("\r", &log)
            .expect("confirmed command");
        assert_eq!(line_count(&log), 1, "shell {shell:?}");
        assert!(!session.home().join("one.log").exists());
        assert!(!session.home().join("two.log").exists());
    }
}

/// If both ran,
/// a rewrite would make things worse than no rule.
#[test]
fn a_rewritten_line_replaces_the_typed_one() {
    let rules = r#"{"rules":[{"name":"typed-to-rewritten","when":"^typed(?:\\s|$)","rewrite":{"replace":"^typed","with":"rewritten"}}]}"#;
    for shell in installed_shells("a_rewritten_line_replaces_the_typed_one") {
        let extra: Vec<String> = vec![
            append_function(shell, "typed", "typed.log"),
            append_function(shell, "rewritten", "rewritten.log"),
        ];
        let mut session = Session::start(shell, &[("rules.jsonc", rules)], &extra);
        let rewritten_log: PathBuf = session.home().join("rewritten.log");
        let typed_log: PathBuf = session.home().join("typed.log");
        session
            .type_line_until_file("typed", &rewritten_log)
            .expect("foreground command");
        assert!(!typed_log.exists(), "shell {shell:?} ran the typed line");
    }
}

/// The person decides about the new line,
/// so that is the one that has to be in front of them and the one that runs.
#[test]
fn a_held_rewrite_shows_both_lines_and_runs_the_new_one() {
    let rules = r#"{"rules":[{"name":"typed-to-rewritten","when":"^typed(?:\\s|$)","rewrite":{"replace":"^typed","with":"rewritten"},"hold":true}]}"#;
    for shell in installed_shells("a_held_rewrite_shows_both_lines_and_runs_the_new_one") {
        let extra: Vec<String> = vec![
            append_function(shell, "typed", "typed.log"),
            append_function(shell, "rewritten", "rewritten.log"),
        ];
        let mut session = Session::start_observed(shell, &[("rules.jsonc", rules)], &extra);
        let rewritten_log: PathBuf = session.home().join("rewritten.log");
        let before: usize = session.output_len();
        session.type_line("typed");
        assert!(
            session.wait_for_output_after(
                before,
                "as you typed it",
                common::hooks::SHELL_RESPONSE_LIMIT
            ),
            "shell {shell:?} did not show the typed line: {}",
            session.output()
        );
        session.wait_quiet(Duration::from_millis(300));
        assert!(
            !rewritten_log.exists(),
            "shell {shell:?} ran a held line: {}",
            session.output()
        );
        session
            .answer_until_file("\r", &rewritten_log)
            .expect("confirmed command");
        assert_eq!(line_count(&rewritten_log), 1, "shell {shell:?}");
        assert!(
            !session.home().join("typed.log").exists(),
            "shell {shell:?}"
        );
    }
}

/// The question takes its messages with it,
/// and how to undo a command is needed only once it has run.
#[test]
fn a_text_for_afterwards_stays_when_the_changed_line_ran() {
    let rules = r#"{"rules":[{"name":"typed-to-rewritten","rewrite":{"replace":"^typed","with":"rewritten"},"hold":true,"afterwards":"bring it back with undo"}]}"#;
    for shell in installed_shells("a_text_for_afterwards_stays_when_the_changed_line_ran") {
        let extra: Vec<String> = vec![
            append_function(shell, "typed", "typed.log"),
            append_function(shell, "rewritten", "rewritten.log"),
        ];
        let mut session = Session::start_observed(shell, &[("rules.jsonc", rules)], &extra);
        let typed_log: PathBuf = session.home().join("typed.log");
        let rewritten_log: PathBuf = session.home().join("rewritten.log");
        session.type_line("typed");
        session
            .answer_until_file("0", &typed_log)
            .expect("the line as it was typed");
        session.wait_quiet(Duration::from_millis(300));
        assert!(
            !session.output().contains("bring it back"),
            "shell {shell:?} spoke of a change that was not made: {}",
            session.output()
        );
        let before: usize = session.output_len();
        session.type_line("typed");
        session
            .answer_until_file("\r", &rewritten_log)
            .expect("the changed line");
        assert!(
            session.wait_for_output_after(
                before,
                "rule \"typed-to-rewritten\": bring it back with undo",
                common::hooks::SHELL_RESPONSE_LIMIT
            ),
            "shell {shell:?} did not show the text: {}",
            session.output()
        );
    }
}

/// A line taken from the history later should be the one that ran.
#[test]
fn history_holds_one_copy_of_the_rewritten_line() {
    let rules = r#"{"rules":[{"name":"typed-to-rewritten","when":"^typed(?:\\s|$)","rewrite":{"replace":"^typed","with":"rewritten"}}]}"#;
    for shell in installed_shells("history_holds_one_copy_of_the_rewritten_line") {
        let extra: Vec<String> = vec![
            append_function(shell, "typed", "typed.log"),
            append_function(shell, "rewritten", "rewritten.log"),
        ];
        let mut session = Session::start(shell, &[("rules.jsonc", rules)], &extra);
        let rewritten_log: PathBuf = session.home().join("rewritten.log");
        session
            .type_line_until_file("typed", &rewritten_log)
            .expect("foreground command");
        let history = session.history_file();
        let save = match shell {
            Shell::Bash => "history -w",
            Shell::Zsh => "fc -W",
            Shell::Fish => "history save",
            Shell::Pwsh => "",
        };
        session
            .type_line_until_file(save, &history)
            .expect("write shell history");
        let text: String = file_text(&history);
        let (rewritten_count, typed_count): (usize, usize) = match shell {
            Shell::Fish => (
                text.lines()
                    .filter(|line| return line.trim() == "- cmd: rewritten")
                    .count(),
                text.lines()
                    .filter(|line| return line.trim() == "- cmd: typed")
                    .count(),
            ),
            Shell::Bash | Shell::Zsh | Shell::Pwsh => (
                text.lines()
                    .filter(|line| return line.trim_end() == "rewritten")
                    .count(),
                text.lines()
                    .filter(|line| return line.trim_end() == "typed")
                    .count(),
            ),
        };
        assert_eq!(rewritten_count, 1, "shell {shell:?} history {text:?}");
        assert_eq!(typed_count, 0, "shell {shell:?} history {text:?}");
    }
}

/// Most risky commands are typed once and then brought back.
#[test]
fn up_arrow_line_is_checked_in_each_shell() {
    let rules = r#"{"rules":[{"name":"origin-to-recalled","when":"^origin(?:\\s|$)","rewrite":{"replace":"^origin","with":"recalled"}}]}"#;
    for shell in installed_shells("up_arrow_line_is_checked_in_each_shell") {
        let extra: Vec<String> = vec![
            append_function(shell, "origin", "origin.log"),
            append_function(shell, "recalled", "recalled.log"),
        ];
        let mut session =
            Session::start_prepared(shell, &[("rules.jsonc", rules)], &extra, |home| {
                if shell == Shell::Fish {
                    let folder: PathBuf = home.join("data").join("fish");
                    fs::create_dir_all(&folder).expect("make fish history folder");
                    fs::write(
                        folder.join("fish_history"),
                        "- cmd: origin\n  when: 1700000000\n",
                    )
                    .expect("seed fish history");
                }
            });
        match shell {
            Shell::Bash => session.type_line("history -s origin"),
            Shell::Zsh => session.type_line("print -s origin"),
            Shell::Fish => {}
            Shell::Pwsh => {}
        }
        session.write_text("\x1b[A");
        session.wait_quiet(Duration::from_millis(100));
        let recalled_log: PathBuf = session.home().join("recalled.log");
        session
            .type_line_until_file("", &recalled_log)
            .expect("foreground command");
        assert!(
            !session.home().join("origin.log").exists(),
            "shell {shell:?} ran the recalled line unchecked"
        );
    }
}

/// bash and zsh hand such a command over line by line,
/// and no line may get lost on the way.
#[test]
fn an_unfinished_command_is_checked_and_runs() {
    let rules = r#"{"rules":[{"name":"marker-to-touch","when":"^marker(?:\\s|$)","rewrite":{"replace":"^marker","with":"touch touched"}}]}"#;
    for shell in installed_shells("an_unfinished_command_is_checked_and_runs") {
        let mut session = Session::start(shell, &[("rules.jsonc", rules)], &[]);
        let touched: PathBuf = session.home().join("touched");
        match shell {
            Shell::Bash | Shell::Zsh => {
                session.type_line("if true; then");
                session.type_line("marker");
                session
                    .type_line_until_file("fi", &touched)
                    .expect("finish the if command");
            }
            Shell::Fish => {
                session.type_line("if true");
                session.type_line("marker");
                session
                    .type_line_until_file("end", &touched)
                    .expect("finish the if command");
            }
            Shell::Pwsh => {
                session.type_line("if ($true) {");
                session.type_line("marker");
                session
                    .type_line_until_file("}", &touched)
                    .expect("finish the if command");
            }
        }
    }
}

/// The body is data for a program,
/// and a rule that changed it would change a file without a word.
#[test]
fn a_here_document_body_is_not_checked_and_runs() {
    let rules = r#"{"rules":[{"name":"body-to-touch","when":"^body(?:\\s|$)","rewrite":{"replace":"^body","with":"touch body-touched"}}]}"#;
    for shell in [Shell::Bash, Shell::Zsh] {
        if !shell_ready(shell, "a_here_document_body_is_not_checked_and_runs") {
            continue;
        }
        let mut session = Session::start(shell, &[("rules.jsonc", rules)], &[]);
        let heredoc: PathBuf = session.home().join("heredoc-file");
        session.type_line("cat > heredoc-file <<EOF");
        session.type_line("body");
        session
            .type_line_until_file("EOF", &heredoc)
            .expect("foreground command");
        assert_eq!(file_text(&heredoc), "body\n", "shell {shell:?}");
        assert!(!session.home().join("body-touched").exists());
    }
    println!("skipping fish here-document case: fish has no here-document syntax");
}

/// An answer can be a password,
/// and it is no command.
#[test]
fn an_answer_at_a_prompt_is_never_checked() {
    let rules = r#"{"rules":[{"name":"answer-marker","when":"^marker(?:\\s|$)","rewrite":{"replace":"^marker","with":"rewritten-answer"}}]}"#;
    for shell in installed_shells("an_answer_at_a_prompt_is_never_checked") {
        let extra: Vec<String> = match shell {
            Shell::Fish => vec![String::from("set -g ASK_PROMPT 'ASK> '")],
            Shell::Bash | Shell::Zsh => vec![String::from("ASK_PROMPT='ASK> '")],
            Shell::Pwsh => vec![],
        };
        let mut session = Session::start(shell, &[("rules.jsonc", rules)], &extra);
        let answer_file: PathBuf = session.home().join("answer-file");
        let offset: usize = session.output_len();
        let command: &str = match shell {
            Shell::Bash => {
                "read -e -p \"$ASK_PROMPT\" answer; printf '%s' \"$answer\" > answer-file"
            }
            Shell::Zsh => {
                "answer=; vared -p \"$ASK_PROMPT\" answer; printf '%s' \"$answer\" > answer-file"
            }
            Shell::Fish => "read -P \"$ASK_PROMPT\" answer; printf '%s' \"$answer\" > answer-file",
            Shell::Pwsh => {
                "$answer = Read-Host -Prompt 'ASK> '; [System.IO.File]::WriteAllText((Join-Path $HOME 'answer-file'), $answer)"
            }
        };
        session.write_text(&format!("{command}\r"));
        assert!(
            session.wait_for_output_after(offset, "ASK> ", common::hooks::SHELL_RESPONSE_LIMIT),
            "shell {shell:?} did not ask for an answer: {}",
            session.output()
        );
        session
            .type_line_until_file("marker", &answer_file)
            .expect("foreground command");
        assert_eq!(file_text(&answer_file), "marker", "shell {shell:?}");
    }
}

/// A person who presses Ctrl+C wants the line gone,
/// also when the program is slow.
#[test]
fn ctrl_c_while_a_check_runs_never_runs_the_line() {
    for shell in installed_shells("ctrl_c_while_a_check_runs_never_runs_the_line") {
        let mut session = Session::start(shell, &[], &[]);
        let started: PathBuf = session.home().join("check-started");
        let script: String = format!(
            "#!/bin/sh\nprintf started > \"$HOME/check-started\"\nsleep 5\nexec '{}' \"$@\"\n",
            before_enter_binary().display()
        );
        session.replace_program(&script);
        session.write_text("touch ctrl-c-file\r");
        assert!(
            session.wait_for_file(&started, common::hooks::SHELL_RESPONSE_LIMIT),
            "shell {shell:?} check did not start: {}",
            session.output()
        );
        session.write_text("\x03");
        session.wait_quiet(Duration::from_millis(500));
        assert!(
            !session.home().join("ctrl-c-file").exists(),
            "shell {shell:?} Ctrl+C ran the line: {}",
            session.output()
        );
        session.restore_program();
        let alive: PathBuf = session.home().join("alive-file");
        session
            .type_line_until_file("touch alive-file", &alive)
            .expect("foreground command");
        // A line left behind would be glued to the next one,
        // and `touch ctrl-c-filetouch alive-file` makes `alive-file` as well.
        for entry in fs::read_dir(session.home()).expect("read home") {
            let name: String = entry
                .expect("home entry")
                .file_name()
                .to_string_lossy()
                .to_string();
            assert!(
                !name.starts_with("ctrl-c-file"),
                "shell {shell:?} kept the line after Ctrl+C and made {name}: {}",
                session.output()
            );
        }
    }
}

/// A typing mistake in a rule must not lock a person out of their shell.
#[test]
fn a_broken_rule_file_lets_the_line_run() {
    for shell in installed_shells("a_broken_rule_file_lets_the_line_run") {
        let extra: Vec<String> = vec![append_function(shell, "ran", "ran.log")];
        let mut session = Session::start(shell, &[("broken.jsonc", "{not json")], &extra);
        let log: PathBuf = session.home().join("ran.log");
        session
            .type_line_until_file("ran", &log)
            .expect("foreground command");
        assert_eq!(line_count(&log), 1, "shell {shell:?}");
        assert!(
            session.output().contains("not valid .jsonc"),
            "shell {shell:?} did not report the broken file: {}",
            session.output()
        );
    }
}

/// After an update the program can be gone for a while,
/// and the shell has to stay usable without a warning at every Enter.
#[test]
fn a_missing_program_is_reported_once_per_session_and_the_line_runs() {
    for shell in
        installed_shells("a_missing_program_is_reported_once_per_session_and_the_line_runs")
    {
        let extra: Vec<String> = vec![append_function(shell, "ran", "ran.log")];
        let mut session = Session::start(shell, &[], &extra);
        let log: PathBuf = session.home().join("ran.log");
        session.remove_program();
        session
            .type_line_until_file("ran", &log)
            .expect("foreground command");
        session
            .type_line_until_file("ran", &log)
            .expect("program fallback");
        assert_eq!(line_count(&log), 2, "shell {shell:?}");
        assert_eq!(
            session.count_output("before-enter: command not found"),
            1,
            "shell {shell:?} reported a missing program more than once: {}",
            session.output()
        );
        session.restore_program();
        session.restart();
        session.remove_program();
        session
            .type_line_until_file("ran", &log)
            .expect("program fallback");
        assert_eq!(line_count(&log), 3, "shell {shell:?}");
        assert_eq!(
            session.count_output("before-enter: command not found"),
            1,
            "shell {shell:?} new session did not report a missing program once: {}",
            session.output()
        );
    }
}

/// Whatever goes wrong in the program is not the fault of the line.
#[test]
fn a_failing_program_lets_the_line_run() {
    for shell in installed_shells("a_failing_program_lets_the_line_run") {
        let extra: Vec<String> = vec![append_function(shell, "ran", "ran.log")];
        let mut session = Session::start(shell, &[], &extra);
        let log: PathBuf = session.home().join("ran.log");
        session.replace_program("#!/bin/sh\nprintf 'fail-test' >&2\nexit 1\n");
        session
            .type_line_until_file("ran", &log)
            .expect("foreground command");
        assert_eq!(line_count(&log), 1, "shell {shell:?}");
        session.replace_program("#!/bin/sh\nprintf 'garbage\\n'\nexit 0\n");
        session
            .type_line_until_file("ran", &log)
            .expect("program fallback");
        assert_eq!(
            line_count(&log),
            2,
            "shell {shell:?} line did not run on malformed output: {}",
            session.output()
        );
    }
}

/// A person who edits a rule needs to hear about it again,
/// and one who does not has read it already.
#[test]
fn a_mistake_is_reported_once_per_session_and_again_when_a_file_changes() {
    for shell in
        installed_shells("a_mistake_is_reported_once_per_session_and_again_when_a_file_changes")
    {
        let extra: Vec<String> = vec![append_function(shell, "ran", "ran.log")];
        let mut session = Session::start(shell, &[("broken.jsonc", "{not json")], &extra);
        let log = session.home().join("ran.log");
        session
            .type_line_until_file("ran SECRET-TOKEN", &log)
            .expect("command after a rule mistake");
        assert_eq!(
            session.count_output("not valid .jsonc"),
            1,
            "shell {shell:?}"
        );
        session
            .type_line_until_file("ran SECRET-TOKEN", &log)
            .expect("command after a rule mistake");
        assert_eq!(
            session.count_output("not valid .jsonc"),
            1,
            "shell {shell:?} repeated a mistake in one session: {}",
            session.output()
        );
        let state: PathBuf = session.state_file();
        let state_text: String = file_text(&state);
        assert!(
            !state_text.contains("SECRET-TOKEN"),
            "shell {shell:?} stored the typed line"
        );
        session.restart();
        session
            .type_line_until_file("ran SECRET-TOKEN", &log)
            .expect("command after a rule mistake");
        assert_eq!(
            session.count_output("not valid .jsonc"),
            1,
            "shell {shell:?} new session did not report the mistake: {}",
            session.output()
        );
        session.write_rule("broken.jsonc", "{different bad");
        session
            .type_line_until_file("ran SECRET-TOKEN", &log)
            .expect("command after a rule mistake");
        assert_eq!(
            session.count_output("not valid .jsonc"),
            2,
            "shell {shell:?} changed file did not report again: {}",
            session.output()
        );
        let state_dir: PathBuf = session
            .home()
            .join("state")
            .join("monochromatic-dev")
            .join("before-enter");
        let entries: usize = fs::read_dir(&state_dir)
            .expect("read state dir")
            .filter_map(|entry| return entry.ok())
            .count();
        assert_eq!(entries, 1, "shell {shell:?} state grew with sessions");
        let state_after: String = file_text(&state);
        assert!(!state_after.contains("SECRET-TOKEN"));
    }
}

/// There has to be a way past every rule that does not need an editor.
#[test]
fn the_skip_variable_skips_rules() {
    let rules = r#"{"rules":[{"name":"typed-to-rewritten","when":"^typed(?:\\s|$)","rewrite":{"replace":"^typed","with":"rewritten"}}]}"#;
    for shell in installed_shells("the_skip_variable_skips_rules") {
        let extra: Vec<String> = vec![
            append_function(shell, "typed", "skip.log"),
            function_line(
                shell,
                "rewritten",
                "printf 'rewritten\\n' >> \"$HOME/skip.log\"",
            ),
        ];
        let mut session = Session::start(shell, &[("rules.jsonc", rules)], &extra);
        let log: PathBuf = session.home().join("skip.log");
        session
            .type_line_until_file("BEFORE_ENTER=off typed", &log)
            .expect("foreground command");
        assert_eq!(file_text(&log), "ran\n", "shell {shell:?}");
        match shell {
            Shell::Bash | Shell::Zsh => session.type_line("export BEFORE_ENTER=off"),
            Shell::Fish => session.type_line("set -gx BEFORE_ENTER off"),
            Shell::Pwsh => session.type_line("$env:BEFORE_ENTER = 'off'"),
        }
        session
            .type_line_until_file("typed", &log)
            .expect("command after a change to the skip variable");
        assert_eq!(
            file_text(&log),
            "ran\nran\n",
            "shell {shell:?} exported skip did not skip: {}",
            session.output()
        );
        match shell {
            Shell::Bash | Shell::Zsh => session.type_line("unset BEFORE_ENTER"),
            Shell::Fish => session.type_line("set -e BEFORE_ENTER"),
            Shell::Pwsh => session.type_line("Remove-Item Env:BEFORE_ENTER"),
        }
        session
            .type_line_until_file("typed", &log)
            .expect("command after a change to the skip variable");
        assert_eq!(
            file_text(&log),
            "ran\nran\nrewritten\n",
            "shell {shell:?} rewrite after unset did not act: {}",
            session.output()
        );
    }
}

/// Other tools hang on the same places in the shell,
/// and loading this one must not switch them off.
#[test]
fn existing_prompt_hooks_widgets_and_bindings_still_work() {
    for shell in installed_shells("existing_prompt_hooks_widgets_and_bindings_still_work") {
        let extra: Vec<String> = match shell {
            Shell::Bash => vec![
                String::from(
                    "__test_prompt_hook() { printf 'prompt\\n' >> \"$HOME/prompt-log\"; }",
                ),
                String::from("PROMPT_COMMAND='__test_prompt_hook'"),
                String::from("PS0='$(printf \"ps0\\n\" >> \"$HOME/ps0-log\")'"),
                // Ctrl+G and not Ctrl+X: longer keys start with Ctrl+X,
                // so bash waits for another key before it acts on that one alone.
                String::from("bind '\"\\C-g\": accept-line'"),
                String::from("bind '\"\\C-m\": \"\\C-g\"'"),
                append_function(shell, "counted", "counted.log"),
            ],
            Shell::Zsh => vec![
                String::from(
                    "__test_old_accept() { printf 'old\\n' >> \"$HOME/old-accept-log\"; zle .accept-line; }",
                ),
                String::from("zle -N accept-line __test_old_accept"),
                String::from("__test_precmd() { printf 'precmd\\n' >> \"$HOME/precmd-log\"; }"),
                String::from("precmd_functions+=(__test_precmd)"),
                append_function(shell, "counted", "counted.log"),
            ],
            Shell::Fish => vec![
                String::from(
                    "function __test_old_enter\n  printf 'old\\n' >> \"$HOME/old-enter-log\"\n  commandline -f execute\nend",
                ),
                String::from("bind enter __test_old_enter"),
                append_function(shell, "counted", "counted.log"),
            ],
            Shell::Pwsh => vec![append_function(shell, "counted", "counted.log")],
        };
        let mut session = Session::start(shell, &[], &extra);
        let counted_log: PathBuf = session.home().join("counted.log");
        session
            .type_line_until_file("counted", &counted_log)
            .expect("foreground command");
        match shell {
            Shell::Bash => {
                assert!(
                    session.home().join("prompt-log").exists(),
                    "PROMPT_COMMAND was lost: {}",
                    session.output()
                );
                assert!(
                    session.home().join("ps0-log").exists(),
                    "PS0 was lost: {}",
                    session.output()
                );
            }
            Shell::Zsh => {
                assert!(
                    session.home().join("old-accept-log").exists(),
                    "earlier accept-line widget was lost: {}",
                    session.output()
                );
                assert!(
                    session.home().join("precmd-log").exists(),
                    "earlier precmd hook was lost: {}",
                    session.output()
                );
            }
            Shell::Fish => {
                assert!(
                    session.home().join("old-enter-log").exists(),
                    "earlier Enter binding was lost: {}",
                    session.output()
                );
            }
            Shell::Pwsh => {}
        }
    }
}

/// Without answers fish waits at its start,
/// and every other test of it would be slow or fail for the wrong reason.
#[test]
fn fish_startup_terminal_questions_are_answered() {
    if !shell_ready(Shell::Fish, "fish_startup_terminal_questions_are_answered") {
        return;
    }
    let session = Session::start(Shell::Fish, &[], &[]);
    assert!(
        session.answered_queries > 0,
        "fish asked no terminal questions or none were answered; output: {}",
        session.output()
    );
}

/// What:
/// A rule file that changes `touch typed` into `touch changed` and holds `touch held`.
/// Why:
/// The files that exist afterwards tell which of the lines ran,
/// and whether a rule had its say.
const CHANGE_AND_HOLD: &str = r#"{"rules":[{"name":"change","when":"^touch typed","rewrite":{"replace":"typed","with":"changed"}},{"name":"hold","when":"^touch held","hold":true}]}"#;

/// `source ~/.bashrc` after a change there is an everyday thing,
/// and a shell that calls the hook from the hook runs nothing any more.
#[test]
fn loading_the_hook_again_changes_nothing() {
    for shell in installed_shells("loading_the_hook_again_changes_nothing") {
        let mut session = Session::start(shell, &[("r.jsonc", CHANGE_AND_HOLD)], &[]);
        session.type_line(hook_line(shell));
        session.type_line(hook_line(shell));
        let before: usize = session.output_len();
        let changed: PathBuf = session.home().join("changed");
        session
            .type_line_until_file("touch typed", &changed)
            .expect("foreground command");
        assert!(
            !session.home().join("typed").exists(),
            "shell {shell:?}: {}",
            session.output()
        );
        assert!(
            !session.output()[before..].contains("nest"),
            "shell {shell:?}: {}",
            session.output()
        );
    }
}

/// Nobody reads every line of something they paste,
/// so that is where a rule is needed most.
#[test]
fn every_line_of_a_pasted_command_is_checked() {
    for shell in installed_shells("every_line_of_a_pasted_command_is_checked") {
        let mut session = Session::start_observed(shell, &[("r.jsonc", CHANGE_AND_HOLD)], &[]);
        session.write_text("\x1b[200~touch typed\ntouch held\ntouch last\x1b[201~\r");
        session.wait_for_question();
        // Leave time for an incorrectly accepted paste to produce its side effects.
        session.wait_quiet(Duration::from_millis(500));
        for name in ["typed", "changed", "held", "last"] {
            assert!(
                !session.home().join(name).exists(),
                "shell {shell:?} made {name} although a rule held the text: {}",
                session.output()
            );
        }
        let last: PathBuf = session.home().join("last");
        session
            .answer_until_file("\r", &last)
            .expect("confirmed command");
        assert!(session.home().join("changed").exists(), "shell {shell:?}");
        assert!(session.home().join("held").exists(), "shell {shell:?}");
        assert!(!session.home().join("typed").exists(), "shell {shell:?}");
    }
}

/// These options change what zsh code means,
/// and a person sets them for their own code.
#[test]
fn options_of_zsh_do_not_switch_a_hold_off() {
    if !shell_ready(Shell::Zsh, "options_of_zsh_do_not_switch_a_hold_off") {
        return;
    }
    for option in [
        "setopt posixidentifiers",
        "setopt ksharrays",
        "setopt shglob",
        "emulate ksh",
    ] {
        let mut session = Session::start_observed(
            Shell::Zsh,
            &[("r.jsonc", CHANGE_AND_HOLD)],
            &[String::from(option)],
        );
        session.type_line("touch held");
        let held: PathBuf = session.home().join("held");
        assert!(!held.exists(), "{option}: {}", session.output());
        session
            .answer_until_file("\r", &held)
            .unwrap_or_else(|failure| panic!("{option}: {failure}"));
    }
}

/// A piece of a message must never become a command.
#[test]
fn an_answer_with_missing_parts_lets_the_line_run_as_typed() {
    for shell in installed_shells("an_answer_with_missing_parts_lets_the_line_run_as_typed") {
        for (position, answer) in [
            "run 0",
            "edit 0\\n",
            "run 2\\ntouch wrong\\n",
            "run 3\\na\\nb\\ntouch wrong\\n",
            "run 99999999999999999999\\ntouch wrong\\n",
        ]
        .into_iter()
        .enumerate()
        {
            let mut session = Session::start(shell, &[], &[]);
            session.replace_program(&format!("#!/bin/sh\ncat > /dev/null\nprintf '{answer}'\n"));
            let typed: PathBuf = session.home().join(format!("typed-{position}"));
            session
                .type_line_until_file(&format!("touch typed-{position}"), &typed)
                .unwrap_or_else(|failure| panic!("malformed reply {position}: {failure}"));
            assert!(
                !session.home().join("wrong").exists(),
                "shell {shell:?} answer {answer}: {}",
                session.output()
            );
        }
    }
}

/// `mkdir new` and then `cd $_` is a habit of many people.
#[test]
fn the_last_argument_is_still_known_in_bash() {
    if !shell_ready(Shell::Bash, "the_last_argument_is_still_known_in_bash") {
        return;
    }
    let mut session = Session::start(Shell::Bash, &[("r.jsonc", CHANGE_AND_HOLD)], &[]);
    let folder: PathBuf = session.home().join("new-folder");
    session
        .type_line_until_file("mkdir new-folder", &folder)
        .expect("foreground command");
    let inside: PathBuf = folder.join("inside");
    session
        .type_line_until_file("touch \"$_/inside\"", &inside)
        .expect("foreground command");
}

/// A person who gave a held line up has not agreed to it,
/// so typing it again asks again.
#[test]
fn a_held_line_is_forgotten_after_ctrl_c() {
    for shell in installed_shells("a_held_line_is_forgotten_after_ctrl_c") {
        let mut session = Session::start_observed(shell, &[("r.jsonc", CHANGE_AND_HOLD)], &[]);
        let held: PathBuf = session.home().join("held");
        session.type_line("touch held");
        session
            .answer_at_editor("\x03")
            .expect("drop the held command");
        session.type_line("touch held");
        session.wait_quiet(Duration::from_millis(300));
        assert!(!held.exists(), "shell {shell:?}: {}", session.output());
        session
            .answer_until_file("\r", &held)
            .expect("confirmed command");
    }
}

/// In the menu of completions Enter picks an entry,
/// and the person still wants to go on typing.
#[test]
fn enter_in_the_completion_menu_of_fish_runs_nothing() {
    if !shell_ready(
        Shell::Fish,
        "enter_in_the_completion_menu_of_fish_runs_nothing",
    ) {
        return;
    }
    let mut session = Session::start(Shell::Fish, &[("r.jsonc", CHANGE_AND_HOLD)], &[]);
    for name in ["typed-one", "typed-two"] {
        fs::write(session.home().join(name), "").expect("make a file to complete");
    }
    session.write_text("touch typed-\t\t");
    session.wait_quiet(Duration::from_millis(500));
    session.write_text("\r");
    session.wait_quiet(Duration::from_millis(500));
    let changed: PathBuf = session.home().join("changed-one");
    assert!(!changed.exists(), "{}", session.output());
    session
        .type_line_until_file("", &changed)
        .expect("foreground command");
}

/// People type on while a command is still running,
/// and each of these lines is a command of its own.
#[test]
fn lines_typed_ahead_run_one_by_one() {
    let rules = r#"{"rules":[{"name":"loud","when":"^touch","warn":"seen"}]}"#;
    for shell in installed_shells("lines_typed_ahead_run_one_by_one") {
        let mut session = Session::start(shell, &[("r.jsonc", rules)], &[]);
        session.write_text("sleep 1\r");
        session.wait_quiet(Duration::from_millis(300));
        session.write_text("touch one\rtouch two\rtouch three\r");
        let three: PathBuf = session.home().join("three");
        assert!(
            session.wait_for_file(&three, common::hooks::SHELL_RESPONSE_LIMIT),
            "shell {shell:?}: {}",
            session.output()
        );
        for name in ["one", "two"] {
            assert!(
                session.home().join(name).exists(),
                "shell {shell:?}: {}",
                session.output()
            );
        }
    }
}

/// `ssh host command` reads the start file as well,
/// and a warning there would end up in the output of every such command.
#[test]
fn a_shell_without_a_person_loads_the_hook_in_silence() {
    for shell in installed_shells("a_shell_without_a_person_loads_the_hook_in_silence") {
        let program: PathBuf = shell_path(shell).expect("the shell is installed");
        let folder: PathBuf = before_enter_binary()
            .parent()
            .expect("the program lies in a folder")
            .to_path_buf();
        let output: Output = Command::new(program)
            .args(["-c", hook_line(shell)])
            .env("PATH", format!("{}:/usr/bin:/bin", folder.display()))
            .output()
            .expect("run the shell");
        assert_eq!(
            String::from_utf8_lossy(&output.stderr),
            "",
            "shell {shell:?}"
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "",
            "shell {shell:?}"
        );
    }
}

/// fish draws only what it thinks has changed,
/// so a message printed too early would leave two lines drawn over each other.
#[test]
fn fish_draws_the_new_line_before_the_message() {
    if !shell_ready(Shell::Fish, "fish_draws_the_new_line_before_the_message") {
        return;
    }
    let mut session = Session::start(Shell::Fish, &[("r.jsonc", CHANGE_AND_HOLD)], &[]);
    let before: usize = session.output_len();
    let changed: PathBuf = session.home().join("changed");
    session
        .type_line_until_file("touch typed", &changed)
        .expect("foreground command");
    let output: String = session.output()[before..].to_string();
    let line: Option<usize> = output.find("changed");
    let message: Option<usize> = output.find("you typed");
    assert!(line.is_some() && line < message, "{output}");
}

/// What:
/// A rule file that asks before `touch typed` becomes `touch changed`.
/// Why:
/// The file that exists afterwards tells which of the lines ran.
const ASK: &str = r#"{"rules":[{"name":"ask","when":"^touch typed","rewrite":{"replace":"typed","with":"changed"},"hold":true}]}"#;

/// What:
/// Some keys and the file they should lead to.
/// Why:
/// Every answer is tried the same way,
/// and only these two things differ.
struct Answer {
    /// The keys,
    /// one after another.
    keys: &'static [&'static str],
    /// The file that the line makes,
    /// or `None` when no line should run.
    makes: Option<&'static str>,
}

/// The person has decided when the question is gone,
/// so the shell must do exactly that and be ready for the next line.
#[test]
fn each_answer_does_what_it_says() {
    let answers: [Answer; 14] = [
        Answer {
            keys: &["\r"],
            makes: Some("changed"),
        },
        Answer {
            keys: &["1"],
            makes: Some("changed"),
        },
        Answer {
            keys: &["0"],
            makes: Some("typed"),
        },
        Answer {
            keys: &["\x1b[B", "\r"],
            makes: Some("typed"),
        },
        Answer {
            keys: &["\x1bOB", "\x1bOA", "\r"],
            makes: Some("changed"),
        },
        Answer {
            keys: &["\x1b"],
            makes: None,
        },
        Answer {
            keys: &["\x03"],
            makes: None,
        },
        // No line has this number.
        Answer {
            keys: &["7", "\r"],
            makes: Some("changed"),
        },
        // Terminals with one of the newer encodings send these for Escape,
        // Ctrl+C with and without Num Lock,
        // Ctrl+C in xterm,
        // the arrow down with Num Lock and Enter on the number pad.
        Answer {
            keys: &["\x1b[27u"],
            makes: None,
        },
        Answer {
            keys: &["\x1b[99;5u"],
            makes: None,
        },
        Answer {
            keys: &["\x1b[99;133u"],
            makes: None,
        },
        Answer {
            keys: &["\x1b[27;5;99~"],
            makes: None,
        },
        Answer {
            keys: &["\x1b[1;129B", "\r"],
            makes: Some("typed"),
        },
        Answer {
            keys: &["\x1b[57414u"],
            makes: Some("changed"),
        },
    ];
    for shell in installed_shells("each_answer_does_what_it_says") {
        let mut session = Session::start_observed(shell, &[("r.jsonc", ASK)], &[]);
        for answer in &answers {
            session.type_line("touch typed");
            let (last, preceding) = answer.keys.split_last().expect("an answer has a final key");
            for key in preceding {
                session.answer_and_redraw(key);
            }
            // Consume the accepted command’s own prompt before submitting the next one.
            // A drop has no prompt marker, so wait for its reply at the editor instead.
            if let Some(name) = answer.makes {
                let expected = session.home().join(name);
                session
                    .answer_until_file(last, &expected)
                    .unwrap_or_else(|failure| panic!("keys {:?}: {failure}", answer.keys));
            } else {
                session
                    .answer_at_editor(last)
                    .unwrap_or_else(|failure| panic!("drop keys {:?}: {failure}", answer.keys));
            }
            let next: PathBuf = session.home().join("next");
            session
                .type_line_until_file("touch next", &next)
                .unwrap_or_else(|failure| {
                    panic!("keys {:?} after the answer: {failure}", answer.keys)
                });
            for name in ["typed", "changed"] {
                let path: PathBuf = session.home().join(name);
                assert_eq!(
                    path.exists(),
                    answer.makes == Some(name),
                    "shell {shell:?} keys {:?} file {name}: {}",
                    answer.keys,
                    session.output()
                );
                // The next answer starts without it.
                if answer.makes == Some(name) {
                    fs::remove_file(path).expect("clear the answer's file");
                }
            }
            fs::remove_file(next).expect("clear the following command's file");
        }
    }
}

/// Both lines can be a good start for something else,
/// and whatever comes out of it is a new line for the rules.
#[test]
fn a_line_to_edit_comes_back_to_the_prompt() {
    for shell in installed_shells("a_line_to_edit_comes_back_to_the_prompt") {
        let mut session = Session::start_observed(shell, &[("r.jsonc", ASK)], &[]);
        session.type_line("touch typed");
        session
            .answer_at_editor("\t")
            .expect("return the choice to the editor");
        let changed: PathBuf = session.home().join("changed-more");
        session
            .type_line_until_file("-more", &changed)
            .expect("foreground command");
        session.type_line("touch typed");
        session.answer_and_redraw("\x1b[B");
        session
            .answer_at_editor("\t")
            .expect("return the choice to the editor");
        session.type_line("-again");
        let typed: PathBuf = session.home().join("typed-again");
        session
            .answer_until_file("0", &typed)
            .expect("confirmed command");
    }
}

/// These keys were meant for the next line,
/// or Enter bounced,
/// and nobody has read the question by then.
#[test]
fn keys_typed_ahead_answer_nothing() {
    for shell in installed_shells("keys_typed_ahead_answer_nothing") {
        let mut session = Session::start_observed(shell, &[("r.jsonc", ASK)], &[]);
        session.write_text("touch typed\r\r0\r");
        session.wait_for_question();
        // An accidentally consumed key must have a chance to run the wrong line.
        session.wait_quiet(Duration::from_millis(700));
        for name in ["typed", "changed"] {
            assert!(
                !session.home().join(name).exists(),
                "shell {shell:?} made {name}: {}",
                session.output()
            );
        }
        assert!(
            session.output().contains("was thrown away"),
            "shell {shell:?}: {}",
            session.output()
        );
        let changed: PathBuf = session.home().join("changed");
        session
            .answer_until_file("\r", &changed)
            .expect("confirmed command");
    }
}

/// A rule that holds leaves the decision to the person,
/// also the one between two rules.
#[test]
fn rules_that_clash_and_hold_are_a_choice() {
    let rules = r#"{"rules":[{"parallel":[{"name":"one","when":"^touch typed","rewrite":{"replace":"typed","with":"first"},"hold":true},{"name":"two","when":"^touch typed","rewrite":{"replace":"typed","with":"second"},"hold":true}]}]}"#;
    for shell in installed_shells("rules_that_clash_and_hold_are_a_choice") {
        let mut session = Session::start_observed(shell, &[("r.jsonc", rules)], &[]);
        session.type_line("touch typed");
        let second: PathBuf = session.home().join("second");
        session
            .answer_until_file("2", &second)
            .expect("confirmed command");
        for name in ["first", "typed"] {
            assert!(
                !session.home().join(name).exists(),
                "shell {shell:?} {name}"
            );
        }
    }
}

/// A person can go up in a pasted text before pressing Enter,
/// and the question must not cover the rows below.
#[test]
fn the_question_starts_below_the_whole_text_in_fish() {
    if !shell_ready(
        Shell::Fish,
        "the_question_starts_below_the_whole_text_in_fish",
    ) {
        return;
    }
    let mut session = Session::start_observed(Shell::Fish, &[("r.jsonc", ASK)], &[]);
    session.write_text("\x1b[200~touch typed\ntouch two\ntouch three\x1b[201~");
    session.wait_quiet(Duration::from_millis(300));
    session.write_text("\x1b[A\x1b[A");
    session.wait_quiet(Duration::from_millis(300));
    // Behind the prompt of 3 columns and the 11 letters of the first line.
    session.put_cursor_in_column(15);
    let before: usize = session.output_len();
    session.write_text("\r");
    assert!(
        session.wait_for_output_after(before, "\x1b[6n", common::hooks::SHELL_RESPONSE_LIMIT)
            && session.wait_for_output_after(
                before,
                "\x1b7\x1b[2B\r\n",
                common::hooks::SHELL_RESPONSE_LIMIT
            ),
        "{:?}",
        &session.output()[before..]
    );
    let last: PathBuf = session.home().join("three");
    session
        .answer_until_file("\r", &last)
        .expect("confirmed command");
}

/// What:
/// A line for a stand-in that is about to crash on purpose.
/// Why:
/// systemd saves a crash dump even with `ulimit -c 0`,
/// which fills the owner's disk and keeps the dying program for about half a second.
/// The kernel starts no dump at all when the limit is exactly one byte,
/// and `ulimit` cannot say one byte because it counts in blocks.
const NO_CRASH_DUMP: &str = "prlimit --core=1 --pid $$ 2> /dev/null || ulimit -c 0";

/// Waits until the stand-in that wrote its process number into this file has ended.
/// A pause in the output does not show that:
/// a dying program is silent too,
/// and a key pressed then goes to it and not to the shell.
fn wait_until_it_has_ended(its_number: &Path) -> bool {
    let deadline: Instant = Instant::now() + common::hooks::SHELL_RESPONSE_LIMIT;
    while Instant::now() < deadline {
        let number: String = fs::read_to_string(its_number).unwrap_or_default();
        // The shell makes the file before the number is in it.
        if number.ends_with('\n') && !Path::new("/proc").join(number.trim()).exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    return false;
}

/// Whatever ends the program while it asks,
/// nobody has agreed to the line then.
/// The shell has to work as before,
/// and that includes Ctrl+C.
#[test]
fn a_line_does_not_run_when_the_program_dies_while_asking() {
    for shell in installed_shells("a_line_does_not_run_when_the_program_dies_while_asking") {
        for signal in ["KILL", "TERM", "QUIT", "SEGV"] {
            let mut session = Session::start(shell, &[("r.jsonc", ASK)], &[]);
            let its_number: PathBuf = session.home().join("its-number");
            session.replace_program(&format!(
                "#!/bin/sh\n{NO_CRASH_DUMP}\ncat > /dev/null\necho ask\nstty raw -echo < /dev/tty\necho $$ > \"{}\"\nkill -{signal} $$\n",
                its_number.display()
            ));
            session.type_line("touch typed");
            assert!(
                wait_until_it_has_ended(&its_number),
                "shell {shell:?} signal {signal}: {}",
                session.output()
            );
            session.wait_quiet(Duration::from_millis(400));
            let typed: PathBuf = session.home().join("typed");
            assert!(
                !typed.exists(),
                "shell {shell:?} signal {signal}: {}",
                session.output()
            );
            // Ctrl+C drops the line that is still there.
            session.write_text("\x03");
            session.wait_quiet(Duration::from_millis(300));
            session.restore_program();
            let next: PathBuf = session.home().join("next");
            session
                .type_line_until_file("touch next", &next)
                .unwrap_or_else(|failure| panic!("signal {signal}: {failure}"));
            assert!(!typed.exists(), "shell {shell:?} signal {signal}");
        }
    }
}

/// A program that does not work must not keep anyone from working,
/// so a line nobody was asked about runs.
#[test]
fn a_line_runs_when_the_program_dies_without_asking() {
    for shell in installed_shells("a_line_runs_when_the_program_dies_without_asking") {
        let mut session = Session::start(shell, &[("r.jsonc", ASK)], &[]);
        session.replace_program(&format!(
            "#!/bin/sh\n{NO_CRASH_DUMP}\ncat > /dev/null\nkill -SEGV $$\n"
        ));
        let typed: PathBuf = session.home().join("typed");
        session
            .type_line_until_file("touch typed", &typed)
            .expect("foreground command");
    }
}

/// A person who knows the answer does not want to wait for anything,
/// so each key counts as soon as the question stands.
#[test]
fn a_key_counts_as_soon_as_the_question_stands() {
    for shell in installed_shells("a_key_counts_as_soon_as_the_question_stands") {
        for (keys, makes) in [
            ("\r", "changed"),
            ("0", "typed"),
            // Two keys so close together that they arrive as one piece.
            ("\x1b[B\r", "typed"),
            ("\x1b[B\x1b[A\r", "changed"),
        ] {
            let mut session = Session::start_observed(shell, &[("r.jsonc", ASK)], &[]);
            session.write_text("touch typed\r");
            assert!(
                session.wait_for_output_after(
                    0,
                    "Esc/Ctrl+C drop",
                    common::hooks::SHELL_RESPONSE_LIMIT
                ),
                "shell {shell:?}: {}",
                session.output()
            );
            let made: PathBuf = session.home().join(makes);
            session
                .answer_until_file(keys, &made)
                .expect("foreground command");
        }
    }
}

/// The question takes only the answer,
/// and what is typed behind it is for the shell.
#[test]
fn what_is_typed_after_the_answer_goes_to_the_shell() {
    for shell in installed_shells("what_is_typed_after_the_answer_goes_to_the_shell") {
        let mut session = Session::start(shell, &[("r.jsonc", ASK)], &[]);
        session.write_text("touch typed\r");
        assert!(
            session.wait_for_output_after(
                0,
                "Esc/Ctrl+C drop",
                common::hooks::SHELL_RESPONSE_LIMIT
            ),
            "shell {shell:?}: {}",
            session.output()
        );
        session.write_text("1touch next\r");
        for name in ["changed", "next"] {
            let made: PathBuf = session.home().join(name);
            assert!(
                session.wait_for_file(&made, common::hooks::SHELL_RESPONSE_LIMIT),
                "shell {shell:?} {name}: {}",
                session.output()
            );
        }
    }
}

/// A pasted text can hold a digit or a line end,
/// and nobody means it as an answer.
/// The terminal marks such a text when it was asked to.
#[test]
fn a_text_pasted_into_the_question_answers_nothing() {
    for shell in installed_shells("a_text_pasted_into_the_question_answers_nothing") {
        let mut session = Session::start_observed(shell, &[("r.jsonc", ASK)], &[]);
        session.write_text("touch typed\r");
        assert!(
            session.wait_for_output_after(
                0,
                "Esc/Ctrl+C drop",
                common::hooks::SHELL_RESPONSE_LIMIT
            ),
            "shell {shell:?}: {}",
            session.output()
        );
        let output: String = session.output();
        let question: usize = output.find("Esc/Ctrl+C drop").expect("the question");
        let (on, off): (Option<usize>, Option<usize>) = (
            output[..question].rfind("\x1b[?2004h"),
            output[..question].rfind("\x1b[?2004l"),
        );
        assert!(on.is_some() && on > off, "shell {shell:?}: {output:?}");
        for part in ["\x1b[200~1\r", "0\r\x1b[201~"] {
            session.write_text(part);
            session.wait_quiet(Duration::from_millis(300));
        }
        for name in ["typed", "changed"] {
            assert!(
                !session.home().join(name).exists(),
                "shell {shell:?} made {name}: {}",
                session.output()
            );
        }
        let changed: PathBuf = session.home().join("changed");
        session
            .answer_until_file("\r", &changed)
            .expect("foreground command");
    }
}

/// With vi keys Enter goes back to the mode for typing.
/// When that is lost,
/// the first letters of the next command move the cursor or delete something.
#[test]
fn the_next_command_can_be_typed_after_enter_in_a_vi_mode() {
    for shell in installed_shells("the_next_command_can_be_typed_after_enter_in_a_vi_mode") {
        let vi_keys: String = String::from(match shell {
            Shell::Bash => "set -o vi",
            Shell::Zsh => "bindkey -v",
            Shell::Fish => "fish_vi_key_bindings",
            Shell::Pwsh => "Set-PSReadLineOption -EditMode Vi",
        });
        // Escape goes to the mode for commands,
        // and `R` from there to the one that replaces.
        for keys in ["\x1b", "\x1bR"] {
            // bash runs the line in its mode for replacing without looking at any binding.
            if shell == Shell::Bash && keys.ends_with('R') {
                continue;
            }
            let mut session =
                Session::start_observed(shell, &[("r.jsonc", ASK)], std::slice::from_ref(&vi_keys));
            for (line, is_held) in [
                ("touch first", false),
                ("touch typed", true),
                ("touch last", false),
            ] {
                session.write_text(line);
                session.wait_quiet(Duration::from_millis(300));
                for key in keys.chars() {
                    let before: usize = session.output_len();
                    session.write_text(&key.to_string());
                    if shell == Shell::Fish {
                        // fish shows each mode with a shape of the cursor:
                        // 2 is a block and 4 an underline.
                        let shape: &str = if key == 'R' { "\x1b[4 q" } else { "\x1b[2 q" };
                        assert!(
                            session.wait_for_output_after(
                                before,
                                shape,
                                common::hooks::SHELL_RESPONSE_LIMIT
                            ),
                            "keys {keys:?} line {line:?}: {:?}",
                            session.output()
                        );
                    }
                    // Escape and a letter right behind it would be Alt with that letter.
                    session.wait_quiet(Duration::from_millis(700));
                }
                let made = session.home().join(line.trim_start_matches("touch "));
                let completed = if is_held {
                    session.write_text("\r");
                    session.answer_until_file("0", &made)
                } else {
                    session.type_line_until_file("", &made)
                };
                completed.unwrap_or_else(|failure| panic!("vi keys {keys:?}: {failure}"));
                session.wait_quiet(Duration::from_millis(300));
            }
        }
    }
}

/// What:
/// Types a line that a rule holds and waits until the question stands.
/// Why:
/// Several tests do something to an open question,
/// and each needs a shell of its own for it.
fn session_with_open_question(shell: Shell) -> Session {
    let mut session = Session::start_observed(shell, &[("r.jsonc", ASK)], &[]);
    session.write_text("touch typed\r");
    assert!(
        session.wait_for_output_after(0, "Esc/Ctrl+C drop", common::hooks::SHELL_RESPONSE_LIMIT),
        "shell {shell:?}: {}",
        session.output()
    );
    return session;
}

/// What:
/// Fails when one of these files is there.
/// Why:
/// A file says which line has run,
/// and the screen does not.
fn assert_none_exist(
    session: &Session,
    names: &[&str],
    what: &str,
) {
    for name in names {
        assert!(
            !session.home().join(name).exists(),
            "{what} made {name}: {:?}",
            session.output()
        );
    }
}

/// A tool can send a long text right behind Enter.
/// Its beginning is there before the question and the rest comes later,
/// and none of it may be read as keys.
#[test]
fn a_paste_that_is_on_its_way_when_the_question_opens_runs_nothing() {
    for shell in installed_shells("a_paste_that_is_on_its_way_when_the_question_opens_runs_nothing")
    {
        let mut session = Session::start_observed(shell, &[("r.jsonc", ASK)], &[]);
        session.write_text("touch typed\r\x1b[200~touch pasted0\n");
        std::thread::sleep(Duration::from_millis(700));
        // Far more than a terminal holds at once,
        // which is 4096 bytes on Linux.
        let rest: String = (1..1000)
            .map(|number| return format!("1\ntouch pasted{number}\n"))
            .collect();
        session.write_text(&format!("{rest}\x1b[201~"));
        session.wait_quiet(Duration::from_millis(500));
        let names: Vec<&str> = vec!["typed", "changed", "pasted0", "pasted1", "pasted999"];
        assert_none_exist(&session, &names, &format!("{shell:?}"));
        let changed: PathBuf = session.home().join("changed");
        session
            .answer_until_file("1", &changed)
            .expect("confirmed command");
        session.wait_quiet(Duration::from_millis(500));
        assert_none_exist(
            &session,
            &["typed", "pasted0", "pasted1", "pasted999"],
            &format!("{shell:?}"),
        );
    }
}

/// A slow connection can cut a key into pieces.
/// Ctrl+Down has a 1 in it,
/// which is also the number of a line.
#[test]
fn a_key_that_arrives_in_pieces_is_no_answer() {
    for shell in installed_shells("a_key_that_arrives_in_pieces_is_no_answer") {
        for pieces in [["\x1b[", "1;5B"], ["\x1b[1", "~"], ["\x1bO", "P"]] {
            let mut session = session_with_open_question(shell);
            for piece in pieces {
                session.write_text(piece);
                std::thread::sleep(Duration::from_millis(200));
            }
            session.wait_quiet(Duration::from_millis(300));
            assert_none_exist(
                &session,
                &["typed", "changed"],
                &format!("{shell:?} {pieces:?}"),
            );
            let typed: PathBuf = session.home().join("typed");
            session
                .answer_until_file("0", &typed)
                .expect("foreground command");
        }
    }
}

/// A text that was copied from a terminal can hold the character of Ctrl+C.
#[test]
fn ctrl_c_inside_a_pasted_text_is_no_answer() {
    for shell in installed_shells("ctrl_c_inside_a_pasted_text_is_no_answer") {
        let mut session = session_with_open_question(shell);
        session.write_text("\x1b[200~one\x03touch pasted\r\x1b[201~");
        session.wait_quiet(Duration::from_millis(400));
        assert_none_exist(
            &session,
            &["typed", "changed", "pasted"],
            &format!("{shell:?}"),
        );
        let changed: PathBuf = session.home().join("changed");
        session
            .answer_until_file("1", &changed)
            .expect("foreground command");
    }
}

/// A pasted text whose end never comes must not lock anyone in.
#[test]
fn ctrl_c_ends_a_paste_that_never_ends() {
    for shell in installed_shells("ctrl_c_ends_a_paste_that_never_ends") {
        // The second one is Ctrl+C in a newer encoding.
        for key in ["\x03", "\x1b[99;5u"] {
            let mut session = session_with_open_question(shell);
            session.write_text("\x1b[200~one");
            session.wait_quiet(Duration::from_millis(300));
            session.write_text(key);
            session.wait_quiet(Duration::from_millis(400));
            let next: PathBuf = session.home().join("next");
            session
                .type_line_until_file("touch next", &next)
                .unwrap_or_else(|failure| panic!("key {key:?}: {failure}"));
            assert_none_exist(
                &session,
                &["typed", "changed"],
                &format!("{shell:?} {key:?}"),
            );
        }
    }
}

/// A signal can interrupt the waiting for a key without ending the program,
/// and then the question goes on.
/// The first `SEGV` from outside is such a signal in every Rust program.
#[test]
fn a_signal_that_interrupts_the_question_runs_nothing() {
    for shell in installed_shells("a_signal_that_interrupts_the_question_runs_nothing") {
        let mut session = session_with_open_question(shell);
        session.signal_asking_program("SEGV");
        session.wait_quiet(Duration::from_millis(400));
        assert_none_exist(&session, &["typed", "changed"], &format!("{shell:?}"));
        let typed: PathBuf = session.home().join("typed");
        session
            .answer_until_file("0", &typed)
            .expect("foreground command");
    }
}

/// After a drop the prompt is empty,
/// and what is typed there is a new command and not keys for moving around.
#[test]
fn the_next_command_can_be_typed_after_a_drop_in_a_vi_mode() {
    for shell in installed_shells("the_next_command_can_be_typed_after_a_drop_in_a_vi_mode") {
        let vi_keys: String = String::from(match shell {
            Shell::Bash => "set -o vi",
            Shell::Zsh => "bindkey -v",
            Shell::Fish => "fish_vi_key_bindings",
            Shell::Pwsh => "Set-PSReadLineOption -EditMode Vi",
        });
        let mut session =
            Session::start_observed(shell, &[("r.jsonc", ASK)], std::slice::from_ref(&vi_keys));
        session.write_text("touch typed");
        session.wait_quiet(Duration::from_millis(300));
        // Escape and Enter together would be another key.
        session.write_text("\x1b");
        session.wait_quiet(Duration::from_millis(700));
        session.write_text("\r");
        session
            .answer_at_editor("\x1b")
            .expect("drop the line in vi mode");
        let next: PathBuf = session.home().join("next");
        session
            .type_line_until_file("touch next", &next)
            .expect("foreground command");
        assert_none_exist(&session, &["typed", "changed"], &format!("{shell:?}"));
    }
}

/// fish runs this function after all start files,
/// so a binding in it comes later than the hook.
#[test]
fn a_binding_in_fish_user_key_bindings_is_kept_and_checked() {
    if !shell_ready(
        Shell::Fish,
        "a_binding_in_fish_user_key_bindings_is_kept_and_checked",
    ) {
        return;
    }
    let function: String = String::from(
        "function fish_user_key_bindings; bind enter 'echo > $HOME/mine' execute; end",
    );
    let mut session = Session::start_observed(
        Shell::Fish,
        &[("r.jsonc", ASK)],
        std::slice::from_ref(&function),
    );
    session.type_line("touch typed");
    let changed = session.home().join("changed");
    session
        .answer_until_file("1", &changed)
        .expect("run the selected command");
    assert!(
        session.home().join("mine").exists(),
        "the old fish binding did not run"
    );
    assert_none_exist(&session, &["typed"], "fish");
}
