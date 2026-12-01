//! What:
//!  The controls of the refusals a two-force removal makes before the clone leaves its slot:
//!  a holder whose record the kernel will not answer,
//!  and a holder whose task folder names no number.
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
//! const refusal = theRefusalsOfOneRead({ slot, holders, blind, recordsRoot }, blindRead, statedNamespaces);
//! expect(refusal.said).toContain('the worktree stands mounted at');
//! ```

use super::TheReadBeforeTheUnmount;
use super::the_refusals_of_one_read;
use crate::foundation::the_holders_a_forced_removal_hands_over::AHolderTheScanNamed;
use crate::test_support::{
    fixture,
    spawn_owned,
};
use crate::worktree_clone_forced_removal::forced_removal_words::RefusalWord;
use crate::worktree_clone_forced_removal::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
};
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
    /// The tasks of the namespace, as `/proc` keeps them.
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
    ) -> Result<String, String> {
        return Ok(String::from(A_NAMESPACE));
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, String> {
        return Ok(String::from("0::/user.slice/user-1000.slice/session-1.scope"));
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
            blind: &[],
            records_root: Path::new("/proc"),
        },
        &blind,
        &AStatedHolderNamespace {
            tasks: vec![PathBuf::from("/proc/4242")],
        },
    )
    .expect_err("a record the kernel refuses refuses the removal");
    for part in [
        "could not be read",
        "the worktree stands mounted at 'fix-flaky-test'",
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
///  A holder whose task folder names no number refuses the removal by that folder's name.
/// Why:
///  The weighing names the folder it could not read a number from,
///  and the sentence keeps the state clause the read before the unmount prints.
#[test]
fn a_task_folder_that_names_no_number_refuses_with_the_folder_named() {
    let _owner: PathBuf = fixture("before-the-unmount-no-number");
    let holders: Vec<AHolderTheScanNamed> =
        a_holder_whose_task_is(PathBuf::from("/proc/not-a-number"));
    let live_read = |pid: i32| return read_process_record(Path::new("/proc"), pid);
    let refused = the_refusals_of_one_read(
        &TheReadBeforeTheUnmount {
            slot: SLOT,
            holders: holders.as_slice(),
            blind: &[],
            records_root: Path::new("/proc"),
        },
        &live_read,
        &AStatedHolderNamespace {
            tasks: vec![PathBuf::from("/proc/not-a-number")],
        },
    )
    .expect_err("a holder whose task folder names no number refuses the removal");
    assert!(
        refused.said.contains("/proc/not-a-number"),
        "the sentence names the folder: {}",
        refused.said
    );
    assert!(
        refused
            .said
            .contains("the worktree stands mounted at 'fix-flaky-test'"),
        "the sentence keeps the state clause: {}",
        refused.said
    );
}

/// What:
///  A holder of this account whose record the kernel answers is no refusal,
///  and nothing is signalled to it.
/// Why:
///  The read before the unmount decides only whether the removal can finish,
///  and the endings are the act's, after the plan:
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
            blind: &[],
            records_root: Path::new("/proc"),
        },
        &live_read,
        &AStatedHolderNamespace {
            tasks: vec![task.clone()],
        },
    )
    .expect("a holder this account can read and end is no refusal");
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}
