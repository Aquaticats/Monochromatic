//! What:
//!  The controls of the pass that finds the path holders of the command's own mount namespace:
//!  one holder shape end to end,
//!  the three exclusions,
//!  the blind spots a refused read leaves,
//!  and the one control that holds this read against the release's read of a holder namespace.
//! Why:
//!  The pass is what a removal asks before it unmounts anything,
//!  so a control has to show each of these answers through the same call the removal would make,
//!  over a fixture tree the control wrote and never over this machine's processes.
//!  The last control is the round's own red:
//!  the release's read of a holder namespace answers that a process holding the clone through its program,
//!  a mapping its folder names,
//!  a thread's own working directory or a bound socket holds nothing today.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const seen = thePathHoldersTheCommandsNamespaceHas({ recordsRoot: root, namespace: 'mnt:[4026532001]', mountPoints: ['/srv/slot'] });
//! expect(seen.holders[0].how).toBe('working-directory');
//! ```

use super::{
    TheCommandsOwnNamespace,
    the_path_holders_the_commands_namespace_has,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::STARTED_FIELD;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_live_process_table::TheLiveProcessTable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_path_holders_the_commands_namespace_has::AReadThatShowsAPathHolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_reads_of_one_process_of_the_commands_namespace::{
    THREADS_FOLDER,
    this_accounts_user,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::root_mode_names::ZEDLET_START_NAME;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    TaskHolds,
};
use std::path::{
    Path,
    PathBuf,
};

/// The mount namespace every control's processes stand in,
/// which is the command's own in the request the control makes.
const THE_COMMANDS_NAMESPACE: &str = "mnt:[4026532001]";

/// The namespace one control's other process stands in,
/// which is another copy of the folder at the same path.
const ANOTHER_NAMESPACE: &str = "mnt:[4026532999]";

/// The clone's mount point in every control's own fixture.
const THE_CLONES_MOUNT_POINT: &str = "/srv/slot";

/// The process number every control's one holder carries.
const THE_HOLDERS_NUMBER: i32 = 4242;

/// The session every control's holder belongs to.
const THE_HOLDERS_SESSION: i32 = 4100;

/// The start time every control's holder carries,
/// in clock ticks since boot.
const THE_HOLDERS_STARTED: u64 = 900_000;

/// One folder of a control's own,
/// which the thread's fixtures remove however the control ends.
fn a_fixture(name: &str) -> PathBuf {
    return fixture(name);
}

/// One link at `at` that names `target`,
/// which need not exist:
/// the kernel answers a link by its target's text and never by resolving it.
fn a_link(
    target: &Path,
    at: &Path,
) {
    std::os::unix::fs::symlink(target, at).expect("a link of the control's own");
}

/// What:
///  One process record as the kernel prints it,
///  after its command name,
///  with the start time in the field the parser reads.
/// Why:
///  The pass reads a record to name a holder by its number,
///  its command word and its start time,
///  and the record is the kernel's own format rather than a made-up line
///  (`process_session_record_tests.rs` writes its fixtures the same way).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stat = `${pid} (${command}) ${state} 1 1 ${session} ... ${started}`;
/// ```
fn a_record_of(
    pid: i32,
    command: &str,
    session: i32,
    started: u64,
) -> String {
    let mut fields: Vec<String> = vec![
        String::from("S"),
        String::from("1"),
        String::from("1"),
        session.to_string(),
    ];
    while fields.len() < STARTED_FIELD {
        fields.push(String::from("0"));
    }
    fields.push(started.to_string());
    return format!("{pid} ({command}) {}\n", fields.join(" "));
}

/// What:
///  The status file the kernel writes for a process of the account given.
/// Why:
///  The pass reads the account before any other read,
///  and this is the one file it answers from for a process that hides every other one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = `Name:\tsleep\nUid:\t${account}\t0\t0\t${account + 1}\n`;
/// ```
fn a_status_of(account: u32) -> String {
    // What: the four numbers of a row whose filesystem user is not its real one, as a setuid program leaves them.
    // Why:  a reader that took another number of the row for the account would read this process as one of
    //       another account's and answer no row at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Name:\tsleep\nUid:\t${account}\t0\t0\t${account + 1}\n`;
    // ```
    return format!(
        "Name:\tsleep\nUid:\t{account}\t0\t0\t{}\n",
        account.wrapping_add(1)
    );
}

/// The bytes of `/proc/net/unix` one control wrote,
/// with the one socket bound under the clone in it.
fn a_socket_table() -> String {
    return String::from(
        "Num       RefCount Protocol Flags    Type St Inode Path\n\
         0000000000000000: 00000002 00000000 00010000 0001 01 4029193 /srv/slot/held.sock\n",
    );
}

/// What:
///  One record root a control made,
///  with the socket table and one process of this account in the command's namespace.
/// Why:
///  The pass asks the same questions of every process folder,
///  so one process folder with every answer in place is what a control of one shape needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = theRootOfTheControl('a-shape', account); const process = root.join('4242');
/// ```
fn a_root_of_the_control(name: &str) -> PathBuf {
    let root: PathBuf = a_fixture(name);
    std::fs::create_dir_all(root.join("net").as_path()).expect("the socket table's folder");
    std::fs::write(root.join("net").join("unix").as_path(), a_socket_table())
        .expect("the control's socket table");
    return root;
}

/// What:
///  One process folder of this account in the command's own namespace,
///  with the two links and the mappings every live process answers.
/// Why:
///  A shape's control has to leave the other reads saying that nothing is under the clone,
///  or the first read would answer and the shape being tested would never be reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = aProcessOfTheControl(root, '4242', ourAccount, 'mnt:[4026532001]');
/// ```
fn a_process_of_the_control(
    root: &Path,
    pid: i32,
    account: u32,
    namespace: &str,
) -> PathBuf {
    let process: PathBuf = root.join(pid.to_string());
    let thread: PathBuf = process.join(THREADS_FOLDER).join(pid.to_string());
    std::fs::create_dir_all(thread.join("ns").as_path()).expect("the thread's own folder");
    std::fs::create_dir_all(process.join("fd").as_path()).expect("the process's descriptors");
    std::fs::write(process.join("status").as_path(), a_status_of(account))
        .expect("the control's status file");
    std::fs::write(
        process.join("stat").as_path(),
        a_record_of(pid, "sleep", THE_HOLDERS_SESSION, THE_HOLDERS_STARTED),
    )
    .expect("the control's record");
    a_link(
        Path::new(namespace),
        thread.join("ns").join("mnt").as_path(),
    );
    a_link(Path::new("/"), process.join("cwd").as_path());
    a_link(Path::new("/"), process.join("root").as_path());
    a_link(Path::new("/usr/bin/sleep"), process.join("exe").as_path());
    std::fs::write(
        process.join("maps").as_path(),
        "00400000-00401000 r-xp 00000000 00:20 1234 /usr/bin/sleep\n",
    )
    .expect("the process's mappings");
    return process;
}

/// What:
///  The request one control makes,
///  over its own tree and the clone's one mount point.
/// Why:
///  The request lends both,
///  so the control holds the mount points for as long as the answer is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const request = { recordsRoot: root, namespace: 'mnt:[4026532001]', mountPoints: ['/srv/slot'] };
/// ```
fn the_request<'a>(
    root: &'a Path,
    mount_points: &'a [PathBuf],
) -> TheCommandsOwnNamespace<'a> {
    return TheCommandsOwnNamespace {
        records_root: root,
        namespace: THE_COMMANDS_NAMESPACE,
        mount_points,
    };
}

/// The clone's mount points in one control,
/// as this command's namespace spells them.
fn the_mount_points() -> Vec<PathBuf> {
    return vec![PathBuf::from(THE_CLONES_MOUNT_POINT)];
}

/// What:
///  A working directory under the clone is a row naming the process,
///  its command,
///  its session,
///  the mount point and the read.
/// Why:
///  A later round weighs the row and prints a line for the ending,
///  so every field it names is held here through the pass the removal calls.
#[test]
fn a_working_directory_under_the_clone_is_a_row() {
    let root: PathBuf = a_root_of_the_control("passes-a-working-directory");
    let process: PathBuf = a_process_of_the_control(
        root.as_path(),
        THE_HOLDERS_NUMBER,
        this_accounts_user(),
        THE_COMMANDS_NAMESPACE,
    );
    std::fs::remove_file(process.join("cwd").as_path()).expect("the control's own link goes");
    a_link(Path::new("/srv/slot/sub"), process.join("cwd").as_path());
    let points: Vec<PathBuf> = the_mount_points();
    let seen = the_path_holders_the_commands_namespace_has(&the_request(
        root.as_path(),
        points.as_slice(),
    ));
    assert_eq!(seen.blind, Vec::<String>::new(), "every read was made");
    assert_eq!(seen.holders.len(), 1, "one holder, one row");
    let row = &seen.holders[0];
    assert_eq!(row.proved.pid, THE_HOLDERS_NUMBER);
    assert_eq!(row.proved.started, THE_HOLDERS_STARTED);
    assert_eq!(row.command, "sleep");
    assert_eq!(row.session, THE_HOLDERS_SESSION);
    assert_eq!(row.mount_point, PathBuf::from(THE_CLONES_MOUNT_POINT));
    assert_eq!(row.how, AReadThatShowsAPathHolder::WorkingDirectory);
}

/// What:
///  A descriptor of a socket is a row of its own kind,
///  whose address the socket table answers rather than the descriptor.
/// Why:
///  A descriptor of a socket names an inode and no path,
///  so a pass that read it as a path would find no holder at all,
///  and the socket is the shape this round's guest arm measured a refusal for.
#[test]
fn a_bound_socket_under_the_clone_is_a_row() {
    let root: PathBuf = a_root_of_the_control("passes-a-socket");
    let process: PathBuf = a_process_of_the_control(
        root.as_path(),
        THE_HOLDERS_NUMBER,
        this_accounts_user(),
        THE_COMMANDS_NAMESPACE,
    );
    a_link(
        Path::new("/etc/hostname"),
        process.join("fd").join("3").as_path(),
    );
    a_link(
        Path::new("socket:[4029193]"),
        process.join("fd").join("4").as_path(),
    );
    let points: Vec<PathBuf> = the_mount_points();
    let seen = the_path_holders_the_commands_namespace_has(&the_request(
        root.as_path(),
        points.as_slice(),
    ));
    assert_eq!(
        seen.holders.first().map(|row| return row.how),
        Some(AReadThatShowsAPathHolder::Socket),
        "the socket's address is under the clone and its inode names it"
    );
}

/// What:
///  An open file under the clone is a row,
///  and a descriptor of a file outside it is no row.
/// Why:
///  An open file is the design's own proof of holding,
///  and a descriptor elsewhere must not make a holder.
#[test]
fn an_open_file_under_the_clone_is_a_row() {
    let root: PathBuf = a_root_of_the_control("passes-an-open-file");
    let process: PathBuf = a_process_of_the_control(
        root.as_path(),
        THE_HOLDERS_NUMBER,
        this_accounts_user(),
        THE_COMMANDS_NAMESPACE,
    );
    a_link(
        Path::new("/etc/hostname"),
        process.join("fd").join("3").as_path(),
    );
    let points: Vec<PathBuf> = the_mount_points();
    let outside = the_path_holders_the_commands_namespace_has(&the_request(
        root.as_path(),
        points.as_slice(),
    ));
    assert_eq!(
        outside.holders,
        Vec::new(),
        "a descriptor of a file outside the clone is no row"
    );
    a_link(
        Path::new("/srv/slot/file"),
        process.join("fd").join("4").as_path(),
    );
    let inside = the_path_holders_the_commands_namespace_has(&the_request(
        root.as_path(),
        points.as_slice(),
    ));
    assert_eq!(
        inside.holders.first().map(|row| return row.how),
        Some(AReadThatShowsAPathHolder::OpenFile),
        "an open file under the clone is a row"
    );
}

/// What:
///  Another account's process is no row and no blind spot.
/// Why:
///  A removal ends no process of another account,
///  and the read that answered its account answered it whole.
#[test]
fn another_accounts_process_is_no_row() {
    let root: PathBuf = a_root_of_the_control("passes-another-account");
    let process: PathBuf = a_process_of_the_control(
        root.as_path(),
        THE_HOLDERS_NUMBER,
        this_accounts_user() + 1,
        THE_COMMANDS_NAMESPACE,
    );
    std::fs::remove_file(process.join("cwd").as_path()).expect("the control's own link goes");
    a_link(Path::new("/srv/slot/sub"), process.join("cwd").as_path());
    let points: Vec<PathBuf> = the_mount_points();
    let seen = the_path_holders_the_commands_namespace_has(&the_request(
        root.as_path(),
        points.as_slice(),
    ));
    assert_eq!(
        seen.holders,
        Vec::new(),
        "another account's holding is no row"
    );
    assert_eq!(seen.blind, Vec::<String>::new(), "and it is no blind spot");
}

/// What:
///  A process of this account in another mount namespace is no row.
/// Why:
///  The folder at the clone's path in that namespace is another copy of it,
///  and this clone's own unmount is not refused by a process standing in that copy.
#[test]
fn a_process_in_another_namespace_is_no_row() {
    let root: PathBuf = a_root_of_the_control("passes-another-namespace");
    let process: PathBuf = a_process_of_the_control(
        root.as_path(),
        THE_HOLDERS_NUMBER,
        this_accounts_user(),
        ANOTHER_NAMESPACE,
    );
    std::fs::remove_file(process.join("cwd").as_path()).expect("the control's own link goes");
    a_link(Path::new("/srv/slot/sub"), process.join("cwd").as_path());
    let points: Vec<PathBuf> = the_mount_points();
    let seen = the_path_holders_the_commands_namespace_has(&the_request(
        root.as_path(),
        points.as_slice(),
    ));
    assert_eq!(
        seen.holders,
        Vec::new(),
        "another namespace's holder is no row"
    );
    assert_eq!(seen.blind, Vec::<String>::new(), "and it is no blind spot");
}

/// What:
///  A holder that is our own root half started by the pool's event is no row during a forced removal.
/// Why:
///  The root half opens files under the clone while it runs its pass,
///  and it is our own helper,
///  not a person's holder.
#[test]
fn a_holder_that_is_our_own_root_half_is_no_row() {
    let root: PathBuf = a_root_of_the_control("passes-our-root-half");
    let process: PathBuf = a_process_of_the_control(
        root.as_path(),
        THE_HOLDERS_NUMBER,
        this_accounts_user(),
        THE_COMMANDS_NAMESPACE,
    );
    let ours: PathBuf = std::fs::read_link("/proc/self/exe").expect("this control's executable");
    let installed: PathBuf = root.join("installed").join(ZEDLET_START_NAME);
    std::fs::create_dir_all(installed.parent().expect("the installed folder"))
        .expect("the installed folder is made");
    a_link(ours.as_path(), installed.as_path());
    std::fs::write(
        process.join("cmdline").as_path(),
        format!("{}\0", installed.display()).as_bytes(),
    )
    .expect("the root half's command line");
    std::fs::remove_file(process.join("exe").as_path()).expect("the control's own link goes");
    a_link(ours.as_path(), process.join("exe").as_path());
    a_link(
        Path::new("/srv/slot/file"),
        process.join("fd").join("4").as_path(),
    );
    let points: Vec<PathBuf> = the_mount_points();
    let seen = the_path_holders_the_commands_namespace_has(&the_request(
        root.as_path(),
        points.as_slice(),
    ));
    assert_eq!(
        seen.holders,
        Vec::new(),
        "our own root half holding the clone is no holder a forced removal refuses"
    );
}

/// What:
///  A stranger with the root half's name is still a row.
/// Why:
///  Only the proof that the executable is ours leaves a process out;
///  a matching name alone never does.
#[test]
fn a_stranger_with_the_root_halfs_name_is_still_a_row() {
    let root: PathBuf = a_root_of_the_control("passes-a-stranger");
    let process: PathBuf = a_process_of_the_control(
        root.as_path(),
        THE_HOLDERS_NUMBER,
        this_accounts_user(),
        THE_COMMANDS_NAMESPACE,
    );
    std::fs::write(
        process.join("cmdline").as_path(),
        format!("/usr/libexec/monochromatic-git-policy-cli/{ZEDLET_START_NAME}\0").as_bytes(),
    )
    .expect("the stranger's command line");
    a_link(
        Path::new("/srv/slot/file"),
        process.join("fd").join("4").as_path(),
    );
    let points: Vec<PathBuf> = the_mount_points();
    let seen = the_path_holders_the_commands_namespace_has(&the_request(
        root.as_path(),
        points.as_slice(),
    ));
    assert_eq!(
        seen.holders.len(),
        1,
        "a stranger with the root half's name is still named"
    );
}

/// What:
///  A process of this account in the command's own namespace that holds nothing is no row and no blind spot.
/// Why:
///  A removal leaves it alone,
///  and it must not refuse on a process it read whole.
#[test]
fn a_process_that_holds_nothing_is_no_row() {
    let root: PathBuf = a_root_of_the_control("passes-nothing");
    a_process_of_the_control(
        root.as_path(),
        THE_HOLDERS_NUMBER,
        this_accounts_user(),
        THE_COMMANDS_NAMESPACE,
    );
    let points: Vec<PathBuf> = the_mount_points();
    let seen = the_path_holders_the_commands_namespace_has(&the_request(
        root.as_path(),
        points.as_slice(),
    ));
    assert_eq!(seen.holders, Vec::new(), "nothing holds the clone");
    assert_eq!(seen.blind, Vec::<String>::new(), "and every read was made");
}

/// What:
///  A process whose account cannot be read is a blind spot and no row,
///  and a process with no thread folder is a blind spot too.
/// Why:
///  A process this account may not look into may hold the clone,
///  and a read that answered "nothing here" would end a clone under it.
#[test]
fn a_read_this_account_may_not_make_is_a_blind_spot() {
    let root: PathBuf = a_root_of_the_control("passes-a-blind-spot");
    let no_status: PathBuf = a_process_of_the_control(
        root.as_path(),
        4242,
        this_accounts_user(),
        THE_COMMANDS_NAMESPACE,
    );
    std::fs::remove_file(no_status.join("status").as_path()).expect("the control's own file goes");
    let no_threads: PathBuf = a_process_of_the_control(
        root.as_path(),
        4243,
        this_accounts_user(),
        THE_COMMANDS_NAMESPACE,
    );
    std::fs::remove_dir_all(no_threads.join(THREADS_FOLDER).as_path()).expect("the folder goes");
    let points: Vec<PathBuf> = the_mount_points();
    let seen = the_path_holders_the_commands_namespace_has(&the_request(
        root.as_path(),
        points.as_slice(),
    ));
    assert_eq!(seen.holders, Vec::new(), "neither process is a row");
    assert_eq!(
        seen.blind.len(),
        2,
        "one sentence for each read: {:?}",
        seen.blind
    );
}

/// What:
///  The release's read of a holder namespace answers that a process holding the clone through its program,
///  a mapping its folder names,
///  a thread's own working directory or a bound socket holds nothing,
///  where this read names it.
/// Why:
///  This is the round's own red:
///  before this round no release read named a holder of the command's own namespace through those four shapes,
///  and the sentence a person reads at the unmount names a shell standing in the slot
///  as one this release cannot name.
#[test]
fn no_release_read_of_a_holder_namespace_names_these_four_shapes() {
    let root: PathBuf = a_root_of_the_control("passes-the-four-shapes");
    let process: PathBuf = a_process_of_the_control(
        root.as_path(),
        THE_HOLDERS_NUMBER,
        this_accounts_user(),
        THE_COMMANDS_NAMESPACE,
    );
    let table = TheLiveProcessTable {
        records_root: root.as_path(),
    };
    let points: Vec<PathBuf> = the_mount_points();
    // What: the program the process runs, which only this round's read of `exe` names.
    // Why:  the release reads the links `cwd` and `root`, the descriptor folder and the `maps` text,
    //       and nothing of the program a process runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(table.whyThisTaskHolds(process, ['/srv/slot'])).toEqual({ kind: 'does-not-hold' });
    // ```
    std::fs::remove_file(process.join("exe").as_path()).expect("the control's own link goes");
    a_link(Path::new("/srv/slot/tool"), process.join("exe").as_path());
    assert_eq!(
        table.why_this_task_holds(process.as_path(), points.as_slice()),
        TaskHolds::DoesNotHold,
        "the release's read names no holder through the program a process runs"
    );
    assert_eq!(
        the_path_holders_the_commands_namespace_has(&the_request(
            root.as_path(),
            points.as_slice()
        ))
        .holders
        .first()
        .map(|row| return row.how),
        Some(AReadThatShowsAPathHolder::RunningProgram),
        "and this round's read does"
    );
    // What: a mapping the folder of links names and the `maps` text does not.
    // Why:  the release reads the text alone, so a mapping its own read of the folder names is a holder
    //       it never sees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(`${process}/map_files`); symlinkSync('/srv/slot/a.so', `${process}/map_files/7f00-7f10`);
    // ```
    std::fs::remove_file(process.join("exe").as_path()).expect("the control's own link goes");
    a_link(Path::new("/usr/bin/sleep"), process.join("exe").as_path());
    std::fs::create_dir_all(process.join("map_files").as_path()).expect("the folder of links");
    a_link(
        Path::new("/srv/slot/a-library.so"),
        process.join("map_files").join("7f00-7f10").as_path(),
    );
    assert_eq!(
        table.why_this_task_holds(process.as_path(), points.as_slice()),
        TaskHolds::DoesNotHold,
        "the release's read of the mappings text names no holder through the folder of links"
    );
    assert_eq!(
        the_path_holders_the_commands_namespace_has(&the_request(
            root.as_path(),
            points.as_slice()
        ))
        .holders
        .first()
        .map(|row| return row.how),
        Some(AReadThatShowsAPathHolder::Mapping),
        "and this round's read does"
    );
    // What: a thread's own working directory, which no release read of a holder namespace names.
    // Why:  a thread changes its working directory without its process's, and the release reads the process's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(`${process}/map_files`, { recursive: true }); symlinkSync('/srv/slot/sub', `${process}/task/4243/cwd`);
    // ```
    std::fs::remove_dir_all(process.join("map_files").as_path()).expect("the folder of links goes");
    let thread: PathBuf = process.join(THREADS_FOLDER).join("4243");
    std::fs::create_dir_all(thread.as_path()).expect("another thread's folder");
    a_link(Path::new("/srv/slot/sub"), thread.join("cwd").as_path());
    assert_eq!(
        table.why_this_task_holds(process.as_path(), points.as_slice()),
        TaskHolds::DoesNotHold,
        "the release's read names no holder through a thread's own working directory"
    );
    assert_eq!(
        the_path_holders_the_commands_namespace_has(&the_request(
            root.as_path(),
            points.as_slice()
        ))
        .holders
        .first()
        .map(|row| return row.how),
        Some(AReadThatShowsAPathHolder::WorkingDirectory),
        "and this round's read does"
    );
    // What: a socket bound under the clone, whose descriptor names only its inode.
    // Why:  the release reads a descriptor's link as a path, and a socket's link is no path at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rmSync(`${process}/task/4243`, { recursive: true }); symlinkSync('socket:[4029193]', `${process}/fd/4`);
    // ```
    std::fs::remove_dir_all(thread.as_path()).expect("another thread's folder goes");
    a_link(
        Path::new("socket:[4029193]"),
        process.join("fd").join("4").as_path(),
    );
    assert_eq!(
        table.why_this_task_holds(process.as_path(), points.as_slice()),
        TaskHolds::DoesNotHold,
        "the release's read names no holder through a bound socket"
    );
    assert_eq!(
        the_path_holders_the_commands_namespace_has(&the_request(
            root.as_path(),
            points.as_slice()
        ))
        .holders
        .first()
        .map(|row| return row.how),
        Some(AReadThatShowsAPathHolder::Socket),
        "and this round's read does"
    );
}
