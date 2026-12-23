//! What:
//!  Controls for the read that says whether a process works inside a folder.
//! Why:
//!   A worktree a person is working in must never be the one an automatic removal takes,
//!  and the answer comes from the process table,
//!  which a control can write itself instead of waiting for a real process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(processWorkingInside(worktree, table)).toBe(pid);
//! ```

use super::{
    process_working_inside,
    process_working_inside_and_the_programs_it_went_past,
    started_before,
};
/// The wait for a child the control started and ends itself,
/// under a ceiling of its own.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    CHILD_TEST_DEADLINE,
    ChildTest,
    started as start_the_test_binary,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{A_HIDDEN_PROGRAMS_UNLISTED_NAME, saying_its_program_is};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside_answers::{
    WorkingFolder,
    WorkingProcess,
    WorkingProcesses,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::how_many_programs_a_message_names::SHARED_PROGRAMS_NAMED;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Child;
use std::time::Duration;

/// What:
///  The mount table this command stands in,
///  as a fixture writes it for every table a control makes:
///  the machine's root mount,
///  and the mount of `/proc`.
/// Why:
///  The read compares a process's mount table with this command's own,
///  and a process that reaches the worktree through another file system is the one fact that lets a removal go on
///  past a process that hides its working folder.
///  So every stand-in table says this command is in the namespace of its own file systems,
///  and that its root mount covers the fixture's worktree path,
///  as a real machine's table does.
///  The numbers are a stand-in for the shape `proc(5)` gives a mount-table line,
///  and no claim about the kernel rests on them.
const THE_TABLE_OF_THIS_NAMESPACE: &str = "\
30 36 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
299 1 0:32 / / rw,noatime master:1 - zfs zpcachyos/ROOT/cos/root rw,xattr
";

/// What:
///  A mount table of a namespace that mounted another file system at the worktree's path:
///  a tmpfs at the root where this command has its own root mount,
///  and this command's `/proc` under a number of its own.
/// Why:
///  A namespace made by copying this one holds the same file systems under numbers of their own,
///  and the folder at a path is then still this command's folder;
///  this table is the other state,
///  where the path leads through another file system,
///  which is the one fact the read answers "outside" on.
///  It is a stand-in,
///  and the control that starts a real namespace of each kind proves the kernel writes these tables that way
///  (`worktree_process_mount_namespace::tests`).
const ANOTHER_FILE_SYSTEM_AT_THE_WORKTREES_PATH: &str = "\
300 299 0:52 / / rw,noatime master:1 - tmpfs wz-over rw
301 300 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
";

/// What:
///  A mount table of a namespace copied from this one:
///  this command's own file systems and roots,
///  each mount under a number of its own.
/// Why:
///  The folder at the worktree's path is this worktree in such a namespace,
///  so the read must not answer "outside" for it.
///  It is a stand-in,
///  and the control that starts a real copy proves the kernel writes it that way
///  (`worktree_process_mount_namespace::tests::a_real_process_in_a_copied_mount_namespace_is_not_outside`).
const A_COPY_OF_THE_TABLE_OF_THIS_NAMESPACE: &str = "\
300 299 0:32 / / rw,noatime master:1 - zfs zpcachyos/ROOT/cos/root rw,xattr
301 300 0:27 / /proc rw,nosuid,nodev,noexec,relatime shared:5 - proc proc rw
";

/// What:
///  The name a fixture's process shows for the program it runs,
///  which is what the words name a process by.
/// Why:
///   A control asserts the words a person reads,
///  and the words carry the kernel's name for the program.
const A_FIXTURE_PROGRAMS_NAME: &str = "a-fixture-program";

/// What:
///  One process record a control writes itself,
///  with the name the kernel shows for the program it runs.
/// Why:
///  The answer's own field for that name is private,
///  so a control inside this module's own folder writes it here once instead of at every assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// aProcess(4242, 'inside', 'sleep')
/// ```
fn a_process(
    pid: u32,
    folder: WorkingFolder,
    name: &str,
) -> WorkingProcess {
    return WorkingProcess {
        pid,
        folder,
        name: String::from(name),
    };
}

/// What:
///  An answer a control writes itself:
///  the processes it expects the read to have found,
///  and whether the records name when the worktree was made.
/// Why:
///  Several controls compare the whole answer with what they expect,
///  and building it by hand is what says what each word is about.
impl WorkingProcesses {
    /// What:
    ///  The answer for one process this account's read found.
    /// Why:
    ///  Most controls write a table with one entry,
    ///  and their answer holds that one process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// WorkingProcesses.named(4242, 'inside', true, 'sleep')
    /// ```
    fn named(
        pid: u32,
        folder: WorkingFolder,
        made_time_known: bool,
        name: &str,
    ) -> WorkingProcesses {
        return WorkingProcesses::named_each(vec![a_process(pid, folder, name)], made_time_known);
    }

    /// What:
    ///  The answer for the processes a control names itself.
    /// Why:
    ///  A control of the walk that gathers every process writes several,
    ///  and the answer keeps their order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// WorkingProcesses.namedEach([aProcess(1, 'unreadable', 'a'), aProcess(2, 'unreadable', 'b')], true)
    /// ```
    fn named_each(
        processes: Vec<WorkingProcess>,
        made_time_known: bool,
    ) -> WorkingProcesses {
        return WorkingProcesses {
            processes,
            made_time_known,
        };
    }
}

/// What:
///  A stand-in process table with one process whose working folder is `working`,
///  which the kernel shows under `name`.
/// Why:
///   The real table cannot be made to hold a process in a folder that a control chose,
///  so the control writes the two things the read looks at:
/// a numbered entry and its `cwd` link,
///  and the word the kernel shows for its program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWithOneProcessNamed(working, 4242, 'a-fixture-program'); // path to the table
/// ```
fn a_table_with_one_process_named(
    working: &Path,
    pid: u32,
    name: &str,
) -> PathBuf {
    let root: PathBuf = fixture(&format!("process-table-{pid}-{name}"));
    let table: PathBuf = root.join("proc");
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    std::fs::create_dir_all(table.join("self").as_path()).expect("this command's own entry");
    std::fs::write(
        table.join("self").join("mountinfo").as_path(),
        THE_TABLE_OF_THIS_NAMESPACE,
    )
    .expect("this command's own mount table");
    std::os::unix::fs::symlink(working, entry.join("cwd"))
        .expect("the working folder of the process");
    std::fs::write(entry.join("comm").as_path(), format!("{name}\n"))
        .expect("the name the kernel shows");
    return table;
}

/// What:
///  A stand-in process table with one process whose working folder is `working`.
/// Why:
///  Every control that is not about the program's name reads that name as the fixture's own,
///  so the name is written in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWithOneProcessIn(working, 4242); // path to the table
/// ```
fn a_table_with_one_process_in(
    working: &Path,
    pid: u32,
) -> PathBuf {
    return a_table_with_one_process_named(working, pid, A_FIXTURE_PROGRAMS_NAME);
}

/// What:
///  The same table,
/// saying the machine was up for `uptime_seconds` and the process started at `start_ticks`.
/// Why:
///   The ages are the whole question for whatever the read could not see,
///  and a fixture writes both numbers instead of waiting for a process to be born.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sayingItStarted(table, 4242, 1000, 99900) // the same table
/// ```
fn saying_it_started(
    table: PathBuf,
    pid: u32,
    uptime_seconds: u64,
    start_ticks: u64,
) -> PathBuf {
    std::fs::write(table.join("uptime"), format!("{uptime_seconds}.00 0.00\n"))
        .expect("the machine's uptime");
    std::fs::write(
        table.join(pid.to_string()).join("stat"),
        stat_with_start_ticks(pid, start_ticks),
    )
    .expect("the process's own row");
    return table;
}

/// What:
///  The same table,
/// saying the process reaches the worktree's path through another file system.
/// Why:
///   The mount covering a path is the one answer about where a hidden process stands,
///  so a control that is about that reads the table that names another file system there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sayingItStandsWhereAnotherFileSystemIs(table, 4242) // the same table
/// ```
fn saying_it_stands_where_another_file_system_is(
    table: PathBuf,
    pid: u32,
) -> PathBuf {
    std::fs::write(
        table.join(pid.to_string()).join("mountinfo"),
        ANOTHER_FILE_SYSTEM_AT_THE_WORKTREES_PATH,
    )
    .expect("the process's own mount table");
    return table;
}

/// What:
///  The same table,
/// saying the process stands in a namespace copied from this command's own.
/// Why:
///   A copy holds this command's file systems and roots under numbers of their own,
///  which is the state a removal must keep the worktree for,
///  so a control writes it beside the one that names another file system at the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sayingItStandsInACopyOfTheseMounts(table, 4242) // the same table
/// ```
fn saying_it_stands_in_a_copy_of_these_mounts(
    table: PathBuf,
    pid: u32,
) -> PathBuf {
    std::fs::write(
        table.join(pid.to_string()).join("mountinfo"),
        A_COPY_OF_THE_TABLE_OF_THIS_NAMESPACE,
    )
    .expect("the process's own mount table");
    return table;
}

#[test]
fn a_process_working_in_the_folder_is_named_by_its_id() {
    let root: PathBuf = fixture("process-inside");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process works in");
    let table: PathBuf = a_table_with_one_process_in(worktree.as_path(), 4242);
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            None
        ),
        Some(WorkingProcesses::named(
            4242,
            WorkingFolder::Inside,
            false,
            A_FIXTURE_PROGRAMS_NAME
        ))
    );
}

#[test]
fn a_process_in_a_folder_below_the_worktree_counts() {
    let root: PathBuf = fixture("process-below");
    let worktree: PathBuf = root.join("worktree");
    let below: PathBuf = worktree.join("package").join("cli");
    std::fs::create_dir_all(below.as_path()).expect("a folder below the worktree");
    let table: PathBuf = a_table_with_one_process_in(below.as_path(), 4343);
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            None
        ),
        Some(WorkingProcesses::named(
            4343,
            WorkingFolder::Inside,
            false,
            A_FIXTURE_PROGRAMS_NAME
        ))
    );
}

#[test]
fn a_process_working_elsewhere_does_not_count() {
    let root: PathBuf = fixture("process-elsewhere");
    let worktree: PathBuf = root.join("worktree");
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree");
    std::fs::create_dir_all(elsewhere.as_path()).expect("another folder");
    let table: PathBuf = a_table_with_one_process_in(elsewhere.as_path(), 4444);
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            None
        ),
        None
    );
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            root.join("no-such-table").as_path(),
            None
        ),
        None,
        "no table, no answer"
    );
}

/// What:
///  This command's own process working in the folder keeps it,
///  and is named as this command rather than by its number.
/// Why:
///  `-C` names the repository a command works on,
/// never its own working folder,
///  so a program that spawns a wrapped merge with the worktree a landed branch holds as its working folder
///  is the only process there,
///  and skipping the command's own number removed that folder
///  (a cross-vendor audit of the landed sweep).
///  The table is written,
/// not read from the machine,
///  because a control cannot choose where its own process works.
#[test]
fn this_command_working_in_the_folder_keeps_it() {
    let root: PathBuf = fixture("process-own");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let own: u32 = std::process::id();
    let table: PathBuf = a_table_with_one_process_in(worktree.as_path(), own);
    let found: Option<WorkingProcesses> = process_working_inside(
        worktree.as_path(),
        &worktree.join(".git"),
        table.as_path(),
        None,
    );
    assert_eq!(
        found,
        Some(WorkingProcesses::named(
            own,
            WorkingFolder::Inside,
            false,
            A_FIXTURE_PROGRAMS_NAME
        )),
        "the command itself works there"
    );
    let why: String = found.expect("the command's own process").why();
    assert_eq!(
        why,
        format!(
            "this command is working in it, because it was started in that folder; `ps --pid {own} --format lstart=,args=` shows its program and when it started to a person"
        )
    );
}

/// What:
///  A process table this control owns,
///  whose one numbered entry is the host's own entry for `pid`:
///  a link to `/proc/<pid>`,
///  beside a link to this machine's own `self` entry and its `uptime`.
/// Why:
///   Every answer the read takes must come from the kernel,
///  and a control that read the machine's whole table took another process's answer as its own:
///  a process of this account that hides its working folder is answered "may be inside"
///  unless its start is proved older than the folder,
///  and a process that started while the walk ran is exactly that,
///  so this table holds the one entry the control's own answer can come from.
///  Measured 2026-11-30,
///  the whole library on a rented machine:
///  the walk read a hidden helper of another control that started after the table's own uptime was read,
///  and answered `left: Some(WorkingProcess { pid: 207182, folder: Unreadable, name: "git_policy_cli-" })`
///  where the control's own helper stood at 207188.
///  The kernel still writes every answer here,
///  which is the subject:
///  a link is followed,
///  so `cwd`,
///  `fd`,
///  `stat`,
///  `comm` and `mountinfo` are the kernel's own record of a real process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWhoseOneEntryIsTheHostsOwnAnswerAbout(root, helper.pid);
/// // table/4242 -> /proc/4242, table/self -> /proc/self, table/uptime -> /proc/uptime
/// ```
fn a_table_whose_one_entry_is_the_hosts_own_answer_about(
    under: &Path,
    pid: u32,
) -> PathBuf {
    let table: PathBuf = under.join("proc");
    std::fs::create_dir_all(table.as_path()).expect("a process table of this control's own");
    let host: PathBuf = Path::new("/proc").to_path_buf();
    std::os::unix::fs::symlink(host.join(pid.to_string()), table.join(pid.to_string()))
        .expect("the host's own entry for the helper");
    std::os::unix::fs::symlink(host.join("self"), table.join("self"))
        .expect("the host's own entry for this command");
    std::os::unix::fs::symlink(host.join("uptime"), table.join("uptime"))
        .expect("the machine's own uptime");
    return table;
}

/// What:
///  A real process in a real folder is found through the host's own entry for it.
/// Why:
///  The stand-in tables write the links this control assumes;
///  only a real child proves the kernel writes them that way,
///  which is what the sweep reads on a person's machine.
///  The table is the control's own and names the host's own entry,
///  because the machine's whole table holds processes of every other test of the run:
///  a hidden one that starts while this walk runs is answered as "may be inside",
///  and this control failed that way in the whole-library run of 2026-11-30.
#[test]
fn a_real_process_in_a_real_folder_is_found_through_the_hosts_own_entry() {
    let root: PathBuf = fixture("process-real");
    let mut child: Child = spawn_owned(
        std::process::Command::new("sleep")
            .arg("120")
            .current_dir(root.as_path()),
    )
    .expect("a helper working in the folder");
    let table: PathBuf =
        a_table_whose_one_entry_is_the_hosts_own_answer_about(root.as_path(), child.id());
    let found: Option<WorkingProcesses> = process_working_inside(
        root.as_path(),
        &root.join(".git"),
        table.as_path(),
        Some(Duration::ZERO),
    );
    // What: the helper's own number, read while the child still lives, because a bounded wait takes the child by
    //  value and the answer below names it.
    // Why:  the walk's answer is about that number, so it is read before the child is ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const helperPid = child.id;
    // ```
    let helper_pid: u32 = child.id();
    let _ended = child.kill();
    // What: `wait_within` collects the ending of the helper this control killed, under `CHILD_TEST_DEADLINE`.
    // Why:  the answer under test names a process this control must still be able to ask about, so the helper has to
    //  end here rather than holding the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = waitWithin(child, CHILD_TEST_DEADLINE);   // throws at the ceiling
    // ```
    let _waited = wait_within(child, CHILD_TEST_DEADLINE);
    assert_eq!(
        found,
        Some(WorkingProcesses::named(
            helper_pid,
            WorkingFolder::Inside,
            true,
            "sleep"
        )),
        "the helper is named by its own id"
    );
}

/// What:
///  A stand-in process table with one process whose working folder is elsewhere
///  and whose descriptor table this account may not read.
/// Why:
///   A program can stop every other reader seeing what it holds open while it runs,
///  and no fixture can make a real process do that,
///  so the control writes a descriptor directory with no permission to read it:
///  the kernel refuses that read for a process that is there,
///  which is an answer the read must never turn into none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWithOneProcessWhoseDescriptorsCannotBeRead(elsewhere, 4242);
/// ```
fn a_table_with_one_process_whose_descriptors_cannot_be_read(
    elsewhere: &Path,
    pid: u32,
) -> PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let table: PathBuf = a_table_with_one_process_in(elsewhere, pid);
    let descriptors: PathBuf = table.join(pid.to_string()).join("fd");
    std::fs::create_dir_all(descriptors.as_path()).expect("a descriptor directory");
    std::fs::set_permissions(
        descriptors.as_path(),
        std::fs::Permissions::from_mode(0o000),
    )
    .expect("a descriptor directory this account may not read");
    return table;
}

/// What:
///  A process younger than the worktree whose descriptor table cannot be read keeps the worktree,
///  and one older than it does not.
/// Why:
///   A refused look at the files a program holds is never none,
///  so the read answers that the process may hold a file there;
///  and that answer is bounded the way a hidden working folder is:
///  a process that started before the worktree was made is taken to be outside it,
///  though one whose working folder stays elsewhere,
///  and that opens a file in it afterwards,
///  is the miss this rule leaves.
///  The bound is what keeps the walk from stopping at every program that hides its own memory,
///  a password manager that runs from login above all:
///  measured on this host,
///  its working folder read as the account's home folder while its descriptor table was refused,
///  and an unbounded answer kept every worktree a walk looked at.
#[test]
fn a_process_whose_descriptor_table_cannot_be_read_keeps_the_worktree_only_before_the_worktree_is_older_than_it()
 {
    let root: PathBuf = fixture("process-descriptors-hidden");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir(elsewhere.as_path()).expect("a folder the process was started in");
    let pid: u32 = 5353;
    let described: PathBuf =
        a_table_with_one_process_whose_descriptors_cannot_be_read(elsewhere.as_path(), pid);
    // Up for a thousand seconds and started at the 99 900th tick, so the process is a second old: younger than a
    // folder made ten seconds ago, and older than one made half a second ago.
    let table: PathBuf = saying_it_started(described, pid, 1_000, 99_900);
    let younger: Option<WorkingProcesses> = process_working_inside(
        worktree.as_path(),
        &worktree.join(".git"),
        table.as_path(),
        Some(Duration::from_secs(10)),
    );
    let older: Option<WorkingProcesses> = process_working_inside(
        worktree.as_path(),
        &worktree.join(".git"),
        table.as_path(),
        Some(Duration::from_millis(500)),
    );
    // The permission is given back before the fixture goes, which needs to list the directory it holds.
    use std::os::unix::fs::PermissionsExt as _;
    let descriptors: PathBuf = table.join(pid.to_string()).join("fd");
    std::fs::set_permissions(
        descriptors.as_path(),
        std::fs::Permissions::from_mode(0o700),
    )
    .expect("the descriptor directory is readable again");
    assert_eq!(
        younger,
        Some(WorkingProcesses::named(
            pid,
            WorkingFolder::OpenFilesUnreadable,
            true,
            A_FIXTURE_PROGRAMS_NAME
        )),
        "a refused read of the files a process holds is never none"
    );
    assert_eq!(
        older, None,
        "a process older than the worktree is taken to be outside it, though one whose working folder stays elsewhere and that opens a file in it afterwards is the miss this rule leaves"
    );
}

/// What:
///  A stand-in process table with one process of this account whose working folder cannot be read.
/// Why:
///   A program can hide its working folder from every other reader,
///  and a fixture cannot make a link unreadable,
///  so the control writes a `cwd` that is no link at all:
///  the read fails,
/// the entry is this account's,
///  and the answer must be the same as for a hidden folder.
///  The entry carries the name the kernel shows for its program,
///  which is what the words about it are about,
///  and that name is one the program's list does not hold (`A_HIDDEN_PROGRAMS_UNLISTED_NAME`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWithAProcessWhoseFolderCannotBeRead(4242);
/// ```
fn a_table_with_a_process_whose_folder_cannot_be_read(pid: u32) -> PathBuf {
    let root: PathBuf = fixture(&format!("process-table-unreadable-{pid}"));
    let table: PathBuf = root.join("proc");
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    std::fs::create_dir_all(table.join("self").as_path()).expect("this command's own entry");
    std::fs::write(
        table.join("self").join("mountinfo").as_path(),
        THE_TABLE_OF_THIS_NAMESPACE,
    )
    .expect("this command's own mount table");
    std::fs::write(
        entry.join("cwd"),
        b"not a link, so nothing can be read from it",
    )
    .expect("a working folder that cannot be read");
    std::fs::write(
        entry.join("comm").as_path(),
        format!("{A_HIDDEN_PROGRAMS_UNLISTED_NAME}\n"),
    )
    .expect("the name the kernel shows");
    return table;
}

#[test]
fn a_process_of_this_account_whose_folder_cannot_be_read_keeps_the_folder() {
    let root: PathBuf = fixture("process-hidden");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let table: PathBuf = a_table_with_a_process_whose_folder_cannot_be_read(4545);
    let found: Option<WorkingProcesses> = process_working_inside(
        worktree.as_path(),
        &worktree.join(".git"),
        table.as_path(),
        None,
    );
    assert_eq!(
        found,
        Some(WorkingProcesses::named(
            4545,
            WorkingFolder::Unreadable,
            false,
            A_HIDDEN_PROGRAMS_UNLISTED_NAME
        )),
        "nothing proves it is outside the folder"
    );
}

/// What:
///  A hidden process whose kernel-shown name is one the program's list holds is gone past,
///  and a name longer than the kernel shows is matched by the fifteen characters it does show.
/// Why:
///   The state recorded twice on 2026-11-20:
///  a merge that landed a branch left the branch's worktree standing because the KDE screen locker hides its working
///  folder and started after the worktree was made (issue 6321).
///  The kernel keeps fifteen characters of a program's name,
///  so the screen locker reads `kscreenlocker_g` and a fixture that writes its whole name is the wider case a match
///  has to reduce.
#[test]
fn a_hidden_process_whose_name_is_one_the_list_holds_is_gone_past() {
    let root: PathBuf = fixture("process-hidden-listed");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let pid: u32 = 5050;
    // Up for a thousand seconds and started at the 99 900th tick, so it is younger than a folder made ten seconds ago,
    // and its name is longer than the fifteen characters the kernel would keep of it.
    let table: PathBuf = saying_it_started(
        a_table_with_a_process_whose_folder_cannot_be_read(pid),
        pid,
        1_000,
        99_900,
    );
    saying_its_program_is(table.as_path(), pid, "kscreenlocker_greet");
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            Some(Duration::from_secs(10))
        ),
        None,
        "a hidden process whose name is on the list is gone past, and its longer name matches by the fifteen characters the kernel shows"
    );
}

/// What:
///  The screen locker's hidden worker is gone past like the locker itself.
/// Why:
///  A locked screen runs `kscreenlocker_greet` and `kscreenlocker_worker`,
///  both younger than every worktree made before the lock,
///  so listing the first alone still kept every landed worktree (issue 7183).
#[test]
fn a_hidden_worker_of_the_screen_locker_is_gone_past() {
    let root: PathBuf = fixture("process-hidden-locker-worker");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let pid: u32 = 5051;
    // Up for a thousand seconds and started at the 99 900th tick, so it is younger than a folder made ten seconds ago.
    let table: PathBuf = saying_it_started(
        a_table_with_a_process_whose_folder_cannot_be_read(pid),
        pid,
        1_000,
        99_900,
    );
    saying_its_program_is(table.as_path(), pid, "kscreenlocker_worker");
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            Some(Duration::from_secs(10))
        ),
        None,
        "the locker's worker is on the list beside the locker"
    );
}

/// What:
///  A hidden `sshd` is gone past as well,
///  and the name the walk went past comes back for the notice to name.
/// Why:
///   The owner's answer of 2026-12-11 added `sshd` beside the screen locker:
///  an `sshd` process of this account hides its working folder,
///  starts when a connection arrives,
///  and is therefore younger than every worktree made before that connection,
///  which is the state that keeps a landed worktree.
///  The name is the kernel's own and short enough that no cut of it is taken,
///  which is why this control names it whole.
#[test]
fn a_hidden_sshd_that_started_after_the_worktree_is_gone_past_and_named() {
    let root: PathBuf = fixture("process-hidden-sshd");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let pid: u32 = 5151;
    // Up for a thousand seconds and started at the 99 900th tick, so it is younger than a folder made ten seconds ago.
    let table: PathBuf = saying_it_started(
        a_table_with_a_process_whose_folder_cannot_be_read(pid),
        pid,
        1_000,
        99_900,
    );
    saying_its_program_is(table.as_path(), pid, "sshd");
    // What: the name the walk went past, which the sweep writes into the notice.
    // Why:  a removal that went past a program silently leaves a person nothing to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const past = [];
    // ```
    let mut past: Vec<String> = Vec::new();
    assert_eq!(
        process_working_inside_and_the_programs_it_went_past(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            Some(Duration::from_secs(10)),
            &mut past,
        ),
        None,
        "a hidden sshd that started after the worktree was made keeps nothing"
    );
    assert_eq!(
        past,
        vec![String::from("sshd")],
        "the answer names the program the removal went past, as the kernel shows it"
    );
}

/// What:
///  Each program the list holds is written as the kernel shows it,
///  which is the first fifteen characters of the program's name,
///  and the two entries are the screen locker's `kscreenlocker_g` and the daemon's `sshd`.
/// Why:
///   An entry written as the program's whole name would never match,
///  because the kernel keeps fifteen characters of it,
///  so a list that reads well and matches nothing is the failure this control catches.
///  A program is added to that list and never to a setting,
///  which the owner's answers of 2026-12-04 and 2026-12-11 made the decision.
#[test]
fn the_list_holds_each_program_as_the_kernel_shows_it() {
    let source: &str = include_str!("worktree_process_inside.rs");
    assert!(
        source.contains("const THE_KERNEL_KEEPS_OF_A_PROGRAM_NAME: usize = 15;"),
        "the read cuts a name to the fifteen characters the kernel keeps, as a constant of its own"
    );
    assert!(
        source
            .contains("const PROGRAMS_WHOSE_HIDDEN_PROCESSES_DO_NOT_KEEP_A_WORKTREE: &[&str] = &["),
        "the list of programs is one slice of this module's own"
    );
    assert!(
        source.contains("\"kscreenlocker_g\","),
        "the list holds the screen locker under the name the kernel shows, and never its whole name"
    );
    assert!(
        source.contains("\"sshd\","),
        "the list holds the daemon that serves an ssh connection, which the owner's answer of 2026-12-11 added"
    );
}

/// What:
///  A worktree whose made time no record names is kept,
///  and the reason says that time is unknown instead of saying nothing shows the process started before it.
/// Why:
///   A file system that records no birth time for the worktree's registration says nothing about when the worktree
///  existed,
///  and the sentence about a start that nothing shows would then be about a worktree whose own records are what to
///  look at,
///  so a person reading it would look for a program instead.
///  The process here started long before the worktree,
///  which a made time the records named takes as outside it,
///  and the second reading below is the same process and the same table with such a time,
///  so the words are shown to follow the fact and not the table.
#[test]
fn a_worktree_whose_made_time_no_record_names_is_kept_and_the_reason_says_the_time_is_unknown() {
    let root: PathBuf = fixture("process-made-time-unknown");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let pid: u32 = 5656;
    // Up for a thousand seconds and started at the hundredth, so the process is younger than a worktree a made time
    // of five thousand seconds puts before it, and older than one of five.
    let table: PathBuf = saying_it_started(
        a_table_with_a_process_whose_folder_cannot_be_read(pid),
        pid,
        1_000,
        100,
    );
    let found: Option<WorkingProcesses> = process_working_inside(
        worktree.as_path(),
        &worktree.join(".git"),
        table.as_path(),
        None,
    );
    assert_eq!(
        found,
        Some(WorkingProcesses::named(
            pid,
            WorkingFolder::Unreadable,
            false,
            A_HIDDEN_PROGRAMS_UNLISTED_NAME
        )),
        "a made time nothing names keeps the worktree"
    );
    let unknown: String = found.expect("the hidden process").why();
    assert!(
        unknown.contains("nothing shows when this worktree was made"),
        "the reason says which fact is missing: {unknown}"
    );
    assert!(
        !unknown.contains("started before this worktree was made"),
        "the reason does not claim the process is young: {unknown}"
    );
    let known: String = process_working_inside(
        worktree.as_path(),
        &worktree.join(".git"),
        table.as_path(),
        Some(Duration::from_secs(5_000)),
    )
    .expect("a process younger than a worktree whose made time the records name may be inside it")
    .why();
    assert!(
        known.contains("nothing shows it started before this worktree was made"),
        "a made time the records name is the one the start is compared with: {known}"
    );
}

/// What:
///  The words a person reads about a process whose folder the kernel refuses.
/// Why:
///   Rule `DGT` of `AGENTS.md`:
///  the line names the process,
///  says what the kernel refused,
///  says what would tell a person where it is,
///  and gives the way on.
///  A line that only said "hides its working folder" left a person to work that out,
///  which is what the coordinator of 2026-11-20 did by hand before removing a worktree.
#[test]
fn the_words_about_a_refused_folder_name_the_program_what_was_refused_and_the_way_on() {
    let root: PathBuf = fixture("process-hidden-words");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let table: PathBuf = a_table_with_a_process_whose_folder_cannot_be_read(4545);
    let found: Option<WorkingProcesses> = process_working_inside(
        worktree.as_path(),
        &worktree.join(".git"),
        table.as_path(),
        None,
    );
    let why: String = found.expect("the process").why();
    let named: String = format!("process 4545 ({A_HIDDEN_PROGRAMS_UNLISTED_NAME})");
    for said in [
        named.as_str(),
        "hides its working folder",
        "its working folder, its root, the program it runs, the files it holds open and its mount namespace",
        "`ps --pid 4545 --format lstart=,args=`",
        "End that program and run the command again; unlocking the screen ends the screen locker",
    ] {
        assert!(why.contains(said), "the words say {said}: {why}");
    }
    assert!(
        !why.contains("proves it is outside it"),
        "the words say the kernel proved nothing: {why}"
    );
}

/// What:
///  A hidden process that reaches this worktree through another file system does not keep the worktree,
///  though its working folder cannot be read and it started after the folder was made.
/// Why:
///  The mount table is the one answer about where a hidden process stands,
///  and a mount of another file system at the worktree's path names a folder this worktree is not.
///  This is the shape the rule was made for:
///  a process that hid its folder and works somewhere else,
///  which the desktop's screen locker is,
///  and it kept every worktree a merge would remove before this reading existed
///  (issue 6321,
///  a merge of 2026-11-20 that left its worktree for `kscreenlocker_greet`).
///  What this control cannot show is a hidden process in this command's own namespace that works elsewhere:
///  the kernel answers nothing about where such a process stands,
///  so it keeps the worktree,
///  which the control above pins.
#[test]
fn a_hidden_process_that_reaches_the_worktree_through_another_file_system_does_not_keep_it() {
    let root: PathBuf = fixture("process-hidden-other-file-system");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let pid: u32 = 5656;
    // Up for a thousand seconds and started at the 99 900th tick, so it is younger than a folder made ten seconds ago.
    let table: PathBuf = saying_it_stands_where_another_file_system_is(
        saying_it_started(
            a_table_with_a_process_whose_folder_cannot_be_read(pid),
            pid,
            1_000,
            99_900,
        ),
        pid,
    );
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            Some(Duration::from_secs(10))
        ),
        None,
        "a worktree's path that another file system covers is not this worktree"
    );
}

/// What:
///  A hidden process in a copy of this command's mount namespace keeps the worktree,
///  and the words name it.
/// Why:
///  A copy of this command's mounts holds this command's file systems and roots under numbers of their own,
///  so the folder at the worktree's path in it is this worktree,
///  and a removal that read the copy as another folder took the worktree out from under a live process
///  (issue 6824).
///  The table here is a stand-in for the reason the module doc names:
///  a child of this account that made the copy with `unshare --user --map-root-user --mount` can still be asked
///  for its working folder,
///  because the account owns the user namespace it made and so holds the capability the kernel's check asks for;
///  a copy made outside such a namespace is what the control at the read's own level starts
///  (`worktree_process_mount_namespace::tests::a_real_process_in_a_copied_mount_namespace_is_not_outside`).
#[test]
fn a_hidden_process_in_a_copy_of_these_mounts_keeps_the_worktree() {
    let root: PathBuf = fixture("process-hidden-mount-copy");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let pid: u32 = 5858;
    let table: PathBuf = saying_it_stands_in_a_copy_of_these_mounts(
        saying_it_started(
            a_table_with_a_process_whose_folder_cannot_be_read(pid),
            pid,
            1_000,
            99_900,
        ),
        pid,
    );
    let found: Option<WorkingProcesses> = process_working_inside(
        worktree.as_path(),
        &worktree.join(".git"),
        table.as_path(),
        Some(Duration::from_secs(10)),
    );
    assert_eq!(
        found,
        Some(WorkingProcesses::named(
            pid,
            WorkingFolder::Unreadable,
            true,
            A_HIDDEN_PROGRAMS_UNLISTED_NAME
        )),
        "the folder at this worktree's path in a copy of this command's mounts is this worktree"
    );
    let why: String = found.expect("the process in the copy").why();
    assert!(
        why.contains(&format!(
            "process {pid} ({A_HIDDEN_PROGRAMS_UNLISTED_NAME})"
        )),
        "the words name the process: {why}"
    );
}

/// What:
///  A process that reaches this worktree through another file system and whose descriptor table cannot be read
///  keeps the worktree all the same.
/// Why:
///  The descriptor read is not the read this fact is about:
///  a file a program holds open is read through the path this command's own namespace resolves,
///  and a refused descriptor table says nothing about which files it holds.
///  So the mount table excuses a hidden working folder and nothing else,
///  and a person who reads the reason for a kept worktree reads the same words about the files as before.
#[test]
fn a_process_without_its_descriptors_in_another_file_system_still_keeps_the_worktree() {
    let root: PathBuf = fixture("process-descriptors-other-file-system");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir(elsewhere.as_path()).expect("a folder the process was started in");
    let pid: u32 = 5757;
    let described: PathBuf =
        a_table_with_one_process_whose_descriptors_cannot_be_read(elsewhere.as_path(), pid);
    let table: PathBuf = saying_it_stands_where_another_file_system_is(
        saying_it_started(described, pid, 1_000, 99_900),
        pid,
    );
    let found: Option<WorkingProcesses> = process_working_inside(
        worktree.as_path(),
        &worktree.join(".git"),
        table.as_path(),
        Some(Duration::from_secs(10)),
    );
    // The permission is given back before the fixture goes, which needs to list the directory it holds.
    use std::os::unix::fs::PermissionsExt as _;
    let descriptors: PathBuf = table.join(pid.to_string()).join("fd");
    std::fs::set_permissions(
        descriptors.as_path(),
        std::fs::Permissions::from_mode(0o700),
    )
    .expect("the descriptor directory is readable again");
    assert_eq!(
        found,
        Some(WorkingProcesses::named(
            pid,
            WorkingFolder::OpenFilesUnreadable,
            true,
            A_FIXTURE_PROGRAMS_NAME
        )),
        "the mount table is not read for a process whose descriptor table was refused"
    );
}

#[test]
fn a_process_that_ended_while_it_was_read_does_not_count() {
    let root: PathBuf = fixture("process-ended");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    let table: PathBuf = root.join("proc");
    let entry: PathBuf = table.join("4646");
    std::fs::create_dir_all(entry.as_path())
        .expect("a process entry whose working folder went with it");
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            None
        ),
        None,
        "a process that ended cannot be working there"
    );
}

#[test]
fn a_process_whose_folder_was_read_elsewhere_says_so_in_its_own_words() {
    let inside: WorkingProcesses =
        WorkingProcesses::named(4747, WorkingFolder::Inside, false, A_FIXTURE_PROGRAMS_NAME);
    assert_eq!(
        inside.why(),
        "process 4747 is working in it; `ps --pid 4747 --format lstart=,args=` shows its program and when it started to a person"
    );
}

/// The start time one row of a process table names,
/// in the words `/proc/<pid>/stat` uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// statWithStartTicks(99600) // '1234 (a helper) R 0 0 ... 99600'
/// ```
fn stat_with_start_ticks(
    pid: u32,
    start_ticks: u64,
) -> String {
    let mut fields: Vec<String> = vec![String::from("R")];
    // Every field between the state and the start time is a number this read never looks at.
    for _unused in 0..18 {
        fields.push(String::from("0"));
    }
    fields.push(start_ticks.to_string());
    return format!("{pid} (a helper) {}\n", fields.join(" "));
}

/// What:
///  A stand-in process table with one process of this account that hides its working folder
///  and one `uptime`,
///  so the start time decides whether it could be inside.
/// Why:
///   The ages are the whole question for a hidden folder,
///  and a fixture can write both numbers instead of waiting for a process to be born.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableOfAHiddenProcessStartedAt(pid, uptimeSeconds, startTicks);
/// ```
fn a_table_of_a_hidden_process_started_at(
    pid: u32,
    uptime_seconds: u64,
    start_ticks: u64,
) -> PathBuf {
    return saying_it_started(
        a_table_with_a_process_whose_folder_cannot_be_read(pid),
        pid,
        uptime_seconds,
        start_ticks,
    );
}

#[test]
fn a_hidden_process_older_than_the_worktree_does_not_count() {
    let root: PathBuf = fixture("process-hidden-older");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    // Up for a thousand seconds, started at the second, so it is older than a folder made five seconds ago.
    let table: PathBuf = a_table_of_a_hidden_process_started_at(4848, 1_000, 100);
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            Some(Duration::from_secs(5))
        ),
        None,
        "a process older than the folder is taken to be outside it, though one that changed into it afterwards is the miss this rule leaves"
    );
}

#[test]
fn a_hidden_process_younger_than_the_worktree_keeps_it() {
    let root: PathBuf = fixture("process-hidden-younger");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    // Up for a thousand seconds and started at the 999th, so it is younger than a folder made ten seconds ago.
    let table: PathBuf = a_table_of_a_hidden_process_started_at(4949, 1_000, 99_900);
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            Some(Duration::from_secs(10))
        ),
        Some(WorkingProcesses::named(
            4949,
            WorkingFolder::Unreadable,
            true,
            A_HIDDEN_PROGRAMS_UNLISTED_NAME
        )),
        "a process that started after the folder was made may be working in it"
    );
}

/// What:
///  A hidden process whose start is later than the uptime the table reports is answered as one that may be inside,
///  even for a folder made this instant.
/// Why:
///  The walk reads the machine's uptime once,
///  before its loop,
///  and judges every process it cannot see into by that one number:
///  a process that started after that read makes the subtraction go below zero,
///  and a clock cannot report a negative age,
///  so it is as young as the clock can say and no folder proves it outside.
///  That is the right answer for a removal,
///  which must never take a folder a process may be working in,
///  and it is why a control cannot ask the machine's whole table for its own helper:
///  measured 2026-11-30 in the whole library on a rented machine,
///  another control's hidden helper started between that read and the walk's reach of its entry,
///  and the walk answered it instead
///  (`left: Some(WorkingProcess { pid: 207182, folder: Unreadable, name: "git_policy_cli-" })`).
#[test]
fn a_hidden_process_that_started_after_the_tables_uptime_may_be_inside() {
    let root: PathBuf = fixture("process-hidden-after-uptime");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process may work in");
    // Up for a thousand seconds and started a second after that, which is the shape a start read after the uptime read leaves.
    let table: PathBuf = a_table_of_a_hidden_process_started_at(4747, 1_000, 100_100);
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            Some(Duration::ZERO)
        ),
        Some(WorkingProcesses::named(
            4747,
            WorkingFolder::Unreadable,
            true,
            A_HIDDEN_PROGRAMS_UNLISTED_NAME
        )),
        "a process whose start is not older than the folder may be inside it"
    );
}

#[test]
fn an_age_that_cannot_be_read_keeps_the_worktree() {
    assert!(
        !started_before(None, Some(Duration::from_secs(5))),
        "a process whose age is unknown may be inside"
    );
    assert!(
        !started_before(Some(Duration::from_secs(5)), None),
        "a folder whose age is unknown may hold the process"
    );
    assert!(
        started_before(Some(Duration::from_secs(6)), Some(Duration::from_secs(5))),
        "an older process is taken to be outside"
    );
    assert!(
        !started_before(Some(Duration::from_secs(4)), Some(Duration::from_secs(5))),
        "a younger one may be inside"
    );
}

/// What:
///  A stand-in process table with one process whose working folder is elsewhere
///  and whose one open file is `held`.
/// Why:
///   A descriptor is what a program that opened a file in the worktree and went on holds,
///  and a fixture writes the link the kernel would write instead of starting such a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWithOneProcessHolding(elsewhere, 'wt/work.txt', 4242);
/// ```
fn a_table_with_one_process_holding(
    elsewhere: &Path,
    held: &Path,
    pid: u32,
) -> PathBuf {
    let table: PathBuf = a_table_with_one_process_in(elsewhere, pid);
    let descriptors: PathBuf = table.join(pid.to_string()).join("fd");
    std::fs::create_dir_all(descriptors.as_path()).expect("a descriptor directory");
    std::os::unix::fs::symlink(held, descriptors.join("3"))
        .expect("the file the process holds open");
    return table;
}

/// What:
///  A process whose working folder is elsewhere and that holds a file open inside the worktree keeps it.
/// Why:
///   An editor,
///  a pager or a build started with `-C` from another directory works in a worktree without a working folder in it,
///  and removing the worktree pulls the file out from under it:
///  the working-folder read alone removed it
///  (a qwen4-max-preview audit of 0.6.1-alpha.10,
/// `574063773d`,
///  finding 2,
///  reproduced with a `tail -f` of a file in the worktree whose working folder was the fixture root).
#[test]
fn a_process_holding_a_file_inside_keeps_the_worktree_though_its_folder_is_elsewhere() {
    let root: PathBuf = fixture("process-open-file");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process works in");
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir(elsewhere.as_path()).expect("a folder the process was started in");
    let held: PathBuf = worktree.join("work.txt");
    std::fs::write(held.as_path(), b"the file the process holds\n")
        .expect("the file the process holds open");
    let table: PathBuf =
        a_table_with_one_process_holding(elsewhere.as_path(), held.as_path(), 5151);
    let found: Option<WorkingProcesses> = process_working_inside(
        worktree.as_path(),
        &worktree.join(".git"),
        table.as_path(),
        None,
    );
    assert_eq!(
        found,
        Some(WorkingProcesses::named(
            5151,
            WorkingFolder::OpenFile,
            false,
            A_FIXTURE_PROGRAMS_NAME
        )),
        "the descriptor into the worktree is found"
    );
    assert_eq!(
        found.expect("the process holding the file").why(),
        "process 5151 has a file open in it, though its working folder is elsewhere; `ps --pid 5151 --format lstart=,args=` shows its program and when it started to a person"
    );
}

/// What:
///  A descriptor into the worktree's own Git directory does not keep it.
/// Why:
///   Those files are the repository's administrative records,
///   not checkout files a program works in;
///   a commit service's marker or lock file opened there does not make the service a process working in the worktree.
#[test]
fn a_descriptor_into_the_worktrees_own_git_directory_does_not_count() {
    let root: PathBuf = fixture("process-open-file-git-dir");
    let worktree: PathBuf = root.join("worktree");
    let git_dir: PathBuf = worktree.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the worktree's own Git directory");
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir(elsewhere.as_path()).expect("a folder the process was started in");
    let marker: PathBuf = git_dir.join("index.lock.cli-git-marker-5151");
    std::fs::write(marker.as_path(), b"the service's own marker\n")
        .expect("the marker a service holds");
    let table: PathBuf =
        a_table_with_one_process_holding(elsewhere.as_path(), marker.as_path(), 5151);
    assert_eq!(
        process_working_inside(worktree.as_path(), git_dir.as_path(), table.as_path(), None),
        None,
        "a service's own marker is not a person working in the worktree"
    );
}

/// What:
///  A descriptor whose file is already unlinked still keeps the worktree it was in.
/// Why:
///   The kernel names such a target with ` (deleted)` after it,
///  and a removal would take the directory the file was in while the program still reads it.
#[test]
fn a_descriptor_whose_file_is_already_unlinked_counts() {
    let root: PathBuf = fixture("process-open-file-deleted");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder a process works in");
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir(elsewhere.as_path()).expect("a folder the process was started in");
    let gone: PathBuf = worktree.join("gone.txt");
    std::fs::write(gone.as_path(), b"the file the process holds\n")
        .expect("the file the process holds open");
    let named: String = format!("{} (deleted)", gone.display());
    let table: PathBuf =
        a_table_with_one_process_holding(elsewhere.as_path(), Path::new(named.as_str()), 5252);
    assert_eq!(
        process_working_inside(
            worktree.as_path(),
            &worktree.join(".git"),
            table.as_path(),
            None
        ),
        Some(WorkingProcesses::named(
            5252,
            WorkingFolder::OpenFile,
            false,
            A_FIXTURE_PROGRAMS_NAME
        )),
        "the text the kernel adds after an unlinked target does not hide it"
    );
}

/// What:
///  A shell started in `elsewhere` that holds `held` open on descriptor 3 and says so once it does.
/// Why:
///   A descriptor is the kernel's own record of what a program holds,
///  and only a real process proves the reading finds what the kernel writes there.
///  The shell says it holds the file by making `said`,
///  which happens only after the redirect that opens `held`:
///  a shell that has not reached its redirect is a process holding nothing,
///  so the control waits for that file instead of sleeping.
///  Its input is a pipe this control keeps open,
///  so the `read` after the marker waits until the control ends the helper,
///  and descriptor 3 stays open for every walk taken meanwhile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const helper = startAHolder({ script, held, said, elsewhere });
/// ```
fn start_a_holder(
    script: &str,
    held: &Path,
    said: &Path,
    elsewhere: &Path,
) -> Child {
    return spawn_owned(
        std::process::Command::new("sh")
            .args([
                "-c",
                script,
                held.to_str().expect("a UTF-8 file path"),
                said.to_str().expect("a UTF-8 marker path"),
            ])
            .current_dir(elsewhere)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null()),
    )
    .expect("a helper holding a file in the folder");
}

/// What:
///  A real process that holds a file open in a folder and was started elsewhere is found through the host's own entry
///  for it.
/// Why:
///  The stand-in table writes the links this control assumes;
///  only a real child proves the kernel writes them that way,
///  which is what the sweep reads on a person's machine.
///  The walk waits for the helper's own word that the file is open:
///  a walk taken straight after the start reads a table in which the helper holds nothing yet,
///  which is how this control failed in the gate on `0.6.1-alpha.38`,
///  answering `left: None` for a helper that was alive and wrote nothing to its standard error.
///  The table is the control's own and names the host's own entry,
///  because the machine's whole table holds processes of every other test of the run.
#[test]
fn a_real_process_holding_a_file_open_is_found_through_the_hosts_own_entry() {
    let root: PathBuf = fixture("process-real-open-file");
    let elsewhere: PathBuf = fixture("process-real-open-file-elsewhere");
    let held: PathBuf = root.join("held.txt");
    std::fs::write(held.as_path(), b"the file the helper holds\n")
        .expect("the file the helper holds open");
    // The helper opens `held` on descriptor 3 and then makes this file, which is the word the wait below is for.
    let said: PathBuf = elsewhere.join("it-holds-the-file");
    let mut helper: Child = start_a_holder(
        "exec 3<\"$0\"; : > \"$1\"; read x",
        held.as_path(),
        said.as_path(),
        elsewhere.as_path(),
    );
    assert!(
        wait_until(&|| {
            return said.exists();
        }),
        "the helper says it holds the file"
    );
    // The folder was made a moment ago, so every process that hides its working folder started before it.
    let table: PathBuf =
        a_table_whose_one_entry_is_the_hosts_own_answer_about(root.as_path(), helper.id());
    let found: Option<WorkingProcesses> = process_working_inside(
        root.as_path(),
        &root.join(".git"),
        table.as_path(),
        Some(Duration::ZERO),
    );
    // What: the helper's own number, read while the child still lives, because a bounded wait takes the child by value
    //  and the answer below names it.
    // Why:  the walk's answer is about that number, so it is read before the child is ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const helperPid = helper.id;
    // ```
    let helper_pid: u32 = helper.id();
    let _ended = helper.kill();
    // What: `wait_within` collects the ending of the helper this control killed, under `CHILD_TEST_DEADLINE`.
    // Why:  the walk's answer is about a helper that holds the file and then ends, so the ending must not be a wait
    //  the run can be held by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = waitWithin(helper, CHILD_TEST_DEADLINE);   // throws at the ceiling
    // ```
    let _waited = wait_within(helper, CHILD_TEST_DEADLINE);
    assert_eq!(
        found,
        Some(WorkingProcesses::named(
            helper_pid,
            WorkingFolder::OpenFile,
            true,
            "sh"
        )),
        "the helper's own descriptor is named"
    );
}

/// What:
///  The two orders the gate's failure falls between:
///  a walk taken before the helper opens the file names it for nothing,
///  and a walk taken after the helper said it holds the file names it.
/// Why:
///  The control above failed in two gate runs by reading the table too early,
///  and neither the reading nor the control is shown right by repeating a race:
///  this control makes each order happen once,
///  so the order the table answers nothing in is seen every time this runs,
///  and the answer the other order earns is seen in the same run.
///  The helper opens nothing until this control says so on the helper's own input,
///  so no sleep and no luck decides which order the first walk meets.
///  The table is the control's own and names the host's own entry,
///  so the two walks differ in nothing but the helper's own state.
#[test]
fn a_walk_before_the_helper_opens_the_file_names_nothing_and_a_walk_after_it_names_the_helper() {
    let root: PathBuf = fixture("process-real-open-file-orders");
    let elsewhere: PathBuf = fixture("process-real-open-file-orders-elsewhere");
    let held: PathBuf = root.join("held.txt");
    std::fs::write(held.as_path(), b"the file the helper holds\n")
        .expect("the file the helper holds open");
    let said: PathBuf = elsewhere.join("it-holds-the-file");
    let mut helper: Child = start_a_holder(
        "read go || exit 1; exec 3<\"$0\"; : > \"$1\"; read x",
        held.as_path(),
        said.as_path(),
        elsewhere.as_path(),
    );
    let table: PathBuf =
        a_table_whose_one_entry_is_the_hosts_own_answer_about(root.as_path(), helper.id());
    let before: Option<WorkingProcesses> = process_working_inside(
        root.as_path(),
        &root.join(".git"),
        table.as_path(),
        Some(Duration::ZERO),
    );
    assert!(
        !before.as_ref().is_some_and(|working| {
            return working
                .processes
                .iter()
                .any(|one| return one.pid == helper.id());
        }),
        "the file is not open yet, so nothing the table says names the helper: {before:?}"
    );
    {
        use std::io::Write as _;
        let go: &mut std::process::ChildStdin =
            helper.stdin.as_mut().expect("the helper's own input");
        go.write_all(b"go\n")
            .expect("the helper is told to open the file");
        go.flush().expect("the word reaches the helper");
    }
    assert!(
        wait_until(&|| {
            return said.exists();
        }),
        "the helper says it holds the file"
    );
    let after: Option<WorkingProcesses> = process_working_inside(
        root.as_path(),
        &root.join(".git"),
        table.as_path(),
        Some(Duration::ZERO),
    );
    // What: the helper's own number, read while the child still lives, because a bounded wait takes the child by value
    //  and the answer below names it.
    // Why:  the second walk's answer is about that number, so it is read before the child is ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const helperPid = helper.id;
    // ```
    let helper_pid: u32 = helper.id();
    let _ended = helper.kill();
    // What: `wait_within` collects the ending of the helper this control killed, under `CHILD_TEST_DEADLINE`.
    // Why:  the second walk is taken while the helper holds the file, and its ending must not be a wait the run can be
    //  held by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = waitWithin(helper, CHILD_TEST_DEADLINE);   // throws at the ceiling
    // ```
    let _waited = wait_within(helper, CHILD_TEST_DEADLINE);
    assert_eq!(
        after,
        Some(WorkingProcesses::named(
            helper_pid,
            WorkingFolder::OpenFile,
            true,
            "sh"
        )),
        "the same walk names the helper once it holds the file"
    );
}

/// What:
///  Every read this rule makes of a process that hid its own working folder answers,
///  and the answer keeps the worktree and names the program.
/// Why:
///   A fixture writes the `cwd` the kernel refuses,
///  and only a real program that hid its own folder shows what the kernel answers about such a process:
///  this is the shape the screen locker of 2026-11-20 had,
///  and its words must name it rather than leave a person to run `ps` by hand.
///  `PR_SET_DUMPABLE` is reset by `execve`,
///  so the hiding has to happen in a process this binary ran,
///  with no exec after the call,
///  which is what the child body does.
///  The reads are taken on this child's own entry rather than through a walk of the machine's table:
///  a walk answers with the first process that keeps a worktree,
///  and a machine whose services hide their folders has some of those of its own.
///  The worktree it is read against does not exist:
///  the two namespaces here share their mount table,
///  so the read answers on that first fact and never reaches the covering mount.
#[test]
fn a_real_hidden_process_answers_every_read_and_keeps_the_worktree_with_its_program_named() {
    let elsewhere: PathBuf = fixture("process-real-hidden");
    let ready: PathBuf = elsewhere.join("it-hides-its-folder");
    let mut child: Child = start_the_test_binary(ChildTest {
        exact_test: "extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside::tests::a_hidden_process_body_waits",
        environment: &[(HIDE_AND_WAIT, ready.as_os_str())],
        ignored: true,
        standard_output: std::process::Stdio::null(),
        standard_error: std::process::Stdio::null(),
        ..ChildTest::default()
    });
    assert!(
        wait_until(&|| {
            return ready.exists();
        }),
        "the child says it hid its working folder"
    );
    // What: the child's own number, read while it still lives, because a bounded wait takes the child by value and the
    //  words below name it.
    // Why:  the kernel's answers are about that number, so it is read before the child is ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const childPid = child.id;
    // ```
    let child_pid: u32 = child.id();
    let entry: PathBuf = Path::new("/proc").join(child_pid.to_string());
    let refused: std::io::Error = std::fs::read_link(entry.join("cwd")).expect_err(
        "the kernel must refuse the working folder of a process no reader may look into",
    );
    let age_of_a_folder_older_than_the_child: Option<Duration> =
        Some(A_WORKTREE_OLDER_THAN_ANY_CHILD);
    let may_be_inside: bool = super::could_be_working_inside(
        entry.as_path(),
        Path::new("/proc"),
        child_pid,
        super::uptime_of(Path::new("/proc")),
        age_of_a_folder_older_than_the_child,
    );
    let name: String = super::name_of(entry.as_path());
    let ours: bool = super::owned_by_this_account(entry.as_path());
    let in_its_own_namespace: bool =
        crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::worktree_process_mount_namespace::stands_in_its_own_mount_namespace(
            entry.as_path(),
            Path::new("/proc"),
            elsewhere.as_path(),
        );
    let _killed: std::io::Result<()> = child.kill();
    // What: `wait_within` collects the ending of the child of this test binary this control killed, under
    //  `CHILD_TEST_DEADLINE`.
    // Why:  a child that never ends must fail this control at a stated ceiling instead of holding the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = waitWithin(child, CHILD_TEST_DEADLINE);   // throws at the ceiling
    // ```
    let _waited: std::io::Result<std::process::ExitStatus> =
        wait_within(child, CHILD_TEST_DEADLINE);
    assert_ne!(
        refused.kind(),
        std::io::ErrorKind::NotFound,
        "the process is there and the kernel refuses the look into it"
    );
    assert!(ours, "the process belongs to this account");
    assert!(
        !name.is_empty(),
        "the kernel answers the name of the program a hidden process runs"
    );
    assert!(
        !in_its_own_namespace,
        "a program that hides its folder still stands in this command's own mount namespace"
    );
    assert!(
        may_be_inside && !in_its_own_namespace,
        "nothing proves such a process is outside the worktree, so it keeps it"
    );
    let why: String =
        WorkingProcesses::named(child_pid, WorkingFolder::Unreadable, true, name.as_str()).why();
    assert!(
        why.contains(&format!("process {} ({name})", child_pid)),
        "the words name the program: {why}"
    );
    assert!(why.contains("hides its working folder"), "{why}");
    assert!(
        why.contains("unlocking the screen ends the screen locker"),
        "{why}"
    );
}

/// The variable that says a started child is the body below,
/// and the file it says it is ready in.
const HIDE_AND_WAIT: &str = "CLI_GIT_TEST_HIDDEN_PROCESS";

/// How old the folder a control reads its child against is.
/// Why:
///  A child of a control started less than a second ago,
///  and the age rule takes a process older than the folder to be outside it,
///  so a folder made this moment would answer that every process on the machine started before it.
///  The number is the control's own statement of the folder's age,
///  as every other control of this file states it.
const A_WORKTREE_OLDER_THAN_ANY_CHILD: Duration = Duration::from_secs(600);

/// What:
///  The child body:
///  make this process one no other reader may look into,
///  say it is ready in the file it is given,
///  and wait to be ended.
/// Why:
///   `PR_SET_DUMPABLE` 0 is what a screen locker does,
///  and it is reset by `execve`,
///  so the call has to be made here,
///  after the test binary started and with no exec after it.
///  This body is started with no `unshare` in front of it,
///  because a copy of the mount namespace made inside a user namespace this account owns
///  leaves the working folder readable
///  (measured 2026-12-01 on a rented machine:
///  `dumpable=0`,
///  and `cwd`,
///  `root`,
///  `exe` and `ns/mnt` answered
///  though `fd`,
///  `status` and `mountinfo` were refused).
///  The process waits rather than ending,
///  because a control reads its entry while it is alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!process.env[HIDE_AND_WAIT]) return; prctl(PR_SET_DUMPABLE, 0); writeFileSync(ready, 'ready'); park();
/// ```
#[test]
#[ignore = "the body of the control that reads a process which hid its own working folder"]
fn a_hidden_process_body_waits() {
    let Ok(ready) = std::env::var(HIDE_AND_WAIT) else {
        return;
    };
    // SAFETY: `prctl` takes four integers and touches no memory of this process.
    let refused: libc::c_int = unsafe { libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0) };
    assert_eq!(
        refused, 0,
        "the body must become one no reader may look into"
    );
    std::fs::write(ready, b"ready\n").expect("the word that it is waiting");
    std::thread::park();
}

/// What:
///  What this module's own source says about the bound on its read of a process's name:
///  the constant that holds the bound is named for the file this program reads,
///  and the words beside it say which of the two limits is the kernel's and which is this program's.
/// Why:
///   The constant was named `THE_KERNEL_S_COMM_LIMIT` while it held this program's 64 bytes,
///  four times the 16 the kernel keeps a name in,
///  so a reader took the number for the kernel's own limit (issue 6828).
///  A name is a fact no invocation shows wrong:
///  only a reading of the source holds it,
///  and the reading asks for the words beside the declaration itself,
///  so a bound written somewhere else in this file answers for nothing.
#[test]
fn the_name_read_bound_is_named_for_the_file_this_program_reads() {
    let source: &str = include_str!("worktree_process_inside.rs");
    // The declaration the name is read from,
    // spelled as the line writes it so a renamed bound is a finding rather than a near miss.
    let declaration: &str = "const PROCESS_NAME_FILE_LIMIT: u64 =";
    let declared_at: usize = source.find(declaration).expect(
        "the bound on the read of a process's name must be declared as \
         `const PROCESS_NAME_FILE_LIMIT: u64 = ...`, so its name says which file it bounds",
    );
    assert!(
        !source.contains("THE_KERNEL_S_COMM_LIMIT"),
        "the bound is this program's own, so no name of it may read as the kernel's limit"
    );
    // The doc block above the declaration: every line of it, and nothing above its first line.
    let mut doc_lines: Vec<&str> = Vec::new();
    for line in source[..declared_at].lines().rev() {
        if !line.trim_start().starts_with("///") {
            break;
        }
        doc_lines.push(line);
    }
    // The same lines in the order the file writes them.
    let doc: String = doc_lines
        .into_iter()
        .rev()
        .collect::<Vec<&str>>()
        .join("\n");
    assert!(
        doc.contains("`/proc/<pid>/comm`"),
        "the words say which file the bound is on: {doc}"
    );
    assert!(
        doc.contains("`TASK_COMM_LEN`"),
        "the words name the kernel's own limit, so a reader can tell the two apart: {doc}"
    );
    assert!(
        doc.contains("this program's own bound"),
        "the words say whose bound the number is: {doc}"
    );
}

/// What:
///  A stand-in process table with two processes of this account whose working folder is `working`,
///  each numbered and named as a control gives them.
/// Why:
///  The walk answers every process that keeps the worktree now,
///  and a table with one entry cannot show that it answers more than one,
///  nor that its answer keeps the order the kernel's listing gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWithTwoProcesses(worktree, [4242, 'a-fixture-program'], [4343, 'another-fixture-program']);
/// ```
fn a_table_with_two_processes(
    working: &Path,
    first: (u32, &str),
    second: (u32, &str),
) -> PathBuf {
    let root: PathBuf = fixture(&format!("process-table-{}-{}", first.0, second.0));
    let table: PathBuf = root.join("proc");
    std::fs::create_dir_all(table.as_path()).expect("a process table");
    std::fs::create_dir_all(table.join("self").as_path()).expect("this command's own entry");
    std::fs::write(
        table.join("self").join("mountinfo").as_path(),
        THE_TABLE_OF_THIS_NAMESPACE,
    )
    .expect("this command's own mount table");
    for (pid, name) in [first, second] {
        let entry: PathBuf = table.join(pid.to_string());
        std::fs::create_dir_all(entry.as_path()).expect("a process entry");
        std::os::unix::fs::symlink(working, entry.join("cwd"))
            .expect("the working folder of the process");
        std::fs::write(entry.join("comm").as_path(), format!("{name}\n"))
            .expect("the name the kernel shows");
    }
    return table;
}

/// What:
///  The numbers the kernel's listing of `table` gives,
///  in its own order.
/// Why:
///  A control compares the walk's answer with the order the listing gave,
///  and never with the order its own fixture calls made the entries in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listed = theNumbersTheListingGives(table); // [4242, 4343]
/// ```
fn the_numbers_the_listing_gives(table: &Path) -> Vec<u32> {
    return std::fs::read_dir(table)
        .expect("the table")
        .flatten()
        .filter_map(|entry| {
            return entry.file_name().to_string_lossy().parse::<u32>().ok();
        })
        .collect();
}

/// What:
///  A table holding two processes that keep the worktree is answered with both of them,
///  in the order the kernel's listing gives them.
/// Why:
///  The rule is that the walk answers every process which keeps a worktree,
///  because a person has to end all of them,
///  and a walk that answered one would leave the other unspoken for.
///  The order is the listing's and not the fixture's:
///  a person reads the numbers in the order the walk met them,
///  and a control that asserted its own creation order would assert the filesystem's.
#[test]
fn a_table_with_two_processes_is_answered_with_both_in_the_listings_order() {
    let root: PathBuf = fixture("process-two-inside");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir(worktree.as_path()).expect("a folder two processes work in");
    let table: PathBuf = a_table_with_two_processes(
        worktree.as_path(),
        (4242, A_FIXTURE_PROGRAMS_NAME),
        (4343, "another-fixture-program"),
    );
    // What: the numbers the kernel's listing gives, in its own order.
    // Why:  the answer is compared with this list, and with nothing the fixture assumed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = theNumbersTheListingGives(table);
    // ```
    let listed: Vec<u32> = the_numbers_the_listing_gives(table.as_path());
    // What: the walk's answer for that table.
    // Why:  both processes work inside the worktree, so both are answers that keep it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = processWorkingInside(worktree, join(worktree, '.git'), table, undefined);
    // ```
    let found: Option<WorkingProcesses> = process_working_inside(
        worktree.as_path(),
        &worktree.join(".git"),
        table.as_path(),
        None,
    );
    // What: the numbers of the processes the walk answered about, in the answer's order.
    // Why:  the answer's processes are the fact, and their numbers are what a person acts on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered = found.processes.map((one) => one.pid);
    // ```
    let answered: Vec<u32> = found
        .expect("both processes work inside the worktree")
        .processes
        .iter()
        .map(|one| return one.pid)
        .collect();
    // What: the answer names both processes, in the listing's own order.
    // Why:  a walk that stopped at the first would answer one, and a walk that sorted would answer another order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(answered.length === 2 && answered.join(',') === listed.join(','));
    // ```
    assert_eq!(
        answered, listed,
        "the walk answers every process that keeps the worktree, in the order the kernel's listing gives them"
    );
}

/// What:
///  A reason for two processes of this account that hide their working folders
///  names both and says the sentence they share once.
/// Why:
///  A person has to end both,
///  and a reason that said the shared sentence twice would bury the command the notice adds after it;
///  a reason that named one would leave the other to be found by hand.
#[test]
fn a_reason_names_both_processes_that_hide_their_folders() {
    let two: WorkingProcesses = WorkingProcesses::named_each(
        vec![
            a_process(304653, WorkingFolder::Unreadable, "sshd"),
            a_process(304949, WorkingFolder::Unreadable, "native_binary-4"),
        ],
        true,
    );
    // What: the words a person reads for those two processes.
    // Why:  this is the reason the merge's line, the record and the service's journal carry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = two.why();
    // ```
    let why: String = two.why();
    // What: the reason opens with both processes, each by its number and the program the kernel shows.
    // Why:  a person reads which programs to end before they read anything else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(why.startsWith('process 304653 (sshd) and process 304949 (native_binary-4) belong to this account, ...'));
    // ```
    assert!(
        why.starts_with(
            "process 304653 (sshd) and process 304949 (native_binary-4) belong to this account, and hide their working folders,"
        ),
        "the reason names both, in the listing's order, and says what they share: {why}"
    );
    // What: the sentence the two processes share is said once, and so is the way on.
    // Why:  a reason that repeated them would read as two sentences about one process each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(why.match(/so the kernel refuses this account every answer/g).length === 1);
    // ```
    assert_eq!(
        why.matches("so the kernel refuses this account every answer")
            .count(),
        1,
        "the shared sentence is said once: {why}"
    );
    assert_eq!(
        why.matches("unlocking the screen ends the screen locker")
            .count(),
        1,
        "the way on is said once: {why}"
    );
    // What: each process is named once, and one command names both of them.
    // Why:  a number repeated or a command missing leaves a person unable to act on that process,
    //  and one command for both is one line rather than two.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [pid, name] of [[304653, 'sshd'], [304949, 'native_binary-4']]) { ... }
    // assert(why.match(/`ps --pid /g).length === 1 && why.includes('`ps --pid 304653,304949 --format lstart=,args=`'));
    // ```
    for (pid, name) in [(304653, "sshd"), (304949, "native_binary-4")] {
        assert_eq!(
            why.matches(format!("process {pid} ({name})").as_str())
                .count(),
            1,
            "the reason names process {pid} once: {why}"
        );
    }
    assert_eq!(
        why.matches("`ps --pid ").count(),
        1,
        "the reason gives one ps command: {why}"
    );
    assert!(
        why.contains("`ps --pid 304653,304949 --format lstart=,args=`"),
        "the one command names both processes' numbers: {why}"
    );
}

/// What:
///  A reason for as many processes as the shared bound names every one of them,
///  counts none as others,
///  and gives one command for them all.
/// Why:
///  The bound is what every message names,
///  so exactly that many is the widest reason that hides nothing behind a count;
///  the processes they share a sentence with are still said once.
#[test]
fn a_reason_names_every_process_when_there_are_as_many_as_the_bound() {
    // What: the five process records the reason is written for, in the listing's order.
    // Why:  each number and name is what the reason has to carry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const given = [[304653, 'sshd'], [304700, 'sshd'], [304949, 'native_binary-4'], [304981, 'kscreenlocker_g'], [305002, 'git_policy_cli-']];
    // ```
    let given: [(u32, &str); 5] = [
        (304653, "sshd"),
        (304700, "sshd"),
        (304949, "native_binary-4"),
        (304981, "kscreenlocker_g"),
        (305002, "git_policy_cli-"),
    ];
    // What: the answer those five processes are named in.
    // Why:  it is the answer the walk would give for a machine with five processes that hide their folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const five = WorkingProcesses.namedEach(given.map(([pid, name]) => aProcess(pid, 'unreadable', name)), true);
    // ```
    let five: WorkingProcesses = WorkingProcesses::named_each(
        given
            .iter()
            .map(|(pid, name)| return a_process(*pid, WorkingFolder::Unreadable, *name))
            .collect(),
        true,
    );
    // What: the words a person reads for those five processes.
    // Why:  this is the reason the merge's line, the record and the service's journal carry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = five.why();
    // ```
    let why: String = five.why();
    // What: the shared sentence and the way on are each said once, however many processes there are.
    // Why:  the reason's length grows with the numbers a person must act on, and with nothing repeated.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(why.match(/so the kernel refuses this account every answer/g).length === 1);
    // ```
    assert_eq!(
        why.matches("so the kernel refuses this account every answer")
            .count(),
        1,
        "the shared sentence is said once: {why}"
    );
    assert_eq!(
        why.matches("unlocking the screen ends the screen locker")
            .count(),
        1,
        "the way on is said once: {why}"
    );
    // What: every one of the five is named, in the listing's order, and one command covers them all.
    // Why:  a count would leave four of them for a person to find, and the reason is the only place they are named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [pid, name] of given) { assert(why.includes(`process ${pid} (${name})`)); }
    // ```
    for (pid, name) in given {
        assert_eq!(
            why.matches(format!("process {pid} ({name})").as_str())
                .count(),
            1,
            "the reason names process {pid} once: {why}"
        );
    }
    assert_eq!(
        why.matches("`ps --pid ").count(),
        1,
        "the reason gives one ps command: {why}"
    );
    assert!(
        why.contains("`ps --pid 304653,304700,304949,304981,305002 --format lstart=,args=`"),
        "the one command names all five numbers: {why}"
    );
    assert!(
        !why.contains(" more"),
        "exactly as many as the bound leaves no others to count: {why}"
    );
    // What: the reason names five processes and no sixth.
    // Why:  a reason that named a process twice, or one nobody read, would pass the two checks above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(why.match(/process /g).length === given.length);
    // ```
    assert_eq!(
        why.matches("process ").count(),
        given.len(),
        "the reason names every one of the five and no process twice: {why}"
    );
}

/// What:
///  The reason a machine names programs in for tests of its bound.
/// Why:
///  Each test below asks the same words about a given number of one kind,
///  so the records those words are written for are made here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// processesOf(5, 'unreadable')
/// ```
fn processes_of(
    count: usize,
    folder: WorkingFolder,
) -> WorkingProcesses {
    // What: one process record for each number the test asks for.
    // Why:  the records carry the same order every reason test reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const processes: WorkingProcess[] = [];
    // ```
    let mut processes: Vec<WorkingProcess> = Vec::new();
    for number in 0..count {
        // What: the process number this record carries, derived from the test's own first number.
        // Why:  a number repeated would make a count of names pass for a count of processes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = 1000 + number;
        // ```
        let pid: u32 = 1000 + u32::try_from(number).expect("a small test number");
        // What: the program name this record carries.
        // Why:  a hidden process is named with the program the kernel shows for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = `program-${number}`;
        // ```
        let name: String = format!("program-{number}");
        processes.push(a_process(pid, folder, name.as_str()));
    }
    return WorkingProcesses::named_each(processes, true);
}

/// What:
///  The kinds of answer a reason can hold,
///  in the order the reason reads them.
/// Why:
///  Each kind's bounds are tested alike,
///  and the list is the knowledge order the message names first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_KINDS = ['inside', 'open-file', 'open-files-unreadable', 'unreadable'];
/// ```
const THE_KINDS: &[WorkingFolder] = &[
    WorkingFolder::Inside,
    WorkingFolder::OpenFile,
    WorkingFolder::OpenFilesUnreadable,
    WorkingFolder::Unreadable,
];

/// What:
///  With one program each kind names it,
///  counts no others,
///  gives it one ps command,
///  and a hidden one says what to do.
/// Why:
///  One program is the case a person meets most often,
///  and every kind's sentence has to stay usable there.
#[test]
fn a_reason_for_one_program_names_it_and_gives_one_ps_command() {
    for folder in THE_KINDS {
        let why: String = processes_of(1, *folder).why();
        assert!(
            why.contains("process 1000"),
            "the reason names the one program for {folder:?}: {why}"
        );
        assert!(
            !why.contains(" more"),
            "the reason counts no others for {folder:?}: {why}"
        );
        assert_eq!(
            why.matches("`ps --pid ").count(),
            1,
            "the reason gives one ps command for {folder:?}: {why}"
        );
        assert!(
            why.contains("`ps --pid 1000 --format lstart=,args=`"),
            "the one command names the process for {folder:?}: {why}"
        );
        if matches!(
            folder,
            WorkingFolder::OpenFilesUnreadable | WorkingFolder::Unreadable
        ) {
            assert!(
                why.contains("End that program") && why.contains("run the command again"),
                "a hidden program's reason says what to do for {folder:?}: {why}"
            );
        }
    }
}

/// What:
///  With exactly the shared bound of programs each kind names every one,
///  counts none,
///  and gives one ps command for all.
/// Why:
///  The bound is where the naming stops,
///  so exactly that many must all stand in the message and in its one command.
#[test]
fn a_reason_for_the_bound_of_programs_names_all_and_gives_one_ps_command() {
    for folder in THE_KINDS {
        let why: String = processes_of(SHARED_PROGRAMS_NAMED, *folder).why();
        for number in 0..SHARED_PROGRAMS_NAMED {
            // What: the process number this iteration expects named.
            // Why:  every one of the bound is named, and none is dropped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pid = 1000 + number;
            // ```
            let pid: u32 = 1000 + u32::try_from(number).expect("a small test number");
            assert_eq!(
                why.matches(format!("process {pid}").as_str()).count(),
                1,
                "the reason names process {pid} once for {folder:?}: {why}"
            );
        }
        assert!(
            !why.contains(" more"),
            "as many as the bound counts no others for {folder:?}: {why}"
        );
        assert_eq!(
            why.matches("`ps --pid ").count(),
            1,
            "the reason gives one ps command for {folder:?}: {why}"
        );
        // What: the process numbers of every named process, in the listing's order.
        // Why:  one command names all of them and no other.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const numbers = Array.from({ length: SHARED_PROGRAMS_NAMED }, (_, n) => String(1000 + n)).join(',');
        // ```
        let numbers: String = (0..SHARED_PROGRAMS_NAMED)
            .map(|number| {
                return (1000 + u32::try_from(number).expect("a small test number")).to_string();
            })
            .collect::<Vec<String>>()
            .join(",");
        assert!(
            why.contains(format!("`ps --pid {numbers} --format lstart=,args=`").as_str()),
            "the one command names every process for {folder:?}: {why}"
        );
    }
}

/// What:
///  With a hundred programs the reason names a few,
///  counts the others,
///  gives one ps command,
///  fits one screen,
///  and still says what to do.
/// Why:
///  The state a rented machine met named over a hundred hidden programs and grew past ten thousand characters;
///  a person has to read it whole and know what to do.
#[test]
fn a_reason_for_a_hundred_programs_names_a_few_counts_the_rest_and_fits_a_screen() {
    // What: how wide one terminal is for the screen the reason must fit.
    // Why:  a line wraps at this width, and the reason is judged as a person sees it on a screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const TERMINAL_COLUMNS = 80;
    // ```
    const TERMINAL_COLUMNS: usize = 80;
    // What: how many lines one terminal screen holds for the reason.
    // Why:  the bound is one screen, so the reason's characters must fit this many wrapped lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const TERMINAL_ROWS = 24;
    // ```
    const TERMINAL_ROWS: usize = 24;
    // What: how many hidden programs this reason is written for.
    // Why:  a hundred is the state the issue measured, and the state the bound must keep short.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const HUNDRED_PROGRAMS = 100;
    // ```
    const HUNDRED_PROGRAMS: usize = 100;
    let processes: WorkingProcesses = processes_of(HUNDRED_PROGRAMS, WorkingFolder::Unreadable);
    let why: String = processes.why();
    for number in 0..SHARED_PROGRAMS_NAMED {
        // What: the process number this iteration expects named.
        // Why:  the first programs by the listing's order are the ones worth naming.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = 1000 + number;
        // ```
        let pid: u32 = 1000 + u32::try_from(number).expect("a small test number");
        assert_eq!(
            why.matches(format!("process {pid} (program-{number})").as_str())
                .count(),
            1,
            "the reason names process {pid} once: {why}"
        );
    }
    // What: the process number beyond the named few.
    // Why:  it stands among the others, so neither the names nor the command may carry it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstOmitted = 1000 + SHARED_PROGRAMS_NAMED;
    // ```
    let first_omitted: u32 =
        1000 + u32::try_from(SHARED_PROGRAMS_NAMED).expect("a small test number");
    assert!(
        !why.contains(first_omitted.to_string().as_str()),
        "the reason omits the process past the bound: {why}"
    );
    // What: how many programs the reason counts beyond the ones it names.
    // Why:  the message has to say how many others there are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const omitted = HUNDRED_PROGRAMS - SHARED_PROGRAMS_NAMED;
    // ```
    let omitted: usize = HUNDRED_PROGRAMS - SHARED_PROGRAMS_NAMED;
    assert!(
        why.contains(format!(", and {omitted} more").as_str()),
        "the reason gives the number of the others: {why}"
    );
    assert_eq!(
        why.matches("`ps --pid ").count(),
        1,
        "the reason gives one ps command: {why}"
    );
    assert!(
        why.contains("`ps --pid 1000,1001,1002,1003,1004 --format lstart=,args=`"),
        "the one command names only the processes the message names: {why}"
    );
    assert!(
        why.chars().count() <= TERMINAL_COLUMNS * TERMINAL_ROWS,
        "the reason for a hundred programs fits one screen of {TERMINAL_COLUMNS} by {TERMINAL_ROWS}: {} characters",
        why.chars().count()
    );
    assert!(
        why.contains("End those programs") && why.contains("run the command again"),
        "the reason still says what to do: {why}"
    );
    // What: the complete list of all hundred processes the service logs.
    // Why:  the message names a few, and the journal still has every process once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const complete = processes.allNamed();
    // ```
    let complete: String = processes.all_named();
    for number in 0..HUNDRED_PROGRAMS {
        // What: the process number this iteration expects in the complete list.
        // Why:  every process the message counted stands in the service's list once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pid = 1000 + number;
        // ```
        let pid: u32 = 1000 + u32::try_from(number).expect("a small test number");
        assert_eq!(
            complete.matches(format!("process {pid} ").as_str()).count(),
            1,
            "the complete list names process {pid} once: {complete}"
        );
    }
}

/// What:
///  Whether the kinds' names are chosen in the order the wrapper knows most about them.
/// Why:
///  The message names only a few,
///  so the ones whose folder or open files the kernel showed stand before the hidden guesses.
#[test]
fn a_reason_names_the_programs_the_wrapper_knows_most_about_first() {
    // What: the processes of four kinds, with the hidden ones first in the kernel's listing.
    // Why:  the reason's knowledge order must choose the shown kinds before the hidden ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const given = [unreadable(10..12), openFilesUnreadable(7..9), openFile(4..6), inside(1..3)];
    // ```
    let given: Vec<WorkingProcess> = vec![
        a_process(10, WorkingFolder::Unreadable, "hidden-1"),
        a_process(11, WorkingFolder::Unreadable, "hidden-2"),
        a_process(12, WorkingFolder::Unreadable, "hidden-3"),
        a_process(7, WorkingFolder::OpenFilesUnreadable, "files-hidden-1"),
        a_process(8, WorkingFolder::OpenFilesUnreadable, "files-hidden-2"),
        a_process(9, WorkingFolder::OpenFilesUnreadable, "files-hidden-3"),
        a_process(4, WorkingFolder::OpenFile, "open-1"),
        a_process(5, WorkingFolder::OpenFile, "open-2"),
        a_process(6, WorkingFolder::OpenFile, "open-3"),
        a_process(1, WorkingFolder::Inside, "inside-1"),
        a_process(2, WorkingFolder::Inside, "inside-2"),
        a_process(3, WorkingFolder::Inside, "inside-3"),
    ];
    let why: String = WorkingProcesses::named_each(given, true).why();
    for pid in [1, 2, 3, 4, 5] {
        assert_eq!(
            why.matches(format!("process {pid}").as_str()).count(),
            1,
            "the reason names process {pid}, one the wrapper knows most about: {why}"
        );
    }
    for pid in [6, 7, 8, 9, 10, 11, 12] {
        assert!(
            !why.contains(format!("process {pid}").as_str()),
            "the reason leaves process {pid} to the count: {why}"
        );
    }
    assert!(
        why.contains(", and 1 more"),
        "the kind that lost its last named process counts it: {why}"
    );
    assert!(
        why.contains("3 other programs"),
        "a kind with no named process still says how many it holds: {why}"
    );
}
