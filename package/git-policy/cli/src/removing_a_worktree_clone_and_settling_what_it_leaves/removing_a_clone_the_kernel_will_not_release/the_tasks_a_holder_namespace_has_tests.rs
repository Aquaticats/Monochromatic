//! What:
//!  The controls of the read that decides which task of a holder namespace
//!  something shows to hold the clone.
//! Why:
//!  The act ends a process only where this read shows it holds the clone,
//!  so each way of holding one,
//!  the one answer that leaves a task alone,
//!  and the reads this account may not make are held here over a fixture tree
//!  this control writes.
//!  No control mounts anything or reads another account's process:
//!  every folder here is one this control made.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const holds = table.whyThisTaskHolds(task, ['/srv/slot']);
//! expect(holds).toEqual({ kind: 'holds', how: 'working-directory' });
//! ```

use super::{
    AHolderNamespacesTasks,
    HowItHolds,
    MAPPINGS_LIMIT,
    MOUNT_NAMESPACE_LINK,
    NAMESPACES_FOLDER,
    TaskHolds,
    WhyTheTaskWasNotRead,
    is_under,
    the_number_of_a_process_folder,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_live_process_table::TheLiveProcessTable;
use std::path::{
    Path,
    PathBuf,
};

/// The name the clone's own folder carries in every control's fixture.
const THE_CLONES_FOLDER: &str = "the-clone";

/// One task folder a control made,
/// with the mount point the clone stands at inside the control's own fixture.
fn a_task_of_the_control(name: &str) -> (PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let task: PathBuf = root.join("proc").join("4242");
    std::fs::create_dir_all(task.as_path()).expect("the control's task folder");
    let mount: PathBuf = root.join(THE_CLONES_FOLDER);
    return (task, mount);
}

/// One link under a task folder.
fn link(
    target: &Path,
    at: &Path,
) {
    std::os::unix::fs::symlink(target, at).expect("a link of the control's own");
}

/// What:
///  A task whose working directory is under the clone holds it.
/// Why:
///  This is the design's commonest path holder,
///  and the sentence the act prints names this read.
#[test]
fn a_task_with_its_working_directory_under_the_clone_holds_it() {
    let (task, mount) = a_task_of_the_control("a-tasks-cwd-holds");
    std::fs::create_dir_all(mount.join("sub").as_path()).expect("the clone's own folder");
    link(mount.join("sub").as_path(), task.join("cwd").as_path());
    link(Path::new("/"), task.join("root").as_path());
    std::fs::create_dir_all(task.join("fd").as_path()).expect("the task's descriptors");
    let table = TheLiveProcessTable {
        records_root: Path::new("/proc"),
    };
    assert_eq!(
        table.why_this_task_holds(task.as_path(), std::slice::from_ref(&mount)),
        TaskHolds::Holds(HowItHolds::WorkingDirectory),
        "a working directory under the clone is a holder"
    );
}

/// What:
///  A task with an open file under the clone holds it,
///  and one whose descriptor names nothing under it does not.
/// Why:
///  An open file is the design's own proof,
///  and a descriptor outside the clone must not make a task a holder.
#[test]
fn a_task_with_an_open_file_under_the_clone_holds_it() {
    let (task, mount) = a_task_of_the_control("a-tasks-open-file-holds");
    std::fs::create_dir_all(mount.as_path()).expect("the clone's own folder");
    std::fs::create_dir_all(task.join("fd").as_path()).expect("the task's descriptors");
    link(Path::new("/"), task.join("cwd").as_path());
    link(Path::new("/"), task.join("root").as_path());
    link(
        Path::new("/etc/hostname"),
        task.join("fd").join("3").as_path(),
    );
    link(
        mount.join("a-file").as_path(),
        task.join("fd").join("4").as_path(),
    );
    let table = TheLiveProcessTable {
        records_root: Path::new("/proc"),
    };
    assert_eq!(
        table.why_this_task_holds(task.as_path(), &[mount]),
        TaskHolds::Holds(HowItHolds::OpenFile),
        "an open file under the clone is a holder"
    );
}

/// What:
///  A task whose mappings name a file under the clone holds it.
/// Why:
///  A mapped file of the clone is one of the reads the design counts,
///  and the kernel prints it as the last field of a mapping's line.
#[test]
fn a_task_with_a_mapping_from_the_clone_holds_it() {
    let (task, mount) = a_task_of_the_control("a-tasks-mapping-holds");
    std::fs::create_dir_all(mount.as_path()).expect("the clone's own folder");
    std::fs::create_dir_all(task.join("fd").as_path()).expect("the task's descriptors");
    link(Path::new("/"), task.join("cwd").as_path());
    link(Path::new("/"), task.join("root").as_path());
    std::fs::write(
        task.join("maps").as_path(),
        format!(
            "00400000-00401000 r-xp 00000000 00:20 1234 /usr/bin/sleep\n\
             7f0000000000-7f0000001000 r--p 00000000 00:20 5678 {}/a-library.so\n",
            mount.display()
        ),
    )
    .expect("the control's mappings");
    let table = TheLiveProcessTable {
        records_root: Path::new("/proc"),
    };
    assert_eq!(
        table.why_this_task_holds(task.as_path(), &[mount]),
        TaskHolds::Holds(HowItHolds::Mapping),
        "a mapping from the clone is a holder"
    );
}

/// What:
///  A task whose root is the clone holds it.
/// Why:
///  A sandbox whose root is the clone holds it without any working directory
///  inside it,
///  and the design counts a root among the ways to hold.
#[test]
fn a_task_whose_root_is_the_clone_holds_it() {
    let (task, mount) = a_task_of_the_control("a-tasks-root-holds");
    std::fs::create_dir_all(mount.as_path()).expect("the clone's own folder");
    std::fs::create_dir_all(task.join("fd").as_path()).expect("the task's descriptors");
    link(Path::new("/"), task.join("cwd").as_path());
    link(mount.as_path(), task.join("root").as_path());
    let table = TheLiveProcessTable {
        records_root: Path::new("/proc"),
    };
    assert_eq!(
        table.why_this_task_holds(task.as_path(), &[mount]),
        TaskHolds::Holds(HowItHolds::Root),
        "a root at the clone is a holder"
    );
}

/// What:
///  A task that names nothing under the clone does not hold it.
/// Why:
///  This is the namespace the scan names by its lowest thread and nothing of
///  that thread touches the clone:
///  the copied mount table is the namespace's,
///  and the act must leave the task alone.
#[test]
fn a_task_that_names_nothing_under_the_clone_does_not_hold_it() {
    let (task, mount) = a_task_of_the_control("a-tasks-nothing-under-the-clone");
    std::fs::create_dir_all(task.join("fd").as_path()).expect("the task's descriptors");
    link(Path::new("/"), task.join("cwd").as_path());
    link(Path::new("/"), task.join("root").as_path());
    link(
        Path::new("/etc/hostname"),
        task.join("fd").join("3").as_path(),
    );
    std::fs::write(
        task.join("maps").as_path(),
        "00400000-00401000 r-xp 00000000 00:20 1234 /usr/bin/sleep\n",
    )
    .expect("the control's mappings");
    let table = TheLiveProcessTable {
        records_root: Path::new("/proc"),
    };
    assert_eq!(
        table.why_this_task_holds(task.as_path(), &[mount]),
        TaskHolds::DoesNotHold,
        "a task that names nothing under the clone is no holder of it"
    );
}

/// What:
///  A task whose own links cannot be read is a read this act could not make,
///  and not a task that does not hold the clone.
/// Why:
///  The two mean different things to a person,
///  and the act refuses on the first and leaves the second alone.
#[test]
fn a_task_whose_links_cannot_be_read_is_a_read_the_act_could_not_make() {
    let (task, mount) = a_task_of_the_control("a-tasks-links-unreadable");
    // What: a regular file where the descriptors' folder belongs, which no read can describe and which is not a task
    //       that ended.
    // Why:  the control must show a refusal this account meets and not the churn a missing folder is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(`${task}/fd`, '');
    // ```
    std::fs::write(task.join("fd").as_path(), "").expect("a file where the folder belongs");
    link(Path::new("/"), task.join("cwd").as_path());
    link(Path::new("/"), task.join("root").as_path());
    std::fs::write(task.join("maps").as_path(), "").expect("the task's mappings");
    // What: a task folder with no links and no descriptor folder at all, which no read can describe.
    // Why:  the control must not depend on a permission this account happens to have.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holds = table.whyThisTaskHolds(task, [mount]);   // { kind: 'unreadable' }
    // ```
    let holds: TaskHolds = TheLiveProcessTable {
        records_root: Path::new("/proc"),
    }
    .why_this_task_holds(task.as_path(), &[mount]);
    assert!(
        matches!(holds, TaskHolds::Unreadable(_)),
        "a task whose links could not be read is a blind spot, not {holds:?}"
    );
}

/// What:
///  A path the kernel calls deleted is still under the clone.
/// Why:
///  A working directory whose file was removed still holds the clone,
///  and the suffix would hide it from the comparison.
#[test]
fn a_path_the_kernel_calls_deleted_is_still_under_the_clone() {
    let (task, mount) = a_task_of_the_control("a-tasks-deleted-path");
    std::fs::create_dir_all(mount.as_path()).expect("the clone's own folder");
    std::fs::create_dir_all(task.join("fd").as_path()).expect("the task's descriptors");
    link(Path::new("/"), task.join("root").as_path());
    std::fs::write(task.join("maps").as_path(), "").expect("the task's mappings");
    link(
        Path::new(format!("{} (deleted)", mount.join("a-file").display()).as_str()),
        task.join("cwd").as_path(),
    );
    let beside: PathBuf = mount
        .parent()
        .expect("the clone's own folder has a parent")
        .join(format!("{THE_CLONES_FOLDER}-two"));
    assert!(
        !is_under(
            beside.join("a-file").as_path(),
            std::slice::from_ref(&mount)
        ),
        "a folder whose name merely begins with the clone's is not inside it"
    );
    assert_eq!(
        TheLiveProcessTable {
            records_root: Path::new("/proc"),
        }
        .why_this_task_holds(task.as_path(), &[mount]),
        TaskHolds::Holds(HowItHolds::WorkingDirectory),
        "the kernel's own note about a removed name is not part of the path"
    );
}

/// What:
///  A process folder names the process,
///  and a namespace's threads are its processes.
/// Why:
///  The scan names a namespace by its lowest thread,
///  and a signal,
///  a working directory and a control group are the process's,
///  so the folders the act reads are `/proc/<pid>` and never a thread's.
#[test]
fn a_process_folder_names_the_process_and_its_threads_are_that_process() {
    let (process, _mount) = a_task_of_the_control("a-tasks-thread-group");
    assert_eq!(
        the_number_of_a_process_folder(process.as_path()),
        Some(4242),
        "a process folder names the process"
    );
    let root: PathBuf = fixture("a-tasks-threads-are-the-process");
    let proc_root: PathBuf = root.join("proc");
    let leader: PathBuf = proc_root.join("4242").join("task").join("4242");
    let second: PathBuf = proc_root.join("4242").join("task").join("4243");
    for thread in [&leader, &second] {
        std::fs::create_dir_all(thread.join(NAMESPACES_FOLDER).as_path())
            .expect("the thread's namespace folder");
        link(
            Path::new("mnt:[4026532001]"),
            thread
                .join(NAMESPACES_FOLDER)
                .join(MOUNT_NAMESPACE_LINK)
                .as_path(),
        );
    }
    let table = TheLiveProcessTable {
        records_root: proc_root.as_path(),
    };
    assert_eq!(
        table
            .the_processes_of("mnt:[4026532001]")
            .expect("the namespace's own processes"),
        vec![proc_root.join("4242")],
        "two threads of one namespace are one process"
    );
}

/// What:
///  The tasks of one namespace are that namespace's own,
///  and a namespace no task is in is a read that failed.
/// Why:
///  The act reads the tasks of the namespace the scan named and no others,
///  and a namespace whose tasks all went leaves nothing to read.
#[test]
fn the_processes_of_one_namespace_are_that_namespace_s_own() {
    let root: PathBuf = fixture("a-tasks-of-one-namespace");
    let proc_root: PathBuf = root.join("proc");
    let ours: PathBuf = proc_root.join("11").join("task").join("11");
    let theirs: PathBuf = proc_root.join("12").join("task").join("13");
    for task in [&ours, &theirs] {
        std::fs::create_dir_all(task.join(NAMESPACES_FOLDER).as_path())
            .expect("the task's namespace folder");
    }
    link(
        Path::new("mnt:[4026532001]"),
        ours.join(NAMESPACES_FOLDER)
            .join(MOUNT_NAMESPACE_LINK)
            .as_path(),
    );
    link(
        Path::new("mnt:[4026532002]"),
        theirs
            .join(NAMESPACES_FOLDER)
            .join(MOUNT_NAMESPACE_LINK)
            .as_path(),
    );
    let table = TheLiveProcessTable {
        records_root: proc_root.as_path(),
    };
    assert_eq!(
        table
            .the_processes_of("mnt:[4026532002]")
            .expect("the namespace's own processes"),
        vec![proc_root.join("12")],
        "the processes of one namespace are its own and no other's"
    );
    assert!(
        table.the_processes_of("mnt:[4026532003]").is_err(),
        "a namespace no thread is in is a read that failed"
    );
}

/// What:
///  A task's control-group line is read whole,
///  and a line of no unified hierarchy is a read that failed.
/// Why:
///  The sparing comparison needs the path the line printed,
///  and a file with no unified line names no group to compare.
#[test]
fn a_tasks_control_group_line_is_read_whole() {
    let (task, _mount) = a_task_of_the_control("a-tasks-control-group-line");
    std::fs::write(
        task.join("cgroup").as_path(),
        "0::/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash\n",
    )
    .expect("the control's control-group line");
    let table = TheLiveProcessTable {
        records_root: Path::new("/proc"),
    };
    assert!(
        table
            .the_control_group_line_of(task.as_path())
            .expect("the line the kernel printed")
            .contains("claude-code-bash"),
        "the line is read whole"
    );
    std::fs::write(task.join("cgroup").as_path(), "1:name=systemd:/a\n")
        .expect("a line of another hierarchy");
    assert!(
        table.the_control_group_line_of(task.as_path()).is_err(),
        "a file with no unified line names no group"
    );
}

/// What:
///  The live read of a task's mount-namespace link tells a task that ended from
///  a read the kernel refused,
///  and names the file and the answer for the
///  second.
/// Why:
///  A link that has gone is the churn the weighing skips without a word,
///  and a link that is there and cannot be read as a link is a task the removal
///  did not weigh,
///  whose line the report carries (issue 6821).
///  A folder where the link belongs is the one refusal this control can make
///  without a privilege it has not got:
///  `readlink(2)` answers `EINVAL` for a name that is not a link.
#[test]
fn the_live_read_of_a_namespace_link_tells_churn_from_a_refusal() {
    let (task, _mount) = a_task_of_the_control("a-tasks-namespace-link-refused");
    std::fs::create_dir_all(task.join(NAMESPACES_FOLDER).as_path())
        .expect("the task's namespace folder");
    let table = TheLiveProcessTable {
        records_root: Path::new("/proc"),
    };
    assert_eq!(
        table.the_namespace_of(task.as_path()),
        Err(WhyTheTaskWasNotRead::TheTaskEnded),
        "a link that has gone is a task that ended"
    );
    std::fs::create_dir_all(
        task.join(NAMESPACES_FOLDER)
            .join(MOUNT_NAMESPACE_LINK)
            .as_path(),
    )
    .expect("a folder where the link belongs");
    let refused: WhyTheTaskWasNotRead = table
        .the_namespace_of(task.as_path())
        .expect_err("a name that is not a link cannot be read as one");
    let WhyTheTaskWasNotRead::Refused {
        at,
        answer,
    } = refused
    else {
        panic!("a name that is not a link is a refusal, not churn: {refused:?}");
    };
    assert!(
        at.ends_with("ns/mnt"),
        "the answer names the file the read was made of: {at}"
    );
    assert!(
        answer.contains("Invalid argument"),
        "the answer is the kernel's own: {answer}"
    );
}

/// What:
///  The live read of a task's control-group file tells churn from a refusal,
///  and a file of no unified hierarchy is the refusal that names what the file
///  answered.
/// Why:
///  The control-group read is the second of the two reads that place a task,
///  and its refusal is what the report's line names (issue 6821).
#[test]
fn the_live_read_of_a_control_group_line_tells_churn_from_a_refusal() {
    let (task, _mount) = a_task_of_the_control("a-tasks-control-group-line-refused");
    let table = TheLiveProcessTable {
        records_root: Path::new("/proc"),
    };
    assert_eq!(
        table.the_control_group_line_of(task.as_path()),
        Err(WhyTheTaskWasNotRead::TheTaskEnded),
        "a file that has gone is a task that ended"
    );
    std::fs::write(task.join("cgroup").as_path(), "1:name=systemd:/a\n")
        .expect("a line of another hierarchy");
    let refused: WhyTheTaskWasNotRead = table
        .the_control_group_line_of(task.as_path())
        .expect_err("a file with no unified line names no group");
    assert_eq!(
        refused,
        WhyTheTaskWasNotRead::Refused {
            at: task.join("cgroup").display().to_string(),
            answer: String::from("it printed no unified control-group line"),
        },
        "the answer names the file and says what it printed"
    );
}

///  A mappings table past `MAPPINGS_LIMIT` is a read the act could not make,
///  and its reason names the bound,
///  says what cannot be told,
///  and says what a person can do about it.
/// Why:
///  A person whose removal refused here has to know which file was too long,
///  how long this command reads,
///  and the one thing that shortens the table,
///  or the refusal is a wall
///  (the second-pass read's finding L5 of `0.6.1-alpha.59`,
///  "A table past the mappings bound is either read or refused by a sentence a person can act on").
#[test]
fn a_mappings_table_past_the_bound_says_which_bound_and_what_to_do() {
    let (task, mount) = a_task_of_the_control("a-tasks-mappings-past-the-bound");
    std::fs::create_dir_all(mount.as_path()).expect("the clone's own folder");
    std::fs::create_dir_all(task.join("fd").as_path()).expect("the task's descriptors");
    link(Path::new("/"), task.join("cwd").as_path());
    link(Path::new("/"), task.join("root").as_path());
    // What: a table one byte past the bound, written as the kernel writes one, so the read stops on the size alone.
    // Why:  the control must show the bound and not a table whose lines name nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFile(`${task}/maps`, '00400000-00401000 r-xp 00000000 00:20 1234 /usr/bin/sleep\n'.repeat(n));
    // ```
    let one_line: &str = "00400000-00401000 r-xp 00000000 00:20 1234 /usr/bin/sleep\n";
    let lines: usize = usize::try_from(MAPPINGS_LIMIT / (one_line.len() as u64) + 1)
        .expect("a bound that fits this machine's addresses");
    std::fs::write(task.join("maps").as_path(), one_line.repeat(lines))
        .expect("the control's mappings");
    let holds: TaskHolds = TheLiveProcessTable {
        records_root: Path::new("/proc"),
    }
    .why_this_task_holds(task.as_path(), &[mount]);
    let reason: String = match holds {
        TaskHolds::Unreadable(reason) => reason,
        other => panic!("a table past the bound is a read the act could not make, not {other:?}"),
    };
    let bound: String = MAPPINGS_LIMIT.to_string();
    assert!(
        reason.contains(bound.as_str()),
        "the reason names the bound of {bound} bytes: {reason}"
    );
    assert!(
        reason.contains("maps"),
        "the reason names the file the read stopped on: {reason}"
    );
    assert!(
        reason.contains("run the removal again"),
        "the reason says what a person can do about it: {reason}"
    );
}
