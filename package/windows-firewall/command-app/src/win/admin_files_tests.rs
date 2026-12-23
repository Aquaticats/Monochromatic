//! What:
//!     Windows controls for the files wfwc once kept directly in ProgramData:
//!     the kept decisions and the unfinished-removal mark.
//! Why:
//!     Every ordinary user may create files directly in ProgramData and stays their owner,
//!     so nothing wfwc does with an administrator's rights may believe them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Tests run on a throwaway Windows machine with raised rights.
//! ```

/// What:
///     `Path` and `PathBuf` name the old ProgramData file locations as borrowed and owned values.
/// Why:
///     The controls create attack files and check whether wfwc touched them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `Action, Expiry, Rule, Target, WindowsPath` build the stored decision the controls try to plant.
/// Why:
///     A planted decision must have the exact stored shape wfwc reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Rule, Target, WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Rule,
    Target,
    WindowsPath,
};

/// What:
///     `kept_answers::{ read_kept_answers, write_kept_answers }` are the kept-decision readers and writers.
/// Why:
///     The controls prove that a planted file cannot decide what setup adopts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKeptAnswers, writeKeptAnswers } from './kept_answers';
/// ```
use crate::win::kept_answers::{
    read_kept_answers,
    write_kept_answers,
};

/// What:
///     `uninstall_marker::{ RemovalSnapshot, clear_removal_marker, is_removal_pending, mark_removal_started, read_removal_snapshot, write_removal_snapshot }`
///     are the unfinished-removal marker and count snapshot functions.
/// Why:
///     The controls show that an ordinary user's old marker cannot stop wfwc
///     and that a real marker and snapshot still round-trip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RemovalSnapshot, clearRemovalMarker, isRemovalPending, markRemovalStarted, readRemovalSnapshot, writeRemovalSnapshot } from './uninstall_marker';
/// ```
use crate::win::uninstall_marker::{
    RemovalSnapshot,
    clear_removal_marker,
    is_removal_pending,
    mark_removal_started,
    read_removal_snapshot,
    write_removal_snapshot,
};

/// What:
///     `PLANTED_KEPT_ANSWERS` is a path directly in ProgramData where a believing wfwc would look for kept decisions.
/// Why:
///     An ordinary user could have written this path before wfwc ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_KEPT_ANSWERS = 'C:\\ProgramData\\wfwc-kept-answers.json';
/// ```
const PLANTED_KEPT_ANSWERS: &str = r"C:\ProgramData\wfwc-kept-answers.json";
/// What:
///     `PLANTED_KEPT_ANSWERS_NEW` is the temporary path beside it that a careless writer would use.
/// Why:
///     A file of another user at this path kept that user as its owner when removal wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_KEPT_ANSWERS_NEW = 'C:\\ProgramData\\wfwc-kept-answers.json.new';
/// ```
const PLANTED_KEPT_ANSWERS_NEW: &str = r"C:\ProgramData\wfwc-kept-answers.json.new";
/// What:
///     `PLANTED_MARKER` is a path directly in ProgramData where a believing wfwc would look for an unfinished removal.
/// Why:
///     An ordinary user could have stopped wfwc for everyone with an empty file there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_MARKER = 'C:\\ProgramData\\wfwc-uninstall-in-progress';
/// ```
const PLANTED_MARKER: &str = r"C:\ProgramData\wfwc-uninstall-in-progress";
/// What:
///     `PLANTED_SNAPSHOT` is a path directly in ProgramData where a believing wfwc would look for the removal counts.
/// Why:
///     An ordinary user could have fed made-up numbers to an administrator at removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLANTED_SNAPSHOT = 'C:\\ProgramData\\wfwc-uninstall-state.json';
/// ```
const PLANTED_SNAPSHOT: &str = r"C:\ProgramData\wfwc-uninstall-state.json";

/// What:
///     `planted_rule` builds one lasting allow decision for a harmless Windows program.
/// Why:
///     It is the exact shape an ordinary user would try to get into Windows Firewall.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plantedRule(): Rule
/// ```
fn planted_rule() -> Rule {
    return Rule::new(
        "planted",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Windows\System32\notepad.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
}

/// What:
///     `planted_kept_answers_json` encodes one decision as wfwc stores kept decisions.
/// Why:
///     The attack file must be valid,
///     so that only the place it lies in speaks against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plantedKeptAnswersJson(rule: Rule): string
/// ```
fn planted_kept_answers_json(rule: &Rule) -> String {
    // `format` builds the versioned wrapper around the serialized decision.
    let decision: String = serde_json::to_string(rule).expect("serialize planted rule");
    return format!("{{\"version\":1,\"answers\":[{decision}]}}");
}

/// What:
///     `remove_if_present` deletes one test file when it exists.
/// Why:
///     A control leaves no attack file behind on the throwaway machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeIfPresent(path: Path): void
/// ```
fn remove_if_present(path: &Path) {
    // `remove_file` returns NotFound when the file is already gone, which is fine in cleanup.
    let _ = std::fs::remove_file(path);
}

/// What:
///     `planted_kept_answers_file_is_not_believed` proves an ordinary user's kept-answers file decides nothing.
/// Why:
///     Whoever believed it would put its decision into the firewall with an administrator's rights.
fn planted_kept_answers_file_is_not_believed() {
    let planted: PathBuf = PathBuf::from(PLANTED_KEPT_ANSWERS);
    let rule: Rule = planted_rule();
    // `write` plants the attack file as an ordinary user could directly in ProgramData.
    std::fs::write(
        planted.as_path(),
        planted_kept_answers_json(&rule).as_bytes(),
    )
    .expect("plant made-up kept answers");
    let answers: Vec<Rule> = read_kept_answers();
    remove_if_present(planted.as_path());
    assert!(
        answers.is_empty(),
        "a kept-answers file written directly in ProgramData must not be believed, got {answers:?}"
    );
}

/// What:
///     `writing_kept_answers_lets_no_other_users_file_stay_the_owner` proves storage moved out of ProgramData.
/// Why:
///     A file that lies there already keeps its owner when it is written to,
///     so the owner could change the decisions afterwards.
fn writing_kept_answers_lets_no_other_users_file_stay_the_owner() {
    let planted: PathBuf = PathBuf::from(PLANTED_KEPT_ANSWERS);
    let planted_new: PathBuf = PathBuf::from(PLANTED_KEPT_ANSWERS_NEW);
    remove_if_present(planted.as_path());
    remove_if_present(planted_new.as_path());
    // `write` creates a file at the temporary path with another user's sentinel content.
    std::fs::write(planted_new.as_path(), b"other-user-file").expect("plant temporary file");
    let rule: Rule = planted_rule();
    write_kept_answers(std::slice::from_ref(&rule)).expect("write kept answers");
    let answers: Vec<Rule> = read_kept_answers();
    let leftover: Vec<u8> =
        std::fs::read(planted_new.as_path()).expect("the other user's file must stay at its path");
    let old_file_exists: bool = planted.exists();
    remove_if_present(planted_new.as_path());
    remove_if_present(planted.as_path());
    let _ = write_kept_answers(&[]);
    assert_eq!(answers, vec![rule], "kept answers must still come back");
    assert_eq!(
        leftover, b"other-user-file",
        "a file of another user in ProgramData must stay untouched"
    );
    assert!(
        !old_file_exists,
        "writing kept answers must not create a file directly in ProgramData"
    );
}

/// What:
///     `planted_and_own_kept_answers_file` runs both checks about the kept decisions one after the other.
/// Why:
///     Both use the same file directly in ProgramData,
///     the one that must not be believed,
///     so at the same time one would find what the other one planted.
#[test]
fn planted_and_own_kept_answers_file() {
    planted_kept_answers_file_is_not_believed();
    writing_kept_answers_lets_no_other_users_file_stay_the_owner();
}

/// What:
///     `planted_removal_marker_and_snapshot_are_ignored` proves an ordinary user's files cannot mark a removal.
/// Why:
///     An empty file must not stop wfwc for everyone,
///     and made-up counts must not reach an administrator.
fn planted_removal_marker_and_snapshot_are_ignored() {
    let marker: PathBuf = PathBuf::from(PLANTED_MARKER);
    let snapshot: PathBuf = PathBuf::from(PLANTED_SNAPSHOT);
    // `write` creates the empty marker exactly as an ordinary user could.
    std::fs::write(marker.as_path(), b"").expect("plant made-up marker");
    // `write` creates made-up counts where a believing wfwc would look.
    std::fs::write(
        snapshot.as_path(),
        br#"{"decisions":99,"ending":88,"outbound_blocked":true}"#,
    )
    .expect("plant made-up snapshot");
    let pending: bool = is_removal_pending();
    let read_back: Option<RemovalSnapshot> = read_removal_snapshot();
    remove_if_present(marker.as_path());
    remove_if_present(snapshot.as_path());
    assert!(
        !pending,
        "an unfinished-removal marker written directly in ProgramData must be ignored"
    );
    assert!(
        read_back.is_none(),
        "removal counts written directly in ProgramData must be ignored, got {read_back:?}"
    );
}

/// What:
///     `recording_marker_uses_the_protected_registry_key` proves setup's audit note is not a file users can plant.
/// Why:
///     A planted recording-was-on-before-setup file could make removal switch off Windows' audit policy.
#[test]
fn recording_marker_uses_the_protected_registry_key() {
    let _ = crate::win::admin_store::delete_value(crate::win::admin_store::RECORDING_MARKER_VALUE);
    crate::win::admin_store::delete_key_when_empty().expect("clean key");
    crate::win::uninstall_recording::remember_recording_before_setup();
    let stored: Option<String> =
        crate::win::admin_store::read_string_value(crate::win::admin_store::RECORDING_MARKER_VALUE);
    let _ = crate::win::uninstall_recording::restore_recording_after_removal();
    let key_after: bool = crate::win::admin_store::key_exists();
    assert!(
        stored.is_some(),
        "the recording note must be in the protected key"
    );
    assert!(
        !key_after,
        "the key must be gone after its last value is removed"
    );
}

/// What:
///     `empty_store_key_is_deleted` proves removing all kept decisions leaves no wfwc registry key.
/// Why:
///     Removing wfwc completely leaves nothing of wfwc behind,
///     that registry place included.
#[test]
fn empty_store_key_is_deleted() {
    let rule: Rule = planted_rule();
    write_kept_answers(std::slice::from_ref(&rule)).expect("write kept answers");
    let present: bool = crate::win::admin_store::key_exists();
    write_kept_answers(&[]).expect("clear kept answers");
    let after: bool = crate::win::admin_store::key_exists();
    assert!(present, "kept decisions must live in the wfwc registry key");
    assert!(!after, "an empty wfwc registry key must be deleted");
}

/// What:
///     `removal_marker_and_snapshot_round_trip_without_program_data_files` proves a real cut-off removal still finishes.
/// Why:
///     The marker and counts must work for an administrator while no file of wfwc sits in ProgramData.
fn removal_marker_and_snapshot_round_trip_without_program_data_files() {
    let planted_marker: PathBuf = PathBuf::from(PLANTED_MARKER);
    let planted_snapshot: PathBuf = PathBuf::from(PLANTED_SNAPSHOT);
    let _ = clear_removal_marker();
    mark_removal_started().expect("mark removal started");
    let pending: bool = is_removal_pending();
    let marker_file_exists: bool = planted_marker.exists();
    let snapshot: RemovalSnapshot = RemovalSnapshot {
        decisions: 4,
        ending: 2,
        outbound_blocked: true,
        ..RemovalSnapshot::default()
    };
    write_removal_snapshot(snapshot);
    let read_back: Option<RemovalSnapshot> = read_removal_snapshot();
    let snapshot_file_exists: bool = planted_snapshot.exists();
    clear_removal_marker().expect("clear removal marker");
    let pending_after: bool = is_removal_pending();
    let snapshot_after: Option<RemovalSnapshot> = read_removal_snapshot();
    assert!(pending, "a real unfinished-removal mark must be seen");
    assert!(
        !marker_file_exists,
        "the real mark must not be a file directly in ProgramData"
    );
    assert_eq!(read_back, Some(snapshot), "counts must come back unchanged");
    assert!(
        !snapshot_file_exists,
        "the real counts must not be a file directly in ProgramData"
    );
    assert!(!pending_after, "clearing the mark must remove it");
    assert_eq!(
        snapshot_after, None,
        "clearing the mark must remove the counts"
    );
}

/// What:
///     `planted_and_own_removal_marker_and_snapshot` runs both checks about the unfinished removal one after the other.
/// Why:
///     Both use the same file directly in ProgramData,
///     the one that must not be believed,
///     so at the same time one would find what the other one planted.
#[test]
fn planted_and_own_removal_marker_and_snapshot() {
    planted_removal_marker_and_snapshot_are_ignored();
    removal_marker_and_snapshot_round_trip_without_program_data_files();
}
