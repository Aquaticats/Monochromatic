#![cfg(unix)]

//! What:
//! Checks the fish hook `async-prompt init fish` prints in a real interactive fish on a pseudo-terminal:
//! each prompt starts and ends its own worker,
//! a command,
//! an empty Enter and Ctrl+C end it,
//! a result arriving after the prompt shows without a key pressed,
//! `$status`,
//! background jobs and job control survive,
//! a plain prompt falls back,
//! and it works beside `before-enter` in either loading order.
//! Why:
//! Only real fish with its line editor and a controlling terminal shows the hook's `SIGUSR1` repaint,
//! its event handlers,
//! process groups and signals.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/fish_hook.test.ts
//! ```

use monochromatic_empty_home as _;

mod fish_hook_fixtures;

/// Import the file functions.
/// What:
/// `fs` reads the argument log,
/// checks marker files and process folders.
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
/// its sibling `PathBuf` owns its text and can grow.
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
/// `FishHookScratch` makes disposable folders and a real fish pty session;
/// `InteractiveFish` drives that session;
/// `before_enter_binary` finds the real before-enter program;
/// the rest read process groups,
/// results folders and wait with deadlines.
/// Why:
/// Every test uses disposable folders,
/// real terminal bytes and real processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FishHookScratch, InteractiveFish, beforeEnterBinary, quotePath, groupIsAlive, readGroupLog, resultsFolders, hookPipePaths, runtimeIsEmpty, waitUntil, INITIAL_PROMPT, LATE_CONFIGURATION, WORK_FOLDER_NAME } from './fish_hook_fixtures/mod.ts';
/// ```
use crate::fish_hook_fixtures::{
    FishHookScratch,
    INITIAL_PROMPT,
    InteractiveFish,
    LATE_CONFIGURATION,
    WORK_FOLDER_NAME,
    async_prompt_binary,
    before_enter_binary,
    group_is_alive,
    hook_pipe_paths,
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
/// Starts real interactive fish and sources the async-prompt hook,
/// waiting for its first rendered prompt.
/// `scratch` is borrowed;
/// the returned `InteractiveFish` owns the session.
/// Why:
/// Every hook test begins with the same hook load and first prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startFishWithHook(scratch: FishHookScratch): InteractiveFish
/// ```
fn start_fish_with_hook(scratch: &FishHookScratch) -> InteractiveFish {
    // `scratch.start_fish(240)` starts fish on a 240-column pseudo-terminal in the fixture working folder.
    let mut fish: InteractiveFish = scratch.start_fish(240);
    // Wait for fish's own prompt before typing its first command.
    fish.wait_for_bytes(
        "initial fish prompt",
        INITIAL_PROMPT.as_bytes(),
        Duration::from_secs(5),
    );
    // `mark` is the output offset before sourcing the hook.
    let mark: usize = fish.collected().len();
    // The source command is one line naming the generated hook file.
    let source_line: String = format!("source {}", quote_path(scratch.hook_file()));
    fish.send_line(&source_line);
    // The hook's rendered prompt shows the working folder's name.
    fish.wait_for_bytes_after(
        "first hook prompt",
        mark,
        WORK_FOLDER_NAME.as_bytes(),
        Duration::from_secs(5),
    );
    return fish;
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
/// `fish` is borrowed mutably,
/// `start` is the offset before typing,
/// and `label` names the wait.
/// Why:
/// Searching only new bytes avoids matching an earlier prompt or command echo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForRenderedPrompt(fish: InteractiveFish, start: number, label: string): void
/// ```
fn wait_for_rendered_prompt(
    fish: &mut InteractiveFish,
    start: usize,
    label: &str,
) {
    // `wait_for_bytes_after` waits for the folder name in output that came after `start`.
    fish.wait_for_bytes_after(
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
    let scratch: FishHookScratch = FishHookScratch::new("several-prompts");
    // `fish` is the live interactive shell with the hook sourced.
    let mut fish: InteractiveFish = start_fish_with_hook(&scratch);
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
    // Each line runs one new prompt; the empty line is an empty Enter.
    let lines: [&str; 3] = ["echo first", "", "true"];
    for line in lines {
        // `mark` is the output offset before typing this line.
        let mark: usize = fish.collected().len();
        fish.send_line(line);
        // Wait until fish shows the next rendered prompt.
        wait_for_rendered_prompt(&mut fish, mark, "next prompt in the row");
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
        // The loop continues from the current prompt's group and folder.
        current_group = next_group;
        current_folder = next_folder;
    }
    // Exiting the shell ends the last worker.
    let _output: Vec<u8> = fish.finish();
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
    let scratch: FishHookScratch = FishHookScratch::new("command-ends-worker");
    // `fish` is the live interactive shell with the hook sourced.
    let mut fish: InteractiveFish = start_fish_with_hook(&scratch);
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
    let mark: usize = fish.collected().len();
    // The command prints a marker, sleeps so the test can look while it runs, then prints another.
    fish.send_line("printf 'CMD-STARTED\\n'; sleep 1; printf 'CMD-DONE\\n'");
    // Wait until the command has started printing itself.
    fish.wait_for_bytes_after(
        "command first marker",
        mark,
        b"CMD-STARTED",
        Duration::from_secs(5),
    );
    // The worker must end when fish_preexec runs before the command, while the sleep is still going.
    wait_for_group_ended(first_group, "worker ended at command start");
    wait_for_folder_ended(&first_folder, "results folder removed at command start");
    // No new prompt has appeared yet, so no new slow stand-in has logged.
    assert_eq!(
        read_group_log(scratch.slow_log()).len(),
        1,
        "no new worker may start before the command ends"
    );
    // Wait for the command's second marker and the next prompt.
    fish.wait_for_bytes_after(
        "command second marker",
        mark,
        b"CMD-DONE",
        Duration::from_secs(5),
    );
    wait_for_rendered_prompt(&mut fish, mark, "prompt after the command");
    // The next prompt starts its own worker.
    let next_groups = scratch.wait_for_worker_log(2, Duration::from_secs(5));
    // `next_group` is the new prompt's worker group.
    let next_group: i32 = next_groups[1].1;
    assert!(
        group_is_alive(next_group),
        "next prompt's worker group {next_group} is not alive"
    );
    // Exiting ends the last worker and cleans the runtime folder.
    let _output: Vec<u8> = fish.finish();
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
    let scratch: FishHookScratch = FishHookScratch::new("empty-enter");
    // `fish` is the live interactive shell with the hook sourced.
    let mut fish: InteractiveFish = start_fish_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // `first_group` is the first prompt's worker group.
    let first_group: i32 = groups[0].1;
    // `folders` lists the initial prompt's results folder.
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    // `first_folder` is the initial prompt's results folder.
    let first_folder: PathBuf = folders.pop().expect("initial results folder");
    // `mark` is the output offset before pressing Enter on an empty line.
    let mark: usize = fish.collected().len();
    fish.send_line("");
    wait_for_rendered_prompt(&mut fish, mark, "prompt after empty Enter");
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
    let _output: Vec<u8> = fish.finish();
    wait_for_group_ended(next_group, "last worker group ended on shell exit");
}

/// Ctrl+C at the prompt ends the previous worker and the shell stays usable.
#[test]
fn ctrl_c_at_the_prompt_ends_the_worker() {
    // `scratch` owns this test's disposable folders.
    let scratch: FishHookScratch = FishHookScratch::new("ctrl-c");
    // `fish` is the live interactive shell with the hook sourced.
    let mut fish: InteractiveFish = start_fish_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // `first_group` is the first prompt's worker group.
    let first_group: i32 = groups[0].1;
    // `folders` lists the initial prompt's results folder.
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    // `first_folder` is the initial prompt's results folder.
    let first_folder: PathBuf = folders.pop().expect("initial results folder");
    fish.send("\x03");
    // Ctrl+C at fish's prompt sends no new prompt, so the worker ends at the interrupt itself.
    wait_for_group_ended(first_group, "worker ended by Ctrl+C");
    wait_for_folder_ended(&first_folder, "results folder removed by Ctrl+C");
    // The shell still runs a command afterwards and its next prompt starts a new worker.
    let mark: usize = fish.collected().len();
    fish.send_line("true");
    wait_for_rendered_prompt(&mut fish, mark, "prompt after command after Ctrl+C");
    let next_groups = scratch.wait_for_worker_log(2, Duration::from_secs(5));
    // `next_group` is the new prompt's worker group.
    let next_group: i32 = next_groups[1].1;
    assert!(
        group_is_alive(next_group),
        "new prompt's worker group {next_group} is not alive"
    );
    // Exiting ends the last worker.
    let _output: Vec<u8> = fish.finish();
    wait_for_group_ended(next_group, "last worker group ended on shell exit");
}

/// A result arriving after the prompt shows repaints the prompt without any key pressed.
#[test]
fn a_result_arriving_after_the_prompt_shows_without_a_key_pressed() {
    // `scratch` owns this test's disposable folders.
    let scratch: FishHookScratch = FishHookScratch::new("late-result");
    // The configuration adds a late segment while the slow segment keeps the worker alive.
    scratch.write_configuration(LATE_CONFIGURATION);
    // The late stand-in sleeps briefly, then prints its result text and exits.
    scratch.write_stand_in("late-tool", "sleep 0.4\nprintf 'late-result\\n'");
    // `fish` is the live interactive shell with the hook sourced.
    let mut fish: InteractiveFish = start_fish_with_hook(&scratch);
    // Wait for the prompt's slow stand-in so the worker has started both segments.
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // `mark` is the output offset after the initial hook prompt appeared.
    let mark: usize = fish.collected().len();
    // No key is sent: fish must receive the worker's SIGUSR1 and repaint by itself.
    fish.wait_for_bytes_after(
        "late result repainted without a key",
        mark,
        b"late-result",
        Duration::from_secs(5),
    );
    // The slow stand-in keeps this prompt's worker alive while the result was painted.
    assert!(
        group_is_alive(groups[0].1),
        "the worker must still be alive while the late result was painted"
    );
    // Exiting ends the last worker.
    let _output: Vec<u8> = fish.finish();
    wait_for_group_ended(groups[0].1, "last worker group ended on shell exit");
    wait_until(
        "runtime folder empty after shell exit",
        Duration::from_secs(5),
        || return runtime_is_empty(scratch.runtime()),
    );
}

/// `$status` reaches `render` and `start`,
/// the start time is noted for the duration,
/// and the next command still sees `$status`.
#[test]
fn exit_status_reaches_render_and_start_and_survives() {
    // `scratch` owns this test's disposable folders.
    let mut scratch: FishHookScratch = FishHookScratch::new("exit-status");
    // `call_log` is the file the wrapper writes each `async-prompt` invocation to.
    let call_log: PathBuf = scratch.root().join("calls.log");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_CALL_LOG",
        call_log.to_str().expect("call log path is UTF-8"),
    );
    // The wrapper logs arguments and then runs the real built program.
    scratch.wrap_with_argument_log();
    // `fish` is the live interactive shell with the hook sourced.
    let mut fish: InteractiveFish = start_fish_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let _groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // Wait for the first prompt's start call to appear in the log.
    wait_until("first start call logged", Duration::from_secs(5), || {
        let text: String = fs::read_to_string(&call_log).unwrap_or_default();
        return text
            .lines()
            .filter(|line| return line.starts_with("start "))
            .count()
            >= 1;
    });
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
    let mark: usize = fish.collected().len();
    fish.send_line("false");
    wait_for_rendered_prompt(&mut fish, mark, "prompt after false");
    // Wait for the next prompt's start and render calls; fish redraws its prompt while typing too.
    wait_until(
        "second start and render calls logged",
        Duration::from_secs(5),
        || {
            let text: String = fs::read_to_string(&call_log).unwrap_or_default();
            let starts: usize = text
                .lines()
                .filter(|line| return line.starts_with("start "))
                .count();
            let renders: usize = text
                .lines()
                .filter(|line| return line.starts_with("render "))
                .count();
            return starts >= 2 && renders >= 2;
        },
    );
    // `calls` is the whole call log after the failing command.
    let calls: String = fs::read_to_string(&call_log).expect("read call log");
    // The last render and start calls must see status 1 and a noted start time.
    let last_render: &str = calls
        .lines()
        .filter(|line| return line.starts_with("render "))
        .next_back()
        .expect("render call logged");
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
    // The next command itself must still see `$status` as 1.
    let status_mark: usize = fish.collected().len();
    fish.send_line("echo \"status=$status\"");
    fish.wait_for_bytes_after(
        "status output",
        status_mark,
        b"status=1",
        Duration::from_secs(5),
    );
    // `fish.finish()` also checks the shell exits cleanly.
    let _output: Vec<u8> = fish.finish();
    wait_until(
        "runtime folder empty after shell exit",
        Duration::from_secs(5),
        || return runtime_is_empty(scratch.runtime()),
    );
}

/// The prompt appearance time is noted once and every draw of the prompt uses it.
#[test]
fn prompt_appearance_time_reaches_every_render_and_start() {
    // `mut scratch` owns this test's disposable folders.
    let mut scratch: FishHookScratch = FishHookScratch::new("appeared-at");
    // `call_log` is the file the wrapper writes each `async-prompt` invocation to.
    let call_log: PathBuf = scratch.root().join("calls.log");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_CALL_LOG",
        call_log.to_str().expect("call log path is UTF-8"),
    );
    // The wrapper logs arguments and then runs the real built program.
    scratch.wrap_with_argument_log();
    // The configuration adds a late segment while the slow segment keeps the worker alive.
    scratch.write_configuration(LATE_CONFIGURATION);
    // The late stand-in sleeps briefly, then prints its result text and exits.
    scratch.write_stand_in("late-tool", "sleep 0.4\nprintf 'late-result\\n'");
    // `fish` is the live interactive shell with the hook sourced.
    let mut fish: InteractiveFish = start_fish_with_hook(&scratch);
    // The first prompt's slow stand-in logs its group.
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // `mark` is the output offset after the initial hook prompt appeared.
    let mark: usize = fish.collected().len();
    // The arriving result makes fish draw the same prompt again.
    fish.wait_for_bytes_after(
        "late result repainted without a key",
        mark,
        b"late-result",
        Duration::from_secs(5),
    );
    // Wait until the initial and repaint render calls and the start call are logged.
    wait_until(
        "initial and repaint render calls logged",
        Duration::from_secs(5),
        || {
            let text: String = fs::read_to_string(&call_log).unwrap_or_default();
            let renders: usize = text
                .lines()
                .filter(|line| return line.starts_with("render "))
                .count();
            let starts: usize = text
                .lines()
                .filter(|line| return line.starts_with("start "))
                .count();
            return renders >= 2 && starts >= 1;
        },
    );
    // `calls` is the logged argument text after the repaint.
    let calls: String = fs::read_to_string(&call_log).expect("read call log");
    // `renders` lists every render call in order.
    let renders: Vec<&str> = calls
        .lines()
        .filter(|line| return line.starts_with("render "))
        .collect();
    // `expected` is the prompt appearance time the first draw used.
    let expected: &str =
        appeared_at_in(renders[0]).expect("first render must carry --prompt-appeared-at");
    // Every draw of this prompt must use that same moment.
    for (index, line) in renders.iter().enumerate() {
        assert_eq!(
            appeared_at_in(line),
            Some(expected),
            "render call {index} must reuse the prompt appearance time: {line}"
        );
    }
    // `first_start` is the prompt's start call, which must use the same moment.
    let first_start: &str = calls
        .lines()
        .find(|line| return line.starts_with("start "))
        .expect("start call logged");
    assert_eq!(
        appeared_at_in(first_start),
        Some(expected),
        "start must use the same prompt appearance time"
    );
    assert!(
        expected.parse::<f64>().is_ok(),
        "the prompt appearance time must be epoch seconds: {expected}"
    );
    let _output: Vec<u8> = fish.finish();
    wait_for_group_ended(groups[0].1, "last worker group ended on shell exit");
    wait_until(
        "runtime folder empty after shell exit",
        Duration::from_secs(5),
        || return runtime_is_empty(scratch.runtime()),
    );
}

/// `$last_pid`,
/// the background job count and job control remain unchanged across prompts and reach `start`.
#[test]
fn background_jobs_status_and_job_control_survive() {
    // `scratch` owns this test's disposable folders.
    let mut scratch: FishHookScratch = FishHookScratch::new("job-state");
    // `call_log` is the file the wrapper writes each `async-prompt` invocation to.
    let call_log: PathBuf = scratch.root().join("calls.log");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_CALL_LOG",
        call_log.to_str().expect("call log path is UTF-8"),
    );
    // `pid_file` receives the background job's process number through `$last_pid`.
    let pid_file: PathBuf = scratch.root().join("bg.pid");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_PID_FILE",
        pid_file.to_str().expect("pid file path is UTF-8"),
    );
    // The wrapper logs arguments and then runs the real built program.
    scratch.wrap_with_argument_log();
    // `fish` is the live interactive shell with the hook sourced.
    let mut fish: InteractiveFish = start_fish_with_hook(&scratch);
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
    // Start one background sleep and record its `$last_pid` in the pid file.
    let bg_mark: usize = fish.collected().len();
    fish.send_line("sleep 30 & printf '%s\\n' $last_pid > \"$ASYNC_PROMPT_TEST_PID_FILE\"");
    wait_for_rendered_prompt(&mut fish, bg_mark, "prompt after background job");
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
    // An empty Enter passes another prompt that must not change `$last_pid`, job count or job control.
    let empty_mark: usize = fish.collected().len();
    fish.send_line("");
    wait_for_rendered_prompt(
        &mut fish,
        empty_mark,
        "prompt after empty enter with background job",
    );
    // `state_mark` is the output offset before asking the shell for its job state.
    let state_mark: usize = fish.collected().len();
    fish.send_line(
        "printf 'BANG=%s JOBS=%s CONTROL=%s\\n' $last_pid (jobs -p | count) (status is-interactive-job-control; and echo on; or echo off)",
    );
    // Wait for the printed `$last_pid` line and inspect the whole job state text.
    fish.wait_for_bytes_after(
        "job state output",
        state_mark,
        format!("BANG={background_pid}").as_bytes(),
        Duration::from_secs(5),
    );
    // `state_text` is the terminal text after the job state command started.
    let state_text: String = String::from_utf8_lossy(&fish.collected()[state_mark..]).into_owned();
    assert!(
        state_text.contains("JOBS=1"),
        "the background job count must remain one: {state_text}"
    );
    assert!(
        state_text.contains("CONTROL=on"),
        "job control must remain on: {state_text}"
    );
    // `fish.finish()` exits the shell; the background sleep is killed first so it does not outlive the test.
    let kill_mark: usize = fish.collected().len();
    fish.send_line(&format!("kill {background_pid}"));
    wait_for_rendered_prompt(
        &mut fish,
        kill_mark,
        "prompt after killing the background job",
    );
    let _output: Vec<u8> = fish.finish();
    // The background sleep must be gone after the kill.
    let process_path: PathBuf = PathBuf::from(format!("/proc/{background_pid}"));
    wait_until("background sleep ended", Duration::from_secs(5), || {
        return !process_path.exists();
    });
}

/// A missing `async-prompt` leaves a plain fish prompt where typing still works.
#[test]
fn a_plain_prompt_is_left_when_async_prompt_is_missing() {
    // `scratch` owns this test's disposable folders.
    let scratch: FishHookScratch = FishHookScratch::new("missing-program");
    // Removing the link makes `command -s async-prompt` find nothing.
    scratch.remove_async_prompt();
    // `fish` starts before the hook is sourced.
    let mut fish: InteractiveFish = scratch.start_fish(240);
    fish.wait_for_bytes(
        "initial fish prompt",
        INITIAL_PROMPT.as_bytes(),
        Duration::from_secs(5),
    );
    // `mark` is the output offset before sourcing the hook.
    let mark: usize = fish.collected().len();
    fish.send_line(&format!("source {}", quote_path(scratch.hook_file())));
    // The plain prompt fish draws itself shows the working folder's name.
    wait_for_rendered_prompt(&mut fish, mark, "plain prompt when program is missing");
    // The plain prompt ends with fish's own prompt character on the row after the folder.
    fish.wait_for_bytes_after(
        "plain prompt character",
        mark,
        "❯ ".as_bytes(),
        Duration::from_secs(5),
    );
    // `prompt_text` is the whole plain prompt text after the hook was sourced.
    let prompt_text: String = String::from_utf8_lossy(&fish.collected()[mark..]).into_owned();
    assert!(
        prompt_text.contains("❯ "),
        "the plain prompt must show fish's prompt character: {prompt_text}"
    );
    // Typing still works at the plain prompt.
    let typing_mark: usize = fish.collected().len();
    fish.send_line("echo TYPING-OK");
    fish.wait_for_bytes_after(
        "typed command output",
        typing_mark,
        b"TYPING-OK",
        Duration::from_secs(5),
    );
    wait_for_rendered_prompt(&mut fish, typing_mark, "plain prompt after typing");
    // No worker, results folder or pipe path was made.
    assert!(
        runtime_is_empty(scratch.runtime()),
        "no worker state may appear when the program is missing"
    );
    let _output: Vec<u8> = fish.finish();
}

/// A failing `start` leaves a plain fish prompt where typing still works.
#[test]
fn a_plain_prompt_is_left_when_start_fails() {
    // `scratch` owns this test's disposable folders.
    let scratch: FishHookScratch = FishHookScratch::new("start-fails");
    // The stand-in fails `start` and runs the real program for every other command.
    let real_binary: String = quote_path(Path::new(async_prompt_binary_path()));
    let body: String = format!("if [ \"$1\" = start ]; then exit 1; fi\nexec {real_binary} \"$@\"");
    scratch.replace_async_prompt_with_script(&body);
    // `fish` starts before the hook is sourced.
    let mut fish: InteractiveFish = scratch.start_fish(240);
    fish.wait_for_bytes(
        "initial fish prompt",
        INITIAL_PROMPT.as_bytes(),
        Duration::from_secs(5),
    );
    // `mark` is the output offset before sourcing the hook.
    let mark: usize = fish.collected().len();
    fish.send_line(&format!("source {}", quote_path(scratch.hook_file())));
    // The plain prompt fish draws itself shows the working folder's name.
    wait_for_rendered_prompt(&mut fish, mark, "plain prompt when start fails");
    // Typing still works at the plain prompt.
    let typing_mark: usize = fish.collected().len();
    fish.send_line("echo TYPING-OK");
    fish.wait_for_bytes_after(
        "typed command output",
        typing_mark,
        b"TYPING-OK",
        Duration::from_secs(5),
    );
    wait_for_rendered_prompt(&mut fish, typing_mark, "plain prompt after typing");
    // No results folder or liveness path was left behind by a failed start.
    assert!(
        results_folders(scratch.runtime()).is_empty(),
        "a failed start must leave no results folder"
    );
    assert!(
        hook_pipe_paths(scratch.runtime()).is_empty(),
        "a failed start must leave no liveness path"
    );
    let _output: Vec<u8> = fish.finish();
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
        let scratch: FishHookScratch =
            FishHookScratch::new(&format!("both-hooks-{}-{}", order[0], order[1]));
        // `before_hook` is the real before-enter hook file with the test rules installed.
        let before_hook: PathBuf = scratch.enable_before_enter(&before_binary, BEFORE_ENTER_RULES);
        // `async_hook` is this package's generated fish hook.
        let async_hook: PathBuf = scratch.hook_file().to_path_buf();
        // `fish` starts before either hook is sourced.
        let mut fish: InteractiveFish = scratch.start_fish(240);
        fish.wait_for_bytes(
            "initial fish prompt",
            INITIAL_PROMPT.as_bytes(),
            Duration::from_secs(5),
        );
        // `first_path` and `second_path` name the two hook files in this order.
        let (first_path, second_path): (&Path, &Path) = match order[0] {
            "before" => (before_hook.as_path(), async_hook.as_path()),
            _ => (async_hook.as_path(), before_hook.as_path()),
        };
        // `mark` is the output offset before sourcing the two hooks.
        let mark: usize = fish.collected().len();
        fish.send_line(&format!(
            "source {}; source {}",
            quote_path(first_path),
            quote_path(second_path)
        ));
        // Once both are loaded, the next prompt is the async-prompt hook's rendered prompt.
        wait_for_rendered_prompt(&mut fish, mark, "prompt after loading both hooks");
        // `groups` accumulates each prompt's slow stand-in group.
        let mut groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
        // `first_group` is the worker group of the first hooked prompt.
        let first_group: i32 = groups[0].1;
        assert!(
            group_is_alive(first_group),
            "order {order:?}: first worker group is not alive"
        );
        // A line before-enter rewrites runs the rewritten command and ends the worker.
        let rewrite_mark: usize = fish.collected().len();
        fish.send_line("typed");
        // Wait until the rewritten command creates its file.
        let rewritten_path: PathBuf = scratch.work().join("rewritten");
        wait_until("before-enter rewrite ran", Duration::from_secs(5), || {
            return rewritten_path.exists();
        });
        wait_for_rendered_prompt(&mut fish, rewrite_mark, "prompt after rewrite");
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
        let hold_mark: usize = fish.collected().len();
        fish.send_line("touch held");
        fish.wait_for_bytes_after(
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
        fish.send("\r");
        let changed_path: PathBuf = scratch.work().join("changed");
        wait_until(
            "before-enter confirmed line ran",
            Duration::from_secs(5),
            || return changed_path.exists(),
        );
        wait_for_rendered_prompt(&mut fish, hold_mark, "prompt after held line");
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
        // A held line dropped with Ctrl+C keeps the prompt's worker alive, as before-enter's evidence says.
        let cancel_mark: usize = fish.collected().len();
        fish.send_line("touch held");
        let after_question: usize = fish.wait_for_bytes_after(
            "before-enter question before Ctrl+C",
            cancel_mark,
            b"as you typed it",
            Duration::from_secs(5),
        );
        fish.send("\x03");
        wait_for_rendered_prompt(
            &mut fish,
            after_question,
            "prompt after Ctrl+C at the question",
        );
        fish.collect_for(Duration::from_millis(100));
        assert!(
            group_is_alive(third_group),
            "order {order:?}: Ctrl+C at before-enter's question must leave the worker painting"
        );
        // Exiting ends the last worker and leaves the runtime folder empty.
        let _output: Vec<u8> = fish.finish();
        wait_for_group_ended(third_group, "last worker group ended on shell exit");
        wait_until(
            "runtime folder empty after shell exit",
            Duration::from_secs(5),
            || return runtime_is_empty(scratch.runtime()),
        );
    }
}

/// fish goes on after its worker was killed,
/// as Linux does to a process when memory runs out,
/// and removes what that worker left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('fish goes on after its worker was killed', () => { /* ... */ });
/// ```
#[test]
fn fish_goes_on_after_its_worker_was_killed() {
    // `scratch` owns this test's disposable folders.
    let scratch: FishHookScratch = FishHookScratch::new("killed-worker");
    // `fish` is the live interactive shell with the hook sourced.
    let mut fish: InteractiveFish = start_fish_with_hook(&scratch);
    let groups = scratch.wait_for_worker_log(1, Duration::from_secs(5));
    // The worker leads its process group, so the group's number is the worker's own.
    let worker: i32 = groups[0].1;
    let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
    let left_folder: PathBuf = folders.pop().expect("the prompt's results folder");
    // What:
    // `Pid::from_raw(worker)` makes a process number of the plain one, and `Signal::KILL` ends it without any cleanup.
    // Why:
    // Its named pipe stays with no reader, and opening such a pipe for writing waits for one.
    let worker_process: rustix::process::Pid =
        rustix::process::Pid::from_raw(worker).expect("a worker's process number is not zero");
    rustix::process::kill_process(worker_process, rustix::process::Signal::KILL)
        .expect("kill the worker");
    wait_until("the killed worker is gone", Duration::from_secs(5), || {
        return !Path::new(&format!("/proc/{worker}/exe")).exists();
    });
    // A command and an empty Enter each end the prompt, and each must bring the next one.
    for (count, line) in [(2, "echo still-here"), (3, "")] {
        let mark: usize = fish.collected().len();
        fish.send_line(line);
        wait_for_rendered_prompt(&mut fish, mark, "prompt after the killed worker");
        let _next = scratch.wait_for_worker_log(count, Duration::from_secs(5));
    }
    wait_for_folder_ended(&left_folder, "the killed worker's results folder removed");
    // The killed worker's own child outlived it, and nothing else ends it.
    rustix::process::kill_process_group(worker_process, rustix::process::Signal::KILL)
        .expect("end the killed worker's child");
    let _output: Vec<u8> = fish.finish();
    wait_until(
        "runtime folder empty after shell exit",
        Duration::from_secs(5),
        || return runtime_is_empty(scratch.runtime()),
    );
}

/// fish also goes on when another process has the killed worker's number by now,
/// and when the worker was killed between removing its pipe and its results folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('fish trusts neither a reused number nor a missing pipe', () => { /* ... */ });
/// ```
#[test]
fn fish_trusts_neither_a_reused_number_nor_a_missing_pipe() {
    // Each pair names a case and says whether the worker had removed its pipe before it was killed.
    for (name, pipe_is_gone) in [("reused-number", false), ("missing-pipe", true)] {
        let scratch: FishHookScratch = FishHookScratch::new(name);
        let mut fish: InteractiveFish = start_fish_with_hook(&scratch);
        // The first prompt's slow segment writes its line before a command may end it, so the later counts hold.
        let _first = scratch.wait_for_worker_log(1, Duration::from_secs(5));
        // What:
        // The key Ctrl+T gives the hook fish's own process number for the worker's.
        // Why:
        // fish is certain to run and is not the worker, as a process that got the old number would be.
        // A key changes it without a command, which would end this prompt first.
        let mark: usize = fish.collected().len();
        fish.send_line("bind ctrl-t 'set -g __async_prompt_worker_pid $fish_pid'");
        wait_for_rendered_prompt(&mut fish, mark, "prompt after binding the key");
        let groups = scratch.wait_for_worker_log(2, Duration::from_secs(5));
        let worker: i32 = groups[1].1;
        wait_until("one results folder", Duration::from_secs(5), || {
            return results_folders(scratch.runtime()).len() == 1;
        });
        let mut folders: Vec<PathBuf> = results_folders(scratch.runtime());
        let left_folder: PathBuf = folders.pop().expect("the prompt's results folder");
        let worker_process: rustix::process::Pid =
            rustix::process::Pid::from_raw(worker).expect("a worker's process number is not zero");
        // The whole group is killed, so the slow child does not outlive the test.
        rustix::process::kill_process_group(worker_process, rustix::process::Signal::KILL)
            .expect("kill the worker and its child");
        wait_for_group_ended(worker, "the killed worker's group is gone");
        if pipe_is_gone {
            for pipe in hook_pipe_paths(scratch.runtime()) {
                fs::remove_file(&pipe).expect("remove the killed worker's pipe");
            }
        } else {
            fish.send("\u{14}");
        }
        let mark_after_kill: usize = fish.collected().len();
        fish.send_line("");
        wait_for_rendered_prompt(&mut fish, mark_after_kill, "prompt after the killed worker");
        let _next = scratch.wait_for_worker_log(3, Duration::from_secs(5));
        wait_for_folder_ended(&left_folder, "the killed worker's results folder removed");
        let _output: Vec<u8> = fish.finish();
        wait_until(
            "runtime folder empty after shell exit",
            Duration::from_secs(5),
            || return runtime_is_empty(scratch.runtime()),
        );
    }
}

/// The line `async-prompt init --every-shell` writes into `config.fish` loads in real fish.
/// Why:
/// A start file line only proves itself when the shell that reads the file runs the hook.
#[test]
fn the_line_init_every_shell_writes_loads_in_real_fish() {
    let scratch: FishHookScratch = FishHookScratch::new("init-every-shell-line");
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
    let config_file: PathBuf = scratch
        .root()
        .join("config-home")
        .join("fish")
        .join("config.fish");
    let written: String =
        fs::read_to_string(&config_file).expect("read the config.fish init wrote");
    assert!(written.contains("async-prompt init fish"), "{written}");
    let mut fish: InteractiveFish = scratch.start_fish(240);
    fish.wait_for_bytes(
        "hook prompt from the start file",
        WORK_FOLDER_NAME.as_bytes(),
        Duration::from_secs(5),
    );
    let _output: Vec<u8> = fish.finish();
    wait_until(
        "runtime folder empty after shell exit",
        Duration::from_secs(5),
        || return runtime_is_empty(scratch.runtime()),
    );
}
