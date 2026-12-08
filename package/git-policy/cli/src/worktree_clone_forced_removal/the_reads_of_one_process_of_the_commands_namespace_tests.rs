//! What:
//!  The controls of the reads one process of the command's own namespace answers:
//!  the table a socket's address is read from,
//!  the account a status file names,
//!  the number a record folder names,
//!  the thread links that place a process in a mount namespace,
//!  and the three answers a link can give.
//! Why:
//!  Every one of these reads decides whether a process is a holder this command may
//!  end,
//!  and each answer it can give is a different thing to a person:
//!  a path,
//!  a process that ended,
//!  or a read this account may not make.
//!  Every control here writes its own fixture tree and reads nothing of this
//!  machine's processes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theSocketsTheTableLists(root)).toEqual([{ inode: 4029193, at: '/srv/slot/held.sock' }]);
//! ```

use super::{
    ASocketTheTableLists,
    OneLink,
    OneListing,
    STATUS_FILE,
    THREADS_FOLDER,
    any_thread_stands_in,
    one_link_of_a_task,
    the_account_of,
    the_number_of_this_record,
    the_paths_the_descriptors_name,
    the_sockets_the_table_lists,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// The mount namespace every fixture's one task stands in
/// unless the control makes it stand elsewhere.
const THE_COMMANDS_NAMESPACE: &str = "mnt:[4026532001]";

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
///  One process folder of a control's own,
///  with the thread folder the namespace read wants.
/// Why:
///  A process is one of a namespace's tasks only through a thread's link,
///  so every fixture that the pass reads has one thread to place it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = aProcessOfTheControl('a-read', 4242, 'mnt:[4026532001]');
/// ```
fn a_process_of_the_control(
    name: &str,
    pid: &str,
    namespace: &str,
) -> PathBuf {
    let root: PathBuf = a_fixture(name);
    let process: PathBuf = root.join(pid);
    let thread: PathBuf = process.join(THREADS_FOLDER).join(pid);
    std::fs::create_dir_all(thread.join("ns").as_path()).expect("the thread's own folder");
    a_link(
        Path::new(namespace),
        thread.join("ns").join("mnt").as_path(),
    );
    return process;
}

/// The table one socket line is read from,
/// as this kernel prints it (`/proc/net/unix`).
fn a_socket_table(rows: &[&str]) -> String {
    let mut text: String =
        String::from("Num       RefCount Protocol Flags    Type St Inode Path\n");
    for row in rows {
        text.push_str(row);
        text.push('\n');
    }
    return text;
}

/// What:
///  A table row for a socket bound at a path,
///  in the kernel's own columns.
/// Why:
///  The row is the kernel's format and not a made-up line:
///  `Num RefCount Protocol Flags Type St Inode Path`,
///  one space between columns and the inode of the socket before its address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const row = `0000000000000000: 00000002 00000000 00010000 0001 01 ${inode} ${at}`;
/// ```
fn a_bound_socket_row(
    inode: u64,
    at: &Path,
) -> String {
    return format!(
        "0000000000000000: 00000002 00000000 00010000 0001 01 {inode} {}",
        at.display()
    );
}

/// What:
///  A table row for a socket with no address,
///  which the kernel prints without a path column.
/// Why:
///  An unnamed socket's inode is in the table and its address is nowhere,
///  and a reader that took the row for an address would name a path it invented.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const row = `0000000000000000: 00000002 00000000 00000000 0001 03 ${inode}`;
/// ```
fn an_unnamed_socket_row(inode: u64) -> String {
    return format!("0000000000000000: 00000002 00000000 00000000 0001 03 {inode}");
}

/// What:
///  A status file whose account is the one given,
///  in the kernel's own rows,
///  with three other numbers in the row beside it.
/// Why:
///  The account is the first number of the `Uid:` row and the other three are the effective,
///  saved and filesystem users,
///  which differ from the real one for a program started through a setuid binary
///  (`sudo` leaves a real user of the caller and an effective user of the first process).
///  A fixture that wrote the same number four times would pass a reader that took any of them,
///  so the filesystem user here is a number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = `Name:\tsleep\nUid:\t${account}\t0\t0\t${account + 1}\n`;
/// ```
fn a_status_file_written_by(account: u32) -> String {
    return format!(
        "Name:\tsleep\nUid:\t{account}\t0\t0\t{}\n",
        account.wrapping_add(1)
    );
}

/// The table of unix sockets one control wrote stands where the read looks for it.
fn the_table_of(
    process: &Path,
    rows: &[&str],
) -> PathBuf {
    // What: the record root the control made, which is the folder the process folder stands in.
    // Why:  the read looks for the socket table beside the process folders, as `/proc/net/unix` is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = dirname(process);
    // ```
    let root: PathBuf = process
        .parent()
        .expect("a process folder is inside a record root")
        .to_path_buf();
    let folder: PathBuf = root.join("net");
    std::fs::create_dir_all(folder.as_path()).expect("the table's own folder");
    let table: PathBuf = folder.join("unix");
    std::fs::write(table.as_path(), a_socket_table(rows)).expect("the control's table");
    return table;
}

/// What:
///  A socket the table names an address for is read with its inode and its address,
///  and a socket with no address is no socket of this read.
/// Why:
///  The inode is the one number that joins a descriptor to the table,
///  and a row without an address names a socket no path of the clone can hold.
#[test]
fn a_socket_row_is_read_with_its_inode_and_a_socket_with_no_address_is_no_socket() {
    let process: PathBuf =
        a_process_of_the_control("reads-a-socket-row", "4242", THE_COMMANDS_NAMESPACE);
    let held: PathBuf = PathBuf::from("/srv/slot/held.sock");
    let by_an_abstract_name: PathBuf = PathBuf::from("@/srv/slot/abstract");
    the_table_of(
        process.as_path(),
        &[
            a_bound_socket_row(4029193, held.as_path()).as_str(),
            a_bound_socket_row(4029194, by_an_abstract_name.as_path()).as_str(),
            an_unnamed_socket_row(4029195).as_str(),
        ],
    );
    let root: &Path = process.parent().expect("the record root the control made");
    let sockets: Vec<ASocketTheTableLists> =
        the_sockets_the_table_lists(root).expect("the table the control wrote is read");
    let named: Vec<(u64, String)> = sockets
        .iter()
        .map(|one| return (one.inode, one.at.display().to_string()))
        .collect();
    assert_eq!(
        named,
        vec![
            (4029193, String::from("/srv/slot/held.sock")),
            (4029194, String::from("@/srv/slot/abstract")),
        ],
        "the heading and the socket with no address are no sockets of this read"
    );
}

/// What:
///  A table this account may not read is one sentence and no socket.
/// Why:
///  A read that answered an empty table would say that nothing holds the clone through a socket,
///  which is not what a refused read proves.
#[test]
fn a_table_this_account_cannot_read_is_one_sentence_and_no_socket() {
    let root: PathBuf = a_fixture("reads-no-socket-table");
    std::fs::create_dir_all(root.join("net").join("unix").as_path())
        .expect("a folder where the table belongs");
    let refusal: String = the_sockets_the_table_lists(root.as_path())
        .expect_err("a folder is no table, so the read answers a sentence");
    assert!(
        refusal.contains("/net/unix"),
        "the sentence names the table it could not read: {refusal}"
    );
}

/// What:
///  The account of a process is the first number of its status file's `Uid:` row.
/// Why:
///  The other three numbers are the effective,
///  saved and filesystem users,
///  and a read that took one of them would name a process of another account for this one's.
#[test]
fn the_account_of_a_process_is_the_first_number_of_its_uid_row() {
    let process: PathBuf =
        a_process_of_the_control("reads-a-status", "4242", THE_COMMANDS_NAMESPACE);
    std::fs::write(
        process.join(STATUS_FILE).as_path(),
        a_status_file_written_by(1000).as_str(),
    )
    .expect("the control's status file");
    assert_eq!(
        the_account_of(process.as_path()),
        Some(1000),
        "the first number of the Uid row is the account"
    );
}

/// What:
///  A process folder whose name is no number is no record,
///  which is what the table's own `self` and its other entries are.
/// Why:
///  The read asks the kernel for `<root>/<pid>/stat`,
///  and `self` would read this process's own record under another name.
#[test]
fn a_folder_named_by_no_number_is_no_record() {
    let root: PathBuf = a_fixture("reads-no-record-name");
    for name in ["self", "4242x", "x4242"] {
        let process: PathBuf = root.join(name);
        std::fs::create_dir_all(process.as_path()).expect("a folder of the control's");
        assert_eq!(
            the_number_of_this_record(process.as_path()),
            None,
            "{name} names no process number"
        );
    }
    std::fs::create_dir_all(root.join("4242").as_path()).expect("a process folder");
    assert_eq!(
        the_number_of_this_record(root.join("4242").as_path()),
        Some(4242),
        "a folder named by a number is one"
    );
}

/// What:
///  One thread in the namespace asked about makes the process one of its tasks,
///  and a process whose every thread stands elsewhere is no task of it.
/// Why:
///  The kernel names a mount namespace by its threads,
///  so a process is one of the command's own only through a thread's link,
///  and a process in another copy of the folder at the same path holds no clone of ours.
#[test]
fn a_process_is_one_of_a_namespaces_tasks_through_any_of_its_threads() {
    let process: PathBuf =
        a_process_of_the_control("reads-a-namespace", "4242", THE_COMMANDS_NAMESPACE);
    let other: PathBuf = process.join(THREADS_FOLDER).join("4243");
    std::fs::create_dir_all(other.join("ns").as_path()).expect("another thread's folder");
    a_link(
        Path::new("mnt:[4026532999]"),
        other.join("ns").join("mnt").as_path(),
    );
    assert_eq!(
        any_thread_stands_in(process.as_path(), THE_COMMANDS_NAMESPACE),
        Ok(true),
        "one thread of it is in the namespace"
    );
    assert_eq!(
        any_thread_stands_in(process.as_path(), "mnt:[4026532999]"),
        Ok(true),
        "and another of its threads is in the other"
    );
    assert_eq!(
        any_thread_stands_in(process.as_path(), "mnt:[4026532888]"),
        Ok(false),
        "no thread of it is in a namespace neither links to"
    );
}

/// What:
///  A working directory the kernel no longer has is a process that ended,
///  and the kernel's suffix for a removed file is not part of the path it names.
/// Why:
///  A process that ended is churn and a path with the suffix would never compare equal to a
///  mount point,
///  and the two answers are different things to a removal.
#[test]
fn a_working_directory_that_is_gone_is_an_ending_and_a_removed_file_keeps_its_path() {
    let process: PathBuf = a_process_of_the_control("reads-a-link", "4242", THE_COMMANDS_NAMESPACE);
    let removed: PathBuf = process.join("cwd");
    a_link(Path::new("/srv/slot/gone (deleted)"), removed.as_path());
    match one_link_of_a_task(process.as_path(), "cwd") {
        OneLink::Names(path) => assert_eq!(
            path,
            PathBuf::from("/srv/slot/gone"),
            "the kernel's suffix is not part of the path"
        ),
        other => panic!("the link names a path, not {other:?}"),
    }
    std::fs::remove_file(removed.as_path()).expect("the link goes");
    assert!(
        matches!(one_link_of_a_task(process.as_path(), "cwd"), OneLink::Ended),
        "a working directory that is not there is a process that ended"
    );
}

/// What:
///  A program that is not there is no program rather than an ending,
///  because a kernel thread runs none and is alive.
/// Why:
///  A read that took the missing link for an ending would leave a kernel thread's own
///  descriptors and mappings unread while saying the thread had gone.
#[test]
fn a_kernel_thread_has_no_program_and_is_no_ending() {
    let process: PathBuf =
        a_process_of_the_control("reads-a-program", "4242", THE_COMMANDS_NAMESPACE);
    assert!(
        matches!(
            one_link_of_a_task(process.as_path(), "exe"),
            OneLink::NamesNothing
        ),
        "a program that is not there is no program"
    );
}

/// What:
///  A link the kernel refuses for a reason of its own is a read this account could not make,
///  and never a process that ended or one that holds nothing.
/// Why:
///  A program that hides itself from every reader answers `EACCES` where a fixture answers
///  `EINVAL`,
///  and both are blind spots a removal must not read as "nothing here".
#[test]
fn a_link_the_kernel_refuses_is_a_read_that_could_not_be_made() {
    let process: PathBuf =
        a_process_of_the_control("reads-a-refusal", "4242", THE_COMMANDS_NAMESPACE);
    // What: a folder at the link's own name, which `readlink` refuses with a reason no ending gives.
    // Why:  the control states a refusal without making a folder this account may not read, so the
    //       fixture is still removable however the control ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(`${process}/cwd`);
    // ```
    std::fs::create_dir_all(process.join("cwd").as_path()).expect("a folder at the link's name");
    match one_link_of_a_task(process.as_path(), "cwd") {
        OneLink::Refused(refusal) => assert!(
            !refusal.is_empty(),
            "the refusal keeps the kernel's own words"
        ),
        other => panic!("a refused read, not {other:?}"),
    }
}

/// What:
///  A folder of descriptors that is not there is a process that ended,
///  and a folder of them this account cannot read is a blind spot.
/// Why:
///  Both are one `read_dir` and the two answers are told apart by the two errnos a task's
///  ending gives.
#[test]
fn a_folder_of_descriptors_that_is_gone_is_an_ending() {
    let process: PathBuf =
        a_process_of_the_control("reads-no-descriptors", "4242", THE_COMMANDS_NAMESPACE);
    assert!(
        matches!(
            the_paths_the_descriptors_name(process.as_path()),
            OneListing::Ended
        ),
        "a process with no descriptor folder is one that ended"
    );
}
