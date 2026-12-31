#![cfg(unix)]

//! What:
//! Checks the PowerShell on Linux hook `async-prompt init pwsh` prints in a real
//! interactive `pwsh` on a pseudo-terminal:
//! each prompt starts and ends its own worker,
//! a command,
//! an empty Enter,
//! Ctrl+C and a continuation line end it,
//! a late result is painted without a key,
//! `$?` and `$LASTEXITCODE` survive,
//! a plain prompt falls back,
//! and it works beside `before-enter` in either loading order when that hook exists.
//! Why:
//! Only real PowerShell with a controlling terminal shows the hook's prompts,
//! process groups,
//! cursor queries and signals.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/pwsh_hook.test.ts
//! ```

use monochromatic_empty_home as _;

mod pwsh_hook_fixtures;

/// Import the file functions.
/// What:
/// `fs` reads the argument log,
/// removes a background process's pid file or checks a folder.
/// Why:
/// Tests check files a command created and read what the hook passed to the built program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, readFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// `PathBuf` owns its text and can grow.
/// Why:
/// Tests name marker files and results folders and pass borrowed paths to helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the time span type.
/// What:
/// `Duration` is a span of time used for bounded waits.
/// Why:
/// Every wait for output or a process ending has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout takes milliseconds.
/// ```
use std::time::Duration;

/// Import the way to start the built program for the start-file test.
/// What:
/// `Command` describes a program and collects its answer.
/// Why:
/// The test runs `async-prompt init --every-shell` in a home of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the fixture and observation helpers.
/// What:
/// `PwshHookScratch` makes disposable folders and a real pwsh pty session;
/// `InteractivePwsh` drives that session;
/// `pwsh_binary` finds the real PowerShell program;
/// `before_enter_binary` finds the real before-enter program;
/// the rest read process groups,
/// results folders and wait with deadlines.
/// Why:
/// Every test uses disposable folders,
/// real terminal bytes and real processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PwshHookScratch, InteractivePwsh, beforeEnterBinary, quotePath, groupIsAlive, readGroupLog, resultsFolders, livenessPaths, waitUntil, SLOW_RESULT_TEXT, WORK_FOLDER_NAME } from './pwsh_hook_fixtures/mod.ts';
/// ```
use crate::pwsh_hook_fixtures::{
    InteractivePwsh,
    PwshHookScratch,
    SLOW_RESULT_TEXT,
    WORK_FOLDER_NAME,
    async_prompt_binary,
    before_enter_binary,
    find_bytes,
    group_is_alive,
    liveness_paths,
    pwsh_binary,
    read_group_log,
    results_folders,
    wait_until,
};

/// What:
/// The rules loaded by the before-enter hook in the two-hook test.
/// `&str` is borrowed fixed JSONC text (sibling:
/// `String`,
/// owned).
/// Why:
/// One rule rewrites a line and one holds a line,
/// which proves both hooks' Enter handling still work together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEFORE_ENTER_RULES = JSON.stringify({ rules: [...] });
/// ```
const BEFORE_ENTER_RULES: &str = r#"{
  "rules": [
    {
      "name": "typed-to-rewritten",
      "when": "^typed$",
      "rewrite": {"replace": "^typed$", "with": "touch rewritten"}
    },
    {
      "name": "held-to-changed",
      "when": "^touch held$",
      "rewrite": {"replace": "^touch held$", "with": "touch changed"},
      "hold": true
    }
  ]
}"#;

/// What:
/// Starts real interactive pwsh with the fixture profile loading the async-prompt hook
/// and waits for its first rendered prompt.
/// `scratch` is borrowed;
/// the returned `InteractivePwsh` owns the session.
/// Why:
/// Every hook test begins with the same hook load and first prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startPwshWithHook(scratch: PwshHookScratch): InteractivePwsh
/// ```
fn start_pwsh_with_hook(scratch: &PwshHookScratch) -> InteractivePwsh {
    // `scratch.start_pwsh(120)` starts pwsh on a 120-column pseudo-terminal in the fixture working folder.
    let mut pwsh: InteractivePwsh = scratch.start_pwsh(120);
    // The hook's rendered prompt shows the working folder's name.
    pwsh.wait_for_bytes(
        "first hook prompt",
        WORK_FOLDER_NAME.as_bytes(),
        Duration::from_secs(10),
    );
    return pwsh;
}

/// What:
/// Waits for one process group to have no processes left.
/// `group` is the Linux process group number and `label` names what was ending.
/// Why:
/// A test must prove a worker and its slow child ended,
/// not merely that a prompt appeared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForGroupEnded(group: number, label: string): void
/// ```
fn wait_for_group_ended(
    group: i32,
    label: &str,
) {
    wait_until(label, Duration::from_secs(10), || {
        return !group_is_alive(group);
    });
}

/// What:
/// Waits for one prompt's results folder to be removed.
/// `folder` is the borrowed results folder path and `label` names the wait.
/// Why:
/// The worker removes its results folder when it ends,
/// which shows the prompt ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForFolderEnded(folder: string, label: string): void
/// ```
fn wait_for_folder_ended(
    folder: &Path,
    label: &str,
) {
    wait_until(label, Duration::from_secs(10), || {
        return !folder.exists();
    });
}

/// What:
/// Waits for the next rendered hook prompt after a recorded byte offset.
/// `pwsh` is borrowed mutably,
/// `start` is the offset before typing,
/// and `label` names the wait.
/// Why:
/// Searching only new bytes avoids matching an earlier prompt or command echo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForRenderedPrompt(pwsh: InteractivePwsh, start: number, label: string): void
/// ```
fn wait_for_rendered_prompt(
    pwsh: &mut InteractivePwsh,
    start: usize,
    label: &str,
) {
    pwsh.wait_for_bytes_after(
        label,
        start,
        WORK_FOLDER_NAME.as_bytes(),
        Duration::from_secs(10),
    );
}

/// What:
/// Borrows the built program's path for the failing-start stand-in.
/// `&'static str` is borrowed fixed text (sibling:
/// `String`,
/// owned).
/// Why:
/// The stand-in runs the real program for `render`,
/// and only fails `start`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asyncPromptBinaryPath = () => process.env.CARGO_BIN_EXE_async_prompt!;
/// ```
fn async_prompt_binary_path() -> &'static str {
    return env!("CARGO_BIN_EXE_async-prompt");
}

/// Extracts the value after `--prompt-appeared-at` in one logged call line.
/// `Option<&str>` is the borrowed value text (sibling:
/// owned `String`) or `None` when absent.
/// Why:
/// Tests compare the moment the hook passed to every call that draws one prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appearedAtIn(line: string): string | undefined {
///   const marker = '--prompt-appeared-at ';
///   const index = line.indexOf(marker);
///   return index === -1 ? undefined : line.slice(index + marker.length).split(/\s+/)[0];
/// }
/// ```
fn appeared_at_in(line: &str) -> Option<&str> {
    // `marker` is the option word with the space the wrapper's log writes after it.
    let marker: &str = "--prompt-appeared-at ";
    // What:
    // `line.find(marker)?` looks for the option word and unwraps the option it returns.
    // `?` is Rust's early-return operator: it yields the byte offset when the option is `Some`
    // and returns `None` from this whole helper when it is `None`.
    // Why:
    // A call line without the option carries no prompt appearance time for this prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startOffset = line.indexOf(marker);
    // if (startOffset === -1) return undefined;
    // ```
    let start_offset: usize = line.find(marker)?;
    // What: `&line[start_offset + marker.len()..]` borrows the text after the option word.
    // Why: The next space ends the option value in the logged arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = line.slice(startOffset + marker.length);
    // ```
    let rest: &str = &line[start_offset + marker.len()..];
    // `.split_whitespace().next()` takes the first word as `Option<&str>`.
    return rest.split_whitespace().next();
}

/// What:
/// Counts the logged calls whose line starts with `kind` plus a space.
/// `call_log` is the borrowed log file path and `kind` is `"render"` or `"start"`.
/// Why:
/// Tests wait for the exact hook call to finish before reading its arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countCalls(callLog: string, kind: string): number
/// ```
fn count_calls(
    call_log: &Path,
    kind: &str,
) -> usize {
    let text: String = fs::read_to_string(call_log).unwrap_or_default();
    let prefix: String = format!("{kind} ");
    return text
        .lines()
        .filter(|line| return line.starts_with(&prefix))
        .count();
}

/// Several prompts in a row each start their own worker,
/// end the one before and leave no worker after exit.
#[test]
fn several_prompts_in_a_row_each_start_and_end_their_worker() {
    // `scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let scratch: PwshHookScratch = PwshHookScratch::new("several-prompts");
    // `pwsh` is the live interactive shell with the hook loaded from its profile.
    let mut pwsh: InteractivePwsh = start_pwsh_with_hook(&scratch);
    let mut groups = scratch.wait_for_worker_log(1, Duration::from_secs(10));
    let mut current_group: i32 = groups[0].1;
    assert!(
        group_is_alive(current_group),
        "first worker group {current_group} is not alive"
    );
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    assert_eq!(
        folders.len(),
        1,
        "one prompt must have one results folder: {folders:?}"
    );
    let mut current_folder: PathBuf = folders.pop().expect("one results folder");
    assert!(
        liveness_paths(scratch.runtime()).is_empty(),
        "no liveness path may remain after start"
    );
    // Each line runs one new prompt; the empty line is an empty Enter.
    let lines: [&str; 3] = ["Write-Output first", "", "Write-Output last"];
    for line in lines {
        let mark: usize = pwsh.collected().len();
        pwsh.send_line(line);
        wait_for_rendered_prompt(&mut pwsh, mark, "next prompt in the row");
        let next_count: usize = groups.len() + 1;
        groups = scratch.wait_for_worker_log(next_count, Duration::from_secs(10));
        let next_group: i32 = groups[next_count - 1].1;
        assert_ne!(
            next_group, current_group,
            "each prompt must start a new worker group"
        );
        wait_for_group_ended(current_group, "earlier worker group ended");
        wait_for_folder_ended(&current_folder, "earlier results folder removed");
        wait_until(
            "one results folder for the new prompt",
            Duration::from_secs(10),
            || return results_folders(scratch.runtime()).len() == 1,
        );
        let mut next_folders: Vec<PathBuf> = results_folders(scratch.runtime());
        let next_folder: PathBuf = next_folders.pop().expect("one new results folder");
        assert_ne!(
            next_folder, current_folder,
            "the new prompt must have a new results folder"
        );
        assert!(
            group_is_alive(next_group),
            "new worker group {next_group} is not alive"
        );
        assert!(
            liveness_paths(scratch.runtime()).is_empty(),
            "no liveness path may remain after the new start"
        );
        current_group = next_group;
        current_folder = next_folder;
    }
    let _output: Vec<u8> = pwsh.finish();
    wait_for_group_ended(current_group, "last worker group ended on shell exit");
    wait_until(
        "results folders gone after shell exit",
        Duration::from_secs(10),
        || {
            return results_folders(scratch.runtime()).is_empty()
                && liveness_paths(scratch.runtime()).is_empty();
        },
    );
}

/// A command starts,
/// its worker ends before the command finishes,
/// and the next prompt starts a new one.
#[test]
fn a_command_ends_its_worker_when_it_starts() {
    // `scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let scratch: PwshHookScratch = PwshHookScratch::new("command-ends-worker");
    let mut pwsh: InteractivePwsh = start_pwsh_with_hook(&scratch);
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(10));
    let first_group: i32 = groups[0].1;
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    assert_eq!(
        folders.len(),
        1,
        "initial prompt must have one results folder"
    );
    let first_folder: PathBuf = folders.pop().expect("initial results folder");
    let mark: usize = pwsh.collected().len();
    pwsh.send_line(
        "Write-Output 'CMD-STARTED'; Start-Sleep -Milliseconds 800; Write-Output 'CMD-DONE'",
    );
    pwsh.wait_for_bytes_after(
        "command first marker",
        mark,
        b"CMD-STARTED",
        Duration::from_secs(10),
    );
    wait_for_group_ended(first_group, "worker ended at command start");
    wait_for_folder_ended(&first_folder, "results folder removed at command start");
    assert_eq!(
        read_group_log(scratch.slow_log()).len(),
        1,
        "no new worker may start before the command ends"
    );
    assert!(
        liveness_paths(scratch.runtime()).is_empty(),
        "no liveness path may remain during the command"
    );
    pwsh.wait_for_bytes_after(
        "command second marker",
        mark,
        b"CMD-DONE",
        Duration::from_secs(10),
    );
    wait_for_rendered_prompt(&mut pwsh, mark, "prompt after the command");
    let next_groups = scratch.wait_for_worker_log(2, Duration::from_secs(10));
    let next_group: i32 = next_groups[1].1;
    assert!(
        group_is_alive(next_group),
        "next prompt's worker group {next_group} is not alive"
    );
    let _output: Vec<u8> = pwsh.finish();
    wait_for_group_ended(next_group, "last worker group ended on shell exit");
}

/// An empty Enter ends the previous worker when the new prompt appears.
#[test]
fn an_empty_enter_ends_the_worker() {
    // `scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let scratch: PwshHookScratch = PwshHookScratch::new("empty-enter");
    let mut pwsh: InteractivePwsh = start_pwsh_with_hook(&scratch);
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(10));
    let first_group: i32 = groups[0].1;
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    let first_folder: PathBuf = folders.pop().expect("initial results folder");
    let mark: usize = pwsh.collected().len();
    pwsh.send_line("");
    wait_for_rendered_prompt(&mut pwsh, mark, "prompt after empty Enter");
    let next_groups = scratch.wait_for_worker_log(2, Duration::from_secs(10));
    let next_group: i32 = next_groups[1].1;
    wait_for_group_ended(first_group, "worker ended by empty Enter");
    wait_for_folder_ended(&first_folder, "results folder removed by empty Enter");
    assert!(
        group_is_alive(next_group),
        "new prompt's worker group {next_group} is not alive"
    );
    let _output: Vec<u8> = pwsh.finish();
    wait_for_group_ended(next_group, "last worker group ended on shell exit");
}

/// Ctrl+C at the prompt ends the previous worker when the new prompt appears.
#[test]
fn ctrl_c_at_the_prompt_ends_the_worker() {
    // `scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let scratch: PwshHookScratch = PwshHookScratch::new("ctrl-c");
    let mut pwsh: InteractivePwsh = start_pwsh_with_hook(&scratch);
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(10));
    let first_group: i32 = groups[0].1;
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    let first_folder: PathBuf = folders.pop().expect("initial results folder");
    let typing_mark: usize = pwsh.collected().len();
    pwsh.send("abc");
    pwsh.wait_for_bytes_after(
        "typed text before Ctrl+C",
        typing_mark,
        b"abc",
        Duration::from_secs(10),
    );
    let mark: usize = pwsh.collected().len();
    pwsh.send("\u{3}");
    wait_for_rendered_prompt(&mut pwsh, mark, "prompt after Ctrl+C");
    let next_groups = scratch.wait_for_worker_log(2, Duration::from_secs(10));
    let next_group: i32 = next_groups[1].1;
    wait_for_group_ended(first_group, "worker ended by Ctrl+C");
    wait_for_folder_ended(&first_folder, "results folder removed by Ctrl+C");
    assert!(
        group_is_alive(next_group),
        "new prompt's worker group {next_group} is not alive"
    );
    let _output: Vec<u8> = pwsh.finish();
    wait_for_group_ended(next_group, "last worker group ended on shell exit");
}

/// A command of several lines ends its worker at the first Enter,
/// when the continuation appears.
#[test]
fn a_command_of_several_lines_ends_the_worker_when_continuation_appears() {
    // `scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let scratch: PwshHookScratch = PwshHookScratch::new("multi-line");
    let mut pwsh: InteractivePwsh = start_pwsh_with_hook(&scratch);
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(10));
    let first_group: i32 = groups[0].1;
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    let first_folder: PathBuf = folders.pop().expect("initial results folder");
    let mark: usize = pwsh.collected().len();
    pwsh.send_line("Write-Output \"one");
    pwsh.wait_for_bytes_after("continuation prompt", mark, b">>", Duration::from_secs(10));
    wait_for_group_ended(first_group, "worker ended at continuation");
    wait_for_folder_ended(&first_folder, "results folder removed at continuation");
    assert_eq!(
        read_group_log(scratch.slow_log()).len(),
        1,
        "no new worker may start while the command is unfinished"
    );
    let second_mark: usize = pwsh.collected().len();
    pwsh.send_line("two\"");
    pwsh.wait_for_bytes_after(
        "multi-line command output",
        second_mark,
        b"one",
        Duration::from_secs(10),
    );
    pwsh.wait_for_bytes_after(
        "multi-line command second output",
        second_mark,
        b"two",
        Duration::from_secs(10),
    );
    wait_for_rendered_prompt(&mut pwsh, second_mark, "prompt after multi-line command");
    let next_groups = scratch.wait_for_worker_log(2, Duration::from_secs(10));
    let next_group: i32 = next_groups[1].1;
    assert!(
        group_is_alive(next_group),
        "next prompt's worker group {next_group} is not alive"
    );
    let _output: Vec<u8> = pwsh.finish();
    wait_for_group_ended(next_group, "last worker group ended on shell exit");
}

/// An early result waits for the next prompt row instead of painting over the previous command's output.
#[test]
fn an_early_result_waits_for_the_next_prompt_to_be_drawn() {
    // `scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let mut scratch: PwshHookScratch = PwshHookScratch::new("early-result-waits-for-prompt");
    // The slow stand-in prints its result at once so the worker has it before the next prompt is drawn.
    scratch.write_slow_tool_body(&format!("printf '%s' '{SLOW_RESULT_TEXT}'"));
    // `delay_file` switches the planted delay on only for the prompt this test measures.
    let delay_file: PathBuf = scratch.root().join("delay-start");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_DELAY_FILE",
        delay_file.to_str().expect("delay path is UTF-8"),
    );
    // `slept_file` is written after the planted sleep, before the wrapper waits for `release_file`.
    let slept_file: PathBuf = scratch.root().join("start-slept");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_START_SLEPT",
        slept_file.to_str().expect("slept path is UTF-8"),
    );
    // `release_file` lets the wrapper return so the shell can draw its next prompt.
    let release_file: PathBuf = scratch.root().join("start-release");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_START_RELEASE",
        release_file.to_str().expect("release path is UTF-8"),
    );
    // `real` is the built program path quoted for the wrapper shell script.
    let real: String = format!("'{}'", async_prompt_binary_path());
    // What:
    // The wrapper delays `start` only when `delay_file` exists, sleeping before it signals `slept_file`,
    // then waits for `release_file` before returning.
    // Why:
    // The planted sleep makes an early result ready while the shell is still inside its prompt function,
    // before the new prompt row is drawn.
    let wrapper_body: String = format!(
        "if [ \"$1\" = start ] && [ -e \"$ASYNC_PROMPT_TEST_DELAY_FILE\" ]; then\n  {real} \"$@\"\n  code=$?\n  sleep 1\n  : > \"$ASYNC_PROMPT_TEST_START_SLEPT\"\n  while [ ! -e \"$ASYNC_PROMPT_TEST_START_RELEASE\" ]; do sleep 0.01; done\n  exit $code\nfi\nexec {real} \"$@\""
    );
    scratch.replace_async_prompt_with_script(&wrapper_body);
    // The fixture writes `slow-marker` by default; remove it so only the next prompt runs the slow segment.
    fs::remove_file(scratch.work().join("slow-marker")).expect("remove initial slow marker");
    // `pwsh` is a real interactive PowerShell on a pseudo-terminal.
    let mut pwsh: InteractivePwsh = start_pwsh_with_hook(&scratch);
    // Switch the planted delay on for the next prompt, which the command's output precedes.
    scratch.write_file(&delay_file, "");
    // `mark` records where the terminal bytes of this command begin.
    let mark: usize = pwsh.collected().len();
    // The typed command prints the previous output line and switches the slow segment on for the next prompt;
    // it splits the output text so only the command's output holds the whole text.
    pwsh.send_line(
        "Write-Output ('PREVIOUS-' + 'COMMAND-OUTPUT'); [System.IO.File]::WriteAllText('slow-marker', '')",
    );
    // Wait until the wrapper has slept with the next prompt not yet drawn.
    wait_until("planted start delay slept", Duration::from_secs(10), || {
        return slept_file.exists();
    });
    // Wait until the previous command's output has reached the terminal bytes;
    // a slow computer may take longer than a fixed pause to deliver it.
    pwsh.wait_for_bytes_after(
        "the previous command's output before the next prompt",
        mark,
        b"PREVIOUS-COMMAND-OUTPUT",
        Duration::from_secs(30),
    );
    // Collect the terminal bytes written during any remaining planted sleep, including any early paint.
    pwsh.collect_for(Duration::from_millis(100));
    // `before_prompt_end` is where the bytes written before the next prompt stop.
    let before_prompt_end: usize = pwsh.collected().len();
    // Let the wrapper return so the shell can draw its next prompt.
    scratch.write_file(&release_file, "go");
    // What:
    // `before_prompt` borrows the terminal bytes written between sending the command and the next prompt.
    // Why:
    // An early paint during the planted sleep lands in this span and would overwrite the previous output line.
    let before_prompt: &[u8] = &pwsh.collected()[mark..before_prompt_end];
    assert!(
        find_bytes(before_prompt, b"PREVIOUS-COMMAND-OUTPUT").is_some(),
        "the previous command's output must be present before the next prompt; bytes: {}",
        String::from_utf8_lossy(before_prompt)
    );
    assert!(
        find_bytes(before_prompt, b"\x1b7").is_none(),
        "the worker painted before the next prompt was drawn; bytes before prompt: {}",
        String::from_utf8_lossy(before_prompt)
    );
    // Wait for the next prompt's folder row, which the hook draws only after the wrapper returns.
    let prompt_end: usize = pwsh.wait_for_bytes_after(
        "next prompt after delayed command",
        before_prompt_end,
        WORK_FOLDER_NAME.as_bytes(),
        Duration::from_secs(10),
    );
    // Wait for the worker's paint sequence after that prompt.
    let _paint_end: usize = pwsh.wait_for_bytes_after(
        "paint after the next prompt",
        prompt_end,
        b"\x1b7",
        Duration::from_secs(10),
    );
    let _output: Vec<u8> = pwsh.finish();
}

/// A late result arrives after the prompt shows and the worker paints it with no key pressed.
#[test]
fn a_result_arriving_after_the_prompt_shows_is_painted_without_a_key() {
    // `scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let scratch: PwshHookScratch = PwshHookScratch::new("late-result");
    // The slow stand-in sleeps briefly, prints its result once and exits, so the worker paints and then waits for the prompt to end.
    scratch.write_slow_tool_body(&format!("sleep 0.4\nprintf '%s' '{SLOW_RESULT_TEXT}'"));
    let mut pwsh: InteractivePwsh = start_pwsh_with_hook(&scratch);
    let first_groups = scratch.wait_for_worker_log(1, Duration::from_secs(10));
    let first_group: i32 = first_groups[0].1;
    let mark: usize = pwsh.collected().len();
    // An empty Enter asks for a fresh prompt whose worker runs the slow segment again
    // after the prompt has returned and the cursor waits on its character row.
    pwsh.send_line("");
    let groups = scratch.wait_for_worker_log(2, Duration::from_secs(10));
    let group: i32 = groups[1].1;
    wait_for_group_ended(first_group, "first worker group ended on empty Enter");
    pwsh.wait_for_bytes_after(
        "late result painted without a key",
        mark,
        SLOW_RESULT_TEXT.as_bytes(),
        Duration::from_secs(10),
    );
    // The worker's own paint sequence wraps the rows between save and restore cursor.
    let after: &[u8] = &pwsh.collected()[mark..];
    assert!(
        after.windows(2).any(|window| return window == b"\x1b7"),
        "the late result must arrive in a paint sequence: {}",
        String::from_utf8_lossy(after)
    );
    assert!(
        after.windows(2).any(|window| return window == b"\x1b8"),
        "the paint sequence must restore the cursor: {}",
        String::from_utf8_lossy(after)
    );
    // `finish` ends the shell, and with it the prompt whose worker still holds the results.
    let _output: Vec<u8> = pwsh.finish();
    wait_for_group_ended(group, "worker ended with its prompt");
    wait_until(
        "results folder removed after the worker ended",
        Duration::from_secs(10),
        || return results_folders(scratch.runtime()).is_empty(),
    );
    assert!(
        liveness_paths(scratch.runtime()).is_empty(),
        "no liveness path may remain"
    );
}

/// `$?`,
/// `$LASTEXITCODE` and the command start time reach `render` and `start`,
/// and the status survives.
#[test]
fn exit_status_reaches_render_and_start_and_survives() {
    // `mut scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let mut scratch: PwshHookScratch = PwshHookScratch::new("exit-status");
    let call_log: PathBuf = scratch.root().join("calls.log");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_CALL_LOG",
        call_log.to_str().expect("call log path is UTF-8"),
    );
    scratch.wrap_with_argument_log();
    let mut pwsh: InteractivePwsh = start_pwsh_with_hook(&scratch);
    let _groups = scratch.wait_for_worker_log(1, Duration::from_secs(10));
    wait_until("first start call logged", Duration::from_secs(10), || {
        return count_calls(&call_log, "start") >= 1;
    });
    let first_calls: String = fs::read_to_string(&call_log).expect("read call log");
    let first_start: &str = first_calls
        .lines()
        .find(|line| return line.starts_with("start "))
        .expect("first start call logged");
    assert!(
        first_start.contains("--exit-status 0"),
        "first start must receive status 0: {first_start}"
    );
    assert!(
        !first_start.contains("--command-started-at"),
        "first start must have no command start time: {first_start}"
    );
    let mark: usize = pwsh.collected().len();
    pwsh.send_line("/bin/sh -c 'exit 7'");
    wait_for_rendered_prompt(&mut pwsh, mark, "prompt after failing command");
    wait_until("second start call logged", Duration::from_secs(10), || {
        return count_calls(&call_log, "start") >= 2;
    });
    let calls: String = fs::read_to_string(&call_log).expect("read call log");
    let last_render: &str = calls
        .lines()
        .filter(|line| return line.starts_with("render "))
        .next_back()
        .expect("second render call logged");
    let last_start: &str = calls
        .lines()
        .filter(|line| return line.starts_with("start "))
        .next_back()
        .expect("second start call logged");
    assert!(
        last_render.contains("--exit-status 7"),
        "render after exit 7 must receive status 7: {last_render}"
    );
    assert!(
        last_start.contains("--exit-status 7"),
        "start after exit 7 must receive status 7: {last_start}"
    );
    assert!(
        last_render.contains("--command-started-at "),
        "render after a command must receive its start time: {last_render}"
    );
    assert!(
        last_start.contains("--command-started-at "),
        "start after a command must receive its start time: {last_start}"
    );
    let status_mark: usize = pwsh.collected().len();
    pwsh.send_line("Write-Output \"code=$LASTEXITCODE ok=$?\"");
    pwsh.wait_for_bytes_after(
        "status output",
        status_mark,
        b"code=7 ok=False",
        Duration::from_secs(10),
    );
    wait_for_rendered_prompt(&mut pwsh, status_mark, "prompt after status check");
    let _output: Vec<u8> = pwsh.finish();
    wait_until(
        "results folders gone after shell exit",
        Duration::from_secs(10),
        || return results_folders(scratch.runtime()).is_empty(),
    );
}

/// The prompt appearance time is noted once and passed to both `render` and `start` for the prompt.
#[test]
fn prompt_appearance_time_reaches_render_and_start() {
    // `mut scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let mut scratch: PwshHookScratch = PwshHookScratch::new("appeared-at");
    // `call_log` is the file the wrapper writes each `async-prompt` invocation to.
    let call_log: PathBuf = scratch.root().join("calls.log");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_CALL_LOG",
        call_log.to_str().expect("call log path is UTF-8"),
    );
    // The wrapper logs arguments and then runs the real built program.
    scratch.wrap_with_argument_log();
    // `pwsh` is the live interactive shell with the hook sourced.
    let pwsh: InteractivePwsh = start_pwsh_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(10));
    // Wait until both the initial render and start calls are logged.
    wait_until(
        "first render and start calls logged",
        Duration::from_secs(10),
        || return count_calls(&call_log, "render") >= 1 && count_calls(&call_log, "start") >= 1,
    );
    // `calls` is the logged argument text of the initial prompt.
    let calls: String = fs::read_to_string(&call_log).expect("read call log");
    // `first_render` and `first_start` are the initial prompt's two calls.
    let first_render: &str = calls
        .lines()
        .find(|line| return line.starts_with("render "))
        .expect("first render call logged");
    let first_start: &str = calls
        .lines()
        .find(|line| return line.starts_with("start "))
        .expect("first start call logged");
    // `rendered_appeared_at` and `started_appeared_at` are the moments each call received.
    let rendered_appeared_at: &str =
        appeared_at_in(first_render).expect("first render must carry --prompt-appeared-at");
    let started_appeared_at: &str =
        appeared_at_in(first_start).expect("first start must carry --prompt-appeared-at");
    assert_eq!(
        rendered_appeared_at, started_appeared_at,
        "render and start must use the same prompt appearance time"
    );
    assert!(
        rendered_appeared_at.parse::<f64>().is_ok(),
        "the prompt appearance time must be epoch seconds: {rendered_appeared_at}"
    );
    let _output: Vec<u8> = pwsh.finish();
    wait_for_group_ended(groups[0].1, "last worker group ended on shell exit");
    wait_until(
        "results folders gone after shell exit",
        Duration::from_secs(10),
        || return results_folders(scratch.runtime()).is_empty(),
    );
}

/// PowerShell jobs,
/// `$?` and `$LASTEXITCODE` remain as they were and the job count reaches `start`.
#[test]
fn background_jobs_and_exit_status_survive() {
    // `mut scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let mut scratch: PwshHookScratch = PwshHookScratch::new("job-state");
    let call_log: PathBuf = scratch.root().join("calls.log");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_CALL_LOG",
        call_log.to_str().expect("call log path is UTF-8"),
    );
    scratch.wrap_with_argument_log();
    let mut pwsh: InteractivePwsh = start_pwsh_with_hook(&scratch);
    let _groups = scratch.wait_for_worker_log(1, Duration::from_secs(10));
    wait_until("first start call logged", Duration::from_secs(10), || {
        return count_calls(&call_log, "start") >= 1;
    });
    let initial_calls: String = fs::read_to_string(&call_log).expect("read call log");
    let initial_start: &str = initial_calls
        .lines()
        .find(|line| return line.starts_with("start "))
        .expect("initial start logged");
    assert!(
        initial_start.contains("--background-jobs 0"),
        "initial start must see zero background jobs: {initial_start}"
    );
    let job_mark: usize = pwsh.collected().len();
    pwsh.send_line("Start-Job -ScriptBlock { Start-Sleep -Seconds 30 } | Out-Null");
    wait_for_rendered_prompt(&mut pwsh, job_mark, "prompt after starting a job");
    wait_until("second start call logged", Duration::from_secs(10), || {
        return count_calls(&call_log, "start") >= 2;
    });
    let calls_after_job: String = fs::read_to_string(&call_log).expect("read call log");
    let start_after_job: &str = calls_after_job
        .lines()
        .filter(|line| return line.starts_with("start "))
        .nth(1)
        .expect("second start logged");
    assert!(
        start_after_job.contains("--background-jobs 1"),
        "start after the job must see one background job: {start_after_job}"
    );
    let state_mark: usize = pwsh.collected().len();
    pwsh.send_line("Write-Output \"JOBS=$(@(Get-Job).Count) OK=$?\"");
    pwsh.wait_for_bytes_after(
        "job state output",
        state_mark,
        b"JOBS=1 OK=True",
        Duration::from_secs(10),
    );
    wait_for_rendered_prompt(&mut pwsh, state_mark, "prompt after job state check");
    let cleanup_mark: usize = pwsh.collected().len();
    pwsh.send_line("Get-Job | Stop-Job; Get-Job | Remove-Job");
    wait_for_rendered_prompt(&mut pwsh, cleanup_mark, "prompt after removing the job");
    let _output: Vec<u8> = pwsh.finish();
    wait_until(
        "results folders gone after shell exit",
        Duration::from_secs(10),
        || return results_folders(scratch.runtime()).is_empty(),
    );
}

/// A missing `async-prompt` leaves a plain PowerShell prompt where typing still works.
#[test]
fn a_plain_prompt_is_left_when_async_prompt_is_missing() {
    // `scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let scratch: PwshHookScratch = PwshHookScratch::new("missing-program");
    scratch.remove_async_prompt();
    let mut pwsh: InteractivePwsh = scratch.start_pwsh(120);
    pwsh.wait_for_bytes(
        "plain prompt when program is missing",
        WORK_FOLDER_NAME.as_bytes(),
        Duration::from_secs(10),
    );
    assert!(
        pwsh.collected()
            .windows(2)
            .any(|window| return window == b"> "),
        "the plain prompt must show PowerShell's prompt character: {}",
        String::from_utf8_lossy(pwsh.collected())
    );
    assert!(
        results_folders(scratch.runtime()).is_empty()
            && liveness_paths(scratch.runtime()).is_empty(),
        "no worker state may appear when the program is missing"
    );
    let typing_mark: usize = pwsh.collected().len();
    pwsh.send_line("Write-Output TYPING-OK");
    pwsh.wait_for_bytes_after(
        "typed command output",
        typing_mark,
        b"TYPING-OK",
        Duration::from_secs(10),
    );
    wait_for_rendered_prompt(&mut pwsh, typing_mark, "plain prompt after typing");
    let _output: Vec<u8> = pwsh.finish();
}

/// A failing `start` leaves a plain PowerShell prompt where typing still works.
#[test]
fn a_plain_prompt_is_left_when_start_fails() {
    // `scratch` owns this test's disposable folders and fails with install steps when pwsh is missing.
    let scratch: PwshHookScratch = PwshHookScratch::new("start-fails");
    let real_binary: String = format!("'{}'", async_prompt_binary_path());
    let body: String = format!("if [ \"$1\" = start ]; then exit 1; fi\nexec {real_binary} \"$@\"");
    scratch.replace_async_prompt_with_script(&body);
    let mut pwsh: InteractivePwsh = scratch.start_pwsh(120);
    pwsh.wait_for_bytes(
        "plain prompt when start fails",
        WORK_FOLDER_NAME.as_bytes(),
        Duration::from_secs(10),
    );
    let typing_mark: usize = pwsh.collected().len();
    pwsh.send_line("Write-Output TYPING-OK");
    pwsh.wait_for_bytes_after(
        "typed command output",
        typing_mark,
        b"TYPING-OK",
        Duration::from_secs(10),
    );
    wait_for_rendered_prompt(&mut pwsh, typing_mark, "plain prompt after typing");
    assert!(
        results_folders(scratch.runtime()).is_empty(),
        "a failed start must leave no results folder"
    );
    let _output: Vec<u8> = pwsh.finish();
}

/// With the real `before-enter` hook loaded too,
/// in either order,
/// both hooks work.
/// Ignored while `before-enter init` has no PowerShell hook (it accepts only bash,
/// zsh and fish):
/// until it has one,
/// this test could only skip,
/// and a skipped body reported as a pass checks nothing.
#[test]
fn both_hooks_work_in_either_loading_order() {
    // `pwsh_binary()` fails here when pwsh is missing, before the optional before-enter check can skip.
    let _pwsh_path: PathBuf = pwsh_binary();
    // `Some(before_binary)` is the installed before-enter program, or the test skips when absent.
    let Some(before_binary): Option<PathBuf> = before_enter_binary() else {
        println!("skipping both_hooks_work_in_either_loading_order: before-enter is not installed");
        return;
    };
    let orders: [[&str; 2]; 2] = [["before", "async"], ["async", "before"]];
    for order in orders {
        // `scratch` owns this order's disposable folders and fails with install steps when pwsh is missing.
        let scratch: PwshHookScratch =
            PwshHookScratch::new(&format!("both-hooks-{}-{}", order[0], order[1]));
        // `Some(before_hook)` is the real before-enter hook file, or the test skips when it has no PowerShell hook.
        let Some(before_hook): Option<PathBuf> =
            scratch.enable_before_enter(&before_binary, BEFORE_ENTER_RULES)
        else {
            println!(
                "skipping both_hooks_work_in_either_loading_order: before-enter has no PowerShell hook"
            );
            return;
        };
        let async_hook: PathBuf = scratch.hook_file().to_path_buf();
        let (first_path, second_path): (&Path, &Path) = match order[0] {
            "before" => (before_hook.as_path(), async_hook.as_path()),
            _ => (async_hook.as_path(), before_hook.as_path()),
        };
        scratch.set_profile_sources(&[first_path, second_path]);
        let mut pwsh: InteractivePwsh = start_pwsh_with_hook(&scratch);
        let mut groups = scratch.wait_for_worker_log(1, Duration::from_secs(10));
        let first_group: i32 = groups[0].1;
        assert!(
            group_is_alive(first_group),
            "order {order:?}: first worker group is not alive"
        );
        let rewrite_mark: usize = pwsh.collected().len();
        pwsh.send_line("typed");
        let rewritten_path: PathBuf = scratch.work().join("rewritten");
        wait_until("before-enter rewrite ran", Duration::from_secs(10), || {
            return rewritten_path.exists();
        });
        wait_for_rendered_prompt(&mut pwsh, rewrite_mark, "prompt after rewrite");
        groups = scratch.wait_for_worker_log(2, Duration::from_secs(10));
        let second_group: i32 = groups[1].1;
        wait_for_group_ended(first_group, "worker ended by rewritten command");
        assert!(
            group_is_alive(second_group),
            "order {order:?}: second worker group is not alive"
        );
        assert!(
            !scratch.work().join("typed").exists(),
            "order {order:?}: the typed line must be rewritten"
        );
        let hold_mark: usize = pwsh.collected().len();
        pwsh.send_line("touch held");
        pwsh.wait_for_bytes_after(
            "before-enter question",
            hold_mark,
            b"as you typed it",
            Duration::from_secs(10),
        );
        assert!(
            !scratch.work().join("changed").exists(),
            "order {order:?}: a held line must not run before confirmation"
        );
        assert!(
            group_is_alive(second_group),
            "order {order:?}: the worker must go on during the question"
        );
        pwsh.send("\r");
        let changed_path: PathBuf = scratch.work().join("changed");
        wait_until(
            "before-enter confirmed line ran",
            Duration::from_secs(10),
            || return changed_path.exists(),
        );
        wait_for_rendered_prompt(&mut pwsh, hold_mark, "prompt after held line");
        groups = scratch.wait_for_worker_log(3, Duration::from_secs(10));
        let third_group: i32 = groups[2].1;
        wait_for_group_ended(second_group, "worker ended by confirmed held line");
        assert!(
            group_is_alive(third_group),
            "order {order:?}: third worker group is not alive"
        );
        assert!(
            !scratch.work().join("held").exists(),
            "order {order:?}: the original held command must not run"
        );
        let _output: Vec<u8> = pwsh.finish();
        wait_for_group_ended(third_group, "last worker group ended on shell exit");
        wait_until(
            "runtime state gone after shell exit",
            Duration::from_secs(10),
            || {
                return results_folders(scratch.runtime()).is_empty()
                    && liveness_paths(scratch.runtime()).is_empty();
            },
        );
    }
}

/// The line `async-prompt init --every-shell` writes into the PowerShell profile loads in real pwsh.
/// Why:
/// A start file line only proves itself when the shell that reads the file runs the hook.
#[test]
fn the_line_init_every_shell_writes_loads_in_real_pwsh() {
    let scratch: PwshHookScratch = PwshHookScratch::new("init-every-shell-line");
    fs::write(scratch.profile_file(), "").expect("clears the fixture profile");
    let pwsh_program: PathBuf = pwsh_binary();
    let mut environment = scratch.environment().clone();
    let mut folders: Vec<PathBuf> = vec![
        pwsh_program
            .parent()
            .expect("pwsh lies in a folder")
            .to_path_buf(),
    ];
    if let Some(path_value) = environment.get(&std::ffi::OsString::from("PATH")) {
        folders.extend(std::env::split_paths(path_value));
    }
    environment.insert(
        std::ffi::OsString::from("PATH"),
        std::env::join_paths(folders).expect("joins the fixture PATH"),
    );
    let added = Command::new(async_prompt_binary())
        .args(["init", "--every-shell"])
        .env_clear()
        .envs(&environment)
        .output()
        .expect("run async-prompt init --every-shell");
    assert!(
        added.status.success(),
        "{}",
        String::from_utf8_lossy(&added.stderr)
    );
    let written: String =
        fs::read_to_string(scratch.profile_file()).expect("read the profile init wrote");
    assert!(written.contains("async-prompt init pwsh"), "{written}");
    let mut pwsh: InteractivePwsh = scratch.start_pwsh(120);
    pwsh.wait_for_bytes(
        "hook prompt character from the start file",
        "❯".as_bytes(),
        Duration::from_secs(10),
    );
    let _output: Vec<u8> = pwsh.finish();
    wait_until(
        "runtime state gone after shell exit",
        Duration::from_secs(10),
        || {
            return results_folders(scratch.runtime()).is_empty()
                && liveness_paths(scratch.runtime()).is_empty();
        },
    );
}
