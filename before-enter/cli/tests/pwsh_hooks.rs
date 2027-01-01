//! What:
//! The PowerShell 7 hook proven in a real pwsh 7 through a pseudo-terminal.
//! Why:
//! PSReadLine owns Enter,
//! and only a real pwsh shows that a line is checked,
//! warned about,
//! held or rewritten,
//! that a held line stays in the editor,
//! and that the hook works beside another Enter handler in either loading order.

use monochromatic_empty_home as _;

mod common;

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes and lists files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// A command that ran leaves a line in a file,
/// and the tests read and prepare those files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the Unix mode bits.
/// What:
/// `PermissionsExt` adds the numeric modes of Unix,
/// such as `0o755`,
/// to the file permissions of the standard library.
/// Why:
/// Stand-in scripts and the real program have to be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Tests name marker files and pass borrowed paths to helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it.
/// It never goes through a shell,
/// so no argument has to be quoted.
/// Why:
/// One test runs a pwsh without a person to prove the hook stays silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the result of a finished program.
/// What:
/// `Output` is the exit code together with both outputs.
/// Why:
/// Such a shell must print nothing,
/// and here is what it printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// Import the length of time.
/// What:
/// `Duration` is a length of time with its unit built in.
/// Why:
/// Every wait for a shell has a limit,
/// so a broken hook fails a test instead of blocking it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import which shell a line belongs to.
/// What:
/// `Shell::Pwsh` names PowerShell 7 or newer in the shared shell driver.
/// Why:
/// Every session here types into a real pwsh in a disposable home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// Import the pseudo-terminal session driver.
/// What:
/// `Session` starts a shell with a start file,
/// rules and a history of its own,
/// and types lines into a real terminal.
/// Why:
/// Whether a hook works can only be seen by typing into a real shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Session } from './common/hooks.ts';
/// ```
use crate::common::hooks::Session;

/// Import the line a person puts into a start file.
/// What:
/// `hook_line` gives the line that loads the hook in each shell.
/// Why:
/// A person can load the hook a second time by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hookLine } from './common/hooks.ts';
/// ```
use crate::common::hooks::hook_line;

/// Import the installed-shell check.
/// What:
/// `shell_path` finds pwsh on the test's search path or in this checkout's toolchain folder.
/// Why:
/// A shell that is not installed cannot be tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellPath } from './common/hooks.ts';
/// ```
use crate::common::hooks::shell_path;

/// One line of a PowerShell function that appends to a file under the home.
fn append_pwsh_function(
    name: &str,
    file: &str,
) -> String {
    return format!(
        "function global:{name} {{ [System.IO.File]::AppendAllText((Join-Path $HOME '{file}'), \"ran`n\") }}"
    );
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

/// Returns true and prints the skip reason when pwsh is missing.
fn pwsh_ready(case: &str) -> bool {
    if shell_path(Shell::Pwsh).is_some() {
        return true;
    }
    println!("skipping pwsh case {case}: pwsh is not installed");
    return false;
}

/// A rule file that rewrites `touch typed` to `touch changed` and holds `touch held`.
const CHANGE_AND_HOLD: &str = r#"{"rules":[{"name":"change","when":"^touch typed","rewrite":{"replace":"typed","with":"changed"}},{"name":"hold","when":"^touch held","hold":true}]}"#;

/// A rule file that asks before `touch typed` becomes `touch changed`.
const ASK: &str = r#"{"rules":[{"name":"ask","when":"^touch typed","rewrite":{"replace":"typed","with":"changed"},"hold":true}]}"#;

/// The hook puts a step between Enter and the command,
/// and that step must neither swallow a line nor run it again.
#[test]
fn a_line_runs_exactly_once_in_pwsh() {
    if !pwsh_ready("a_line_runs_exactly_once_in_pwsh") {
        return;
    }
    let extra: Vec<String> = vec![append_pwsh_function("counted", "counted.log")];
    let mut session = Session::start(Shell::Pwsh, &[], &extra);
    let log_path: PathBuf = session.home().join("counted.log");
    session
        .type_line_until_file("counted", &log_path)
        .expect("foreground command");
    assert_eq!(line_count(&log_path), 1);
}

/// A rewrite replaces the typed line in real pwsh.
#[test]
fn a_rewritten_line_replaces_the_typed_one_in_pwsh() {
    if !pwsh_ready("a_rewritten_line_replaces_the_typed_one_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"typed-to-rewritten","when":"^typed(?:\\s|$)","rewrite":{"replace":"^typed","with":"rewritten"}}]}"#;
    let extra: Vec<String> = vec![
        append_pwsh_function("typed", "typed.log"),
        append_pwsh_function("rewritten", "rewritten.log"),
    ];
    let mut session = Session::start(Shell::Pwsh, &[("rules.jsonc", rules)], &extra);
    let rewritten_log: PathBuf = session.home().join("rewritten.log");
    let typed_log: PathBuf = session.home().join("typed.log");
    session
        .type_line_until_file("typed", &rewritten_log)
        .expect("foreground command");
    assert!(!typed_log.exists(), "{}", session.output());
}

/// A held line does not run until the person confirms it,
/// and the question shows both lines.
#[test]
fn a_held_line_does_not_run_until_it_is_confirmed_in_pwsh() {
    if !pwsh_ready("a_held_line_does_not_run_until_it_is_confirmed_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"hold-counted","when":"^counted(?:\\s|$)","warn":"held line","hold":true}]}"#;
    let extra: Vec<String> = vec![append_pwsh_function("counted", "counted.log")];
    let mut session = Session::start_observed(Shell::Pwsh, &[("rules.jsonc", rules)], &extra);
    let log: PathBuf = session.home().join("counted.log");
    session.type_line("counted");
    assert!(!log.exists(), "ran a held line: {}", session.output());
    assert!(
        session.output().contains("hold-counted"),
        "{}",
        session.output()
    );
    session
        .answer_until_file("\r", &log)
        .expect("confirmed command");
    assert_eq!(line_count(&log), 1);
    session.type_line("counted");
    assert_eq!(line_count(&log), 1, "{}", session.output());
    session
        .answer_until_file("\r", &log)
        .expect("second confirmation");
    assert_eq!(line_count(&log), 2);
}

/// A held rewrite shows both lines and runs the new one.
#[test]
fn a_held_rewrite_shows_both_lines_and_runs_the_new_one_in_pwsh() {
    if !pwsh_ready("a_held_rewrite_shows_both_lines_and_runs_the_new_one_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"typed-to-rewritten","when":"^typed(?:\\s|$)","rewrite":{"replace":"^typed","with":"rewritten"},"hold":true}]}"#;
    let extra: Vec<String> = vec![
        append_pwsh_function("typed", "typed.log"),
        append_pwsh_function("rewritten", "rewritten.log"),
    ];
    let mut session = Session::start_observed(Shell::Pwsh, &[("rules.jsonc", rules)], &extra);
    let rewritten_log: PathBuf = session.home().join("rewritten.log");
    let before: usize = session.output_len();
    session.type_line("typed");
    assert!(
        session.wait_for_output_after(
            before,
            "as you typed it",
            crate::common::hooks::SHELL_RESPONSE_LIMIT
        ),
        "{}",
        session.output()
    );
    session.wait_quiet(Duration::from_millis(300));
    assert!(!rewritten_log.exists(), "{}", session.output());
    session
        .answer_until_file("\r", &rewritten_log)
        .expect("confirmed command");
    assert_eq!(line_count(&rewritten_log), 1);
    assert!(!session.home().join("typed.log").exists());
}

/// The text for afterwards stays on the screen when the changed line ran,
/// and is not shown when the typed one did.
#[test]
fn a_text_for_afterwards_stays_when_the_changed_line_ran_in_pwsh() {
    if !pwsh_ready("a_text_for_afterwards_stays_when_the_changed_line_ran_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"typed-to-rewritten","rewrite":{"replace":"^typed","with":"rewritten"},"hold":true,"afterwards":"bring it back with undo"}]}"#;
    let extra: Vec<String> = vec![
        append_pwsh_function("typed", "typed.log"),
        append_pwsh_function("rewritten", "rewritten.log"),
    ];
    let mut session = Session::start_observed(Shell::Pwsh, &[("rules.jsonc", rules)], &extra);
    let typed_log: PathBuf = session.home().join("typed.log");
    let rewritten_log: PathBuf = session.home().join("rewritten.log");
    session.type_line("typed");
    session
        .answer_until_file("0", &typed_log)
        .expect("the line as it was typed");
    session.wait_quiet(Duration::from_millis(300));
    assert!(
        !session.output().contains("bring it back"),
        "{}",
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
            crate::common::hooks::SHELL_RESPONSE_LIMIT
        ),
        "{}",
        session.output()
    );
}

/// The hook works beside another Enter handler in either loading order.
#[test]
fn both_enter_handlers_work_in_either_loading_order() {
    if !pwsh_ready("both_enter_handlers_work_in_either_loading_order") {
        return;
    }
    // A second Enter handler with the pattern async-prompt uses:
    // save the handler that was there, and call it from the new one.
    let second_hook = r#"
$__test_second_handler = $null
$__test_type = [Microsoft.PowerShell.PSConsoleReadLine]
$__test_static = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Static
$__test_singleton = $__test_type.GetField('_singleton', $__test_static).GetValue($null)
$__test_instance = [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
$__test_table = $__test_type.GetField('_dispatchTable', $__test_instance).GetValue($__test_singleton)
foreach ($__test_entry in $__test_table.GetEnumerator()) {
  if ($__test_entry.Key.ToString() -eq 'Enter') {
    $__test_handler = $__test_entry.Value
    $__test_handler_type = $__test_handler.GetType()
    $__test_all = [System.Reflection.BindingFlags]::Public -bor [System.Reflection.BindingFlags]::NonPublic -bor [System.Reflection.BindingFlags]::Instance
    $__test_second_handler = [pscustomobject]@{
      ScriptBlock = $__test_handler_type.GetField('ScriptBlock', $__test_all).GetValue($__test_handler)
      Action = $__test_handler_type.GetField('Action', $__test_all).GetValue($__test_handler)
      Brief = [string]$__test_handler_type.GetField('BriefDescription', $__test_all).GetValue($__test_handler)
    }
  }
}
$global:__test_second_previous = $__test_second_handler
Set-PSReadLineKeyHandler -Key Enter -ScriptBlock {
  param($key, $arg)
  [System.IO.File]::AppendAllText((Join-Path $HOME 'second-hook.log'), "enter`n")
  $__test_previous = $global:__test_second_previous
  if ($null -eq $__test_previous) {
    [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($key, $arg)
    return
  }
  if ($null -ne $__test_previous.ScriptBlock) {
    $null = & $__test_previous.ScriptBlock $key $arg
    return
  }
  if ($__test_previous.Brief -eq 'AcceptLine') {
    [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($key, $arg)
    return
  }
  if ($null -ne $__test_previous.Action) {
    $null = $__test_previous.Action.Invoke($key, $arg)
    return
  }
  [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($key, $arg)
}
"#;
    let before_hook_line: String =
        String::from("Invoke-Expression (& before-enter init pwsh | Out-String)");
    for order in 0..2 {
        let extra: Vec<String> = if order == 0 {
            vec![before_hook_line.clone(), String::from(second_hook)]
        } else {
            vec![String::from(second_hook), before_hook_line.clone()]
        };
        let mut session = Session::start(Shell::Pwsh, &[("r.jsonc", CHANGE_AND_HOLD)], &extra);
        let changed: PathBuf = session.home().join("changed");
        session
            .type_line_until_file("touch typed", &changed)
            .unwrap_or_else(|failure| panic!("order {order}: {failure}"));
        let held: PathBuf = session.home().join("held");
        session.type_line("touch held");
        session
            .answer_until_file("\r", &held)
            .unwrap_or_else(|failure| panic!("order {order} held: {failure}"));
        assert!(
            session.home().join("second-hook.log").exists(),
            "order {order}: second hook lost: {}",
            session.output()
        );
        assert!(!session.home().join("typed").exists(), "order {order}");
    }
}

/// What happens to a held line when the person drops it.
#[test]
fn a_dropped_line_stays_out_of_the_editor_and_the_next_line_runs() {
    if !pwsh_ready("a_dropped_line_stays_out_of_the_editor_and_the_next_line_runs") {
        return;
    }
    let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", CHANGE_AND_HOLD)], &[]);
    let held: PathBuf = session.home().join("held");
    session.type_line("touch held");
    session
        .answer_at_editor("\x03")
        .expect("drop the held command");
    session.type_line("touch held");
    session.wait_quiet(Duration::from_millis(300));
    assert!(!held.exists(), "{}", session.output());
    session
        .answer_until_file("\r", &held)
        .expect("confirmed command");
    assert!(held.exists());
}

/// A broken rule file and a failing program both let the line run as typed.
#[test]
fn broken_rules_and_a_failing_program_let_the_line_run_in_pwsh() {
    if !pwsh_ready("broken_rules_and_a_failing_program_let_the_line_run_in_pwsh") {
        return;
    }
    let extra: Vec<String> = vec![append_pwsh_function("ran", "ran.log")];
    let mut session = Session::start(Shell::Pwsh, &[("broken.jsonc", "{not json")], &extra);
    let log: PathBuf = session.home().join("ran.log");
    session
        .type_line_until_file("ran", &log)
        .expect("foreground command");
    assert_eq!(line_count(&log), 1);
    assert!(
        session.output().contains("not valid .jsonc"),
        "{}",
        session.output()
    );
    session.replace_program("#!/bin/sh\nprintf 'fail-test' >&2\nexit 1\n");
    session
        .type_line_until_file("ran", &log)
        .expect("foreground command");
    assert_eq!(line_count(&log), 2);
}

/// After an update the program can be gone for a while,
/// and the shell has to stay usable without a warning at every Enter.
#[test]
fn a_missing_program_is_reported_once_per_session_in_pwsh() {
    if !pwsh_ready("a_missing_program_is_reported_once_per_session_in_pwsh") {
        return;
    }
    let extra: Vec<String> = vec![append_pwsh_function("ran", "ran.log")];
    let mut session = Session::start(Shell::Pwsh, &[], &extra);
    let log: PathBuf = session.home().join("ran.log");
    session.remove_program();
    session
        .type_line_until_file("ran", &log)
        .expect("foreground command");
    session
        .type_line_until_file("ran", &log)
        .expect("program fallback");
    assert_eq!(line_count(&log), 2);
    assert_eq!(
        session.count_output("before-enter: command not found"),
        1,
        "{}",
        session.output()
    );
}

/// Loading the hook again changes nothing.
#[test]
fn loading_the_hook_again_changes_nothing_in_pwsh() {
    if !pwsh_ready("loading_the_hook_again_changes_nothing_in_pwsh") {
        return;
    }
    let mut session = Session::start(Shell::Pwsh, &[("r.jsonc", CHANGE_AND_HOLD)], &[]);
    session.type_line(hook_line(Shell::Pwsh));
    session.type_line(hook_line(Shell::Pwsh));
    let changed: PathBuf = session.home().join("changed");
    session
        .type_line_until_file("touch typed", &changed)
        .expect("foreground command");
    assert!(
        !session.home().join("typed").exists(),
        "{}",
        session.output()
    );
    assert!(!session.output().contains("nest"), "{}", session.output());
}

/// A command that creates a file before it finishes is waited for until the prompt returns.
#[test]
fn a_late_line_is_waited_for_in_pwsh() {
    if !pwsh_ready("a_late_line_is_waited_for_in_pwsh") {
        return;
    }
    let extra: Vec<String> = vec![String::from(
        "function global:late { Start-Sleep -Milliseconds 500; [System.IO.File]::AppendAllText((Join-Path $HOME 'late.log'), \"ran`n\") }",
    )];
    let mut session = Session::start(Shell::Pwsh, &[], &extra);
    let log: PathBuf = session.home().join("late.log");
    session.type_line("late");
    assert_eq!(file_text(&log), "ran\n", "{}", session.output());
}

/// A line typed a second time is checked again.
#[test]
fn each_answer_does_what_it_says_in_pwsh() {
    if !pwsh_ready("each_answer_does_what_it_says_in_pwsh") {
        return;
    }
    let answers: [(&[&str], Option<&str>); 6] = [
        (&["\r"], Some("changed")),
        (&["1"], Some("changed")),
        (&["0"], Some("typed")),
        (&["\x1b[B", "\r"], Some("typed")),
        (&["\x1b"], None),
        (&["\x03"], None),
    ];
    for (keys, makes) in answers {
        let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
        session.type_line("touch typed");
        let (last, preceding) = keys.split_last().expect("an answer has a final key");
        for key in preceding {
            session.answer_and_redraw(key);
        }
        if let Some(name) = makes {
            let expected = session.home().join(name);
            session
                .answer_until_file(last, &expected)
                .unwrap_or_else(|failure| panic!("keys {keys:?}: {failure}"));
        } else {
            session
                .answer_at_editor(last)
                .unwrap_or_else(|failure| panic!("keys {keys:?}: {failure}"));
        }
        if let Some(name) = makes {
            assert!(session.home().join(name).exists(), "keys {keys:?}");
        }
        assert!(!session.home().join("typed").exists() || makes == Some("typed"));
    }
}

/// A line without a person at the keyboard loads the hook in silence.
#[test]
fn a_shell_without_a_person_loads_the_hook_in_silence_in_pwsh() {
    let Some(program): Option<PathBuf> = shell_path(Shell::Pwsh) else {
        println!("skipping pwsh silence case: pwsh is not installed");
        return;
    };
    let folder: PathBuf = crate::common::hooks::before_enter_binary()
        .parent()
        .expect("the program lies in a folder")
        .to_path_buf();
    let output: Output = Command::new(program)
        .args(["-NoProfile", "-Command", hook_line(Shell::Pwsh)])
        .env("PATH", format!("{}:/usr/bin:/bin", folder.display()))
        .output()
        .expect("run pwsh");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
}

/// A quote,
/// a backtick,
/// a dollar sign,
/// a line break and non-ASCII text reach a program through a rule's env value as text and run nothing.
#[test]
fn an_env_value_reaches_pwsh_as_text_and_runs_nothing_in_pwsh() {
    if !pwsh_ready("an_env_value_reaches_pwsh_as_text_and_runs_nothing_in_pwsh") {
        return;
    }
    let value: &str = "a b $ `touch pwned` $(touch pwned) 'q' \"d\"\nnew\té日本語😀\u{2019}; touch pwned; \u{2018}";
    let mut out: String = String::new();
    for character in value.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    let rules: String = format!(
        "{{\"rules\":[{{\"name\":\"set-value\",\"when\":\"^printenv\\\\s+VALUE(?:\\\\s|$)\",\"env\":{{\"VALUE\":\"{out}\"}}}}]}}"
    );
    let program: PathBuf = shell_path(Shell::Pwsh).expect("pwsh is installed");
    let (home, rule_folder) = common::home_with_rules(&[("value.jsonc", &rules)]);
    let compiled = common::compile_rules(&rule_folder);
    let result = before_enter::applying_rules_to_a_line::applying_every_rule::evaluate(
        &compiled,
        "printenv VALUE",
        Shell::Pwsh,
        None,
    );
    let output: Output = Command::new(program)
        .args(["-NoProfile", "-Command", &result.line])
        .env("HOME", home.path())
        .env_remove("BEFORE_ENTER")
        .output()
        .expect("run pwsh");
    assert!(
        output.status.success(),
        "line {:?} stderr {:?}",
        result.line,
        String::from_utf8_lossy(&output.stderr)
    );
    let mut expected: Vec<u8> = value.as_bytes().to_vec();
    expected.push(b'\n');
    assert_eq!(output.stdout, expected, "line {:?}", result.line);
    assert!(!home.path().join("pwned").exists());
}

/// A rule that changes nothing but upper and lower case counts,
/// although PowerShell itself takes both texts for the same.
#[test]
fn a_rewrite_that_only_changes_the_case_counts_in_pwsh() {
    if !pwsh_ready("a_rewrite_that_only_changes_the_case_counts_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"upper-case-option","when":"^note(?:\\s|$)","rewrite":{"replace":"word","with":"WORD"}}]}"#;
    let extra: Vec<String> = vec![String::from(
        "function global:note { [System.IO.File]::AppendAllText((Join-Path $HOME 'note.log'), \"$args`n\") }",
    )];
    let mut session = Session::start(Shell::Pwsh, &[("rules.jsonc", rules)], &extra);
    let log: PathBuf = session.home().join("note.log");
    session
        .type_line_until_file("note word", &log)
        .expect("foreground command");
    assert_eq!(file_text(&log), "WORD\n", "{}", session.output());
}

/// A held line is asked about and then kept in the editor when the person edits it.
#[test]
fn an_edited_line_stays_in_the_editor_in_pwsh() {
    if !pwsh_ready("an_edited_line_stays_in_the_editor_in_pwsh") {
        return;
    }
    let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
    session.type_line("touch typed");
    session
        .answer_at_editor("\t")
        .expect("return the choice to the editor");
    let changed: PathBuf = session.home().join("changed-more");
    session
        .type_line_until_file("-more", &changed)
        .expect("foreground command");
}

/// A script that stands in for a broken program has its executable bits.
#[test]
fn a_stand_in_script_is_executable_in_pwsh_home() {
    if !pwsh_ready("a_stand_in_script_is_executable_in_pwsh_home") {
        return;
    }
    let home: tempfile::TempDir = common::scratch();
    let script: PathBuf = home.path().join("before-enter");
    fs::write(&script, "#!/bin/sh\nexit 0\n").expect("write stand-in");
    let mut permissions = fs::metadata(&script).expect("stat").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script, permissions).expect("chmod");
    let mut session = Session::start(Shell::Pwsh, &[], &[]);
    session.replace_program("#!/bin/sh\nexit 0\n");
    let log: PathBuf = session.home().join("ran");
    session
        .type_line_until_file("touch ran", &log)
        .expect("line runs when checker exits 0 without answer");
}

/// A clash between parallel rules holds the line.
#[test]
fn a_clash_between_parallel_rules_holds_the_line_in_pwsh() {
    if !pwsh_ready("a_clash_between_parallel_rules_holds_the_line_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"parallel":[{"name":"clash-one","when":"^counted(?:\\s|$)","rewrite":{"replace":"^counted","with":"counted-one"}},{"name":"clash-two","when":"^counted(?:\\s|$)","rewrite":{"replace":"^counted","with":"counted-two"}}]}]}"#;
    let extra: Vec<String> = vec![
        append_pwsh_function("counted", "counted.log"),
        append_pwsh_function("counted-one", "one.log"),
        append_pwsh_function("counted-two", "two.log"),
    ];
    let mut session = Session::start_observed(Shell::Pwsh, &[("rules.jsonc", rules)], &extra);
    let log: PathBuf = session.home().join("counted.log");
    session.type_line("counted");
    assert!(!log.exists(), "{}", session.output());
    assert!(
        session.output().contains("clash-one") && session.output().contains("clash-two"),
        "{}",
        session.output()
    );
    session
        .answer_until_file("\r", &log)
        .expect("confirmed command");
    assert_eq!(line_count(&log), 1);
    assert!(!session.home().join("one.log").exists());
    assert!(!session.home().join("two.log").exists());
}

/// An unfinished command is checked when it is whole and then runs.
#[test]
fn an_unfinished_command_is_checked_and_runs_in_pwsh() {
    if !pwsh_ready("an_unfinished_command_is_checked_and_runs_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"marker-to-touch","when":"^marker(?:\\s|$)","rewrite":{"replace":"^marker","with":"touch touched"}}]}"#;
    let mut session = Session::start(Shell::Pwsh, &[("rules.jsonc", rules)], &[]);
    let touched: PathBuf = session.home().join("touched");
    session.write_text("if ($true) {\r");
    session.wait_quiet(Duration::from_millis(300));
    session.write_text("marker\r");
    session.wait_quiet(Duration::from_millis(300));
    session.write_text("}\r");
    assert!(
        session.wait_for_file(&touched, crate::common::hooks::SHELL_RESPONSE_LIMIT),
        "{}",
        session.output()
    );
}

/// The body of a here-string is data for a program and no command.
#[test]
fn a_here_string_body_is_not_checked_and_runs_in_pwsh() {
    if !pwsh_ready("a_here_string_body_is_not_checked_and_runs_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"body-to-touch","when":"^body(?:\\s|$)","rewrite":{"replace":"^body","with":"touch body-touched"}}]}"#;
    let mut session = Session::start(Shell::Pwsh, &[("rules.jsonc", rules)], &[]);
    let heredoc: PathBuf = session.home().join("heredoc-file");
    session.type_line("@'");
    session.type_line("body");
    session
        .type_line_until_file("'@ | Set-Content heredoc-file", &heredoc)
        .expect("foreground command");
    assert_eq!(file_text(&heredoc), "body\n");
    assert!(!session.home().join("body-touched").exists());
}

/// An answer at a `Read-Host` prompt is no command.
#[test]
fn an_answer_at_a_prompt_is_never_checked_in_pwsh() {
    if !pwsh_ready("an_answer_at_a_prompt_is_never_checked_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"answer-marker","when":"^marker(?:\\s|$)","rewrite":{"replace":"^marker","with":"rewritten-answer"}}]}"#;
    let mut session = Session::start(Shell::Pwsh, &[("rules.jsonc", rules)], &[]);
    let answer_file: PathBuf = session.home().join("answer-file");
    let offset: usize = session.output_len();
    let command = "$answer = Read-Host -Prompt ('ASK' + '> '); [System.IO.File]::WriteAllText((Join-Path $HOME 'answer-file'), $answer)";
    session.write_text(&format!("{command}\r"));
    assert!(
        session.wait_for_output_after(offset, "ASK> ", crate::common::hooks::SHELL_RESPONSE_LIMIT),
        "{}",
        session.output()
    );
    session
        .type_line_until_file("marker", &answer_file)
        .expect("foreground command");
    assert_eq!(file_text(&answer_file), "marker");
}

/// Ctrl+C while a check runs never runs the line.
#[test]
fn ctrl_c_while_a_check_runs_never_runs_the_line_in_pwsh() {
    if !pwsh_ready("ctrl_c_while_a_check_runs_never_runs_the_line_in_pwsh") {
        return;
    }
    let mut session = Session::start(Shell::Pwsh, &[], &[]);
    let started: PathBuf = session.home().join("check-started");
    let script: String = format!(
        "#!/bin/sh\nprintf started > \"$HOME/check-started\"\nsleep 5\nexec '{}' \"$@\"\n",
        crate::common::hooks::before_enter_binary().display()
    );
    session.replace_program(&script);
    session.write_text("touch ctrl-c-file\r");
    assert!(
        session.wait_for_file(&started, crate::common::hooks::SHELL_RESPONSE_LIMIT),
        "{}",
        session.output()
    );
    session.write_text("\x03");
    session.wait_quiet(Duration::from_millis(500));
    assert!(
        !session.home().join("ctrl-c-file").exists(),
        "{}",
        session.output()
    );
    session.restore_program();
    let alive: PathBuf = session.home().join("alive-file");
    session
        .type_line_until_file("touch alive-file", &alive)
        .expect("foreground command");
}

/// A mistake in a rule file is reported once per session and again when its file changes.
#[test]
fn a_mistake_is_reported_once_per_session_in_pwsh() {
    if !pwsh_ready("a_mistake_is_reported_once_per_session_in_pwsh") {
        return;
    }
    let extra: Vec<String> = vec![append_pwsh_function("ran", "ran.log")];
    let mut session = Session::start(Shell::Pwsh, &[("broken.jsonc", "{not json")], &extra);
    let log: PathBuf = session.home().join("ran.log");
    session
        .type_line_until_file("ran SECRET-TOKEN", &log)
        .expect("command after a rule mistake");
    assert_eq!(session.count_output("not valid .jsonc"), 1);
    session
        .type_line_until_file("ran SECRET-TOKEN", &log)
        .expect("command after a rule mistake");
    assert_eq!(session.count_output("not valid .jsonc"), 1);
    let state: PathBuf = session.state_file();
    assert!(!file_text(&state).contains("SECRET-TOKEN"));
    session.restart();
    session
        .type_line_until_file("ran SECRET-TOKEN", &log)
        .expect("command after a rule mistake");
    assert_eq!(session.count_output("not valid .jsonc"), 1);
    session.write_rule("broken.jsonc", "{different bad");
    session
        .type_line_until_file("ran SECRET-TOKEN", &log)
        .expect("command after a rule mistake");
    assert_eq!(session.count_output("not valid .jsonc"), 2);
}

/// A history file keeps one copy of the rewritten line.
#[test]
fn history_holds_one_copy_of_the_rewritten_line_in_pwsh() {
    if !pwsh_ready("history_holds_one_copy_of_the_rewritten_line_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"typed-to-rewritten","when":"^typed(?:\\s|$)","rewrite":{"replace":"^typed","with":"rewritten"}}]}"#;
    let extra: Vec<String> = vec![
        append_pwsh_function("typed", "typed.log"),
        append_pwsh_function("rewritten", "rewritten.log"),
    ];
    let mut session = Session::start(Shell::Pwsh, &[("rules.jsonc", rules)], &extra);
    let rewritten_log: PathBuf = session.home().join("rewritten.log");
    session
        .type_line_until_file("typed", &rewritten_log)
        .expect("foreground command");
    session.exit_shell();
    let history: String = file_text(&session.history_file());
    let rewritten_count: usize = history
        .lines()
        .filter(|line| return line.trim_end() == "rewritten")
        .count();
    let typed_count: usize = history
        .lines()
        .filter(|line| return line.trim_end() == "typed")
        .count();
    assert_eq!(rewritten_count, 1, "history {history:?}");
    assert_eq!(typed_count, 0, "history {history:?}");
}

/// An arrow up line is checked again before it runs.
#[test]
fn up_arrow_line_is_checked_in_pwsh() {
    if !pwsh_ready("up_arrow_line_is_checked_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"origin-to-recalled","when":"^origin(?:\\s|$)","rewrite":{"replace":"^origin","with":"recalled"}}]}"#;
    let extra: Vec<String> = vec![
        append_pwsh_function("origin", "origin.log"),
        append_pwsh_function("recalled", "recalled.log"),
    ];
    let mut session =
        Session::start_prepared(Shell::Pwsh, &[("rules.jsonc", rules)], &extra, |home| {
            let folder: PathBuf = home.join("data").join("powershell").join("PSReadLine");
            fs::create_dir_all(&folder).expect("make history folder");
            fs::write(folder.join("ConsoleHost_history.txt"), "origin\n").expect("seed history");
        });
    session.write_text("\x1b[A");
    session.wait_quiet(Duration::from_millis(200));
    let recalled_log: PathBuf = session.home().join("recalled.log");
    session
        .type_line_until_file("", &recalled_log)
        .expect("foreground command");
    assert!(!session.home().join("origin.log").exists());
}

/// The skip variable turns rules off for one command or the whole session.
#[test]
fn the_skip_variable_skips_rules_in_pwsh() {
    if !pwsh_ready("the_skip_variable_skips_rules_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"typed-to-rewritten","when":"^typed(?:\\s|$)","rewrite":{"replace":"^typed","with":"rewritten"}}]}"#;
    let mut session =
        Session::start_prepared(Shell::Pwsh, &[("rules.jsonc", rules)], &[], |home| {
            let bin: PathBuf = home.join("bin");
            for name in ["typed", "rewritten"] {
                let path: PathBuf = bin.join(name);
                fs::write(
                    &path,
                    format!("#!/bin/sh\nprintf '{name}\\n' >> \"$HOME/skip.log\"\n"),
                )
                .expect("write script");
                let mut permissions = fs::metadata(&path).expect("stat").permissions();
                permissions.set_mode(0o755);
                fs::set_permissions(&path, permissions).expect("chmod");
            }
        });
    let log: PathBuf = session.home().join("skip.log");
    session
        .type_line_until_file("env 'BEFORE_ENTER=off' typed", &log)
        .expect("foreground command");
    assert_eq!(file_text(&log), "typed\n", "{}", session.output());
    session.type_line("$env:BEFORE_ENTER = 'off'");
    session
        .type_line_until_file("typed", &log)
        .expect("command after a change to the skip variable");
    assert_eq!(file_text(&log), "typed\ntyped\n", "{}", session.output());
    session.type_line("Remove-Item Env:BEFORE_ENTER");
    session
        .type_line_until_file("typed", &log)
        .expect("command after a change to the skip variable");
    assert_eq!(
        file_text(&log),
        "typed\ntyped\nrewritten\n",
        "{}",
        session.output()
    );
}

/// Other tools hang on the same places in PowerShell,
/// and loading this one must not switch them off.
#[test]
fn existing_prompt_functions_and_key_bindings_still_work_in_pwsh() {
    if !pwsh_ready("existing_prompt_functions_and_key_bindings_still_work_in_pwsh") {
        return;
    }
    let extra: Vec<String> = vec![
        String::from(
            "function global:old_prompt { [System.IO.File]::AppendAllText((Join-Path $HOME 'prompt.log'), \"prompt`n\"); [Console]::Out.Write(\"$([char]27)]99;ready$([char]7)\"); return 'P> ' }",
        ),
        String::from("Set-Item -Path Function:global:prompt -Value { old_prompt }"),
        String::from(
            "Set-PSReadLineKeyHandler -Key F2 -ScriptBlock { [System.IO.File]::AppendAllText((Join-Path $HOME 'key.log'), \"f2`n\") }",
        ),
        String::from(
            "$__old_enter = { param($key, $arg) [System.IO.File]::AppendAllText((Join-Path $HOME 'old-enter.log'), \"enter`n\"); [Microsoft.PowerShell.PSConsoleReadLine]::AcceptLine($key, $arg) }",
        ),
        String::from("Set-PSReadLineKeyHandler -Key Enter -ScriptBlock $__old_enter"),
        append_pwsh_function("counted", "counted.log"),
    ];
    let mut session = Session::start(Shell::Pwsh, &[], &extra);
    let counted_log: PathBuf = session.home().join("counted.log");
    session
        .type_line_until_file("counted", &counted_log)
        .expect("foreground command");
    assert!(
        session.home().join("prompt.log").exists(),
        "{}",
        session.output()
    );
    assert!(
        session.home().join("old-enter.log").exists(),
        "{}",
        session.output()
    );
}

/// A pasted command of several lines is checked as a whole,
/// and nobody agrees when a rule holds it.
#[test]
fn every_line_of_a_pasted_command_is_checked_in_pwsh() {
    if !pwsh_ready("every_line_of_a_pasted_command_is_checked_in_pwsh") {
        return;
    }
    let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", CHANGE_AND_HOLD)], &[]);
    session.write_text("\x1b[200~touch typed\ntouch held\ntouch last\x1b[201~\r");
    let question = session.wait_for_output_after(
        0,
        "Esc/Ctrl+C drop",
        crate::common::hooks::SHELL_RESPONSE_LIMIT,
    );
    if !question {
        println!(
            "skipping pasted multiline case: PSReadLine did not pass a multiline paste: {}",
            session.output()
        );
        return;
    }
    session.wait_quiet(Duration::from_millis(500));
    for name in ["typed", "changed", "held", "last"] {
        assert!(
            !session.home().join(name).exists(),
            "{name}: {}",
            session.output()
        );
    }
    let last: PathBuf = session.home().join("last");
    session
        .answer_until_file("\r", &last)
        .expect("confirmed command");
    assert!(session.home().join("changed").exists());
    assert!(session.home().join("held").exists());
    assert!(!session.home().join("typed").exists());
}

/// What is typed after the answer goes to the shell.
#[test]
fn what_is_typed_after_the_answer_goes_to_the_shell_in_pwsh() {
    if !pwsh_ready("what_is_typed_after_the_answer_goes_to_the_shell_in_pwsh") {
        return;
    }
    let mut session = Session::start(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
    session.write_text("touch typed\r");
    assert!(
        session.wait_for_output_after(
            0,
            "Esc/Ctrl+C drop",
            crate::common::hooks::SHELL_RESPONSE_LIMIT
        ),
        "{}",
        session.output()
    );
    session.write_text("1touch next\r");
    for name in ["changed", "next"] {
        let made: PathBuf = session.home().join(name);
        assert!(
            session.wait_for_file(&made, crate::common::hooks::SHELL_RESPONSE_LIMIT),
            "{name}: {}",
            session.output()
        );
    }
}

/// A signal that interrupts the question runs nothing and the question goes on.
#[test]
fn a_signal_that_interrupts_the_question_runs_nothing_in_pwsh() {
    if !pwsh_ready("a_signal_that_interrupts_the_question_runs_nothing_in_pwsh") {
        return;
    }
    let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
    session.write_text("touch typed\r");
    assert!(
        session.wait_for_output_after(
            0,
            "Esc/Ctrl+C drop",
            crate::common::hooks::SHELL_RESPONSE_LIMIT
        ),
        "{}",
        session.output()
    );
    session.signal_asking_program("SEGV");
    session.wait_quiet(Duration::from_millis(400));
    assert!(!session.home().join("typed").exists());
    assert!(!session.home().join("changed").exists());
    let typed: PathBuf = session.home().join("typed");
    session
        .answer_until_file("0", &typed)
        .expect("foreground command");
    assert!(typed.exists());
}

/// A program that dies while asking leaves the line in the editor and runs nothing.
#[test]
fn a_line_does_not_run_when_the_program_dies_while_asking_in_pwsh() {
    if !pwsh_ready("a_line_does_not_run_when_the_program_dies_while_asking_in_pwsh") {
        return;
    }
    let mut session = Session::start(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
    let its_number: PathBuf = session.home().join("its-number");
    session.replace_program(&format!(
        "#!/bin/sh\nprlimit --core=1 --pid $$ 2> /dev/null || ulimit -c 0\ncat > /dev/null\necho ask\nstty raw -echo < /dev/tty\necho $$ > \"{}\"\nkill -SEGV $$\n",
        its_number.display()
    ));
    session.type_line("touch typed");
    let deadline = std::time::Instant::now() + crate::common::hooks::SHELL_RESPONSE_LIMIT;
    let mut ended = false;
    while std::time::Instant::now() < deadline {
        let number: String = fs::read_to_string(&its_number).unwrap_or_default();
        if number.ends_with('\n') && !Path::new("/proc").join(number.trim()).exists() {
            ended = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(ended, "stand-in did not end: {}", session.output());
    session.wait_quiet(Duration::from_millis(400));
    assert!(
        !session.home().join("typed").exists(),
        "{}",
        session.output()
    );
    session.restore_program();
    let next: PathBuf = session.home().join("next");
    session.write_text("\x03");
    session.wait_quiet(Duration::from_millis(300));
    session
        .type_line_until_file("touch next", &next)
        .expect("foreground command");
    assert!(!session.home().join("typed").exists());
}

/// A program that dies without asking lets the line run as typed.
#[test]
fn a_line_runs_when_the_program_dies_without_asking_in_pwsh() {
    if !pwsh_ready("a_line_runs_when_the_program_dies_without_asking_in_pwsh") {
        return;
    }
    let mut session = Session::start(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
    session.replace_program(
        "#!/bin/sh\nprlimit --core=1 --pid $$ 2> /dev/null || ulimit -c 0\ncat > /dev/null\nkill -SEGV $$\n",
    );
    let typed: PathBuf = session.home().join("typed");
    session
        .type_line_until_file("touch typed", &typed)
        .expect("foreground command");
}

/// Lines typed ahead run one by one.
#[test]
fn lines_typed_ahead_run_one_by_one_in_pwsh() {
    if !pwsh_ready("lines_typed_ahead_run_one_by_one_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"name":"loud","when":"^touch","warn":"seen"}]}"#;
    let mut session = Session::start(Shell::Pwsh, &[("r.jsonc", rules)], &[]);
    session.write_text("Start-Sleep -Milliseconds 600\r");
    session.wait_quiet(Duration::from_millis(200));
    session.write_text("touch one\rtouch two\rtouch three\r");
    let three: PathBuf = session.home().join("three");
    assert!(
        session.wait_for_file(&three, crate::common::hooks::SHELL_RESPONSE_LIMIT),
        "{}",
        session.output()
    );
    for name in ["one", "two"] {
        assert!(
            session.home().join(name).exists(),
            "{name}: {}",
            session.output()
        );
    }
}

/// A file written before the prompt does not end the wait for a foreground command.
#[test]
fn a_file_written_before_the_prompt_does_not_end_the_wait_in_pwsh() {
    if !pwsh_ready("a_file_written_before_the_prompt_does_not_end_the_wait_in_pwsh") {
        return;
    }
    let extra: Vec<String> = vec![String::from(
        "function global:stamp { [System.IO.File]::WriteAllText((Join-Path $HOME 'stamp.log'), \"started`n\"); Start-Sleep -Milliseconds 500; [System.IO.File]::AppendAllText((Join-Path $HOME 'stamp.log'), \"finished`n\") }",
    )];
    let mut session = Session::start_observed(Shell::Pwsh, &[], &extra);
    let stamp: PathBuf = session.home().join("stamp.log");
    session.type_line("true");
    session
        .type_line_until_file("stamp", &stamp)
        .expect("foreground command");
    assert_eq!(file_text(&stamp), "started\nfinished\n");
}

/// Keys typed ahead answer nothing.
#[test]
fn keys_typed_ahead_answer_nothing_in_pwsh() {
    if !pwsh_ready("keys_typed_ahead_answer_nothing_in_pwsh") {
        return;
    }
    let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
    session.write_text("touch typed\r\r0\r");
    assert!(
        session.wait_for_output_after(
            0,
            "Esc/Ctrl+C drop",
            crate::common::hooks::SHELL_RESPONSE_LIMIT
        ),
        "{}",
        session.output()
    );
    session.wait_quiet(Duration::from_millis(700));
    for name in ["typed", "changed"] {
        assert!(
            !session.home().join(name).exists(),
            "{name}: {}",
            session.output()
        );
    }
    assert!(
        session.output().contains("was thrown away"),
        "{}",
        session.output()
    );
    let changed: PathBuf = session.home().join("changed");
    session
        .answer_until_file("\r", &changed)
        .expect("confirmed command");
}

/// Rules that clash and both hold are a choice.
#[test]
fn rules_that_clash_and_hold_are_a_choice_in_pwsh() {
    if !pwsh_ready("rules_that_clash_and_hold_are_a_choice_in_pwsh") {
        return;
    }
    let rules = r#"{"rules":[{"parallel":[{"name":"one","when":"^touch typed","rewrite":{"replace":"typed","with":"first"},"hold":true},{"name":"two","when":"^touch typed","rewrite":{"replace":"typed","with":"second"},"hold":true}]}]}"#;
    let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", rules)], &[]);
    session.type_line("touch typed");
    let second: PathBuf = session.home().join("second");
    session
        .answer_until_file("2", &second)
        .expect("confirmed command");
    for name in ["first", "typed"] {
        assert!(!session.home().join(name).exists(), "{name}");
    }
}

/// A line to edit comes back to the prompt.
#[test]
fn a_line_to_edit_comes_back_to_the_prompt_in_pwsh() {
    if !pwsh_ready("a_line_to_edit_comes_back_to_the_prompt_in_pwsh") {
        return;
    }
    let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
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

/// A key counts as soon as the question stands.
#[test]
fn a_key_counts_as_soon_as_the_question_stands_in_pwsh() {
    if !pwsh_ready("a_key_counts_as_soon_as_the_question_stands_in_pwsh") {
        return;
    }
    for (keys, makes) in [
        ("\r", "changed"),
        ("0", "typed"),
        ("\x1b[B\r", "typed"),
        ("\x1b[B\x1b[A\r", "changed"),
    ] {
        let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
        session.write_text("touch typed\r");
        assert!(
            session.wait_for_output_after(
                0,
                "Esc/Ctrl+C drop",
                crate::common::hooks::SHELL_RESPONSE_LIMIT
            ),
            "{}",
            session.output()
        );
        let made: PathBuf = session.home().join(makes);
        session
            .answer_until_file(keys, &made)
            .expect("foreground command");
    }
}

/// A pasted text whose end never comes must not lock anyone in.
#[test]
fn ctrl_c_ends_a_paste_that_never_ends_in_pwsh() {
    if !pwsh_ready("ctrl_c_ends_a_paste_that_never_ends_in_pwsh") {
        return;
    }
    let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
    session.write_text("touch typed\r");
    assert!(
        session.wait_for_output_after(
            0,
            "Esc/Ctrl+C drop",
            crate::common::hooks::SHELL_RESPONSE_LIMIT
        ),
        "{}",
        session.output()
    );
    session.write_text("\x1b[200~one");
    session.wait_quiet(Duration::from_millis(300));
    session.write_text("\x03");
    session.wait_quiet(Duration::from_millis(400));
    let next: PathBuf = session.home().join("next");
    session
        .type_line_until_file("touch next", &next)
        .expect("foreground command");
    assert!(!session.home().join("typed").exists());
    assert!(!session.home().join("changed").exists());
}

/// A text pasted into the question answers nothing.
#[test]
fn a_text_pasted_into_the_question_answers_nothing_in_pwsh() {
    if !pwsh_ready("a_text_pasted_into_the_question_answers_nothing_in_pwsh") {
        return;
    }
    let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
    session.write_text("touch typed\r");
    assert!(
        session.wait_for_output_after(
            0,
            "Esc/Ctrl+C drop",
            crate::common::hooks::SHELL_RESPONSE_LIMIT
        ),
        "{}",
        session.output()
    );
    for part in ["\x1b[200~1\r", "0\r\x1b[201~"] {
        session.write_text(part);
        session.wait_quiet(Duration::from_millis(300));
    }
    for name in ["typed", "changed"] {
        assert!(
            !session.home().join(name).exists(),
            "{name}: {}",
            session.output()
        );
    }
    let changed: PathBuf = session.home().join("changed");
    session
        .answer_until_file("\r", &changed)
        .expect("foreground command");
}

/// A key that arrives in pieces is no answer.
#[test]
fn a_key_that_arrives_in_pieces_is_no_answer_in_pwsh() {
    if !pwsh_ready("a_key_that_arrives_in_pieces_is_no_answer_in_pwsh") {
        return;
    }
    for pieces in [["\x1b[", "1;5B"], ["\x1b[1", "~"], ["\x1bO", "P"]] {
        let mut session = Session::start_observed(Shell::Pwsh, &[("r.jsonc", ASK)], &[]);
        session.write_text("touch typed\r");
        assert!(
            session.wait_for_output_after(
                0,
                "Esc/Ctrl+C drop",
                crate::common::hooks::SHELL_RESPONSE_LIMIT
            ),
            "{}",
            session.output()
        );
        for piece in pieces {
            session.write_text(piece);
            std::thread::sleep(Duration::from_millis(200));
        }
        session.wait_quiet(Duration::from_millis(300));
        assert!(!session.home().join("typed").exists(), "{pieces:?}");
        assert!(!session.home().join("changed").exists(), "{pieces:?}");
        let typed: PathBuf = session.home().join("typed");
        session
            .answer_until_file("0", &typed)
            .expect("foreground command");
    }
}
