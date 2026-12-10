//! Controls for the transaction owner record and owner liveness.

use super::*;
/// What:
///  `wait_within` waits for a child this control started itself,
///  for no longer than the ceiling it is given,
///  and at that ceiling kills the child and answers an error naming what was left running.
/// Why:
///  A control that waited on a child with no ceiling held the whole suite when the child never ended
///  (issue 6436),
///  and the ceiling this helper is given is the crate's own instead of a number typed at the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const status = waitWithin(child, ceiling); // throws when the ceiling is reached
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;

/// What:
///  How long a control waits for a child of its own that it has just signalled.
/// Why:
///  A child that has been signalled ends at once on this machine,
///  and the crate's own window for reaping a `SIGKILL`ed child is five seconds
///  (`REAPING`,
///  `the_real_git_and_the_stand_ins_a_control_starts/fixture_git_query_bounds.rs`),
///  so this ceiling is six of those windows and only stops a hang.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CEILING_OF_A_CONTROLS_WAIT = seconds(30);
/// ```
const THE_CEILING_OF_A_CONTROLS_WAIT: std::time::Duration = std::time::Duration::from_secs(30);

/// The record the incumbent's `encodeTransactionOwner` writes.
const INCUMBENT_OWNER: &str = "{\"schemaVersion\":2,\"transactionId\":\"0b6c2c1e-6f5b-4d0e-9a55-3f5d8e2f6a10\",\
\"ownerPid\":4242,\"ownerIdentity\":\"linux:8423337\",\"createdAt\":\"2026-10-06T21:34:01.123Z\"}\n";

/// The fields of the incumbent record.
fn incumbent_owner() -> TransactionOwner {
    return TransactionOwner {
        transaction_id: String::from("0b6c2c1e-6f5b-4d0e-9a55-3f5d8e2f6a10"),
        owner_pid: 4242,
        owner_identity: String::from("linux:8423337"),
        created_at: String::from("2026-10-06T21:34:01.123Z"),
        owner_pid_namespace: None,
    };
}

/// The incumbent's record parses,
///  and encoding reproduces its bytes.
#[test]
fn incumbent_owner_records_round_trip() {
    assert_eq!(
        parse_transaction_owner(INCUMBENT_OWNER.as_bytes()),
        Some(incumbent_owner())
    );
    assert_eq!(
        encode_transaction_owner(&incumbent_owner()),
        INCUMBENT_OWNER
    );
    let mut marked: Vec<u8> = b"\xef\xbb\xbf".to_vec();
    marked.extend_from_slice(INCUMBENT_OWNER.as_bytes());
    assert_eq!(
        parse_transaction_owner(marked.as_slice()),
        Some(incumbent_owner())
    );
}

/// Every shape `parseTransactionOwner` refuses is refused,
///  and its odd acceptances accepted.
#[test]
fn malformed_owner_records_are_refused() {
    for text in [
        "",
        "[]",
        "{\"schemaVersion\":1,\"transactionId\":\"t\",\"ownerPid\":1,\"ownerIdentity\":\"i\",\"createdAt\":\"c\"}",
        "{\"schemaVersion\":2,\"transactionId\":7,\"ownerPid\":1,\"ownerIdentity\":\"i\",\"createdAt\":\"c\"}",
        "{\"schemaVersion\":2,\"transactionId\":\"t\",\"ownerPid\":0,\"ownerIdentity\":\"i\",\"createdAt\":\"c\"}",
        "{\"schemaVersion\":2,\"transactionId\":\"t\",\"ownerPid\":1.5,\"ownerIdentity\":\"i\",\"createdAt\":\"c\"}",
        "{\"schemaVersion\":2,\"transactionId\":\"t\",\"ownerPid\":1,\"ownerIdentity\":\"\",\"createdAt\":\"c\"}",
        "{\"schemaVersion\":2,\"transactionId\":\"t\",\"ownerPid\":1,\"ownerIdentity\":\"i\"}",
        "{\"schemaVersion\":2,\"transactionId\":\"t\",\"ownerPid\":1,\"ownerIdentity\":\"i\",\"createdAt\":5}",
        "{\"schemaVersion\":2,\"ownerPid\":1,\"ownerIdentity\":\"i\",\"createdAt\":\"c\"}",
    ] {
        assert_eq!(parse_transaction_owner(text.as_bytes()), None, "{text}");
    }
    assert_eq!(
        parse_transaction_owner(b"{\"schemaVersion\":2,\"transactionId\":\"\xff\"}"),
        None,
        "invalid UTF-8 is refused by the fatal decoder"
    );
    let empty: TransactionOwner = parse_transaction_owner(
        b"{\"schemaVersion\":2,\"transactionId\":\"\",\"ownerPid\":1,\"ownerIdentity\":\"i\",\"createdAt\":\"\"}",
    )
    .expect("empty ID and time are text");
    assert_eq!(empty.transaction_id, "");
    assert_eq!(empty.created_at, "");
}

/// The current process's record names this process.
#[test]
fn the_current_owner_is_this_process() {
    let owner: TransactionOwner =
        current_transaction_owner("id", "2026-10-06T00:00:00.000Z").expect("own identity");
    assert_eq!(owner.owner_pid, i64::from(std::process::id()));
    assert_eq!(owner.transaction_id, "id");
    assert_eq!(owner.created_at, "2026-10-06T00:00:00.000Z");
    assert_eq!(
        classify_transaction_owner(owner.owner_pid, owner.owner_identity.as_str()).expect("own"),
        OwnerLiveness::Alive
    );
}

/// A reused PID,
///  an exited process and a zombie are dead owners.
#[cfg(target_os = "linux")]
#[test]
fn dead_owners_are_dead() {
    let own: i64 = i64::from(std::process::id());
    assert_eq!(
        classify_transaction_owner(own, "linux:1").expect("reused"),
        OwnerLiveness::Dead
    );
    assert_eq!(
        classify_transaction_owner(i64::from(i32::MAX), "linux:1").expect("gone"),
        OwnerLiveness::Dead
    );
    let mut child: std::process::Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        std::process::Command::new("sleep").arg("60"),
    )
    .expect("sleeper");
    let pid: i64 = i64::from(child.id());
    let identity: String = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(pid)
        .expect("probe")
        .expect("alive");
    assert_eq!(
        classify_transaction_owner(pid, identity.as_str()).expect("alive"),
        OwnerLiveness::Alive
    );
    child.kill().expect("kill");
    let started: std::time::Instant = std::time::Instant::now();
    while classify_transaction_owner(pid, identity.as_str()).expect("zombie")
        == OwnerLiveness::Alive
    {
        assert!(
            started.elapsed() < std::time::Duration::from_secs(60),
            "the killed sleeper still looks alive"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    // What: the killed sleeper is reaped under this control's own ceiling, so a child the kernel delays cannot hold the
    //       run open.
    wait_within(child, THE_CEILING_OF_A_CONTROLS_WAIT).expect("reap");
    assert_eq!(
        classify_transaction_owner(pid, identity.as_str()).expect("reaped"),
        OwnerLiveness::Dead
    );
}

/// A refused existence probe is an error,
///  never a verdict.
#[cfg(target_os = "linux")]
#[test]
fn a_refused_probe_is_an_error() {
    // PID 1 belongs to another account in the gate and on most hosts.
    match classify_transaction_owner(1, "linux:1") {
        Err(OwnerLivenessError::Probe(error)) => {
            assert_eq!(error.raw_os_error(), Some(libc::EPERM));
        }
        Ok(verdict) => assert_eq!(
            verdict,
            OwnerLiveness::Dead,
            "a signalable PID 1 is not linux:1"
        ),
        Err(OwnerLivenessError::Identity(error)) => panic!("unexpected identity failure: {error}"),
        Err(OwnerLivenessError::ForeignRecordRefused(text)) => {
            panic!("a bare PID is no foreign record: {text}")
        }
    }
}

/// A record written by an owner that names its namespace round-trips with the field last;
/// one without it parses to none.
#[test]
fn the_namespace_is_an_optional_last_field() {
    let mut named: TransactionOwner = incumbent_owner();
    named.owner_pid_namespace = Some(String::from("pid:[4026531836]"));
    let encoded: String = encode_transaction_owner(&named);
    assert!(
        encoded.ends_with(",\"ownerPidNamespace\":\"pid:[4026531836]\"}\n"),
        "{encoded}"
    );
    assert_eq!(parse_transaction_owner(encoded.as_bytes()), Some(named));
    assert_eq!(incumbent_owner().owner_pid_namespace, None);
    assert_eq!(
        parse_transaction_owner(INCUMBENT_OWNER.as_bytes())
            .expect("old record")
            .owner_pid_namespace,
        None
    );
    for ignored in ["\"\"", "5", "null", "[]"] {
        let text: String =
            INCUMBENT_OWNER.replace("}\n", &format!(",\"ownerPidNamespace\":{ignored}}}\n"));
        assert_eq!(
            parse_transaction_owner(text.as_bytes())
                .expect(ignored)
                .owner_pid_namespace,
            None,
            "{ignored}"
        );
    }
}

/// A fresh owner record names the namespace of this process.
#[cfg(target_os = "linux")]
#[test]
fn the_current_owner_names_its_namespace() {
    let owner: TransactionOwner =
        current_transaction_owner("id", "2026-10-06T00:00:00.000Z").expect("identity");
    assert_eq!(
        owner.owner_pid_namespace,
        crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::current_pid_namespace()
    );
    assert!(owner.owner_pid_namespace.is_some());
}

/// The record file whose age and PID the classifier is given.
#[cfg(target_os = "linux")]
fn owner_file(
    directory: &std::path::Path,
    age: std::time::Duration,
) -> std::path::PathBuf {
    let path: std::path::PathBuf = directory.join("owner.json");
    let file: std::fs::File = std::fs::File::create(path.as_path()).expect("create");
    file.set_modified(std::time::SystemTime::now() - age)
        .expect("age");
    return path;
}

/// An owner of another PID namespace is not judged by a PID this process cannot interpret (issues 1781 and 1784).
#[cfg(target_os = "linux")]
#[test]
fn an_owner_of_another_namespace_is_alive_until_its_record_expires() {
    let directory: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("owner-namespace-1");
    // A PID that names no process here: the old rule judged this owner dead.
    let mut owner: TransactionOwner = incumbent_owner();
    owner.owner_pid = i64::from(i32::MAX);
    owner.owner_pid_namespace = Some(String::from("pid:[1]"));
    let fresh = owner_file(directory.as_path(), std::time::Duration::from_secs(30));
    assert_eq!(
        classify_transaction_owner_record(&owner, fresh.as_path()).expect("fresh"),
        OwnerLiveness::Alive
    );
    let old = owner_file(
        directory.as_path(),
        crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::FOREIGN_OWNER_PATIENCE + std::time::Duration::from_secs(60),
    );
    // Past the patience the record is neither alive nor dead (owner, 2026-11-04, "Refuse and name it (Recommended)"): the
    // classifier refuses, and the error names the record, the owner and its namespace.
    let refused = classify_transaction_owner_record(&owner, old.as_path())
        .expect_err("an expired foreign record is refused");
    let text: String = format!("{refused:?}");
    assert!(
        text.contains("pid:[1]") && text.contains(old.to_string_lossy().as_ref()),
        "{text}"
    );
}

/// A record of another PID namespace that is gone is a dead owner,
/// not a refusal:
/// its owner finished and removed the record,
/// so the recovery that read the parsed copy finds nothing in its way.
/// Why:
///  Reading the absence as an unreadable record stopped the command with an instruction to remove a file
///  that no longer exists,
///  after a concurrent merge had completed (cross-vendor review of 2026-11-09,
/// finding 3).
#[cfg(target_os = "linux")]
#[test]
fn an_owner_of_another_namespace_whose_record_is_gone_is_dead_and_not_refused() {
    let directory: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("owner-namespace-gone");
    let mut owner: TransactionOwner = incumbent_owner();
    owner.owner_pid = i64::from(i32::MAX);
    owner.owner_pid_namespace = Some(String::from("pid:[1]"));
    let record: std::path::PathBuf = directory.join("owner.json");
    assert_eq!(
        classify_transaction_owner_record(&owner, record.as_path())
            .expect("a gone record is no refusal"),
        OwnerLiveness::Dead
    );
}

/// A record of this namespace,
/// or of none,
/// is still judged by its PID.
#[cfg(target_os = "linux")]
#[test]
fn an_owner_of_this_namespace_or_none_is_judged_by_its_pid() {
    let directory: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("owner-namespace-2");
    let fresh = owner_file(directory.as_path(), std::time::Duration::from_secs(30));
    let mut owner: TransactionOwner = incumbent_owner();
    owner.owner_pid = i64::from(i32::MAX);
    owner.owner_pid_namespace = crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::current_pid_namespace();
    assert_eq!(
        classify_transaction_owner_record(&owner, fresh.as_path()).expect("same"),
        OwnerLiveness::Dead
    );
    owner.owner_pid_namespace = None;
    assert_eq!(
        classify_transaction_owner_record(&owner, fresh.as_path()).expect("none"),
        OwnerLiveness::Dead
    );
    let own: TransactionOwner =
        current_transaction_owner("id", "2026-10-06T00:00:00.000Z").expect("own");
    assert_eq!(
        classify_transaction_owner_record(&own, fresh.as_path()).expect("alive"),
        OwnerLiveness::Alive
    );
}
