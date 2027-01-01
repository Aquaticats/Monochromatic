//! What:
//!  The controls of the arm a two-force removal is answered by before its plan:
//!  a holder of the command's own mount namespace ended in place,
//!  one holder the command may end beside one it may not,
//!  the holder the command may not end refused by name with the line to run again,
//!  a holder of the account's manager group refused,
//!  a read the account could not make named and gone past,
//!  a removal that nothing holds,
//!  which starts nothing,
//!  and the sentence of a holder the arm could not weigh,
//!  read after two forces of the same command deleted a person's lock,
//!  which says the state the removal is in and never that nothing was changed.
//! Why:
//!  Every control's process table is a fixture of its own,
//!  because the arm reads the holders of the command's own namespace from one tree,
//!  and a control that read this machine's `/proc` would judge whatever every other session runs
//!  (issue 6475's shape).
//!  The holders themselves are children this control started and owns,
//!  and the fixture's record of one carries the number and start time the kernel gave it,
//!  because the signal stage proves a holder by a pin of both
//!  (`doc/how-to-write-this-packages-code-and-tests.md`,
//!  "Own every child,
//!  end it on every path").
//!  The statements that no signal reached a holder are read from the child's own state and not from a log:
//!  a child still standing after the arm returned,
//!  running a `sleep` with both signals at their default dispositions,
//!  is the observation that nothing was sent.
//!  A sentence's state is the removal's own answer and not the control's:
//!  the control hands the question the state the order hands it after a forbidden act,
//!  and the words are the release's.
//!  The statement that the arm started no child is read from this thread's own children,
//!  which `/proc/self/task/<thread>/children` lists,
//!  so a fork of this process would be seen and a child of another test's thread would not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = theHoldersTheArmEndsBeforeThePlan({ slot, dataset, holders: [], ownNamespace, ownMounts, recordsRoot: table, nonce, line, window, namespaces }, sleep);
//! made.lines[0]; // 'two forces were given, so this removal ended process 4242 (...) …'
//! ```

use super::TheQuestionTheArmIsAsked;
use super::the_endings_after_the_last_refusal;
use super::the_read_and_its_refusals_before_the_locks_answer;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    TheEndingsItMade,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    spawn_owned_quiet,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::TimeoutWindow;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::{
    ProcessRecord,
    ReadOutcome,
    read_process_record,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_reads_of_one_process_of_the_commands_namespace::this_accounts_user;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::WhatTheRemovalHasChanged;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::TheRequestersUnit;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
    WhyTheTaskWasNotRead,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_unit_a_two_force_removal_reads::TheCommandOwnLine;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;
use std::time::Duration;

/// What:
///  Both positions of one removal as the one call these controls were written against:
///  the read and its refusals,
///  and then the endings over the same rows.
/// Why:
///  The release asks the arm at two positions and a control of the endings wants both,
///  so this helper keeps every control's subject the endings themselves
///  rather than the order the removal's entry puts the two positions in,
///  which the entry's own controls state
///  (`removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_completion_forced_arm_tests.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = { theReadAndItsRefusals(question); return theEndingsAfterTheLastRefusal(question, wait); };
/// ```
fn the_holders_the_arm_ends_before_the_plan(
    question: &TheQuestionTheArmIsAsked<'_>,
    wait: &mut dyn FnMut(std::time::Duration),
) -> Result<TheEndingsItMade, AHolderItCannotEnd> {
    the_read_and_its_refusals_before_the_locks_answer(question)?;
    return the_endings_after_the_last_refusal(question, wait);
}

/// The slot every sentence these controls read spells.
const SLOT: &str = "fix-flaky-test";

/// The clone's own name in these controls.
const A_DATASET: &str = "pool/slots/fix-flaky-test";

/// The mount the command's own namespace is stated to keep the clone at.
const A_MOUNT: u64 = 47;

/// The request the lines of these endings carry,
/// which is a nonce of the act's own before any plan exists.
const THE_NONCE: &str = "00112233445566778899aabbccddeeff";

/// The process table these controls read their holders and their own ancestry from,
/// which is the kernel's.
const THE_PROCESS_TABLE: &str = "/proc";

///  The number of a process folder this control's table holds and will not answer for,
///  which is one no child of this control is:
///  the arm asks a folder's `status` first,
///  so the number names no process the read reaches.
const A_NUMBER_THE_TABLE_CANNOT_ANSWER_FOR: i32 = 4242;

/// How long a control waits for a holder the arm ended.
const TWO_SECONDS: Duration = Duration::from_secs(2);

///  The two answers of the command's own control-group file these controls state.
///  Why:
///   a unit the line names stops the guard from asking whether a manager started this command,
///   which no fixture can decide,
///   and the group it names is one the stated holder lines are not in and not above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = { unit: ok({ unit: 'a-unit.scope', cgroup: '/a-slice/a-unit.scope', tasks: [] }), ownGroup: ok('/a-slice/a-unit.scope') };
/// ```
fn a_unit_the_line_names(tasks: Vec<i32>) -> TheCommandOwnLine {
    return TheCommandOwnLine {
        unit: Ok(TheRequestersUnit {
            unit: String::from("a-unit.scope"),
            cgroup: String::from("/a-slice/a-unit.scope"),
            tasks,
        }),
        own_group: Ok(String::from("/a-slice/a-unit.scope")),
    };
}

/// What:
///  The reads of one stated task's own files,
///  with the control-group line the control states for every task.
/// Why:
///  A fixture cannot put a real child in a control group of its own,
///  so the one read that decides which half of the never-end set spares a holder is stated,
///  while the record beside it is the fixture's own copy of the kernel's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStatedGroupLine { constructor(readonly line: string) {} theControlGroupLineOf() { return this.line; } }
/// ```
struct AStatedGroupLine {
    /// The unified line every stated task printed.
    line: String,
}

impl AHolderNamespacesTasks for AStatedGroupLine {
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
        return TaskHolds::Holds(HowItHolds::WorkingDirectory);
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Ok(String::from("mnt:[4026532001]"));
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Ok(self.line.clone());
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return false;
    }
}

///  The unified control-group line of a holder outside every stated unit and below none of them.
fn a_group_outside_the_set() -> AStatedGroupLine {
    return AStatedGroupLine {
        line: String::from("0::/a-slice/a-session.slice"),
    };
}

///  One stated task's group above the unit the command's line names,
///  which is the half no force count ends.
///  Why:
///   `runs_above_the_unit` reads a path that is a proper part of the requester's own,
///   so the enclosing slice is the shape that names a group above the unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { line: '0::/a-slice' };
/// ```
fn a_group_above_the_unit() -> AStatedGroupLine {
    return AStatedGroupLine {
        line: String::from("0::/a-slice"),
    };
}

///  The window these controls run the signal stage with,
///  because a control must not spend the shipped wait.
fn a_short_window() -> TimeoutWindow {
    return TimeoutWindow::at(Duration::from_millis(120), Duration::from_millis(10));
}

///  The wait the stage is given,
///  which is a real one:
///  a control that returned at once would read a holder as still there before the kernel delivered the signal.
fn the_windows_wait(pause: Duration) {
    std::thread::sleep(pause);
}

///  This process's own mount namespace,
///  as the kernel names it.
fn the_commands_own_namespace() -> String {
    let target: PathBuf = std::fs::read_link("/proc/self/ns/mnt")
        .expect("this process's own mount namespace is a link");
    return target.to_string_lossy().into_owned();
}

///  The clone's mounts in the command's own namespace,
///  as a scan of a clone mounted at `at` reads them.
fn the_mounts_of(at: &Path) -> Vec<AHeldMount> {
    return vec![AHeldMount {
        mount_id: A_MOUNT,
        mount_point: at.to_path_buf(),
    }];
}

///  A nonce the act's own lines carry before any plan exists.
fn the_nonce() -> RequestNonce {
    return RequestNonce::parse(THE_NONCE).expect("the control's nonce is canonical");
}

/// What:
///  The numbers of the children this thread started,
///  as the kernel lists them.
/// Why:
///  The arm makes no child,
///  and a fork of this process would be one of them,
///  so the list before and after the call is the observation that nothing was started;
///  a list of the whole process would count another test thread's children too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const children = readFileSync(`/proc/self/task/${gettid()}/children`, 'utf8').trim();
/// ```
fn the_children_of_this_thread() -> String {
    // SAFETY: `gettid` takes no argument and reads one number.
    let thread: i32 = unsafe { libc::gettid() };
    return std::fs::read_to_string(format!("/proc/self/task/{thread}/children"))
        .unwrap_or_default()
        .trim()
        .to_string();
}

///  Start one child that stands in `folder`,
///  which is the clone's mount point of these controls,
///  and answer it.
fn a_holder_standing_in(folder: &Path) -> Child {
    let mut command: std::process::Command = std::process::Command::new("sh");
    command
        .arg("-c")
        .arg("cd \"$1\" && exec sleep 120")
        .arg("a-holder-of-the-control")
        .arg(folder);
    return spawn_owned_quiet(&mut command).expect("a holder of the control's own");
}

///  The kernel's record of one process this control may read.
fn the_record_of(pid: i32) -> ProcessRecord {
    return match read_process_record(Path::new(THE_PROCESS_TABLE), pid) {
        ReadOutcome::Found(record) => record,
        _other => panic!("the process {pid} has a record this control may read"),
    };
}

///  One `/proc/<pid>/stat` line,
///  as the kernel prints it.
fn a_stat_line(record: &ProcessRecord) -> String {
    let mut fields: Vec<String> = vec![
        String::from("S"),
        record.parent.to_string(),
        record.group.to_string(),
        record.session.to_string(),
    ];
    for _unused in 4..19 {
        fields.push(String::from("0"));
    }
    fields.push(record.started.to_string());
    return format!(
        "{} ({}) {}\n",
        record.pid,
        record.command.text(),
        fields.join(" ")
    );
}

/// What:
///  A process table of a control's own:
///  this process and every process above it,
///  and one folder per holder the control planted.
/// Why:
///  The arm reads the whole ancestry to prove which holders it may never end,
///  and it reads every folder of the table to find the holders of the command's own namespace,
///  so one folder per process is what makes the answer independent of anything else the machine runs.
///  A process folder with no `cwd` link is answered as one that ended,
///  which is what keeps this control's own ancestry out of the holder rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = { root: fixture('.../proc') }; table.writeAncestryOf(process.pid); table.plant(child, mountPoint);
/// ```
struct ATableOfTheControlsOwn {
    ///  The folder the arm reads in place of `/proc`.
    root: PathBuf,
    ///  The mount namespace every planted process stands in.
    namespace: String,
}

impl ATableOfTheControlsOwn {
    ///  A table under one fixture folder,
    ///  holding the socket table the pass reads once.
    fn under(fixture: &Path) -> ATableOfTheControlsOwn {
        let root: PathBuf = fixture.join("proc");
        std::fs::create_dir_all(root.join("net").as_path()).expect("the socket table's folder");
        std::fs::write(
            root.join("net").join("unix").as_path(),
            "Num       RefCount Protocol Flags    Type St Inode Path\n",
        )
        .expect("the control's socket table");
        return ATableOfTheControlsOwn {
            root,
            namespace: the_commands_own_namespace(),
        };
    }

    ///  Write one process's folder with its record,
    ///  its account and its namespace,
    ///  and no path under the clone.
    fn a_process(
        &self,
        record: &ProcessRecord,
    ) {
        let entry: PathBuf = self.root.join(record.pid.to_string());
        let thread: PathBuf = entry.join("task").join(record.pid.to_string());
        std::fs::create_dir_all(thread.join("ns").as_path()).expect("one process entry");
        std::fs::write(entry.join("stat"), a_stat_line(record)).expect("the process's own record");
        std::fs::write(
            entry.join("status"),
            format!(
                "Name:\t{}\nUid:\t{}\t0\t0\t{}\n",
                record.command.text(),
                this_accounts_user(),
                this_accounts_user()
            ),
        )
        .expect("the control's status file");
        // What: the link the kernel publishes for a thread's mount namespace, written once per folder.
        // Why:  a table is written for a process that is also one of the ancestry's, and a second write would
        //  be refused for a link that is already there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const link = `${thread}/ns/mnt`; if (!existsSync(link)) symlinkSync(namespace, link);
        // ```
        let link: PathBuf = thread.join("ns").join("mnt");
        if !link.exists() {
            std::os::unix::fs::symlink(self.namespace.as_str(), link.as_path())
                .expect("the thread's own namespace link");
        }
    }

    ///  Write this process and every process above it,
    ///  so the walk to the first process has its records.
    fn the_ancestry_of_this_process(&self) {
        let mut pid: i32 = std::process::id() as i32;
        loop {
            let record: ProcessRecord = the_record_of(pid);
            self.a_process(&record);
            if record.parent <= 1 {
                if record.parent == 1 {
                    self.a_process(&the_record_of(1));
                }
                return;
            }
            pid = record.parent;
        }
    }

    ///  Plant one holder whose working directory lies in `at`,
    ///  at the number and start the kernel gave it.
    fn a_holder_whose_working_directory_is(
        &self,
        child: &Child,
        at: &Path,
    ) {
        let record: ProcessRecord = the_record_of(child.id() as i32);
        self.a_process(&record);
        std::os::unix::fs::symlink(
            at,
            self.root.join(record.pid.to_string()).join("cwd").as_path(),
        )
        .expect("the holder's working directory link");
    }

    ///  Plant one process whose account this control's table will not answer,
    ///  which is a read it could not make.
    ///  Why:
    ///   the read asks a folder's `status` before it asks anything else,
    ///   so a folder whose `status` is no file the kernel wrote is a process this account cannot look into,
    ///   and its own record is left as any text because no read of the arm reaches it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const entry = `${root}/${pid}`; mkdirSync(`${entry}/status`, { recursive: true });
    /// ```
    fn a_process_the_table_will_not_answer(
        &self,
        pid: i32,
    ) {
        let entry: PathBuf = self.root.join(pid.to_string());
        std::fs::create_dir_all(entry.as_path()).expect("one process entry");
        std::fs::write(entry.join("stat"), "no record this read asks for\n")
            .expect("the folder's record");
        std::fs::create_dir_all(entry.join("status").as_path())
            .expect("a status that is no file the read can answer");
    }

    ///  One whole question the arm is asked,
    ///  over this table.
    fn a_question<'a>(
        &'a self,
        mounts: &'a [AHeldMount],
        line: &'a TheCommandOwnLine,
        namespaces: &'a dyn AHolderNamespacesTasks,
        nonce: &'a RequestNonce,
    ) -> TheQuestionTheArmIsAsked<'a> {
        return TheQuestionTheArmIsAsked {
            slot: SLOT,
            dataset: A_DATASET,
            holders: &[],
            own_namespace: Some(self.namespace.as_str()),
            own_mounts: mounts,
            changed: WhatTheRemovalHasChanged::NothingYet,
            records_root: self.root.as_path(),
            nonce,
            line,
            window: a_short_window(),
            namespaces,
        };
    }
}

/// What:
///  A holder of the command's own namespace is ended in place,
///  and the arm answers the act's own two lines for it.
/// Why:
///  A shell standing in the clone keeps its unmount refused,
///  and this is the whole of what the round adds:
///  the removal ends that process before it asks for the unmount,
///  with the sentence a person reads and the `blocker-ended` line the record keeps.
///  Red before the round:
///  the arm made the refusals alone and answered no line,
///  so the holder stood and nothing named it.
#[test]
fn a_holder_standing_in_the_clone_is_ended_in_place_and_the_arm_answers_its_two_lines() {
    let owner: PathBuf = fixture("arm-before-the-plan-ends-a-holder");
    let clone: PathBuf = owner.join("the-clone");
    std::fs::create_dir_all(clone.as_path()).expect("the clone's own folder");
    let child: Child = a_holder_standing_in(clone.as_path());
    let table: ATableOfTheControlsOwn = ATableOfTheControlsOwn::under(owner.as_path());
    table.the_ancestry_of_this_process();
    table.a_holder_whose_working_directory_is(&child, clone.as_path());
    let mounts: Vec<AHeldMount> = the_mounts_of(clone.as_path());
    let line: TheCommandOwnLine = a_unit_the_line_names(Vec::new());
    let namespaces: AStatedGroupLine = a_group_outside_the_set();
    let nonce: RequestNonce = the_nonce();
    let made: TheEndingsItMade = the_holders_the_arm_ends_before_the_plan(
        &table.a_question(mounts.as_slice(), &line, &namespaces, &nonce),
        &mut the_windows_wait,
    )
    .expect("a holder the command may end is ended and the arm goes on");
    // What: the two lines as the removal's report would print them, so a reader of the round's log reads the words.
    // Why:  the sentence and the record's line are the whole of what an ending leaves a person,
    //  and a run without `--no-capture` throws them away with the test's own output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(made.lines.join('\n'));
    // ```
    println!(
        "the two lines of one ending before the plan:\n{}",
        made.lines.join("\n")
    );
    assert_eq!(made.lines.len(), 2, "one ending leaves two lines: {made:?}");
    assert!(
        made.lines[0].starts_with("two forces were given, so this removal ended process "),
        "the sentence is the act's own: {}",
        made.lines[0]
    );
    assert!(
        made.lines[0].contains(format!("ended process {} ", child.id()).as_str()),
        "the sentence names the holder this control started: {}",
        made.lines[0]
    );
    assert!(
        made.lines[1].contains(format!("pid={} ", child.id()).as_str())
            && made.lines[1].contains("found-by='working-directory'"),
        "the record names the holder and the read that found it: {}",
        made.lines[1]
    );
    assert!(
        wait_within(child, TWO_SECONDS).is_ok(),
        "the holder the arm asked out ended inside {TWO_SECONDS:?}"
    );
}

/// What:
///  One holder the command may end beside one it may not leaves both alive,
///  and the refusal names the one it may not.
/// Why:
///  This is the owner's order in one read:
///  every holder is weighed before the first signal,
///  so a removal with one holder it may end and one it may not ends nothing
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "The order of a two-force removal (issue 6793)").
///  The holder it may not end is a job of the unit that asked,
///  which the command's own line lists as its task.
///  Red before the round:
///  the arm read no holder of the command's own namespace,
///  so no refusal was made and no line printed.
#[test]
fn one_holder_the_command_may_end_beside_one_it_may_not_leaves_both_alive() {
    let owner: PathBuf = fixture("arm-before-the-plan-two-holders");
    let clone: PathBuf = owner.join("the-clone");
    std::fs::create_dir_all(clone.as_path()).expect("the clone's own folder");
    let endable: Child = a_holder_standing_in(clone.as_path());
    let spared: Child = a_holder_standing_in(clone.as_path());
    let table: ATableOfTheControlsOwn = ATableOfTheControlsOwn::under(owner.as_path());
    table.the_ancestry_of_this_process();
    table.a_holder_whose_working_directory_is(&endable, clone.as_path());
    table.a_holder_whose_working_directory_is(&spared, clone.as_path());
    let mounts: Vec<AHeldMount> = the_mounts_of(clone.as_path());
    let line: TheCommandOwnLine = a_unit_the_line_names(vec![spared.id() as i32]);
    let namespaces: AStatedGroupLine = a_group_outside_the_set();
    let nonce: RequestNonce = the_nonce();
    let before: String = the_children_of_this_thread();
    let refusal: AHolderItCannotEnd = the_holders_the_arm_ends_before_the_plan(
        &table.a_question(mounts.as_slice(), &line, &namespaces, &nonce),
        &mut the_windows_wait,
    )
    .expect_err("a holder of the unit that asked stops the arm");
    println!(
        "the refusal of a job of the unit that asked:\n{}",
        refusal.said
    );
    for part in [
        format!("process {} ", spared.id()).as_str(),
        "a job of the unit that asked for this removal",
        "so this command ended nothing",
        "this removal has unmounted nothing at 'fix-flaky-test'",
        "no destruction plan was written",
        "git worktree remove --force --force 'fix-flaky-test'",
    ] {
        assert!(
            refusal.said.contains(part),
            "the sentence says `{part}`: {}",
            refusal.said
        );
    }
    assert!(
        !refusal.said.contains("this removal ended process"),
        "no ending is named: {}",
        refusal.said
    );
    assert_eq!(
        the_children_of_this_thread(),
        before,
        "the arm started no child"
    );
    let mut still_endable: Child = endable;
    let mut still_spared: Child = spared;
    assert!(
        still_endable
            .try_wait()
            .expect("the holder's state reads")
            .is_none(),
        "no signal reached the holder the arm may have ended, because the refusal came first"
    );
    assert!(
        still_spared
            .try_wait()
            .expect("the holder's state reads")
            .is_none(),
        "no signal reached the holder the command may not end"
    );
    let _killed_endable: std::io::Result<()> = still_endable.kill();
    let _killed_spared: std::io::Result<()> = still_spared.kill();
}

/// What:
///  A holder of the account's manager group is refused by this arm,
///  in the sentence that names the half no force count ends.
/// Why:
///  Round B1 made this refusal the command's own before it forks,
///  and this is the same refusal asked through the arm that ends the holders in place:
///  a process of a control group above the unit that asked is never ended by any count,
///  and the sentence says which group the half read.
///  Red before the round:
///  the arm had no read of the command's own namespace,
///  so the holder was never weighed.
#[test]
fn a_holder_of_the_accounts_manager_group_is_refused_by_the_arm() {
    let owner: PathBuf = fixture("arm-before-the-plan-manager-group");
    let clone: PathBuf = owner.join("the-clone");
    std::fs::create_dir_all(clone.as_path()).expect("the clone's own folder");
    let holder: Child = a_holder_standing_in(clone.as_path());
    let table: ATableOfTheControlsOwn = ATableOfTheControlsOwn::under(owner.as_path());
    table.the_ancestry_of_this_process();
    table.a_holder_whose_working_directory_is(&holder, clone.as_path());
    let mounts: Vec<AHeldMount> = the_mounts_of(clone.as_path());
    let line: TheCommandOwnLine = a_unit_the_line_names(Vec::new());
    let namespaces: AStatedGroupLine = a_group_above_the_unit();
    let nonce: RequestNonce = the_nonce();
    let refusal: AHolderItCannotEnd = the_holders_the_arm_ends_before_the_plan(
        &table.a_question(mounts.as_slice(), &line, &namespaces, &nonce),
        &mut the_windows_wait,
    )
    .expect_err("a holder above the unit that asked stops the arm");
    println!("the refusal of a holder above the unit:\n{}", refusal.said);
    for part in [
        "no force count ends it",
        "a process of a control group above",
        "nothing was ended",
        "no destruction plan was written",
    ] {
        assert!(
            refusal.said.contains(part),
            "the sentence says `{part}`: {}",
            refusal.said
        );
    }
    let mut still_held: Child = holder;
    assert!(
        still_held
            .try_wait()
            .expect("the holder's state reads")
            .is_none(),
        "no signal reached the holder the removal may never end"
    );
    let _killed: std::io::Result<()> = still_held.kill();
}

/// What:
///  A read of this account's processes the arm could not make is named in a line of its own,
///  and the arm goes on.
/// Why:
///  The owner's answer of 2026-12-01 keeps a read the scan could not finish from stopping a two-force removal,
///  and the same holds for the read of the command's own namespace:
///  a process nobody could look into is no process proved to hold nothing,
///  so it is named and the removal goes on to its unmount
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  "One answer of 2026-12-01:
///  no unfinished read of the holder scan stops a two-force removal").
///  The count of unfinished reads of the removal's own scans is the report's own line
///  (`removal_report.rs`,
///  `holder_reads_unfinished`),
///  and `removal_completion_forced_arm_tests.rs` holds that line.
///  Red before the round:
///  the arm answered no line at all.
#[test]
fn a_read_of_this_accounts_processes_that_could_not_be_made_is_named_and_the_arm_goes_on() {
    let owner: PathBuf = fixture("arm-before-the-plan-blind-read");
    let clone: PathBuf = owner.join("the-clone");
    std::fs::create_dir_all(clone.as_path()).expect("the clone's own folder");
    let table: ATableOfTheControlsOwn = ATableOfTheControlsOwn::under(owner.as_path());
    table.the_ancestry_of_this_process();
    table.a_process_the_table_will_not_answer(A_NUMBER_THE_TABLE_CANNOT_ANSWER_FOR);
    let mounts: Vec<AHeldMount> = the_mounts_of(clone.as_path());
    let line: TheCommandOwnLine = a_unit_the_line_names(Vec::new());
    let namespaces: AStatedGroupLine = a_group_outside_the_set();
    let nonce: RequestNonce = the_nonce();
    let made: TheEndingsItMade = the_holders_the_arm_ends_before_the_plan(
        &table.a_question(mounts.as_slice(), &line, &namespaces, &nonce),
        &mut the_windows_wait,
    )
    .expect("a read the account could not make is no refusal");
    assert_eq!(
        made.lines.len(),
        1,
        "one line, for the one process this read could not look into: {made:?}"
    );
    for part in [
        format!(
            "the account of {} could not be read",
            table
                .root
                .join(A_NUMBER_THE_TABLE_CANNOT_ANSWER_FOR.to_string())
                .display()
        )
        .as_str(),
        "status",
    ] {
        assert!(
            made.lines[0].contains(part),
            "the line says `{part}`: {}",
            made.lines[0]
        );
    }
}

/// What:
///  A removal that nothing holds starts nothing,
///  ends nothing and answers no line.
/// Why:
///  The clone is mounted in this command's namespace,
///  and no process of this account stands in one of its mounts,
///  so the arm pays the read and goes on to the unmount.
///  A line for an ending it never made would claim one,
///  and a child of its own would be a process the removal has to account for.
///  This control passes before the round too,
///  and it is here to hold the two things the round could add to a removal nothing holds:
///  a line and a child.
#[test]
fn a_removal_that_nothing_holds_answers_no_line_and_starts_nothing() {
    let owner: PathBuf = fixture("arm-before-the-plan-nothing-holds");
    let clone: PathBuf = owner.join("the-clone");
    std::fs::create_dir_all(clone.as_path()).expect("the clone's own folder");
    let table: ATableOfTheControlsOwn = ATableOfTheControlsOwn::under(owner.as_path());
    table.the_ancestry_of_this_process();
    let mounts: Vec<AHeldMount> = the_mounts_of(clone.as_path());
    let line: TheCommandOwnLine = a_unit_the_line_names(Vec::new());
    let namespaces: AStatedGroupLine = a_group_outside_the_set();
    let nonce: RequestNonce = the_nonce();
    let before: String = the_children_of_this_thread();
    let made: TheEndingsItMade = the_holders_the_arm_ends_before_the_plan(
        &table.a_question(mounts.as_slice(), &line, &namespaces, &nonce),
        &mut the_windows_wait,
    )
    .expect("a removal nothing holds goes on");
    assert!(
        made.lines.is_empty(),
        "a removal that ended nothing answers no line: {made:?}"
    );
    assert_eq!(
        the_children_of_this_thread(),
        before,
        "the arm started no child"
    );
}

/// What:
///  A removal whose clone is not mounted in this command's own namespace pays no pass over the process table,
///  and answers no line.
/// Why:
///  A resumed removal meets a clone that may already have left its slot,
///  and a holder of the command's own namespace is a process whose path lies under one of the clone's mounts there,
///  so no mount is no such holder.
///  This control passes before the round too,
///  and it holds the early answer the round added so a resumed removal pays nothing.
#[test]
fn a_removal_whose_clone_is_mounted_nowhere_reads_no_process() {
    let owner: PathBuf = fixture("arm-before-the-plan-no-mount");
    let table: ATableOfTheControlsOwn = ATableOfTheControlsOwn::under(owner.as_path());
    let line: TheCommandOwnLine = a_unit_the_line_names(Vec::new());
    let namespaces: AStatedGroupLine = a_group_outside_the_set();
    let nonce: RequestNonce = the_nonce();
    let made: TheEndingsItMade = the_holders_the_arm_ends_before_the_plan(
        &table.a_question(&[], &line, &namespaces, &nonce),
        &mut the_windows_wait,
    )
    .expect("a clone mounted nowhere is no refusal");
    assert!(
        made.lines.is_empty(),
        "a removal that read nothing answers no line: {made:?}"
    );
}

/// What:
///  The sentence of a holder the arm could not weigh,
///  read after two forces of the same command deleted a person's lock,
///  says the state the removal is in and never that nothing was changed.
/// Why:
///  The lock's answer stands before this position of the order,
///  so `the_stop_naming_what_force_did` prints the line naming the lock above this sentence
///  (`a_stops_first_act.rs`),
///  and a clause that said nothing was changed would deny it in the same message
///  (the second-pass read of `0.6.1-alpha.62`,
///  its finding M1).
///  The state is reached where the command's own walk cannot be read:
///  the holder stands in the clone,
///  and the record of the process that asked is not answered by the table this control states.
#[test]
fn a_holder_the_arm_could_not_weigh_after_a_persons_lock_went_does_not_say_nothing_was_changed() {
    let owner: PathBuf = fixture("arm-before-the-plan-unweighed-after-a-lock");
    let clone: PathBuf = owner.join("the-clone");
    std::fs::create_dir_all(clone.as_path()).expect("the clone's own folder");
    let mut holder: Child = a_holder_standing_in(clone.as_path());
    let table: ATableOfTheControlsOwn = ATableOfTheControlsOwn::under(owner.as_path());
    // What: this process's own folder alone, so the walk above it has no record to answer with.
    // Why:  a command whose own ancestry the kernel will not answer weighs no holder and ends nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // table.aProcess(theRecordOf(process.pid));
    // ```
    table.a_process(&the_record_of(
        i32::try_from(std::process::id()).expect("a number fits"),
    ));
    table.a_holder_whose_working_directory_is(&holder, clone.as_path());
    let mounts: Vec<AHeldMount> = the_mounts_of(clone.as_path());
    let line: TheCommandOwnLine = a_unit_the_line_names(Vec::new());
    let namespaces: AStatedGroupLine = a_group_outside_the_set();
    let nonce: RequestNonce = the_nonce();
    let mut question: TheQuestionTheArmIsAsked<'_> =
        table.a_question(&mounts, &line, &namespaces, &nonce);
    // What: the state the removal is in after two forces deleted a person's lock and before this position refused.
    // Why:  that lock is what the sentence must not deny, and the plan this removal never wrote is what it may say.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // question.changed = { kind: 'the-clone-stands-at-its-slot', anEarlierRunsPlanStands: false };
    // ```
    question.changed = WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
        an_earlier_runs_plan_stands: false,
    };
    let refusal: AHolderItCannotEnd =
        the_endings_after_the_last_refusal(&question, &mut the_windows_wait)
            .expect_err("a command whose own walk cannot be proved ends nothing");
    assert!(
        refusal
            .said
            .contains("no holder of this removal could be weighed"),
        "the arm's own sentence for the weights it could not take: {}",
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
        holder
            .try_wait()
            .expect("the holder's state reads")
            .is_none(),
        "the holder of a removal that weighed nothing was signalled nothing"
    );
    let _killed: std::io::Result<()> = holder.kill();
}
