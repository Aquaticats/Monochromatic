#![cfg(unix)]

//! What:
//! Tests the machine view,
//! the user and the host known-at-once readers.
//! Why:
//! These readers inspect files below a root and variables from the shell,
//! so every condition is tested with a disposable root and environment.

mod common;

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use async_prompt::reading_what_is_known_at_once::reading_the_host::read_host_shown;
use async_prompt::reading_what_is_known_at_once::reading_the_user::read_user_name;
use async_prompt::reading_what_is_known_at_once::reading_the_user::read_user_shown;
use async_prompt::reading_what_is_known_at_once::reading_the_user_and_host::read_user_and_host;
use async_prompt::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

use crate::common::machine_in;
use crate::common::write_file;

const ROOT_ID: u32 = 0;
const OTHER_ID: u32 = 1234;
const OTHER_USER_ID: u32 = 5678;

fn status_text(uid: u32) -> String {
    return format!("Name:\ttest\nUid:\t{uid}\t{uid}\t{uid}\t{uid}\n");
}

fn passwd_text(
    name: &str,
    uid: u32,
) -> String {
    return format!("{name}:x:{uid}:{uid}:{name}:/home/{name}:/bin/sh\n");
}

fn root_with_user(
    scratch: &common::ScratchFolder,
    uid: u32,
    name: &str,
) -> PathBuf {
    let root: PathBuf = scratch.dir("root");
    write_file(&root.join("proc/self/status"), &status_text(uid));
    write_file(&root.join("etc/passwd"), &passwd_text(name, uid));
    return root;
}

#[test]
fn machine_view_reads_variables_and_ssh_presence() {
    let scratch = common::ScratchFolder::new();
    let root: PathBuf = scratch.dir("root");
    let machine: MachineThePromptRunsOn = machine_in(&root, &[("PRESENT", "value")]);
    assert_eq!(
        machine.variable("PRESENT"),
        Some(OsStr::new("value"))
    );
    assert!(machine.variable("MISSING").is_none());
    assert_eq!(machine.variable_text("PRESENT"), Some("value"));
    assert!(machine.variable_text("MISSING").is_none());
    assert!(!machine.is_ssh_session());

    let mut environment: BTreeMap<OsString, OsString> = BTreeMap::new();
    environment.insert(OsString::from("NON_UTF8"), OsString::from_vec(vec![0xff]));
    let broken: MachineThePromptRunsOn = MachineThePromptRunsOn {
        root: root.clone(),
        environment,
    };
    assert!(broken.variable("NON_UTF8").is_some());
    assert!(broken.variable_text("NON_UTF8").is_none());

    for ssh_name in ["SSH_CONNECTION", "SSH_TTY", "SSH_CLIENT"] {
        let with_ssh: MachineThePromptRunsOn = machine_in(&root, &[(ssh_name, "x")]);
        assert!(with_ssh.is_ssh_session(), "{ssh_name}");
    }

    assert_eq!(
        machine.path_from_root("etc/passwd"),
        root.join("etc/passwd")
    );

    let actual: MachineThePromptRunsOn = MachineThePromptRunsOn::as_it_is();
    assert_eq!(actual.root, PathBuf::from("/"));
}

#[test]
fn user_shows_root_even_without_login_mismatch_or_ssh() {
    let scratch = common::ScratchFolder::new();
    let root: PathBuf = root_with_user(&scratch, ROOT_ID, "root");
    let machine: MachineThePromptRunsOn = machine_in(&root, &[("LOGNAME", "root")]);
    assert_eq!(read_user_name(&machine), Some(String::from("root")));
    assert_eq!(read_user_shown(&machine), Some(String::from("root")));
}

#[test]
fn user_shows_a_different_login_name() {
    let scratch = common::ScratchFolder::new();
    let root: PathBuf = root_with_user(&scratch, OTHER_ID, "alice");
    let machine: MachineThePromptRunsOn = machine_in(&root, &[("LOGNAME", "bob")]);
    assert_eq!(read_user_shown(&machine), Some(String::from("alice")));
}

#[test]
fn user_shows_during_ssh_when_login_matches() {
    let scratch = common::ScratchFolder::new();
    let root: PathBuf = root_with_user(&scratch, OTHER_ID, "alice");
    let machine: MachineThePromptRunsOn =
        machine_in(&root, &[("LOGNAME", "alice"), ("SSH_TTY", "pts/0")]);
    assert_eq!(read_user_shown(&machine), Some(String::from("alice")));
}

#[test]
fn user_is_hidden_when_no_condition_holds() {
    let scratch = common::ScratchFolder::new();
    let root: PathBuf = root_with_user(&scratch, OTHER_ID, "alice");
    let machine: MachineThePromptRunsOn = machine_in(&root, &[("LOGNAME", "alice")]);
    assert_eq!(read_user_shown(&machine), None);
    let no_logname: MachineThePromptRunsOn = machine_in(&root, &[]);
    assert_eq!(read_user_shown(&no_logname), None);
}

#[test]
fn user_name_falls_back_to_user_variable_when_lookup_fails() {
    let scratch = common::ScratchFolder::new();

    let missing_status_root: PathBuf = scratch.dir("missing-status");
    write_file(
        &missing_status_root.join("etc/passwd"),
        &passwd_text("alice", OTHER_ID),
    );
    let missing_status_machine: MachineThePromptRunsOn =
        machine_in(&missing_status_root, &[("USER", "envuser")]);
    assert_eq!(
        read_user_name(&missing_status_machine),
        Some(String::from("envuser"))
    );
    assert_eq!(read_user_shown(&missing_status_machine), None);

    let missing_passwd_root: PathBuf = scratch.dir("missing-passwd");
    write_file(
        &missing_passwd_root.join("proc/self/status"),
        &status_text(OTHER_ID),
    );
    let missing_passwd_machine: MachineThePromptRunsOn =
        machine_in(&missing_passwd_root, &[("USER", "envuser")]);
    assert_eq!(
        read_user_name(&missing_passwd_machine),
        Some(String::from("envuser"))
    );

    let no_fallback_root: PathBuf = scratch.dir("no-fallback");
    write_file(
        &no_fallback_root.join("proc/self/status"),
        &status_text(OTHER_ID),
    );
    let no_fallback_machine: MachineThePromptRunsOn = machine_in(&no_fallback_root, &[]);
    assert_eq!(read_user_name(&no_fallback_machine), None);
    assert_eq!(read_user_shown(&no_fallback_machine), None);
}

#[test]
fn malformed_status_and_passwd_lines_are_skipped() {
    let scratch = common::ScratchFolder::new();

    let no_uid_root: PathBuf = scratch.dir("no-uid");
    write_file(&no_uid_root.join("proc/self/status"), "Name:\ttest\n");
    let no_uid_machine: MachineThePromptRunsOn =
        machine_in(&no_uid_root, &[("USER", "envuser")]);
    assert_eq!(
        read_user_name(&no_uid_machine),
        Some(String::from("envuser"))
    );

    let short_uid_root: PathBuf = scratch.dir("short-uid");
    write_file(&short_uid_root.join("proc/self/status"), "Uid:\n");
    let short_uid_machine: MachineThePromptRunsOn =
        machine_in(&short_uid_root, &[("USER", "envuser")]);
    assert_eq!(
        read_user_name(&short_uid_machine),
        Some(String::from("envuser"))
    );

    let bad_uid_root: PathBuf = scratch.dir("bad-uid");
    write_file(
        &bad_uid_root.join("proc/self/status"),
        "Uid:\tnotanumber\tnotanumber\n",
    );
    let bad_uid_machine: MachineThePromptRunsOn =
        machine_in(&bad_uid_root, &[("USER", "envuser")]);
    assert_eq!(
        read_user_name(&bad_uid_machine),
        Some(String::from("envuser"))
    );

    let mixed_passwd_root: PathBuf = scratch.dir("mixed-passwd");
    write_file(
        &mixed_passwd_root.join("proc/self/status"),
        &status_text(OTHER_ID),
    );
    write_file(
        &mixed_passwd_root.join("etc/passwd"),
        &format!(
            "no-colons\nshort:fields\nthird:fields:x\nbadnumber:x:notanumber:{ROOT_ID}\nother:x:{OTHER_USER_ID}:{OTHER_USER_ID}:Other:/home/other:/bin/sh\nalice:x:{OTHER_ID}:{OTHER_ID}:Alice:/home/alice:/bin/sh\n"
        ),
    );
    let mixed_machine: MachineThePromptRunsOn = machine_in(&mixed_passwd_root, &[]);
    assert_eq!(
        read_user_name(&mixed_machine),
        Some(String::from("alice"))
    );
}

#[test]
fn host_is_hidden_without_ssh_even_when_hostname_exists() {
    let scratch = common::ScratchFolder::new();
    let root: PathBuf = scratch.dir("root");
    write_file(&root.join("proc/sys/kernel/hostname"), "host.example\n");
    let machine: MachineThePromptRunsOn = machine_in(&root, &[]);
    assert_eq!(read_host_shown(&machine), None);
}

#[test]
fn host_is_shown_over_ssh_and_trimmed_at_first_dot() {
    let scratch = common::ScratchFolder::new();
    let root: PathBuf = scratch.dir("root");
    write_file(&root.join("proc/sys/kernel/hostname"), "host.example\n");
    for ssh_name in ["SSH_CONNECTION", "SSH_TTY", "SSH_CLIENT"] {
        let machine: MachineThePromptRunsOn = machine_in(&root, &[(ssh_name, "x")]);
        assert_eq!(
            read_host_shown(&machine),
            Some(String::from("host")),
            "{ssh_name}"
        );
    }

    let plain_root: PathBuf = scratch.dir("plain-root");
    write_file(&plain_root.join("proc/sys/kernel/hostname"), "plainhost\n");
    let plain_machine: MachineThePromptRunsOn = machine_in(&plain_root, &[("SSH_TTY", "x")]);
    assert_eq!(
        read_host_shown(&plain_machine),
        Some(String::from("plainhost"))
    );

    let missing_root: PathBuf = scratch.dir("missing-root");
    let missing_machine: MachineThePromptRunsOn = machine_in(&missing_root, &[("SSH_TTY", "x")]);
    assert_eq!(read_host_shown(&missing_machine), None);
}

#[test]
fn user_and_host_combines_both_values() {
    let scratch = common::ScratchFolder::new();
    let root: PathBuf = root_with_user(&scratch, OTHER_ID, "alice");
    write_file(&root.join("proc/sys/kernel/hostname"), "work.example\n");
    let machine: MachineThePromptRunsOn =
        machine_in(&root, &[("LOGNAME", "bob"), ("SSH_CONNECTION", "x")]);
    let combined = read_user_and_host(&machine);
    assert_eq!(combined.user, Some(String::from("alice")));
    assert_eq!(combined.host, Some(String::from("work")));
}
