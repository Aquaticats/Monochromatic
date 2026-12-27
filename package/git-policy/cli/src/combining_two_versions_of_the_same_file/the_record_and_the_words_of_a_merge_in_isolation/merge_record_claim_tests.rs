//! Controls for the claim on one merge record.

use super::*;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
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
        encode_transaction_owner(&gone("33333333-0000-4000-8000-000000000003")),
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
