//! Controls for foreign `index.lock` evidence:
//!  PID file text and what the process table says,
//!  lock metadata without following links,
//!  classification precedence,
//!  the gather with injected sources,
//!  and the prose the wrapper prints.
//!  Two of them pin the verdict against the wall clock (audit of 2026-11-09,
//! finding 3).

use super::*;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_scan_evidence::Holder;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::index_lock_evidence_words::{
    DEAD_OWNER_LOCK_LEFT,
    WaitEnd,
    blocker_words,
    dead_owner_diagnostic,
    holder_name,
    proven_holder_line,
    unproven_wait_line,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::MERGE_LOCK_CEILING;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
/// What:
///  The one wait this crate gives a child,
///  and the grace a child it has just killed is given to be reaped.
/// Why:
///  The control below kills the holder it started and then reaps it,
///  so the grace the crate's library gives a killed child is the span that reap owes,
///  and a holder the kernel never lets go cannot hold the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { waitWithin, A_KILLED_CHILD_IS_GIVEN } from 'monochromatic-disposable-test-folders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_ceiling_a_control_gives_a_child_or_a_command::A_KILLED_CHILD_IS_GIVEN;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_ceiling_a_control_gives_a_child_or_a_command::wait_within;
use std::path::PathBuf;
/// `Child` is a started program this process owns,
/// `Command` the request that starts it,
/// and `Stdio` says where its three streams stand.
/// Why:
///  The holder the controls below start is a shell with its output discarded.
use std::process::{
    Child,
    Command,
    Stdio,
};

/// A lock whose change time is one second after the epoch,
///  with a 20 ms start resolution window.
fn lock_changed_at_1000() -> LockMetadata {
    return LockMetadata {
        device: 3,
        inode: 9,
        ctime_ms: 1000,
    };
}

/// The process table's answer for a PID that runs,
/// started at `started_at_ms`,
/// and named `command`.
fn process_of(
    started_at_ms: f64,
    resolution_ms: i64,
    command: Option<&str>,
) -> PidProcess {
    return PidProcess {
        start: ProcessStart::Running {
            started_at_ms,
            resolution_ms,
        },
        command: command.map(String::from),
    };
}

/// A process table reporting no process.
fn start_missing(_pid: i64) -> PidProcess {
    return PidProcess {
        start: ProcessStart::Missing,
        command: None,
    };
}

/// A Git that this host's clock puts before the lock's change time.
fn start_before(_pid: i64) -> PidProcess {
    return process_of(500.0, 10, Some("git"));
}

/// A Git that this host's clock puts after the lock's change time,
/// which a forward step of the wall clock produces for a live holder.
fn start_after(_pid: i64) -> PidProcess {
    return process_of(5000.0, 10, Some("git"));
}

/// A process whose start time cannot be read.
fn start_unknown(_pid: i64) -> PidProcess {
    return PidProcess {
        start: ProcessStart::Unknown(String::from("probe failed")),
        command: None,
    };
}

/// A scan that saw no process with the lock open and could see everything.
fn no_holders(
    _path: &Path,
    _device: u64,
    _inode: u64,
) -> HolderEvidence {
    return HolderEvidence {
        method: "proc-fd",
        holders: Vec::new(),
        partial: Vec::new(),
        unresolvable: Vec::new(),
    };
}

/// A holder scan that finds one process,
///  PID 55 named `git`.
fn scan_one(
    _path: &Path,
    _device: u64,
    _inode: u64,
) -> HolderEvidence {
    return HolderEvidence {
        method: "proc-fd",
        holders: vec![Holder {
            pid: 55,
            command: Some(String::from("git")),
        }],
        partial: Vec::new(),
        unresolvable: Vec::new(),
    };
}

/// A holder scan that must never run;
///  reaching it fails the test.
fn scan_never(
    _path: &Path,
    _device: u64,
    _inode: u64,
) -> HolderEvidence {
    panic!("the holder scan must not run once the PID file proves a live owner");
}

/// Evidence with the given PID file,
///  holders and the fixed lock.
fn evidence_with(
    pid_file: PidFile,
    holders: Option<HolderEvidence>,
) -> Evidence {
    return Evidence {
        lock_path: PathBuf::from("/repo/index.lock"),
        lock: lock_changed_at_1000(),
        pid_file,
        holders,
        content: None,
    };
}

/// Decimal PID text:
///  a trailing newline is allowed,
///  anything else around the digits is not.
#[test]
fn pid_file_text_names_a_positive_safe_integer() {
    assert_eq!(parse_pid_file_text("pid 42\n"), Some(42));
    assert_eq!(parse_pid_file_text("pid 42"), Some(42));
    assert_eq!(parse_pid_file_text("pid 42\n\n"), Some(42));
    assert_eq!(
        parse_pid_file_text("pid 9007199254740991"),
        Some(9_007_199_254_740_991)
    );
    assert_eq!(parse_pid_file_text("pid 0"), None);
    assert_eq!(parse_pid_file_text("pid -1"), None);
    assert_eq!(parse_pid_file_text("pid 4x"), None);
    assert_eq!(parse_pid_file_text("pid 9007199254740992"), None);
    assert_eq!(parse_pid_file_text("42\n"), None);
    assert_eq!(parse_pid_file_text("PID 42\n"), None);
    assert_eq!(parse_pid_file_text("pid \n"), None);
    assert_eq!(parse_pid_file_text(""), None);
}

/// The start the evidence words is compared with the change time,
///  plus the start's resolution,
///  and it decides nothing:
///  it only says what this host's clock reads.
#[test]
fn the_worded_start_compares_with_the_change_time() {
    let lock: LockMetadata = lock_changed_at_1000();
    assert!(!process_of(500.0, 1, Some("git")).starts_after(&lock));
    assert!(!process_of(1020.0, 20, Some("git")).starts_after(&lock));
    assert!(process_of(1021.0, 20, Some("git")).starts_after(&lock));
    assert!(
        !start_missing(42).starts_after(&lock),
        "a gone process has no start to compare"
    );
    assert!(!start_unknown(42).starts_after(&lock));
}

/// An absent PID file is absent evidence,
///  and a directory in its place is unreadable.
#[test]
fn the_pid_file_is_absent_or_unreadable() {
    let root: PathBuf = fixture("evidence-pid-file-kinds");
    let absent: PathBuf = root.join("index~pid.lock");
    assert_eq!(
        read_pid_file_evidence(absent.as_path(), start_missing),
        PidFile::Absent
    );
    std::fs::create_dir(&absent).expect("directory in place of the PID file");
    assert!(matches!(
        read_pid_file_evidence(absent.as_path(), start_missing),
        PidFile::Unreadable(_)
    ));
    remove(root.as_path());
}

/// A PID file naming a process carries what the process table says about that number.
#[test]
fn the_pid_file_carries_what_the_process_table_says() {
    let root: PathBuf = fixture("evidence-pid-file-owner");
    let path: PathBuf = root.join("index~pid.lock");
    std::fs::write(&path, "pid 42\n").expect("PID file");
    assert_eq!(
        read_pid_file_evidence(path.as_path(), start_missing),
        PidFile::Owner(42, start_missing(42))
    );
    assert_eq!(
        read_pid_file_evidence(path.as_path(), start_before),
        PidFile::Owner(42, start_before(42))
    );
    assert_eq!(
        read_pid_file_evidence(path.as_path(), start_after),
        PidFile::Owner(42, start_after(42))
    );
    assert_eq!(
        read_pid_file_evidence(path.as_path(), start_unknown),
        PidFile::Owner(42, start_unknown(42))
    );
    remove(root.as_path());
}

/// Text that is not `pid <n>` is malformed,
///  and its quoted prefix is at most 64 UTF-16 units.
#[test]
fn malformed_pid_files_quote_at_most_sixty_four_units() {
    let root: PathBuf = fixture("evidence-pid-file-malformed");
    let path: PathBuf = root.join("index~pid.lock");
    std::fs::write(&path, "x".repeat(100)).expect("long text");
    assert_eq!(
        read_pid_file_evidence(path.as_path(), start_missing),
        PidFile::Malformed("x".repeat(64))
    );
    std::fs::write(&path, "\u{1F600}".repeat(40)).expect("emoji text");
    assert_eq!(
        read_pid_file_evidence(path.as_path(), start_missing),
        PidFile::Malformed("\u{1F600}".repeat(32))
    );
    std::fs::write(&path, "short").expect("short text");
    assert_eq!(
        read_pid_file_evidence(path.as_path(), start_missing),
        PidFile::Malformed(String::from("short"))
    );
    remove(root.as_path());
}

/// A lock's metadata is its own link-free identity;
///  a symbolic link is judged by the link.
#[test]
fn lock_metadata_does_not_follow_links() {
    let root: PathBuf = fixture("evidence-lock-metadata");
    let lock: PathBuf = root.join("index.lock");
    let target: PathBuf = root.join("target");
    std::fs::write(&target, b"").expect("target");
    std::os::unix::fs::symlink(&target, &lock).expect("link as lock");
    let metadata: LockMetadata = read_lock_metadata(lock.as_path())
        .expect("readable link")
        .expect("present link");
    use std::os::unix::fs::MetadataExt;
    let link_inode: u64 = std::fs::symlink_metadata(&lock)
        .expect("link metadata")
        .ino();
    let target_inode: u64 = std::fs::metadata(&target).expect("target metadata").ino();
    assert_eq!(metadata.inode, link_inode);
    assert_ne!(metadata.inode, target_inode);
    assert!(metadata.ctime_ms > 0);
    remove(root.as_path());
}

/// A missing lock,
///  or a path under a regular file,
///  is no lock;
///  other failures are errors.
#[test]
fn an_absent_lock_is_not_an_error() {
    let root: PathBuf = fixture("evidence-lock-absent");
    assert_eq!(
        read_lock_metadata(root.join("index.lock").as_path()).expect("absent is Ok"),
        None
    );
    std::fs::write(root.join("file"), b"").expect("regular file");
    assert_eq!(
        read_lock_metadata(root.join("file").join("index.lock").as_path()).expect("ENOTDIR is Ok"),
        None
    );
    remove(root.as_path());
}

/// A proven live owner by descriptor beats every PID file;
///  then a PID file naming a running Git proves a live owner;
///  then one holding a number this process table does not have is read as such.
#[test]
fn classification_prefers_a_descriptor_then_the_pid_file() {
    let holder: HolderEvidence = HolderEvidence {
        method: "proc-fd",
        holders: vec![Holder {
            pid: 55,
            command: Some(String::from("git")),
        }],
        partial: Vec::new(),
        unresolvable: Vec::new(),
    };
    assert_eq!(
        classify_index_lock(&evidence_with(
            PidFile::Owner(42, start_missing(42)),
            Some(holder)
        )),
        Verdict::ProvenAlive {
            pid: 55,
            by_descriptor: true,
            command: Some(String::from("git")),
        }
    );
    let empty: HolderEvidence = HolderEvidence {
        method: "proc-fd",
        holders: Vec::new(),
        partial: Vec::new(),
        unresolvable: Vec::new(),
    };
    assert_eq!(
        classify_index_lock(&evidence_with(
            PidFile::Owner(42, start_before(42)),
            Some(empty.clone())
        )),
        Verdict::ProvenAlive {
            pid: 42,
            by_descriptor: false,
            command: Some(String::from("git")),
        }
    );
    assert_eq!(
        classify_index_lock(&evidence_with(
            PidFile::Owner(42, start_missing(42)),
            Some(empty.clone())
        )),
        Verdict::Dead(42),
        "a number this table does not have is the verdict a merge acts on, and a commit only waits for"
    );
    assert_eq!(
        classify_index_lock(&evidence_with(PidFile::Absent, Some(empty))),
        Verdict::EvidenceFree
    );
}

/// A Git that runs is the holder whatever this host's clock says about its start.
/// Why:
///  A forward step of the wall clock moves a live holder's derived start past the lock's change time,
///  and the pre-fix rule read that as a reused number,
///  so the commit behind the lock was told that nothing proves a holder alive (audit of 2026-11-09,
/// finding 3).
#[test]
fn a_git_whose_start_the_clock_puts_after_the_lock_is_still_the_holder() {
    assert_eq!(
        classify_index_lock(&evidence_with(
            PidFile::Owner(42, start_after(42)),
            Some(no_holders(Path::new(""), 0, 0))
        )),
        Verdict::ProvenAlive {
            pid: 42,
            by_descriptor: false,
            command: Some(String::from("git")),
        },
        "a live Git's lock is held, not evidence-free, after a clock step"
    );
}

/// The other direction of the same step:
/// a program that is not named like Git is no proof of a holder,
/// before or after the lock's change time,
/// because a later program with that number reads the same way.
#[test]
fn a_program_that_is_not_named_like_git_is_no_holder_whatever_its_start() {
    for started_at_ms in [500.0_f64, 5000.0] {
        assert_eq!(
            classify_index_lock(&evidence_with(
                PidFile::Owner(42, process_of(started_at_ms, 10, Some("sleep"))),
                Some(no_holders(Path::new(""), 0, 0))
            )),
            Verdict::EvidenceFree,
            "a sleep that this host's clock puts at {started_at_ms} is no holder"
        );
    }
}

/// A PID file that holds a number this process table does not have is read as that and no more,
/// and its words say so:
/// Git writes its own number into the lock's PID file and no PID namespace,
/// and a number means a process only inside the namespace that wrote it,
/// so a live Git in another PID namespace (a container with this repository mounted in)
/// writes a number this table has never had and holds the lock through its editor with no descriptor open.
/// The verdict is what a merge may act on,
/// with the empty lock and the complete scan as the rest of its proof;
/// a committing service only waits for the owner,
/// within its ceiling
/// (cross-vendor review of 2026-11-09,
/// finding 2).
#[test]
fn a_pid_file_number_this_table_does_not_have_is_named_for_what_it_is() {
    let lock: &Path = Path::new("/repo/index.lock");
    let evidence: Evidence = evidence_with(
        PidFile::Owner(42, start_missing(42)),
        Some(no_holders(lock, 0, 0)),
    );
    assert_eq!(
        classify_index_lock(&evidence),
        Verdict::Dead(42),
        "the number is this table's evidence about a number, and its owner may be alive elsewhere"
    );
    let blocker: String = blocker_words(&evidence);
    assert!(blocker.contains("PID 42"), "{blocker}");
    assert!(
        blocker.contains("a number this process table does not have"),
        "the verdict claims no death: {blocker}"
    );
    let diagnostic: String =
        dead_owner_diagnostic(lock, 42, "this commit was not made", DEAD_OWNER_LOCK_LEFT);
    assert!(diagnostic.contains("PID number 42"), "{diagnostic}");
    assert!(
        diagnostic.contains("another PID namespace"),
        "why this table does not have it is said: {diagnostic}"
    );
    assert!(
        !diagnostic.contains("no longer runs"),
        "the diagnostic claims no death: {diagnostic}"
    );
    // The same evidence with a live Git in the PID file is the holder, and nothing here read it as gone.
    assert_eq!(
        classify_index_lock(&evidence_with(
            PidFile::Owner(42, start_before(42)),
            Some(no_holders(lock, 0, 0))
        )),
        Verdict::ProvenAlive {
            pid: 42,
            by_descriptor: false,
            command: Some(String::from("git")),
        }
    );
}

/// Without a holder scan,
///  a PID file alone decides,
///  and a malformed,
///  unreadable or unknown one does not.
#[test]
fn a_skipped_scan_leaves_only_the_pid_file() {
    assert_eq!(
        classify_index_lock(&evidence_with(PidFile::Owner(42, start_before(42)), None)),
        Verdict::ProvenAlive {
            pid: 42,
            by_descriptor: false,
            command: Some(String::from("git")),
        }
    );
    assert_eq!(
        classify_index_lock(&evidence_with(PidFile::Owner(42, start_missing(42)), None)),
        Verdict::Dead(42)
    );
    assert_eq!(
        classify_index_lock(&evidence_with(PidFile::Malformed(String::from("x")), None)),
        Verdict::EvidenceFree
    );
    assert_eq!(
        classify_index_lock(&evidence_with(
            PidFile::Unreadable(String::from("denied")),
            None
        )),
        Verdict::EvidenceFree
    );
    assert_eq!(
        classify_index_lock(&evidence_with(PidFile::Owner(42, start_unknown(42)), None)),
        Verdict::EvidenceFree
    );
    assert_eq!(
        classify_index_lock(&evidence_with(
            PidFile::Owner(42, process_of(500.0, 10, None)),
            None
        )),
        Verdict::EvidenceFree,
        "a running process whose command name could not be read proves nothing"
    );
}

/// No lock gives no evidence,
///  a PID file proving a live owner skips the scan,
///  and any other lock is scanned.
#[test]
fn gathering_skips_the_scan_only_for_a_proven_live_owner() {
    let root: PathBuf = fixture("evidence-gather");
    let real_index: PathBuf = root.join("index");
    assert_eq!(
        gather_with(real_index.as_path(), start_before, scan_never).expect("no lock is Ok"),
        None
    );

    std::fs::write(root.join("index.lock"), b"").expect("lock");
    std::fs::write(root.join("index~pid.lock"), "pid 42\n").expect("PID file");
    let proven: Evidence = gather_with(real_index.as_path(), start_before, scan_never)
        .expect("gather")
        .expect("lock present");
    assert!(proven.holders.is_none());
    assert_eq!(proven.lock_path, root.join("index.lock"));

    let scanned: Evidence = gather_with(real_index.as_path(), start_missing, scan_one)
        .expect("gather")
        .expect("lock present");
    assert_eq!(scanned.pid_file, PidFile::Owner(42, start_missing(42)));
    assert_eq!(scanned.holders, Some(scan_one(root.as_path(), 0, 0)));
    assert_eq!(
        classify_index_lock(&scanned),
        Verdict::ProvenAlive {
            pid: 55,
            by_descriptor: true,
            command: Some(String::from("git")),
        }
    );
    remove(root.as_path());
}

/// The production gather reports no evidence for a repository without a lock.
#[test]
fn the_host_gather_reports_no_lock_when_none_exists() {
    let root: PathBuf = fixture("evidence-host-gather");
    assert_eq!(
        gather_index_lock_evidence(root.join("index").as_path()).expect("Ok"),
        None
    );
    remove(root.as_path());
}

/// The waiting line names the proof,
/// how long the wait lasts before it ends,
/// what becomes of the command then,
///  and ends with a newline;
/// a missing command is not invented.
#[test]
fn the_proven_holder_line_names_its_proof() {
    let end: WaitEnd<'_> = WaitEnd {
        within: MERGE_LOCK_CEILING,
        ending: "git merge meets Git's own refusal",
    };
    let descriptor: String =
        proven_holder_line(55, true, Some("git"), Path::new("/repo/index.lock"), end);
    let ceiling_seconds: u64 = MERGE_LOCK_CEILING.as_secs();
    assert_eq!(
        descriptor,
        format!(
            "monochromatic-git-policy-cli: waiting for PID 55 (git), which holds /repo/index.lock (proven by an open descriptor); this waits until that process lets go, for at most {ceiling_seconds} seconds; after that, git merge meets Git's own refusal, and the lock is left in place.\n"
        )
    );
    assert!(
        !descriptor.contains("giving up"),
        "a notice while the wait goes on never says the wait ended; only the ceiling's line does: {descriptor}"
    );
    let file: String = proven_holder_line(9, false, None, Path::new("/repo/index.lock"), end);
    assert!(file.contains("waiting for PID 9, which holds"));
    assert!(file.contains("(proven by its Git lock PID file)"));
}

/// The change time is whole milliseconds since the epoch,
/// with the nanosecond part rounded down.
///  Permission changes move the change time,
/// and the test retries until the millisecond part is not zero.
#[test]
#[cfg(unix)]
fn the_change_time_rounds_nanoseconds_down_to_milliseconds() {
    use std::os::unix::fs::{
        MetadataExt,
        PermissionsExt,
    };
    let root: PathBuf = fixture("lock-ctime-milliseconds");
    let path: PathBuf = root.join("index.lock");
    std::fs::write(&path, b"x").expect("the lock file is written");
    let mut observed: bool = false;
    for attempt in 0..50_u32 {
        let mode: u32 = if attempt % 2 == 0 { 0o600 } else { 0o640 };
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))
            .expect("the change time moves");
        let metadata: std::fs::Metadata =
            std::fs::symlink_metadata(&path).expect("the lock is stat-ed");
        let expected: i64 = metadata.ctime() * 1000 + metadata.ctime_nsec() / 1_000_000;
        let read: LockMetadata = read_lock_metadata(&path)
            .expect("the lock is read")
            .expect("the lock is present");
        assert_eq!(read.ctime_ms, expected);
        if metadata.ctime_nsec() / 1_000_000 != 0 {
            observed = true;
            break;
        }
    }
    assert!(
        observed,
        "a change time with a millisecond part was observed"
    );
    remove(root.as_path());
}

/// A scan that could not look at hundreds of processes is summarized,
/// not listed.
/// Why:
///  On 2026-11-07 the notice named every process the account could not read,
/// which buried what a person needs to know.
#[test]
fn many_unreadable_processes_are_summarized_in_the_wait_line() {
    let reasons: Vec<String> = (0..200)
        .map(|number| {
            return format!("PID {number}: Permission denied (os error 13)");
        })
        .collect();
    let scan: HolderEvidence = HolderEvidence {
        method: "proc-fd",
        holders: Vec::new(),
        partial: reasons.clone(),
        unresolvable: Vec::new(),
    };
    let evidence: Evidence = evidence_with(PidFile::Absent, Some(scan));
    let end: WaitEnd<'_> = WaitEnd {
        within: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
        ending: crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_holder_look::THE_WAIT_ENDS,
    };
    let line: String = unproven_wait_line(Path::new("/repo/index.lock"), Some(&evidence), end);
    assert!(
        line.contains(format!("{} processes could not be looked at", reasons.len()).as_str()),
        "{line}"
    );
    assert!(line.contains("PID 0: Permission denied"), "{line}");
    assert!(
        !line.contains("PID 100: Permission denied"),
        "a line that lists every reason is not a summary: {line}"
    );
}

/// A scan that could not identify a descriptor whose record names the lock.
fn one_unresolvable(
    _path: &Path,
    _device: u64,
    _inode: u64,
) -> HolderEvidence {
    return HolderEvidence {
        method: "proc-fd",
        holders: Vec::new(),
        partial: Vec::new(),
        unresolvable: vec![String::from(
            "PID 4242 fd 3: its mount is a `fuse` file system, whose attributes are not in the memory of this kernel, so the file is not read",
        )],
    };
}

/// A PID file naming a number this table does not have is no proof that the owner is dead while the scan could not
/// identify a descriptor that names the lock:
/// the holder may be alive,
/// so the verdict is evidence-free and the commit waits within its ceiling as it does for a live holder
/// (cross-vendor review of 2026-11-09,
/// finding 4).
#[test]
fn an_unidentified_holder_keeps_a_pid_file_from_naming_the_number_as_absent() {
    assert_eq!(
        classify_index_lock(&evidence_with(
            PidFile::Owner(42, start_missing(42)),
            Some(one_unresolvable(Path::new(""), 0, 0))
        )),
        Verdict::EvidenceFree,
        "a live holder the scan could not identify is not dead because its number is absent here"
    );
    // The same evidence without that descriptor is the verdict a merge may act on, whose words claim no death.
    assert_eq!(
        classify_index_lock(&evidence_with(
            PidFile::Owner(42, start_missing(42)),
            Some(no_holders(Path::new(""), 0, 0))
        )),
        Verdict::Dead(42)
    );
}

/// A scan that could not look at processes of another account and of this one,
/// with the holders it did find.
/// Why:
///  A host that runs containers and system services beside the agents has hundreds of descriptor directories the kernel
///  refuses,
///  and both the count and each reason are what the wrapper says about them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { holders: [{ pid: 55, command: 'git' }], partial: ['PID of another account 4103389: ...', 'PID 0: ...'] }
/// withUnreadableProcesses([{ pid: 55, command: 'git' }])
/// ```
fn with_unreadable_processes(holders: Vec<Holder>) -> HolderEvidence {
    let mut reasons: Vec<String> = vec![String::from(
        "PID of another account 4103389: Permission denied (os error 13)",
    )];
    for number in 0..200 {
        reasons.push(format!("PID {number}: Permission denied (os error 13)"));
    }
    // The scan's own cut names no process, so it is the one reason the count must not count.
    reasons.push(String::from(
        "stopped at the time bound after 400 of 1200 processes",
    ));
    return HolderEvidence {
        method: "proc-fd",
        holders,
        partial: reasons,
        unresolvable: Vec::new(),
    };
}

/// What:
///  Processes the scan could not look at leave a holder it did see proven alive,
///  leave a number this table does not have read as that,
///  and leave a lock with no proof of its owner unproven.
/// Why:
///  The two binary controls of a held `index.lock` met an owner nothing proved alive,
///  on a host with hundreds of refused descriptor directories,
///  and a reader of that message could take the processes the scan could not look at for the reason:
///  a process of another account cannot write into a file of this account's repository,
///  which is why a removal tolerates that reason
///  (`OTHER_ACCOUNTS_PROCESS_REASON`),
///  while a holder the scan sees is a holder whatever it could not see.
///  Which of the three verdicts stands is the whole of what these reasons do to a merge:
///  none of them moves it from what the scan and the PID file proved.
#[test]
fn processes_the_scan_could_not_look_at_leave_each_verdict_as_it_was() {
    let holder: Holder = Holder {
        pid: 55,
        command: Some(String::from("git")),
    };
    let live: Evidence = evidence_with(
        PidFile::Owner(42, start_missing(42)),
        Some(with_unreadable_processes(vec![holder])),
    );
    assert_eq!(
        classify_index_lock(&live),
        Verdict::ProvenAlive {
            pid: 55,
            by_descriptor: true,
            command: Some(String::from("git")),
        },
        "a holder the scan saw is the holder, and the processes it could not look at say nothing against that"
    );
    assert!(
        blocker_words(&live).contains("proven by an open descriptor"),
        "{}",
        blocker_words(&live)
    );
    let gone: Evidence = evidence_with(
        PidFile::Owner(42, start_missing(42)),
        Some(with_unreadable_processes(Vec::new())),
    );
    assert_eq!(
        classify_index_lock(&gone),
        Verdict::Dead(42),
        "a number this table does not have is read as that whatever was refused"
    );
    let unproven: Evidence =
        evidence_with(PidFile::Absent, Some(with_unreadable_processes(Vec::new())));
    assert_eq!(
        classify_index_lock(&unproven),
        Verdict::EvidenceFree,
        "a lock no proof names an owner for is evidence-free"
    );
    let words: String = blocker_words(&unproven);
    assert!(words.contains("an owner nothing proves alive"), "{words}");
    assert!(
        words.contains("201 processes could not be looked at"),
        "the count is the count of processes the scan could not look at, not of its reasons: {words}"
    );
    assert!(
        words.contains("PID of another account 4103389"),
        "the first of them is named: {words}"
    );
    assert!(
        words.contains("stopped at the time bound after 400 of 1200 processes"),
        "the scan's own cut is said for itself: {words}"
    );
}

/// How long evidence that must not wait may take to answer in a control.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(20);

/// A named pipe at `path`,
///  which blocks whoever opens it for reading until a writer comes.
fn make_pipe(path: &Path) {
    use std::os::unix::ffi::OsStrExt as _;
    let name: std::ffi::CString =
        std::ffi::CString::new(path.as_os_str().as_bytes()).expect("path text");
    // SAFETY: `name` is a NUL-terminated string that outlives the call.
    let result: libc::c_int = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    assert_eq!(result, 0, "mkfifo {}", path.display());
}

/// What:
///  A named pipe where Git's PID file would be is unreadable evidence,
///  answered without waiting for a writer.
/// Why:
///  Opening a pipe for reading waits for its writer,
/// and this read runs inside the landing lock's wait,
///  so the configured ceiling could never expire and every commit behind the lock waited with it
/// (`SPEC.md`,
/// "Every wait has a bound";
/// a cross-vendor audit's finding).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkfifo('.git/index~pid.lock'); const answer = await within(PATIENCE, () => readPidFileEvidence(path, startMissing)); expect(answer).toEqual({ kind: 'unreadable' });
/// ```
#[test]
fn a_named_pipe_at_the_pid_file_is_not_waited_for() {
    let root: PathBuf = fixture("evidence-pid-file-pipe");
    let path: PathBuf = root.join("index~pid.lock");
    make_pipe(path.as_path());
    let (sender, receiver) = std::sync::mpsc::channel::<PidFile>();
    let asked: PathBuf = path.clone();
    std::thread::spawn(move || {
        let _ = sender.send(read_pid_file_evidence(asked.as_path(), start_missing));
    });
    let answer: PidFile = match receiver.recv_timeout(PATIENCE) {
        Ok(found) => found,
        Err(_) => panic!("the PID file's evidence waited for a writer of a pipe for {PATIENCE:?}"),
    };
    assert!(
        matches!(answer, PidFile::Unreadable(_)),
        "a pipe is unreadable evidence, and never a death: {answer:?}"
    );
    remove(root.as_path());
}

/// What:
///  A name that would end the parentheses the holder is shown in,
///  and one that would move the cursor or start a line.
/// Why:
///  Every sentence of this program that names a lock holder shows the same kernel-chosen name
///  (`/proc/<pid>/comm`),
///  so one control states the shapes and each sentence's control holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_A_PROGRAM_CHOSE = 'x) FORGED\u001b[2K\nsecond line';
/// ```
const NAME_A_PROGRAM_CHOSE: &str = "x) FORGED\u{1b}[2K\nsecond line";

/// What:
///  A pid-file owner whose name is `NAME_A_PROGRAM_CHOSE`,
///  started at `started_at_ms`.
/// Why:
///  The two sentences of the evidence are chosen by the clock and by the name,
///  and both must show the name the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const evidence = (startedAtMs) => evidence_with(PidFile.Owner(55, processOf(startedAtMs, 10, NAME_A_PROGRAM_CHOSE)), Some(noHolders));
/// ```
fn evidence_naming_a_process(started_at_ms: f64) -> Evidence {
    return evidence_with(
        PidFile::Owner(
            55,
            process_of(started_at_ms, 10, Some(NAME_A_PROGRAM_CHOSE)),
        ),
        Some(HolderEvidence {
            method: "proc-fd",
            holders: Vec::new(),
            partial: Vec::new(),
            unresolvable: Vec::new(),
        }),
    );
}

/// The holder a waiting line names in parentheses shows the name so no byte of it can act on the line,
/// and the name it got back reads as the program wrote it.
#[test]
fn a_name_that_would_end_the_parentheses_cannot_rewrite_the_holders_name() {
    let name: String = holder_name(55, Some(NAME_A_PROGRAM_CHOSE));
    assert_eq!(name, "PID 55 (x\\) FORGED\\u{1b}[2K\\nsecond line)");
    assert_eq!(
        name.matches('\n').count(),
        0,
        "the name a holder is shown by stays one line: {name:?}"
    );
    assert_eq!(holder_name(55, None), "PID 55");
    assert_eq!(holder_name(55, Some("git")), "PID 55 (git)");
}

/// The evidence sentence for a pid file whose owner this host's clock puts after the lock
/// shows the name so no byte of it can act on the line.
#[test]
fn a_name_that_would_end_the_parentheses_cannot_rewrite_the_pid_file_sentence() {
    let end: WaitEnd<'_> = WaitEnd {
        within: MERGE_LOCK_CEILING,
        ending: "git merge meets Git's own refusal",
    };
    let line: String = unproven_wait_line(
        Path::new("/repo/index.lock"),
        Some(&evidence_naming_a_process(5000.0)),
        end,
    );
    assert!(
        line.contains("a Git lock PID file naming PID 55 (x\\) FORGED\\u{1b}[2K\\nsecond line), which runs, and which this host's clock puts after the lock was made"),
        "{line:?}"
    );
    assert_eq!(
        line.matches('\n').count(),
        1,
        "the only line break of the waiting line is the one it ends with: {line:?}"
    );
}

/// The evidence sentence for a pid file whose owner runs shows the name the same way.
#[test]
fn a_name_that_would_end_the_parentheses_cannot_rewrite_the_running_owner_sentence() {
    let end: WaitEnd<'_> = WaitEnd {
        within: MERGE_LOCK_CEILING,
        ending: "git merge meets Git's own refusal",
    };
    let line: String = unproven_wait_line(
        Path::new("/repo/index.lock"),
        Some(&evidence_naming_a_process(500.0)),
        end,
    );
    assert!(
        line.contains(
            "a Git lock PID file naming PID 55 (x\\) FORGED\\u{1b}[2K\\nsecond line), which runs"
        ),
        "{line:?}"
    );
    assert_eq!(
        line.matches('\n').count(),
        1,
        "the only line break of the waiting line is the one it ends with: {line:?}"
    );
}

/// Device and inode of a file,
///  as the scan matches them.
fn identity_of(path: &Path) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    let metadata: std::fs::Metadata = std::fs::metadata(path).expect("lock metadata");
    return (metadata.dev(), metadata.ino());
}

/// Start a child process that holds `lock` open on descriptor 3 until it is killed.
fn start_holder(lock: &Path) -> Child {
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sh")
            .args([
                "-c",
                "exec 3<>\"$0\"; exec sleep 30",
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
///  and the test's own open descriptor never counts as a holder.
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
    let evidence: HolderEvidence =
        the_holder_scan_where_only_a_writer_counts(lock.as_path(), device, inode);
    let _ = child.kill();
    // What: `wait_within(child, A_KILLED_CHILD_IS_GIVEN)` reaps the killed holder within the grace the crate's
    //       library gives a child it has just killed.
    // Why:  a bare `wait()` on a holder the kernel holds would hold this control for ever.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitWithin(child, A_KILLED_CHILD_IS_GIVEN);
    // ```
    let _ = wait_within(child, A_KILLED_CHILD_IS_GIVEN);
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
    let evidence: HolderEvidence =
        the_holder_scan_where_only_a_writer_counts(lock.as_path(), device, inode);
    assert!(evidence.holders.is_empty());
    remove(root.as_path());
}

/// An index lock whose content cannot be judged is said so in the waiting notice,
/// naming the reason.
#[test]
fn an_unjudged_lock_content_is_named_in_the_waiting_notice() {
    let root: PathBuf = fixture("evidence-unjudged-content");
    let index: PathBuf = root.join("index");
    let lock: PathBuf = root.join("index.lock");
    let mut bytes: Vec<u8> = b"DIRC".to_vec();
    bytes.extend_from_slice(&9u32.to_be_bytes());
    bytes.extend_from_slice(&0u32.to_be_bytes());
    bytes.extend_from_slice(&[0u8; 20]);
    std::fs::write(&lock, bytes.as_slice()).expect("an unknown-version lock");
    let gathered: Option<Evidence> =
        gather_with(index.as_path(), start_missing, no_holders).expect("the lock is gathered");
    let evidence: Evidence = gathered.expect("the lock exists");
    let line: String = unproven_wait_line(
        lock.as_path(),
        Some(&evidence),
        WaitEnd {
            within: MERGE_LOCK_CEILING,
            ending: "git merge meets Git's own refusal",
        },
    );
    assert!(
        line.contains(
            "its content cannot be judged as a whole index (the index version is not 2, 3 or 4)"
        ),
        "the notice names why the content cannot be judged: {line}"
    );
    remove(root.as_path());
}
