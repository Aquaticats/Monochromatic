//! What:
//! The runtime that a build step is started as.
//! Why:
//! It changes the settings of the step and then becomes the real runtime of the computer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a build step runtime', () => {});
//! ```

/// What:
/// Text of the system and files.
/// Why:
/// The tests make runtimes,
/// bundles and settings files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::{
    ffi::OsString,
    fs,
    os::unix::fs::PermissionsExt,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// JSON values.
/// Why:
/// The tests read the changed settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse.
/// ```
use serde_json::Value;

/// What:
/// A folder for one test that is deleted when it ends.
/// Why:
/// Every test needs folders of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The functions under test.
/// Why:
/// The tests call them directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bundleToCreate, changeBundleIfNeeded, findRuntime } from './a_build_step_runtime.ts';
/// ```
use super::{
    bundle_to_create,
    change_bundle_if_needed,
    find_runtime,
};

/// What:
/// The settings of a container.
/// Why:
/// They need the command and the certificate paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Around } from './settings_for_a_container.ts';
/// ```
use crate::preparing_containers::settings_for_a_container::Around;

/// What:
/// A program and when it started.
/// Why:
/// A stand-in counts only while its program runs for this person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningProgram } from '../making_stand_ins/programs_that_are_running.ts';
/// ```
use crate::making_stand_ins::programs_that_are_running::RunningProgram;

/// What:
/// A stand-in of a program that runs for this person.
/// Why:
/// The recognition does not verify the proof,
/// only the program and the person.
fn stand_in() -> String {
    let program = RunningProgram::look_up(std::process::id())
        .expect("can look")
        .expect("this test runs");
    return format!(
        "standin-GH_TOKEN-{}-{}-{}",
        program.process,
        program.started,
        "0".repeat(32)
    );
}

/// What:
/// Arguments as the runtime gets them.
/// Why:
/// The tests write them as texts.
fn arguments(words: &[&str]) -> Vec<OsString> {
    let mut list: Vec<OsString> = Vec::new();
    for word in words {
        list.push(OsString::from(word));
    }
    return list;
}

/// What:
/// A runtime file that may be started.
/// Why:
/// `find_runtime` only takes an executable file.
fn put_runtime(
    path: &Path,
    mode: u32,
) {
    fs::write(path, "#!/bin/sh\n").expect("writes");
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("can be set");
}

/// Only creation with a bundle names a folder to change.
#[test]
fn only_a_bundle_of_create_counts() {
    for (words, expected) in [
        (vec!["create", "--bundle", "/b", "id"], Some("/b")),
        (
            vec!["--root", "/r", "create", "--bundle=/b", "id"],
            Some("/b"),
        ),
        (vec!["create", "-b", "/b", "id"], Some("/b")),
        (vec!["start", "--bundle", "/b", "id"], None),
        (vec!["create", "id"], None),
        (vec!["--root", "create", "start", "--bundle", "/b"], None),
        (vec!["start", "--bundle", "/b", "create"], None),
        (vec!["--log-level", "create", "--bundle", "/b"], None),
        (
            vec!["--debug", "create", "--bundle", "/b", "id"],
            Some("/b"),
        ),
    ] {
        assert_eq!(
            bundle_to_create(&arguments(&words)),
            expected.map(PathBuf::from),
            "{words:?}"
        );
    }
}

/// `crun` wins wherever it is in `PATH`,
/// `runc` is used where there is no `crun`,
/// and neither is an error.
#[test]
fn crun_wins_over_runc_even_later_in_path() {
    let folder = fixture("runtime-search");
    let early: PathBuf = folder.join("early");
    let late: PathBuf = folder.join("late");
    fs::create_dir(&early).expect("makes a folder");
    fs::create_dir(&late).expect("makes a folder");
    put_runtime(&early.join("runc"), 0o755);
    put_runtime(&late.join("crun"), 0o755);
    let search = std::env::join_paths([&early, &late]).expect("can be joined");
    assert_eq!(
        find_runtime(&search).expect("is found"),
        fs::canonicalize(late.join("crun")).expect("is there")
    );
    fs::remove_file(late.join("crun")).expect("removes");
    assert_eq!(
        find_runtime(&search).expect("is found"),
        fs::canonicalize(early.join("runc")).expect("is there")
    );
    fs::remove_file(early.join("runc")).expect("removes");
    assert!(find_runtime(&search).is_err());
}

/// What:
/// A bundle with a step's files.
/// Why:
/// The tests change its settings file.
struct Bundle {
    folder: PathBuf,
    config: PathBuf,
    around: Around,
}

/// What:
/// Makes a bundle with an image,
/// certificates and the files for names and hosts.
/// Why:
/// Most tests use the same shape.
fn bundle(name: &str) -> Bundle {
    let folder: PathBuf = fixture(name);
    let root: PathBuf = folder.join("rootfs");
    fs::create_dir_all(root.join("etc/ssl/certs")).expect("makes folders");
    fs::write(root.join("etc/ssl/certs/ca-certificates.crt"), b"IMAGE\n").expect("writes");
    let ours: PathBuf = folder.join("ours.pem");
    let computer: PathBuf = folder.join("computer.pem");
    fs::write(&ours, b"OURS\n").expect("writes");
    fs::write(&computer, b"COMPUTER\nOURS\n").expect("writes");
    let names: PathBuf = folder.join("resolv.conf");
    let hosts: PathBuf = folder.join("hosts");
    fs::write(&names, b"nameserver 192.0.2.1\n").expect("writes");
    fs::write(&hosts, b"127.0.0.1 localhost\n").expect("writes");
    let config: PathBuf = folder.join("config.json");
    let text: String = format!(
        r#"{{ "process": {{ "env": ["GH_TOKEN={}"] }},
          "root": {{ "path": "rootfs" }},
          "mounts": [
            {{ "destination": "/etc/resolv.conf", "type": "bind", "source": "{}" }},
            {{ "destination": "/etc/hosts", "type": "bind", "source": "{}" }}
          ],
          "linux": {{ "namespaces": [{{ "type": "network", "path": "/run/netns/x" }}] }} }}"#,
        stand_in(),
        names.display(),
        hosts.display(),
    );
    fs::write(&config, text).expect("writes");
    return Bundle {
        around: Around {
            command: String::from("/usr/local/bin/secret"),
            ours_list: ours,
            computer_list: computer,
            folder_base: folder.join("certificate-folders"),
            look_in_run_secrets: true,
        },
        folder,
        config,
    };
}

/// A bundle with a stand-in is written in one step and keeps its permissions.
#[test]
fn a_step_with_a_stand_in_gets_its_settings() {
    let bundle = bundle("step-rewrite");
    fs::create_dir_all(&bundle.around.folder_base).expect("makes a folder");
    fs::set_permissions(&bundle.config, fs::Permissions::from_mode(0o640)).expect("can be set");
    let mut port = || return Ok(5555);
    let mut log: Vec<String> = Vec::new();
    change_bundle_if_needed(
        &bundle.config,
        &bundle.folder,
        &bundle.around,
        &mut port,
        &mut |line| log.push(line.to_owned()),
    )
    .expect("works");
    assert!(log.is_empty(), "{log:?}");
    let config: Value =
        serde_json::from_slice(&fs::read(&bundle.config).expect("reads")).expect("is JSON");
    let env: Vec<&str> = config["process"]["env"]
        .as_array()
        .expect("is a list")
        .iter()
        .map(|one| return one.as_str().expect("is text"))
        .collect();
    assert!(
        env.contains(&"HTTPS_PROXY=http://127.0.0.1:5555"),
        "{env:?}"
    );
    assert_eq!(
        fs::metadata(&bundle.config)
            .expect("exists")
            .permissions()
            .mode()
            & 0o777,
        0o640
    );
    let leftovers: Vec<String> = fs::read_dir(&bundle.folder)
        .expect("reads")
        .filter_map(|entry| return entry.ok())
        .map(|entry| return entry.file_name().to_string_lossy().into_owned())
        .filter(|name| return name.contains(".secret-"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

/// A step without a stand-in keeps its settings byte for byte.
#[test]
fn a_step_without_a_stand_in_is_untouched() {
    let bundle = bundle("step-untouched");
    let original: Vec<u8> = b"{  \"process\" : { \"env\": [\"PATH=/bin\"] },\n  \"root\": { \"path\": \"rootfs\" }  }\n".to_vec();
    fs::write(&bundle.config, &original).expect("writes");
    let mut port = || panic!("the port is not asked for");
    let mut log: Vec<String> = Vec::new();
    change_bundle_if_needed(
        &bundle.config,
        &bundle.folder,
        &bundle.around,
        &mut port,
        &mut |line| log.push(line.to_owned()),
    )
    .expect("works");
    assert!(log.is_empty(), "{log:?}");
    assert_eq!(fs::read(&bundle.config).expect("reads"), original);
}

/// A strange image list is passed over and the list of this computer counts.
#[test]
fn a_strange_list_falls_back_to_the_computer_list() {
    let bundle = bundle("step-bad-list");
    fs::create_dir_all(&bundle.around.folder_base).expect("makes a folder");
    let outside: PathBuf = fixture("step-outside").join("outside.pem");
    fs::write(&outside, b"OUTSIDE\n").expect("writes");
    let list: PathBuf = bundle
        .folder
        .join("rootfs/etc/ssl/certs/ca-certificates.crt");
    fs::remove_file(&list).expect("removes");
    std::os::unix::fs::symlink(&outside, &list).expect("links");
    let mut port = || return Ok(5555);
    let mut log: Vec<String> = Vec::new();
    change_bundle_if_needed(
        &bundle.config,
        &bundle.folder,
        &bundle.around,
        &mut port,
        &mut |line| log.push(line.to_owned()),
    )
    .expect("does not stop the step");
    assert!(log.is_empty(), "{log:?}");
    let config: Value =
        serde_json::from_slice(&fs::read(&bundle.config).expect("reads")).expect("is JSON");
    let folder = PathBuf::from(
        config["mounts"]
            .as_array()
            .expect("has mounts")
            .iter()
            .find(|one| return one["destination"] == "/dev/secret-store")
            .expect("has the certificate mount")["source"]
            .as_str()
            .expect("is a path"),
    );
    assert_eq!(
        fs::read(folder.join("all-and-ours.pem")).expect("reads"),
        b"COMPUTER\nOURS\n"
    );
}

/// A step of a build never has a path in its network namespace,
/// and the program in front of Podman does not start us for a container without a network.
/// So such a step gets the settings of its own network.
#[test]
fn a_step_without_a_network_path_gets_a_door() {
    let bundle = bundle("step-without-network-path");
    fs::create_dir_all(&bundle.around.folder_base).expect("makes a folder");
    let original: String = fs::read_to_string(&bundle.config).expect("reads");
    let changed: String = original.replace(
        r#""type": "network", "path": "/run/netns/x""#,
        r#""type": "network""#,
    );
    fs::write(&bundle.config, changed).expect("writes");
    let mut port = || return Ok(5555);
    let mut log: Vec<String> = Vec::new();
    change_bundle_if_needed(
        &bundle.config,
        &bundle.folder,
        &bundle.around,
        &mut port,
        &mut |line| log.push(line.to_owned()),
    )
    .expect("works");
    assert!(log.is_empty(), "{log:?}");
    let config: Value =
        serde_json::from_slice(&fs::read(&bundle.config).expect("reads")).expect("is JSON");
    assert!(config.get("hooks").is_some(), "{config}");
}

/// A stand-in in a small file under `/run/secrets` is recognised for a build step.
#[test]
fn a_secret_file_is_recognised() {
    let bundle = bundle("step-secret-file");
    fs::create_dir_all(&bundle.around.folder_base).expect("makes a folder");
    let secret: PathBuf = bundle.folder.join("secret-file");
    fs::write(&secret, stand_in()).expect("writes");
    let text = format!(
        r#"{{ "process": {{ "env": ["PATH=/bin"] }}, "root": {{ "path": "rootfs" }},
          "mounts": [
            {{ "destination": "/run/secrets/GH_TOKEN", "type": "bind", "source": "{}" }},
            {{ "destination": "/etc/resolv.conf", "type": "bind", "source": "{}" }},
            {{ "destination": "/etc/hosts", "type": "bind", "source": "{}" }}
          ],
          "linux": {{ "namespaces": [{{ "type": "network", "path": "/run/netns/x" }}] }} }}"#,
        secret.display(),
        bundle.folder.join("resolv.conf").display(),
        bundle.folder.join("hosts").display(),
    );
    fs::write(&bundle.config, text).expect("writes");
    let mut port = || return Ok(5555);
    let mut log: Vec<String> = Vec::new();
    change_bundle_if_needed(
        &bundle.config,
        &bundle.folder,
        &bundle.around,
        &mut port,
        &mut |line| log.push(line.to_owned()),
    )
    .expect("works");
    assert!(log.is_empty(), "{log:?}");
    let config: Value =
        serde_json::from_slice(&fs::read(&bundle.config).expect("reads")).expect("is JSON");
    assert!(config.get("hooks").is_some(), "{config}");
}

/// An empty search path finds no runtime.
#[test]
fn empty_path_finds_nothing() {
    let empty: PathBuf = fixture("runtime-search-empty");
    assert!(find_runtime(empty.as_os_str()).is_err());
}
