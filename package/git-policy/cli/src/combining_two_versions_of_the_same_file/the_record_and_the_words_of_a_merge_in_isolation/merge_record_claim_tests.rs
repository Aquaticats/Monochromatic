//! Controls for the claim on one merge record.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;

/// An owner record for a process that runs,
/// which is this test.
fn live(transaction_id: &str) -> TransactionOwner {
    return current_transaction_owner(transaction_id, "2026-11-12T00:00:00.000Z")
        .expect("an owner record");
}

/// An owner record naming a process that is gone.
fn gone(transaction_id: &str) -> TransactionOwner {
    let mut owner: TransactionOwner = live(transaction_id);
    owner.owner_identity = String::from("linux:1");
    return owner;
}

/// The bytes a claim or a record holds for one owner.
fn bytes_of(owner: &TransactionOwner) -> Vec<u8> {
    return encode_transaction_owner(owner).into_bytes();
}

/// A record path inside a fresh fixture folder.
fn record_in(
    root: &Path,
    name: &str,
) -> PathBuf {
    let folder: PathBuf = root.join(".git/monochromatic-git-policy-cli-merges");
    std::fs::create_dir_all(folder.as_path()).expect("the records folder");
    return folder.join(name);
}

/// What:
///  One finisher takes one record's claim,
///  a second finisher sees it held,
///  and the claim goes when the first finisher ends.
/// Why:
///   Two commands that read one saved merge record together must not both finish it.
#[test]
fn a_claim_holds_one_record_and_names_a_live_finisher() {
    let root: PathBuf = fixture("merge-record-claim-live");
    let record: PathBuf = record_in(root.as_path(), "11111111-0000-4000-8000-000000000001.json");
    let held: RecordClaim = match take_record_claim(record.as_path()).expect("a take") {
        RecordClaimTake::Took(found) => found,
        RecordClaimTake::HeldBy(pid) => panic!("nothing held the record, and {pid} was named"),
    };
    assert!(record_claim_path(record.as_path()).exists());
    match take_record_claim(record.as_path()).expect("a second take") {
        RecordClaimTake::Took(_) => panic!("a second finisher took a live claim"),
        RecordClaimTake::HeldBy(pid) => assert_eq!(pid, i64::from(std::process::id())),
    }
    drop(held);
    assert!(
        !record_claim_path(record.as_path()).exists(),
        "the claim goes"
    );
    assert!(matches!(
        take_record_claim(record.as_path()).expect("a take after the first went"),
        RecordClaimTake::Took(_)
    ));
    remove(root.as_path());
}

/// What:
///  A claim a killed finisher left is taken over.
/// Why:
///   The claim's owner is the same owner record a merge record carries,
///  so recovery's own liveness rule lets the next finisher take it over.
#[test]
fn a_claim_a_killed_finisher_left_is_taken_over() {
    let root: PathBuf = fixture("merge-record-claim-dead");
    let record: PathBuf = record_in(root.as_path(), "22222222-0000-4000-8000-000000000002.json");
    let claim: PathBuf = record_claim_path(record.as_path());
    std::fs::write(
        claim.as_path(),
        bytes_of(&gone("33333333-0000-4000-8000-000000000003")),
    )
    .expect("a dead finisher's claim");
    match take_record_claim(record.as_path()).expect("a take") {
        RecordClaimTake::Took(held) => assert_eq!(held.path, claim),
        RecordClaimTake::HeldBy(pid) => panic!("a dead finisher's claim was read as live ({pid})"),
    }
    remove(root.as_path());
}

/// What:
///  A claim file that cannot be read is treated like a dead finisher's and taken over.
/// Why:
///  A power loss can leave an empty claim beside a record,
///  and the next command must not be refused until a person removes the file.
#[test]
fn a_claim_that_cannot_be_read_is_taken_over() {
    let root: PathBuf = fixture("merge-record-claim-unreadable");
    let record: PathBuf = record_in(root.as_path(), "44444444-0000-4000-8000-000000000004.json");
    let claim: PathBuf = record_claim_path(record.as_path());
    std::fs::write(claim.as_path(), b"").expect("an empty claim a power loss left");
    match take_record_claim(record.as_path()).expect("a take over an unreadable claim") {
        RecordClaimTake::Took(held) => assert_eq!(held.path, claim),
        RecordClaimTake::HeldBy(pid) => panic!("an unreadable claim was read as live ({pid})"),
    }
    remove(root.as_path());
}

/// What:
///  A claim whose bytes cannot be read stays and its take is an error.
/// Why:
///  Only bytes that were read and name no owner are a dead claim;
///  removing a living finisher's unreadable claim would let two finishers work on one record.
#[test]
fn a_claim_whose_bytes_cannot_be_read_is_kept() {
    use std::os::unix::fs::PermissionsExt;
    if unsafe { libc::geteuid() } == 0 {
        eprintln!(
            "skipped: a file mode that refuses reads does not stop root, so this control proves nothing here"
        );
        return;
    }
    let root: PathBuf = fixture("merge-record-claim-read-error");
    let record: PathBuf = record_in(root.as_path(), "55555555-0000-4000-8000-000000000005.json");
    let claim: PathBuf = record_claim_path(record.as_path());
    let bytes: Vec<u8> = bytes_of(&live("66666666-0000-4000-8000-000000000006"));
    std::fs::write(claim.as_path(), bytes.as_slice()).expect("a living finisher's claim");
    std::fs::set_permissions(claim.as_path(), std::fs::Permissions::from_mode(0o000))
        .expect("a claim whose bytes cannot be read");
    let refused: RecoveryError = match take_record_claim(record.as_path()) {
        Ok(_) => panic!("a read error must keep the claim and report it"),
        Err(error) => error,
    };
    assert!(!refused.0.is_empty(), "the read error is named");
    assert!(claim.exists(), "the living finisher's claim stays");
    std::fs::set_permissions(claim.as_path(), std::fs::Permissions::from_mode(0o600))
        .expect("the claim is readable again");
    assert_eq!(
        std::fs::read(claim.as_path()).expect("the kept claim"),
        bytes,
        "the kept claim holds its bytes"
    );
    remove(root.as_path());
}

/// What:
///  A claim taken aside because its older bytes named no owner is put back when it names one.
/// Why:
///  Two commands that meet one empty claim:
///  the second must not delete the live claim the first just took.
#[test]
fn a_claim_taken_aside_is_put_back_when_it_names_an_owner() {
    let root: PathBuf = fixture("merge-record-claim-put-back");
    let record: PathBuf = record_in(root.as_path(), "77777777-0000-4000-8000-000000000007.json");
    let claim: PathBuf = record_claim_path(record.as_path());
    let owner = live("88888888-0000-4000-8000-000000000008");
    let bytes: Vec<u8> = bytes_of(&owner);
    std::fs::write(claim.as_path(), bytes.as_slice()).expect("the other finisher's claim");
    remove_a_claim_with_no_owner(claim.as_path())
        .expect("the claim is judged again after being taken aside");
    assert!(claim.exists(), "a claim that names an owner is put back");
    assert_eq!(
        std::fs::read(claim.as_path()).expect("the kept claim"),
        bytes,
        "the put-back claim holds its bytes"
    );
    remove(root.as_path());
}

/// What:
///  The sweep of claims without records leaves a claim whose bytes cannot be read and reports the error.
/// Why:
///  A read failure is no dead claim,
///  so no orphan claim beside it may be removed by it.
#[test]
fn the_sweep_keeps_a_recordless_claim_whose_bytes_cannot_be_read() {
    use std::os::unix::fs::PermissionsExt;
    if unsafe { libc::geteuid() } == 0 {
        eprintln!(
            "skipped: a file mode that refuses reads does not stop root, so this control proves nothing here"
        );
        return;
    }
    let root: PathBuf = fixture("merge-record-claim-sweep-read-error");
    let record: PathBuf = record_in(root.as_path(), "99999999-0000-4000-8000-000000000009.json");
    let orphan: PathBuf = record.with_extension("claim");
    let bytes: Vec<u8> = bytes_of(&gone("aaaaaaaa-0000-4000-8000-00000000000a"));
    std::fs::write(orphan.as_path(), bytes.as_slice()).expect("an orphan claim");
    std::fs::set_permissions(orphan.as_path(), std::fs::Permissions::from_mode(0o000))
        .expect("a claim whose bytes cannot be read");
    let refused: RecoveryError = match sweep_claims_without_records(root.join(".git").as_path()) {
        Ok(()) => panic!("the sweep must report the read error"),
        Err(error) => error,
    };
    assert!(!refused.0.is_empty(), "the read error is named");
    assert!(orphan.exists(), "the unreadable claim stays");
    std::fs::set_permissions(orphan.as_path(), std::fs::Permissions::from_mode(0o600))
        .expect("the claim is readable again");
    assert_eq!(
        std::fs::read(orphan.as_path()).expect("the kept claim"),
        bytes,
        "the kept claim holds its bytes"
    );
    remove(root.as_path());
}

/// What:
///  Two commands that meet one empty claim leave the first one's claim standing.
/// Why:
///  The second sets the empty claim aside,
///  and the first publishes its claim before the second looks at what it moved.
#[test]
fn two_commands_meeting_an_empty_claim_leave_the_taken_claim() {
    let root: PathBuf = fixture("merge-record-claim-empty-race");
    let record: PathBuf = record_in(root.as_path(), "bbbbbbbb-0000-4000-8000-00000000000b.json");
    let claim: PathBuf = record_claim_path(record.as_path());
    std::fs::write(claim.as_path(), b"").expect("an empty claim");
    let claim_for_hook: PathBuf = claim.clone();
    let owner_for_hook = live("cccccccc-0000-4000-8000-00000000000c");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::set(
        "claim-without-owner-seen",
        std::rc::Rc::new(move || {
            let _written = std::fs::write(
                claim_for_hook.as_path(),
                bytes_of(&owner_for_hook),
            );
        }),
    );
    let taken = take_record_claim(record.as_path());
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::clear();
    match taken.expect("the take") {
        RecordClaimTake::HeldBy(pid) => assert_eq!(
            pid,
            i64::from(std::process::id()),
            "the first command's claim was put back and read as held by it"
        ),
        RecordClaimTake::Took(_) => panic!("the second command took the first command's claim"),
    }
    assert!(claim.exists(), "the first command's claim stands");
    remove(root.as_path());
}
