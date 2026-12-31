#![cfg(unix)]

//! What:
//! Checks the bash hook `async-prompt init bash` prints in a real interactive bash on a pseudo-terminal:
//! each prompt starts and ends its own worker,
//! a command,
//! an empty Enter,
//! Ctrl+C and a continuation line end it,
//! `$?` and the job state survive,
//! a plain prompt falls back,
//! and it works beside `before-enter` in either loading order.
//! Why:
//! Only real bash with a controlling terminal shows the hook's prompts,
//! process groups and signals.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/bash_hook.test.ts
//! ```

use monochromatic_empty_home as _;

mod bash_hook_fixtures;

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
/// `BashHookScratch` makes disposable folders and a real bash pty session;
/// `InteractiveBash` drives that session;
/// `before_enter_binary` finds the real before-enter program;
/// the rest read process groups,
/// results folders and wait with deadlines.
/// Why:
/// Every test uses disposable folders,
/// real terminal bytes and real processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BashHookScratch, InteractiveBash, beforeEnterBinary, quotePath, groupIsAlive, readGroupLog, resultsFolders, livenessPaths, runtimeIsEmpty, waitUntil, CONTINUATION_PROMPT, INITIAL_PROMPT, WORK_FOLDER_NAME } from './bash_hook_fixtures/mod.ts';
/// ```
use crate::bash_hook_fixtures::{
    BashHookScratch,
    CONTINUATION_PROMPT,
    INITIAL_PROMPT,
    InteractiveBash,
    WORK_FOLDER_NAME,
    async_prompt_binary,
    before_enter_binary,
    group_is_alive,
    liveness_paths,
    quote_path,
    read_group_log,
    results_folders,
    runtime_is_empty,
    wait_until,
};

/// What:
/// The rules loaded by the before-enter hook in the two-hook test.
/// `&str` is borrowed fixed JSONC text (sibling:
/// `String`,
/// owned).
/// Why:
/// One rule rewrites a line and one holds a line,
/// which proves both hooks' Enter handling and command-start step still work together.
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
/// Starts real interactive bash and sources the async-prompt hook,
/// waiting for its first rendered prompt.
/// `scratch` is borrowed;
/// the returned `InteractiveBash` owns the session.
/// Why:
/// Every hook test begins with the same hook load and first prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startBashWithHook(scratch: BashHookScratch): InteractiveBash
/// ```
fn start_bash_with_hook(scratch: &BashHookScratch) -> InteractiveBash {
    // `scratch.start_bash(240)` starts bash on a 240-column pseudo-terminal in the fixture working folder.
    let mut bash: InteractiveBash = scratch.start_bash(240);
    // Wait for bash's own prompt before typing its first command.
    bash.wait_for_bytes(
        "initial bash prompt",
        INITIAL_PROMPT.as_bytes(),
        Duration::from_secs(5),
    );
    // The source command is one line naming the generated hook file.
    let source_line: String = format!(". {}", quote_path(scratch.hook_file()));
    bash.send_line(&source_line);
    // The hook's rendered prompt shows the working folder's name.
    bash.wait_for_bytes(
        "first hook prompt",
        WORK_FOLDER_NAME.as_bytes(),
        Duration::from_secs(5),
    );
    return bash;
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
    // `wait_until` polls until the group list is empty.
    wait_until(label, Duration::from_secs(5), || {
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
    // `wait_until` checks whether the folder path still exists.
    wait_until(label, Duration::from_secs(5), || {
        return !folder.exists();
    });
}

/// What:
/// Waits for the next rendered hook prompt after a recorded byte offset.
/// `bash` is borrowed mutably,
/// `start` is the offset before typing,
/// and `label` names the wait.
/// Why:
/// Searching only new bytes avoids matching an earlier prompt or command echo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForRenderedPrompt(bash: InteractiveBash, start: number, label: string): void
/// ```
fn wait_for_rendered_prompt(
    bash: &mut InteractiveBash,
    start: usize,
    label: &str,
) {
    // `wait_for_bytes_after` waits for the folder name in output that came after `start`.
    bash.wait_for_bytes_after(
        label,
        start,
        WORK_FOLDER_NAME.as_bytes(),
        Duration::from_secs(5),
    );
}

/// Several prompts in a row each start their own worker,
/// end the one before and leave no worker after exit.
#[test]
fn several_prompts_in_a_row_each_start_and_end_their_worker() {
    // `scratch` owns this test's disposable folders.
    let scratch: BashHookScratch = BashHookScratch::new("several-prompts");
    // `bash` is the live interactive shell with the hook sourced.
    let mut bash: InteractiveBash = start_bash_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let mut groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // `current_group` is the group the active prompt's worker started.
    let mut current_group: i32 = groups[0].1;
    // The active worker's group still has its slow child.
    assert!(
        group_is_alive(current_group),
        "first worker group {current_group} is not alive"
    );
    // The runtime folder holds exactly one results folder, this prompt's.
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    assert_eq!(
        folders.len(),
        1,
        "one prompt must have one results folder: {folders:?}"
    );
    // `current_folder` is the active prompt's results folder.
    let mut current_folder: PathBuf = folders.pop().expect("one results folder");
    // The real start removed the hook's liveness path already.
    assert!(
        liveness_paths(scratch.runtime()).is_empty(),
        "no liveness path may remain after start"
    );
    // Each line runs one new prompt; the empty line is an empty Enter.
    let lines: [&str; 3] = ["echo first", "", "true"];
    for line in lines {
        // `mark` is the output offset before typing this line.
        let mark: usize = bash.collected().len();
        bash.send_line(line);
        // Wait until bash shows the next rendered prompt.
        wait_for_rendered_prompt(&mut bash, mark, "next prompt in the row");
        // The new prompt's slow stand-in logs one more group.
        let next_count: usize = groups.len() + 1;
        groups = scratch.wait_for_worker_log(next_count, Duration::from_secs(5));
        // `next_group` is the newly started worker's group.
        let next_group: i32 = groups[next_count - 1].1;
        assert_ne!(
            next_group, current_group,
            "each prompt must start a new worker group"
        );
        // The earlier worker and its slow child must be gone.
        wait_for_group_ended(current_group, "earlier worker group ended");
        // The earlier results folder must be removed.
        wait_for_folder_ended(&current_folder, "earlier results folder removed");
        // Only the new prompt's results folder remains.
        wait_until(
            "one results folder for the new prompt",
            Duration::from_secs(5),
            || return results_folders(scratch.runtime()).len() == 1,
        );
        // `folders` is the new prompt's single results folder.
        let mut next_folders: Vec<PathBuf> = results_folders(scratch.runtime());
        let next_folder: PathBuf = next_folders.pop().expect("one new results folder");
        assert_ne!(
            next_folder, current_folder,
            "the new prompt must have a new results folder"
        );
        // The new worker must still be alive at its prompt.
        assert!(
            group_is_alive(next_group),
            "new worker group {next_group} is not alive"
        );
        // The liveness path of the new prompt was removed by start too.
        assert!(
            liveness_paths(scratch.runtime()).is_empty(),
            "no liveness path may remain after the new start"
        );
        // The loop continues from the current prompt's group and folder.
        current_group = next_group;
        current_folder = next_folder;
    }
    // Exiting the shell closes its liveness pipe and ends the last worker.
    let _output: Vec<u8> = bash.finish();
    wait_for_group_ended(current_group, "last worker group ended on shell exit");
    // The results folder and liveness path are gone after the shell ends.
    wait_until(
        "runtime folder empty after shell exit",
        Duration::from_secs(5),
        || return runtime_is_empty(scratch.runtime()),
    );
}

/// A command starts,
/// its worker ends before the command finishes,
/// and the next prompt starts a new one.
#[test]
fn a_command_ends_its_worker_when_it_starts() {
    // `scratch` owns this test's disposable folders.
    let scratch: BashHookScratch = BashHookScratch::new("command-ends-worker");
    // `bash` is the live interactive shell with the hook sourced.
    let mut bash: InteractiveBash = start_bash_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // `first_group` is the group the worker started for the initial prompt.
    let first_group: i32 = groups[0].1;
    // `folders` lists the initial prompt's results folder.
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    assert_eq!(
        folders.len(),
        1,
        "initial prompt must have one results folder"
    );
    // `first_folder` is the initial prompt's results folder.
    let first_folder: PathBuf = folders.pop().expect("initial results folder");
    // `mark` is the output offset before typing the command.
    let mark: usize = bash.collected().len();
    // The command prints a marker, sleeps so the test can look while it runs, then prints another.
    bash.send_line("printf 'CMD-STARTED\\n'; sleep 1; printf 'CMD-DONE\\n'");
    // Wait until the command has started printing itself.
    bash.wait_for_bytes_after(
        "command first marker",
        mark,
        b"CMD-STARTED",
        Duration::from_secs(5),
    );
    // The worker must end when PS0 expands before the command runs, while the sleep is still going.
    wait_for_group_ended(first_group, "worker ended at command start");
    wait_for_folder_ended(&first_folder, "results folder removed at command start");
    // No new prompt has appeared yet, so no new slow stand-in has logged.
    assert_eq!(
        read_group_log(scratch.slow_log()).len(),
        1,
        "no new worker may start before the command ends"
    );
    // The liveness path was removed when the prompt started.
    assert!(
        liveness_paths(scratch.runtime()).is_empty(),
        "no liveness path may remain during the command"
    );
    // Wait for the command's second marker and the next prompt.
    bash.wait_for_bytes_after(
        "command second marker",
        mark,
        b"CMD-DONE",
        Duration::from_secs(5),
    );
    wait_for_rendered_prompt(&mut bash, mark, "prompt after the command");
    // The next prompt starts its own worker.
    let next_groups = scratch.wait_for_worker_log(2, Duration::from_secs(5));
    // `next_group` is the new prompt's worker group.
    let next_group: i32 = next_groups[1].1;
    assert!(
        group_is_alive(next_group),
        "next prompt's worker group {next_group} is not alive"
    );
    // Exiting ends the last worker and cleans the runtime folder.
    let _output: Vec<u8> = bash.finish();
    wait_for_group_ended(next_group, "last worker group ended on shell exit");
    wait_until(
        "runtime folder empty after shell exit",
        Duration::from_secs(5),
        || return runtime_is_empty(scratch.runtime()),
    );
}

/// An empty Enter ends the previous worker when the new prompt appears.
#[test]
fn an_empty_enter_ends_the_worker() {
    // `scratch` owns this test's disposable folders.
    let scratch: BashHookScratch = BashHookScratch::new("empty-enter");
    // `bash` is the live interactive shell with the hook sourced.
    let mut bash: InteractiveBash = start_bash_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // `first_group` is the initial prompt's worker group.
    let first_group: i32 = groups[0].1;
    // `first_folder` is the initial prompt's results folder.
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    let first_folder: PathBuf = folders.pop().expect("initial results folder");
    // `mark` is the output offset before pressing Enter on an empty line.
    let mark: usize = bash.collected().len();
    bash.send_line("");
    wait_for_rendered_prompt(&mut bash, mark, "prompt after empty Enter");
    // The new prompt starts a new worker after the old one ended.
    let next_groups = scratch.wait_for_worker_log(2, Duration::from_secs(5));
    // `next_group` is the new prompt's worker group.
    let next_group: i32 = next_groups[1].1;
    wait_for_group_ended(first_group, "worker ended by empty Enter");
    wait_for_folder_ended(&first_folder, "results folder removed by empty Enter");
    assert!(
        group_is_alive(next_group),
        "new prompt's worker group {next_group} is not alive"
    );
    // Exiting ends the last worker.
    let _output: Vec<u8> = bash.finish();
    wait_for_group_ended(next_group, "last worker group ended on shell exit");
}

/// Ctrl+C at the prompt ends the previous worker when the new prompt appears.
#[test]
fn ctrl_c_at_the_prompt_ends_the_worker() {
    // `scratch` owns this test's disposable folders.
    let scratch: BashHookScratch = BashHookScratch::new("ctrl-c");
    // `bash` is the live interactive shell with the hook sourced.
    let mut bash: InteractiveBash = start_bash_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // `first_group` is the initial prompt's worker group.
    let first_group: i32 = groups[0].1;
    // `first_folder` is the initial prompt's results folder.
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    let first_folder: PathBuf = folders.pop().expect("initial results folder");
    // `mark` is the output offset before sending Ctrl+C.
    let mark: usize = bash.collected().len();
    bash.send("\x03");
    wait_for_rendered_prompt(&mut bash, mark, "prompt after Ctrl+C");
    // The new prompt starts a new worker after the old one ended.
    let next_groups = scratch.wait_for_worker_log(2, Duration::from_secs(5));
    // `next_group` is the new prompt's worker group.
    let next_group: i32 = next_groups[1].1;
    wait_for_group_ended(first_group, "worker ended by Ctrl+C");
    wait_for_folder_ended(&first_folder, "results folder removed by Ctrl+C");
    assert!(
        group_is_alive(next_group),
        "new prompt's worker group {next_group} is not alive"
    );
    // Exiting ends the last worker.
    let _output: Vec<u8> = bash.finish();
    wait_for_group_ended(next_group, "last worker group ended on shell exit");
}

/// A command of several lines ends its worker when the continuation prompt appears.
#[test]
fn a_command_of_several_lines_ends_the_worker_when_continuation_appears() {
    // `scratch` owns this test's disposable folders.
    let scratch: BashHookScratch = BashHookScratch::new("multi-line");
    // `bash` is the live interactive shell with the hook sourced.
    let mut bash: InteractiveBash = start_bash_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // `first_group` is the initial prompt's worker group.
    let first_group: i32 = groups[0].1;
    // `first_folder` is the initial prompt's results folder.
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    let first_folder: PathBuf = folders.pop().expect("initial results folder");
    // `mark` is the output offset before typing the first line of the command.
    let mark: usize = bash.collected().len();
    // The first line is unfinished, so bash shows PS2 instead of running it.
    bash.send_line("echo \"one");
    bash.wait_for_bytes_after(
        "continuation prompt",
        mark,
        CONTINUATION_PROMPT.as_bytes(),
        Duration::from_secs(5),
    );
    // The worker ends as soon as the continuation line appears, before the command is complete.
    wait_for_group_ended(first_group, "worker ended at PS2");
    wait_for_folder_ended(&first_folder, "results folder removed at PS2");
    assert_eq!(
        read_group_log(scratch.slow_log()).len(),
        1,
        "no new worker may start while the command is unfinished"
    );
    // `second_mark` is the offset before typing the rest of the command.
    let second_mark: usize = bash.collected().len();
    bash.send_line("two\"");
    // Both words print when the complete command runs.
    bash.wait_for_bytes_after(
        "multi-line command output",
        second_mark,
        b"one",
        Duration::from_secs(5),
    );
    bash.wait_for_bytes_after(
        "multi-line command second output",
        second_mark,
        b"two",
        Duration::from_secs(5),
    );
    wait_for_rendered_prompt(&mut bash, second_mark, "prompt after multi-line command");
    // The next prompt starts its own worker.
    let next_groups = scratch.wait_for_worker_log(2, Duration::from_secs(5));
    // `next_group` is the new prompt's worker group.
    let next_group: i32 = next_groups[1].1;
    assert!(
        group_is_alive(next_group),
        "next prompt's worker group {next_group} is not alive"
    );
    // Exiting ends the last worker.
    let _output: Vec<u8> = bash.finish();
    wait_for_group_ended(next_group, "last worker group ended on shell exit");
}

/// `$?` reaches `render` and `start`,
/// the start time is noted for the duration,
/// and the next command still sees `$?`.
#[test]
fn exit_status_reaches_render_and_start_and_survives() {
    // `scratch` owns this test's disposable folders.
    let mut scratch: BashHookScratch = BashHookScratch::new("exit-status");
    // `call_log` is the file the wrapper writes each `async-prompt` invocation to.
    let call_log: PathBuf = scratch.root().join("calls.log");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_CALL_LOG",
        call_log.to_str().expect("call log path is UTF-8"),
    );
    // The wrapper logs arguments and then runs the real built program.
    scratch.wrap_with_argument_log();
    // `bash` is the live interactive shell with the hook sourced.
    let mut bash: InteractiveBash = start_bash_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let _groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // Wait for the first prompt's two calls to appear in the log.
    wait_until(
        "first render and start calls logged",
        Duration::from_secs(5),
        || {
            let text: String = fs::read_to_string(&call_log).unwrap_or_default();
            return text
                .lines()
                .filter(|line| return line.starts_with("start "))
                .count()
                >= 1;
        },
    );
    // `first_calls` is the logged argument text of the initial prompt.
    let first_calls: String = fs::read_to_string(&call_log).expect("read call log");
    // The initial prompt sees exit status zero and no command start time.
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
    // `mark` is the output offset before typing the failing command.
    let mark: usize = bash.collected().len();
    bash.send_line("false");
    wait_for_rendered_prompt(&mut bash, mark, "prompt after false");
    // Wait for the next prompt's render and start calls.
    wait_until(
        "second render and start calls logged",
        Duration::from_secs(5),
        || {
            let text: String = fs::read_to_string(&call_log).unwrap_or_default();
            return text
                .lines()
                .filter(|line| return line.starts_with("start "))
                .count()
                >= 2;
        },
    );
    // `calls` is the whole call log after the failing command.
    let calls: String = fs::read_to_string(&call_log).expect("read call log");
    // The last render and start calls must see status 1 and a noted start time.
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
        last_render.contains("--exit-status 1"),
        "render after false must receive status 1: {last_render}"
    );
    assert!(
        last_start.contains("--exit-status 1"),
        "start after false must receive status 1: {last_start}"
    );
    assert!(
        last_render.contains("--command-started-at "),
        "render after a command must receive its start time: {last_render}"
    );
    assert!(
        last_start.contains("--command-started-at "),
        "start after a command must receive its start time: {last_start}"
    );
    // The next command itself must still see `$?` as 1.
    let status_mark: usize = bash.collected().len();
    bash.send_line("echo \"status=$?\"");
    bash.wait_for_bytes_after(
        "status output",
        status_mark,
        b"status=1",
        Duration::from_secs(5),
    );
    // `bash.finish()` also checks the shell exits cleanly.
    let _output: Vec<u8> = bash.finish();
    wait_until(
        "runtime folder empty after shell exit",
        Duration::from_secs(5),
        || return runtime_is_empty(scratch.runtime()),
    );
}

/// The prompt appearance time is noted once and passed to both `render` and `start` for the prompt.
#[test]
fn prompt_appearance_time_reaches_render_and_start() {
    // `scratch` owns this test's disposable folders.
    let mut scratch: BashHookScratch = BashHookScratch::new("appeared-at");
    // `call_log` is the file the wrapper writes each `async-prompt` invocation to.
    let call_log: PathBuf = scratch.root().join("calls.log");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_CALL_LOG",
        call_log.to_str().expect("call log path is UTF-8"),
    );
    // The wrapper logs arguments and then runs the real built program.
    scratch.wrap_with_argument_log();
    // `bash` is the live interactive shell with the hook sourced.
    let bash: InteractiveBash = start_bash_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let _groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // Wait until both the initial render and start calls are logged.
    wait_until(
        "first render and start calls logged",
        Duration::from_secs(5),
        || {
            let text: String = fs::read_to_string(&call_log).unwrap_or_default();
            let renders: bool = text.lines().any(|line| return line.starts_with("render "));
            let starts: bool = text.lines().any(|line| return line.starts_with("start "));
            return renders && starts;
        },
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
    let _output: Vec<u8> = bash.finish();
    wait_until(
        "runtime folder empty after shell exit",
        Duration::from_secs(5),
        || return runtime_is_empty(scratch.runtime()),
    );
}

/// `$!`,
/// the background job count and job control remain unchanged across prompts and reach `start`.
#[test]
fn background_jobs_status_and_job_control_survive() {
    // `scratch` owns this test's disposable folders.
    let mut scratch: BashHookScratch = BashHookScratch::new("job-state");
    // `call_log` is the file the wrapper writes each `async-prompt` invocation to.
    let call_log: PathBuf = scratch.root().join("calls.log");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_CALL_LOG",
        call_log.to_str().expect("call log path is UTF-8"),
    );
    // `pid_file` receives the background job's process number through `$!`.
    let pid_file: PathBuf = scratch.root().join("bg.pid");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_PID_FILE",
        pid_file.to_str().expect("pid file path is UTF-8"),
    );
    // The wrapper logs arguments and then runs the real built program.
    scratch.wrap_with_argument_log();
    // `bash` is the live interactive shell with the hook sourced.
    let mut bash: InteractiveBash = start_bash_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let _groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // Wait for the initial start call to be logged.
    wait_until("first start call logged", Duration::from_secs(5), || {
        let text: String = fs::read_to_string(&call_log).unwrap_or_default();
        return text
            .lines()
            .filter(|line| return line.starts_with("start "))
            .count()
            >= 1;
    });
    // The initial prompt has no background jobs.
    let initial_calls: String = fs::read_to_string(&call_log).expect("read call log");
    let initial_start: &str = initial_calls
        .lines()
        .find(|line| return line.starts_with("start "))
        .expect("initial start logged");
    assert!(
        initial_start.contains("--background-jobs 0"),
        "initial start must see zero background jobs: {initial_start}"
    );
    // Start one background sleep and record its `$!` in the pid file.
    let bg_mark: usize = bash.collected().len();
    bash.send_line("sleep 30 & printf '%s\\n' \"$!\" > \"$ASYNC_PROMPT_TEST_PID_FILE\"");
    wait_for_rendered_prompt(&mut bash, bg_mark, "prompt after background job");
    wait_until(
        "background pid file written",
        Duration::from_secs(5),
        || {
            return pid_file.exists()
                && !fs::read_to_string(&pid_file)
                    .unwrap_or_default()
                    .trim()
                    .is_empty();
        },
    );
    // `background_pid` is the recorded sleep process number.
    let background_pid: i32 = fs::read_to_string(&pid_file)
        .expect("read background pid file")
        .trim()
        .parse()
        .expect("background pid is an integer");
    // Wait for the start call of the prompt after the background job.
    wait_until("second start call logged", Duration::from_secs(5), || {
        let text: String = fs::read_to_string(&call_log).unwrap_or_default();
        return text
            .lines()
            .filter(|line| return line.starts_with("start "))
            .count()
            >= 2;
    });
    // The prompt after the background job sees one background job.
    let calls_after_background: String = fs::read_to_string(&call_log).expect("read call log");
    let start_after_background: &str = calls_after_background
        .lines()
        .filter(|line| return line.starts_with("start "))
        .nth(1)
        .expect("second start logged");
    assert!(
        start_after_background.contains("--background-jobs 1"),
        "start after the background job must see one job: {start_after_background}"
    );
    // An empty Enter passes another prompt that must not change `$!`, job count or monitor mode.
    let empty_mark: usize = bash.collected().len();
    bash.send_line("");
    wait_for_rendered_prompt(
        &mut bash,
        empty_mark,
        "prompt after empty enter with background job",
    );
    // `state_mark` is the output offset before asking the shell for its job state.
    let state_mark: usize = bash.collected().len();
    bash.send_line(
        "echo \"BANG=$! JOBS=$(jobs -p | wc -l) MONITOR=$([[ $- == *m* ]] && echo yes || echo no)\"",
    );
    // Wait for the printed `$!` line and inspect the whole job state text.
    bash.wait_for_bytes_after(
        "job state output",
        state_mark,
        format!("BANG={background_pid}").as_bytes(),
        Duration::from_secs(5),
    );
    // `state_text` is the terminal text after the job state command started.
    let state_text: String = String::from_utf8_lossy(&bash.collected()[state_mark..]).into_owned();
    assert!(
        state_text.contains("JOBS=1"),
        "the background job count must remain one: {state_text}"
    );
    assert!(
        state_text.contains("MONITOR=yes"),
        "job control must remain on: {state_text}"
    );
    // `bash.finish()` exits the shell; the background sleep is killed first so it does not outlive the test.
    let kill_mark: usize = bash.collected().len();
    bash.send_line(&format!("kill {background_pid}"));
    wait_for_rendered_prompt(
        &mut bash,
        kill_mark,
        "prompt after killing the background job",
    );
    let _output: Vec<u8> = bash.finish();
    // The background sleep must be gone after the kill.
    let process_path: PathBuf = PathBuf::from(format!("/proc/{background_pid}"));
    wait_until("background sleep ended", Duration::from_secs(5), || {
        return !process_path.exists();
    });
}

/// A missing `async-prompt` leaves a plain bash prompt where typing still works.
#[test]
fn a_plain_prompt_is_left_when_async_prompt_is_missing() {
    // `scratch` owns this test's disposable folders.
    let scratch: BashHookScratch = BashHookScratch::new("missing-program");
    // Removing the link makes `type -P async-prompt` find nothing.
    scratch.remove_async_prompt();
    // `bash` starts before the hook is sourced.
    let mut bash: InteractiveBash = scratch.start_bash(240);
    bash.wait_for_bytes(
        "initial bash prompt",
        INITIAL_PROMPT.as_bytes(),
        Duration::from_secs(5),
    );
    // `mark` is the output offset before sourcing the hook.
    let mark: usize = bash.collected().len();
    bash.send_line(&format!(". {}", quote_path(scratch.hook_file())));
    // The plain prompt bash draws itself shows the working folder's name.
    wait_for_rendered_prompt(&mut bash, mark, "plain prompt when program is missing");
    // The plain prompt ends with bash's own `$ ` prompt character.
    let prompt_text: String = String::from_utf8_lossy(&bash.collected()[mark..]).into_owned();
    assert!(
        prompt_text.contains("$ "),
        "the plain prompt must show bash's prompt character: {prompt_text}"
    );
    // Typing still works at the plain prompt.
    let typing_mark: usize = bash.collected().len();
    bash.send_line("echo TYPING-OK");
    bash.wait_for_bytes_after(
        "typed command output",
        typing_mark,
        b"TYPING-OK",
        Duration::from_secs(5),
    );
    wait_for_rendered_prompt(&mut bash, typing_mark, "plain prompt after typing");
    // No worker, results folder or liveness path was made.
    assert!(
        runtime_is_empty(scratch.runtime()),
        "no worker state may appear when the program is missing"
    );
    let _output: Vec<u8> = bash.finish();
}

/// A failing `start` leaves a plain bash prompt where typing still works.
#[test]
fn a_plain_prompt_is_left_when_start_fails() {
    // `scratch` owns this test's disposable folders.
    let scratch: BashHookScratch = BashHookScratch::new("start-fails");
    // The stand-in fails `start` and runs the real program for every other command.
    let real_binary: String = quote_path(Path::new(async_prompt_binary_path()));
    let body: String = format!("if [ \"$1\" = start ]; then exit 1; fi\nexec {real_binary} \"$@\"");
    scratch.replace_async_prompt_with_script(&body);
    // `bash` starts before the hook is sourced.
    let mut bash: InteractiveBash = scratch.start_bash(240);
    bash.wait_for_bytes(
        "initial bash prompt",
        INITIAL_PROMPT.as_bytes(),
        Duration::from_secs(5),
    );
    // `mark` is the output offset before sourcing the hook.
    let mark: usize = bash.collected().len();
    bash.send_line(&format!(". {}", quote_path(scratch.hook_file())));
    // The plain prompt bash draws itself shows the working folder's name.
    wait_for_rendered_prompt(&mut bash, mark, "plain prompt when start fails");
    // Typing still works at the plain prompt.
    let typing_mark: usize = bash.collected().len();
    bash.send_line("echo TYPING-OK");
    bash.wait_for_bytes_after(
        "typed command output",
        typing_mark,
        b"TYPING-OK",
        Duration::from_secs(5),
    );
    wait_for_rendered_prompt(&mut bash, typing_mark, "plain prompt after typing");
    // No results folder was left behind by a worker.
    assert!(
        results_folders(scratch.runtime()).is_empty(),
        "a failed start must leave no results folder"
    );
    let _output: Vec<u8> = bash.finish();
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

/// With the real `before-enter` hook loaded too,
/// in either order,
/// both hooks work.
#[test]
fn both_hooks_work_in_either_loading_order() {
    // `Some(before_binary)` is the installed before-enter program, or the test skips when absent.
    let Some(before_binary) = before_enter_binary() else {
        println!("skipping both_hooks_work_in_either_loading_order: before-enter is not installed");
        return;
    };
    // `orders` runs the test with before-enter loaded first and with async-prompt loaded first.
    let orders: [[&str; 2]; 2] = [["before", "async"], ["async", "before"]];
    for order in orders {
        // `scratch` owns this order's disposable folders.
        let scratch: BashHookScratch =
            BashHookScratch::new(&format!("both-hooks-{}-{}", order[0], order[1]));
        // `before_hook` is the real before-enter hook file with the test rules installed.
        let before_hook: PathBuf = scratch.enable_before_enter(&before_binary, BEFORE_ENTER_RULES);
        // `async_hook` is this package's generated bash hook.
        let async_hook: PathBuf = scratch.hook_file().to_path_buf();
        // `bash` starts before either hook is sourced.
        let mut bash: InteractiveBash = scratch.start_bash(240);
        bash.wait_for_bytes(
            "initial bash prompt",
            INITIAL_PROMPT.as_bytes(),
            Duration::from_secs(5),
        );
        // `first_path` and `second_path` name the two hook files in this order.
        let (first_path, second_path): (&Path, &Path) = match order[0] {
            "before" => (before_hook.as_path(), async_hook.as_path()),
            _ => (async_hook.as_path(), before_hook.as_path()),
        };
        // `mark` is the output offset before sourcing the two hooks.
        let mark: usize = bash.collected().len();
        bash.send_line(&format!(
            ". {}; . {}",
            quote_path(first_path),
            quote_path(second_path)
        ));
        // Once both are loaded, the next prompt is the async-prompt hook's rendered prompt.
        wait_for_rendered_prompt(&mut bash, mark, "prompt after loading both hooks");
        // `groups` accumulates each prompt's slow stand-in group.
        let mut groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
        // `first_group` is the worker group of the first hooked prompt.
        let first_group: i32 = groups[0].1;
        assert!(
            group_is_alive(first_group),
            "order {order:?}: first worker group is not alive"
        );
        // A line before-enter rewrites runs the rewritten command and ends the worker.
        let rewrite_mark: usize = bash.collected().len();
        bash.send_line("typed");
        // Wait until the rewritten command creates its file.
        let rewritten_path: PathBuf = scratch.work().join("rewritten");
        wait_until("before-enter rewrite ran", Duration::from_secs(5), || {
            return rewritten_path.exists();
        });
        wait_for_rendered_prompt(&mut bash, rewrite_mark, "prompt after rewrite");
        groups = scratch.wait_for_worker_log(2, Duration::from_secs(5));
        // `second_group` is the worker group of the prompt after the rewritten command.
        let second_group: i32 = groups[1].1;
        wait_for_group_ended(first_group, "worker ended by rewritten command");
        assert!(
            group_is_alive(second_group),
            "order {order:?}: second worker group is not alive"
        );
        // The typed command itself did not run.
        assert!(
            !scratch.work().join("typed").exists(),
            "order {order:?}: the typed line must be rewritten"
        );
        // A held line shows before-enter's question, then Enter runs the rewritten command.
        let hold_mark: usize = bash.collected().len();
        bash.send_line("touch held");
        bash.wait_for_bytes_after(
            "before-enter question",
            hold_mark,
            b"as you typed it",
            Duration::from_secs(5),
        );
        // No command has run yet; the worker may still paint the prompt.
        assert!(
            !scratch.work().join("changed").exists(),
            "order {order:?}: a held line must not run before confirmation"
        );
        assert!(
            group_is_alive(second_group),
            "order {order:?}: the worker must go on during the question"
        );
        // Enter confirms the held line and runs the rewritten `touch changed`.
        bash.send("\r");
        let changed_path: PathBuf = scratch.work().join("changed");
        wait_until(
            "before-enter confirmed line ran",
            Duration::from_secs(5),
            || return changed_path.exists(),
        );
        wait_for_rendered_prompt(&mut bash, hold_mark, "prompt after held line");
        groups = scratch.wait_for_worker_log(3, Duration::from_secs(5));
        // `third_group` is the worker group of the prompt after the held command.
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
        // Exiting ends the last worker and leaves the runtime folder empty.
        let _output: Vec<u8> = bash.finish();
        wait_for_group_ended(third_group, "last worker group ended on shell exit");
        wait_until(
            "runtime folder empty after shell exit",
            Duration::from_secs(5),
            || return runtime_is_empty(scratch.runtime()),
        );
    }
}

/// The line `async-prompt init --every-shell` writes into `~/.bashrc` loads in real bash.
/// Why:
/// A start file line only proves itself when the shell that reads the file runs the hook.
#[test]
fn the_line_init_every_shell_writes_loads_in_real_bash() {
    let scratch: BashHookScratch = BashHookScratch::new("init-every-shell-line");
    let added = Command::new(async_prompt_binary())
        .args(["init", "--every-shell"])
        .env_clear()
        .envs(scratch.environment())
        .output()
        .expect("run async-prompt init --every-shell");
    assert!(
        added.status.success(),
        "{}",
        String::from_utf8_lossy(&added.stderr)
    );
    let bashrc: PathBuf = scratch.root().join("home").join(".bashrc");
    let written: String = fs::read_to_string(&bashrc).expect("read the bashrc init wrote");
    assert!(written.contains("async-prompt init bash"), "{written}");
    let mut bash: InteractiveBash = scratch.start_bash(240);
    bash.wait_for_bytes(
        "initial bash prompt",
        INITIAL_PROMPT.as_bytes(),
        Duration::from_secs(5),
    );
    let mark: usize = bash.collected().len();
    bash.send_line(". \"$HOME/.bashrc\"");
    bash.wait_for_bytes_after(
        "hook prompt from the start file",
        mark,
        WORK_FOLDER_NAME.as_bytes(),
        Duration::from_secs(5),
    );
    let _output: Vec<u8> = bash.finish();
    wait_until(
        "runtime folder empty after shell exit",
        Duration::from_secs(5),
        || return runtime_is_empty(scratch.runtime()),
    );
}
