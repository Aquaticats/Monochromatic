//! What:
//!  Controls of the settling-clone gather over records on disk and the package's scripted pool reads.
//! Why:
//!  The gather is where a record,
//!  a recorded notice and the pool's answers become the facts a line says.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(gatherSettlingClones(commonDir, later, () => reads).clones[0].why).toBe(recordedSentence);
//! ```

use super::{
    gather_settling_clones,
    how_long_ago_written,
    settling_record_of,
};
use super::super::clone_facts_gathering_tests::{
    ScriptedReads,
    reads_of_the_healthy_clone,
};
use super::super::clone_facts_reads::CloneFactsIdentity;
use super::super::clone_retention_checks::AccountingFacts;
use super::super::route_test_facts_clone::{
    accounting,
    healthy_clone,
};
use super::super::settling_clone_checks::{
    SettlingCloneFacts,
    SettlingClonesFacts,
};
use super::super::zfs_checks_reading::Reading;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    common_directory_in,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::settling_clone_notices::{
    record_settling_clone_notice,
    settling_clone_notices,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// The slot every fixture record is filed under.
const SLOT: &str = "one";

/// How long after the record's write the gather looks.
const LATER: Duration = Duration::from_secs(3 * 24 * 60 * 60);

/// The room the scripted pool answers for the origin snapshot.
const ORIGIN_BYTES: u64 = 8_800_000_000;

/// The room the scripted pool answers for the clone.
const CLONE_BYTES: u64 = 12_288;

/// One repository with one settling record.
struct Fixture {
    root: PathBuf,
    common: PathBuf,
    record: BindingRecord,
}

impl Fixture {
    fn new(
        name: &str,
        phase: Phase,
        worktree_stands: bool,
    ) -> Fixture {
        let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-fixtures")
            .join(format!("doctor-settling-{name}"));
        let _old = std::fs::remove_dir_all(root.as_path());
        let common: PathBuf = common_directory_in(root.as_path());
        let slot_path: PathBuf = root.join("worktrees").join(SLOT);
        if worktree_stands {
            std::fs::create_dir_all(slot_path.as_path()).expect("the slot folder");
        }
        let registration: PathBuf = common.join("worktrees").join(SLOT);
        let mut record: BindingRecord = record_naming(
            phase,
            slot_path.as_path(),
            registration.as_path(),
            Some(b"gitdir: ../.git/worktrees/one\n".to_vec()),
        );
        if phase == Phase::Settling {
            record.settle_reason = Some(SettleReason::Proof);
        }
        publish_under(common.as_path(), &record, SLOT);
        return Fixture {
            root,
            common,
            record,
        };
    }

    /// The scripted pool answering both rooms.
    fn pool(&self) -> ScriptedReads {
        let mut reads: ScriptedReads = reads_of_the_healthy_clone(&healthy_clone());
        reads.accounting = vec![
            answer(self.record.origin_snapshot.as_str(), ORIGIN_BYTES),
            answer(self.record.clone_dataset.as_str(), CLONE_BYTES),
        ];
        // The recorded name answers the record's own clone.
        reads.identity =
            self.identity_of_the_name(self.record.clone_guid.expect("the fixture records a GUID"));
        return reads;
    }

    /// What the recorded name answers when a dataset of this GUID stands at it.
    fn identity_of_the_name(
        &self,
        guid: DatasetGuid,
    ) -> Reading<CloneFactsIdentity> {
        return Reading::Read(CloneFactsIdentity {
            guid,
            createtxg: self
                .record
                .clone_createtxg
                .expect("the fixture records the clone group"),
        });
    }

    fn gather(
        &self,
        reads: ScriptedReads,
    ) -> SettlingClonesFacts {
        return gather_settling_clones(
            self.common.as_path(),
            SystemTime::now() + LATER,
            move || {
                return reads;
            },
        );
    }

    fn cleanup(&self) {
        let _removed: std::io::Result<()> = std::fs::remove_dir_all(self.root.as_path());
    }
}

/// One scripted accounting answer.
fn answer(
    object: &str,
    used: u64,
) -> (String, Reading<AccountingFacts>) {
    return (
        String::from(object),
        Reading::Read(accounting(object, used)),
    );
}

/// The one clone a gather answered.
fn only(facts: SettlingClonesFacts) -> SettlingCloneFacts {
    assert!(facts.unread.is_empty(), "{:?}", facts.unread);
    assert_eq!(facts.clones.len(), 1, "{:?}", facts.clones);
    return facts.clones.into_iter().next().expect("one clone");
}

/// A sentence that names this record's clone and GUID,
/// as the notice's words do.
fn sentence_of(record: &BindingRecord) -> String {
    return format!(
        "the commit service could not prove that the clone `{}` (GUID {}) holds nothing",
        record.clone_dataset,
        record
            .clone_guid
            .expect("the fixture records a GUID")
            .file_name()
    );
}

/// The notice's sentence on disk for one clone,
/// said or not.
fn record_notice(
    common: &Path,
    record: &BindingRecord,
    sentence: &str,
) {
    record_settling_clone_notice(common, SLOT, record, sentence).expect("the notice is recorded");
}

#[test]
fn the_recorded_sentence_and_both_rooms_are_gathered() {
    let fixture: Fixture = Fixture::new("sentence", Phase::Settling, false);
    let sentence: String = sentence_of(&fixture.record);
    record_notice(fixture.common.as_path(), &fixture.record, sentence.as_str());
    let clone: SettlingCloneFacts = only(fixture.gather(fixture.pool()));
    assert_eq!(clone.why, sentence);
    let what_to_do: String = clone
        .what_to_do
        .expect("the ways forward as they stand now");
    assert!(what_to_do.contains("&& zfs destroy -r -- "), "{what_to_do}");
    assert_eq!(clone.reason, "proof");
    assert_eq!(clone.origin_room, Ok(ORIGIN_BYTES));
    assert_eq!(clone.clone_room, Ok(CLONE_BYTES));
    assert!(
        clone.settled_for >= LATER - Duration::from_secs(60),
        "{:?}",
        clone.settled_for
    );
    assert_eq!(
        settling_clone_notices(fixture.common.as_path()).len(),
        1,
        "the gather takes no notice"
    );
    fixture.cleanup();
}

#[test]
fn a_shown_notice_still_says_why_and_a_later_pass_updates_it_without_a_second_notice() {
    let fixture: Fixture = Fixture::new("shown", Phase::Settling, false);
    record_notice(
        fixture.common.as_path(),
        &fixture.record,
        sentence_of(&fixture.record).as_str(),
    );
    let mut said: Vec<u8> = Vec::new();
    for notice in settling_clone_notices(fixture.common.as_path()) {
        notice.show(&mut said).expect("the notice is shown");
    }
    assert_eq!(
        only(fixture.gather(fixture.pool())).why,
        sentence_of(&fixture.record)
    );
    let later: String = format!("{} any more", sentence_of(&fixture.record));
    record_notice(fixture.common.as_path(), &fixture.record, later.as_str());
    assert!(settling_clone_notices(fixture.common.as_path()).is_empty());
    assert_eq!(only(fixture.gather(fixture.pool())).why, later);
    fixture.cleanup();
}

#[test]
fn a_sentence_about_an_earlier_clone_of_the_slot_is_not_said() {
    let fixture: Fixture = Fixture::new("earlier", Phase::Settling, false);
    let mut earlier: BindingRecord = fixture.record.clone();
    earlier.clone_guid = Some(DatasetGuid::parse("1111111111111111111").expect("a canonical GUID"));
    record_notice(
        fixture.common.as_path(),
        &earlier,
        "the earlier clone was left",
    );
    let clone: SettlingCloneFacts = only(fixture.gather(fixture.pool()));
    assert!(
        clone.why.contains("has recorded no reason"),
        "{}",
        clone.why
    );
    let what_to_do: String = clone.what_to_do.expect("a next step");
    assert!(
        what_to_do.starts_with("commit in this repository"),
        "{what_to_do}"
    );
    assert!(what_to_do.contains("zfs destroy -r -- "), "{what_to_do}");
    assert!(
        what_to_do.contains("then commit in this repository"),
        "{what_to_do}"
    );
    fixture.cleanup();
}

#[test]
fn a_sentence_of_a_proof_settle_is_not_said_once_the_binding_settles_for_another_reason() {
    let fixture: Fixture = Fixture::new("other-reason", Phase::Settling, false);
    record_notice(
        fixture.common.as_path(),
        &fixture.record,
        "the proof was refused",
    );
    let mut moved_on: BindingRecord = fixture.record.clone();
    moved_on.settle_reason = Some(SettleReason::Enospc);
    publish_under(fixture.common.as_path(), &moved_on, SLOT);
    let clone: SettlingCloneFacts = only(fixture.gather(fixture.pool()));
    assert_eq!(clone.reason, "enospc");
    assert!(
        !clone.why.contains("the proof was refused"),
        "{}",
        clone.why
    );
    fixture.cleanup();
}

#[test]
fn a_standing_worktree_is_said_and_the_next_step_is_the_commands_own() {
    let fixture: Fixture = Fixture::new("stands", Phase::Settling, true);
    let clone: SettlingCloneFacts = only(fixture.gather(fixture.pool()));
    assert!(
        clone.why.starts_with("the worktree still stands"),
        "{}",
        clone.why
    );
    let what_to_do: String = clone.what_to_do.expect("a next step");
    assert_eq!(what_to_do, "run the add again at `one`");
    fixture.cleanup();
}

#[test]
fn a_pool_that_cannot_be_asked_leaves_the_clone_listed_without_its_room() {
    let fixture: Fixture = Fixture::new("no-pool", Phase::Settling, false);
    let mut reads: ScriptedReads = fixture.pool();
    reads.accounting = Vec::new();
    let clone: SettlingCloneFacts = only(fixture.gather(reads));
    assert!(clone.origin_room.is_err(), "{:?}", clone.origin_room);
    assert!(clone.clone_room.is_err(), "{:?}", clone.clone_room);
    fixture.cleanup();
}

#[test]
fn a_repository_with_nothing_settling_opens_no_pool() {
    let fixture: Fixture = Fixture::new("filled", Phase::Filled, false);
    let facts: SettlingClonesFacts = gather_settling_clones(
        fixture.common.as_path(),
        SystemTime::now() + LATER,
        || -> ScriptedReads { panic!("the pool was opened") },
    );
    assert_eq!(facts, SettlingClonesFacts::default());
    fixture.cleanup();
}

#[test]
fn a_record_that_cannot_be_read_is_reported() {
    let fixture: Fixture = Fixture::new("broken", Phase::Filled, false);
    let home: PathBuf = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(
        fixture.common.as_path(),
    );
    let name: String = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::binding_name(SLOT);
    std::fs::write(home.join(name), b"not a record\n").expect("the broken record");
    let facts: SettlingClonesFacts = fixture.gather(fixture.pool());
    assert_eq!(facts.unread.len(), 1, "{facts:?}");
    fixture.cleanup();
}

/// What:
///     A kept sentence that advised a destroy is not repeated once the name answers another dataset.
/// Why:
///     The facts change after the service wrote its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a kept destroy advice is not quoted once stale', () => {});
/// ```
#[test]
fn a_kept_sentences_destroy_is_not_quoted_once_the_name_answers_another_dataset() {
    let fixture: Fixture = Fixture::new("stale", Phase::Settling, false);
    let kept: String = format!(
        "{}. Ways forward: run `zfs destroy -r -- {}`",
        sentence_of(&fixture.record),
        fixture.record.clone_dataset
    );
    record_notice(fixture.common.as_path(), &fixture.record, kept.as_str());
    let mut reads: ScriptedReads = fixture.pool();
    reads.identity = fixture
        .identity_of_the_name(DatasetGuid::parse("1111111111111111111").expect("a canonical GUID"));
    let clone: SettlingCloneFacts = only(fixture.gather(reads));
    assert!(!clone.why.contains("zfs destroy"), "{}", clone.why);
    let what_to_do: String = clone.what_to_do.expect("a next step");
    assert!(!what_to_do.contains("zfs destroy"), "{what_to_do}");
    assert!(what_to_do.contains("1111111111111111111"), "{what_to_do}");
    fixture.cleanup();
}

#[test]
fn without_a_notice_a_name_that_cannot_be_read_names_no_destroy() {
    let fixture: Fixture = Fixture::new("unread-name", Phase::Settling, false);
    let mut reads: ScriptedReads = fixture.pool();
    reads.identity = Reading::Unreadable {
        why: String::from("the device did not open"),
    };
    let clone: SettlingCloneFacts = only(fixture.gather(reads));
    let what_to_do: String = clone.what_to_do.expect("a next step");
    assert!(!what_to_do.contains("zfs destroy"), "{what_to_do}");
    assert!(
        what_to_do.contains("the device did not open"),
        "{what_to_do}"
    );
    fixture.cleanup();
}

#[test]
fn a_binding_that_disappeared_since_it_was_listed_is_settled_and_not_unread() {
    let fixture: Fixture = Fixture::new("disappeared", Phase::Settling, false);
    let home: PathBuf = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder(
        fixture.common.as_path(),
    );
    let read = settling_record_of(home.as_path(), "gone-since-listed", SystemTime::now());
    assert!(matches!(read, Ok(None)), "{:?}", read.err());
    let looked = how_long_ago_written(home.join("gone-since-read").as_path(), SystemTime::now());
    assert!(matches!(looked, Ok(None)), "{looked:?}");
    fixture.cleanup();
}
