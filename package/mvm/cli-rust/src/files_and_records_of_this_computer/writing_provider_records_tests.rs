//! What:
//!     Controls the record a run writes before asking for its machine:
//!     today's key order,
//!     the attempt a ready record keeps,
//!     and the exclusive claim.
//! Why:
//!     A record written by either program must read back from the other unchanged.

use super::{
    NewRecord,
    ReadyChanges,
    RecordOwnerIdentity,
    provider_record_of,
    ready_provider_record_of,
    write_creating,
    write_replacing,
};
use crate::files_and_records_of_this_computer::provider_record::{
    ProviderRecord,
    RECORD_VERSION,
    RecordState,
    record_text,
};
use std::fs;

/// One identity with fixed words,
/// so both programs write the same record.
fn fixed_identity() -> RecordOwnerIdentity {
    return RecordOwnerIdentity {
        pid: 4242,
        process_start: String::from("start-1"),
        process_namespace: Some(String::from("pid:[4026531836]")),
        computer: Some(String::from("this-computer")),
    };
}

/// One creating record with fixed words.
fn creating() -> ProviderRecord {
    return provider_record_of(
        &fixed_identity(),
        NewRecord {
            attempt: String::from("attempt-1"),
            created_at: String::from("2026-12-19T18:00:00-05:00"),
            host: None,
            name: String::from("dev-01"),
            note: None,
            run_owned: true,
            project: None,
            provider: String::from("beam"),
            provider_name: Some(String::from("mvm-dev-01")),
            rental: Some(String::from("spot")),
            state: RecordState::Creating,
            worktree: Some(String::from("worktree words")),
            zone: None,
        },
    );
}

/// The record text carries today's keys in today's order.
#[test]
fn record_text_matches_todays_key_order() {
    let text: String = record_text(&creating());
    assert!(text.starts_with("{\n  \"attempt\": \"attempt-1\",\n  \"createdAt\": \"2026-12-19T18:00:00-05:00\",\n  \"name\": \"dev-01\",\n  \"pid\": 4242,\n  \"processStart\": \"start-1\",\n  \"provider\": \"beam\",\n  \"state\": \"creating\",\n  \"version\": 1,\n"));
    assert!(text.contains("\"owner\": \"run\""));
    assert!(text.ends_with("}\n"));
}

/// A ready record keeps the creating record's attempt and marks it ready.
#[test]
fn a_ready_record_keeps_the_attempt() {
    let ready: ProviderRecord = ready_provider_record_of(
        &creating(),
        ReadyChanges {
            note: None,
            project: None,
            provider_name: None,
            rental: None,
            zone: Some(String::from("zone-a")),
        },
    );
    assert_eq!(ready.attempt, "attempt-1");
    assert_eq!(ready.state, RecordState::Ready);
    assert_eq!(ready.zone.as_deref(), Some("zone-a"));
    assert_eq!(ready.provider_name.as_deref(), Some("mvm-dev-01"));
}

/// A second creating claim for one name is refused and the first stands.
#[test]
fn a_second_creating_claim_is_refused() {
    let folder = tempfile::tempdir().expect("a disposable folder");
    let dir = folder.path();
    write_creating(dir, &creating()).expect("the first claim writes");
    let refused = write_creating(dir, &creating());
    assert_eq!(
        refused.unwrap_err().to_string(),
        "a provider record already stands for dev-01; another create may be making that machine now"
    );
    let on_disk: String = fs::read_to_string(dir.join("dev-01.json")).expect("the record stands");
    assert_eq!(on_disk, record_text(&creating()));
    assert_eq!(creating().version, RECORD_VERSION);
    let ready: ProviderRecord = ready_provider_record_of(
        &creating(),
        ReadyChanges {
            note: None,
            project: None,
            provider_name: None,
            rental: None,
            zone: None,
        },
    );
    write_replacing(dir, &ready).expect("the owning run replaces its record");
}
