//! Controls for the record of what a new copy counted as written,
//!  and for the one question a settle puts to the pool.
//!  The pool is a stand-in that answers a number a control states;
//!  the live pool's answers are the guest controls' of `binary_zfs_add_guest_tests.rs`.

use super::super::add_proof_shown_untouched::the_copy_holds_what_it_was_made_with;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_clone_written_record::{
    ReadsWrittenSpace,
    record_the_written_space_of_a_new_clone,
    when_the_copy_was_made,
    written_space_when_made,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_when_a_clone_was_made::{
    When,
    read_when_now,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    clear_other_adds_records,
    clone_written_name,
    remove_capture,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    DatasetGuid,
    RequestNonce,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::record_naming;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::{
    Path,
    PathBuf,
};

/// A pool that answers what a control states.
struct APool(Result<u64, String>);

impl ReadsWrittenSpace for APool {
    fn written_after_a_sync(
        &self,
        _pool: &str,
        _clone: &str,
        _snapshot: &str,
    ) -> Result<u64, String> {
        return self.0.clone();
    }

    fn written_after_the_clone_request(
        &self,
        _clone: &str,
        _snapshot: &str,
    ) -> Result<u64, String> {
        return self.0.clone();
    }
}

/// A pool that refuses to sync while a new copy's space is recorded.
struct ACloneMadePool;

impl ReadsWrittenSpace for ACloneMadePool {
    fn written_after_a_sync(
        &self,
        _pool: &str,
        _clone: &str,
        _snapshot: &str,
    ) -> Result<u64, String> {
        panic!("the record of a newly made clone must not sync the pool");
    }

    fn written_after_the_clone_request(
        &self,
        _clone: &str,
        _snapshot: &str,
    ) -> Result<u64, String> {
        return Ok(8192);
    }
}

/// The record of one add whose copy stands.
fn a_record() -> BindingRecord {
    return record_naming(
        Phase::Cloned,
        Path::new("/fixture/worktrees/one"),
        Path::new("/fixture/.git/worktrees/one"),
        Some(b"gitdir: /fixture/.git/worktrees/one\n".to_vec()),
    );
}

/// The value reads back for the same add and copy,
/// and for nothing else:
/// another add,
/// another copy of the same name,
/// a damaged record and no record all answer nothing,
/// so the frozen proof decides.
#[test]
fn the_written_space_of_a_new_copy_reads_back_only_for_that_copy() {
    let home: PathBuf = fixture("untouched-clone-record");
    let record: BindingRecord = a_record();
    assert_eq!(
        written_space_when_made(home.as_path(), "one", &record),
        None
    );
    record_the_written_space_of_a_new_clone(&APool(Ok(8192)), home.as_path(), "one", &record)
        .expect("the record is written");
    assert_eq!(
        written_space_when_made(home.as_path(), "one", &record),
        Some(8192)
    );
    let mut another_add: BindingRecord = record.clone();
    another_add.nonce = RequestNonce::fresh().expect("a nonce");
    assert_eq!(
        written_space_when_made(home.as_path(), "one", &another_add),
        None
    );
    let mut another_copy: BindingRecord = record.clone();
    another_copy.clone_guid = Some(DatasetGuid::parse("777").expect("a canonical GUID"));
    assert_eq!(
        written_space_when_made(home.as_path(), "one", &another_copy),
        None
    );
    let mut made_later: BindingRecord = record.clone();
    made_later.clone_createtxg = Some(121_295);
    assert_eq!(
        written_space_when_made(home.as_path(), "one", &made_later),
        None
    );
    let path: PathBuf = home.join(clone_written_name("one"));
    let text: String = std::fs::read_to_string(path.as_path()).expect("the record reads");
    // A record cut short must not read as a smaller number.
    for cut in [&text[..text.len() - 2], &text[..text.len() / 2], ""] {
        std::fs::write(path.as_path(), cut).expect("the damaged record");
        assert_eq!(
            written_space_when_made(home.as_path(), "one", &record),
            None
        );
    }
    remove(home.as_path());
}

/// The record of a new copy reads its space right after the clone request,
/// without syncing the pool.
#[test]
fn the_record_of_a_new_copy_reads_the_space_without_a_sync() {
    let home: PathBuf = fixture("untouched-clone-no-sync");
    let record: BindingRecord = a_record();
    record_the_written_space_of_a_new_clone(&ACloneMadePool, home.as_path(), "one", &record)
        .expect("the record is written without a pool sync");
    assert_eq!(
        written_space_when_made(home.as_path(), "one", &record),
        Some(8192)
    );
    remove(home.as_path());
}

/// The record holds when the copy was made,
/// and one an earlier release wrote,
/// which ends at the written space,
/// says nothing about that.
#[test]
fn the_record_says_when_the_copy_was_made_and_an_earlier_record_does_not() {
    let home: PathBuf = fixture("untouched-clone-when");
    let record: BindingRecord = a_record();
    let before: When = read_when_now().expect("the clocks answer");
    record_the_written_space_of_a_new_clone(&APool(Ok(8192)), home.as_path(), "one", &record)
        .expect("the record is written");
    let made: When =
        when_the_copy_was_made(home.as_path(), "one", &record).expect("the record says when");
    assert_eq!(made.boot, before.boot);
    assert!(made.realtime >= before.realtime && made.since_boot >= before.since_boot);
    let path: PathBuf = home.join(clone_written_name("one"));
    let text: String = std::fs::read_to_string(path.as_path()).expect("the record reads");
    let earlier: &str = &text[..text.find("boot=").expect("the boot line")];
    std::fs::write(path.as_path(), earlier).expect("the earlier release's record");
    assert_eq!(
        written_space_when_made(home.as_path(), "one", &record),
        Some(8192)
    );
    assert_eq!(when_the_copy_was_made(home.as_path(), "one", &record), None);
    remove(home.as_path());
}

/// A pool that cannot answer leaves no record behind.
#[test]
fn a_pool_that_cannot_answer_records_nothing() {
    let home: PathBuf = fixture("untouched-clone-no-answer");
    let refused: Result<(), String> = record_the_written_space_of_a_new_clone(
        &APool(Err(String::from("the pool is gone"))),
        home.as_path(),
        "one",
        &a_record(),
    );
    assert_eq!(refused, Err(String::from("the pool is gone")));
    assert!(!home.join(clone_written_name("one")).exists());
    remove(home.as_path());
}

/// Only the very same value answers that nobody wrote.
#[test]
fn only_the_same_written_space_proves_a_copy_untouched() {
    let record: BindingRecord = a_record();
    let holds = |answer: Result<u64, String>| -> bool {
        return the_copy_holds_what_it_was_made_with(&APool(answer), "one", &record, 8192);
    };
    assert!(holds(Ok(8192)));
    assert!(!holds(Ok(151_552)));
    assert!(!holds(Ok(0)));
    assert!(!holds(Err(String::from("the pool is gone"))));
}

/// The record goes with the capture when an add ends,
/// and an add that takes the slot clears another add's and keeps its own.
#[test]
fn the_record_goes_with_the_adds_other_records() {
    let home: PathBuf = fixture("untouched-clone-removal");
    let record: BindingRecord = a_record();
    let path: PathBuf = home.join(clone_written_name("one"));
    record_the_written_space_of_a_new_clone(&APool(Ok(8192)), home.as_path(), "one", &record)
        .expect("the record is written");
    clear_other_adds_records(home.as_path(), "one", &record.nonce).expect("its own stays");
    assert!(path.exists());
    clear_other_adds_records(
        home.as_path(),
        "one",
        &RequestNonce::fresh().expect("a nonce"),
    )
    .expect("another add's goes");
    assert!(!path.exists());
    record_the_written_space_of_a_new_clone(&APool(Ok(8192)), home.as_path(), "one", &record)
        .expect("the record is written");
    remove_capture(home.as_path(), "one");
    assert!(!path.exists());
    remove(home.as_path());
}

/// A read that could not show the mounted copy untouched after a command asked the try to let go
/// answers that word alone instead of going on to the comparison.
#[test]
fn a_copy_not_shown_untouched_while_the_try_lets_go_answers_the_word() {
    use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
        GAVE_WAY,
        ask_to_give_way,
        give_way_if_asked,
        watch_for_the_word,
    };
    let home: PathBuf = fixture("untouched-word-bare");
    watch_for_the_word(Some((home.as_path(), "topic")));
    ask_to_give_way(home.as_path(), "topic").expect("the word writes");
    assert_eq!(give_way_if_asked(), Err(String::from(GAVE_WAY)));
    let reason: String = String::from(GAVE_WAY);
    let answered: String = match super::a_changed_copy_not_shown(
        reason.clone(),
        "topic",
        super::EveryEntry::MayBeRead,
    ) {
        Ok(_) => String::from("the try went on instead of answering the word"),
        Err(refusal) => refusal.message,
    };
    watch_for_the_word(Some((home.as_path(), "topic")));
    watch_for_the_word(None);
    assert_eq!(
        answered, reason,
        "the word stands alone when the mounted copy is not shown untouched"
    );
    remove(home.as_path());
}
