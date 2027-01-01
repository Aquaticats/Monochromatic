//! What:
//!  The controls of the refusals a two-force removal makes before the clone leaves its slot:
//!  a holder whose record the kernel will not answer,
//!  and a holder this account can read and end,
//!  which is no refusal.
//! Why:
//!  The sentences are the weighing's own,
//!  and a control plants a reader because no process of this account gives the kernel cause to refuse one.
//!  The stand-ins are the two reads and not the sentence:
//!  each answer is the shape `read_process_record` builds for the same failure,
//!  and the namespace whose tasks the read lists is stated,
//!  because no mount of a fixture makes a task hold the clone.
//!  Nothing here signals anything:
//!  the holder is a child this control started and the control ends it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal = theRefusalsOfOneRead({ slot, holders, recordsRoot }, blindRead, statedNamespaces);
//! expect(refusal.said).toContain('this removal has unmounted nothing at');
//! ```

use super::TheReadBeforeTheUnmount;
use super::the_refusals_of_one_read;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHolderTheScanNamed;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::RefusalWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::WhatTheRemovalHasChanged;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::{
    NoGroupNamesThisCommand,
    NoUnitNamesThisCommand,
    read_the_command_own_cgroup_path,
    read_the_requesters_unit,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
    WhyTheTaskWasNotRead,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_unit_a_two_force_removal_reads::TheCommandOwnLine;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;

/// The slot every sentence a control reads spells.
const SLOT: &str = "fix-flaky-test";

/// The namespace every holder of these controls is stated in.
const A_NAMESPACE: &str = "mnt:[4026532001]";

/// One holder the scan named,
/// pointing at the task folder a control states.
fn a_holder_whose_task_is(task: PathBuf) -> Vec<AHolderTheScanNamed> {
    return vec![AHolderTheScanNamed {
        at: String::from("namespace mnt:[4026532001] holds it at /srv/holder"),
        namespace: String::from(A_NAMESPACE),
        mounts: Vec::new(),
        task,
    }];
}

/// What:
///  One holder namespace of this control's tasks,
///  stated rather than read.
/// Why:
///  The read below the refusal reads a task's record,
///  its namespace and its holdings,
///  and only a mount of a fixture can make a task hold the clone;
///  the namespace's task list is the seam the act takes for that reason,
///  so a control states the one task it planted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStatedHolderNamespace { constructor(readonly tasks: string[]) {} theProcessesOf() { return this.tasks; } }
/// ```
struct AStatedHolderNamespace {
    /// The tasks of the namespace,
    /// as `/proc` keeps them.
    tasks: Vec<PathBuf>,
}

impl AHolderNamespacesTasks for AStatedHolderNamespace {
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        return Ok(self.tasks.clone());
    }

    fn why_this_task_holds(
        &self,
        _task: &Path,
        _mount_points: &[PathBuf],
    ) -> TaskHolds {
        return TaskHolds::Holds(HowItHolds::WorkingDirectory);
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
        return Ok(String::from(
            "0::/user.slice/user-1000.slice/session-1.scope",
        ));
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return false;
    }
}

/// What:
///  A holder whose record the kernel refuses refuses the removal,
///  and its sentence says the worktree still stands at its slot.
/// Why:
///  That is the state the refusal leaves,
///  and a sentence that claimed a clone had left its slot here would be false of a removal
///  that has written nothing.
#[test]
fn a_blind_record_refuses_with_the_sentence_of_a_removal_that_changed_nothing() {
    let _owner: PathBuf = fixture("before-the-unmount-blind-record");
    let holders: Vec<AHolderTheScanNamed> = a_holder_whose_task_is(PathBuf::from("/proc/4242"));
    let blind = |_pid: i32| {
        return ReadOutcome::Blind {
            errno: libc::EACCES,
            word: RefusalWord::HolderBlind,
        };
    };
    let refused = the_refusals_of_one_read(
        &TheReadBeforeTheUnmount {
            slot: SLOT,
            holders: holders.as_slice(),
            records_root: Path::new("/proc"),
            changed: WhatTheRemovalHasChanged::NothingYet,
        },
        &blind,
        &AStatedHolderNamespace {
            tasks: vec![PathBuf::from("/proc/4242")],
        },
        &the_line_this_command_read(),
    )
    .expect_err("a record the kernel refuses refuses the removal");
    for part in [
        "could not be read",
        "this removal has unmounted nothing at 'fix-flaky-test'",
        "no destruction plan was written",
    ] {
        assert!(
            refused.said.contains(part),
            "the sentence says {part}: {}",
            refused.said
        );
    }
    assert!(
        !refused.said.contains("had already unmounted"),
        "the sentence does not say the clone left its slot: {}",
        refused.said
    );
}

/// What:
///  A holder of this account whose record the kernel answers is no refusal,
///  and nothing is signalled to it.
/// Why:
///  The read before the unmount decides only whether the removal can finish,
///  and the endings are the act's,
///  after the plan:
///  a read that ended a holder would be doing the act's work before the plan exists.
#[test]
fn a_holder_this_account_can_read_is_no_refusal_and_is_not_ended() {
    let _owner: PathBuf = fixture("before-the-unmount-endable-holder");
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    let mut holder: Child = spawn_owned(&mut command).expect("a holder of the control's own");
    let task: PathBuf = PathBuf::from("/proc").join(holder.id().to_string());
    let holders: Vec<AHolderTheScanNamed> = a_holder_whose_task_is(task.clone());
    let live_read = |pid: i32| return read_process_record(Path::new("/proc"), pid);
    the_refusals_of_one_read(
        &TheReadBeforeTheUnmount {
            slot: SLOT,
            holders: holders.as_slice(),
            records_root: Path::new("/proc"),
            changed: WhatTheRemovalHasChanged::NothingYet,
        },
        &live_read,
        &AStatedHolderNamespace {
            tasks: vec![task.clone()],
        },
        &the_line_this_command_read(),
    )
    .expect("a holder this account can read and end is no refusal");
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

//region a command whose own control-group line could not be read

/// What:
///  The two answers of the command's own control-group file that the release reads,
///  for a control whose subject is another refusal.
/// Why:
///  These are the kernel's own two reads,
///  made where the release makes them,
///  so a control about a holder's record asks the same file the removal asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = { unit: readTheRequestersUnit(), ownGroup: readTheCommandOwnCgroupPath() };
/// ```
fn the_line_this_command_read() -> TheCommandOwnLine {
    return TheCommandOwnLine {
        unit: read_the_requesters_unit(),
        own_group: read_the_command_own_cgroup_path(),
    };
}

/// What:
///  One process record a control states,
///  in the shape `/proc/<pid>/stat` prints.
/// Why:
///  The removal reads the command's own record and its parent's,
///  to tell whether a service manager started it,
///  so a control that must reach the own-group refusal states those two records
///  rather than relying on the machine that runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stat = `${pid} (${comm}) S ${parent} ${pid} ${pid} 0 -1 4194560 0 0 0 0 0 0 0 0 20 0 1 0 ${started} 1 2 3 0 0 0 0 0 0 0 0 0 0 17 0 0 0 0 0 0`;
/// ```
fn a_stated_record(
    pid: i32,
    parent: i32,
    comm: &str,
) -> String {
    return format!(
        "{pid} ({comm}) S {parent} {pid} {pid} 0 -1 4194560 0 0 0 0 0 0 0 0 20 0 1 0 900 1 2 3 0 0 0 0 0 0 0 0 0 0 17 0 0 0 0 0 0\n"
    );
}

/// The number the kernel keeps for the machine's first process.
const FIRST_PROCESS_OF_THE_MACHINE: i32 = 1;

/// What:
///  A process table of the control's own,
///  holding this process and the first process,
///  so the removal reads a parent that is no service manager.
/// Why:
///  `the_manager_started_this_command` answers from the parent's command word,
///  and from its control group,
///  and on a machine where the test binary runs inside a scope that read would
///  answer `true` and refuse with the unit's sentence instead of this one.
///  A table of the control's own makes the shape the same wherever the control runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = fixture('...').join('proc'); mkdir(root); writeStat(root, mine, 1, 'sh'); writeStat(root, 1, 0, 'sh'); write(root/1/cgroup, '0::/a-fixture-group\n');
/// ```
fn a_table_whose_command_no_manager_started(folder: &Path) -> PathBuf {
    let root: PathBuf = folder.join("proc");
    let mine: i32 = std::process::id() as i32;
    for (pid, parent) in [
        (mine, FIRST_PROCESS_OF_THE_MACHINE),
        (FIRST_PROCESS_OF_THE_MACHINE, 0),
    ] {
        let entry: PathBuf = root.join(pid.to_string());
        std::fs::create_dir_all(entry.as_path()).expect("one process entry");
        std::fs::write(entry.join("stat"), a_stated_record(pid, parent, "sh"))
            .expect("the process's own record");
    }
    std::fs::write(
        root.join(FIRST_PROCESS_OF_THE_MACHINE.to_string())
            .join("cgroup"),
        "0::/a-fixture-group\n",
    )
    .expect("the first process's control-group line");
    return root;
}

/// What:
///  A command no service manager started,
///  whose own control-group line could not be read,
///  is refused before the clone leaves its slot.
/// Why:
///  The never-end set's own-group half and its above-the-unit half are both measured from that path,
///  so a removal that cannot read it cannot tell which control groups stand above the command,
///  and the account's own service manager is one no force count ends
///  (issue 6816,
///  and the answer under "Four Low findings of the forced removal").
///  The refusal is made before the holders are read at all:
///  the reader below answers every record blind,
///  so a weighing that ran first would print its own sentence.
///  Red on the tree before the mend,
///  where this read failed open and the arm went on to weigh the holders.
#[test]
fn a_command_whose_own_group_was_not_read_is_refused_with_the_worktree_still_mounted() {
    let owner: PathBuf = fixture("before-the-unmount-own-group-unread");
    let root: PathBuf = a_table_whose_command_no_manager_started(owner.as_path());
    let holders: Vec<AHolderTheScanNamed> = a_holder_whose_task_is(PathBuf::from("/proc/4242"));
    let blind = |_pid: i32| {
        return ReadOutcome::Blind {
            errno: libc::EACCES,
            word: RefusalWord::HolderBlind,
        };
    };
    let line: TheCommandOwnLine = TheCommandOwnLine {
        unit: Err(NoUnitNamesThisCommand::LastComponentIsNoUnit {
            component: String::from("claude-code-bash"),
        }),
        own_group: Err(NoGroupNamesThisCommand::TheLineCouldNotBeRead {
            said: String::from("Permission denied (os error 13)"),
        }),
    };
    let refused = the_refusals_of_one_read(
        &TheReadBeforeTheUnmount {
            slot: SLOT,
            holders: holders.as_slice(),
            records_root: root.as_path(),
            changed: WhatTheRemovalHasChanged::NothingYet,
        },
        &blind,
        &AStatedHolderNamespace {
            tasks: vec![PathBuf::from("/proc/4242")],
        },
        &line,
    )
    .expect_err("a command whose own group could not be read is refused");
    for part in [
        "this command's own control-group line could not be read",
        "`/proc/self/cgroup` could not be read (Permission denied (os error 13))",
        "cannot tell which of the holders it must never end",
        "this removal has unmounted nothing at 'fix-flaky-test'",
        "no destruction plan was written",
    ] {
        assert!(
            refused.said.contains(part),
            "the sentence says {part}: {}",
            refused.said
        );
    }
    assert!(
        !refused.said.contains("had already unmounted"),
        "the sentence does not say the clone left its slot: {}",
        refused.said
    );
}

//endregion
