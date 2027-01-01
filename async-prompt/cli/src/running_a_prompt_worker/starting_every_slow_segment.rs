//! What:
//! Starts every slow segment the configuration names and returns how many it started.
//! Why:
//! Git status,
//! Google Cloud,
//! the code-backed tool versions and every configured command run at once,
//! so the worker has one function that starts them and the main loop only waits for their results.
//! A segment that is switched off in this folder starts nothing,
//! and an empty result clears the value it kept from when it was on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function startEverySlowSegment(sender: Sender<WorkerEvent>, configuration: Configuration, workingFolder: string, machine: MachineThePromptRunsOn, stateFolder: string | undefined): number
//! ```

/// Import the channel's writing end.
/// What:
/// `Sender` is the writing end of the message queue a segment thread sends its finished event on;
/// its sibling `Receiver` is the reading end the main loop holds.
/// Why:
/// Every started segment thread gets a clone of this end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a MessageChannel port serves this role.
/// ```
use std::sync::mpsc::Sender;

/// Import the thread starter.
/// What:
/// `std::thread::spawn` starts a function beside the caller in the same process.
/// Why:
/// Each started segment waits in its own thread so every segment runs at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// Import the borrowed and owned path types.
/// What:
/// `Path` borrows a file path and `PathBuf` owns its text;
/// `PathBuf` is the sibling that the thread moves into its closure.
/// Why:
/// The working folder is lent for starting children and copied for the code-backed thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the worker's event type and path owner.
/// What:
/// `WorkerEvent` reports a segment result,
/// an acknowledgement or a closed pipe to the main loop.
/// Why:
/// Each started thread sends its `SegmentFinished` event through the channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkerEvent } from './worker_events_and_the_liveness_path.ts';
/// ```
use crate::running_a_prompt_worker::worker_events_and_the_liveness_path::WorkerEvent;

/// Import the kept state of one folder.
/// What:
/// `KeptForFolder` holds the last value of each slow segment,
/// among other things a folder's state file keeps.
/// Why:
/// Only a switched-off segment with a kept value needs that value cleared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeptForFolder } from '../keeping_what_a_folder_needed/kept_for_a_folder.ts';
/// ```
use crate::keeping_what_a_folder_needed::kept_for_a_folder::KeptForFolder;

/// Import the reader of that state.
/// What:
/// `read_kept_state` reads a folder's state file and gives an empty state for a missing or broken one.
/// Why:
/// A state that cannot be read must not stop the prompt's segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKeptState } from '../keeping_what_a_folder_needed/reading_and_writing_a_folders_state.ts';
/// ```
use crate::keeping_what_a_folder_needed::reading_and_writing_a_folders_state::read_kept_state;

/// Import the configuration-ready types.
/// What:
/// `Configuration` holds every prepared segment and its lines,
/// `CompiledRewrite` is one segment's rewrite,
/// and `OutputPattern` is one command's compiled output pattern.
/// Why:
/// The function iterates the configured segments and hands each its rewrite and pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CompiledRewrite, Configuration, OutputPattern } from '../reading_the_configuration/configuration_ready_to_use.ts';
/// ```
use crate::reading_the_configuration::configuration_ready_to_use::{
    CompiledRewrite,
    Configuration,
    OutputPattern,
};

/// Import the Git status child runner.
/// What:
/// `start_git_status` starts the one `git status` child.
/// Why:
/// The `git-status` slow segment starts its child before its thread waits on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startGitStatus } from '../reading_git_status/running_the_git_status_child.ts';
/// ```
use crate::reading_git_status::running_the_git_status_child::start_git_status;

/// Import the parsed Git status value type.
/// What:
/// `GitStatus` holds the branch headers,
/// stash count and entry counts one completed status call gives.
/// Why:
/// The Git status thread turns the optional parsed status into result text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitStatus } from '../reading_git_status/git_status_of_a_folder.ts';
/// ```
use crate::reading_git_status::git_status_of_a_folder::GitStatus;

/// Import the Google Cloud reader.
/// What:
/// `read_google_cloud_account_and_region` resolves the account and region from this process's files and variables.
/// Why:
/// The `gcloud` slow segment runs this work in its own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGoogleCloudAccountAndRegion } from '../reading_the_google_cloud_account_and_region/resolving_account_and_region.ts';
/// ```
use crate::reading_the_google_cloud_account_and_region::resolving_account_and_region::read_google_cloud_account_and_region;

/// Import the machine view for the switch decision.
/// What:
/// `MachineThePromptRunsOn` holds the file-tree root and the environment variables.
/// Why:
/// Tool-version entry switches read environment variables through this view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// Import the search for the Git folder.
/// What:
/// `find_gits_folder` finds the folder that holds `HEAD` the way Git does,
/// without starting Git.
/// Why:
/// The branch `git status` names is compared with the one `HEAD` gave the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findGitsFolder } from '../reading_what_is_known_at_once/finding_gits_folder.ts';
/// ```
use crate::reading_what_is_known_at_once::finding_gits_folder::find_gits_folder;

/// Import the reader of `HEAD`.
/// What:
/// `read_branch_from_head` gives the branch or short commit id `HEAD` holds,
/// as a `BranchFromHead`.
/// Why:
/// It is the same reading the prompt was drawn from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type BranchFromHead, readBranchFromHead } from '../reading_what_is_known_at_once/reading_the_branch_from_head.ts';
/// ```
use crate::reading_what_is_known_at_once::reading_the_branch_from_head::{
    BranchFromHead,
    read_branch_from_head,
};

/// Import the name of the branch segment.
/// What:
/// `GIT_BRANCH_SEGMENT` is the name a configuration line gives that segment.
/// Why:
/// The result must be stored under the name the look reads it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GIT_BRANCH_SEGMENT } from '../rendering_the_prompt/starships_look_of_each_segment.ts';
/// ```
use crate::rendering_the_prompt::starships_look_of_each_segment::GIT_BRANCH_SEGMENT;

/// Import the entry switch decision.
/// What:
/// `entry_is_switched_on` checks a tool-version entry's file,
/// extension,
/// folder and environment switches.
/// Why:
/// Only the tool-version entries the configuration and folder switch on are started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entryIsSwitchedOn } from '../running_a_tool_version_entry/deciding_whether_an_entry_is_switched_on.ts';
/// ```
use crate::running_a_tool_version_entry::deciding_whether_an_entry_is_switched_on::entry_is_switched_on;

/// Import the tool-version command starter.
/// What:
/// `start_entry_command` starts one entry's command and gives a handle with `result` and `end`.
/// Why:
/// Each switched-on entry's child starts before its thread waits for its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startEntryCommand } from '../running_a_tool_version_entry/starting_a_command_its_caller_can_end.ts';
/// ```
use crate::running_a_tool_version_entry::starting_a_command_its_caller_can_end::start_entry_command;

/// Import the started tool command handle type.
/// What:
/// `StartedCommand` is one running tool-version child handle.
/// Why:
/// The thread that waits for a tool command moves this handle and calls its `result` method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { StartedCommand } from '../running_a_tool_version_entry/starting_a_command_its_caller_can_end.ts';
/// ```
use crate::running_a_tool_version_entry::starting_a_command_its_caller_can_end::StartedCommand;

/// Import the code-backed tool-version reader.
/// What:
/// `is_a_code_backed_tool_version` says whether a segment name is one of the seven tools whose value comes from code,
/// `code_backed_entry_is_switched_on` applies its switch decision,
/// and `read_a_code_backed_tool_version_result` returns the rewritten visible result text.
/// Why:
/// Those seven tools get their values through their code instead of a `run` list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { codeBackedEntryIsSwitchedOn, isACodeBackedToolVersion, readACodeBackedToolVersionResult } from './reading_a_code_backed_tool_version.ts';
/// ```
use crate::running_a_prompt_worker::reading_a_code_backed_tool_version::{
    code_backed_entry_is_switched_on,
    is_a_code_backed_tool_version,
    read_a_code_backed_tool_version_result,
};

/// Import the function that makes text visible for the terminal.
/// What:
/// `visible` replaces control and hidden characters with visible names.
/// Why:
/// Every text stored for the prompt is made safe before layout reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from '../making_text_safe_for_a_shell_and_a_terminal/visible_text_for_a_terminal.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::visible_text_for_a_terminal::visible;

/// Import the result text builders for Git status and Google Cloud.
/// What:
/// `branch_text_where_status_differs_from_head`,
/// `git_status_text`,
/// `gcloud_text` and `text_after_rewrite` turn finished values into written result text.
/// Why:
/// Each slow segment's result is the text after its rewrites and visible names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { branchTextWhereStatusDiffersFromHead, gitStatusText, gcloudText, textAfterRewrite } from './a_segment_result_after_its_rewrites.ts';
/// ```
use crate::running_a_prompt_worker::a_segment_result_after_its_rewrites::{
    branch_text_where_status_differs_from_head,
    gcloud_text,
    git_status_text,
    text_after_rewrite,
};

/// What:
/// Reports an empty result for a switched-off segment when `kept` still holds a value of it,
/// and returns how many results it reported,
/// one or none.
/// `sender` is the writing end of the channel the main loop reads;
/// `kept` is the folder's state,
/// borrowed;
/// `segment_name` is the segment's name in the configuration.
/// Why:
/// After `package.json` is deleted no check of the Node version runs any more,
/// so without this nothing would ever replace the version kept from before,
/// and it would stay on every later prompt.
/// A segment with no kept value is left alone,
/// because each reported result costs a read and a write of the state file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearTheKeptValueOfASwitchedOffSegment(sender: Sender<WorkerEvent>, kept: KeptForFolder, segmentName: string): number {
///   if (!kept.lastValues.has(segmentName)) return 0;
///   sender.send({ kind: 'segment', segmentName, text: '' });
///   return 1;
/// }
/// ```
fn clear_the_kept_value_of_a_switched_off_segment(
    sender: &Sender<WorkerEvent>,
    kept: &KeptForFolder,
    segment_name: &str,
) -> usize {
    // `contains_key` asks whether the kept values hold one under this name.
    if !kept.last_values.contains_key(segment_name) {
        return 0;
    }
    // What:
    // `segment_name.to_string()` copies the borrowed name into the event, and `Some(String::new())` is an empty fresh result.
    // `_send_result` keeps the outcome without reading it: the receiver is gone only when the worker is ending.
    // Why:
    // The main loop treats it like a check that found nothing: it removes the kept value and repaints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sender.send({ kind: 'segment', segmentName, text: '' });
    // ```
    let _send_result = sender.send(WorkerEvent::SegmentFinished {
        segment_name: segment_name.to_string(),
        text: Some(String::new()),
    });
    // `1` is the one result the main loop now waits for.
    return 1;
}

/// What:
/// Starts every slow segment the configuration names,
/// each child or thread before the thread that waits for its result,
/// and returns how many it started.
/// `sender` is the writing end of the channel each thread reports on;
/// `configuration` holds the prepared segments;
/// `working_folder` is the folder whose Git status,
/// switches and state file the segments read;
/// `machine` carries the environment snapshot the switch decisions read;
/// `state_folder` is where the values this folder's segments showed before are kept,
/// or `None` when there is no such place.
/// Why:
/// The worker needs one count of the segments it started to know when every result is in,
/// and every segment must run at once rather than one after another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startEverySlowSegment(sender: Sender<WorkerEvent>, configuration: Configuration, workingFolder: string, machine: MachineThePromptRunsOn, stateFolder: string | undefined): number {
///   let remaining = 0;
///   if (configuration.isNamedByAnyLine('git-status')) { ... remaining++; }
///   if (configuration.segments.has('gcloud')) { ... remaining++; }
///   for (const [name, settings] of configuration.segments) { ... remaining++; }
///   return remaining;
/// }
/// ```
pub(super) fn start_every_slow_segment(
    sender: &Sender<WorkerEvent>,
    configuration: &Configuration,
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    state_folder: Option<&Path>,
) -> usize {
    let mut remaining: usize = 0;
    // `switched_off` collects the borrowed names of the segments a line shows and this folder switches off.
    let mut switched_off: Vec<&str> = Vec::new();
    // What:
    // `configuration.segments.get("git-status")` borrows the optional settings for the built-in `git-status` segment.
    // Why:
    // The shipped default lists `git-status` in its lines without a `segments` entry,
    // so starting it always is what the configuration calls for, and a rewrite is optional.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitStatusSettings = configuration.segments.get('git-status');
    // ```
    let git_status_settings = configuration.segments.get("git-status");
    // `git_status_is_shown` says whether any configured line names the status marks.
    let git_status_is_shown: bool = configuration.is_named_by_any_line("git-status");
    // `branch_is_shown` says whether any configured line names the branch.
    let branch_is_shown: bool = configuration.is_named_by_any_line(GIT_BRANCH_SEGMENT);
    // `git_folder` is the folder that holds `HEAD`, looked for only when the branch is shown.
    let git_folder: Option<PathBuf> = if branch_is_shown {
        find_gits_folder(working_folder, machine)
    } else {
        None
    };
    // `branch_from_head` is what the prompt already shows; `.and_then` reads `HEAD` only when a folder was found.
    let branch_from_head: Option<BranchFromHead> =
        git_folder.as_deref().and_then(read_branch_from_head);
    // A repository whose `HEAD` names no branch keeps its references in reftable, so only Git can name it.
    let only_git_can_name_the_branch: bool = git_folder.is_some() && branch_from_head.is_none();
    // What:
    // The condition starts Git for the status marks, or for a branch only Git can name.
    // Why:
    // A segment that no line names must start no process,
    // so Git runs only when a line would show one of its answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gitStatusIsShown || onlyGitCanNameTheBranch) { ... }
    // ```
    if git_status_is_shown || only_git_can_name_the_branch {
        // What:
        // `start_git_status(working_folder)` starts the child and returns `Result<RunningGitStatus, io::Error>`.
        // `match` handles a started child and a spawn failure; the failure gives no result.
        // Why:
        // Starting here, before any thread waits, lets Git run at the same time as every other segment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const running = startGitStatus(workingFolder); ... } catch { /* no result */ }
        // ```
        match start_git_status(working_folder) {
            Ok(mut running_git_status) => {
                // `usize::from(...)` counts `true` as one awaited result and `false` as none.
                remaining += usize::from(git_status_is_shown) + usize::from(branch_is_shown);
                // What:
                // `String::from("git-status")` copies the segment name into an owned `String`.
                // Why:
                // The thread sends the name back after the borrowed configuration is gone.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const segmentName = 'git-status';
                // ```
                let segment_name: String = String::from("git-status");
                // What:
                // `.clone()` copies the optional compiled rewrite so the thread owns it.
                // Why:
                // The rewrite must outlive the borrowed settings and be available when Git finishes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const rewrite = gitStatusSettings.rewrite;
                // ```
                let rewrite: Option<CompiledRewrite> =
                    git_status_settings.and_then(|settings| return settings.rewrite.clone());
                // `sender.clone()` gives this thread its own writing end.
                let segment_sender: Sender<WorkerEvent> = sender.clone();
                // What:
                // `thread::spawn(move || { ... })` starts a thread that moves the child handle, name, rewrite and sender.
                // Why:
                // The main loop can keep receiving other segments while this thread blocks in `finish`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // spawnThread(() => {
                //   const status = running.finish();
                //   const text = status === undefined ? undefined : visible(rewrite ? rewrite.apply(gitStatusText(status)) : gitStatusText(status));
                //   sender.send({ kind: 'segment', segmentName, text });
                // });
                // ```
                thread::spawn(move || {
                    // What:
                    // `running_git_status.finish()` consumes or borrows the handle and gives `Option<GitStatus>`,
                    // or `None` when Git failed or was ended early.
                    // Why:
                    // The design says a failing or ended Git status gives no result.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const status = running.finish();
                    // ```
                    let status: Option<GitStatus> = running_git_status.finish();
                    // The branch goes first, so the prompt never shows the marks of a branch it does not name yet.
                    if branch_is_shown {
                        // What:
                        // `status.as_ref()` lends the finished status, and `.and_then` asks for the branch only when there is one.
                        // `None` leaves the branch the prompt shows as it is.
                        // Why:
                        // An ordinary repository gets no result here, and so no extra repaint.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const branchText = status && branchTextWhereStatusDiffersFromHead(status, branchFromHead);
                        // ```
                        let branch_text: Option<String> = status.as_ref().and_then(|finished| {
                            return branch_text_where_status_differs_from_head(
                                finished,
                                branch_from_head.as_ref(),
                            );
                        });
                        // The event counts the branch as done whether or not it holds a text.
                        let _branch_send_result =
                            segment_sender.send(WorkerEvent::SegmentFinished {
                                segment_name: String::from(GIT_BRANCH_SEGMENT),
                                text: branch_text,
                            });
                    }
                    // A branch that only Git can name can be shown without the status marks.
                    if !git_status_is_shown {
                        return;
                    }
                    // What:
                    // `match status` builds the result text for a finished status and `None` for no status.
                    // Why:
                    // The result sent to the main loop carries either the rewritten visible text or no result.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const text = status === undefined ? undefined : visible(textAfterRewrite(rewrite, gitStatusText(status)));
                    // ```
                    let text: Option<String> = match status {
                        Some(git_status) => {
                            // `git_status_text(&git_status)` borrows the status and returns Starship's default status marks.
                            let summary: String = git_status_text(&git_status);
                            // What:
                            // `rewrite.as_ref()` borrows the optional rewrite as `Option<&CompiledRewrite>`.
                            // Why:
                            // `text_after_rewrite` only reads the rewrite while applying it.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const rewritten = textAfterRewrite(rewrite, summary);
                            // ```
                            let rewritten: String = text_after_rewrite(rewrite.as_ref(), summary);
                            // `Some(visible(&rewritten))` wraps the visible owned text as present.
                            Some(visible(&rewritten))
                        }
                        // What:
                        // `None` is the absent case of `Option`.
                        // Why:
                        // A failed Git child gives no result to write.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // undefined;
                        // ```
                        None => None,
                    };
                    // What:
                    // `WorkerEvent::SegmentFinished { ... }` constructs the finished-segment event.
                    // `segment_sender.send(...)` hands it to the main loop; `let _ =` ignores a closed channel.
                    // Why:
                    // The main loop writes the text and counts this segment as done.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // segmentSender.send({ kind: 'segment', segmentName, text });
                    // ```
                    let _send_result = segment_sender.send(WorkerEvent::SegmentFinished {
                        segment_name,
                        text,
                    });
                });
            }
            // What:
            // `Err(_error)` means the Git child could not start.
            // Why:
            // A missing Git gives no result and is not counted as an awaited segment.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // no result, nothing to count
            // ```
            Err(_error) => {}
        }
    }
    // The `if contains_key("gcloud")` block starts the Google Cloud file reading in its own thread.
    if configuration.segments.contains_key("gcloud") {
        // `remaining += 1` awaits this segment's result event.
        remaining += 1;
        // `String::from("gcloud")` owns the segment name for the thread.
        let segment_name: String = String::from("gcloud");
        // `configuration.clone()` copies the masking rules and segment writes for the thread.
        let gcloud_configuration: Configuration = configuration.clone();
        // `sender.clone()` gives the gcloud thread its own writing end.
        let segment_sender: Sender<WorkerEvent> = sender.clone();
        // What:
        // `thread::spawn(move || { ... })` runs the file reading beside the children already started.
        // Why:
        // The Google Cloud files are read at the same time as Git and the tool commands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawnThread(() => {
        //   const values = readGoogleCloudAccountAndRegion();
        //   const text = gcloudText(configuration, values);
        //   sender.send({ kind: 'segment', segmentName, text });
        // });
        // ```
        thread::spawn(move || {
            // `read_google_cloud_account_and_region()` reads this process's environment and files.
            let values = read_google_cloud_account_and_region();
            // `gcloud_text(&gcloud_configuration, &values)` borrows both and gives the masked rewritten text or `None`.
            let masked_text: Option<String> = gcloud_text(&gcloud_configuration, &values);
            // What:
            // `.unwrap_or_default()` turns `None`, meaning neither account nor region was found, into an empty owned `String`.
            // Why:
            // Reading the Google Cloud files is a completed check: no known value replaces the folder's old value and clears its mark.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = gcloudText(configuration, values) ?? '';
            // ```
            let found_text: String = masked_text.unwrap_or_default();
            // `Some(found_text)` wraps the completed check's text, possibly empty, as a fresh result.
            let text: Option<String> = Some(found_text);
            // `WorkerEvent::SegmentFinished { ... }` carries the result to the main loop.
            let _send_result = segment_sender.send(WorkerEvent::SegmentFinished {
                segment_name,
                text,
            });
        });
    }
    // What:
    // `for (segment_name, settings) in &configuration.segments` borrows each configured segment pair.
    // Why:
    // Every switched-on tool-version entry with a command starts here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [segmentName, settings] of configuration.segments) { ... }
    // ```
    for (segment_name, settings) in &configuration.segments {
        // What:
        // `if segment_name == "git-status" || segment_name == "gcloud"` skips the two segments this file started already.
        // Why:
        // They are slow segments with their own start code and must not start twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (segmentName === 'git-status' || segmentName === 'gcloud') continue;
        // ```
        if segment_name == "git-status" || segment_name == "gcloud" {
            continue;
        }
        // What:
        // `if !configuration.is_named_by_any_line(segment_name)` checks whether any configured line names this segment.
        // Why:
        // A segment that no line names must start no process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!configuration.isNamedByAnyLine(segmentName)) continue;
        // ```
        if !configuration.is_named_by_any_line(segment_name) {
            continue;
        }
        // What:
        // `if is_a_code_backed_tool_version(segment_name)` tests whether this name is one of the seven tools whose value comes from code.
        // Why:
        // Those seven entries give their values through their code when switched on, not through a `run` list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isACodeBackedToolVersion(segmentName)) { ... }
        // ```
        if is_a_code_backed_tool_version(segment_name) {
            // What:
            // `code_backed_entry_is_switched_on` checks the entry's switches and keeps an empty default `package` entry on.
            // Why:
            // A code-backed entry runs only when its configuration switches it on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!codeBackedEntryIsSwitchedOn(segmentName, workingFolder, machine, settings.switches)) continue;
            // ```
            if !code_backed_entry_is_switched_on(
                segment_name,
                working_folder,
                machine,
                &settings.switches,
            ) {
                // `.push(segment_name)` notes the name for the end of this function.
                switched_off.push(segment_name);
                continue;
            }
            // `remaining += 1` awaits this entry's result event.
            remaining += 1;
            // `.clone()` copies the entry's name into an owned thread argument.
            let segment_name_owned: String = segment_name.clone();
            // `.clone()` copies the entry's optional rewrite into the thread.
            let rewrite: Option<CompiledRewrite> = settings.rewrite.clone();
            // `sender.clone()` gives this entry's thread its own writing end.
            let segment_sender: Sender<WorkerEvent> = sender.clone();
            // `.clone()` copies the working folder into the thread.
            let code_backed_folder: PathBuf = working_folder.to_path_buf();
            // `.clone()` copies the machine view into the thread so its readers see the same snapshot.
            let code_backed_machine: MachineThePromptRunsOn = machine.clone();
            // What:
            // `thread::spawn(move || { ... })` starts the thread that reads this code-backed value.
            // Why:
            // The main loop receives whichever segment finishes first while slower readers keep running.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // spawnThread(() => {
            //   const text = readACodeBackedToolVersionResult(segmentNameOwned, codeBackedFolder, codeBackedMachine, rewrite);
            //   sender.send({ kind: 'segment', segmentName: segmentNameOwned, text });
            // });
            // ```
            thread::spawn(move || {
                // `read_a_code_backed_tool_version_result` reads the value through its reader, applies the rewrite and makes it visible.
                let found_value: Option<String> = read_a_code_backed_tool_version_result(
                    &segment_name_owned,
                    &code_backed_folder,
                    &code_backed_machine,
                    rewrite.as_ref(),
                );
                // What:
                // `.unwrap_or_default()` turns a reader's `None` into an empty owned `String`.
                // Why:
                // The reader checked the folder and environment and found no value,
                // so the empty fresh result replaces the kept old value instead of leaving its mark.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const value = readACodeBackedToolVersionResult(...) ?? '';
                // ```
                let value_text: String = found_value.unwrap_or_default();
                // `Some(value_text)` wraps the completed reader's text, possibly empty, as a fresh result.
                let text: Option<String> = Some(value_text);
                // `WorkerEvent::SegmentFinished { ... }` carries the result to the main loop.
                let _send_result = segment_sender.send(WorkerEvent::SegmentFinished {
                    segment_name: segment_name_owned,
                    text,
                });
            });
            // `continue` moves on to the next configured segment.
            continue;
        }
        // What:
        // `let Some(run) = &settings.run else { continue; }` borrows the entry's command list
        // or skips a segment with no command, such as a code-backed version or a known-at-once segment.
        // Why:
        // Only declared tool-version entries with a command start a child here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const run = settings.run;
        // if (run === undefined) continue;
        // ```
        let Some(run) = &settings.run else {
            continue;
        };
        // What:
        // `entry_is_switched_on(working_folder, machine, &settings.switches)` decides whether the folder and environment switch this entry on.
        // Why:
        // Only a switched-on entry's command should start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!entryIsSwitchedOn(workingFolder, machine, settings.switches)) continue;
        // ```
        if !entry_is_switched_on(working_folder, machine, &settings.switches) {
            // `.push(segment_name)` notes the name for the end of this function.
            switched_off.push(segment_name);
            continue;
        }
        // What:
        // `.clone()` copies the optional compiled output pattern into an owned value.
        // Why:
        // `start_entry_command` takes the pattern by value so the handle owns it until the command ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outputPattern = settings.outputPattern;
        // ```
        let output_pattern: Option<OutputPattern> = settings.output_pattern.clone();
        // What:
        // `match start_entry_command(...)` starts the child; `Some(started)` binds the handle and `None` skips a missing program.
        // `working_folder` lends the folder, `run` borrows the command list, `machine` lends the environment, and `output_pattern` moves in.
        // Why:
        // A command that cannot start gives no result, while a started child is awaited on its own thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = startEntryCommand(workingFolder, run, machine, outputPattern);
        // if (started === undefined) continue;
        // ```
        let started_command: StartedCommand =
            match start_entry_command(working_folder, run, machine, output_pattern) {
                // What:
                // `Some(started)` is a started child handle.
                // Why:
                // It moves into a thread that waits for its version text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // started;
                // ```
                Some(started) => started,
                // What:
                // `None` means the program was missing or the command empty.
                // Why:
                // No child started, so this segment gives no result and is not awaited.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // continue;
                // ```
                None => continue,
            };
        // `remaining += 1` awaits this entry's result event.
        remaining += 1;
        // `.clone()` copies the entry's name into an owned thread argument.
        let segment_name_owned: String = segment_name.clone();
        // `.clone()` copies the entry's optional rewrite into the thread.
        let rewrite: Option<CompiledRewrite> = settings.rewrite.clone();
        // `sender.clone()` gives this entry's thread its own writing end.
        let segment_sender: Sender<WorkerEvent> = sender.clone();
        // What:
        // `thread::spawn(move || { ... })` starts the thread that waits for the command's output.
        // Why:
        // The main loop receives whichever segment finishes first while slower commands keep running.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawnThread(() => {
        //   const version = started.result();
        //   const text = version === undefined ? undefined : visible(textAfterRewrite(rewrite, version));
        //   sender.send({ kind: 'segment', segmentName: segmentNameOwned, text });
        // });
        // ```
        thread::spawn(move || {
            // What:
            // `started_command.completed_result()` consumes the handle, waits for the child and reads its text,
            // giving `Option<String>` with an empty text for a successful run with nothing to show
            // and `None` for a failed or ended child.
            // Why:
            // A completed empty check replaces the kept value, while a failed child keeps it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const version = started.completedResult();
            // ```
            let version: Option<String> = started_command.completed_result();
            // `match version` turns the optional version into the optional rewritten visible result text.
            let text: Option<String> = match version {
                Some(version_text) => {
                    // What:
                    // `rewrite.as_ref()` borrows the optional rewrite for `text_after_rewrite`.
                    // Why:
                    // The rewrite is only read while the result text is built.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const rewritten = textAfterRewrite(rewrite, versionText);
                    // ```
                    let rewritten: String = text_after_rewrite(rewrite.as_ref(), version_text);
                    // `Some(visible(&rewritten))` wraps the visible rewritten text (possibly empty) as present.
                    Some(visible(&rewritten))
                }
                // `None` means the command failed or was ended, so its old value stays.
                None => None,
            };
            // `WorkerEvent::SegmentFinished { ... }` carries the result to the main loop.
            let _send_result = segment_sender.send(WorkerEvent::SegmentFinished {
                segment_name: segment_name_owned,
                text,
            });
        });
    }
    // What:
    // `if let Some(folder) = state_folder` runs when there is a place for kept values,
    // and `&& !switched_off.is_empty()` only when a name was noted;
    // `read_kept_state` reads the folder's state file once for all of them.
    // Why:
    // Every segment that has work to do has started by now, so none waits for this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stateFolder !== undefined && switchedOff.length > 0) {
    //   const kept = readKeptState(workingFolder, stateFolder);
    //   for (const name of switchedOff) remaining += clearTheKeptValueOfASwitchedOffSegment(sender, kept, name);
    // }
    // ```
    if let Some(folder) = state_folder
        && !switched_off.is_empty()
    {
        let kept: KeptForFolder = read_kept_state(working_folder, folder);
        for segment_name in switched_off {
            // `remaining += ...` awaits the empty result when a kept value has to go.
            remaining +=
                clear_the_kept_value_of_a_switched_off_segment(sender, &kept, segment_name);
        }
    }
    return remaining;
}
