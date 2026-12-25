//! What:
//!  Consumer-level controls for the commit a reference lock holds in a linked worktree,
//!  through the built executable:
//!  a removal or a prune keeps that commit where it cannot reach it,
//!  and a removal stops,
//! naming what is still held,
//! when no reference can hold it.
//! Why:
//!  The wrapper hands the removal to Git and cannot look afterwards,
//!  so only a command that starts the executable over a disposable repository
//!  shows that the person's commit survives the command that deletes its last reference
//!  (the owner's rule "never discard user data").
//!  The states a person really leaves are the ones these controls build:
//!  a checkout deleted before `git worktree prune`,
//!  and a lock file standing on the reference the commit should be kept on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = runWrapped(fixture, repo, ['worktree', 'prune']); // the commit is still there after `git gc --prune=now`
//! ```

/// Import the shared fixtures and bounded process helpers.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    started,
};
use super::commit::wrapped_commit;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_fixture_service_log::service_log;
use crate::support_observation::{
    Observed,
    observe,
    observe_without_waiting_for_the_after_commit_work,
};
use crate::support_observation_waiting_for_the_after_commit_work::{
    settle_service_work,
    work_listing,
};
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    run_direct,
    run_wrapped,
    stderr_of,
};
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    Held,
    write,
};
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use git_policy_cli::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    RECOVERING,
    state_directory,
};
/// The crate's own wait for a command,
/// under a ceiling the control names,
/// rather than `.output()`,
/// whose wait has none.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// The crate's own wait for a child that has been asked to end,
/// under a ceiling,
/// rather than `.wait()`,
/// whose wait has none.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record;
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::{
    KeptWorktree,
    LandedSweep,
};
use git_policy_cli::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_notice::landed_sweep_lines;
use git_policy_cli::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::{
    LANDED_SWEEP_BEFORE_EXAMINE,
    LANDED_SWEEP_EXAMINING,
};
use git_policy_cli::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::{
    WORKTREE_REMOVAL_REFERENCE,
    worktree_removal_item,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};

/// The branch the linked worktree has checked out.
const BRANCH: &str = "feature";

/// The file the held commit changes.
const EDITED: &str = "edited.txt";

/// The batch number of the held commit.
const SEQ: u64 = 7;

/// The file the landed branch adds,
/// which is the commit the merge brings in.
const LANDED: &str = "feature.txt";

/// The name of the linked worktree inside the repository's own registrations.
const LINKED_REGISTRATION: &str = "worktrees/linked";

/// How long a control waits for the removal a merge handed over,
/// far beyond what a healthy run needs.
const HANDOVER_PATIENCE: std::time::Duration = std::time::Duration::from_secs(60);

/// The pause between two looks at the worktree a handed-over removal names.
const HANDOVER_STEP: std::time::Duration = std::time::Duration::from_millis(10);

/// The kind a record of this queue carries when it names a subvolume to delete,
/// which a landed removal's record and a leaving's and a snapshot-ahead hand-over's all carry.
const RECORD_KIND: &str = "subvolume-delete-";

/// Real Git's answer to a question,
/// trimmed,
/// as text.
/// Why:
///  A control compares the reference name real Git reports,
/// and the binary harness has no reader of a direct command's standard output.
fn git_said(
    fixture: &Fixture,
    directory: &Path,
    arguments: &[&str],
) -> String {
    let output: std::process::Output = git(fixture, directory, arguments);
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
}

/// The part of every line the sweep prints about a worktree it left where it stood,
/// which is the family that says no removal of it was handed over and none will be.
/// Why:
///   `landed_sweep_lines` writes that family for a removal that refused,
///  for a worktree the wrapper cannot prove it made,
///  and for one the sweep kept,
///  so a wait that read only the hand-over's own line took a decision the merge had already made
///  for a queue that never filled (issue 6345).
const LEFT_IN_PLACE: &str = "left the worktree";

/// The words every line this program prints begins with,
/// which tells the merge's own line from a stand-in a control writes.
/// Why:
///   A control that stages a hand-over writes a sentence of its own where the merge's words stand,
///  and one of them says it "left the worktree" without being a sweep's line at all,
///  so the line the wait reads has to be one this program printed.
const PROGRAM_PREFIX: &str = "monochromatic-git-policy-cli: ";

/// What:
///  The first line the merge printed about a worktree it left where it stood,
///  and nothing when it printed none.
/// Why:
///   That line is the merge's whole answer about a worktree it did not hand over,
///  and only this program's own lines count as one,
///  because a control's stand-in sentence may hold the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptLine = (said: string): string | undefined => said.split('\n').find((line) => line.startsWith(PROGRAM_PREFIX) && line.includes(LEFT_IN_PLACE));
/// ```
fn the_line_the_merge_kept_it_with(said: &str) -> Option<String> {
    return said
        .lines()
        .find(|line| {
            return line.starts_with(PROGRAM_PREFIX) && line.contains(LEFT_IN_PLACE);
        })
        .map(|line| {
            return line.trim().to_string();
        });
}

/// What:
///  The record `ps` prints for the process numbered `pid`,
///  or nothing when the process had gone by then.
/// Why:
///   A kept worktree's reason names each process that keeps it,
///  and `ps` adds the parent,
///  the start and the whole command line that neither the merge's line nor the record says.
///  `ps` names a process that has ended by answering nonzero,
///  which is why an empty answer is not a failure here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = theRecordOfAProcess('4242'); // '<ppid> <lstart> <command line>' | undefined
/// ```
fn the_record_of_a_process(pid: &str) -> Option<String> {
    // What: the command `ps` is asked to run, holding the fields this control compares.
    // Why:  the parent and the start are what tells one `sshd` from another, and the command line names the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = ['ps', '--pid', pid, '--format', 'ppid=,lstart=,args='];
    // ```
    let mut command: Command = Command::new("ps");
    command.args(["--pid", pid, "--format", "ppid=,lstart=,args="]);
    // What: the answer `ps` gave within this control's ceiling, or nothing when the bound passed.
    // Why:  a `ps` that never answered must not hold the control, and a process that has ended answers nonzero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = outputOfWithinBound(command, PROCESS_RECORD_CEILING);
    // if (output === undefined) return undefined;
    // ```
    let output: std::process::Output =
        output_of_within_bound(&mut command, PROCESS_RECORD_CEILING).ok()?;
    // What: `ps` answers nonzero for a process that has ended.
    // Why:  an ended process is the usual state of the reason a whole run recorded, and not a failure here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (output.status !== 0) return undefined;
    // ```
    if !output.status.success() {
        return None;
    }
    // What: the bytes `ps` wrote, read as text, trimmed.
    // Why:  the bytes may hold anything a program's command line holds, and only the fields are wanted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = output.stdout.toString('utf8').trim();
    // ```
    let recorded: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
    // What: the text when `ps` named anything, and nothing when it named nothing.
    // Why:  `ps` given a process number that has gone answers success and writes no line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return recorded === '' ? undefined : recorded;
    // ```
    return (!recorded.is_empty()).then_some(recorded);
}

/// What:
///  Every process number a text names after the word `process`,
///  in the order the text names them,
///  and none when it names none.
/// Why:
///   A kept worktree's reason names each process that keeps it as `process <number> (<program>)`,
///  and a control of the line reads the numbers back to compare them with the children it started.
///  Only the word `process` introduces a number the reason means:
///  the `ps --pid <number>` command beside each name is a number for a person to run,
///  not a process the reason names,
///  so a reading of every number in the text would take it for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const numbers = theProcessNumbersNamedIn(line); // [304653, 304949]
/// ```
fn the_process_numbers_named_in(text: &str) -> Vec<u32> {
    // What: the numbers found so far, in the order they were found.
    // Why:  a text with no process names answers none, and the caller reads the order the reason wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numbers: number[] = [];
    // ```
    let mut numbers: Vec<u32> = Vec::new();
    // What: the words of the text, read one at a time so a word after `process` can be taken.
    // Why:  a number is what follows the word `process`, and a number anywhere else is no process the reason names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = text.split(/\s+/);
    // ```
    let mut words = text.split_whitespace();
    while let Some(word) = words.next() {
        // What: only the word `process` introduces a process number this reading takes.
        // Why:  `programs`, `ps --pid` and `processes` are other words, and none names a process the reason means.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (word !== 'process') continue;
        // ```
        if word != "process" {
            continue;
        }
        // What: the word after `process`, which is the number when the reason names one.
        // Why:  a text that ends on the word `process` names no number, and the loop ends there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const following = words.next();
        // if (following === undefined) break;
        // ```
        let Some(word_after) = words.next() else {
            break;
        };
        // What: the word without the comma a list of three or more writes after it.
        //       `&str` is a borrowed view of text, and `.trim_end_matches(',')` is that view without trailing commas.
        // Why:  a reason names "process 1, process 2 and process 3", and the first number is a number all the same.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const following = wordAfter.replace(/,+$/, '');
        // ```
        let following: &str = word_after.trim_end_matches(',');
        // What: whether every character of that word is a decimal digit.
        // Why:  a word of digits is a process number, and any other word here names no process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const digits = /^[0-9]+$/.test(following);
        // ```
        let digits: bool = !following.is_empty()
            && following
                .chars()
                .all(|character| return character.is_ascii_digit());
        // What: the number when the word is one, and nothing otherwise.
        // Why:  `ps` is asked about a number, never about a word that only looks like one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = digits ? Number(following) : undefined;
        // ```
        let number: Option<u32> = if !digits {
            None
        } else {
            following.parse::<u32>().ok()
        };
        // What: the number is kept when the word was one.
        // Why:  a reason that names a program without a number, as this control's stand-in texts do not, adds nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (number !== undefined) numbers.push(number);
        // ```
        if let Some(found) = number {
            numbers.push(found);
        }
    }
    return numbers;
}

/// The parts of the product's own sentences about a process this account cannot see into,
/// which is the one reason a landed sweep keeps a worktree that nothing of the repository decided.
/// Why:
///   `worktree_process_inside_answers.rs` writes these words for a process whose working folder,
///  and one whose open files,
///  the kernel refuses this account,
///  and a removal keeps the worktree then because nothing proves the process is elsewhere.
///  The words are singular for one such process and plural for several,
///  so both forms stand here:
///  a control of a whole run's table accepts either,
/// whichever the line happened to meet.
///  The table of processes a whole run shares holds every other control's children,
///  so this control accepts exactly that decision and no other reason to keep a worktree.
const KEPT_FOR_A_PROCESS_IT_COULD_NOT_SEE: &[&str] = &[
    "names a path in it on its command line",
    "name a path in it on their command lines",
];

/// What:
///  Whether the merge kept the landed worktree because a process it could not see into may be working in it.
/// Why:
///   That decision is the product's own,
///  and the whole run of 2026-12-08 met it:
///  the merge named process 1438965 (`sshd`) of this account,
///  whose working folder the kernel refused,
///  and the log names the process and never whose it is,
///  so a control that read it as its own failure was red for a state nobody in that run caused (issue 6345).
///  Any other line that keeps a worktree is still a failure:
///  an ignored file,
///  a process really working there,
///  and a removal Git refused are the repository's own answers and this control's subject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptByAnUnseenProcess = (said: string): boolean => said.split('\n').some((line) => line.includes(LEFT_IN_PLACE) && KEPT_FOR_A_PROCESS_IT_COULD_NOT_SEE.some((part) => line.includes(part)));
/// ```
fn the_merge_kept_it_for_a_process_it_could_not_see_into(said: &str) -> bool {
    let line: String = match the_line_the_merge_kept_it_with(said) {
        Some(found) => found,
        None => return false,
    };
    return KEPT_FOR_A_PROCESS_IT_COULD_NOT_SEE
        .iter()
        .any(|part| return line.contains(part));
}

/// What:
///  The records this repository holds of worktrees a removal kept,
///  each as the text the next command of the repository shows.
/// Why:
///   A landing merge hands a landed worktree's removal to the commit service and returns,
///  so a removal the service kept names its reason in that record
///  and never on the merge's own standard error
///  (`worktree_kept_notices.rs`,
///  the notice that sends a person to the record).
///  The folder is the one every record of this repository lives in,
///  which is the listing this control's own failure prints,
///  because the name one record takes is made by `record_name`,
///  which the library keeps to itself.
///  The fixture this control makes holds one linked worktree,
///  so the listing names the worktree the waiting removal was about and no other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recorded = theRecordsOfKeptWorktrees(scene); // string[]
/// ```
fn the_records_of_kept_worktrees(scene: &HeldScene) -> Vec<String> {
    // What: the folder this repository's kept-worktree records live in.
    // Why:  the notice's own reader of kept names spells it, so this reading visits the folder the product wrote to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = keptNoticeDirectory(scene.common);
    // ```
    let directory: PathBuf = git_policy_cli::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_notice_directory(
        scene.common.as_path(),
    );
    // What: one text per record the folder holds, and none when the folder is not there at all.
    // Why:  a repository that recorded nothing kept no worktree, and a folder that is not there is that state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded: string[] = readDir(directory)
    //   .flatMap((entry) => readTextFile(entry.path()) ?? [])
    //   .filter((text) => text !== undefined);
    // ```
    return match std::fs::read_dir(directory.as_path()) {
        Ok(listing) => listing
            .flatten()
            .filter_map(|entry| return std::fs::read_to_string(entry.path()).ok())
            .collect(),
        Err(_unreadable) => Vec::new(),
    };
}

/// What:
///  Whether the reason a landed sweep kept this worktree,
///  in either of the two places the product says it,
///  names a process of this account that the kernel hides.
/// Why:
///   Two whole runs of 2026-12-08 were red here on a state the product answers on purpose:
///  the merge handed the removal over and printed a line that names no reason,
///  and the service then kept the worktree and wrote the reason into the repository's record.
///  A control that asks the merge's own standard error alone accepts that decision only when the merge itself made it,
///  and the product's hand-over line sends a person to the record for the reason.
///  The record is read for the one reason this control accepts and for no other:
///  a worktree kept for a lock,
///  for an ignored file or for a process really working there is still this control's failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keptByAnUnseenProcess = (said: string, recorded: string[]): boolean => theMergeKeptItForAProcessItCouldNotSeeInto(said) || recorded.some((text) => KEPT_FOR_A_PROCESS_IT_COULD_NOT_SEE.some((part) => text.includes(part)));
/// ```
fn the_kept_reason_names_a_process_the_kernel_hides(
    said: &str,
    recorded: &[String],
) -> bool {
    // What: the decision the merge's own standard error answers on its own: the line the merge kept the worktree with,
    //       when the merge kept it itself.
    // Why:  a merge that kept it says so on a line of its own, and that line is the first place the reason stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (theMergeKeptItForAProcessItCouldNotSeeInto(said)) return true;
    // ```
    if the_merge_kept_it_for_a_process_it_could_not_see_into(said) {
        return true;
    }
    // What: whether one of the records this repository holds of kept worktrees names one of the two sentences a
    //       process the kernel hides is described by.
    // Why:  a landed removal the service kept says its reason there and nowhere on the merge's own line, so this is the
    //       second place the product says the same decision, and the only other reason to keep a worktree is refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return recorded.some((text) => KEPT_FOR_A_PROCESS_IT_COULD_NOT_SEE.some((part) => text.includes(part)));
    // ```
    return recorded.iter().any(|text| {
        return KEPT_FOR_A_PROCESS_IT_COULD_NOT_SEE
            .iter()
            .any(|part| return text.contains(part));
    });
}

/// The line a landing merge prints when it hands a landed worktree's removal to the commit service,
/// built the way `worktree_landed_sweep_notice.rs` builds its `handed_over` line,
/// with this control's own paths,
/// and holding no reason why the worktree would stand.
/// Why:
///  This is the reading two whole runs of 2026-12-08 met:
///  the merge's own answer about a handed-over removal,
///  which names where the outcome is read and never why the worktree stayed.
const THE_LINE_A_MERGE_HANDS_A_REMOVAL_OVER_WITH: &str = "monochromatic-git-policy-cli: handed the removal of the worktree /a-fixture/linked to the commit service, though its branch refs/heads/feature is now on main: removing it is Git's own reading of every tracked file there, and no merge waits for that. The branch stays. What became of it is the record /a-fixture/repo/.git/monochromatic-git-policy-cli/work carries the record subvolume-delete-3efd90824bb0468ca1c0431224bcaa03f52d2c40-958552f9ff61507f: `done` under it means the worktree is gone, and `failed` means it was kept, with the reason on your next command's standard error. If nothing there is yours and you want it gone now, `git worktree remove -- /a-fixture/linked` removes it.";

/// The words a repository's record holds when a service kept the worktree for a process of this account whose working
/// folder the kernel refuses,
/// which `worktree_process_inside_answers.rs` writes for its `Unreadable` arm,
/// and which a whole run of 2026-12-08 recorded.
/// Why:
///  This is the one reason this control accepts a kept worktree for,
///  and a record holding it proves the product decided the state nothing of the repository decided.
const THE_REASON_A_RECORD_HOLDS_FOR_A_PROCESS_THE_KERNEL_HIDES: &str = "process 4242 names a path in it on its command line; `ps --pid 4242 --format lstart=,args=` shows its program and when it started to a person";

/// The words a repository's record holds when a service kept the worktree for a process that really works in it,
/// which `worktree_process_inside_answers.rs` writes for its `Inside` arm,
/// and which is a reason this control must still refuse.
/// Why:
///  The table of processes a whole run shares holds every other control's children,
///  so a process really working in the worktree is the repository's own answer and this control's failure.
const THE_REASON_A_RECORD_HOLDS_FOR_A_PROCESS_WORKING_THERE: &str = "process 4242 is working in it; `ps --pid 4242 --format lstart=,args=` shows its program and when it started to a person";

/// What:
///  The decision over the texts a kept worktree's reason stands in,
///  fed the reading a whole run really met,
///  the same record with another keep reason,
///  and no record at all.
/// Why:
///   Two whole runs of 2026-12-08 were red on a worktree the service kept for a process the kernel hides,
///  because the merge's own standard error held the hand-over line and the reason stood in the repository's record.
///  The three readings are handed to the decision here,
///  with no repository and no process of the machine behind them,
///  so the answer this control must give is shown whatever the machine's process table holds.
#[test]
fn a_kept_reason_is_accepted_only_for_a_process_the_kernel_hides() {
    // What: the reason a product's record holds for a process whose working folder the kernel refuses.
    // Why:  a real whole run recorded this sentence, and this control accepts it wherever it stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded: string[] = [THE_REASON_A_RECORD_HOLDS_FOR_A_PROCESS_THE_KERNEL_HIDES];
    // ```
    let recorded: Vec<String> = vec![String::from(
        THE_REASON_A_RECORD_HOLDS_FOR_A_PROCESS_THE_KERNEL_HIDES,
    )];
    // What: the decision over the merge's hand-over line and that record.
    // Why:  this is the reading two whole runs of 2026-12-08 met, and the state the product decided is accepted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(theKeptReasonNamesAProcessTheKernelHides(THE_LINE_A_MERGE_HANDS_A_REMOVAL_OVER_WITH, recorded));
    // ```
    assert!(
        the_kept_reason_names_a_process_the_kernel_hides(
            THE_LINE_A_MERGE_HANDS_A_REMOVAL_OVER_WITH,
            recorded.as_slice()
        ),
        "the reason a record holds for a process the kernel hides is the decision this control accepts, read from the record: {recorded:?}"
    );
    // What: the same record with the reason a service gives for a process that really works in the worktree.
    // Why:  that state is the repository's own answer, and a control that took it would pass a removal nobody should make.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const another: string[] = [THE_REASON_A_RECORD_HOLDS_FOR_A_PROCESS_WORKING_THERE];
    // ```
    let another: Vec<String> = vec![String::from(
        THE_REASON_A_RECORD_HOLDS_FOR_A_PROCESS_WORKING_THERE,
    )];
    // What: the decision over the same hand-over line and that record.
    // Why:  no part of the accepted constant stands in it, so the control refuses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!theKeptReasonNamesAProcessTheKernelHides(THE_LINE_A_MERGE_HANDS_A_REMOVAL_OVER_WITH, another));
    // ```
    assert!(
        !the_kept_reason_names_a_process_the_kernel_hides(
            THE_LINE_A_MERGE_HANDS_A_REMOVAL_OVER_WITH,
            another.as_slice()
        ),
        "a worktree kept for a process really working in it keeps failing this control: {another:?}"
    );
    // What: no record at all.
    // Why:  a hand-over that recorded nothing proves nothing about the worktree, so the control refuses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const none: string[] = [];
    // ```
    let none: Vec<String> = Vec::new();
    // What: the decision over the same hand-over line and no record.
    // Why:  the merge's line names no reason, so nothing proves the worktree may stay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!theKeptReasonNamesAProcessTheKernelHides(THE_LINE_A_MERGE_HANDS_A_REMOVAL_OVER_WITH, none));
    // ```
    assert!(
        !the_kept_reason_names_a_process_the_kernel_hides(
            THE_LINE_A_MERGE_HANDS_A_REMOVAL_OVER_WITH,
            none.as_slice()
        ),
        "a hand-over that recorded nothing is refused, because nothing proves the worktree may stay"
    );
}

/// What one fixture holds:
///  the repository the commands run in,
/// and the linked worktree whose commit is held.
struct HeldScene {
    /// The fixture whose wrapper link every command starts.
    fixture: Fixture,
    /// The main checkout every command runs in.
    repo: PathBuf,
    /// The linked worktree the held commit belongs to.
    linked: PathBuf,
    /// The common Git directory of the repository.
    common: PathBuf,
    /// The commit no branch names.
    held: String,
}

impl HeldScene {
    /// The name the commit is kept on.
    fn kept_name(&self) -> String {
        return format!("refs/cli-git/kept/{SEQ}");
    }

    /// The name beside it,
    /// written when the first cannot be.
    fn rescue_name(&self) -> String {
        return format!("refs/cli-git/kept/{SEQ}-rescue");
    }

    /// Plant the lock file an update of `name` refused,
    /// as a killed or a concurrent Git leaves it.
    fn plant_lock(
        &self,
        name: &str,
    ) {
        let lock: PathBuf = self.common.join(format!("{name}.lock"));
        std::fs::create_dir_all(lock.parent().expect("the directory of the lock"))
            .expect("the lock's directory");
        std::fs::write(lock.as_path(), b"").expect("the lock file");
    }

    /// What real Git's own maintenance says about the commit:
    /// its type,
    /// or nothing when no object holds it any more.
    fn object_type_after_maintenance(&self) -> String {
        git(&self.fixture, self.repo.as_path(), &["gc", "--prune=now"]);
        let asked: Observed = run_direct(
            &self.fixture,
            self.repo.as_path(),
            &["cat-file", "-t", self.held.as_str()],
        );
        return String::from_utf8_lossy(asked.stdout.as_slice())
            .trim()
            .to_string();
    }

    /// Every reference of the common Git directory that names the held commit.
    fn holders(&self) -> String {
        return git_said(
            &self.fixture,
            &self.repo,
            &[
                "for-each-ref",
                "--contains",
                self.held.as_str(),
                "--format=%(refname)",
            ],
        )
        .trim()
        .to_string();
    }
}

/// A repository,
/// a linked worktree of its own branch with the file the held commit changed,
/// and the record of the hold the wrapper's own hold writes:
/// the state a commit that met a reference lock leaves in that worktree.
fn a_held_commit(label: &str) -> HeldScene {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = fixture.root.join("repo");
    let linked: PathBuf = fixture.root.join("linked");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        &fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(&fixture, repo.as_path(), &["add", "--", "base.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let linked_text: String = linked.display().to_string();
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked_text.as_str(),
            "-b",
            BRANCH,
        ],
    );
    std::fs::write(linked.join(EDITED), b"the edit\n").expect("the edit");
    git(&fixture, linked.as_path(), &["add", "--", EDITED]);
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--message=the held edit"],
    );
    let held: String = git_said(&fixture, &linked, &["rev-parse", "HEAD"])
        .trim()
        .to_string();
    // The reference lock refused the branch write, so the branch still names the commit before it, and no reflog names the
    //  commit either: it was never on the branch, so the worktree's own reference is the only thing holding it.
    git(
        &fixture,
        linked.as_path(),
        &["reset", "--hard", "--quiet", "HEAD~1"],
    );
    git(
        &fixture,
        repo.as_path(),
        &["reflog", "expire", "--expire=now", "--all"],
    );
    git(
        &fixture,
        linked.as_path(),
        &[
            "update-ref",
            "--no-deref",
            format!("refs/worktree/cli-git-service/{SEQ}").as_str(),
            held.as_str(),
        ],
    );
    let common: PathBuf = repo.join(".git");
    let worktree_git_dir: PathBuf = common.join("worktrees/linked");
    let record: Held = Held {
        seq: SEQ,
        journal: fixture.root.join("journal"),
        repository: linked.clone(),
        common_dir: common.clone(),
        git_dir: worktree_git_dir.clone(),
        reference: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(
            format!("refs/heads/{BRANCH}").as_str(),
        ),
        old: git_said(&fixture, &linked, &["rev-parse", "HEAD"])
            .trim()
            .to_string(),
        new: held.clone(),
        commits: vec![held.clone()],
        index: worktree_git_dir.join("index"),
        reflog: b"commit: the held edit".to_vec(),
        locks: vec![common.join(format!("refs/heads/{BRANCH}.lock"))],
        created: String::from("2026-01-01T00:00:00+00:00"),
    };
    write(worktree_git_dir.as_path(), &record).expect("the record of the hold");
    return HeldScene {
        fixture,
        repo,
        linked,
        common,
        held,
    };
}

/// What:
///  Whether the file at `path` is the record of a whole-worktree removal,
///  which is the only kind this wait is about.
/// Why:
///   A trash's record and a leaving's carry the same kind and the same file-name prefix,
///  and a wait that counted one of those as this hand-over's would say the removal had run
///  when nothing of this worktree had been touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheRemoval = (path) => decode(readFileSync(path)).ref === WORKTREE_REMOVAL_REFERENCE
/// ```
fn is_the_removal_of_a_whole_worktree(path: &Path) -> bool {
    return std::fs::read_to_string(path)
        .ok()
        .and_then(|text| {
            return WorkItem::decode(text.as_str()).ok();
        })
        .is_some_and(|item| {
            return item.branch_ref == WORKTREE_REMOVAL_REFERENCE;
        });
}

/// What the hand-over came to at one reading of its queue.
/// Why:
///   A wait has different work for each:
///  a running hand-over is waited for,
///  and a state that will never move is what makes the wait ask again
///  and,
/// if it is asked again and still does not move,
/// stop and say why.
enum TheHandover {
    /// A removal's record stands in a folder a claim waits in or works from.
    InFlight,
    /// A removal's record settled in `done`.
    Finished,
    /// A removal's record settled in `failed`,
    /// so the service decided to keep the worktree.
    Kept,
    /// No record of a whole-worktree removal is in the queue.
    NoRecord,
}

/// What:
///  Where the queue of a repository holds the records of a whole-worktree removal at one moment,
///  with the names of those records in each folder.
/// Why:
///   The hand-over's whole progress is these five folders,
///  and a wait that ended late has to say which of them the record was in when it gave up,
///  in words that tell a record never written from one settled and a worktree left standing.
///  The folders are read in the order a record moves through them,
///  so a record a claim moves forward during the reading lands in a folder the reading has not read yet:
///  that order is why one reading can decide (`A_RECORD_IN_FLIGHT_FOLDERS`
///  in `binary_support_observation_waiting_for_the_after_commit_work.rs`).
struct WhereTheRecordStands {
    /// The records waiting for the service's claim.
    pending: Vec<String>,
    /// The records a claim is recovering.
    recovering: Vec<String>,
    /// The records a service claimed.
    claimed: Vec<String>,
    /// The removals that finished.
    done: Vec<String>,
    /// The removals that were kept.
    failed: Vec<String>,
}

impl WhereTheRecordStands {
    /// What:
    ///  Read the queue of `work`,
    ///  keeping only the records of a whole-worktree removal.
    /// Why:
    ///   The same queue holds a push's records and a maintenance's,
    ///  and a reader counting those as this hand-over's would say the removal had not run.
    fn of(work: &Path) -> WhereTheRecordStands {
        let names_in = |state: &str| -> Vec<String> {
            let mut names: Vec<String> = std::fs::read_dir(work.join(state))
                .map(|listing| {
                    return listing
                        .flatten()
                        .map(|entry| {
                            return entry.path();
                        })
                        .filter(|path| {
                            return path.file_name().is_some_and(|name| {
                                return name.to_string_lossy().starts_with(RECORD_KIND);
                            }) && is_the_removal_of_a_whole_worktree(path);
                        })
                        .filter_map(|path| {
                            return path.file_name().map(|name| {
                                return name.to_string_lossy().into_owned();
                            });
                        })
                        .collect();
                })
                .unwrap_or_default();
            names.sort();
            return names;
        };
        return WhereTheRecordStands {
            pending: names_in(PENDING),
            recovering: names_in(RECOVERING),
            claimed: names_in(CLAIMED),
            done: names_in(DONE),
            failed: names_in(FAILED),
        };
    }

    /// What the hand-over came to at this reading.
    /// Why:
    ///   A wait acts on three states and only these:
    ///  a record a claim is waiting for or working on,
    ///  a removal that finished,
    ///  and a removal that was kept,
    ///  and what none of them holds says the sweep wrote no record at all.
    fn came_to(&self) -> TheHandover {
        if !self.done.is_empty() {
            return TheHandover::Finished;
        }
        if !self.failed.is_empty() {
            return TheHandover::Kept;
        }
        if !self.pending.is_empty() || !self.recovering.is_empty() || !self.claimed.is_empty() {
            return TheHandover::InFlight;
        }
        return TheHandover::NoRecord;
    }

    /// Whether a removal's record reached the folder a claim settles into.
    fn settled(&self) -> bool {
        return !self.done.is_empty() || !self.failed.is_empty();
    }

    /// Whether the queue holds a removal's record at all.
    fn any(&self) -> bool {
        return !self.pending.is_empty()
            || !self.recovering.is_empty()
            || !self.claimed.is_empty()
            || self.settled();
    }

    /// The five folders with the removal's records each holds,
    /// in the order a record moves through them.
    fn said(&self) -> String {
        return format!(
            "pending={:?} recovering={:?} claimed={:?} done={:?} failed={:?}",
            self.pending, self.recovering, self.claimed, self.done, self.failed
        );
    }
}

/// What:
///  What one wait for a handed-over removal saw,
///  with the moment each step of the hand-over happened:
///  the record leaving `pending`,
///  the record settling,
///  the worktree going,
///  and its registration following.
/// Why:
///   A wait that ended near its bound,
///  or at it,
///  says which step took that time only if it measured the steps;
///  a failure that names the queue alone says where the record stood and never when it got there.
///  The line is a measurement of the control's own,
///  so it goes to the control's own error stream,
///  and every line it prints is a step that happened.
struct HandoverSteps {
    /// The moment the merge returned.
    began: std::time::Instant,
    /// How many looks the wait took.
    looks: usize,
    /// The words of the last look,
    /// so a line prints only when the state moved.
    last: String,
    /// Whether an earlier look found the record still waiting in `pending`.
    saw_pending: bool,
    /// When the removal's record left `pending`.
    left_pending: Option<u128>,
    /// When the removal's record reached `done` or `failed`.
    settled: Option<u128>,
    /// When the worktree went.
    worktree_gone: Option<u128>,
    /// When the worktree's registration went.
    registration_gone: Option<u128>,
    /// The line the merge printed when its wake failed,
    /// if it printed one.
    wake_failed: Option<String>,
    /// What the sweep said it did with the worktree,
    /// which is the merge's own answer and the only word that says whether a record will ever exist.
    route: Option<String>,
}

impl HandoverSteps {
    /// What:
    ///  Begin measuring at the moment the merge returned,
    ///  keeping the merge's own warning when its wake failed.
    /// Why:
    ///   A hand-over that was recorded and not woken is the one state where nothing will ever claim the record,
    ///  and the merge's warning is the only word that says so,
    ///  so the trace keeps it beside the queue's own progress.
    fn beginning_at_the_merge(
        said: &str,
        command_took: u128,
    ) -> HandoverSteps {
        let wake_failed: Option<String> = said
            .lines()
            .find(|line| {
                return line.contains("recorded and not woken");
            })
            .map(|line| {
                return line.trim().to_string();
            });
        // What the sweep did with the candidate, which is the line that says whether there is a record to wait for at all,
        // and every line the merge printed about looking at no worktree, because those words say why no record exists.
        // The three families are the ones `landed_sweep_lines` writes about a worktree it removed, left or handed over:
        // a search for words the sweep never prints found nothing and told a reader the merge had said nothing (issue 6345).
        let route: Option<String> = said
            .lines()
            .find(|line| {
                return line.contains("handed the removal of the worktree")
                    || line.contains("removed the worktree")
                    || (line.starts_with(PROGRAM_PREFIX) && line.contains(LEFT_IN_PLACE));
            })
            .or_else(|| {
                return said.lines().find(|line| {
                    return line.contains("no landed worktree was looked at after this merge");
                });
            })
            .map(|line| {
                return line.trim().to_string();
            });
        eprintln!(
            "[handed-over-removal] the merge took {command_took} ms and {}: {}",
            match wake_failed {
                Some(_) => "its own line says the removal was recorded and not woken",
                None => "it printed no line saying the removal was not woken",
            },
            wake_failed.as_deref().unwrap_or("")
        );
        eprintln!(
            "[handed-over-removal] what the sweep said it did: {}",
            route.as_deref().unwrap_or("(no line about a worktree)")
        );
        return HandoverSteps {
            began: std::time::Instant::now(),
            looks: 0,
            last: String::new(),
            saw_pending: false,
            left_pending: None,
            settled: None,
            worktree_gone: None,
            registration_gone: None,
            wake_failed,
            route,
        };
    }

    /// What:
    ///  The reason a hand-over that will never happen is named by,
    ///  when the merge's own line says it kept the worktree,
    ///  and nothing when the merge left it to a removal.
    /// Why:
    ///   A merge that decided the worktree stays wrote no record and no later command will write one,
    ///  so a wait that spends its bound on that queue reports an empty queue
    ///  when the merge had already said what kept the worktree and why (issue 6345,
    ///  whose whole run of 2026-12-08 met exactly that).
    ///  Naming the merge's own line at the first reading turns that red into what the person has to act on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const decided = steps.decidedAgainstTheRemoval(); // 'the merge decided the worktree stays ...: <its line>' | undefined
    /// ```
    fn decided_against_the_removal(&self) -> Option<String> {
        let line: &String = self.route.as_ref()?;
        if !line.contains(LEFT_IN_PLACE) {
            return None;
        }
        // What: `Some(format!(...))` wraps the sentence naming the merge's own line in the present variant of `Option`.
        // Why:  the caller fails with this sentence, so the queue's emptiness is never the only word a reader gets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `the merge decided the worktree stays ...: ${line}`;
        // ```
        return Some(format!(
            "no record of a removal was ever going to be written, and the merge's own line says why: {line}"
        ));
    }

    /// What:
    ///  Take one reading of the queue,
    ///  the worktree and its registration,
    ///  and print the state when it differs from the last look's.
    /// Why:
    ///   The wait looks every `HANDOVER_STEP` for up to the bound it is given,
    ///  and printing the same state six thousand times hides the one line that moved.
    fn look(
        &mut self,
        records: &WhereTheRecordStands,
        linked_there: bool,
        registration_there: bool,
    ) {
        self.looks += 1;
        let now: u128 = self.began.elapsed().as_millis();
        // A record never written leaves no moment, so a look that finds `pending` empty counts only when the queue
        // holds the record in a folder a claim moved it to, or an earlier look saw it waiting.
        if !records.pending.is_empty() {
            self.saw_pending = true;
        } else if self.left_pending.is_none() && (self.saw_pending || records.any()) {
            self.left_pending = Some(now);
        }
        if self.settled.is_none() && records.settled() {
            self.settled = Some(now);
        }
        if self.worktree_gone.is_none() && !linked_there {
            self.worktree_gone = Some(now);
        }
        if self.registration_gone.is_none() && !registration_there {
            self.registration_gone = Some(now);
        }
        let words: String = format!(
            "worktree={} registration={} {}",
            match linked_there {
                true => "still there",
                false => "gone",
            },
            match registration_there {
                true => "still stands",
                false => "gone",
            },
            records.said()
        );
        if words != self.last {
            eprintln!("[handed-over-removal] +{now} ms: {words}");
            self.last = words;
        }
    }

    /// What:
    ///  The one line that says how long the hand-over took and what each step of it took.
    /// Why:
    ///   A reader of a whole run compares this line across the controls that ran,
    ///  so the slow step is the one with the number,
    ///  never the whole.
    fn finished(&self) -> String {
        return format!(
            "[handed-over-removal] the hand-over {} after {} ms and {} looks: record left pending at {}, settled at {}, worktree gone at {}, registration gone at {}, the wake {}, and what the sweep said it did: {}",
            match self.worktree_gone.is_some() && self.registration_gone.is_some() {
                true => "finished",
                false => "did not finish",
            },
            self.began.elapsed().as_millis(),
            self.looks,
            millis_or_never(self.left_pending),
            millis_or_never(self.settled),
            millis_or_never(self.worktree_gone),
            millis_or_never(self.registration_gone),
            match self.wake_failed.as_ref() {
                Some(line) => format!("failed and the merge said so ({line})"),
                None => String::from("landed, as the merge printed no warning"),
            },
            self.route_said()
        );
    }

    /// What:
    ///  The merge's own line about the worktree,
    ///  or the words that it printed none,
    ///  for the trace's last line.
    /// Why:
    ///   A reader of a failing whole run needs the line the merge printed in the failure itself,
    ///  and not only in the error stream around it,
    ///  because the trace this file's failure carries is what a person reads first (issue 6345).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const route = steps.route ?? '(no line about a worktree)';
    /// ```
    fn route_said(&self) -> String {
        return match self.route.as_ref() {
            Some(line) => line.clone(),
            None => String::from("(no line about a worktree)"),
        };
    }
}

/// A step's moment in the wait,
/// in milliseconds after the merge returned,
/// or that it never happened.
fn millis_or_never(moment: Option<u128>) -> String {
    return match moment {
        Some(millis) => format!("+{millis} ms"),
        None => String::from("never"),
    };
}

/// What:
///  Wait,
/// bounded,
/// for the worktree whose landed branch a merge handed to the commit service to go,
/// and for its registration to go with it.
/// Why:
///   The merge records that removal and returns
///  (`SPEC.md`,
///  "A worktree whose branch a merge landed is removed by those same routes"),
///  so the worktree stands until the service runs Git there,
///  and the sweep's own line says as much
///  (`done` under the record means the worktree is gone).
///  Reading the worktree right after the merge is therefore reading a state the merge is allowed to leave
///  (issue 6345).
///  Git deletes the worktree's files and then its registration
///  (`builtin/worktree.c`,
/// `remove_worktree`),
///  so the worktree is gone before the registration is,
///  and a wait for the directory alone lets the next assertion read the moment between the two.
///  A worktree that stays is the product's own answer,
///  and what the queue and the repository say about it is what a failure names,
///  so a failure says whether no record was ever written,
/// whether the record settled and left the files,
///  or whether the service wrote a reason for keeping it.
///  The wait reads the record on its own pause,
///  so a record that settled is a state it names at once,
///  and never one it spends the bound on,
///  and a record still in flight is waited for to the bound:
///  both end in the same failure,
///  and the end that names it says which one.
///  The bound is a parameter because a control that stages a slow hand-over waits a short one,
///  so the state the wait names is read in a second instead of a minute;
///  every control of a real hand-over passes `HANDOVER_PATIENCE`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForTheHandedOverRemoval(scene, sweepLine, patience); // throws with the reason when the worktree stays
/// ```
fn the_handed_over_removal_finishes(
    scene: &HeldScene,
    said: &str,
    command_took: u128,
    patience: std::time::Duration,
) -> Result<(), String> {
    let registration: PathBuf = scene.common.join(LINKED_REGISTRATION);
    let work: PathBuf = work_directory(scene.common.as_path());
    let mut steps: HandoverSteps = HandoverSteps::beginning_at_the_merge(said, command_took);
    // A merge that kept the worktree wrote no record and nothing will write one later, so the first reading fails with the
    // line the merge printed rather than with an empty queue after the bound (issue 6345).
    if let Some(decided) = steps.decided_against_the_removal() {
        // The state this reading met is printed too: the trace a reader of a whole run compares is made of these lines,
        // and a failure that gave up at once printed none of them.
        let records: WhereTheRecordStands = WhereTheRecordStands::of(work.as_path());
        steps.look(&records, scene.linked.exists(), registration.exists());
        let opening: String = format!(
            "the merge decided the worktree stays, so no hand-over was made to wait for and the bound of {patience:?} was never spent"
        );
        return Err(the_handover_did_not_finish(
            scene,
            said,
            &steps,
            opening.as_str(),
            decided.as_str(),
        ));
    }
    let mut read_nothing: bool = false;
    while steps.began.elapsed() < patience {
        if !scene.linked.exists() && !registration.exists() {
            let records: WhereTheRecordStands = WhereTheRecordStands::of(work.as_path());
            steps.look(&records, false, false);
            eprintln!("{}", steps.finished());
            return Ok(());
        }
        let records: WhereTheRecordStands = WhereTheRecordStands::of(work.as_path());
        steps.look(&records, scene.linked.exists(), registration.exists());
        // What the record says now is what a failure names, and a record that settled moves nothing again:
        // the service settles a claim once, so waiting out the bound on one says nothing a reader lacks.
        let settled: Option<String> = match records.came_to() {
            TheHandover::InFlight => {
                read_nothing = false;
                None
            }
            // A record moving between two folders of one reading is missed by that reading, so a second reading has to
            // agree before the queue is said to hold no record of a removal.
            TheHandover::NoRecord => match read_nothing {
                true => Some(String::from("no record of a removal was ever written")),
                false => {
                    read_nothing = true;
                    None
                }
            },
            TheHandover::Finished => Some(String::from(
                "the record of the removal settled in `done` and the worktree still stands",
            )),
            TheHandover::Kept => Some(String::from(
                "the record of the removal settled in `failed`, so the service kept the worktree",
            )),
        };
        if let Some(why) = settled {
            let opening: String =
                format!("the hand-over the merge made did not finish within {patience:?}");
            return Err(the_handover_did_not_finish(
                scene,
                said,
                &steps,
                opening.as_str(),
                why.as_str(),
            ));
        }
        std::thread::sleep(HANDOVER_STEP);
    }
    let why: String = format!(
        "the record of the removal was still in flight when the bound of {patience:?} passed"
    );
    let opening: String =
        format!("the hand-over the merge made did not finish within {patience:?}");
    return Err(the_handover_did_not_finish(
        scene,
        said,
        &steps,
        opening.as_str(),
        why.as_str(),
    ));
}

/// What:
///  The sentence a hand-over that did not finish fails with,
///  with the state the wait read when it gave up.
/// Why:
///   The queue's five folders,
///  the repository's kept-worktree notices,
///  every moment of the hand-over this wait measured,
///  the service's own log and the merge's own words are what name the step,
///  and a reader of a whole run reads them without a console that captured the service's stream
///  (issue 6345,
///  and the section "What the next occurrence must capture" of cause N of
///  `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theHandoverDidNotFinish(scene, mergeLine, steps, opening, why); // the failure's whole sentence
/// ```
fn the_handover_did_not_finish(
    scene: &HeldScene,
    said: &str,
    steps: &HandoverSteps,
    opening: &str,
    why: &str,
) -> String {
    let registration: PathBuf = scene.common.join(LINKED_REGISTRATION);
    let notices: Vec<String> = match std::fs::read_dir(
        git_policy_cli::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_notice_directory(
            scene.common.as_path(),
        )
        .as_path(),
    ) {
        Ok(listing) => listing
            .flatten()
            .filter_map(|entry| {
                return std::fs::read_to_string(entry.path()).ok();
            })
            .collect(),
        Err(_unreadable) => Vec::new(),
    };
    let state: &str = match scene.linked.exists() {
        true => "still there",
        false => "gone",
    };
    let steps_said: String = steps.finished();
    eprintln!("{steps_said}");
    // The service's own words are the only record of what it did with the record, and a panic removes the fixture they
    // were written beside, so a failure carries them.
    let service_said: String = service_log(scene.fixture.root.as_path());
    return format!(
        "{opening}: {why}; the worktree {} is {state}, its registration {}, and the queue says {}; what this repository recorded about keeping it is {notices:?}. {steps_said}. {service_said}. What the merge said: {said}",
        scene.linked.display(),
        match registration.exists() {
            true => "still stands",
            false => "is gone",
        },
        what_the_queue_says(work_directory(scene.common.as_path()).as_path())
    );
}

/// What:
///  What the repository's work queue says about the removal the merge handed over,
///  in words that tell a record never written from one that settled and left the worktree standing.
/// Why:
///   The merge's line promises that `failed` means the worktree was kept with the reason on the next command,
///  and a reader of a failed control needs to know which of those two states it met beyond the raw listing:
/// an empty queue is a hand-over that wrote nothing,
///  and `done` with the worktree standing is a removal that reported itself finished without removing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = whatTheQueueSays(workDir(scene.common));
/// ```
fn what_the_queue_says(work: &Path) -> String {
    let listing: String = work_listing(work);
    // Only a removal's record, because a queue holding a push or a maintenance record is not one of these states,
    // and the control's scene must not read the one as the other.
    let counted: usize = [PENDING, RECOVERING, CLAIMED, DONE, FAILED]
        .iter()
        .map(|state| {
            return std::fs::read_dir(work.join(state))
                .map(|entries| {
                    return entries
                        .flatten()
                        .filter(|entry| {
                            return entry.file_name().to_string_lossy().starts_with(RECORD_KIND);
                        })
                        .count();
                })
                .unwrap_or(0);
        })
        .sum();
    return match counted {
        0 => format!("no record of a removal was ever written ({listing})"),
        _ => format!("the record of the removal stands as {listing}"),
    };
}

/// What:
///  The same held state in a repository where the merge lands the linked worktree's branch,
///  which is what hands that worktree to the automatic removal after the merge.
/// Why:
///   The held commit lives in the worktree's own Git directory and on its per-worktree reference,
///  and the removal of a landed worktree deletes both,
///  so only a merge that lands the branch and a maintenance run after it show whether the commit survives
///  (the owner's rule "never discard user data").
///  The branch holds a commit of its own,
///  because a branch that has never moved is not one a merge landed,
///  and main holds one too,
///  so the merge is a merge and not a fast-forward.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = aHeldCommitAMergeLands('binary-removal-held-landed-sweep');
/// const ran = await wrapped(['merge', '--no-edit', BRANCH]);
/// ```
fn a_held_commit_a_merge_lands(label: &str) -> HeldScene {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = fixture.root.join("repo");
    let linked: PathBuf = fixture.root.join("linked");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        &fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(&fixture, repo.as_path(), &["add", "--", "base.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let linked_text: String = linked.display().to_string();
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked_text.as_str(),
            "-b",
            BRANCH,
        ],
    );
    // The record a `git worktree add` of this program leaves, which is what lets the sweep remove it by itself.
    record(repo.join(".git").as_path(), linked.as_path())
        .expect("the record of a worktree this program made");
    std::fs::write(linked.join(LANDED), b"the landed work\n").expect("the landed edit");
    git(&fixture, linked.as_path(), &["add", "--", LANDED]);
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--message=the landed work"],
    );
    // The held commit: a child of the branch's own commit that no branch names, held only by the per-worktree
    //  reference and by the record beside it, exactly as a commit that met a reference lock leaves it.
    let tree: String = git_said(&fixture, &linked, &["rev-parse", "HEAD^{tree}"]);
    let held: String = git_said(
        &fixture,
        &linked,
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            "HEAD",
            "-m",
            "the held edit",
        ],
    );
    git(
        &fixture,
        linked.as_path(),
        &[
            "update-ref",
            "--no-deref",
            format!("refs/worktree/cli-git-service/{SEQ}").as_str(),
            held.as_str(),
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["reflog", "expire", "--expire=now", "--all"],
    );
    let common: PathBuf = repo.join(".git");
    let worktree_git_dir: PathBuf = common.join(LINKED_REGISTRATION);
    let record_of_the_hold: Held = Held {
        seq: SEQ,
        journal: fixture.root.join("journal"),
        repository: linked.clone(),
        common_dir: common.clone(),
        git_dir: worktree_git_dir.clone(),
        reference: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text(
            format!("refs/heads/{BRANCH}").as_str(),
        ),
        old: git_said(&fixture, &linked, &["rev-parse", "HEAD"])
            .trim()
            .to_string(),
        new: held.clone(),
        commits: vec![held.clone()],
        index: worktree_git_dir.join("index"),
        reflog: b"commit: the held edit".to_vec(),
        locks: vec![common.join(format!("refs/heads/{BRANCH}.lock"))],
        created: String::from("2026-01-01T00:00:00+00:00"),
    };
    write(worktree_git_dir.as_path(), &record_of_the_hold).expect("the record of the hold");
    // Meanwhile main moves on its own, so the merge is a merge and the commit it lands is the linked worktree's.
    std::fs::write(repo.join("main.txt"), b"the main work\n").expect("the main work");
    git(&fixture, repo.as_path(), &["add", "--", "main.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=the main work"],
    );
    return HeldScene {
        fixture,
        repo,
        linked,
        common,
        held,
    };
}

/// What:
///  `git worktree prune` after a person deleted the checkout keeps the held commit,
///  which the registration and the per-worktree reference were the only holders of.
/// Why:
///  The question about the kept reference and its write ran Git in the deleted checkout,
///  which Git cannot start in,
///  so the wrapper warned and handed the prune to Git:
///  the record,
/// the per-worktree reference and,
/// with real Git's own maintenance,
/// the commit went
///  (a review of `ee545033ad`,
///  finding 1).
/// What:
///  A notice a commit service left about a removal that waits is printed by the next command,
///  once.
/// Why:
///  A service that cannot see every program has no person in front of it,
///  and these words are all the person hears where no other service comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(['status']).stderr).toContain(words);
/// expect(run(['status']).stderr).not.toContain(words);
/// ```
#[test]
fn a_command_prints_the_notice_of_a_removal_that_waits_once() {
    let scene: HeldScene = a_held_commit("binary-waiting-removal-notice");
    let directory: PathBuf = scene
        .common
        .join("monochromatic-git-policy-cli/removals-waiting-notices");
    std::fs::create_dir_all(directory.as_path()).expect("the notices' folder");
    // A stand-in for the service's record, in the form `worktree_waiting_removal_notices.rs` writes.
    std::fs::write(
        directory.join("waiting-subvolume-delete-stand-in.txt"),
        b"monochromatic-git-policy-cli removal waits 1\nstand-in words of a removal that waits\n",
    )
    .expect("the notice record");
    let first: Observed = run_wrapped(&scene.fixture, scene.repo.as_path(), &["status", "--short"]);
    assert!(
        stderr_of(&first).contains("stand-in words of a removal that waits"),
        "the person is told: {}",
        stderr_of(&first)
    );
    let second: Observed =
        run_wrapped(&scene.fixture, scene.repo.as_path(), &["status", "--short"]);
    assert!(
        !stderr_of(&second).contains("stand-in words of a removal that waits"),
        "once: {}",
        stderr_of(&second)
    );
}

#[test]
fn a_prune_keeps_the_held_commit_of_a_checkout_that_is_gone() {
    let scene: HeldScene = a_held_commit("binary-removal-held-prune-checkout-gone");
    std::fs::remove_dir_all(scene.linked.as_path()).expect("the checkout a person deleted");
    let ran: Observed = run_wrapped(&scene.fixture, scene.repo.as_path(), &["worktree", "prune"]);
    assert_eq!(ran.code, Some(0), "the prune ran: {}", stderr_of(&ran));
    let said: String = stderr_of(&ran);
    assert!(
        said.contains(scene.kept_name().as_str()),
        "the person is told where the commit is kept: {said}"
    );
    assert!(
        said.contains(BRANCH),
        "the person is told which branch stays where it is: {said}"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", scene.kept_name().as_str()]
        )
        .trim(),
        scene.held,
        "the kept reference names the held commit"
    );
    assert!(
        !scene.common.join("worktrees/linked").exists(),
        "the prune took the registration of the deleted checkout"
    );
    assert_eq!(
        scene.object_type_after_maintenance(),
        "commit",
        "the commit is not lost with the registration"
    );
    remove(&scene.fixture);
}

/// What:
///  A lock standing on the batch's own kept reference keeps the commit on the reference beside it,
///  and the removal the person asked for still finishes.
/// Why:
///  The wrapper reported the failed write and handed the removal to Git,
///  which deleted the worktree's reference and,
/// with real Git's own maintenance,
/// the commit
///  (a review of `ee545033ad`,
///  finding 2).
#[test]
fn a_forced_removal_keeps_the_held_commit_beside_a_locked_kept_reference() {
    let scene: HeldScene = a_held_commit("binary-removal-held-kept-locked");
    scene.plant_lock(scene.kept_name().as_str());
    let linked_text: String = scene.linked.display().to_string();
    let ran: Observed = run_wrapped(
        &scene.fixture,
        scene.repo.as_path(),
        &["worktree", "remove", "--force", linked_text.as_str()],
    );
    assert_eq!(
        ran.code,
        Some(0),
        "the removal the person asked for ran: {}",
        stderr_of(&ran)
    );
    let said: String = stderr_of(&ran);
    assert!(
        said.contains(scene.rescue_name().as_str()),
        "the person is told the reference the commit is kept at: {said}"
    );
    assert!(
        !scene.linked.exists(),
        "Git removed the worktree the person asked to remove"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", scene.rescue_name().as_str()]
        )
        .trim(),
        scene.held,
        "the reference beside the locked one names the held commit"
    );
    assert_eq!(
        scene.object_type_after_maintenance(),
        "commit",
        "the commit is not lost with the worktree"
    );
    assert_eq!(
        scene.holders(),
        scene.rescue_name(),
        "the reference beside the locked one is the one holder left"
    );
    remove(&scene.fixture);
}

/// What:
///  When neither of the two names can be written,
///  the removal does not run:
///  it exits 2,
/// names the commit and the references it tried,
///  says nothing was removed,
///  and gives the lock that stands in the way with the command that removes it.
/// Why:
///  The wrapper reported the failed write and handed the removal to Git anyway,
///  which deleted the only reference that named the commit
///  (a review of `ee545033ad`,
///  finding 2);
///  a command that must stop names what it kept and where.
#[test]
fn a_forced_removal_stops_when_no_reference_can_hold_the_held_commit() {
    let scene: HeldScene = a_held_commit("binary-removal-held-nothing-keeps");
    scene.plant_lock(scene.kept_name().as_str());
    scene.plant_lock(scene.rescue_name().as_str());
    let linked_text: String = scene.linked.display().to_string();
    let ran: Observed = run_wrapped(
        &scene.fixture,
        scene.repo.as_path(),
        &["worktree", "remove", "--force", linked_text.as_str()],
    );
    let said: String = stderr_of(&ran);
    assert_eq!(
        ran.code,
        Some(2),
        "the command that must stop exits 2: {said}"
    );
    assert!(
        said.contains(scene.held.as_str()),
        "the answer names the commit: {said}"
    );
    assert!(
        said.contains(scene.kept_name().as_str()),
        "the answer names the reference tried first: {said}"
    );
    assert!(
        said.contains(scene.rescue_name().as_str()),
        "the answer names the reference tried beside it: {said}"
    );
    assert!(
        said.contains("nothing was removed"),
        "the answer says nothing changed: {said}"
    );
    assert!(
        said.contains(format!("{}.lock", scene.kept_name()).as_str()),
        "the answer names the lock that stands there: {said}"
    );
    assert!(
        said.contains("rm -- "),
        "the answer gives the command that removes a lock nothing holds: {said}"
    );
    assert!(
        scene.linked.is_dir(),
        "Git never ran, so the worktree is where it was"
    );
    assert!(
        scene.common.join("worktrees/linked").is_dir(),
        "the registration the prune would have taken is where it was"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.linked,
            &[
                "for-each-ref",
                "--contains",
                scene.held.as_str(),
                "--format=%(refname)"
            ]
        )
        .trim(),
        format!("refs/worktree/cli-git-service/{SEQ}"),
        "the worktree's own reference still names the commit the answer kept"
    );
    // The person removes the two locks nothing holds and runs the same command again, which is what the answer asks for.
    std::fs::remove_file(scene.common.join(format!("{}.lock", scene.kept_name())))
        .expect("the lock on the batch's kept name");
    std::fs::remove_file(scene.common.join(format!("{}.lock", scene.rescue_name())))
        .expect("the lock on the name beside it");
    let again: Observed = run_wrapped(
        &scene.fixture,
        scene.repo.as_path(),
        &["worktree", "remove", "--force", linked_text.as_str()],
    );
    assert_eq!(
        again.code,
        Some(0),
        "the same command keeps the commit once the locks are gone: {}",
        stderr_of(&again)
    );
    let said_again: String = stderr_of(&again);
    assert!(
        said_again.contains(scene.kept_name().as_str()),
        "the second answer names the reference the commit is kept at: {said_again}"
    );
    assert!(
        !scene.linked.exists(),
        "the removal the person asked for ran the second time"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", scene.kept_name().as_str()]
        )
        .trim(),
        scene.held,
        "the kept reference names the held commit"
    );
    assert_eq!(
        scene.object_type_after_maintenance(),
        "commit",
        "the commit survives the maintenance the answer made room for"
    );
    remove(&scene.fixture);
}

/// What:
///  Merge a branch whose worktree has no matching creation record beside its Git registration.
/// Why:
///  A real ZFS add finishes before the ordinary record writer.
///  Its binding can still exist when this record is absent.
///  The command must say which evidence it lacks and leave the files for the owner.
#[test]
fn a_merge_with_no_creation_marker_keeps_the_linked_worktree_and_names_the_missing_proof() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-landed-without-marker");

    // What: drop just the creation marker in this fixture's registration.
    // Why: leaving the registration and the files intact isolates the decision the merge has to explain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unlink(join(repo, ".git", LINKED_REGISTRATION, ADDED_RECORD_NAME))
    // ```
    let marker: PathBuf = scene.repo.join(".git").join(LINKED_REGISTRATION).join(
        git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::ADDED_RECORD_NAME,
    );
    std::fs::remove_file(marker).expect("the fixture's creation marker");
    let ran: Observed = the_landing_merge(&scene);
    let merge_said: String = stderr_of(&ran);
    assert_eq!(ran.code, Some(0), "{merge_said}");
    settle_service_work(scene.repo.as_path());
    let later: Observed = run_wrapped(&scene.fixture, scene.repo.as_path(), &["status", "--short"]);
    assert_eq!(
        later.code,
        Some(0),
        "the next command ran: {}",
        stderr_of(&later)
    );
    let said: String = stderr_of(&later);
    let line: String =
        the_line_the_merge_kept_it_with(&said).expect("the notice of a kept worktree");
    assert!(
        line.contains("could not verify its creation record"),
        "{line}"
    );
    assert!(line.contains("worktree registration"), "{line}");
    assert!(line.contains("may be yours"), "{line}");
    assert!(line.contains("git worktree remove --"), "{line}");
    assert!(
        line.contains(scene.linked.to_string_lossy().as_ref()),
        "{line}"
    );
    assert!(!line.contains("nothing records"), "{line}");
    assert!(scene.repo.join(LANDED).is_file());
    assert!(scene.linked.join(LANDED).is_file());
    remove(&scene.fixture);
}

/// What:
///  A merge that lands the branch of a worktree holding a commit behind a reference lock keeps that commit
///  on a reference of this repository before the automatic removal deletes the worktree,
///  and the person reads where it is before reading that the worktree went.
/// Why:
///  The sweep the merge wakes removed the landed worktree by one of its own removal routes,
///  which skip what a person's `git worktree remove` does first:
///  the worktree's own record of the hold went,
///  its per-worktree reference went,
///  and so did the commit,
///  which real Git's own maintenance then pruned
///  (Kimi K3.1 Pro's audit of `97aeffe75b`,
///  "Landed sweep drops the only reference to an unmerged held commit").
///  The commit a reference lock holds is the one state where the wrapper's own words say it kept something,
///  so the removal that follows may not take the only reference that names it.
#[test]
fn a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-removal-held-landed-sweep");
    let _said: String = the_landing_merge_control(&scene, HANDOVER_PATIENCE);
    remove(&scene.fixture);
}

/// What:
///  A repository whose linked worktree's branch lands in a merge,
///  and when its `FETCH_HEAD` holds one line from `address` naming a commit nothing else names.
/// Why:
///  A landed worktree is removed when a network remote names its fetched commit and stays when a path on
///  this computer does,
///  so the fixture differs in that address alone.
struct FetchHeadScene {
    /// The throwaway folder and its service.
    fixture: Fixture,
    /// The main checkout the merge runs in.
    repo: PathBuf,
    /// The linked worktree whose branch lands.
    linked: PathBuf,
}

/// What:
///  The scene described by `FetchHeadScene`,
///  with Git 2.56.1's own line shape for the fetched commit.
/// Why:
///  `FETCH_HEAD` is the only name that commit has,
///  so the merge's sweep answers about the address alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = aFetchHeadCommitAMergeLands('label', 'https://example.invalid/owner/repo.git');
/// ```
fn a_fetch_head_commit_a_merge_lands(
    label: &str,
    address: &str,
) -> FetchHeadScene {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = fixture.root.join("repo");
    let linked: PathBuf = fixture.root.join("linked");
    std::fs::create_dir(repo.as_path()).expect("the repository directory");
    git(
        &fixture,
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(repo.join("base.txt"), b"base\n").expect("the base file");
    git(&fixture, repo.as_path(), &["add", "--", "base.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=base"],
    );
    let linked_text: String = linked.display().to_string();
    git(
        &fixture,
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            linked_text.as_str(),
            "-b",
            BRANCH,
        ],
    );
    record(repo.join(".git").as_path(), linked.as_path())
        .expect("the record of a worktree this program made");
    std::fs::write(linked.join(LANDED), b"the landed work\n").expect("the landed edit");
    git(&fixture, linked.as_path(), &["add", "--", LANDED]);
    git(
        &fixture,
        linked.as_path(),
        &["commit", "--quiet", "--message=the landed work"],
    );
    let tree: String = git_said(&fixture, &linked, &["rev-parse", "HEAD^{tree}"]);
    let fetched: String = git_said(
        &fixture,
        &linked,
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            "HEAD",
            "-m",
            "the fetched commit",
        ],
    );
    let common: PathBuf = repo.join(".git");
    let admin: PathBuf = common.join("worktrees/linked");
    let line: String = format!("{fetched}\t\tbranch 'main' of {address}\n");
    std::fs::write(admin.join("FETCH_HEAD").as_path(), line.as_bytes())
        .expect("the fetched head line");
    std::fs::write(repo.join("main.txt"), b"the main work\n").expect("the main work");
    git(&fixture, repo.as_path(), &["add", "--", "main.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=the main work"],
    );
    return FetchHeadScene {
        fixture,
        repo,
        linked,
    };
}

/// What:
///  The merge that lands the scene's branch,
///  the service settling its work,
///  and what the merge and the next command said.
/// Why:
///  The removal happens in the commit service after the merge returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = landAndSettle(scene);
/// ```
fn land_and_settle(scene: &FetchHeadScene) -> String {
    let merged: Observed = observe(
        &mut wrapped_commit(
            &scene.fixture,
            scene.repo.as_path(),
            &[
                "merge",
                "--no-edit",
                "--no-ff",
                "--message=land the feature",
                BRANCH,
            ],
        ),
        b"",
    );
    assert_eq!(merged.code, Some(0), "{}", stderr_of(&merged));
    settle_service_work(scene.repo.as_path());
    let later: Observed = run_wrapped(&scene.fixture, &scene.repo, &["status", "--short"]);
    return format!("{}\n{}", stderr_of(&merged), stderr_of(&later));
}

/// What:
///  Through the built program a landed worktree goes when its `FETCH_HEAD` line came from a network remote.
/// Why:
///  Fetching that commit again costs nothing,
///  so keeping the worktree for it kept it for ever.
#[test]
fn a_landed_worktree_goes_for_a_network_fetched_commit_through_the_executable() {
    let scene: FetchHeadScene = a_fetch_head_commit_a_merge_lands(
        "binary-landed-fetch-network",
        "https://example.invalid/owner/repo.git",
    );
    let said: String = land_and_settle(&scene);
    assert!(
        !scene.linked.exists(),
        "the landed worktree goes for a network fetched commit: {said}"
    );
    remove(&scene.fixture);
}

/// What:
///  Through the built program a landed worktree stays when its `FETCH_HEAD` line came from a folder on this computer.
/// Why:
///  That folder may be gone,
///  so the commit cannot be fetched again.
#[test]
fn a_landed_worktree_stays_for_a_local_fetched_commit_through_the_executable() {
    let scene: FetchHeadScene = a_fetch_head_commit_a_merge_lands(
        "binary-landed-fetch-local",
        "/a/folder/on/this/computer/remote.git",
    );
    let said: String = land_and_settle(&scene);
    assert!(
        scene.linked.exists(),
        "the landed worktree stays for a local fetched commit: {said}"
    );
    remove(&scene.fixture);
}

/// What:
///  The merge that lands the linked worktree's branch,
///  observed without the wait every other observed command makes for the after-commit work.
/// Why:
///   That wait reads the same queue for the same 60 s bound,
/// and it is this round's fix that the hand-over's own wait reads the removal instead:
///  a removal the service was held in made that general wait reach its own bound first,
///  so it failed with its own sentence and the trace of the hand-over's steps was never printed (issue 6345).
///  The after-commit work of this repository is read afterwards anyway,
///  because every later command of the control waits for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ran = observeWithoutWaitingForTheAfterCommitWork(wrappedCommit(fixture, repo, ['merge', '--no-ff', BRANCH]), '');
/// ```
fn the_landing_merge(scene: &HeldScene) -> Observed {
    return observe_without_waiting_for_the_after_commit_work(
        &mut wrapped_commit(
            &scene.fixture,
            scene.repo.as_path(),
            &[
                "merge",
                "--no-edit",
                "--no-ff",
                "--message=land the feature",
                BRANCH,
            ],
        ),
        b"",
    );
}

/// What:
///  The merge of the named control,
///  every reading it takes of the repository before that merge,
///  and every reading it takes after the hand-over finished.
/// Why:
///  A measure that holds the removal still needs the merge and the assertions to be the same ones,
///  so the two controls that read a hand-over,
///  the merge's own and the one that waits a short bound for a slow removal,
///  both call this,
///  and `the_landing_merge` is the one place the merge command is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theLandingMergeControl(scene, patience); // the merge, the wait, and five readings; the merge's own words
/// ```
fn the_landing_merge_control(
    scene: &HeldScene,
    patience: std::time::Duration,
) -> String {
    let branch_tip: String = git_said(
        &scene.fixture,
        &scene.repo,
        &["rev-parse", format!("refs/heads/{BRANCH}").as_str()],
    )
    .trim()
    .to_string();
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", format!("{}^", scene.held).as_str()]
        )
        .trim(),
        branch_tip,
        "the held commit is the child of the commit the branch kept, so the branch did not land it"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.linked,
            &[
                "for-each-ref",
                "--contains",
                scene.held.as_str(),
                "--format=%(refname)"
            ]
        )
        .trim(),
        format!("refs/worktree/cli-git-service/{SEQ}"),
        "the worktree's own reference is the only thing that names the commit the removal would take"
    );
    let began_at_the_command: std::time::Instant = std::time::Instant::now();
    let ran: Observed = the_landing_merge(scene);
    let command_took: u128 = began_at_the_command.elapsed().as_millis();
    let mut said: String = stderr_of(&ran);
    assert_eq!(ran.code, Some(0), "the merge ran: {said}");
    // The merge returned after writing the sweep record, and the service runs the sweep and any removal on its own.
    // The next command of the repository shows what it removed or left, with any kept commit line beside it.
    settle_service_work(scene.repo.as_path());
    let later: Observed = run_wrapped(&scene.fixture, scene.repo.as_path(), &["status", "--short"]);
    assert_eq!(
        later.code,
        Some(0),
        "the next command ran: {}",
        stderr_of(&later)
    );
    said.push('\n');
    said.push_str(&stderr_of(&later));
    assert!(
        said.contains(scene.kept_name().as_str()),
        "the person is told where the commit is kept: {said}"
    );
    // The merge records the removal for the commit service and returns, so the worktree stands until that service has
    // run Git there: the control waits for the outcome the merge named instead of reading the state the merge may
    // leave (issue 6345), and a worktree that stays is the product's own answer, with its words below.
    let waited: Result<(), String> =
        the_handed_over_removal_finishes(scene, said.as_str(), command_took, patience);
    // A process this account cannot see into may be working in the worktree, and the sweep keeps it then:
    // the table of processes a whole run shares holds every other control's children, so that state is the product's own
    // decision and never this control's subject (issue 6345, whose whole run of 2026-12-08 met it: the merge named
    // process 1438965 of this account, and the log says what the process was and never whose it is).
    let kept: bool = match waited {
        Ok(()) => false,
        Err(why) => {
            // What: the records this repository holds of worktrees a removal kept, which is the second place the
            //       product says why a worktree stood.
            // Why:  the merge hands a landed removal to the commit service and returns, so the reason the service kept
            //       the worktree is written there and never on the merge's own line
            //       (`worktree_landed_sweep_notice.rs`, the hand-over line).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const recorded = theRecordsOfKeptWorktrees(scene);
            // ```
            let recorded: Vec<String> = the_records_of_kept_worktrees(scene);
            // What: the same two checks `if kept` makes below, run before the state is accepted: the merge kept the
            //       worktree for the one reason this control accepts, wherever the product said it, and it is still
            //       there with its registration.
            // Why:  a control that accepted a missing worktree here would pass a removal it never saw removed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // assert(theKeptReasonNamesAProcessTheKernelHides(said, recorded), `...: ${why}`);
            // ```
            assert!(
                the_kept_reason_names_a_process_the_kernel_hides(
                    said.as_str(),
                    recorded.as_slice()
                ),
                "the worktree stood and the merge kept it for a reason this control does not accept: {why}"
            );
            assert!(
                scene.linked.exists() && scene.common.join(LINKED_REGISTRATION).exists(),
                "a worktree the merge kept stands with its registration: {said}"
            );
            // What: the line the merge kept the worktree with, when it printed one at all.
            // Why:  a merge that kept the worktree itself says the reason on its own line, and a merge that handed the
            //       removal over printed a line that names no reason.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const mergeLine = theLineTheMergeKeptItWith(said);
            // ```
            let merge_line: Option<String> = the_line_the_merge_kept_it_with(said.as_str());
            // What: where this control read the reason, and the words it read there.
            // Why:  the trace a reader of a whole run compares is made of these lines, and the red runs of 2026-12-08
            //       printed the hand-over line here, which named no reason at all.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [place, reason] = mergeLine !== undefined
            //   ? ["the merge's own standard error", mergeLine]
            //   : ["the record this repository made of the kept worktree", recorded.join(' ')];
            // ```
            let (place, reason): (&str, String) = match merge_line {
                Some(line) => ("the merge's own standard error", line),
                None => (
                    "the record this repository made of the kept worktree",
                    recorded.join(" "),
                ),
            };
            // What: the place and the words the decision above accepted, printed for the reader of a whole run.
            // Why:  a failure says the same in its own sentence, and a passing run prints nothing about a state that
            //       was not its subject unless this line says so.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // eprintln(`[handed-over-removal] the merge kept the worktree, and the reason this control accepted stands in ${place}: ${reason}`);
            // ```
            eprintln!(
                "[handed-over-removal] the merge kept the worktree, and the reason this control accepted stands in {place}: {reason}"
            );
            // Every process the reason names, read while this control still has them: a later reader of a whole run
            // compares these records with those words, and neither says whose a process is.
            eprintln!(
                "[handed-over-removal] the processes the reason names, each with its parent, its start and its command line:"
            );
            for pid in the_process_numbers_named_in(reason.as_str()) {
                eprintln!(
                    "[handed-over-removal] process {pid}: {}",
                    the_record_of_a_process(pid.to_string().as_str()).unwrap_or_else(|| {
                        return String::from("it had gone when this reading asked");
                    })
                );
            }
            true
        }
    };
    // A worktree the merge kept was proved above to stand with its registration, so these two are a handed-over removal's.
    if !kept {
        assert!(
            !scene.linked.exists(),
            "the sweep removed the worktree whose branch landed: {said}"
        );
        assert!(
            !scene.common.join(LINKED_REGISTRATION).exists(),
            "the removal took the worktree's registration: {said}"
        );
    }
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", scene.kept_name().as_str()]
        )
        .trim(),
        scene.held,
        "the kept reference names the held commit"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", format!("refs/heads/{BRANCH}").as_str()]
        )
        .trim(),
        branch_tip,
        "the branch the person has to move by hand stays where the lock left it"
    );
    assert_eq!(
        scene.object_type_after_maintenance(),
        "commit",
        "the commit is not lost with the worktree the merge removed"
    );
    return said;
}

/// What:
///  Write the record of this worktree's removal into the folder a service has settled,
///  which is the state a gate met:
///  the queue holds the record,
///  the worktree stands,
///  and nothing will move.
/// Why:
///  The service settles a record it keeps into `failed` and one it skipped into `done`,
///  and the worktree standing beside it is the state the wait has to read
///  (`worktree_remove_hand_over_service_removal.rs`).
fn a_removal_settled_without_removing_it(scene: &HeldScene) {
    let written: PathBuf = a_removal_record_waiting_for_the_service(scene);
    let name: std::ffi::OsString = written
        .file_name()
        .expect("the record's own name")
        .to_owned();
    let work: PathBuf = work_directory(scene.common.as_path());
    let settled: PathBuf = state_directory(work.as_path(), FAILED);
    std::fs::create_dir_all(settled.as_path()).expect("the folder a record is settled in");
    std::fs::rename(written.as_path(), settled.join(name))
        .expect("the record the service settled without removing the worktree");
}

/// What:
///  Write the product's own record of this worktree's removal into the folder a claim waits in,
///  and answer the path it was written at.
/// Why:
///   A control that means to read what the wait says about a record the service holds writes that record the way the
///  hand-over writes it (`worktree_removal_item`),
///  so the queue's own naming and the service's own claim are the product's,
///  and only the moment the record appeared is the control's.
///  The service claims a record it finds in `pending` when the next command drains that repository's queue,
///  which a commit does (cause N of `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = aRemovalRecordWaitingForTheService(scene); // the file the record was written at
/// ```
fn a_removal_record_waiting_for_the_service(scene: &HeldScene) -> PathBuf {
    let registration: PathBuf = scene.common.join(LINKED_REGISTRATION);
    let item: WorkItem = worktree_removal_item(
        scene.common.as_path(),
        scene.linked.as_path(),
        registration.as_path(),
    );
    let work: PathBuf = work_directory(scene.common.as_path());
    let pending: PathBuf = state_directory(work.as_path(), PENDING);
    std::fs::create_dir_all(pending.as_path()).expect("the folder a record waits in");
    let written: PathBuf = pending.join(item.id());
    std::fs::write(written.as_path(), item.encode()).expect("the record of the removal");
    return written;
}

/// What:
///  A removal whose record settled without removing the worktree fails the wait,
///  and the failure names the record's folder,
///  every moment the wait measured and the service's own log.
/// Why:
///   A settled record is what a service that kept or skipped a removal leaves
///  (issues 6353,
///  6354 and 6355),
///  and nothing in the queue moves after it,
///  so the control must fail and never pass,
///  and its sentence must name the step a reader of a whole run needs.
///  The state is staged rather than waited for,
///  and the wait fails on it at its first reading,
///  so the bound of 60 s is not spent on a state nothing moves.
#[test]
fn a_removal_that_settled_without_removing_the_worktree_fails_naming_the_record() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-removal-held-settled-not-removed");
    let _runtime: PathBuf = crate::support_fixture_service_start::service_runtime(&scene.fixture)
        .expect("the fixture's service");
    a_removal_settled_without_removing_it(&scene);
    let said: &str = "stand-in for the merge's line: this control settled the record itself and left the worktree";
    let failure: String = the_handed_over_removal_finishes(&scene, said, 0, HANDOVER_PATIENCE)
        .expect_err(
            "a hand-over whose record settled without removing the worktree fails the wait",
        );
    assert!(
        failure.contains("settled in `failed`, so the service kept the worktree"),
        "the failure names what the record came to: {failure}"
    );
    assert!(
        failure.contains("failed=[\"subvolume-delete-"),
        "the failure lists the folder the record settled in: {failure}"
    );
    assert!(
        failure.contains("[handed-over-removal] the hand-over did not finish"),
        "the failure carries the moments the wait measured: {failure}"
    );
    assert!(
        failure.contains("the service logged"),
        "the failure carries the service's own words: {failure}"
    );
    assert!(
        failure.contains(said),
        "the failure carries what the merge said: {failure}"
    );
    assert!(
        scene.linked.exists(),
        "a control of a failure removes nothing: the worktree the product kept stands"
    );
    remove(&scene.fixture);
}

/// How long the service's removal is held when a control arms the stall point,
/// in milliseconds.
/// Why:
///  The hold is longer than the bound the one control that arms it gives the wait,
///  so the record is still claimed when that wait gives up,
///  and it is short enough that the whole binary target pays a few seconds for it once.
const STALLED_REMOVAL_MILLISECONDS: &str = "5000";

/// The bound a control gives the wait when it means to read a slow hand-over,
/// which is longer than a claim takes and far shorter than the hold.
const SLOW_HANDOVER_PATIENCE: std::time::Duration = std::time::Duration::from_millis(3000);

/// What:
///  The record of this worktree's removal is written where a claim waits for it,
///  the service claims it,
///  and the wait that reads the record names the step the removal is held in.
/// Why:
///   The named control failed three whole gates and no log named the step,
/// because the wait that would have named it never ran:
///  every observed command waits for the after-commit work under a bound of the same sixty seconds,
///  so a removal that is slow made that wait reach its bound first,
///  and its own sentence,
///  which names no record and prints no step,
///  is what a gate read (issue 6345).
///  What this control stages is the state a slow removal leaves:
/// the record claimed,
///  every proof behind it,
///  and nothing of the worktree deleted.
///  The service's removal is held at the instant it is claimed,
///  by the two switches a build without the test-only feature answers nothing for,
///  and the record is the product's own (`worktree_removal_item`),
///  written where the hand-over writes it.
///  What the wait must say is where the record stands,
///  how long each step of the hand-over took,
///  and what the service logged,
///  and the service's log is where the stall names its own point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failure = theHandedOverRemovalFinishes(scene, said, took, SLOW_HANDOVER_PATIENCE); // must name `claimed` and the stall
/// ```
#[test]
fn a_slow_hand_over_is_named_by_the_wait_that_reads_the_record() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-removal-held-slow-hand-over");
    super::support::give_service_environment(
        &scene.fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_VARIABLE,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::WORKTREE_REMOVAL_CLAIMED,
    );
    super::support::give_service_environment(
        &scene.fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_MILLISECONDS_VARIABLE,
        STALLED_REMOVAL_MILLISECONDS,
    );
    let pending: PathBuf = a_removal_record_waiting_for_the_service(&scene);
    assert!(
        pending.exists(),
        "the record of this worktree's removal waits for a claim"
    );
    let said: &str = "stand-in for the merge's line: this control wrote the record and a commit woke the service";
    let began_at_the_command: std::time::Instant = std::time::Instant::now();
    let ran: Observed = observe_without_waiting_for_the_after_commit_work(
        &mut wrapped_commit(
            &scene.fixture,
            scene.repo.as_path(),
            &["commit", "--allow-empty", "--message=wake the service"],
        ),
        b"",
    );
    let command_took: u128 = began_at_the_command.elapsed().as_millis();
    assert_eq!(ran.code, Some(0), "the commit ran: {}", stderr_of(&ran));
    let failure: String =
        the_handed_over_removal_finishes(&scene, said, command_took, SLOW_HANDOVER_PATIENCE)
            .expect_err("a hand-over the service was held in fails the wait that reads the record");
    assert!(
        failure.contains("was still in flight when the bound"),
        "the failure names the bound the record outlasted: {failure}"
    );
    assert!(
        failure.contains("claimed=[\"subvolume-delete-"),
        "the failure names the folder the record was claimed into: {failure}"
    );
    assert!(
        failure.contains("test stall at worktree-removal-claimed for"),
        "the failure carries the service's own line naming the step it was held in: {failure}"
    );
    assert!(
        failure.contains("[handed-over-removal] the hand-over did not finish"),
        "the failure carries the steps the hand-over took: {failure}"
    );
    remove(&scene.fixture);
}

/// The reason this control gives the worktree a stand-in sweep keeps.
/// Why:
///  The wait reads the merge's own line and never the wording of the reason on it,
///  and the reason a real sweep gives names the process id of that moment,
///  so this one says what it is where it is defined.
const A_STAND_IN_REASON: &str =
    "a stand-in reason, because this control reads the merge's line and not the words of a reason";

/// What:
///  A merge that kept the landed worktree hands nothing over,
///  and the wait fails at its first reading with the line the merge printed,
///  not with an empty queue after the bound.
/// Why:
///   The whole run of 2026-12-08 met exactly this:
///  the merge printed that it left the worktree in place,
///  the queue's five folders were empty and stayed empty,
///  and the wait spent its looks saying no record of a removal was ever written,
///  so the trace reported that the merge had printed no line about a worktree when it had (issue 6345).
///  The line this control stages is built by the producer the merge's own line is built by
///  (`landed_sweep_lines` over a sweep that kept one worktree),
///  so what the wait reads here is the shape it reads from a real merge.
#[test]
fn a_merge_that_kept_the_landed_worktree_is_named_by_the_line_it_printed() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-removal-held-kept-by-the-merge");
    let sweep: LandedSweep = LandedSweep {
        landed_branch: String::from("main"),
        kept: vec![KeptWorktree {
            worktree: scene.linked.clone(),
            branch: String::from("refs/heads/feature"),
            why: String::from(A_STAND_IN_REASON),
        }],
        ..LandedSweep::default()
    };
    let said: String = landed_sweep_lines(&sweep).join("\n");
    assert!(
        said.contains(LEFT_IN_PLACE),
        "the lines this control stages are the ones the sweep prints about a worktree it left: {said}"
    );
    let failure: String =
        the_handed_over_removal_finishes(&scene, said.as_str(), 0, SLOW_HANDOVER_PATIENCE).expect_err(
            "a merge that kept the worktree hands nothing over, so no record of a removal is ever written",
        );
    assert!(
        failure.contains("the merge decided the worktree stays"),
        "the failure says the merge itself kept the worktree: {failure}"
    );
    assert!(
        failure.contains(LEFT_IN_PLACE),
        "the failure carries the line the merge printed: {failure}"
    );
    assert!(
        failure.contains("what the sweep said it did: ")
            && !failure.contains("(no line about a worktree)"),
        "the trace names the line the merge printed instead of saying it printed none: {failure}"
    );
    assert!(
        failure.contains("the queue says"),
        "the failure still names the queue, the registration and the notices: {failure}"
    );
    assert!(
        failure.contains("what this repository recorded about keeping it is"),
        "the failure still names the kept-worktree notices: {failure}"
    );
    assert!(
        scene.linked.exists(),
        "a control of a failure removes nothing: the worktree the merge kept stands"
    );
    remove(&scene.fixture);
}

/// How long `ps` may take to answer for the process a merge named.
/// Why:
///  A read of one program's own record is milliseconds,
/// and a ceiling keeps a host that holds it from holding the control:
///  the crate's wait kills the command at the ceiling,
/// and a record that could not be read then means nothing here.
const PROCESS_RECORD_CEILING: std::time::Duration = std::time::Duration::from_secs(5);

/// How long a child this control killed may take to be reaped.
/// Why:
///  A killed child is reaped in milliseconds,
/// and the crate's wait kills and reaps it at the ceiling,
///  so a host that holds the reap fails this control by name instead of holding the suite.
const A_CHILD_END_CEILING: std::time::Duration = std::time::Duration::from_secs(10);

/// The variable that turns this test binary into a child that hides its working folder from this account.
/// Why:
///  The child must be a process this binary ran,
/// because `PR_SET_DUMPABLE` is reset by `execve`,
///  and `binary_killed_holder_lock_tests.rs` starts the same shape for a lock.
///  Inert unless a control sets it.
const A_CHILD_THAT_HIDES_ITSELF: &str = "CLI_GIT_TEST_A_CHILD_THAT_HIDES_ITSELF";

/// What:
///  The child body:
/// become non-dumpable,
/// record itself in its ready file,
/// and wait to be killed.
/// Why:
///   The kernel then refuses this account every answer about its working folder,
///  which is the state a landed removal keeps a worktree for
///  (`worktree_process_inside.rs`),
///  and the control that needs that state cannot make it any other way:
///  a shell made non-dumpable before its own start is dumpable again after it.
#[test]
fn a_child_that_hides_its_working_folder_stays_alive() {
    let Ok(ready) = std::env::var(A_CHILD_THAT_HIDES_ITSELF) else {
        return;
    };
    // SAFETY: `prctl` takes integers and touches no memory of this process.
    let refused: libc::c_int = unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0) };
    assert_eq!(refused, 0, "the child must become non-dumpable");
    std::fs::write(ready.as_str(), b"ready\n").expect("the ready file");
    std::thread::park();
}

/// This test binary running the child body,
/// owned by this test thread.
/// Why:
///  The child answers nothing this control reads but itself:
/// it records that it is alive in its ready file.
fn start_a_child_that_hides_itself(
    ready: &Path,
    named_in_worktree: Option<&Path>,
) -> Child {
    let environment: [(&str, &std::ffi::OsStr); 1] =
        [(A_CHILD_THAT_HIDES_ITSELF, ready.as_os_str())];
    let arguments: Vec<String> = named_in_worktree
        .map(|path| return path.to_string_lossy().into_owned())
        .into_iter()
        .collect();
    let argument_refs: Vec<&str> = arguments.iter().map(String::as_str).collect();
    return started(ChildTest {
        exact_test: "worktree_removal_held_commit::a_child_that_hides_its_working_folder_stays_alive",
        environment: environment.as_slice(),
        arguments_before_the_test_name: argument_refs.as_slice(),
        standard_output: Stdio::null(),
        standard_error: Stdio::null(),
        ..ChildTest::default()
    });
}

/// Whether the child is there and this account cannot read its working folder.
/// Why:
///  The removal's rule reads a process by its start only when the kernel hides its folder,
/// so a child whose folder this account can read proves nothing about the state a whole run met.
fn the_child_hides_itself(
    pid: i64,
    ready: &Path,
) -> bool {
    let began: std::time::Instant = std::time::Instant::now();
    while began.elapsed() < std::time::Duration::from_secs(10) {
        if ready.exists() {
            return std::fs::read_dir(format!("/proc/{pid}/cwd")).is_err();
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    return false;
}

/// What:
///  The merge's own kept line for this scene,
///  after the readings both controls of a hidden process make.
/// Why:
///  Both controls run the same merge and accept the same state,
///  and they differ only in whose numbers they then require of the line,
///  so the readings before that point stand here once.
///  The `ps` record of every process the line names is printed by the landing merge's own trace,
///  while the children still stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theKeptLineWithEachNamedProcessTraced(scene); // the merge's own line
/// ```
fn the_kept_line_with_each_named_process_traced(scene: &HeldScene) -> String {
    // What: the merge and its own standard error, with the readings `the_landing_merge_control` makes.
    // Why:  the accept arm and the worktree's state are that call's subject, and both controls need them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = theLandingMergeControl(scene, HANDOVER_PATIENCE);
    // ```
    let said: String = the_landing_merge_control(scene, HANDOVER_PATIENCE);
    // What: the merge left the worktree where it stood, and it did so for a process this account cannot see into.
    // Why:  that is the one state these two controls accept, and any other reason to keep a worktree is a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!said.includes(LEFT_IN_PLACE)) throw new Error('the merge left the worktree in place');
    // if (!theMergeKeptItForAProcessItCouldNotSeeInto(said)) throw new Error('another reason kept it');
    // ```
    assert!(
        said.contains(LEFT_IN_PLACE),
        "the merge left the worktree in place: {said}"
    );
    assert!(
        the_merge_kept_it_for_a_process_it_could_not_see_into(said.as_str()),
        "the accept arm takes exactly the state these children make: {said}"
    );
    // What: the one line this program printed about the worktree it left, which is the reason a person reads.
    // Why:  the controls read whose numbers stand on that line, and never on a line a stand-in wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theLineTheMergeKeptItWith(said) ?? throw new Error('no kept line');
    // ```
    return the_line_the_merge_kept_it_with(said.as_str())
        .expect("the merge printed the line it kept the worktree with");
}

/// What:
///  Asserts that the merge's line names one child of this control by its number,
///  or counts it when the shared bound leaves it out,
///  and that a named number stands for that child:
///  `ps` records a parent and the body the child runs.
/// Why:
///  The line names only a few processes and counts the rest,
///  so a host whose table holds many hidden processes may omit this child;
///  when it is named,
///  the number is a real process of this machine,
///  and the record's parent field and the body that names this control's own child
///  are what a number read from a line cannot fake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theLineNamesTheChild(line, child); // throws unless the line names the child and `ps` records its body
/// ```
fn the_line_names_the_child(
    line: &str,
    child: &Child,
) {
    // What: whether the line names this child's number.
    // Why:  a named child is checked by its record below, and an omitted one has to be counted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!theProcessNumbersNamedIn(line).includes(child.pid)) { ... }
    // ```
    if !the_process_numbers_named_in(line).contains(&child.id()) {
        assert!(
            line.contains(" more") || line.contains(" other program"),
            "the merge's line counts the child it does not name, {}: {line}",
            child.id()
        );
        return;
    }
    // What: the child's own number, as the line would name it.
    // Why:  the reason names each process as `process <number> (<program>)`, so that is what is looked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!line.includes(`process ${child.pid}`)) throw new Error('the line does not name this child');
    // ```
    assert!(
        line.contains(format!("process {}", child.id()).as_str()),
        "the merge's line names this child by its number, {}: {line}",
        child.id()
    );
    // What: the `ps` record of that number, read while the child stands.
    // Why:  the number is only a claim until the kernel's own table says which process carries it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = theRecordOfAProcess(String(child.pid)) ?? throw new Error('`ps` answered nothing');
    // ```
    let record: String = the_record_of_a_process(child.id().to_string().as_str())
        .expect("the child is alive, so `ps` answers for it");
    // What: the record's first field, which is the child's parent.
    // Why:  a process is named by a number and the parent is a fact about it that no line can invent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = record.split(/\s+/)[0];
    // ```
    let parent: &str = record.split_whitespace().next().unwrap_or("");
    // What: the parent is a number, not an empty field.
    // Why:  `ps` writes the parent first for a process it answered about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parent === '' || !/^[0-9]+$/.test(parent)) throw new Error('the first field is no parent');
    // ```
    assert!(
        !parent.is_empty()
            && parent
                .chars()
                .all(|character| return character.is_ascii_digit()),
        "the record's first field is the child's parent: {record}"
    );
    // What: the record names the body this control's child runs.
    // Why:  the state is a child of this control, and another process of this account that hides its folder is not it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!record.includes('a_child_that_hides_its_working_folder_stays_alive')) throw new Error('not this child');
    // ```
    assert!(
        record.contains("a_child_that_hides_its_working_folder_stays_alive"),
        "the record is the child's own command line: {record}"
    );
}

/// What:
///  Ends one hidden child this control started,
///  and asserts the child was reaped within the ceiling.
/// Why:
///  A child this control started is the control's to end on every path,
///  and the crate's wait gives the reap a bound,
///  so a host that is slow to reap fails the control by name instead of holding the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endAHiddenChild(child); // kill, then wait within A_CHILD_END_CEILING
/// ```
fn end_a_hidden_child(mut child: Child) {
    // What: the kill, whose refusal (a child already gone) this control does not act on.
    // Why:  the wait below is what the assertion reads, and a kill is only the request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const killed = one.kill(); // ignored
    // ```
    let _killed: std::io::Result<()> = child.kill();
    // What: the reap, under the crate's ceiling.
    // Why:  a child that is not reaped keeps the run's table of processes changed for every later control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = waitWithin(one, A_CHILD_END_CEILING);
    // ```
    let ended: std::io::Result<std::process::ExitStatus> = wait_within(child, A_CHILD_END_CEILING);
    // What: the reap answered, so the child had ended.
    // Why:  a bound that passed without the child ending fails this control by name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ended === undefined) throw new Error('the child did not end at the ceiling');
    // ```
    assert!(
        ended.is_ok(),
        "the child this control started must end when it is killed"
    );
}

/// What:
///  A merge that kept the landed worktree for a process the kernel hides from this account
///  is the state the control accepts,
///  and its own line names its hidden children when the shared bound holds them and counts the rest otherwise.
/// Why:
///   This is the state the whole run of 2026-12-08 met,
///  made here on purpose:
///  two children of this test thread,
///  each started after the fixture's worktree was made,
///  each of which becomes non-dumpable and stands while the merge runs,
///  so the sweep keeps the worktree for them and hands nothing over.
///  The sweep reads the kernel's own listing of `/proc`,
///  names a few processes that may be working in the worktree,
///  and counts the rest,
///  so on a table with few hidden processes its line names both children.
///  The line may also name a process this control did not start:
///  a whole run of 2026-12-08 was red three times because a login session of this account started between the
///  fixture and the control's own child,
///  and the line named that session and not the child.
///  So this control asserts nothing about which process comes first,
///  and nothing about a process that is not one of its own:
///  what it requires is that each of its children stands on the line by its number,
///  and that `ps` records each of those numbers as that child's own process.
///  The control then takes its accept arm,
///  which is what a reader of a whole run could not see before:
///  the merge's line,
///  the trace of every process it names with its parent and start,
///  the worktree and its registration standing,
///  and the kept reference,
///  the branch and the commit after maintenance.
#[test]
fn a_merge_that_kept_the_worktree_for_a_hidden_process_is_named_by_its_line() {
    let scene: HeldScene =
        a_held_commit_a_merge_lands("binary-removal-held-kept-for-a-hidden-process");
    // What: the first of the two children that hide their working folder, and the file it records itself in.
    // Why:  a child of this test thread is a process the sweep meets, and two of them are the state the reds met.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const earlierReady = path.join(scene.fixture.root, 'a-child-that-hides-itself-earlier.ready');
    // const earlierChild = startAChildThatHidesItself(earlierReady);
    // ```
    let earlier_ready: PathBuf = scene
        .fixture
        .root
        .join("a-child-that-hides-itself-earlier.ready");
    let earlier_child: Child =
        start_a_child_that_hides_itself(earlier_ready.as_path(), Some(scene.linked.as_path()));
    // What: that child is alive and its working folder is refused to this account.
    // Why:  a child whose folder this account can read proves nothing about the state a whole run met.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!theChildHidesItself(earlierChild.pid, earlierReady)) throw new Error('the child does not hide its folder');
    // ```
    assert!(
        the_child_hides_itself(i64::from(earlier_child.id()), earlier_ready.as_path()),
        "the child started first must be alive, and the kernel must hide its working folder from this account"
    );
    // What: the second child of the same shape.
    // Why:  two hidden children are what the line has to name, whichever of them the listing hands first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ready = path.join(scene.fixture.root, 'a-child-that-hides-itself.ready');
    // const child = startAChildThatHidesItself(ready);
    // ```
    let ready: PathBuf = scene.fixture.root.join("a-child-that-hides-itself.ready");
    let child: Child =
        start_a_child_that_hides_itself(ready.as_path(), Some(scene.linked.as_path()));
    // What: the second child is alive and its folder is refused too.
    // Why:  both children are the state, and a child that failed to hide itself would pass this control on nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!theChildHidesItself(child.pid, ready)) throw new Error('the child does not hide its folder');
    // ```
    assert!(
        the_child_hides_itself(i64::from(child.id()), ready.as_path()),
        "the child must be alive, and the kernel must hide its working folder from this account"
    );
    // What: the merge's own line about the worktree it left, with every process it names traced.
    // Why:  this is the value the two assertions below read, and the line a person would read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theKeptLineWithEachNamedProcessTraced(scene);
    // ```
    let line: String = the_kept_line_with_each_named_process_traced(&scene);
    // What: the line names each of the two children by its number when the bound holds them, and each named number is that child.
    // Why:  the product names a few of the processes that may be working there and counts the rest, so both children are accounted for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theLineNamesTheChild(line, earlierChild);
    // theLineNamesTheChild(line, child);
    // ```
    the_line_names_the_child(line.as_str(), &earlier_child);
    the_line_names_the_child(line.as_str(), &child);
    // What: both children are ended, and the fixture goes.
    // Why:  a child this control started is the control's to end on every path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // endAHiddenChild(child);
    // endAHiddenChild(earlierChild);
    // remove(scene.fixture);
    // ```
    end_a_hidden_child(child);
    end_a_hidden_child(earlier_child);
    remove(&scene.fixture);
}

/// What:
///  A hidden process this control did not count among its own two,
///  standing before them in the kernel's listing,
///  is named on the merge's line beside them.
/// Why:
///  This is the state the reds of 2026-12-08 met:
///  a login session of this account started inside the window between the worktree's making and the control's own
///  children,
///  so the listing handed the sweep that session first and the line named it alone.
///  A control cannot make this machine's `sshd` start in that window,
///  so the test starts a third hidden child of its own through the same helper,
///  which is no child of the two the sibling control asserts about,
///  and it stands before them because it is started before them.
///  The line names a few processes that may be working in the worktree now and counts the rest,
///  so it names the third one and both children on a table with few hidden processes and counts them otherwise,
///  and the control passes with a process beside its own two that it did not start there.
#[test]
fn a_merge_that_kept_the_worktree_names_a_hidden_process_that_started_before_its_children() {
    let scene: HeldScene = a_held_commit_a_merge_lands(
        "binary-removal-held-kept-for-a-hidden-process-before-the-children",
    );
    // What: the third process, started before the two children and hidden the same way.
    // Why:  it stands for the login session the reds met, and it is listed before them because it started before them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beforeReady = path.join(scene.fixture.root, 'a-child-that-hides-itself-before-the-children.ready');
    // const before = startAChildThatHidesItself(beforeReady);
    // ```
    let before_ready: PathBuf = scene
        .fixture
        .root
        .join("a-child-that-hides-itself-before-the-children.ready");
    let before: Child =
        start_a_child_that_hides_itself(before_ready.as_path(), Some(scene.linked.as_path()));
    assert!(
        the_child_hides_itself(i64::from(before.id()), before_ready.as_path()),
        "the process started before the children must be alive, and the kernel must hide its working folder from this account"
    );
    // What: the two children the sibling control names.
    // Why:  the third one is the state, and these two are the numbers this control requires beside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const earlierReady = path.join(scene.fixture.root, 'a-child-that-hides-itself-earlier.ready');
    // const earlierChild = startAChildThatHidesItself(earlierReady);
    // ```
    let earlier_ready: PathBuf = scene
        .fixture
        .root
        .join("a-child-that-hides-itself-earlier.ready");
    let earlier_child: Child =
        start_a_child_that_hides_itself(earlier_ready.as_path(), Some(scene.linked.as_path()));
    assert!(
        the_child_hides_itself(i64::from(earlier_child.id()), earlier_ready.as_path()),
        "the child started first must be alive, and the kernel must hide its working folder from this account"
    );
    // What: the second child of the pair.
    // Why:  both of them are named on the line beside the third process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ready = path.join(scene.fixture.root, 'a-child-that-hides-itself.ready');
    // const child = startAChildThatHidesItself(ready);
    // ```
    let ready: PathBuf = scene.fixture.root.join("a-child-that-hides-itself.ready");
    let child: Child =
        start_a_child_that_hides_itself(ready.as_path(), Some(scene.linked.as_path()));
    assert!(
        the_child_hides_itself(i64::from(child.id()), ready.as_path()),
        "the child must be alive, and the kernel must hide its working folder from this account"
    );
    // What: that the three numbers ascend as the processes were started.
    // Why:  the kernel lists `/proc` by number, so the process started first is the one the sweep meets first,
    //       which is the state the reds met without this control's help.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(before.pid < earlierChild.pid && earlierChild.pid < child.pid)) throw new Error('the listing order is not the start order');
    // ```
    assert!(
        before.id() < earlier_child.id() && earlier_child.id() < child.id(),
        "the kernel lists the process started first first: {} and {} and {}",
        before.id(),
        earlier_child.id(),
        child.id()
    );
    // What: the merge's own line about the worktree it left, with every process it names traced.
    // Why:  this is the value the three assertions below read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theKeptLineWithEachNamedProcessTraced(scene);
    // ```
    let line: String = the_kept_line_with_each_named_process_traced(&scene);
    // What: the line accounts for the process started before the children, and both children.
    // Why:  that is the state the reds met: a process beside the control's own that it did not start there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theLineNamesTheChild(line, before);
    // theLineNamesTheChild(line, earlierChild);
    // theLineNamesTheChild(line, child);
    // ```
    the_line_names_the_child(line.as_str(), &before);
    the_line_names_the_child(line.as_str(), &earlier_child);
    the_line_names_the_child(line.as_str(), &child);
    // What: every child this control started is ended, and the fixture goes.
    // Why:  a child this control started is the control's to end on every path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // endAHiddenChild(child);
    // endAHiddenChild(earlierChild);
    // endAHiddenChild(before);
    // remove(scene.fixture);
    // ```
    end_a_hidden_child(child);
    end_a_hidden_child(earlier_child);
    end_a_hidden_child(before);
    remove(&scene.fixture);
}

/// What:
///  A merge that kept the landed worktree for a legitimate design reason is not the state the control accepts.
///  The reason this control stages is a lock of the repository's own.
/// Why:
///   The accept arm takes one state and no other:
///  a process the kernel hides may be working in the worktree.
///  A worktree kept because it is locked is the repository's own answer,
///  and a control that took it would pass a removal that never ran for a person's lock.
///  The lock is the cheapest of those reasons to stage,
///  and the sweep names it before anything is removed.
#[test]
fn a_merge_that_kept_the_worktree_for_a_lock_is_not_accepted() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-removal-held-kept-for-a-lock");
    let linked_text: String = scene.linked.display().to_string();
    git(
        &scene.fixture,
        scene.repo.as_path(),
        &["worktree", "lock", linked_text.as_str()],
    );
    let ran: Observed = the_landing_merge(&scene);
    let merge_said: String = stderr_of(&ran);
    assert_eq!(ran.code, Some(0), "the merge ran: {merge_said}");
    settle_service_work(scene.repo.as_path());
    let later: Observed = run_wrapped(&scene.fixture, scene.repo.as_path(), &["status", "--short"]);
    let said: String = stderr_of(&later);
    assert_eq!(later.code, Some(0), "the next command ran: {said}");
    assert!(
        said.contains(LEFT_IN_PLACE),
        "the next command names the worktree left in place: {said}"
    );
    assert!(
        said.contains("it is locked, and a lock is a promise to keep it"),
        "the next command names the lock that kept it: {said}"
    );
    assert!(
        !the_merge_kept_it_for_a_process_it_could_not_see_into(said.as_str()),
        "a worktree kept for a lock is not the state the accept arm takes: {said}"
    );
    assert!(
        scene.linked.exists(),
        "the worktree the merge kept stands: {said}"
    );
    assert_eq!(
        git_said(
            &scene.fixture,
            &scene.repo,
            &["rev-parse", scene.kept_name().as_str()]
        )
        .trim(),
        scene.held,
        "the kept reference names the held commit whatever kept the worktree: {said}"
    );
    remove(&scene.fixture);
}

/// The reason this control gives a sweep that looked at no worktree.
/// Why:
///  The line such a sweep prints is the producer's,
/// and its reason is the sweep's own words,
///  so this one says what it is where it is defined.
const A_STAND_IN_FAILURE: &str =
    "a stand-in reason, because this control reads the sweep's line and not the words of a reason";

/// What:
///  A merge that looked at no landed worktree hands nothing over,
///  and the trace names the line the merge printed for it.
/// Why:
///   A sweep that could not list the branches,
///  the registrations or the kept commits prints one line saying so
///  (`landed_sweep_lines` for a failed sweep),
///  and that family is the merge's own answer in a state the wait would otherwise spend its looks on an empty queue.
///  The search for it had no control until this one,
///  and the line is built by the producer the merge's own line is built by.
#[test]
fn a_merge_that_looked_at_no_worktree_is_named_by_the_sweep_line() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-removal-held-no-worktree-looked-at");
    let sweep: LandedSweep = LandedSweep {
        landed_branch: String::from("main"),
        failed: Some(String::from(A_STAND_IN_FAILURE)),
        ..LandedSweep::default()
    };
    let said: String = landed_sweep_lines(&sweep).join("\n");
    assert!(
        said.contains("no landed worktree was looked at after this merge"),
        "the line this control stages is the sweep's own: {said}"
    );
    let failure: String =
        the_handed_over_removal_finishes(&scene, said.as_str(), 0, SLOW_HANDOVER_PATIENCE)
            .expect_err("a merge that looked at no worktree hands nothing over, so the wait fails");
    assert!(
        failure.contains(
            "what the sweep said it did: monochromatic-git-policy-cli: no landed worktree was looked at after this merge"
        ),
        "the trace names the line the merge printed instead of saying it printed none: {failure}"
    );
    assert!(
        scene.linked.exists(),
        "a control of a failure removes nothing: the worktree stands"
    );
    remove(&scene.fixture);
}

/// What:
///  Wait,
///  bounded,
///  until the fixture's service log holds `needle`.
/// Why:
///   The service writes its log through a copy thread of its own;
///  this is the event a control waits for,
///  with a ceiling so a broken service fails instead of holding the run.
fn wait_until_the_service_log_names(
    scene: &HeldScene,
    needle: &str,
) {
    let path: PathBuf = scene
        .fixture
        .root
        .join(crate::support_fixture_service_log::SERVICE_LOG_FILE);
    let began: std::time::Instant = std::time::Instant::now();
    while began.elapsed() < std::time::Duration::from_secs(30) {
        if let Ok(text) = std::fs::read_to_string(path.as_path())
            && text.contains(needle)
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!(
        "the service log never named {needle:?}; it held: {}",
        std::fs::read_to_string(path.as_path())
            .unwrap_or_else(|error| return format!("cannot read ({error})"))
    );
}

/// What:
///  A merge returns while the commit service still holds the landed sweep item and is examining it.
/// Why:
///   The service is held at the sweep's examination point by a test-owned switch,
///  and the merge must return without waiting for that examination or removing anything itself.
#[test]
fn a_merge_returns_while_the_service_is_still_examining_the_landed_worktree() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-merge-returns-while-examining");
    super::support::give_service_environment(
        &scene.fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_VARIABLE,
        LANDED_SWEEP_EXAMINING,
    );
    super::support::give_service_environment(
        &scene.fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_MILLISECONDS_VARIABLE,
        "60000",
    );
    let ran: Observed = the_landing_merge(&scene);
    let said: String = stderr_of(&ran);
    assert_eq!(ran.code, Some(0), "the merge ran: {said}");
    assert!(
        !said.contains("handed the removal of the worktree"),
        "the merge printed no per-worktree removal line: {said}"
    );
    let work: PathBuf = work_directory(scene.common.as_path());
    let claimed: PathBuf = state_directory(work.as_path(), CLAIMED);
    let began: std::time::Instant = std::time::Instant::now();
    let mut held: bool = false;
    while began.elapsed() < std::time::Duration::from_secs(30) {
        if std::fs::read_dir(claimed.as_path()).is_ok_and(|listing| {
            return listing.flatten().any(|entry| {
                return entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("landed-sweep-");
            });
        }) {
            held = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        held,
        "the service holds the landed sweep item claimed while it is held examining"
    );
    assert!(
        scene.linked.exists() && scene.common.join(LINKED_REGISTRATION).exists(),
        "the worktree and its registration stand while the service is still examining"
    );
    remove(&scene.fixture);
}

/// What:
///  A landed worktree holding an ignored file of its own stays,
///  and the next command names it and the file.
/// Why:
///   The ignored file exists in no other worktree,
///  so the examination that now runs in the service keeps the worktree,
///  and the person learns on the next command what was left and why.
#[test]
fn a_worktree_with_an_ignored_file_of_its_own_stays() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-landed-ignored-file-own");
    std::fs::write(scene.common.join("info/exclude"), b"*.ignored\n")
        .expect("the ignore rules of the repository");
    std::fs::write(scene.linked.join("private.ignored"), b"mine\n")
        .expect("an ignored file of the person's own");
    let ran: Observed = the_landing_merge(&scene);
    assert_eq!(ran.code, Some(0), "the merge ran: {}", stderr_of(&ran));
    settle_service_work(scene.repo.as_path());
    let later: Observed = run_wrapped(&scene.fixture, scene.repo.as_path(), &["status", "--short"]);
    let said: String = stderr_of(&later);
    assert_eq!(later.code, Some(0), "the next command ran: {said}");
    assert!(
        scene.linked.exists() && scene.common.join(LINKED_REGISTRATION).exists(),
        "the worktree with its ignored file stayed: {said}"
    );
    assert!(
        said.contains("left the worktree") && said.contains("private.ignored"),
        "the next command names the worktree it left and the ignored file: {said}"
    );
    remove(&scene.fixture);
}

/// What:
///  A worktree whose branch moved after the merge landed it stays,
///  and the next command says so.
/// Why:
///   The person began to work in the worktree again between the merge and the service's examination,
///  so its branch no longer holds the tip the merge landed and the worktree stays.
#[test]
fn a_worktree_begun_again_after_the_merge_stays() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-landed-begun-again");
    super::support::give_service_environment(
        &scene.fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_VARIABLE,
        LANDED_SWEEP_EXAMINING,
    );
    super::support::give_service_environment(
        &scene.fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_MILLISECONDS_VARIABLE,
        "8000",
    );
    let ran: Observed = the_landing_merge(&scene);
    assert_eq!(ran.code, Some(0), "the merge ran: {}", stderr_of(&ran));
    wait_until_the_service_log_names(&scene, "test stall at landed-sweep-examining");
    std::fs::write(scene.linked.join("again.txt"), b"work began again\n")
        .expect("a file the person began");
    git(
        &scene.fixture,
        scene.linked.as_path(),
        &["add", "--", "again.txt"],
    );
    git(
        &scene.fixture,
        scene.linked.as_path(),
        &["commit", "--quiet", "--message=work began again"],
    );
    settle_service_work(scene.repo.as_path());
    let later: Observed = run_wrapped(&scene.fixture, scene.repo.as_path(), &["status", "--short"]);
    let said: String = stderr_of(&later);
    assert_eq!(later.code, Some(0), "the next command ran: {said}");
    assert!(
        scene.linked.exists() && scene.common.join(LINKED_REGISTRATION).exists(),
        "the worktree begun again stayed: {said}"
    );
    assert!(
        said.contains("left the worktree") && said.contains("moved after this merge landed it"),
        "the next command names the worktree it left and that its branch moved: {said}"
    );
    remove(&scene.fixture);
}

/// What:
///  A service killed while it holds the landed sweep item leaves the record claimed,
///  and the next service begins the sweep again and removes the worktree.
/// Why:
///   The service is killed at the sweep's examination point by a test-owned fault switch;
///  the restarted service takes the claimed sweep back itself and finishes it,
///  and the next command names the worktree that went.
#[test]
fn a_killed_service_begins_the_landed_sweep_again() {
    let scene: HeldScene = a_held_commit_a_merge_lands("binary-landed-sweep-killed");
    super::support::give_service_environment(
        &scene.fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE,
        LANDED_SWEEP_BEFORE_EXAMINE,
    );
    let ran: Observed = the_landing_merge(&scene);
    assert_eq!(ran.code, Some(0), "the merge ran: {}", stderr_of(&ran));
    let ended = crate::support_fixture_service::wait_for_the_service_to_end(
        &scene.fixture,
        scene.repo.as_path(),
        std::time::Duration::from_secs(30),
    );
    assert!(
        matches!(ended, crate::support_fixture_service::ServiceEnd::Ended(_)),
        "the service ended at the armed sweep fault"
    );
    {
        let mut environment = scene
            .fixture
            .service_environment
            .lock()
            .expect("the service environment");
        environment.retain(|(name, _value)| {
            return name.as_os_str()
                != git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::FAULT_VARIABLE;
        });
    }
    crate::support_fixture_service_start::restart_ended_services(&scene.fixture);
    settle_service_work(scene.repo.as_path());
    let later: Observed = run_wrapped(&scene.fixture, scene.repo.as_path(), &["status", "--short"]);
    let said: String = stderr_of(&later);
    assert_eq!(later.code, Some(0), "the next command ran: {said}");
    // The restarted service ends the sweep with a decision of its own, and the table of processes a whole run shares
    // holds every other control's children: for one whose open files the kernel refuses this account the product keeps
    // the worktree, which is never this control's subject (issue 6345; met by the whole run of 2026-12-17).
    if the_merge_kept_it_for_a_process_it_could_not_see_into(said.as_str()) {
        assert!(
            scene.linked.exists() && scene.common.join(LINKED_REGISTRATION).exists(),
            "a worktree the restarted service kept stands with its registration: {said}"
        );
        eprintln!(
            "[landed-sweep-killed] the restarted service finished the sweep and kept the worktree for a process the kernel hides: {said}"
        );
        remove(&scene.fixture);
        return;
    }
    assert!(
        !scene.linked.exists() && !scene.common.join(LINKED_REGISTRATION).exists(),
        "the restarted service finished the sweep and removed the worktree: {said}"
    );
    assert!(
        said.contains("removed the worktree") && said.contains("linked"),
        "the next command names the worktree that went: {said}"
    );
    remove(&scene.fixture);
}
