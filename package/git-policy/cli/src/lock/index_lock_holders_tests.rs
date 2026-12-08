//! Controls for open-holder scans:
//!  the `/proc/<pid>/fd` scan against a fixture proc root,
//!  a real
//! child process holding the lock open,
//!  the `lsof -F` and Restart Manager parsers,
//!  and the
//! number reader that `BigInt` text follows.

use super::*;
use crate::lock::holder_scan_evidence::Holder;
use crate::lock::holder_scan_evidence::HolderEvidence;
/// The holder scan this program hands in,
/// which carries the program's own variable name.
use crate::lock::index_lock_evidence::the_holder_scan;
use crate::lock::index_lock_holder_parsers::LsofProcess;
use crate::lock::index_lock_holder_parsers::matching_holders;
use crate::lock::index_lock_holder_parsers::parse_lsof_fields;
use crate::lock::index_lock_holder_parsers::parse_lsof_number;
use crate::lock::index_lock_holder_parsers::parse_restart_manager_output;
#[cfg(unix)]
use crate::lock::proc_fd_holder_scan::ScanLimit;
#[cfg(unix)]
use crate::lock::proc_fd_holder_scan::scan_proc_fd_holders;
#[cfg(unix)]
use crate::lock::proc_fd_holder_scan::scan_proc_fd_holders_stopping_with;
#[cfg(unix)]
use crate::lock::proc_fd_holder_scan::scan_proc_fd_holders_with;
/// The two name tests the `/proc` scan keeps to itself.
use crate::lock::proc_fd_holder_scan::{
    is_digit,
    is_pid_name,
};
/// What:
///  The crate's own wait for a child,
///  given the grace it gives a child it has just killed.
/// Why:
///  The holder below is killed by this control and then reaped,
///  so the grace the crate's wait allows a killed child is the span that reap owes,
///  and a holder the kernel never lets go cannot hold the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { waitWithin } from '../process/child-waited-for-within-a-ceiling';
/// // import { STOP_GRACE } from '../push/child-watch-clock-marks-and-stopping';
/// ```
use crate::process::child_waited_for_within_a_ceiling::wait_within;
use crate::push::child_watch_clock_marks_and_stopping::STOP_GRACE;
use crate::testing::test_support::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Device and inode of a file,
///  as the scan matches them.
fn identity_of(path: &Path) -> (u64, u64) {
    let metadata: std::fs::Metadata = std::fs::metadata(path).expect("lock metadata");
    return (metadata.dev(), metadata.ino());
}

/// Number text as `BigInt` reads it,
///  decimal,
///  prefixed and malformed.
#[test]
fn lsof_numbers_follow_bigint_spelling() {
    assert_eq!(parse_lsof_number("42"), Some(42));
    assert_eq!(parse_lsof_number(" 42 \n"), Some(42));
    assert_eq!(parse_lsof_number("0x1000011"), Some(0x1000011));
    assert_eq!(parse_lsof_number("0X1f"), Some(0x1f));
    assert_eq!(parse_lsof_number("0o17"), Some(0o17));
    assert_eq!(parse_lsof_number("0b101"), Some(5));
    assert_eq!(parse_lsof_number(""), Some(0));
    assert_eq!(parse_lsof_number("0x"), None);
    assert_eq!(parse_lsof_number("+5"), None);
    assert_eq!(parse_lsof_number("-5"), None);
    assert_eq!(parse_lsof_number("4x"), None);
    assert_eq!(parse_lsof_number("1_000"), None);
}

/// Process records start at each `p` line;
///  their command and file descriptors follow.
#[test]
fn lsof_output_groups_files_under_their_process() {
    let output: &str = "p42\ncgit commit\nf3\nD0x1000011\ni77\nn/fixture/x\nf4\nD0x2\ni9\n\
                        p43\ncsh\nf5\nD0x1000011\ni77\n";
    let processes: Vec<LsofProcess> = parse_lsof_fields(output);
    assert_eq!(processes.len(), 2);
    assert_eq!(processes[0].pid, Some(42));
    assert_eq!(processes[0].command.as_deref(), Some("git commit"));
    assert_eq!(
        processes[0].files,
        vec![(Some(0x1000011), Some(77)), (Some(2), Some(9))]
    );
    assert_eq!(processes[1].pid, Some(43));
    assert_eq!(processes[1].files, vec![(Some(0x1000011), Some(77))]);
}

/// A process whose PID is not a number keeps no PID,
///  and a missing field stays absent.
#[test]
fn lsof_records_keep_unreadable_fields_absent() {
    let processes: Vec<LsofProcess> = parse_lsof_fields("pabc\ncx\nf1\ni\n");
    assert_eq!(processes.len(), 1);
    assert_eq!(processes[0].pid, None);
    assert_eq!(processes[0].command.as_deref(), Some("x"));
    assert_eq!(processes[0].files, vec![(None, Some(0))]);
}

/// Output without any `p` line names no process,
///  and text before the first `p` is ignored.
#[test]
fn lsof_output_without_a_process_names_nobody() {
    assert!(parse_lsof_fields("").is_empty());
    assert!(parse_lsof_fields("cgit\nf3\n").is_empty());
    assert_eq!(parse_lsof_fields("junk\np7\n").len(), 1);
}

/// Only the processes with a file of the same device and inode match;
///  a missing PID never matches.
#[test]
fn matching_holders_compare_device_and_inode() {
    let processes: Vec<LsofProcess> = vec![
        LsofProcess {
            pid: Some(10),
            command: Some(String::from("git")),
            files: vec![(Some(5), Some(77))],
        },
        LsofProcess {
            pid: Some(11),
            command: None,
            files: vec![(Some(6), Some(77))],
        },
        LsofProcess {
            pid: None,
            command: None,
            files: vec![(Some(5), Some(77))],
        },
    ];
    let holders: Vec<Holder> = matching_holders(processes.as_slice(), 5, 77);
    assert_eq!(
        holders,
        vec![Holder {
            pid: 10,
            command: Some(String::from("git")),
        }]
    );
}

/// Restart Manager lines carry the PID,
///  a tab and the application name;
///  the name may be absent.
#[test]
fn restart_manager_lines_are_parsed() {
    let holders: Vec<Holder> =
        parse_restart_manager_output("4242\tgit.exe\r\n\n  7  \nbad\tname\n");
    assert_eq!(
        holders,
        vec![
            Holder {
                pid: 4242,
                command: Some(String::from("git.exe")),
            },
            Holder {
                pid: 7,
                command: None,
            },
        ]
    );
}

/// The stdout of the Restart Manager script for one process,
/// as its producer prints it.
///
/// The script writes `ProcessId`,
/// a tab and `AppName` for each process it lists,
/// one per line
/// (`src/lock/index_lock_restart_manager.ps1`,
/// `Query`),
/// and `AppName` is the marshalled `PROCESS_INFO.szAppName` field.
const RESTART_MANAGER_LINE_OF_ONE_PROCESS: &str = "4242\tgit.exe\r\n";

/// The fields one `lsof -F pcDi` process record prints,
/// as its producer writes them.
const LSOF_RECORD_OF_ONE_PROCESS: &str = "p42\ncgit\nf3\nD0x1000011\ni77\n";

/// Where the two whitespace sets disagree,
///  and that no input of these parsers carries either character.
///
/// What:
///  The sets are JavaScript's `String.prototype.trim` set and Rust's own,
///  and they differ in exactly two characters:
///  `U+FEFF` is trimmed by the JavaScript set and kept by Rust's,
///  and `U+0085` is kept by the JavaScript set and trimmed by Rust's.
/// Why:
///  This control passes each parser the same input before and after the round that moved these readers onto the
///  standard library,
///  so a reader whose input can carry one of the two characters would show a changed answer here and nowhere else.
///  The records above are what the producers actually print.
///  `lsof -F pcDi` writes the PID and the device and inode numbers as decimal or `0x`-prefixed digits
///  (`lsof(8)`,
///  "OUTPUT FOR OTHER PROGRAMS"),
///  so a field of it holds no whitespace at all.
///  The Restart Manager script writes the `ProcessId` integer,
///  a tab and the application name,
///  so the number before the tab holds no whitespace either.
///  The one input that could carry a disagreeing character is an application name that ends with one,
///  a name a person's own file system can hold.
///  The one caller of that parser is `scan_restart_manager_holders`,
///  which carries `#[cfg(windows)]`,
///  and the crate does not build for Windows (README,
///  Requirements),
///  so no build of this crate reads such a name from a scan at all.
///  What the answer is here is therefore the answer a run met:
///  the trimming each parser does is of digits,
///  of a tab and of a `\r\n` end of line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseRestartManagerOutput('4242\tgit.exe\r\n')).toEqual([{ pid: 4242, command: 'git.exe' }]);
/// expect(parseLsofFields('p42\ncgit\nf3\nD0x1000011\ni77\n')[0].pid).toBe(42);
/// ```
#[test]
fn a_scans_already_formatted_fields_read_the_same_through_the_standard_librarys_trim() {
    assert_eq!(
        parse_restart_manager_output(RESTART_MANAGER_LINE_OF_ONE_PROCESS),
        vec![Holder {
            pid: 4242,
            command: Some(String::from("git.exe")),
        }]
    );
    let record: Vec<LsofProcess> = parse_lsof_fields(LSOF_RECORD_OF_ONE_PROCESS);
    assert_eq!(record.len(), 1);
    assert_eq!(record[0].pid, Some(42));
    assert_eq!(record[0].command, Some(String::from("git")));
    assert_eq!(record[0].files, vec![(Some(0x1000011), Some(77))]);
    // A field of a scan is written without padding, so the standard library's trim and the JavaScript set agree on
    // every one of them: neither set finds a character to cut.
    assert_eq!(parse_lsof_number("42"), Some(42));
    assert_eq!(parse_lsof_number(" 42 \n"), Some(42));
    assert_eq!(parse_lsof_number(""), Some(0));
}

/// The mount number the fake descriptor records name,
/// which is not the identity of any file:
/// the answer about a fake descriptor comes from the file its link names.
const FAKE_MOUNT: u64 = 40;

/// Write the record of descriptor `number` of the process at `process`,
/// as the kernel writes it,
/// and the descriptor's own link to the file it holds.
/// `recorded_inode` is the inode number the record names,
/// A reader that refuses,
/// as the production read does for a file on a mount whose attributes are not in memory
/// (or for a process it may not look into):
/// the scan could not identify the descriptor,
/// so it found no holder and did not finish either.
fn read_refused(
    _process: &Path,
    _fd: &std::ffi::OsStr,
) -> std::io::Result<crate::process::the_file_a_descriptor_holds_open::OpenedFile> {
    return Err(std::io::Error::from_raw_os_error(libc::EPERM));
}

/// A descriptor whose record names the lock and which the scan could not identify is not "no holder":
/// it is a scan that proved nothing about it,
/// and it is kept apart from the reasons a whole process could not be read.
#[test]
fn an_unidentified_descriptor_is_no_holder_and_a_scan_that_did_not_finish() {
    let root: PathBuf = fixture("holders-copy-refused");
    let lock: PathBuf = root.join("index.lock");
    std::fs::write(&lock, b"").expect("lock file");
    let proc_root: PathBuf = root.join("proc");
    let (device, inode): (u64, u64) = identity_of(lock.as_path());
    describe_descriptor(
        proc_root.join("300").as_path(),
        3,
        FAKE_MOUNT,
        inode,
        lock.as_path(),
    );
    std::fs::write(proc_root.join("300/comm"), b"git\n").expect("holder comm");
    let evidence: HolderEvidence =
        scan_proc_fd_holders_with(proc_root.as_path(), device, inode, 7, read_refused);
    assert!(evidence.holders.is_empty(), "{evidence:?}");
    assert_eq!(evidence.unresolvable.len(), 1, "{evidence:?}");
    assert!(
        evidence.unresolvable[0].starts_with("PID 300 fd 3: "),
        "{evidence:?}"
    );
    assert!(
        evidence.partial.is_empty(),
        "a descriptor the scan could not identify is not a process that could not be read: {evidence:?}"
    );
    remove(root.as_path());
}

/// The reader a control uses for its own `/proc`:
/// the file the descriptor's link names,
/// which is what a directory of links can say and what a judgement never reads.
fn read_the_link(
    process: &Path,
    fd: &std::ffi::OsStr,
) -> std::io::Result<crate::process::the_file_a_descriptor_holds_open::OpenedFile> {
    use std::os::unix::fs::MetadataExt as _;
    let opened: std::fs::Metadata = std::fs::metadata(process.join("fd").join(fd))?;
    return Ok(
        crate::process::the_file_a_descriptor_holds_open::OpenedFile {
            device: opened.dev(),
            inode: opened.ino(),
        },
    );
}

/// which a control makes disagree with the file the link names to stand for a collision.
fn describe_descriptor(
    process: &Path,
    number: u32,
    mount: u64,
    recorded_inode: u64,
    held: &Path,
) {
    let records: PathBuf = process.join("fdinfo");
    std::fs::create_dir_all(records.as_path()).expect("descriptor records");
    std::fs::write(
        records.join(number.to_string()),
        format!("pos:\t0\nflags:\t0100000\nmnt_id:\t{mount}\nino:\t{recorded_inode}\n"),
    )
    .expect("one record");
    let descriptors: PathBuf = process.join("fd");
    std::fs::create_dir_all(descriptors.as_path()).expect("descriptor directory");
    std::os::unix::fs::symlink(held, descriptors.join(number.to_string()))
        .expect("the descriptor's link to its open file");
}

/// skips the scanning process itself,
///  and reports only unreadable descriptor directories.
#[test]
fn the_proc_scan_matches_descriptors_by_identity() {
    let root: PathBuf = fixture("holders-proc-scan");
    let lock: PathBuf = root.join("index.lock");
    std::fs::write(&lock, b"").expect("lock file");
    let other: PathBuf = root.join("other");
    std::fs::write(&other, b"").expect("other file");
    let proc_root: PathBuf = root.join("proc");
    let (device, inode): (u64, u64) = identity_of(lock.as_path());
    let (_, other_inode): (u64, u64) = identity_of(other.as_path());
    describe_descriptor(
        proc_root.join("100").as_path(),
        3,
        FAKE_MOUNT,
        inode,
        lock.as_path(),
    );
    std::fs::write(proc_root.join("100/comm"), "git\n").expect("holder comm");
    describe_descriptor(
        proc_root.join("101").as_path(),
        3,
        FAKE_MOUNT,
        other_inode,
        other.as_path(),
    );
    describe_descriptor(
        proc_root.join("7").as_path(),
        3,
        FAKE_MOUNT,
        inode,
        lock.as_path(),
    );
    // A descriptor whose link names the file through another of its names is still the open file: the judgement matches
    //  the device number and the inode, never the text of a link,
    //  and the text of a link a file system answered is only the gate that says a descriptor can be a file at all.
    let alias: PathBuf = root.join("alias");
    std::fs::hard_link(&lock, &alias).expect("a second name of the lock");
    describe_descriptor(
        proc_root.join("104").as_path(),
        4,
        FAKE_MOUNT,
        inode,
        alias.as_path(),
    );
    std::fs::create_dir_all(proc_root.join("self")).expect("self directory");
    std::fs::create_dir_all(proc_root.join("105")).expect("exited process");
    std::fs::create_dir_all(proc_root.join("103")).expect("unreadable process");
    std::fs::write(proc_root.join("103/fd"), b"not a directory")
        .expect("descriptors that cannot be listed");

    let evidence: HolderEvidence =
        scan_proc_fd_holders_with(proc_root.as_path(), device, inode, 7, read_the_link);
    assert_eq!(evidence.method, "proc-fd");
    assert_eq!(
        evidence.holders,
        vec![
            Holder {
                pid: 104,
                command: None,
            },
            Holder {
                pid: 100,
                command: Some(String::from("git")),
            },
        ],
        "the holder is found through its descriptor record, and the own process and another file are not holders: {evidence:?}"
    );
    assert_eq!(evidence.partial.len(), 1);
    assert!(evidence.partial[0].starts_with("PID 103: "));
    remove(root.as_path());
}

/// A scan cut short looks at the newest processes first.
/// Why:
///  The holder of a lock made a moment ago is a recent process,
/// and its number is the highest on the host.
///  On 2026-11-07 a live `git commit` held a lock for 62 minutes and 62 looks never named it,
/// because every look walked the
///  numbers upward and stopped at its time bound before it reached the newest ones.
#[test]
fn a_scan_cut_short_looks_at_the_newest_processes_first() {
    let root: PathBuf = fixture("holders-newest-first");
    let lock: PathBuf = root.join("index.lock");
    std::fs::write(&lock, b"").expect("lock");
    let (device, inode): (u64, u64) = identity_of(lock.as_path());
    let other: PathBuf = root.join("other");
    std::fs::write(&other, b"x").expect("another file");
    let (_, other_inode): (u64, u64) = identity_of(other.as_path());
    let proc_root: PathBuf = root.join("proc");
    // Many old processes that hold other files, and the holder with the highest number.
    let old_processes: std::ops::Range<u32> = 100..140;
    for number in old_processes.clone() {
        describe_descriptor(
            proc_root.join(number.to_string()).as_path(),
            3,
            FAKE_MOUNT,
            other_inode,
            other.as_path(),
        );
    }
    let holder_number: u32 = old_processes.end + 5000;
    describe_descriptor(
        proc_root.join(holder_number.to_string()).as_path(),
        3,
        FAKE_MOUNT,
        inode,
        lock.as_path(),
    );
    std::fs::write(
        proc_root.join(holder_number.to_string()).join("comm"),
        b"git\n",
    )
    .expect("holder name");
    // The scan may look at a handful of processes before it is cut, far fewer than the host has.
    let few: usize = 5;
    let evidence: HolderEvidence = scan_proc_fd_holders_stopping_with(
        proc_root.as_path(),
        device,
        inode,
        7,
        ScanLimit {
            deadline: None,
            processes: Some(few),
        },
        read_the_link,
    );
    assert_eq!(
        evidence.holders,
        vec![Holder {
            pid: i64::from(holder_number),
            command: Some(String::from("git"))
        }],
        "{evidence:?}"
    );
    assert!(
        evidence.partial.iter().any(|reason| {
            return reason.contains("time bound");
        }),
        "{evidence:?}"
    );
    remove(root.as_path());
}

/// A proc root that cannot be listed is partial evidence with its path,
///  never a silent absence.
#[test]
fn an_unlistable_proc_root_is_partial() {
    let root: PathBuf = fixture("holders-proc-missing");
    let evidence: HolderEvidence = scan_proc_fd_holders(root.join("no-proc").as_path(), 1, 2, 7);
    assert!(evidence.holders.is_empty());
    assert_eq!(evidence.partial.len(), 1);
    assert!(evidence.partial[0].contains("no-proc"));
    remove(root.as_path());
}

/// Start a child process that holds `lock` open on descriptor 3 until it is killed.
fn start_holder(lock: &Path) -> Child {
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sh")
            .args([
                "-c",
                "exec 3<\"$0\"; exec sleep 30",
                lock.to_str().expect("UTF-8 lock path"),
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .expect("start holder");
}

/// Whether a holder list names this PID.
fn holds_pid(
    holders: &[Holder],
    pid: i64,
) -> bool {
    for holder in holders {
        if holder.pid == pid {
            return true;
        }
    }
    return false;
}

/// Whether a descriptor path names the lock file itself.
///  The dynamic loader opens shared libraries on descriptor 3 before the shell redirects it,
///  so the descriptor existing is not proof that the child holds the lock.
#[cfg(target_os = "linux")]
fn descriptor_is_lock(
    proc_fd: &Path,
    device: u64,
    inode: u64,
) -> bool {
    use std::os::unix::fs::MetadataExt;
    return match std::fs::metadata(proc_fd) {
        Ok(found) => found.dev() == device && found.ino() == inode,
        Err(_) => false,
    };
}

/// A real child holding the lock open is found by the host scan with its command name,
///  and the
/// test's own open descriptor never counts as a holder.
#[test]
#[cfg(target_os = "linux")]
fn a_real_child_holding_the_lock_is_found_on_linux() {
    let root: PathBuf = fixture("holders-real-child");
    let lock: PathBuf = root.join("index.lock");
    std::fs::write(&lock, b"").expect("lock file");
    let (device, inode): (u64, u64) = identity_of(lock.as_path());
    let own_open: std::fs::File = std::fs::File::open(&lock).expect("own descriptor");
    let mut child: Child = start_holder(lock.as_path());
    let child_pid: i64 = i64::from(child.id());
    let proc_fd: PathBuf = PathBuf::from(format!("/proc/{child_pid}/fd/3"));
    let started: std::time::Instant = std::time::Instant::now();
    while !descriptor_is_lock(proc_fd.as_path(), device, inode) && started.elapsed().as_secs() < 10
    {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        descriptor_is_lock(proc_fd.as_path(), device, inode),
        "the child opened the lock on descriptor 3 within 10 s"
    );
    let evidence: HolderEvidence = the_holder_scan(lock.as_path(), device, inode);
    let _ = child.kill();
    // What: `wait_within(child, STOP_GRACE)` reaps the killed holder within the grace the crate gives a child it has just
    //       killed.
    // Why:  a bare `wait()` on a holder the kernel holds would hold this control for ever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitWithin(child, STOP_GRACE);
    // ```
    let _ = wait_within(child, STOP_GRACE);
    drop(own_open);
    assert_eq!(evidence.method, "proc-fd");
    assert!(
        holds_pid(evidence.holders.as_slice(), child_pid),
        "the child holding the lock must be a holder: {evidence:?}"
    );
    assert!(!holds_pid(
        evidence.holders.as_slice(),
        i64::from(std::process::id())
    ));
    remove(root.as_path());
}

/// A lock nobody holds has no holders,
///  on the host scan of this platform.
#[test]
#[cfg(target_os = "linux")]
fn an_unheld_lock_has_no_holders() {
    let root: PathBuf = fixture("holders-unheld");
    let lock: PathBuf = root.join("index.lock");
    std::fs::write(&lock, b"").expect("lock file");
    let (device, inode): (u64, u64) = identity_of(lock.as_path());
    let evidence: HolderEvidence = the_holder_scan(lock.as_path(), device, inode);
    assert!(evidence.holders.is_empty());
    remove(root.as_path());
}

/// Only ASCII digit names are process identifiers,
///  so the proc scan skips `self`,
/// empty names and names with other bytes.
#[test]
#[cfg(unix)]
fn only_digit_names_are_process_identifiers() {
    assert!(is_pid_name("1"));
    assert!(is_pid_name("4242"));
    assert!(!is_pid_name(""));
    assert!(!is_pid_name("self"));
    assert!(!is_pid_name("12a"));
    assert!(!is_pid_name("1 "));
    assert!(is_digit(b'0'));
    assert!(is_digit(b'9'));
    assert!(!is_digit(b'/'));
    assert!(!is_digit(b':'));
    assert!(!is_digit(b'a'));
}

/// A holder that reached the lock through another mount is the lock's holder:
/// the mount number a descriptor's record names is not the identity of the file
/// (audit of 2026-11-09,
/// finding 4).
#[test]
fn a_holder_that_reached_the_lock_through_another_mount_is_found() {
    let root: PathBuf = fixture("holders-other-mount");
    let lock: PathBuf = root.join("index.lock");
    std::fs::write(&lock, b"").expect("lock file");
    let proc_root: PathBuf = root.join("proc");
    let (device, inode): (u64, u64) = identity_of(lock.as_path());
    describe_descriptor(
        proc_root.join("200").as_path(),
        3,
        u64::from(u32::MAX),
        inode,
        lock.as_path(),
    );
    std::fs::write(proc_root.join("200/comm"), "git\n").expect("holder comm");
    let evidence: HolderEvidence =
        scan_proc_fd_holders_with(proc_root.as_path(), device, inode, 7, read_the_link);
    assert_eq!(
        evidence.holders,
        vec![Holder {
            pid: 200,
            command: Some(String::from("git"))
        }],
        "{evidence:?}"
    );
    remove(root.as_path());
}

/// A descriptor whose record names the lock's inode number but whose open file is another is no holder:
/// two files of two btrfs subvolumes share an inode number on one mount
/// (audit of 2026-11-09,
/// finding 4).
#[test]
fn a_descriptor_of_another_file_is_not_a_holder() {
    let root: PathBuf = fixture("holders-other-file");
    let lock: PathBuf = root.join("index.lock");
    std::fs::write(&lock, b"").expect("lock file");
    let other: PathBuf = root.join("held");
    std::fs::write(&other, b"x").expect("another file");
    let proc_root: PathBuf = root.join("proc");
    let (device, inode): (u64, u64) = identity_of(lock.as_path());
    // The record says the lock's inode number, as two subvolumes' first files do, and the open file is the other one.
    describe_descriptor(
        proc_root.join("201").as_path(),
        3,
        FAKE_MOUNT,
        inode,
        other.as_path(),
    );
    std::fs::write(proc_root.join("201/comm"), "sleep\n").expect("comm");
    let evidence: HolderEvidence =
        scan_proc_fd_holders_with(proc_root.as_path(), device, inode, 7, read_the_link);
    assert!(
        evidence.holders.is_empty(),
        "another file is not the lock: {evidence:?}"
    );
    assert!(evidence.partial.is_empty(), "{evidence:?}");
    remove(root.as_path());
}
