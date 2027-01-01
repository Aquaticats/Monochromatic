#![cfg(unix)]

//! What:
//! Checks `async-prompt start` and the worker it leaves behind on Linux:
//! results arriving while slower segments still run,
//! a failing Git status giving no result,
//! the account reaching the results folder only masked,
//! the worker group ending when the shell closes its pipe or exits with Git's children included,
//! and the worker ending by itself when every segment has a result.
//! Why:
//! These are the worker's promises in the accepted design,
//! and only real processes,
//! a real bash session and real Git children show them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/running_a_prompt_worker.test.ts
//! ```

use monochromatic_empty_home as _;

mod account_mask_fixtures;
mod worker_fixtures;

/// Import the hang limit every test of this repository waits under.
/// What:
/// `monochromatic_waiting_in_tests` is this repository's own library for tests that wait.
/// `A_HANG` is how long a test waits for something that has to come before it says that it never came.
/// Why:
/// The waits here are for real shells and processes,
/// and on a busy computer PowerShell alone took longer than the ten seconds these tests once gave it.
/// A test that passes never waits longer than it has to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { A_HANG } from '../../../waiting-in-tests/core-rust/src/lib.ts';
/// ```
use monochromatic_waiting_in_tests::A_HANG;

/// Import the shared shipped-account mask expectation.
/// What:
/// `expected_mask` builds the mask from an input's characters and ends.
/// Why:
/// The worker test asserts the exact masked text the shipped default produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { expectedMask } from './account_mask_fixtures/mod.ts';
/// ```
use crate::account_mask_fixtures::expected_mask;

/// Import how long a shown commit id is.
/// What:
/// `SHORT_OBJECT_ID_LENGTH` is the number of characters the prompt shows of a commit id.
/// Why:
/// The detached head of a reftable repository must show as many as any other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHORT_OBJECT_ID_LENGTH } from '../src/reading_what_is_known_at_once/reading_the_branch_from_head.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::reading_the_branch_from_head::SHORT_OBJECT_ID_LENGTH;

/// Import the sorted results map.
/// What:
/// `BTreeMap` owns its keys and keeps them sorted;
/// its siblings `HashMap` has no order and `Vec<(K, V)>` allows repeated keys.
/// Why:
/// `read_results` returns each segment's result mapped by segment name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const results = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the file functions.
/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Tests keep marker paths and hand borrowed folders and files to helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the results reader.
/// What:
/// `read_results` reads every result present in a prompt's results folder into a map by segment name.
/// Why:
/// Tests inspect which segments have written results and what text each holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readResults } from '../src/keeping_results_for_a_prompt/reading_writing_and_removing_results.ts';
/// ```
use async_prompt::keeping_results_for_a_prompt::reading_writing_and_removing_results::read_results;

/// Import the state reader and writer.
/// What:
/// `read_kept_state` reads one folder's last shown values and row counts,
/// and `write_kept_state` replaces the state file whole by rename.
/// Why:
/// A natural-end test checks the last value stored in the state file after the worker removed its results folder,
/// and the empty-fresh-result test seeds an old value before the worker runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKeptState, writeKeptState } from '../src/keeping_what_a_folder_needed/reading_and_writing_a_folders_state.ts';
/// ```
use async_prompt::keeping_what_a_folder_needed::reading_and_writing_a_folders_state::{
    read_kept_state,
    write_kept_state,
};

/// Import the data one folder keeps between prompts.
/// What:
/// `KeptForFolder` holds the row counts by width and the last shown text of each slow segment.
/// Why:
/// The empty-fresh-result test builds a state file holding old values for segments whose fresh results will be empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeptForFolder } from '../src/keeping_what_a_folder_needed/kept_for_a_folder.ts';
/// ```
use async_prompt::keeping_what_a_folder_needed::kept_for_a_folder::KeptForFolder;

/// Import the fixture types and process helpers.
/// What:
/// `WorkerScratch` makes disposable folders and a real bash session;
/// `wait_for`,
/// `wait_for_marker`,
/// `processes_in_group` and `group_has_process_named` observe processes.
/// Why:
/// Every test uses disposable folders,
/// stand-in commands and bounded waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkerScratch, waitFor, waitForMarker, processesInGroup, groupHasProcessNamed } from './worker_fixtures/mod.ts';
/// ```
use crate::worker_fixtures::{
    WorkerScratch,
    group_has_process_named,
    processes_in_group,
    wait_for,
    wait_for_marker,
};

/// What:
/// Parses a marker line holding a process number and its process group.
/// `(i32, i32)` is a pair of Linux process and group numbers;
/// its siblings `(u32, u32)` and a named struct would need conversions or extra fields.
/// Why:
/// Stand-in commands write their own process number and group so the test can check the whole group ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseProcessAndGroup(markerText: string): [number, number]
/// ```
fn parse_process_and_group(marker_text: &str) -> (i32, i32) {
    // `.split_whitespace()` yields the marker's fields; `.next()` takes the first token.
    let mut fields = marker_text.split_whitespace();
    // `expect` takes the first token out or ends the test with a message.
    let pid: i32 = fields
        .next()
        .expect("marker holds a process number")
        .parse()
        .expect("process number is an integer");
    // `expect` takes the second token out or ends the test with a message.
    let group: i32 = fields
        .next()
        .expect("marker holds a process group")
        .parse()
        .expect("process group is an integer");
    // `(pid, group)` is the pair returned to the test.
    return (pid, group);
}

/// The marker path variable the slow stand-in reads.
const SLOW_MARKER_VARIABLE: &str = "ASYNC_PROMPT_TEST_SLOW_MARKER";

/// The marker path variable the Git hook reads.
const HOOK_MARKER_VARIABLE: &str = "ASYNC_PROMPT_TEST_HOOK_MARKER";

/// The marker path variable the fast stand-in reads.
const FAST_MARKER_VARIABLE: &str = "ASYNC_PROMPT_TEST_FAST_MARKER";

/// What:
/// The slow stand-in command body:
/// writes its process number and group to the marker and sleeps so the worker keeps it.
/// Why:
/// A segment that is still running proves results arrive while others are pending
/// and its process can be checked for ending with the group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_STAND_IN = `
/// printf '%s %s\\n' "$$" "$(cut -d' ' -f5 "/proc/$$/stat")" > "$ASYNC_PROMPT_TEST_SLOW_MARKER"
/// exec sleep 30
/// `;
/// ```
const SLOW_STAND_IN: &str = "printf '%s %s\\n' \"$$\" \"$(cut -d' ' -f5 \"/proc/$$/stat\")\" > \"$ASYNC_PROMPT_TEST_SLOW_MARKER\"\nexec sleep 30";

/// What:
/// Configuration for a fast rewritten segment and a slow still-running segment.
/// Why:
/// One test checks the fast result arrives rewritten while the slow command is still alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAST_AND_SLOW_CONFIGURATION = JSON.stringify({
///   lines: [{ start: ['fast', 'slow'], end: [] }],
///   segments: {
///     fast: {
///       'when-folder-has': ['fast-marker'],
///       run: ['fast-tool'],
///       rewrite: { replace: 'fast (\\d+)', with: 'F${match[1]}' },
///     },
///     slow: { 'when-folder-has': ['slow-marker'], run: ['slow-tool'] },
///   },
/// });
/// ```
const FAST_AND_SLOW_CONFIGURATION: &str = r#"{
  "lines": [{"start": ["fast", "slow"], "end": []}],
  "segments": {
    "fast": {
      "when-folder-has": ["fast-marker"],
      "run": ["fast-tool"],
      "rewrite": {"replace": "fast (\\d+)", "with": "F${match[1]}"}
    },
    "slow": {
      "when-folder-has": ["slow-marker"],
      "run": ["slow-tool"]
    }
  }
}"#;

/// What:
/// Configuration for the slow stand-in tested while Git status fails or the shell exits.
/// Why:
/// A running slow command keeps the worker alive while a failing Git status writes no result
/// and later proves the group ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_ONLY_CONFIGURATION = JSON.stringify({
///   lines: [{ start: ['slow'], end: [] }],
///   segments: { slow: { 'when-folder-has': ['slow-marker'], run: ['slow-tool'] } },
/// });
/// ```
const SLOW_ONLY_CONFIGURATION: &str = r#"{
  "lines": [{"start": ["slow"], "end": []}],
  "segments": {
    "slow": {
      "when-folder-has": ["slow-marker"],
      "run": ["slow-tool"]
    }
  }
}"#;

/// What:
/// Configuration whose line names the slow stand-in and the built-in `git-status` segment.
/// Why:
/// The failing Git status test needs a line naming `git-status`,
/// since a segment no line names starts no process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_AND_GIT_STATUS_CONFIGURATION = JSON.stringify({
///   lines: [{ start: ['slow', 'git-status'], end: [] }],
///   segments: { slow: { 'when-folder-has': ['slow-marker'], run: ['slow-tool'] } },
/// });
/// ```
const SLOW_AND_GIT_STATUS_CONFIGURATION: &str = r#"{
  "lines": [{"start": ["slow", "git-status"], "end": []}],
  "segments": {
    "slow": {
      "when-folder-has": ["slow-marker"],
      "run": ["slow-tool"]
    }
  }
}"#;

/// What:
/// Configuration for one fast stand-in whose result lets the worker end by itself.
/// Why:
/// With every segment finished and the pipe still open,
/// the worker must exit and remove its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAST_ONLY_CONFIGURATION = JSON.stringify({
///   lines: [{ start: ['fast'], end: [] }],
///   segments: { fast: { 'when-folder-has': ['fast-marker'], run: ['fast-tool'] } },
/// });
/// ```
const FAST_ONLY_CONFIGURATION: &str = r#"{
  "lines": [{"start": ["fast"], "end": []}],
  "segments": {
    "fast": {
      "when-folder-has": ["fast-marker"],
      "run": ["fast-tool"]
    }
  }
}"#;

/// The environment variable that switches the fast segment on without touching the repository.
const FAST_SWITCH_VARIABLE: &str = "ASYNC_PROMPT_TEST_FAST";

/// The environment variable that switches the silent segment on without touching the repository.
const SILENT_SWITCH_VARIABLE: &str = "ASYNC_PROMPT_TEST_SILENT";

/// What:
/// Configuration whose lines name `git-status`,
/// `package`,
/// a fast segment and a silent segment.
/// Why:
/// Each of those can finish with nothing to show while keeping the worker alive only long enough to end by itself,
/// and the environment switches leave the fixture repository clean for `git-status`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EMPTY_FRESH_RESULT_CONFIGURATION = JSON.stringify({
///   lines: [{ start: ['git-status', 'fast', 'silent', 'package'], end: [] }],
///   segments: {
///     fast: { 'when-env': ['ASYNC_PROMPT_TEST_FAST'], run: ['fast-tool'] },
///     silent: { 'when-env': ['ASYNC_PROMPT_TEST_SILENT'], run: ['silent-tool'] },
///   },
/// });
/// ```
const EMPTY_FRESH_RESULT_CONFIGURATION: &str = r#"{
  "lines": [{"start": ["git-status", "fast", "silent", "package"], "end": []}],
  "segments": {
    "fast": {
      "when-env": ["ASYNC_PROMPT_TEST_FAST"],
      "run": ["fast-tool"]
    },
    "silent": {
      "when-env": ["ASYNC_PROMPT_TEST_SILENT"],
      "run": ["silent-tool"]
    }
  }
}"#;

/// A fast result arrives while a slower segment is still running.
#[test]
fn results_arrive_while_a_slower_segment_is_still_running() {
    // `WorkerScratch::new` makes the disposable folders and environment.
    let mut scratch = WorkerScratch::new("results-arrive");
    // `scratch.dir` makes the working folder the prompt shows.
    let folder: PathBuf = scratch.dir("project");
    // `write_file` puts the two switch marker files in the working folder.
    scratch.write_file(&folder.join("fast-marker"), "");
    scratch.write_file(&folder.join("slow-marker"), "");
    // `scratch.path().join` names the slow marker inside the fixture.
    let slow_marker: PathBuf = scratch.path().join("slow-started");
    // `to_str().expect(...)` lends the path as text for an environment value.
    let slow_marker_text: &str = slow_marker.to_str().expect("slow marker path is UTF-8");
    scratch.set_variable(SLOW_MARKER_VARIABLE, slow_marker_text);
    // `write_stand_in` writes the two shell stand-in commands first on `PATH`.
    scratch.write_stand_in("fast-tool", "printf 'fast 1\\n'");
    scratch.write_stand_in("slow-tool", SLOW_STAND_IN);
    // `write_configuration` writes the fixture's `.jsonc` settings.
    scratch.write_configuration(FAST_AND_SLOW_CONFIGURATION);
    // `start_in_bash` starts real bash, which starts the worker while holding the pipe.
    let mut shell = scratch.start_in_bash(&folder, "hold", Some(&slow_marker));
    // `.to_path_buf()` copies the printed results folder path into an owned path.
    let results_folder: PathBuf = shell.results_folder().to_path_buf();
    // `wait_for` waits for the fast segment's rewritten result to appear.
    wait_for("fast result in the results folder", A_HANG, || {
        let results: BTreeMap<String, String> = read_results(&results_folder);
        return results.get("fast").map(String::as_str) == Some("F1");
    });
    // `read_results` reads the results present while the slow segment still runs.
    let results: BTreeMap<String, String> = read_results(&results_folder);
    assert_eq!(
        results.get("fast").map(String::as_str),
        Some("F1"),
        "the fast segment's rewrite applies to its result"
    );
    assert!(
        !results.contains_key("slow"),
        "the slow segment has no result while its command still runs"
    );
    // `wait_for_marker` reads the slow stand-in's process number and group.
    let marker_text: String = wait_for_marker(&slow_marker);
    let (slow_pid, group): (i32, i32) = parse_process_and_group(&marker_text);
    // `Path::exists` checks the slow process is alive while the fast result is already written.
    assert!(
        Path::new(&format!("/proc/{slow_pid}")).exists(),
        "the slow process is still running when the fast result is present"
    );
    assert!(
        !processes_in_group(group).is_empty(),
        "the worker's group still holds the slow process"
    );
    // `close_input` closes the test's end of bash's input pipe, so bash closes the liveness pipe.
    shell.close_input();
    // `wait_for` waits for the worker's whole group to disappear.
    wait_for("worker group ended after pipe close", A_HANG, || {
        return processes_in_group(group).is_empty();
    });
    // `wait` reaps bash and returns its status.
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}

/// A clean repository with one untracked file gives a Git status result.
#[test]
fn a_git_status_result_arrives_from_a_repository() {
    // `WorkerScratch::new` makes disposable folders and environment.
    let mut scratch = WorkerScratch::new("git-status-result");
    // `scratch.repository` makes a throwaway repository with one commit using plain `git`.
    let repository: PathBuf = scratch.repository("repo");
    // `write_file` adds one untracked file so the status has Starship's untracked mark to report.
    scratch.write_file(&repository.join("untracked.txt"), "new\n");
    // `scratch.path().join` names the slow segment's start marker.
    let slow_marker: PathBuf = scratch.path().join("slow-started");
    // `scratch.set_variable` gives the slow stand-in its marker path and switches the slow segment on by environment.
    scratch.set_variable(
        SLOW_MARKER_VARIABLE,
        slow_marker.to_str().expect("slow marker path is UTF-8"),
    );
    scratch.set_variable("ASYNC_PROMPT_TEST_SLOW", "1");
    // `write_stand_in` writes the slow stand-in command.
    scratch.write_stand_in("slow-tool", SLOW_STAND_IN);
    // `write_configuration` configures the slow segment by environment switch and names both slow and git-status in its line.
    scratch.write_configuration(
        r#"{
  "lines": [{"start": ["slow", "git-status"], "end": []}],
  "segments": {
    "slow": {
      "when-env": ["ASYNC_PROMPT_TEST_SLOW"],
      "run": ["slow-tool"]
    }
  }
}"#,
    );
    // `start_in_bash` starts bash holding the liveness pipe until the test closes its input.
    let mut shell = scratch.start_in_bash(&repository, "hold", Some(&slow_marker));
    // `shell.results_folder().to_path_buf()` copies the results folder path.
    let results_folder: PathBuf = shell.results_folder().to_path_buf();
    // `wait_for_marker` reads the slow process's group for cleanup.
    let marker_text: String = wait_for_marker(&slow_marker);
    let (_slow_pid, group): (i32, i32) = parse_process_and_group(&marker_text);
    // `wait_for` waits for the git-status segment's result to reach the folder.
    wait_for("git-status result in the results folder", A_HANG, || {
        let results: BTreeMap<String, String> = read_results(&results_folder);
        return results.contains_key("git-status");
    });
    // `read_results` reads the git-status result text.
    let results: BTreeMap<String, String> = read_results(&results_folder);
    let status_text: &str = results
        .get("git-status")
        .expect("the git-status result is present")
        .as_str();
    assert_eq!(status_text, "?");
    // `close_input` and `wait` clean up the fixture and worker group.
    shell.close_input();
    wait_for("worker group ended after pipe close", A_HANG, || {
        return processes_in_group(group).is_empty();
    });
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}

/// What:
/// Runs one worker in `repository` whose line names `line_segments`,
/// waits until `awaited` has a result,
/// and gives every result the folder then holds.
/// Why:
/// The branch tests differ only in the repository and in what the line names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resultsOfAWorker(scratch: WorkerScratch, repository: string, lineSegments: string, awaited: string): Promise<Map<string, string>>
/// ```
fn results_of_a_worker(
    scratch: &mut WorkerScratch,
    repository: &Path,
    line_segments: &str,
    awaited: &str,
) -> BTreeMap<String, String> {
    let slow_marker: PathBuf = scratch.path().join("slow-started");
    scratch.set_variable(
        SLOW_MARKER_VARIABLE,
        slow_marker.to_str().expect("slow marker path is UTF-8"),
    );
    scratch.set_variable("ASYNC_PROMPT_TEST_SLOW", "1");
    // The slow segment keeps the worker and its results folder there until the test has read it.
    scratch.write_stand_in("slow-tool", SLOW_STAND_IN);
    scratch.write_configuration(&format!(
        r#"{{
  "lines": [{{"start": ["slow", {line_segments}], "end": []}}],
  "segments": {{
    "slow": {{"when-env": ["ASYNC_PROMPT_TEST_SLOW"], "run": ["slow-tool"]}}
  }}
}}"#
    ));
    let mut shell = scratch.start_in_bash(repository, "hold", Some(&slow_marker));
    let results_folder: PathBuf = shell.results_folder().to_path_buf();
    let (_slow_pid, group): (i32, i32) = parse_process_and_group(&wait_for_marker(&slow_marker));
    wait_for("the awaited result in the results folder", A_HANG, || {
        return read_results(&results_folder).contains_key(awaited);
    });
    let results: BTreeMap<String, String> = read_results(&results_folder);
    shell.close_input();
    wait_for("worker group ended after pipe close", A_HANG, || {
        return processes_in_group(group).is_empty();
    });
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
    return results;
}

/// A repository that keeps its references in reftable gets its branch from `git status`,
/// also when no line names the status marks,
/// and a detached head there gets its short commit id.
#[test]
fn a_reftable_repository_gets_its_branch_from_git_status() {
    let mut scratch = WorkerScratch::new("reftable-branch");
    let repository: PathBuf = scratch.repository("repo");
    scratch.git(&repository, &["refs", "migrate", "--ref-format=reftable"]);
    scratch.write_file(&repository.join("untracked.txt"), "new\n");
    let both = results_of_a_worker(
        &mut scratch,
        &repository,
        r#""git-branch", "git-status""#,
        "git-status",
    );
    assert_eq!(both.get("git-branch").map(String::as_str), Some("main"));
    assert_eq!(both.get("git-status").map(String::as_str), Some("?"));
    let branch_alone =
        results_of_a_worker(&mut scratch, &repository, r#""git-branch""#, "git-branch");
    assert_eq!(
        branch_alone.get("git-branch").map(String::as_str),
        Some("main")
    );
    assert!(!branch_alone.contains_key("git-status"));
    scratch.git(&repository, &["switch", "--quiet", "--detach"]);
    let detached = results_of_a_worker(&mut scratch, &repository, r#""git-branch""#, "git-branch");
    let short_id: &str = detached
        .get("git-branch")
        .expect("a detached head has its short commit id")
        .as_str();
    assert_eq!(short_id.len(), SHORT_OBJECT_ID_LENGTH);
    assert!(short_id.bytes().all(|byte| return byte.is_ascii_hexdigit()));
}

/// An ordinary repository gets no branch result,
/// because `HEAD` already gave the prompt the same branch.
#[test]
fn an_ordinary_repository_gets_no_second_branch_result() {
    let mut scratch = WorkerScratch::new("ordinary-branch");
    let repository: PathBuf = scratch.repository("repo");
    scratch.write_file(&repository.join("untracked.txt"), "new\n");
    let results = results_of_a_worker(
        &mut scratch,
        &repository,
        r#""git-branch", "git-status""#,
        "git-status",
    );
    assert!(!results.contains_key("git-branch"), "{results:?}");
}

/// A failing Git status gives no result in the results folder.
#[test]
fn a_failing_git_status_gives_no_result() {
    // `WorkerScratch::new` makes disposable folders and environment.
    let mut scratch = WorkerScratch::new("failing-git-status");
    // `scratch.dir` makes a plain folder that is in no repository.
    let folder: PathBuf = scratch.dir("plain");
    // `write_file` writes the slow segment's switch marker.
    scratch.write_file(&folder.join("slow-marker"), "");
    // `scratch.path().join` names the slow marker file.
    let slow_marker: PathBuf = scratch.path().join("slow-started");
    // `scratch.set_variable` tells the slow stand-in where to write its process and group.
    scratch.set_variable(
        SLOW_MARKER_VARIABLE,
        slow_marker.to_str().expect("slow marker path is UTF-8"),
    );
    // `write_stand_in` makes the slow stand-in command.
    scratch.write_stand_in("slow-tool", SLOW_STAND_IN);
    // `write_configuration` configures the slow segment and names git-status so the failing status is attempted.
    scratch.write_configuration(SLOW_AND_GIT_STATUS_CONFIGURATION);
    // `start_in_bash` starts bash holding the liveness pipe until the test closes its input.
    let mut shell = scratch.start_in_bash(&folder, "hold", Some(&slow_marker));
    // `shell.results_folder().to_path_buf()` copies the results folder path start printed.
    let results_folder: PathBuf = shell.results_folder().to_path_buf();
    // `wait_for_marker` reads the slow process's number and group.
    let marker_text: String = wait_for_marker(&slow_marker);
    let (_slow_pid, group): (i32, i32) = parse_process_and_group(&marker_text);
    // `wait_for` waits until the Git child has left the worker's group, so its exit status is known.
    wait_for("git child left the worker group", A_HANG, || {
        return !group_has_process_named(group, "git");
    });
    // `read_results` reads the results present after Git exited with a failure.
    let results: BTreeMap<String, String> = read_results(&results_folder);
    assert!(
        !results.contains_key("git-status"),
        "a failing git status gives no result: {results:?}"
    );
    // `close_input` and `wait` end the fixture cleanly.
    shell.close_input();
    wait_for("worker group ended after pipe close", A_HANG, || {
        return processes_in_group(group).is_empty();
    });
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}

/// The Google Cloud account reaches the results folder only in its masked form.
#[test]
fn the_account_reaches_the_results_folder_only_masked() {
    // `WorkerScratch::new` makes disposable folders and environment.
    let mut scratch = WorkerScratch::new("account-masked");
    // `scratch.dir` makes the working folder.
    let folder: PathBuf = scratch.dir("project");
    // `write_file` writes the slow segment's switch marker.
    scratch.write_file(&folder.join("slow-marker"), "");
    // `scratch.path().join` names the slow marker.
    let slow_marker: PathBuf = scratch.path().join("slow-started");
    // `scratch.set_variable` points the slow stand-in at that marker.
    scratch.set_variable(
        SLOW_MARKER_VARIABLE,
        slow_marker.to_str().expect("slow marker path is UTF-8"),
    );
    // `write_stand_in` writes the slow stand-in command.
    scratch.write_stand_in("slow-tool", SLOW_STAND_IN);
    // `write_configuration` configures the slow segment; the shipped default keeps the account mask.
    scratch.write_configuration(SLOW_ONLY_CONFIGURATION);
    // `write_gcloud_configuration` writes the active configuration with an account and a region.
    let account: &str = "person🐈@example.com";
    let region: &str = "example-region";
    scratch.write_gcloud_configuration(account, region);
    // `start_in_bash` starts bash holding the liveness pipe.
    let mut shell = scratch.start_in_bash(&folder, "hold", Some(&slow_marker));
    // `shell.results_folder().to_path_buf()` copies the printed results folder path.
    let results_folder: PathBuf = shell.results_folder().to_path_buf();
    // `wait_for_marker` reads the slow process's group for cleanup.
    let marker_text: String = wait_for_marker(&slow_marker);
    let (_slow_pid, group): (i32, i32) = parse_process_and_group(&marker_text);
    // `wait_for` waits for the gcloud segment's result to reach the folder.
    wait_for("gcloud result in the results folder", A_HANG, || {
        let results: BTreeMap<String, String> = read_results(&results_folder);
        return results.contains_key("gcloud");
    });
    // `read_results` reads the gcloud result text.
    let results: BTreeMap<String, String> = read_results(&results_folder);
    let gcloud_text: &str = results
        .get("gcloud")
        .expect("the gcloud result is present")
        .as_str();
    // What:
    // The expected mask keeps the account's first and last characters
    // and writes the hidden UTF-16 code unit count as `(xN)`,
    // matching the shipped default rewrite used by the configuration tests.
    // Why:
    // The test asserts the exact masked text and not only the absence of the raw address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const masked = expectedMask(account);
    // ```
    let masked_account: String = expected_mask(account);
    let expected: String = format!("{masked_account} {region}");
    assert_eq!(gcloud_text, expected);
    assert!(
        !gcloud_text.contains(account),
        "the raw account never reaches the results folder"
    );
    // `close_input` and `wait` clean up the fixture and the worker group.
    shell.close_input();
    wait_for("worker group ended after pipe close", A_HANG, || {
        return processes_in_group(group).is_empty();
    });
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}

/// A broken account mask still reaches the folder as stars of the account's length.
#[test]
fn a_broken_account_mask_reaches_the_folder_as_stars() {
    // `WorkerScratch::new` makes disposable folders and environment.
    let mut scratch = WorkerScratch::new("account-stars");
    // `scratch.dir` makes the working folder.
    let folder: PathBuf = scratch.dir("project");
    // `write_file` writes the slow segment's switch marker.
    scratch.write_file(&folder.join("slow-marker"), "");
    // `scratch.path().join` names the slow marker.
    let slow_marker: PathBuf = scratch.path().join("slow-started");
    // `scratch.set_variable` points the slow stand-in at that marker.
    scratch.set_variable(
        SLOW_MARKER_VARIABLE,
        slow_marker.to_str().expect("slow marker path is UTF-8"),
    );
    // `write_stand_in` writes the slow stand-in command.
    scratch.write_stand_in("slow-tool", SLOW_STAND_IN);
    // `write_configuration` sets a broken account rewrite while keeping the slow segment.
    scratch.write_configuration(
        r#"{
  "lines": [{"start": ["slow"], "end": []}],
  "segments": {
    "slow": {
      "when-folder-has": ["slow-marker"],
      "run": ["slow-tool"]
    },
    "gcloud": {
      "rewrite": {"value": "account", "replace": "(", "with": "*"}
    }
  }
}"#,
    );
    // `write_gcloud_configuration` writes the account and region files.
    let account: &str = "person@example.com";
    let region: &str = "example-region";
    scratch.write_gcloud_configuration(account, region);
    // `start_in_bash` starts bash holding the liveness pipe.
    let mut shell = scratch.start_in_bash(&folder, "hold", Some(&slow_marker));
    // `shell.results_folder().to_path_buf()` copies the results folder path.
    let results_folder: PathBuf = shell.results_folder().to_path_buf();
    // `wait_for_marker` reads the slow process's group for cleanup.
    let marker_text: String = wait_for_marker(&slow_marker);
    let (_slow_pid, group): (i32, i32) = parse_process_and_group(&marker_text);
    // `wait_for` waits for the gcloud result to reach the folder.
    wait_for("gcloud result in the results folder", A_HANG, || {
        let results: BTreeMap<String, String> = read_results(&results_folder);
        return results.contains_key("gcloud");
    });
    // `read_results` reads the gcloud result text.
    let results: BTreeMap<String, String> = read_results(&results_folder);
    let gcloud_text: &str = results
        .get("gcloud")
        .expect("the gcloud result is present")
        .as_str();
    // `account.chars().count()` counts whole characters, the length the owner chose for the stars.
    let expected_account: String = "*".repeat(account.chars().count());
    let expected: String = format!("{expected_account} {region}");
    assert_eq!(gcloud_text, expected);
    assert!(
        !gcloud_text.contains(account),
        "a broken mask still hides the raw account"
    );
    // `close_input` and `wait` clean up the fixture and worker group.
    shell.close_input();
    wait_for("worker group ended after pipe close", A_HANG, || {
        return processes_in_group(group).is_empty();
    });
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}

/// Closing the shell's end of the liveness pipe ends the worker group,
/// Git's own children included.
#[test]
fn closing_the_pipe_ends_the_group_with_gits_children() {
    // `WorkerScratch::new` makes disposable folders and environment.
    let mut scratch = WorkerScratch::new("pipe-close-git-children");
    // `scratch.repository` makes a throwaway repository with one commit using plain `git`.
    let repository: PathBuf = scratch.repository("repo");
    // What:
    // A stand-in `git` first on `PATH` starts a sleep child, writes both process numbers and its process group,
    // and waits, so Git keeps running while its child lives.
    // Why:
    // Git's own child and grandchild must both end with the worker's group when the pipe closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standInGit = `sleep 30 &
    // child=$!
    // printf '%s %s %s\n' "$$" "$child" "$(cut -d' ' -f5 "/proc/$$/stat")" > "$ASYNC_PROMPT_TEST_HOOK_MARKER"
    // wait`;
    // ```
    let stand_in_git: &str = "set -C\nsleep 30 &\nchild=$!\nprintf '%s %s %s\\n' \"$$\" \"$child\" \"$(cut -d' ' -f5 \"/proc/$$/stat\")\" > \"$ASYNC_PROMPT_TEST_HOOK_MARKER\" || true\nwait\n";
    // The repository already exists, so the stand-in only answers the worker.
    scratch.write_stand_in("git", stand_in_git);
    // `scratch.path().join` names the marker the hook writes.
    let hook_marker: PathBuf = scratch.path().join("hook-started");
    // `scratch.set_variable` gives the hook its marker path through the worker's environment.
    scratch.set_variable(
        HOOK_MARKER_VARIABLE,
        hook_marker.to_str().expect("hook marker path is UTF-8"),
    );
    // `start_in_bash` with `close` closes the shell's pipe explicitly after the hook marker appears,
    // then keeps the shell alive until the test closes its input.
    let mut shell = scratch.start_in_bash(&repository, "close", Some(&hook_marker));
    // `wait_for_marker` reads the hook's process, child process and process group.
    let marker_text: String = wait_for_marker(&hook_marker);
    let fields: Vec<&str> = marker_text.split_whitespace().collect();
    assert_eq!(
        fields.len(),
        3,
        "hook marker holds hook, child and group: {marker_text}"
    );
    // `parse()` reads the three process numbers from the marker text.
    let hook_pid: i32 = fields[0].parse().expect("hook process number");
    let child_pid: i32 = fields[1].parse().expect("hook child process number");
    let group: i32 = fields[2].parse().expect("hook process group");
    // `wait_for` waits until no process of the worker's group remains after the pipe closed.
    wait_for("worker group with Git children ended", A_HANG, || {
        return processes_in_group(group).is_empty();
    });
    // `shell_is_running` proves the pipe closed while the shell itself was still alive.
    assert!(
        shell.shell_is_running(),
        "the shell stays alive after closing its pipe"
    );
    assert!(
        !Path::new(&format!("/proc/{hook_pid}")).exists(),
        "the git hook child ended with the group"
    );
    assert!(
        !Path::new(&format!("/proc/{child_pid}")).exists(),
        "the hook's sleep child ended with the group"
    );
    // `close_input` lets the shell finish after the group check, and `wait` reaps it.
    shell.close_input();
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}

/// The shell exiting ends the pipe and the worker group by itself.
#[test]
fn the_shell_exit_ends_the_worker_group() {
    // `WorkerScratch::new` makes disposable folders and environment.
    let mut scratch = WorkerScratch::new("shell-exit");
    // `scratch.dir` makes the working folder.
    let folder: PathBuf = scratch.dir("project");
    // `write_file` writes the slow segment's switch marker.
    scratch.write_file(&folder.join("slow-marker"), "");
    // `scratch.path().join` names the slow stand-in's marker.
    let slow_marker: PathBuf = scratch.path().join("slow-started");
    // `scratch.set_variable` points the slow stand-in at that marker.
    scratch.set_variable(
        SLOW_MARKER_VARIABLE,
        slow_marker.to_str().expect("slow marker path is UTF-8"),
    );
    // `write_stand_in` writes the slow stand-in command.
    scratch.write_stand_in("slow-tool", SLOW_STAND_IN);
    // `write_configuration` configures the slow segment.
    scratch.write_configuration(SLOW_ONLY_CONFIGURATION);
    // `start_in_bash` with `exit` waits for the slow marker and then exits,
    // closing every descriptor the shell held including the liveness pipe.
    let mut shell = scratch.start_in_bash(&folder, "exit", Some(&slow_marker));
    // `wait_for_marker` reads the slow process's process number and group.
    let marker_text: String = wait_for_marker(&slow_marker);
    let (slow_pid, group): (i32, i32) = parse_process_and_group(&marker_text);
    // `wait` waits for the shell itself to exit.
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
    // `wait_for` waits until every process of the worker's group is gone.
    wait_for("worker group ended after shell exit", A_HANG, || {
        return processes_in_group(group).is_empty();
    });
    assert!(
        !Path::new(&format!("/proc/{slow_pid}")).exists(),
        "the slow segment process ended with the group"
    );
}

/// The worker ends by itself when every segment has a result,
/// removing its folder and keeping the last value.
#[test]
fn the_worker_ends_by_itself_when_every_segment_has_a_result() {
    // `WorkerScratch::new` makes disposable folders and environment.
    let mut scratch = WorkerScratch::new("natural-end");
    // `scratch.dir` makes the working folder.
    let folder: PathBuf = scratch.dir("project");
    // `write_file` writes the fast segment's switch marker.
    scratch.write_file(&folder.join("fast-marker"), "");
    // `scratch.path().join` names the fast stand-in's marker.
    let fast_marker: PathBuf = scratch.path().join("fast-started");
    // `scratch.set_variable` points the fast stand-in at that marker.
    scratch.set_variable(
        FAST_MARKER_VARIABLE,
        fast_marker.to_str().expect("fast marker path is UTF-8"),
    );
    // What:
    // The fast stand-in writes its process number and group, then prints the segment's version text.
    // Why:
    // After the worker ends by itself, the persisted marker shows its group is gone
    // and its result had reached the state file before the results folder was removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fastStandIn = `printf '%s %s\n' "$$" "$(cut -d' ' -f5 "/proc/$$/stat")" > "$ASYNC_PROMPT_TEST_FAST_MARKER"
    // printf 'fast\n'`;
    // ```
    let fast_stand_in: &str = "printf '%s %s\\n' \"$$\" \"$(cut -d' ' -f5 \"/proc/$$/stat\")\" > \"$ASYNC_PROMPT_TEST_FAST_MARKER\"\nprintf 'fast\\n'";
    // `write_stand_in` writes the fast stand-in command.
    scratch.write_stand_in("fast-tool", fast_stand_in);
    // `write_configuration` configures the fast segment.
    scratch.write_configuration(FAST_ONLY_CONFIGURATION);
    // `start_in_bash` in `hold` mode keeps the shell's liveness pipe open until the test closes its input.
    let mut shell = scratch.start_in_bash(&folder, "hold", Some(&fast_marker));
    // `shell.results_folder().to_path_buf()` copies the results folder path start printed.
    let results_folder: PathBuf = shell.results_folder().to_path_buf();
    // `wait_for_marker` reads the fast stand-in's process and group.
    let marker_text: String = wait_for_marker(&fast_marker);
    let (_fast_pid, group): (i32, i32) = parse_process_and_group(&marker_text);
    // `wait_for` waits for the worker to remove its results folder while the shell still holds the pipe.
    wait_for(
        "worker removed its results folder by itself",
        A_HANG,
        || {
            return !results_folder.exists();
        },
    );
    // `shell_is_running` proves the pipe is still open and the worker ended by itself.
    assert!(
        shell.shell_is_running(),
        "the shell holds the pipe open while the worker ends by itself"
    );
    // `wait_for` waits until no process of the worker's group remains: the worker removes its folder first and ends after.
    wait_for(
        "the worker group is gone after the natural end",
        A_HANG,
        || {
            return processes_in_group(group).is_empty();
        },
    );
    // What:
    // `read_kept_state(&folder, &scratch.state_directory())` reads the state file written by the worker's last result.
    // Why:
    // The results folder was removed at the worker's end, so the state file proves the result text was stored.
    // `&folder` and `&scratch.state_directory()` borrow the working folder and the fixture's state folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = readKeptState(folder, scratch.stateDirectory());
    // ```
    let state_directory: PathBuf = scratch.state_directory();
    let kept = read_kept_state(&folder, &state_directory);
    assert_eq!(
        kept.last_values.get("fast").map(String::as_str),
        Some("fast")
    );
    // `close_input` lets the waiting shell finish, and `wait` reaps it.
    shell.close_input();
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}

/// A configured segment and the built-in Git status start no process when no line names them.
#[test]
fn a_segment_no_line_names_starts_no_process() {
    // `WorkerScratch::new` makes disposable folders and environment.
    let mut scratch = WorkerScratch::new("unnamed-segment");
    // `scratch.repository` makes a real Git repository where Git status would run.
    let repository: PathBuf = scratch.repository("repo");
    // What:
    // A stand-in `git` first on `PATH` sleeps, so a Git status child that started stays alive in the worker's group.
    // Why:
    // The test can then see the Git child by its process name while the worker still runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standInGit = 'sleep 30';
    // ```
    scratch.write_stand_in("git", "sleep 30");
    // `write_file` adds the switch file the folder switches of both segments look for.
    scratch.write_file(&repository.join("slow-marker"), "");
    // `scratch.path().join` names the marker the named slow stand-in writes.
    let slow_marker: PathBuf = scratch.path().join("slow-started");
    // `slow_marker.to_str().expect(...)` lends the marker path as environment text.
    let slow_marker_text: &str = slow_marker.to_str().expect("slow marker path is UTF-8");
    // `scratch.set_variable` points the slow stand-in at its marker.
    scratch.set_variable(SLOW_MARKER_VARIABLE, slow_marker_text);
    // What:
    // The named slow stand-in writes its process number and group, then prints its result.
    // Why:
    // The marker names the worker's group, while the slow result lets the fixed worker end by itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slowStandIn = `printf '%s %s\\n' "$$" "$(cut -d' ' -f5 "/proc/$$/stat")" > "$ASYNC_PROMPT_TEST_SLOW_MARKER"
    // printf 'slow\n'`;
    // ```
    let slow_stand_in: &str = "printf '%s %s\\n' \"$$\" \"$(cut -d' ' -f5 \"/proc/$$/stat\")\" > \"$ASYNC_PROMPT_TEST_SLOW_MARKER\"\nprintf 'slow\\n'";
    // `scratch.write_stand_in` writes the named slow stand-in command.
    scratch.write_stand_in("slow-tool", slow_stand_in);
    // What:
    // Configuration names only slow in its line while switching on a configured segment no line names,
    // whose started command is `tail` so the test sees it by its process name.
    // Why:
    // Without the fix the worker starts `a-unnamed` and `git-status`; with it neither process exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configuration = JSON.stringify({
    //   lines: [{ start: ['slow'], end: [] }],
    //   segments: {
    //     'a-unnamed': { 'when-folder-has': ['slow-marker'], run: ['tail', '--follow', '/dev/null'] },
    //     slow: { 'when-folder-has': ['slow-marker'], run: ['slow-tool'] },
    //   },
    // });
    // ```
    scratch.write_configuration(
        r#"{
  "lines": [{"start": ["slow"], "end": []}],
  "segments": {
    "a-unnamed": {
      "when-folder-has": ["slow-marker"],
      "run": ["tail", "--follow", "/dev/null"]
    },
    "slow": {
      "when-folder-has": ["slow-marker"],
      "run": ["slow-tool"]
    }
  }
}"#,
    );
    // `start_in_bash` starts bash holding the liveness pipe and waits for the slow marker.
    let mut shell = scratch.start_in_bash(&repository, "hold", Some(&slow_marker));
    // `wait_for_marker` reads the slow stand-in's process number and group.
    let marker_text: String = wait_for_marker(&slow_marker);
    let (_slow_pid, group): (i32, i32) = parse_process_and_group(&marker_text);
    // `group_has_process_named` checks no Git child runs when no line names git-status.
    assert!(
        !group_has_process_named(group, "git"),
        "git-status starts no process when no line names it"
    );
    // `group_has_process_named` checks no unnamed segment child runs either.
    assert!(
        !group_has_process_named(group, "tail"),
        "a configured segment no line names starts no process"
    );
    // `close_input` closes the shell's liveness pipe, and `wait_for` waits for the worker group to end.
    shell.close_input();
    wait_for("worker group ended after pipe close", A_HANG, || {
        return processes_in_group(group).is_empty();
    });
    // `wait` reaps bash and returns its status.
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}

/// Empty fresh results replace the folder's kept values and remove them from the state file.
#[test]
fn empty_fresh_results_clear_the_folders_kept_values() {
    // `WorkerScratch::new` makes disposable folders and environment.
    let mut scratch = WorkerScratch::new("empty-fresh-results");
    // `scratch.repository` makes a clean throwaway repository whose Git status has nothing to show.
    let repository: PathBuf = scratch.repository("repo");
    // `fast_marker` is the marker the fast stand-in writes from outside the repository.
    let fast_marker: PathBuf = scratch.path().join("fast-started");
    // What:
    // `fast_stand_in` writes its process and group, then prints a version text.
    // Why:
    // Its marker tells the test the worker started, and its result shows the state file was also updated for a real value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fastStandIn = `printf '%s %s\\n' "$$" "$(cut -d' ' -f5 "/proc/$$/stat")" > "$ASYNC_PROMPT_TEST_FAST_MARKER"
    // printf 'fast\\n'`;
    // ```
    let fast_stand_in: &str = "printf '%s %s\\n' \"$$\" \"$(cut -d' ' -f5 \"/proc/$$/stat\")\" > \"$ASYNC_PROMPT_TEST_FAST_MARKER\"\nprintf 'fast\\n'";
    // `write_stand_in` writes the fast stand-in command.
    scratch.write_stand_in("fast-tool", fast_stand_in);
    // `:` prints nothing and exits successfully, the stand-in for a completed check with nothing to show.
    scratch.write_stand_in("silent-tool", ":");
    // `set_variable` switches both custom segments on by environment.
    scratch.set_variable(FAST_SWITCH_VARIABLE, "1");
    scratch.set_variable(SILENT_SWITCH_VARIABLE, "1");
    // `set_variable` points the fast stand-in at its marker.
    scratch.set_variable(
        FAST_MARKER_VARIABLE,
        fast_marker.to_str().expect("fast marker path is UTF-8"),
    );
    // `write_configuration` writes the fixture's configuration.
    scratch.write_configuration(EMPTY_FRESH_RESULT_CONFIGURATION);
    // `state_directory` is the fixture folder the worker writes folder state into.
    let state_directory: PathBuf = scratch.state_directory();
    // What:
    // `seeded` holds the old values a previous prompt left for the three segments whose fresh results will be empty.
    // Why:
    // The test proves each empty fresh result removes its kept value from the state file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seeded = { rowsByWidth: new Map(), lastValues: new Map([
    //   ['git-status', '!'], ['package', '1.0.0'], ['silent', '9.9.9'],
    // ]) };
    // ```
    let mut seeded: KeptForFolder = KeptForFolder::default();
    seeded
        .last_values
        .insert(String::from("git-status"), String::from("!"));
    seeded
        .last_values
        .insert(String::from("package"), String::from("1.0.0"));
    seeded
        .last_values
        .insert(String::from("silent"), String::from("9.9.9"));
    // `write_kept_state` seeds the state file for the clean repository folder.
    write_kept_state(&repository, &state_directory, &seeded).expect("seed kept values");
    // `start_in_bash` starts real bash holding the liveness pipe until the test closes its input.
    let mut shell = scratch.start_in_bash(&repository, "hold", Some(&fast_marker));
    // `.to_path_buf()` copies the printed results folder path into an owned path.
    let results_folder: PathBuf = shell.results_folder().to_path_buf();
    // `wait_for_marker` reads the fast stand-in's process and group.
    let marker_text: String = wait_for_marker(&fast_marker);
    let (_fast_pid, group): (i32, i32) = parse_process_and_group(&marker_text);
    // `wait_for` waits for the worker to remove its results folder when every segment has finished.
    wait_for(
        "worker removed its results folder after its empty results",
        A_HANG,
        || {
            return !results_folder.exists();
        },
    );
    // `read_kept_state` reads the state file the worker updated.
    let kept_after = read_kept_state(&repository, &state_directory);
    // What:
    // `EXPECTED_CLEARED_SEGMENTS` names the three segments whose fresh results were empty.
    // Why:
    // Each must have had its kept value removed from the state file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of ['git-status', 'package', 'silent']) { ... }
    // ```
    for segment_name in ["git-status", "package", "silent"] {
        assert_eq!(
            kept_after.last_values.get(segment_name),
            None,
            "empty fresh result must clear kept value for {segment_name}: {:?}",
            kept_after.last_values
        );
    }
    // The fast segment still keeps its non-empty value.
    assert_eq!(
        kept_after.last_values.get("fast").map(String::as_str),
        Some("fast"),
        "a non-empty fresh result stays as the kept value"
    );
    // `wait_for` waits until no process of the worker's group remains: the worker removes its folder first and ends after.
    wait_for(
        "the worker group is gone after the natural end",
        A_HANG,
        || {
            return processes_in_group(group).is_empty();
        },
    );
    // `close_input` lets the waiting shell finish, and `wait` reaps it.
    shell.close_input();
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}

/// A segment that is switched off in the folder loses the value it kept from when it was on,
/// while one that is on but could not run keeps its value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('switched-off segments lose their kept values', () => { /* ... */ });
/// ```
#[test]
fn a_switched_off_segment_loses_its_kept_value() {
    // `WorkerScratch::new` makes disposable folders and environment.
    let mut scratch = WorkerScratch::new("switched-off-segments");
    let repository: PathBuf = scratch.repository("repo");
    let fast_marker: PathBuf = scratch.path().join("fast-started");
    // `fast` runs, so the test can tell when the worker is done with its other segments.
    scratch.write_stand_in("fast-tool", "printf '%s %s\\n' \"$$\" \"$(cut -d' ' -f5 \"/proc/$$/stat\")\" > \"$ASYNC_PROMPT_TEST_FAST_MARKER\"\nprintf 'fast\\n'");
    scratch.set_variable(FAST_SWITCH_VARIABLE, "1");
    scratch.set_variable(
        FAST_MARKER_VARIABLE,
        fast_marker.to_str().expect("fast marker path is UTF-8"),
    );
    // What:
    // `declared` has a command and needs a file this folder lacks; `java` is read by this program's own code and needs one too.
    // `broken` is switched on like `fast`, but no program has its name.
    // Why:
    // Both ways to read a tool version must clear, and a failed run must not.
    scratch.write_configuration(&format!(
        r#"{{
  "lines": [{{"start": ["fast", "declared", "java", "broken"], "end": []}}],
  "segments": {{
    "fast": {{"when-env": ["{FAST_SWITCH_VARIABLE}"], "run": ["fast-tool"]}},
    "declared": {{"when-folder-has": ["a-file-this-folder-lacks"], "run": ["fast-tool"]}},
    "java": {{"when-folder-has": ["a-file-this-folder-lacks"]}},
    "broken": {{"when-env": ["{FAST_SWITCH_VARIABLE}"], "run": ["no-program-has-this-name"]}}
  }}
}}"#
    ));
    let state_directory: PathBuf = scratch.state_directory();
    // `seeded` holds what an earlier prompt in this folder showed.
    let mut seeded: KeptForFolder = KeptForFolder::default();
    for segment_name in ["declared", "java", "broken"] {
        seeded
            .last_values
            .insert(segment_name.to_string(), String::from("1.2.3"));
    }
    write_kept_state(&repository, &state_directory, &seeded).expect("seed kept values");
    let mut shell = scratch.start_in_bash(&repository, "hold", Some(&fast_marker));
    let results_folder: PathBuf = shell.results_folder().to_path_buf();
    wait_for(
        "worker removed its results folder after every segment reported",
        A_HANG,
        || return !results_folder.exists(),
    );
    let kept_after: KeptForFolder = read_kept_state(&repository, &state_directory);
    // `remaining` lists the names that still have a value, in the map's sorted order.
    let remaining: Vec<&str> = kept_after.last_values.keys().map(String::as_str).collect();
    assert_eq!(
        remaining,
        ["broken", "fast"],
        "only the segment that ran and the one that failed to run keep a value: {:?}",
        kept_after.last_values
    );
    shell.close_input();
    let status = shell.wait();
    assert!(status.success(), "bash fixture ended cleanly: {status}");
}
