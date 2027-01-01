//! Tests of which words of a podman call are read as options that move storage or name a remote.

/// Import the storage question and its facts.
use super::{
    StorageFacts,
    judge_storage,
};
/// Import the usual manager folders.
use crate::manager_xdg_folders::ManagerXdgFolders;
/// Import the owned operating-system text type.
use std::ffi::OsString;
/// Import the owned path type.
use std::path::PathBuf;

/// What:
/// `fn own_facts() -> StorageFacts` is a call on the person's own storage.
/// Why:
/// Only the argument words differ in these tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownFacts(): StorageFacts
/// ```
fn own_facts() -> StorageFacts {
    return StorageFacts {
        effective_uid: 1000,
        environment: vec![
            (OsString::from("HOME"), OsString::from("/home/fixture")),
            (
                OsString::from("XDG_RUNTIME_DIR"),
                OsString::from("/run/user/1000"),
            ),
        ],
        account_home: Some(PathBuf::from("/home/fixture")),
        in_initial_user_namespace: true,
    };
}

/// What:
/// `fn usual_manager() -> Option<ManagerXdgFolders>` is a manager that names no folder of its own.
/// Why:
/// The argument scan is what these tests judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const usualManager = (): ManagerXdgFolders => ({});
/// ```
fn usual_manager() -> Option<ManagerXdgFolders> {
    return Some(ManagerXdgFolders::default());
}

#[test]
fn a_container_command_word_is_not_a_podman_option() {
    for words in [
        vec!["run", "alpine", "sh", "-c", "echo hi"],
        vec!["run", "--rm", "alpine", "sh", "-c", "echo hi"],
        vec!["run", "alpine", "sh", "-r", "x"],
        vec!["create", "alpine", "sh", "-c", "true"],
        vec!["run", "alpine", "echo", "--root=/other"],
        vec!["run", "alpine", "echo", "--remote"],
        vec!["run", "-c", "512", "alpine", "true"],
    ] {
        let facts: StorageFacts = own_facts();
        assert!(
            judge_storage(&words, &facts, usual_manager().as_ref()),
            "{words:?}"
        );
    }
}

#[test]
fn a_long_storage_option_after_the_command_before_the_image_is_no() {
    for words in [
        vec!["run", "--root=/other", "alpine"],
        vec!["run", "--root", "/other", "alpine"],
        vec!["create", "--imagestore", "/other", "alpine"],
        vec!["pull", "--root", "/other", "alpine"],
        vec!["volume", "create", "--root", "/other", "data"],
        vec!["run", "--tmpdir", "/other", "alpine", "true"],
        vec!["run", "--volumepath=/other", "alpine", "true"],
        vec!["run", "--remote", "alpine", "true"],
    ] {
        let facts: StorageFacts = own_facts();
        assert!(
            !judge_storage(&words, &facts, usual_manager().as_ref()),
            "{words:?}"
        );
    }
}

#[test]
fn short_remote_and_connection_are_podmans_only_before_the_command() {
    for words in [
        vec!["--remote", "run", "alpine"],
        vec!["-r", "run", "alpine"],
        vec!["--connection", "box", "pull", "alpine"],
        vec!["-c", "box", "pull", "alpine"],
    ] {
        let facts: StorageFacts = own_facts();
        assert!(
            !judge_storage(&words, &facts, usual_manager().as_ref()),
            "{words:?}"
        );
    }
}
