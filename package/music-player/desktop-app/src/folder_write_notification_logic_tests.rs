//! Tests of the pure folder write notification rules in `folder_write_notification_logic`.

use std::path::PathBuf;

use super::*;
use crate::folder_write_failure::{
    FolderWriteFailureNotice,
    FolderWriteFailureSituation,
};

fn notice(situation: FolderWriteFailureSituation) -> FolderWriteFailureNotice {
    return FolderWriteFailureNotice {
        text: situation.text("Permission denied"),
        situation,
    };
}

fn folder(name: &str) -> PathBuf {
    return PathBuf::from("/invented/library").join(name);
}

#[test]
fn one_notification_splits_the_design_text_and_uses_the_low_urgency_for_an_ordinary_situation() {
    let made = notification_content(&notice(FolderWriteFailureSituation::SharedFolder));
    assert_eq!(made.title, "This shared folder is read-only for you.");
    assert!(made.body.starts_with("Track levels and your place stay in this app"));
    assert_eq!(made.help_url, crate::folder_write_notice::help_page_url(env!("CARGO_PKG_VERSION")));
    assert_eq!(made.urgency, URGENCY_LOW);
}

#[test]
fn the_three_change_situations_use_normal_urgency_and_the_others_low() {
    let changes = [
        FolderWriteFailureSituation::DriveBecameReadOnly,
        FolderWriteFailureSituation::FolderCouldBeWrittenBefore,
        FolderWriteFailureSituation::FullDrive,
    ];
    for situation in changes {
        assert_eq!(
            notification_content(&notice(situation.clone())).urgency,
            URGENCY_NORMAL,
            "{situation:?} is a change message"
        );
    }
    let ordinary = [
        FolderWriteFailureSituation::Snapshot,
        FolderWriteFailureSituation::DiskImage,
        FolderWriteFailureSituation::SharedFolder,
        FolderWriteFailureSituation::DriveConnectedReadOnly,
        FolderWriteFailureSituation::AnotherAccountsFolder,
        FolderWriteFailureSituation::AnythingElse,
    ];
    for situation in ordinary {
        assert_eq!(
            notification_content(&notice(situation.clone())).urgency,
            URGENCY_LOW,
            "{situation:?} is not a change message"
        );
    }
}

#[test]
fn each_situation_has_its_own_stored_code() {
    let situations = [
        FolderWriteFailureSituation::Snapshot,
        FolderWriteFailureSituation::DiskImage,
        FolderWriteFailureSituation::SharedFolder,
        FolderWriteFailureSituation::DriveConnectedReadOnly,
        FolderWriteFailureSituation::AnotherAccountsFolder,
        FolderWriteFailureSituation::AnythingElse,
        FolderWriteFailureSituation::DriveBecameReadOnly,
        FolderWriteFailureSituation::FolderCouldBeWrittenBefore,
        FolderWriteFailureSituation::FullDrive,
    ];
    let mut seen: Vec<u8> = Vec::new();
    for situation in &situations {
        let code = situation_code(situation);
        assert!(!seen.contains(&code), "{situation:?} reuses a stored code");
        seen.push(code);
    }
}

#[test]
fn actions_are_offered_only_when_the_server_lists_the_actions_capability() {
    let with = vec!["actions".to_string(), "body".to_string()];
    let without = vec!["body".to_string()];
    assert!(supports_actions(&with));
    assert!(!supports_actions(&without));
    assert_eq!(
        notification_actions(true),
        vec![ACTION_LEARN_MORE, ACTION_LABEL_LEARN_MORE]
    );
    assert!(notification_actions(false).is_empty());
}

#[test]
fn the_same_folder_and_situation_makes_one_notice_and_a_changed_situation_does_make_one() {
    let mut ledger = Ledger::new();
    let full = notice(FolderWriteFailureSituation::FullDrive);
    let shared = notice(FolderWriteFailureSituation::SharedFolder);
    let place = folder("one");
    assert!(ledger.admit(&place, &full).is_some());
    assert_eq!(ledger.admit(&place, &full), None);
    assert!(ledger.admit(&place, &shared).is_some());
    assert_eq!(ledger.admit(&place, &shared), None);
}

#[test]
fn a_different_folder_with_the_same_situation_makes_its_own_notice() {
    let mut ledger = Ledger::new();
    let full = notice(FolderWriteFailureSituation::FullDrive);
    assert!(ledger.admit(&folder("one"), &full).is_some());
    assert!(ledger.admit(&folder("two"), &full).is_some());
}

#[test]
fn changing_back_to_an_earlier_situation_posts_again() {
    let mut ledger = Ledger::new();
    let place = folder("one");
    let full = notice(FolderWriteFailureSituation::FullDrive);
    let shared = notice(FolderWriteFailureSituation::SharedFolder);
    assert!(ledger.admit(&place, &full).is_some());
    assert!(ledger.admit(&place, &shared).is_some());
    assert!(ledger.admit(&place, &full).is_some());
}

#[test]
fn a_situation_that_ended_is_told_again_after_a_write_worked() {
    let mut ledger = Ledger::new();
    let full = notice(FolderWriteFailureSituation::FullDrive);
    let place = folder("one");
    assert!(ledger.admit(&place, &full).is_some());
    assert_eq!(ledger.admit(&place, &full), None);
    ledger.forget(&place);
    assert!(ledger.admit(&place, &full).is_some());
}
