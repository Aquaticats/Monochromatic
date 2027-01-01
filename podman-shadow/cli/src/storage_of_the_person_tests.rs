//! Tests of each way a call of podman can work on another storage than the person's own.

use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

use super::{
    StorageFacts,
    judge_storage,
};
use crate::manager_xdg_folders::ManagerXdgFolders;

/// A home folder stated as this test account's home.
fn account_home() -> PathBuf {
    return PathBuf::from("/home/fixture");
}

/// One environment entry.
fn variable(
    name: &str,
    value: &str,
) -> (OsString, OsString) {
    return (OsString::from(name), OsString::from(value));
}

/// Facts of a call that works on the person's own storage.
fn own_facts() -> StorageFacts {
    return StorageFacts {
        effective_uid: 1000,
        environment: vec![
            variable("HOME", "/home/fixture"),
            variable("XDG_RUNTIME_DIR", "/run/user/1000"),
        ],
        account_home: Some(account_home()),
        in_initial_user_namespace: true,
    };
}

/// The manager's usual folders,
/// which hold no XDG variable of their own.
fn usual_manager() -> Option<ManagerXdgFolders> {
    return Some(ManagerXdgFolders::default());
}

#[test]
fn an_ordinary_call_on_the_persons_own_storage_is_yes() {
    let facts: StorageFacts = own_facts();
    let manager: Option<ManagerXdgFolders> = usual_manager();
    assert!(judge_storage(
        &["run", "--rm", "alpine"],
        &facts,
        manager.as_ref()
    ));
}

#[test]
fn a_home_that_is_not_the_accounts_home_is_no() {
    let mut facts: StorageFacts = own_facts();
    facts.environment[0] = variable("HOME", "/home/somebody-else");
    assert!(!judge_storage(
        &["run", "alpine"],
        &facts,
        usual_manager().as_ref()
    ));
    facts.environment.remove(0);
    assert!(!judge_storage(
        &["run", "alpine"],
        &facts,
        usual_manager().as_ref()
    ));
}

#[test]
fn an_xdg_folder_that_differs_from_the_managers_is_no() {
    for name in [
        "XDG_DATA_HOME",
        "XDG_CONFIG_HOME",
        "XDG_STATE_HOME",
        "XDG_RUNTIME_DIR",
    ] {
        let mut facts: StorageFacts = own_facts();
        facts
            .environment
            .retain(|(key, _)| return key != std::ffi::OsStr::new(name));
        facts.environment.push(variable(name, "/somewhere/else"));
        assert!(
            !judge_storage(&["run", "alpine"], &facts, usual_manager().as_ref()),
            "{name}"
        );
    }
}

#[test]
fn an_xdg_folder_the_manager_also_uses_is_yes() {
    let mut facts: StorageFacts = own_facts();
    facts
        .environment
        .push(variable("XDG_STATE_HOME", "/home/fixture/state"));
    let manager: ManagerXdgFolders = ManagerXdgFolders {
        state_home: Some(PathBuf::from("/home/fixture/state")),
        ..ManagerXdgFolders::default()
    };
    assert!(judge_storage(&["run", "alpine"], &facts, Some(&manager)));
}

#[test]
fn a_manager_that_cannot_be_told_leaves_the_usual_places() {
    let facts: StorageFacts = own_facts();
    assert!(judge_storage(&["run", "alpine"], &facts, None));
    let mut changed: StorageFacts = own_facts();
    changed
        .environment
        .push(variable("XDG_DATA_HOME", "/home/fixture/other"));
    assert!(!judge_storage(&["run", "alpine"], &changed, None));
}

#[test]
fn any_containers_variable_or_storage_variable_is_no() {
    for (name, value) in [
        ("CONTAINERS_CONF", "/home/fixture/conf"),
        ("CONTAINERS_STORAGE_CONF", "/home/fixture/storage.conf"),
        (
            "CONTAINERS_REGISTRIES_CONF",
            "/home/fixture/registries.conf",
        ),
        ("CONTAINERS_ANYTHING", ""),
        ("CONTAINER_HOST", "unix:///run/podman/podman.sock"),
        ("CONTAINER_CONNECTION", "box"),
        ("STORAGE_DRIVER", "vfs"),
        ("STORAGE_OPTS", "overlay.mountopt=nodefer"),
        ("CONTAINER_SSHKEY", "/home/fixture/key"),
    ] {
        let mut facts: StorageFacts = own_facts();
        facts.environment.push(variable(name, value));
        assert!(
            !judge_storage(&["run", "alpine"], &facts, usual_manager().as_ref()),
            "{name}"
        );
    }
}

#[test]
fn every_option_that_moves_storage_or_names_a_remote_is_no() {
    for words in [
        vec!["--root=/other", "run", "alpine"],
        vec!["--root", "/other", "run", "alpine"],
        vec!["run", "--runroot=/other", "alpine"],
        vec!["--storage-driver=vfs", "pull", "alpine"],
        vec!["--storage-opt=overlay.mountopt=nodefer", "pull", "alpine"],
        vec!["--remote", "pull", "alpine"],
        vec!["-r", "pull", "alpine"],
        vec!["--url=unix:///other", "pull", "alpine"],
        vec!["--connection=box", "pull", "alpine"],
        vec!["-c", "box", "pull", "alpine"],
        vec!["--identity=/home/fixture/key", "pull", "alpine"],
        vec!["--imagestore=/other", "pull", "alpine"],
        vec!["--volumepath=/other", "run", "alpine"],
        vec!["--tmpdir=/other", "run", "alpine"],
        vec!["--transient-store", "run", "alpine"],
        vec!["--module=/other/containers.conf", "run", "alpine"],
    ] {
        let facts: StorageFacts = own_facts();
        assert!(
            !judge_storage(&words, &facts, usual_manager().as_ref()),
            "{words:?}"
        );
    }
}

#[test]
fn root_is_no() {
    let mut facts: StorageFacts = own_facts();
    facts.effective_uid = 0;
    assert!(!judge_storage(
        &["run", "alpine"],
        &facts,
        usual_manager().as_ref()
    ));
}

#[test]
fn a_nested_user_namespace_is_no() {
    let mut facts: StorageFacts = own_facts();
    facts.in_initial_user_namespace = false;
    assert!(!judge_storage(
        &["run", "alpine"],
        &facts,
        usual_manager().as_ref()
    ));
}

#[test]
fn a_relative_xdg_folder_is_no() {
    let mut facts: StorageFacts = own_facts();
    facts
        .environment
        .push(variable("XDG_STATE_HOME", "relative/state"));
    let manager: ManagerXdgFolders = ManagerXdgFolders {
        state_home: Some(PathBuf::from("relative/state")),
        ..ManagerXdgFolders::default()
    };
    assert!(!judge_storage(&["run", "alpine"], &facts, Some(&manager)));
    assert_eq!(
        Path::new("/home/fixture").join(".local/state"),
        PathBuf::from("/home/fixture/.local/state")
    );
}
