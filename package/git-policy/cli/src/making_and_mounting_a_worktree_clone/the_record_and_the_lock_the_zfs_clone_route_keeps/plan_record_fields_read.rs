//! What:
//!  The fields one plan's text records for the add's stop,
//!  and whether its bytes name the clone this add would fill.
//! Why:
//!  The add's plan reader answers the fields the stop reads from the bytes already proved to begin with the route's plan header,
//!  and the field grammar and the two questions over one plan's text stand together here.
//!  The folder listing stays in `plan_folder_read.rs` and the open-file read stays in `plan_file_read.rs`,
//!  so each part of the reader has one role.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fields = readThePlanFields(bytes); const named = namesTheClone(bytes, guid, dataset);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::add_state_commands::PlanHeadWord;

/// The field a plan records the clone's own GUID in.
const CLONE_GUID_FIELD: &str = "cloneGuid=";

/// The field a plan records the clone's dataset name in.
const CLONE_DATASET_FIELD: &str = "cloneDataset=";

/// The two fields a plan may name the clone by.
const CLONE_FIELDS: &[&str] = &[CLONE_GUID_FIELD, CLONE_DATASET_FIELD];

/// The field a plan records the state of its own head destroy in.
const HEAD_FIELD: &str = "head=";

/// The field a plan records the nonce of the unmount request it verified.
const UNMOUNT_NONCE_FIELD: &str = "unmountNonce=";

/// The field one snapshot attempt line begins with.
const ATTEMPT_FIELD: &str = "tuple=";

/// The outcome word a plan's first write records for every snapshot it planned.
/// A plan whose every attempt line holds it witnesses nothing destroyed,
/// which is the state the cancel command is named beside
/// (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
/// `V24`).
const PLANNED_OUTCOME: &str = "planned";

/// How many whitespace-separated words of an attempt line come before its outcome:
/// `tuple=<kind>` then the attempt number,
/// so the outcome is the third word.
const ATTEMPT_WORDS_BEFORE_THE_OUTCOME: usize = 2;

/// What:
///  The parts of one plan's record the add's stop reads.
/// Why:
///  The plan reader turns these fields into its public answer,
///  and the parser hands the whole record or the sentence that refused it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePlansRecordedFields = { cloneDataset: string; cloneGuid: string; head: PlanHeadWord; everyTuplePlanned: boolean; unmountNonce: string };
/// ```
pub(super) struct ThePlansRecordedFields {
    /// The clone's dataset name as the plan records it,
    /// which is the name the pool's copy would answer under.
    pub(super) clone_dataset: String,
    /// The clone's own GUID as the plan records it,
    /// which is the identity a child of the container carries.
    pub(super) clone_guid: DatasetGuid,
    /// The plan's head word,
    /// which is the state of the clone's own destroy.
    pub(super) head: PlanHeadWord,
    /// Whether every attempt line the plan holds still says `planned`,
    /// so the plan witnesses nothing destroyed.
    pub(super) every_tuple_planned: bool,
    /// The nonce of the unmount request the plan's removal verified.
    pub(super) unmount_nonce: String,
}

/// Whether one plan's bytes name this clone,
/// looking only at the two fields a plan may carry it in.
pub(super) fn names_the_clone(
    bytes: &[u8],
    clone_guid: Option<DatasetGuid>,
    clone_dataset: &str,
) -> bool {
    let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(bytes);
    for line in text.lines() {
        for &field in CLONE_FIELDS {
            let Some(found) = line.strip_prefix(field) else {
                continue;
            };
            let trimmed: &str = found.trim();
            if field == CLONE_DATASET_FIELD && trimmed == clone_dataset {
                return true;
            }
            if field == CLONE_GUID_FIELD
                && let Some(guid) = clone_guid
                && trimmed == guid.file_name()
            {
                return true;
            }
        }
    }
    return false;
}

/// What:
///  The parts of one plan's record the add's stop reads,
///  from the bytes already proved to begin with the route's plan header.
/// Why:
///  The command a standing plan leaves the person follows from these four values alone,
///  so the parse stops at them and refuses the lines it cannot read,
///  because a plan this add cannot read is one nothing proves harmless.
///
/// # Errors
/// The sentence naming the field or the line that refused the plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = readThePlanFields(bytes); // throws the sentence for a field it cannot read
/// ```
pub(super) fn read_the_plan_fields(bytes: &[u8]) -> Result<ThePlansRecordedFields, String> {
    let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(bytes);
    let mut recorded_dataset: Option<String> = None;
    let mut recorded_guid: Option<DatasetGuid> = None;
    let mut recorded_head: Option<PlanHeadWord> = None;
    let mut recorded_unmount_nonce: Option<String> = None;
    let mut every_tuple_planned: bool = true;
    for line in text.lines() {
        if let Some(found) = line.strip_prefix(CLONE_DATASET_FIELD) {
            recorded_dataset = Some(String::from(found.trim()));
            continue;
        }
        if let Some(found) = line.strip_prefix(CLONE_GUID_FIELD) {
            let word: &str = found.trim();
            let guid: DatasetGuid = match DatasetGuid::parse(word) {
                Ok(guid) => guid,
                Err(refusal) => {
                    return Err(format!(
                        "its `cloneGuid=` line does not hold a canonical dataset GUID ({refusal:?})"
                    ));
                }
            };
            recorded_guid = Some(guid);
            continue;
        }
        if let Some(found) = line.strip_prefix(HEAD_FIELD) {
            let word: &str = found.trim();
            let Some(parsed) = PlanHeadWord::parse(word) else {
                return Err(format!(
                    "its `head=` line holds `{word}`, which is not one of the five words the plan design's grammar allows"
                ));
            };
            recorded_head = Some(parsed);
            continue;
        }
        if let Some(found) = line.strip_prefix(UNMOUNT_NONCE_FIELD) {
            recorded_unmount_nonce = Some(String::from(found.trim()));
            continue;
        }
        if line.starts_with(ATTEMPT_FIELD) && !says_planned(line) {
            every_tuple_planned = false;
        }
    }
    let Some(clone_dataset) = recorded_dataset else {
        return Err(String::from(
            "it carries no `cloneDataset=` line, so this add cannot tell which clone's record it is",
        ));
    };
    let Some(clone_guid) = recorded_guid else {
        return Err(String::from(
            "it carries no `cloneGuid=` line, so nothing proves which clone's absence the pool would be asked about",
        ));
    };
    let Some(head) = recorded_head else {
        return Err(String::from(
            "it carries no `head=` line, so this add cannot tell which command the plan's head gives",
        ));
    };
    let Some(unmount_nonce) = recorded_unmount_nonce else {
        return Err(String::from(
            "it carries no `unmountNonce=` line, so nothing proves which unmount request its plan belongs to",
        ));
    };
    return Ok(ThePlansRecordedFields {
        clone_dataset,
        clone_guid,
        head,
        every_tuple_planned,
        unmount_nonce,
    });
}

/// Whether one attempt line records the `planned` outcome,
/// which is where the outcome word sits after the tuple's kind and number.
/// A line with too few words holds no outcome this reader can find,
/// and it is answered as one that is not `planned`:
/// the cancel command is then not named beside the plan,
/// which leaves out a command rather than naming one that may destroy.
fn says_planned(line: &str) -> bool {
    let mut words = line.split_ascii_whitespace();
    for _ in 0..ATTEMPT_WORDS_BEFORE_THE_OUTCOME {
        let Some(_word) = words.next() else {
            return false;
        };
    }
    return words.next() == Some(PLANNED_OUTCOME);
}
