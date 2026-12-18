//! What:
//!  The controls of the endings a two-force removal makes before its plan:
//!  a path holder of the command's own namespace ended through the pin,
//!  with the act's own two lines for it,
//!  a holder the never-end set spares refused in the act's own sentence and never signalled,
//!  a holder that outlasted the kill refused and left alone,
//!  a holder whose ask the kernel refused reported beside the lines of the holder the act did end,
//!  a holder that had gone,
//!  which the act leaves alone,
//!  a holder whose own record or control-group line this account may not read,
//!  which is never signalled,
//!  is named in the removal's own line for a task it could not weigh,
//!  and leaves the act going on with the holder it could read,
//!  a removal whose only holder is one of those,
//!  which answers that line and ends nothing,
//!  and three refused acts,
//!  which keep the lines of the tasks they could not weigh beside the sentence that says where they stopped:
//!  a holder that outlasted the kill,
//!  a holder a half of the never-end set spares,
//!  and a request the signal stage refuses whole,
//!  and two of those sentences read after two forces of the same command deleted a person's lock,
//!  which say the state the removal is in and never that nothing was changed or that nothing was ended.
//! Why:
//!  Every holder here is a child this control started,
//!  ended by the thread's own fixtures however the control ends,
//!  and never a process of this machine the control did not start (`doc/how-to-write-this-packages-code-and-tests.md`,
//!  "Own every child,
//!  end it on every path").
//!  The reader of process records is the kernel's,
//!  because the stage's pin proves a number by the start time the kernel printed,
//!  and only the control-group line is stated,
//!  because a fixture cannot put a real child in a control group of its own.
//!  One control states a record read instead,
//!  because a refused record is the other way a holder of the command's own namespace stays unweighed,
//!  and it plants that refusal where the release reads the kernel.
//!  The statements that a signal was never sent are read from the child's own state and not from a log:
//!  the holder such a control says nothing reached runs with the default disposition of both signals the act can send,
//!  so a `SIGTERM` would end it and a `SIGKILL` could not be ignored,
//!  and the child still standing after the act returned is the observation that nothing was sent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = thePathHoldersTheCommandEnds(aRequest(holders, requester, chain, set, namespaces), () => {});
//! made.lines[0]; // 'two forces were given, so this removal ended process 4242 (...) …'
//! ```

use super::TheHoldersTheCommandEndsBeforeThePlan;
use super::the_acts_word;
use super::the_path_holders_the_command_ends;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHeldMount;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::{
    let_the_task_end_be_noticed,
    refuse_the_next_signal_with,
    state_the_task_has_not_ended,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::spawn_owned_quiet;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_chain_walk::{
    AProcessRecordRead,
    CallerChain,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::CallerIdentity;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::TimeoutWindow;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::TheNeverEndSet;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_the_commands_namespace_has::{
    APathHolderTheCommandsNamespaceHas,
    AReadThatShowsAPathHolder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::WhatTheRemovalHasChanged;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
    WhyTheTaskWasNotRead,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;
use std::time::Duration;

///  The slot every sentence these controls read spells.
const SLOT: &str = "fix-flaky-test";

///  The clone's own name in these controls.
const A_DATASET: &str = "pool/slots/fix-flaky-test";

///  The command's own mount namespace,
///  as these controls state it.
const A_NAMESPACE: &str = "mnt:[4026532001]";

///  The mount the command's own namespace keeps the clone at.
const A_MOUNT: u64 = 47;

///  The clone's mount point in the command's own namespace.
const A_MOUNT_POINT: &str = "/srv/slot";

///  The clone's mounts in the command's own namespace,
///  as one scan read them.
fn the_mounts() -> &'static [AHeldMount] {
    static THE_MOUNTS: std::sync::OnceLock<Vec<AHeldMount>> = std::sync::OnceLock::new();
    return THE_MOUNTS
        .get_or_init(|| {
            return vec![AHeldMount {
                mount_id: A_MOUNT,
                mount_point: PathBuf::from(A_MOUNT_POINT),
            }];
        })
        .as_slice();
}

///  The request the act answers,
///  which is the plan's own unmount nonce.
const THE_NONCE: &str = "00112233445566778899aabbccddeeff";

///  The process table these controls read their children's records from,
///  which is the kernel's own.
const THE_PROCESS_TABLE: &str = "/proc";

///  The unified control-group line every stated task printed,
///  which names a group the never-end set does not hold,
///  so a holder is spared only by the half the control arms.
const A_GROUP_OUTSIDE_THE_SET: &str = "0::/user.slice/user-1000.slice/session-9.scope";

///  The one unit these controls state for the half that spares a holder by its group,
///  which is the group the command's own line printed.
const THE_COMMANDS_OWN_GROUP: &str = "/user.slice/user-1000.slice/run-1.scope";

///  The boot the identity of these controls states,
///  which is a word and not the shape of a boot's own identifier:
///  the branch's scan refuses a version-4 identifier's shape on any line a round adds,
///  and no line of an ending reads this field.
const A_BOOT_THIS_CONTROL_STATES: &str = "a boot this control states";

///  The bit of a process's ignored-signal mask that `SIGTERM` (15) occupies.
const TERM_IGNORED_BIT: u64 = 1 << (15 - 1);

///  How long a control waits for a child the act ended,
///  which is far past the window the act itself keeps.
const TWO_SECONDS: Duration = Duration::from_secs(2);

///  The window the act runs with here,
///  because a control must not spend the shipped wait.
fn a_short_window() -> TimeoutWindow {
    return TimeoutWindow::at(Duration::from_millis(120), Duration::from_millis(10));
}

///  The kernel's own reader of one process record,
///  which the release also hands the act.
fn the_kernels_records(pid: i32) -> ReadOutcome {
    return read_process_record(Path::new(THE_PROCESS_TABLE), pid);
}

///  What the kernel answers a read this account may not make,
///  spelled the way the producer spells it:
///  `the_live_process_table.rs`'s `why_the_task_was_not_read` answers `error.to_string()`,
///  so this text is `std::io::Error`'s own for `EACCES` and not a hand-written stand-in.
fn permission_denied() -> String {
    return std::io::Error::from_raw_os_error(libc::EACCES).to_string();
}

/// What:
///  The reads of one stated task's own files,
///  with the control-group line the control states.
/// Why:
///  Only the control-group line decides whether the never-end set spares a holder by the group it runs in,
///  and no fixture can put a real child in a group of its own,
///  so that one read is stated while the record beside it is the kernel's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStatedControlGroup { constructor(readonly line: string) {} theControlGroupLineOf() { return this.line; } }
/// ```
struct AStatedControlGroup {
    ///  The unified line the stated task printed,
    ///  or the refusal the read answered.
    answer: Result<String, WhyTheTaskWasNotRead>,
}

impl AHolderNamespacesTasks for AStatedControlGroup {
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        return Ok(Vec::new());
    }

    fn why_this_task_holds(
        &self,
        _task: &Path,
        _mount_points: &[PathBuf],
    ) -> TaskHolds {
        return TaskHolds::DoesNotHold;
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Ok(String::from(A_NAMESPACE));
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return self.answer.clone();
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return false;
    }
}

/// What:
///  The reads of the same stated task's own files,
///  where one named task's control-group line is the one this account may not read.
/// Why:
///  A removal meets both states in one read of one clone:
///  a holder it may end and a holder it cannot weigh,
///  and the recorded choice for the second is that the act goes on and names it
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  the paragraph on issue 6821 that begins "The session takes the reader's option B instead"),
///  so the control needs one line refused and one line answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AGroupLineRefusedForOneTask { constructor(readonly refused: number, readonly at: string, readonly answer: string, readonly forTheOthers: string) {} }
/// ```
struct AGroupLineRefusedForOneTask {
    ///  The number of the one task whose control-group line is refused,
    ///  which the task's own folder names.
    refused: i32,
    ///  The file the refusal is about,
    ///  as the producer names it:
    ///  the task's own `cgroup` file.
    at: String,
    ///  What the kernel answered,
    ///  spelled the way the producer spells an answer.
    answer: String,
    ///  The unified line every other task printed,
    ///  which names a group the never-end set does not hold.
    for_the_others: String,
}

impl AHolderNamespacesTasks for AGroupLineRefusedForOneTask {
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        return Ok(Vec::new());
    }

    fn why_this_task_holds(
        &self,
        _task: &Path,
        _mount_points: &[PathBuf],
    ) -> TaskHolds {
        return TaskHolds::DoesNotHold;
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Ok(String::from(A_NAMESPACE));
    }

    /// What:
    ///  The refusal for the one task the control names and the stated line for every other task.
    /// Why:
    ///  The act reads this file by the task's own folder,
    ///  so the control tells its two holders apart by the number that folder ends in,
    ///  and it answers the refusal only for the holder it means.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const pid = Number(task.split('/').at(-1));
    /// return pid === this.refused ? err({ at: this.at, answer: this.answer }) : ok(this.forTheOthers);
    /// ```
    fn the_control_group_line_of(
        &self,
        task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        // What: the number the task's own folder ends in, which is the number the act reads that folder by.
        // Why:  the trait's read takes the folder, and the control has to know which of its two children it is
        //  answering for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = Number(task.split('/').at(-1));
        // ```
        let named: Option<i32> = task
            .file_name()
            .and_then(|name| return name.to_str())
            .and_then(|name| return name.parse::<i32>().ok());
        if named == Some(self.refused) {
            return Err(WhyTheTaskWasNotRead::Refused {
                at: self.at.clone(),
                answer: self.answer.clone(),
            });
        }
        return Ok(self.for_the_others.clone());
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return false;
    }
}

///  Start one child that runs `body` under `sh -c`,
///  in a process group of its own,
///  and answer its record and the child itself.
/// Why:
///  The child leads its own group,
///  which the test thread's fixtures kill when the thread ends,
///  so a `sleep` a body starts behind its shell goes with the test instead of outliving it,
///  and the record is the kernel's own answer about the number the pin proves.
fn start_child(body: &str) -> (ProcessRecord, Child) {
    let mut command: std::process::Command = std::process::Command::new("sh");
    command.arg("-c").arg(body);
    let child: Child = spawn_owned_quiet(&mut command).expect("a child starts");
    let pid: i32 = i32::try_from(child.id()).expect("a child's number fits");
    let record: ProcessRecord = match read_process_record(Path::new(THE_PROCESS_TABLE), pid) {
        ReadOutcome::Found(record) => record,
        _other => panic!("the child this control started has a record"),
    };
    return (record, child);
}

///  Wait until a child has installed the dispositions its body sets,
///  bounded,
///  because a shell that has not yet run its `trap` is a shell `SIGTERM` still reaches.
fn wait_until_term_is_ignored(pid: i32) {
    let mut waited: Duration = Duration::ZERO;
    while waited < TWO_SECONDS {
        let text: String = std::fs::read_to_string(format!("{THE_PROCESS_TABLE}/{pid}/status"))
            .unwrap_or_default();
        let ignores: bool = text
            .lines()
            .find(|line| return line.starts_with("SigIgn:"))
            .is_some_and(|line| {
                let mask: u64 =
                    u64::from_str_radix(line.trim_start_matches("SigIgn:").trim(), 16).unwrap_or(0);
                return (mask & TERM_IGNORED_BIT) != 0;
            });
        if ignores {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
        waited += Duration::from_millis(5);
    }
    panic!("the child {pid} never ignored SIGTERM, which this control needs");
}

///  One row of round C1's read about a child this control started.
fn a_row_of_a_child_that(
    record: &ProcessRecord,
    how: AReadThatShowsAPathHolder,
) -> APathHolderTheCommandsNamespaceHas {
    return APathHolderTheCommandsNamespaceHas {
        proved: AHolderProvedEndable {
            kind: HolderKind::PathHolder,
            pid: record.pid,
            started: record.started,
        },
        command: String::from(record.command.text()),
        session: record.session,
        mount_point: PathBuf::from(A_MOUNT_POINT),
        how,
    };
}

///  The process that asks for a removal in these controls,
///  which is the test's own process:
///  its record is readable,
///  nothing here signals it,
///  and every row of a holder names another number than its own and its session's,
///  so the set and the protected set spare none of them.
fn the_one_that_asks() -> CallerIdentity {
    let mine: i32 = i32::try_from(std::process::id()).expect("a process number fits");
    let record: ProcessRecord = the_record_of(mine);
    return CallerIdentity {
        nonce: RequestNonce::parse(THE_NONCE).expect("the control's nonce is canonical"),
        pid: record.pid,
        started: record.started,
        parent: record.parent,
        parent_started: the_record_of(record.parent).started,
        boot: String::from(A_BOOT_THIS_CONTROL_STATES),
    };
}

///  The kernel's record of one process this control may read.
fn the_record_of(pid: i32) -> ProcessRecord {
    return match read_process_record(Path::new(THE_PROCESS_TABLE), pid) {
        ReadOutcome::Found(record) => record,
        _other => panic!("the process {pid} has a record this control may read"),
    };
}

///  The walk from the command to the first process,
///  stated with the process that asks as its only member,
///  so the command's protected set names no child of this control.
fn a_chain_that_spares_no_child(requester: &CallerIdentity) -> CallerChain {
    return CallerChain {
        caller: the_record_of(requester.pid),
        ancestors: Vec::new(),
    };
}

///  A set that spares none of these controls' rows.
fn a_set_that_spares_no_child(requester: &CallerIdentity) -> TheNeverEndSet {
    return TheNeverEndSet::of(the_record_of(requester.pid), None, None);
}

///  A set whose own caller is one child,
///  which is the half that spares it.
fn a_set_whose_caller_is(record: &ProcessRecord) -> TheNeverEndSet {
    return TheNeverEndSet::of(
        record.clone(),
        None,
        Some(String::from(THE_COMMANDS_OWN_GROUP)),
    );
}

///  One pre-plan ending's whole question,
///  over the holders and the values the control states.
///  The two readers are the control's to state:
///  the process records are the kernel's unless a control plants a refused one,
///  and the control-group lines are stated,
///  because a fixture cannot put a real child in a control group of its own.
fn a_request<'a>(
    holders: &'a [APathHolderTheCommandsNamespaceHas],
    requester: &'a CallerIdentity,
    chain: &'a CallerChain,
    set: &'a TheNeverEndSet,
    namespaces: &'a dyn AHolderNamespacesTasks,
    read: &'a dyn AProcessRecordRead,
) -> TheHoldersTheCommandEndsBeforeThePlan<'a> {
    return TheHoldersTheCommandEndsBeforeThePlan {
        slot: SLOT,
        dataset: A_DATASET,
        namespace: A_NAMESPACE,
        mounts: the_mounts(),
        holders,
        requester,
        records_root: Path::new(THE_PROCESS_TABLE),
        window: a_short_window(),
        read,
        namespaces,
        chain,
        set,
        changed: WhatTheRemovalHasChanged::NothingYet,
    };
}

///  The wait every request above is given,
///  which is the stage's own pause and a real one:
///  a control that returned at once would read a holder as still there before the kernel had delivered the signal it was sent,
///  and the ending it asserts would be the control's own hurry.
fn the_windows_wait(pause: Duration) {
    std::thread::sleep(pause);
}

/// What:
///  A holder of the command's own namespace is ended through the pin,
///  and the act's own two lines name the process,
///  the read and the ending.
/// Why:
///  This is the whole of what the round adds:
///  a shell standing in the clone keeps its unmount refused,
///  and the removal ends it before the plan with the words the act already prints after the plan.
#[test]
fn an_ending_of_a_path_holder_prints_the_acts_own_two_lines() {
    let (record, child) = start_child("exec sleep 30");
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![a_row_of_a_child_that(
        &record,
        AReadThatShowsAPathHolder::OpenFile,
    )];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
    let namespaces: AStatedControlGroup = AStatedControlGroup {
        answer: Ok(String::from(A_GROUP_OUTSIDE_THE_SET)),
    };
    let made = the_path_holders_the_command_ends(
        &a_request(
            holders.as_slice(),
            &requester,
            &chain,
            &set,
            &namespaces,
            &the_kernels_records,
        ),
        &mut the_windows_wait,
    )
    .expect("a holder the removal may end is ended");
    assert_eq!(made.lines.len(), 2, "one ending leaves two lines: {made:?}");
    assert!(
        made.lines[0].starts_with("two forces were given, so this removal ended process "),
        "the sentence is the act's own: {}",
        made.lines[0]
    );
    assert!(
        made.lines[0].contains("through an open file (exited-after-the-ask)"),
        "the sentence names the read and the ending: {}",
        made.lines[0]
    );
    assert!(
        made.lines[1].contains("mount=47 pid=")
            && made.lines[1]
                .contains("found-by='open-file' signals='TERM' result=exited-after-the-ask"),
        "the record names the mount, the read, the ask and the ending: {}",
        made.lines[1]
    );
    assert!(
        wait_within(child, TWO_SECONDS).is_ok(),
        "the child the act asked out ended inside {TWO_SECONDS:?}"
    );
}

/// What:
///  A holder the never-end set spares is refused in the act's own sentence,
///  and it is never signalled.
/// Why:
///  The reason a half gives and the state the removal is in are the two things a person needs,
///  and a signal sent before that refusal would end a process the removal may never end.
///  The child's own state says no signal reached it:
///  its body ignores `SIGTERM`,
///  so it is still there afterwards.
#[test]
fn a_holder_the_set_spares_is_refused_and_never_signalled() {
    let (record, mut child) = start_child("trap '' TERM; /bin/sleep 30; :");
    wait_until_term_is_ignored(record.pid);
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![a_row_of_a_child_that(
        &record,
        AReadThatShowsAPathHolder::WorkingDirectory,
    )];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_whose_caller_is(&record);
    let namespaces: AStatedControlGroup = AStatedControlGroup {
        answer: Ok(String::from(A_GROUP_OUTSIDE_THE_SET)),
    };
    let refusal = the_path_holders_the_command_ends(
        &a_request(
            holders.as_slice(),
            &requester,
            &chain,
            &set,
            &namespaces,
            &the_kernels_records,
        ),
        &mut the_windows_wait,
    )
    .expect_err("a holder the set spares stops the act");
    assert!(
        refusal
            .said
            .contains("and that process is a task of the unit "),
        "the act's own reason for the half: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains("nothing was ended"),
        "the sentence says nothing was ended: {}",
        refusal.said
    );
    assert!(
        refusal
            .said
            .contains("Nothing was changed and nothing was ended"),
        "the state the removal is still in: {}",
        refusal.said
    );
    assert!(
        refusal
            .said
            .contains("this removal has unmounted nothing at"),
        "the pre-plan state names the slot: {}",
        refusal.said
    );
    assert!(
        child.try_wait().expect("the child's state reads").is_none(),
        "no signal reached the holder the set spares"
    );
    let _killed: std::io::Result<()> = child.kill();
}

/// What:
///  A holder whose end the kernel did not notice is reported as one the act could not end,
///  with the word the stage answered and the state the removal is still in.
/// Why:
///  A pidfd gives its notice of an end however the task ended,
///  so the one answer a killed task never gives a control here is "still there",
///  which is why the stage's own control states that answer with the switch this control arms (`blocker_end_tests.rs`).
///  The task itself does end:
///  the switch withholds the notice and changes nothing about the kernel,
///  and this control reaps the child it killed.
#[test]
fn a_holder_whose_end_the_kernel_did_not_notice_is_refused() {
    let (record, child) = start_child("trap '' TERM; /bin/sleep 30; :");
    wait_until_term_is_ignored(record.pid);
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![a_row_of_a_child_that(
        &record,
        AReadThatShowsAPathHolder::Mapping,
    )];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
    let namespaces: AStatedControlGroup = AStatedControlGroup {
        answer: Ok(String::from(A_GROUP_OUTSIDE_THE_SET)),
    };
    state_the_task_has_not_ended();
    let answered = the_path_holders_the_command_ends(
        &a_request(
            holders.as_slice(),
            &requester,
            &chain,
            &set,
            &namespaces,
            &the_kernels_records,
        ),
        &mut the_windows_wait,
    );
    let_the_task_end_be_noticed();
    let refusal = answered.expect_err("a holder the act could not end stops the act");
    assert!(
        refusal.said.contains("(survived)"),
        "the sentence names the holder and the ending it gave: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains("It ended no holder."),
        "the act ended nothing it may claim: {}",
        refusal.said
    );
    assert!(
        refusal
            .said
            .contains("this removal has unmounted nothing at"),
        "the state the removal is still in: {}",
        refusal.said
    );
    assert!(
        wait_within(child, TWO_SECONDS).is_ok(),
        "the child the kill ended is reaped by this control, whatever the notice said"
    );
}

/// What:
///  The ask the kernel refused is reported as an ending the act could not make,
///  and the lines of the holder it did end are kept beside it.
/// Why:
///  A signal the kernel refuses is no ending,
///  and the report must not credit the removal with one;
///  the other holder's ending is the part no later command restores,
///  so a sentence that dropped it would hide what the act had already done.
#[test]
fn a_holder_whose_ask_the_kernel_refused_is_reported_beside_the_endings_it_made() {
    let (refused, mut refused_child) = start_child("exec sleep 30");
    let (ended, ended_child) = start_child("exec sleep 30");
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![
        a_row_of_a_child_that(&refused, AReadThatShowsAPathHolder::RunningProgram),
        a_row_of_a_child_that(&ended, AReadThatShowsAPathHolder::OpenFile),
    ];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
    let namespaces: AStatedControlGroup = AStatedControlGroup {
        answer: Ok(String::from(A_GROUP_OUTSIDE_THE_SET)),
    };
    refuse_the_next_signal_with(libc::EPERM);
    let refusal = the_path_holders_the_command_ends(
        &a_request(
            holders.as_slice(),
            &requester,
            &chain,
            &set,
            &namespaces,
            &the_kernels_records,
        ),
        &mut the_windows_wait,
    )
    .expect_err("a holder the act could not signal stops the act");
    assert!(
        refusal.said.contains("(unproven)"),
        "the sentence names the ending the stage could not prove: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains("It ended:"),
        "the lines of the holder it ended are kept: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains("result=exited-after-the-ask"),
        "the ending it made is named: {}",
        refusal.said
    );
    // What: the sentence names the process it ended, which is what the stop says it did.
    // Why:  a person reading the stop has to know which process went, because no later command restores one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).toContain(`process ${ended.pid} (`);
    // ```
    assert!(
        refusal
            .said
            .contains(format!("process {} (", ended.pid).as_str()),
        "the sentence names the process it ended: {}",
        refusal.said
    );
    // What: the same message never denies the change it made.
    // Why:  the clause under the ending lines said nothing was changed, which is false of this stop,
    //       and the state the request carries here is the one before any act of force, because no lock was deleted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(said).not.toContain('Nothing was changed');
    // expect(said).toContain('Nothing was destroyed');
    // ```
    assert!(
        !refusal.said.contains("Nothing was changed"),
        "the stop does not say nothing was changed after it ended a process: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains("Nothing was destroyed"),
        "the stop says what it did not do, which is destroy a clone: {}",
        refusal.said
    );
    assert!(
        refused_child
            .try_wait()
            .expect("the child's state reads")
            .is_none(),
        "the holder whose ask was refused is still there"
    );
    assert!(
        wait_within(ended_child, TWO_SECONDS).is_ok(),
        "the other holder ended, which is the ending the sentence names"
    );
    let _killed: std::io::Result<()> = refused_child.kill();
}

/// What:
///  A holder that had gone before the act weighed it leaves no line,
///  and the act goes on with nothing ended.
/// Why:
///  A process that ended holds nothing,
///  and a line for an ending the act never made would claim one.
#[test]
fn a_holder_that_had_gone_leaves_no_line() {
    let (record, mut gone_child) = start_child("exec sleep 30");
    let _killed: std::io::Result<()> = gone_child.kill();
    assert!(
        wait_within(gone_child, TWO_SECONDS).is_ok(),
        "the child this control starts ends before the act weighs it"
    );
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![a_row_of_a_child_that(
        &record,
        AReadThatShowsAPathHolder::OpenFile,
    )];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
    let namespaces: AStatedControlGroup = AStatedControlGroup {
        answer: Ok(String::from(A_GROUP_OUTSIDE_THE_SET)),
    };
    let made = the_path_holders_the_command_ends(
        &a_request(
            holders.as_slice(),
            &requester,
            &chain,
            &set,
            &namespaces,
            &the_kernels_records,
        ),
        &mut the_windows_wait,
    )
    .expect("a holder that had gone is no refusal");
    assert!(
        made.lines.is_empty(),
        "a holder that had gone leaves no line: {made:?}"
    );
}

/// What:
///  A holder whose own control-group line this account may not read is named in the removal's own line for a task it could not weigh,
///  is never signalled,
///  and the act goes on to end the holder it could read.
/// Why:
///  The recorded choice for this state is the one the weighing of issue 6821 took:
///  the removal goes on as it does today,
///  the process it could not weigh is not signalled,
///  and the report gains a line that names it,
///  the file the kernel refused and the kernel's answer
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  the paragraph on issue 6821 that begins "The session takes the reader's option B instead").
///  The holder's own state says no signal reached it:
///  its body is a plain `sleep` with both signals at their default,
///  so a `SIGTERM` would have ended it and a `SIGKILL` could not be ignored.
///  The other holder's ending is the part no later command restores,
///  so the control asserts both.
#[test]
fn a_holder_whose_own_line_could_not_be_read_is_named_and_the_act_goes_on() {
    // What: the holder this account may not weigh, whose body ignores the ask so that a signal would leave a mark.
    // Why:  the act must send it nothing, and a child that ignored `SIGTERM` and is still there afterwards is what
    //  says so without reading a log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [unweighed, unweighedChild] = startChild("trap '' TERM; /bin/sleep 30; :");
    // ```
    let (unweighed, mut unweighed_child) = start_child("exec sleep 30");
    let (ended, ended_child) = start_child("exec sleep 30");
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![
        a_row_of_a_child_that(&unweighed, AReadThatShowsAPathHolder::Socket),
        a_row_of_a_child_that(&ended, AReadThatShowsAPathHolder::OpenFile),
    ];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
    let refused_at: String = format!("/proc/{}/cgroup", unweighed.pid);
    let answer: String = permission_denied();
    let namespaces: AGroupLineRefusedForOneTask = AGroupLineRefusedForOneTask {
        refused: unweighed.pid,
        at: refused_at.clone(),
        answer: answer.clone(),
        for_the_others: String::from(A_GROUP_OUTSIDE_THE_SET),
    };
    let made = the_path_holders_the_command_ends(
        &a_request(
            holders.as_slice(),
            &requester,
            &chain,
            &set,
            &namespaces,
            &the_kernels_records,
        ),
        &mut the_windows_wait,
    )
    .expect("a holder this account may not weigh is no refusal of the act");
    assert_eq!(
        made.lines.len(),
        3,
        "one line for the task it could not weigh and two for the ending it made: {made:?}"
    );
    let named: &String = &made.lines[0];
    for part in [
        format!("task {} of mount namespace {A_NAMESPACE}", unweighed.pid),
        String::from("could not be weighed"),
        refused_at.clone(),
        answer.clone(),
        String::from("this removal did not end it, and it may still hold the clone"),
    ] {
        assert!(
            named.contains(part.as_str()),
            "the line says {part}: {named}"
        );
    }
    assert!(
        made.lines[1].starts_with("two forces were given, so this removal ended process "),
        "the holder it could read is ended in the act's own sentence: {made:?}"
    );
    assert!(
        made.lines[1].contains(format!("ended process {} ", ended.pid).as_str()),
        "the sentence names the holder the act could read: {made:?}"
    );
    assert!(
        wait_within(ended_child, TWO_SECONDS).is_ok(),
        "the holder the act could read ended inside {TWO_SECONDS:?}"
    );
    assert!(
        unweighed_child
            .try_wait()
            .expect("the child's state reads")
            .is_none(),
        "no signal reached the holder whose own line could not be read"
    );
    let _killed: std::io::Result<()> = unweighed_child.kill();
}

/// What:
///  A holder whose own record this account may not read is named the same way,
///  is never signalled,
///  and the act goes on with the holder it could read.
/// Why:
///  The record is the other file a holder of the command's own namespace is weighed by,
///  and a record this account may not read is no proof that the set spares the process and no proof that it ended,
///  so the same recorded choice decides it:
///  the act names it and signals nothing to it.
///  The refusal is planted at the reader the release answers from the kernel,
///  because no fixture can make the kernel refuse this account its own child's record.
#[test]
fn a_holder_whose_record_could_not_be_read_is_named_and_the_act_goes_on() {
    let (unweighed, mut unweighed_child) = start_child("exec sleep 30");
    let (ended, ended_child) = start_child("exec sleep 30");
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![
        a_row_of_a_child_that(&unweighed, AReadThatShowsAPathHolder::RunningProgram),
        a_row_of_a_child_that(&ended, AReadThatShowsAPathHolder::OpenFile),
    ];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
    let namespaces: AStatedControlGroup = AStatedControlGroup {
        answer: Ok(String::from(A_GROUP_OUTSIDE_THE_SET)),
    };
    // What: the kernel's own reader, with the one holder's record refused as a read this account may not make.
    // Why:  the refusal has to be the one the release's own read answers,
    //  and a closure over the kernel's reader keeps every other holder's record the kernel's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = (pid) => pid === unweighed.pid ? { kind: 'blind', errno: 13, word: 'holder-blind' } : kernelRecord(pid);
    // ```
    let read = |pid: i32| -> ReadOutcome {
        if pid == unweighed.pid {
            return ReadOutcome::Blind {
                errno: libc::EACCES,
                word: RefusalWord::HolderBlind,
            };
        }
        return the_kernels_records(pid);
    };
    let refused_at: String = format!("{THE_PROCESS_TABLE}/{}/stat", unweighed.pid);
    let answer: String = format!(
        "{}: errno {}",
        RefusalWord::HolderBlind.word(),
        libc::EACCES
    );
    let made = the_path_holders_the_command_ends(
        &a_request(
            holders.as_slice(),
            &requester,
            &chain,
            &set,
            &namespaces,
            &read,
        ),
        &mut the_windows_wait,
    )
    .expect("a record this account may not read is no refusal of the act");
    assert_eq!(
        made.lines.len(),
        3,
        "one line for the task it could not weigh and two for the ending it made: {made:?}"
    );
    let named: &String = &made.lines[0];
    for part in [
        format!("task {} of mount namespace {A_NAMESPACE}", unweighed.pid),
        String::from("could not be weighed"),
        refused_at.clone(),
        answer.clone(),
    ] {
        assert!(
            named.contains(part.as_str()),
            "the line says {part}: {named}"
        );
    }
    assert!(
        made.lines[1].contains(format!("ended process {} ", ended.pid).as_str()),
        "the act ended the holder it could read: {made:?}"
    );
    assert!(
        wait_within(ended_child, TWO_SECONDS).is_ok(),
        "the holder the act could read ended inside {TWO_SECONDS:?}"
    );
    assert!(
        unweighed_child
            .try_wait()
            .expect("the child's state reads")
            .is_none(),
        "no signal reached the holder whose record could not be read"
    );
    let _killed: std::io::Result<()> = unweighed_child.kill();
}

/// What:
///  A holder this account may not read keeps its line when the act stops at a holder it could not end,
///  and the two holders the act ends nothing of are told apart.
/// Why:
///  A refused act answers one sentence where an act that goes on answers its lines,
///  and a task the act could not weigh is no part of that refusal:
///  without this its line goes with the endings a refusal drops,
///  which is the loss the child's own act guards against (issue 6821).
///  The holder the kernel refused to let the act notice is the one the stage reports as still there,
///  and the switch this control arms withholds that notice without changing the kernel
///  (`blocker_end_tests.rs`).
#[test]
fn a_holder_this_account_may_not_read_keeps_its_line_when_the_act_stops() {
    let (unweighed, mut unweighed_child) = start_child("exec sleep 30");
    let (survivor, survivor_child) = start_child("trap '' TERM; /bin/sleep 30; :");
    wait_until_term_is_ignored(survivor.pid);
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![
        a_row_of_a_child_that(&unweighed, AReadThatShowsAPathHolder::Socket),
        a_row_of_a_child_that(&survivor, AReadThatShowsAPathHolder::Mapping),
    ];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
    let refused_at: String = format!("/proc/{}/cgroup", unweighed.pid);
    let answer: String = permission_denied();
    let namespaces: AGroupLineRefusedForOneTask = AGroupLineRefusedForOneTask {
        refused: unweighed.pid,
        at: refused_at.clone(),
        answer: answer.clone(),
        for_the_others: String::from(A_GROUP_OUTSIDE_THE_SET),
    };
    state_the_task_has_not_ended();
    let answered = the_path_holders_the_command_ends(
        &a_request(
            holders.as_slice(),
            &requester,
            &chain,
            &set,
            &namespaces,
            &the_kernels_records,
        ),
        &mut the_windows_wait,
    );
    let_the_task_end_be_noticed();
    let refusal = answered.expect_err("a holder the act could not end stops the act");
    assert!(
        refusal.said.contains(
            format!(
                "task {} of mount namespace {A_NAMESPACE} could not be weighed",
                unweighed.pid
            )
            .as_str()
        ),
        "the line of the task it could not weigh is kept: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains(refused_at.as_str()) && refusal.said.contains(answer.as_str()),
        "that line still names the file and the kernel's answer: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains("(survived)"),
        "the sentence still says which holder it could not end: {}",
        refusal.said
    );
    assert!(
        unweighed_child
            .try_wait()
            .expect("the child's state reads")
            .is_none(),
        "no signal reached the holder this account may not read, whose body would have ended on the ask"
    );
    let _killed: std::io::Result<()> = unweighed_child.kill();
    assert!(
        wait_within(survivor_child, TWO_SECONDS).is_ok(),
        "the child the kill ended is reaped by this control, whatever the notice said"
    );
}

/// What:
///  A removal whose only holder is one this account may not read goes on with nothing ended,
///  and answers that holder's line alone.
/// Why:
///  Nothing proves such a holder holds nothing,
///  so its line is owed even where the act ends no holder at all;
///  the empty list an act with no endable holder answers must not be read as "nothing was passed over".
#[test]
fn a_removal_whose_only_holder_may_not_be_read_answers_its_line_and_ends_nothing() {
    let (unweighed, mut unweighed_child) = start_child("exec sleep 30");
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![a_row_of_a_child_that(
        &unweighed,
        AReadThatShowsAPathHolder::Socket,
    )];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
    let refused_at: String = format!("/proc/{}/cgroup", unweighed.pid);
    let answer: String = permission_denied();
    let namespaces: AGroupLineRefusedForOneTask = AGroupLineRefusedForOneTask {
        refused: unweighed.pid,
        at: refused_at.clone(),
        answer: answer.clone(),
        for_the_others: String::from(A_GROUP_OUTSIDE_THE_SET),
    };
    let made = the_path_holders_the_command_ends(
        &a_request(
            holders.as_slice(),
            &requester,
            &chain,
            &set,
            &namespaces,
            &the_kernels_records,
        ),
        &mut the_windows_wait,
    )
    .expect("a holder this account may not weigh is no refusal of the act");
    assert_eq!(
        made.lines.len(),
        1,
        "the act ended nothing, so the one line is the task it could not weigh: {made:?}"
    );
    assert!(
        made.lines[0].contains(refused_at.as_str()) && made.lines[0].contains(answer.as_str()),
        "the line names the file and the kernel's answer: {made:?}"
    );
    assert!(
        unweighed_child
            .try_wait()
            .expect("the child's state reads")
            .is_none(),
        "no signal reached the holder this account may not read, whose body would have ended on the ask"
    );
    let _killed: std::io::Result<()> = unweighed_child.kill();
}

/// What:
///  A holder this account may not read keeps its line when the act stops at a holder the never-end set spares,
///  which is a refusal the weighing makes while it is still reading the holders.
/// Why:
///  That refusal is returned from the weighing loop rather than from the act's own tail,
///  so it is a different exit and a different place for the line to be dropped:
///  a task the act could not weigh is no part of a refusal that names a holder the set spares,
///  and the person who reads the stop still has to be told which process was passed over.
#[test]
fn a_holder_this_account_may_not_read_keeps_its_line_when_the_set_spares_another() {
    let (unweighed, mut unweighed_child) = start_child("exec sleep 30");
    let (spared, mut spared_child) = start_child("trap '' TERM; /bin/sleep 30; :");
    wait_until_term_is_ignored(spared.pid);
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![
        a_row_of_a_child_that(&unweighed, AReadThatShowsAPathHolder::Socket),
        a_row_of_a_child_that(&spared, AReadThatShowsAPathHolder::WorkingDirectory),
    ];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_whose_caller_is(&the_record_of(spared.pid));
    let refused_at: String = format!("/proc/{}/cgroup", unweighed.pid);
    let answer: String = permission_denied();
    let namespaces: AGroupLineRefusedForOneTask = AGroupLineRefusedForOneTask {
        refused: unweighed.pid,
        at: refused_at.clone(),
        answer: answer.clone(),
        for_the_others: String::from(A_GROUP_OUTSIDE_THE_SET),
    };
    let refusal = the_path_holders_the_command_ends(
        &a_request(
            holders.as_slice(),
            &requester,
            &chain,
            &set,
            &namespaces,
            &the_kernels_records,
        ),
        &mut the_windows_wait,
    )
    .expect_err("a holder the set spares stops the act");
    assert!(
        refusal
            .said
            .contains("and that process is a task of the unit "),
        "the sentence is the act's own about the half: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains(
            format!(
                "task {} of mount namespace {A_NAMESPACE} could not be weighed",
                unweighed.pid
            )
            .as_str()
        ) && refusal.said.contains(answer.as_str()),
        "the line of the task it could not weigh stands before it: {}",
        refusal.said
    );
    assert!(
        refusal.said.starts_with("two forces were given, and task "),
        "the passed-over task comes first, as the report orders the two lists: {}",
        refusal.said
    );
    assert!(
        unweighed_child
            .try_wait()
            .expect("the child's state reads")
            .is_none(),
        "no signal reached the holder this account may not read, whose body would have ended on the ask"
    );
    let _killed: std::io::Result<()> = unweighed_child.kill();
    let _killed_spared: std::io::Result<()> = spared_child.kill();
}

/// What:
///  A holder this account may not read keeps its line when the signal stage refuses the request whole.
/// Why:
///  The stage refuses a request naming a kind its table does not end by ending the kind's blockers,
///  and it answers before any signal:
///  the act then files the stage's sentence,
///  and a task it could not weigh is no part of that refusal either,
///  so the line has to stand in front of it.
///  The row's kind is `TasklessNamespace`,
///  whose ending the table gives as `enter-and-take-the-copy-out`.
#[test]
fn a_holder_this_account_may_not_read_keeps_its_line_when_the_stage_refuses_the_request() {
    let (unweighed, mut unweighed_child) = start_child("exec sleep 30");
    let (named, mut named_child) = start_child("trap '' TERM; /bin/sleep 30; :");
    wait_until_term_is_ignored(named.pid);
    let mut a_kind_no_request_ends: APathHolderTheCommandsNamespaceHas =
        a_row_of_a_child_that(&named, AReadThatShowsAPathHolder::Mapping);
    a_kind_no_request_ends.proved.kind = HolderKind::TasklessNamespace;
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![
        a_row_of_a_child_that(&unweighed, AReadThatShowsAPathHolder::Socket),
        a_kind_no_request_ends,
    ];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
    let refused_at: String = format!("/proc/{}/cgroup", unweighed.pid);
    let answer: String = permission_denied();
    let namespaces: AGroupLineRefusedForOneTask = AGroupLineRefusedForOneTask {
        refused: unweighed.pid,
        at: refused_at.clone(),
        answer: answer.clone(),
        for_the_others: String::from(A_GROUP_OUTSIDE_THE_SET),
    };
    let refusal = the_path_holders_the_command_ends(
        &a_request(
            holders.as_slice(),
            &requester,
            &chain,
            &set,
            &namespaces,
            &the_kernels_records,
        ),
        &mut the_windows_wait,
    )
    .expect_err("a request the stage refuses whole stops the act");
    assert!(
        refusal.said.contains("which is not the blockers' end"),
        "the stage's own sentence is filed: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains(
            format!(
                "task {} of mount namespace {A_NAMESPACE} could not be weighed",
                unweighed.pid
            )
            .as_str()
        ) && refusal.said.contains(answer.as_str()),
        "the line of the task it could not weigh stands before it: {}",
        refusal.said
    );
    assert!(
        refusal.said.starts_with("two forces were given, and task "),
        "the passed-over task comes first: {}",
        refusal.said
    );
    assert!(
        unweighed_child
            .try_wait()
            .expect("the child's state reads")
            .is_none(),
        "no signal reached the holder this account may not read, whose body would have ended on the ask"
    );
    assert!(
        named_child
            .try_wait()
            .expect("the child's state reads")
            .is_none(),
        "the stage sent nothing to the holder of the kind it refuses"
    );
    let _killed: std::io::Result<()> = unweighed_child.kill();
    let _killed_named: std::io::Result<()> = named_child.kill();
}

/// What:
///  The two reads this round's vocabulary gained are spelled the same in the act's table and in the table of the read that finds a path holder.
/// Why:
///  A row reported as an existing word would make the sentence false of it,
///  so a running program and a bound socket each need one word in both tables,
///  and the two tables must not drift apart.
#[test]
fn the_two_new_words_are_spelled_the_same_in_both_tables() {
    let pairs: [(&'static str, &'static str); 2] = [
        (
            AReadThatShowsAPathHolder::RunningProgram.word(),
            HowItHolds::RunningProgram.word(),
        ),
        (
            AReadThatShowsAPathHolder::Socket.word(),
            HowItHolds::Socket.word(),
        ),
    ];
    for (ours, the_acts) in pairs {
        assert_eq!(ours, the_acts, "one word for one holding");
    }
    let sentences: [(&'static str, &'static str); 2] = [
        (
            AReadThatShowsAPathHolder::RunningProgram.said(),
            HowItHolds::RunningProgram.said(),
        ),
        (
            AReadThatShowsAPathHolder::Socket.said(),
            HowItHolds::Socket.said(),
        ),
    ];
    for (ours, the_acts) in sentences {
        assert_eq!(ours, the_acts, "one sentence for one holding");
    }
    assert_eq!(
        the_acts_word(AReadThatShowsAPathHolder::RunningProgram),
        HowItHolds::RunningProgram,
        "the read's own word is the act's word"
    );
    assert_eq!(
        the_acts_word(AReadThatShowsAPathHolder::Socket),
        HowItHolds::Socket,
        "the read's own word is the act's word"
    );
}

/// What:
///  The chain one control states of a walk whose caller is the holder itself,
///  so the holder is this command's own process.
/// Why:
///  A control cannot make the test process stand in the clone,
///  because a working directory is the whole process's and the controls hold as threads of one,
///  so the walk's answer is stated and its subject is the row the read weighed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// CallerChain({ caller: holderRecord, ancestors: [] })
/// ```
fn a_chain_whose_caller_is(record: &ProcessRecord) -> CallerChain {
    return CallerChain {
        caller: record.clone(),
        ancestors: Vec::new(),
    };
}

///  The chain one control states of a walk whose session leader is `leader`.
fn a_chain_whose_session_leader_is(leader: i32) -> CallerChain {
    let mut caller: ProcessRecord = the_record_of(std::process::id() as i32);
    caller.session = leader;
    return CallerChain {
        caller,
        ancestors: Vec::new(),
    };
}

///  The chain one control states of a walk one of whose ancestors is `ancestor`.
fn a_chain_whose_ancestor_is(ancestor: &ProcessRecord) -> CallerChain {
    return CallerChain {
        caller: the_record_of(std::process::id() as i32),
        ancestors: vec![ancestor.clone()],
    };
}

/// What:
///  Each kind of holder this command may not end is refused by name,
///  in the words of the kind,
///  with the line to run again,
///  and nothing is signalled to it.
/// Why:
///  The owner's answer of 2026-12-02 makes this a refusal and not a hand-over:
///  a person reads which process to move and which line to type,
///  and the worktree stays mounted with no plan written
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "A two-force removal stops and names its own shell").
///  The three chains are the walk's three answers,
///  and the fourth kind is the command's own process.
///  Red before the round:
///  the same holder was refused in one sentence for both of the first two kinds,
///  which named no line to run and nothing a person could move.
#[test]
fn every_kind_of_holder_the_command_may_not_end_is_refused_by_name_with_the_line_to_run_again() {
    // What: one holder per kind, each a child of this control, with the chain that names it.
    // Why:  the sentence is built from the chain's own answer,
    //  so each kind needs a holder that stands for it and a walk that proves only it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [kind, chain] of [['own', chainOfSelf], ['shell', chainOfLeader], ['above', chainOfAncestor]]) { … }
    // ```
    let (this_command, this_command_child) = start_child("exec sleep 30");
    let (shell, shell_child) = start_child("exec sleep 30");
    let (above, above_child) = start_child("exec sleep 30");
    let cases: Vec<(&str, CallerChain, ProcessRecord, Child)> = vec![
        (
            "this command's own process",
            a_chain_whose_caller_is(&this_command),
            this_command,
            this_command_child,
        ),
        (
            "the shell this command was started from",
            a_chain_whose_session_leader_is(shell.pid),
            shell,
            shell_child,
        ),
        (
            "a process this command was started from",
            a_chain_whose_ancestor_is(&above),
            above,
            above_child,
        ),
    ];
    for (kind, chain, record, mut child) in cases {
        let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![a_row_of_a_child_that(
            &record,
            AReadThatShowsAPathHolder::WorkingDirectory,
        )];
        let requester: CallerIdentity = the_one_that_asks();
        let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
        let namespaces: AStatedControlGroup = AStatedControlGroup {
            answer: Ok(String::from(A_GROUP_OUTSIDE_THE_SET)),
        };
        let refusal = the_path_holders_the_command_ends(
            &a_request(
                holders.as_slice(),
                &requester,
                &chain,
                &set,
                &namespaces,
                &the_kernels_records,
            ),
            &mut the_windows_wait,
        )
        .expect_err("a holder the command may not end stops the act");
        println!("the refusal of the kind `{kind}`:\n{}", refusal.said);
        for part in [
            kind,
            "so this command ended nothing",
            "Nothing was changed and nothing was ended",
            "this removal has unmounted nothing at 'fix-flaky-test'",
            "and no destruction plan was written",
            "git worktree remove --force --force 'fix-flaky-test'",
        ] {
            assert!(
                refusal.said.contains(part),
                "the sentence of the kind `{kind}` says `{part}`: {}",
                refusal.said
            );
        }
        assert!(
            refusal
                .said
                .contains(format!("process {} ", record.pid).as_str()),
            "the sentence names the holder: {}",
            refusal.said
        );
        assert!(
            child
                .try_wait()
                .expect("the holder's state reads")
                .is_none(),
            "no signal reached the holder of the kind `{kind}`"
        );
        let _killed: std::io::Result<()> = child.kill();
    }
}

/// What:
///  The sentence of a request the signal stage refuses whole,
///  read after two forces of the same command deleted a person's lock,
///  says the state the removal is in and never that nothing was changed.
/// Why:
///  The lock's answer stands before this position of the order,
///  so the line naming the lock is printed above this sentence by `the_stop_naming_what_force_did`
///  (`a_stops_first_act.rs`),
///  and a sentence that said nothing was changed would tell the person the opposite of what the same command did
///  (the second-pass read of `0.6.1-alpha.62`,
///  its finding M1).
///  The reach is the state merge C5 named and no control took:
///  a holder whose kind the stage's table does not end by ending its blockers refuses the request whole,
///  before any signal,
///  and a lock two forces delete stands behind it.
#[test]
fn a_stage_that_refuses_the_request_after_a_persons_lock_went_does_not_say_nothing_was_changed() {
    let (named, mut named_child) = start_child("exec sleep 30");
    // What: the row of a holder whose kind the stage's own table does not end by ending its blockers.
    // Why:  the table gives that kind `enter-and-take-the-copy-out`, so a request naming it is refused whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = aRowOfAChildThat(named, 'mapping'); row.proved.kind = 'taskless-namespace';
    // ```
    let mut a_kind_no_request_ends: APathHolderTheCommandsNamespaceHas =
        a_row_of_a_child_that(&named, AReadThatShowsAPathHolder::Mapping);
    a_kind_no_request_ends.proved.kind = HolderKind::TasklessNamespace;
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![a_kind_no_request_ends];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
    let namespaces: AStatedControlGroup = AStatedControlGroup {
        answer: Ok(String::from(A_GROUP_OUTSIDE_THE_SET)),
    };
    // What: the state the removal is in after two forces deleted a person's lock and before this position refused.
    // Why:  that lock is what the sentence must not deny, and the plan it never wrote is what it may still say.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // request.changed = { kind: 'the-clone-stands-at-its-slot', anEarlierRunsPlanStands: false };
    // ```
    let mut request: TheHoldersTheCommandEndsBeforeThePlan<'_> = a_request(
        holders.as_slice(),
        &requester,
        &chain,
        &set,
        &namespaces,
        &the_kernels_records,
    );
    request.changed = WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
        an_earlier_runs_plan_stands: false,
    };
    let refusal = the_path_holders_the_command_ends(&request, &mut the_windows_wait)
        .expect_err("a request the stage refuses whole stops the act");
    assert!(
        refusal.said.contains("which is not the blockers' end"),
        "the stage's own sentence is filed: {}",
        refusal.said
    );
    assert!(
        !refusal.said.contains("Nothing was changed"),
        "the sentence does not say nothing was changed while the person's lock is gone: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains(SLOT),
        "the sentence names the slot the clone stands at: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains("no destruction plan was written"),
        "the sentence says no plan was written, which stands: {}",
        refusal.said
    );
    assert!(
        named_child
            .try_wait()
            .expect("the child's state reads")
            .is_none(),
        "the stage sent nothing to the holder of the kind it refuses"
    );
    let _killed: std::io::Result<()> = named_child.kill();
}

/// What:
///  The sentence of an ending the act could not finish,
///  read after two forces of the same command deleted a person's lock and ended a holder,
///  says the state the removal is in,
///  never says nothing was changed,
///  and never says nothing was ended while it names the process it ended.
/// Why:
///  Two causes meet here,
///  and both are the person's:
///  the lock's answer stands before this position,
///  and the lines of what the act already ended are the part no later command restores.
///  A clause that said nothing was changed would deny the first,
///  and one that said nothing was ended would deny the second in the same breath as the "It ended:"
///  lines above it
///  (the second-pass read of `0.6.1-alpha.62`,
///  its finding M1).
#[test]
fn an_ending_that_did_not_finish_after_a_persons_lock_went_does_not_say_nothing_was_changed() {
    let (refused, mut refused_child) = start_child("exec sleep 30");
    let (ended, ended_child) = start_child("exec sleep 30");
    let holders: Vec<APathHolderTheCommandsNamespaceHas> = vec![
        a_row_of_a_child_that(&refused, AReadThatShowsAPathHolder::RunningProgram),
        a_row_of_a_child_that(&ended, AReadThatShowsAPathHolder::OpenFile),
    ];
    let requester: CallerIdentity = the_one_that_asks();
    let chain: CallerChain = a_chain_that_spares_no_child(&requester);
    let set: TheNeverEndSet = a_set_that_spares_no_child(&requester);
    let namespaces: AStatedControlGroup = AStatedControlGroup {
        answer: Ok(String::from(A_GROUP_OUTSIDE_THE_SET)),
    };
    // What: the single signal this run lets through, refused by the kernel so the act cannot make that ending.
    // Why:  the act then stops at a holder it could not end while the other holder's ending is already made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuseTheNextSignalWith(EPERM);
    // ```
    refuse_the_next_signal_with(libc::EPERM);
    let mut request: TheHoldersTheCommandEndsBeforeThePlan<'_> = a_request(
        holders.as_slice(),
        &requester,
        &chain,
        &set,
        &namespaces,
        &the_kernels_records,
    );
    request.changed = WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
        an_earlier_runs_plan_stands: false,
    };
    let refusal = the_path_holders_the_command_ends(&request, &mut the_windows_wait)
        .expect_err("a holder the act could not signal stops the act");
    assert!(
        refusal.said.contains("It ended:"),
        "the lines of the holder it ended are kept: {}",
        refusal.said
    );
    assert!(
        refusal
            .said
            .contains(format!("process {} (", ended.pid).as_str()),
        "the sentence names the process it ended: {}",
        refusal.said
    );
    assert!(
        !refusal.said.contains("Nothing was changed"),
        "the sentence does not say nothing was changed while the person's lock is gone: {}",
        refusal.said
    );
    assert!(
        !refusal.said.contains("nothing was ended"),
        "the sentence does not say nothing was ended beside the ending it names: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains(SLOT),
        "the sentence names the slot the clone stands at: {}",
        refusal.said
    );
    assert!(
        refusal.said.contains("no destruction plan was written"),
        "the sentence says no plan was written, which stands: {}",
        refusal.said
    );
    assert!(
        wait_within(ended_child, TWO_SECONDS).is_ok(),
        "the other holder ended, which is the ending the sentence names"
    );
    let _killed: std::io::Result<()> = refused_child.kill();
}
