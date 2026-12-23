//! Tests for the older watch-file rights decision.

/// What:
///     `WatchFileTrust` is the collected trust facts of a data folder and watch file,
///     and `check_watch_file_trust` and `check_takeover_record_trust` list every trust problem
///     of a watch file or takeover record.
/// Why:
///     The controls build a trusted `WatchFileTrust` and change one fact at a time
///     to check the problem list each check returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WatchFileTrust, checkTakeoverRecordTrust, checkWatchFileTrust } from './takeover_trust.ts';
/// ```
use crate::takeover_trust::{
    WatchFileTrust,
    check_takeover_record_trust,
    check_watch_file_trust,
};

fn trusted() -> WatchFileTrust {
    return WatchFileTrust {
        file_is_regular: true,
        folder_is_directory: true,
        file_is_link: false,
        folder_is_link: false,
        folder_protected: true,
        file_owner_trusted: true,
        folder_owner_trusted: true,
        file_foreign_writer: false,
        file_foreign_replacer: false,
        file_foreign_allow: false,
        folder_foreign_writer: false,
        folder_foreign_replacer: false,
        folder_foreign_allow: false,
        file_allowed_count: 3,
        folder_allowed_count: 2,
    };
}

#[test]
fn accepts_admin_write_users_read_watch_file() {
    let trust = trusted();
    assert!(check_watch_file_trust(&trust).is_empty());
}

#[test]
fn refuses_each_untrusted_property() {
    let mut not_file = trusted();
    not_file.file_is_regular = false;
    assert!(
        check_watch_file_trust(&not_file)
            .iter()
            .any(|line| return line.contains("not a regular file"))
    );

    let mut not_folder = trusted();
    not_folder.folder_is_directory = false;
    assert!(
        check_watch_file_trust(&not_folder)
            .iter()
            .any(|line| return line.contains("not a directory"))
    );

    let mut link = trusted();
    link.file_is_link = true;
    assert!(
        check_watch_file_trust(&link)
            .iter()
            .any(|line| return line.contains("watch list is a link"))
    );

    let mut folder_link = trusted();
    folder_link.folder_is_link = true;
    assert!(
        check_watch_file_trust(&folder_link)
            .iter()
            .any(|line| return line.contains("data folder is a link"))
    );

    let mut owner = trusted();
    owner.file_owner_trusted = false;
    assert!(
        check_watch_file_trust(&owner)
            .iter()
            .any(|line| return line.contains("owned by an untrusted"))
    );

    let mut folder_owner = trusted();
    folder_owner.folder_owner_trusted = false;
    assert!(
        check_watch_file_trust(&folder_owner)
            .iter()
            .any(|line| return line.contains("data folder is owned"))
    );

    let mut protected = trusted();
    protected.folder_protected = false;
    assert!(
        check_watch_file_trust(&protected)
            .iter()
            .any(|line| return line.contains("inherits permissions"))
    );

    let mut writer = trusted();
    writer.file_foreign_writer = true;
    assert!(
        check_watch_file_trust(&writer)
            .iter()
            .any(|line| return line.contains("ordinary account can write"))
    );

    let mut replacer = trusted();
    replacer.file_foreign_replacer = true;
    assert!(
        check_watch_file_trust(&replacer)
            .iter()
            .any(|line| return line.contains("delete or re-permission the older watch"))
    );

    let mut allow = trusted();
    allow.file_foreign_allow = true;
    assert!(
        check_watch_file_trust(&allow)
            .iter()
            .any(|line| return line.contains("watch list allows an unexpected"))
    );

    let mut folder_writer = trusted();
    folder_writer.folder_foreign_writer = true;
    assert!(
        check_watch_file_trust(&folder_writer)
            .iter()
            .any(|line| return line.contains("ordinary account can write the data"))
    );

    let mut folder_replacer = trusted();
    folder_replacer.folder_foreign_replacer = true;
    assert!(
        check_watch_file_trust(&folder_replacer)
            .iter()
            .any(|line| return line.contains("delete or re-permission the data"))
    );

    let mut folder_allow = trusted();
    folder_allow.folder_foreign_allow = true;
    assert!(
        check_watch_file_trust(&folder_allow)
            .iter()
            .any(|line| return line.contains("data folder allows an unexpected"))
    );
}

#[test]
fn refuses_missing_allow_entries() {
    let mut file = trusted();
    file.file_allowed_count = 0;
    assert!(
        check_watch_file_trust(&file)
            .iter()
            .any(|line| return line.contains("watch list grants no"))
    );

    let mut folder = trusted();
    folder.folder_allowed_count = 0;
    assert!(
        check_watch_file_trust(&folder)
            .iter()
            .any(|line| return line.contains("data folder grants no"))
    );
}

#[test]
fn record_refusal_names_the_record_and_folder() {
    let mut bad = trusted();
    bad.file_owner_trusted = false;
    bad.folder_foreign_writer = true;
    let problems = check_takeover_record_trust(&bad);
    assert!(
        problems
            .iter()
            .any(|line| return line.contains("takeover record is owned"))
    );
    assert!(
        problems
            .iter()
            .any(|line| return line.contains("ordinary account can write the data folder"))
    );
    assert!(
        !problems
            .iter()
            .any(|line| return line.contains("watch list"))
    );
}
