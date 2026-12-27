//! What:
//! Changing the settings of a container that gets a stand-in.
//! Why:
//! Every other container has to stay exactly as it was,
//! and a failure while changing one has to leave it as it was too.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('settings for a container', () => {});
//! ```

/// What:
/// Files,
/// folders and links.
/// Why:
/// Each test makes a bundle and an image folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
/// ```
use std::{
    fs,
    os::unix::fs::{
        MetadataExt,
        symlink,
    },
    path::PathBuf,
};

/// What:
/// JSON values.
/// Why:
/// The tests read fields out of the changed settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse.
/// ```
use serde_json::Value;

/// What:
/// A folder for one test that is deleted when it ends.
/// Why:
/// The tests must not share a bundle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The function and types under test.
/// Why:
/// Every test changes settings with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Around, outputForOneContainer, settingsForOneContainer } from './settings_for_a_container.ts';
/// ```
use super::Around;

/// What:
/// The functions that change one container.
/// Why:
/// They are tested through the settings they produce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputForOneContainer, settingsForOneContainer } from './changing_the_settings_of_a_container.ts';
/// ```
use crate::preparing_containers::changing_the_settings_of_a_container::{
    output_for_one_container,
    settings_for_one_container,
};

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
/// The variables that the settings of a container must hold.
/// Why:
/// The test compares them with every variable that the settings name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CertificateFiles, toGoThroughTheService, toTrustTheService } from '../starting_programs/settings_for_programs.ts';
/// ```
use crate::starting_programs::settings_for_programs::{
    CertificateFiles,
    to_go_through_the_service,
    to_trust_the_service,
};

/// What:
/// A stand-in of a program that runs for this person.
/// Why:
/// An image's own string of the same shape must not arm a container.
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
/// The places of one test.
/// Why:
/// Each test has a bundle,
/// image folder and certificate files of its own.
struct Trial {
    bundle: PathBuf,
    root: PathBuf,
    around: Around,
    names: PathBuf,
    hosts: PathBuf,
}

/// What:
/// Makes the folders and files that a bundle needs.
/// Why:
/// The settings name the image folder and the files for names and hosts.
fn trial(name: &str) -> Trial {
    let bundle: PathBuf = fixture(name);
    let root: PathBuf = bundle.join("rootfs");
    let certificates: PathBuf = root.join("etc/ssl/certs");
    fs::create_dir_all(&certificates).expect("makes folders");
    fs::write(certificates.join("ca-certificates.crt"), b"IMAGE\n").expect("writes");
    let names: PathBuf = bundle.join("resolv.conf");
    let hosts: PathBuf = bundle.join("hosts");
    fs::write(&names, b"nameserver 192.0.2.1\n").expect("writes");
    fs::write(&hosts, b"127.0.0.1 localhost\n").expect("writes");
    let ours: PathBuf = bundle.join("ours.pem");
    let computer: PathBuf = bundle.join("computer.pem");
    fs::write(&ours, b"OURS\n").expect("writes");
    fs::write(&computer, b"COMPUTER\nOURS\n").expect("writes");
    let folder_base: PathBuf = bundle.join("certificate-folders");
    fs::create_dir(&folder_base).expect("makes a folder");
    return Trial {
        around: Around {
            command: String::from("/usr/local/bin/secret"),
            ours_list: ours,
            computer_list: computer,
            folder_base,
            look_in_run_secrets: false,
        },
        bundle,
        root,
        names,
        hosts,
    };
}

/// What:
/// The settings of a container with a stand-in and the given network namespaces.
/// Why:
/// Most tests differ only in the network.
fn settings(
    trial: &Trial,
    namespaces: &str,
) -> String {
    return format!(
        r#"{{
          "ociVersion": "1.2.0",
          "process": {{ "args": ["sh"], "env": ["PATH=/usr/bin", "GH_TOKEN={stand_in}"] }},
          "root": {{ "path": "rootfs" }},
          "mounts": [
            {{ "destination": "/etc/resolv.conf", "type": "bind", "source": "{names}", "options": ["bind"] }},
            {{ "destination": "/etc/hosts", "type": "bind", "source": "{hosts}", "options": ["bind"] }}
          ],
          "linux": {{ "namespaces": [{namespaces}] }},
          "unknown": {{ "keep": true, "big": 123456789012345678901234567890 }}
        }}"#,
        stand_in = stand_in(),
        names = trial.names.display(),
        hosts = trial.hosts.display(),
    );
}

/// What:
/// A container with its own network.
const ITS_OWN: &str = r#"{ "type": "network", "path": "/run/user/1000/netns/x" }"#;
/// A container on the host's network.
const HOST: &str = r#"{ "type": "pid" }"#;
/// A container without a network.
const NONE: &str = r#"{ "type": "network" }"#;

/// What:
/// Calls the function with a fixed port and a log collector.
/// Why:
/// The tests look at the settings and at what was logged.
fn change(
    trial: &Trial,
    input: &str,
) -> (Option<Vec<u8>>, Vec<String>) {
    let mut log: Vec<String> = Vec::new();
    let mut port = || return Ok(4242);
    let output = output_for_one_container(
        input.as_bytes(),
        &trial.bundle,
        &trial.around,
        &mut port,
        &mut |line| log.push(line.to_owned()),
    );
    return (output, log);
}

/// What:
/// Finds one mount in the changed settings.
/// Why:
/// The tests compare its source and options.
fn mount_at<'a>(
    config: &'a Value,
    destination: &str,
) -> Option<&'a Value> {
    for mount in config.get("mounts")?.as_array()? {
        if mount.get("destination").and_then(Value::as_str) == Some(destination) {
            return Some(mount);
        }
    }
    return None;
}

/// Each container gets a certificate folder of its own.
/// Why:
/// The door removes it when that container ends,
/// so one container must not share it with another.
#[test]
fn each_container_gets_its_own_folder() {
    let trial = trial("settings-own-folder");
    let first: Value = serde_json::from_slice(
        &change(&trial, &settings(&trial, ITS_OWN))
            .0
            .expect("is changed"),
    )
    .expect("is JSON");
    let second: Value = serde_json::from_slice(
        &change(&trial, &settings(&trial, ITS_OWN))
            .0
            .expect("is changed"),
    )
    .expect("is JSON");
    let first_source = mount_at(&first, "/dev/secret-store").expect("is mounted")["source"]
        .as_str()
        .expect("is a path")
        .to_owned();
    let second_source = mount_at(&second, "/dev/secret-store").expect("is mounted")["source"]
        .as_str()
        .expect("is a path")
        .to_owned();
    assert_ne!(first_source, second_source);
}

/// A container without a stand-in and a container without a network are left alone.
/// The port of the service is not even asked for.
#[test]
fn other_containers_are_left_alone() {
    let trial = trial("settings-left-alone");
    for input in [
        format!(
            r#"{{ "process": {{ "env": ["PATH=/usr/bin"] }}, "root": {{ "path": "rootfs" }}, "linux": {{ "namespaces": [{ITS_OWN}] }} }}"#
        ),
        settings(&trial, NONE),
    ] {
        let mut asked: bool = false;
        let mut port = || {
            asked = true;
            return Ok(4242);
        };
        let result =
            settings_for_one_container(input.as_bytes(), &trial.bundle, &trial.around, &mut port)
                .expect("is left alone");
        assert_eq!(result, None, "{input}");
        assert!(!asked);
    }
    let mut log: Vec<String> = Vec::new();
    let mut port = || return Ok(4242);
    let output = output_for_one_container(
        b"this is not JSON",
        &trial.bundle,
        &trial.around,
        &mut port,
        &mut |line| log.push(line.to_owned()),
    );
    assert_eq!(output, None);
    assert_eq!(log.len(), 1, "{log:?}");
    assert!(log[0].contains("not understood"), "{log:?}");
}

/// What:
/// A running program that does not belong to the person of this test,
/// or `None` when there is none.
/// Why:
/// The first program of a computer is not always the administrator's:
/// on a build machine that runs in a container it can be the person's own.
/// Only the owner of the folder in `/proc` is looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aProgramOfSomebodyElse = () => readdirSync('/proc').filter(isNumber).find((id) => statSync(`/proc/${id}`).uid !== process.getuid());
/// ```
fn a_program_of_somebody_else() -> Option<RunningProgram> {
    let person: u32 = rustix::process::getuid().as_raw();
    for entry in fs::read_dir("/proc").expect("can look").flatten() {
        let Some(number) = entry
            .file_name()
            .to_str()
            .and_then(|name| return name.parse::<u32>().ok())
        else {
            continue;
        };
        // A program can end between the two looks.
        let Ok(details) = entry.metadata() else {
            continue;
        };
        if details.uid() == person {
            continue;
        }
        if let Ok(Some(found)) = RunningProgram::look_up(number) {
            return Some(found);
        }
    }
    return None;
}

/// A stand-in that names a program that does not run,
/// or one of somebody else,
/// leaves the container alone.
#[test]
fn a_stranger_stand_in_changes_nothing() {
    let trial = trial("settings-stranger");
    let running = RunningProgram::look_up(std::process::id())
        .expect("can look")
        .expect("this test runs");
    let ended: String = format!(
        "standin-GH_TOKEN-{}-{}-{}",
        running.process,
        running.started - 1,
        "0".repeat(32)
    );
    // Where every program is this person's,
    // as on some build machines,
    // there is no stranger to try:
    // `a_stand_in_counts_only_for_a_running_program_of_the_person` shows the rule everywhere.
    let other: Option<String> = a_program_of_somebody_else().map(|stranger| {
        return format!(
            "standin-GH_TOKEN-{}-{}-{}",
            stranger.process,
            stranger.started,
            "0".repeat(32)
        );
    });
    for value in std::iter::once(ended).chain(other) {
        let input: String = format!(
            r#"{{ "process": {{ "env": ["GH_TOKEN={value}"] }}, "root": {{ "path": "rootfs" }}, "linux": {{ "namespaces": [{ITS_OWN}] }} }}"#
        );
        let mut asked = false;
        let mut port = || {
            asked = true;
            return Ok(4242);
        };
        let result =
            settings_for_one_container(input.as_bytes(), &trial.bundle, &trial.around, &mut port)
                .expect("is left alone");
        assert_eq!(result, None, "{value}");
        assert!(!asked);
    }
}

/// Every variable that the settings for programs name is there,
/// unless the container sets it itself.
#[test]
fn all_variables_of_the_settings_are_there() {
    let trial = trial("settings-all-variables");
    let (output, log) = change(&trial, &settings(&trial, ITS_OWN));
    assert!(log.is_empty(), "{log:?}");
    let config: Value = serde_json::from_slice(&output.expect("is changed")).expect("is JSON");
    let env: Vec<String> = config["process"]["env"]
        .as_array()
        .expect("is a list")
        .iter()
        .map(|one| return one.as_str().expect("is text").to_owned())
        .collect();
    let files = CertificateFiles {
        ours: String::from("/dev/secret-store/ours.pem"),
        all_and_ours: String::from("/dev/secret-store/all-and-ours.pem"),
    };
    let mut wanted = to_trust_the_service(&files);
    wanted.extend(to_go_through_the_service("127.0.0.1:4242"));
    for variable in wanted {
        let expected: String = format!("{}={}", variable.name, variable.value);
        assert!(env.contains(&expected), "{expected} {env:?}");
    }
    for name in [
        "NODE_EXTRA_CA_CERTS",
        "SSL_CERT_FILE",
        "CURL_CA_BUNDLE",
        "REQUESTS_CA_BUNDLE",
        "GIT_SSL_CAINFO",
        "AWS_CA_BUNDLE",
        "CARGO_HTTP_CAINFO",
        "NODE_USE_ENV_PROXY",
        "HTTPS_PROXY",
        "https_proxy",
    ] {
        let prefix: String = format!("{name}=");
        assert!(
            env.iter().any(|one| return one.starts_with(&prefix)),
            "{name} {env:?}"
        );
    }
}

/// A container with its own network gets the variables,
/// the folder and the hook.
/// What the container set itself stays,
/// and fields that this program does not know stay as they were written.
#[test]
fn a_container_gets_the_door() {
    let trial = trial("settings-own-network");
    let input: String = settings(&trial, ITS_OWN).replace(
        r#""PATH=/usr/bin""#,
        r#""PATH=/usr/bin", "HTTPS_PROXY=http://custom", "CURL_CA_BUNDLE=/custom""#,
    );
    let (output, log) = change(&trial, &input);
    assert!(log.is_empty(), "{log:?}");
    let bytes: Vec<u8> = output.expect("is changed");
    let text: String = String::from_utf8(bytes).expect("is text");
    assert!(text.starts_with(r#"{"ociVersion":"1.2.0""#), "{text}");
    assert!(text.contains("123456789012345678901234567890"), "{text}");
    assert!(text.contains(r#""keep":true"#), "{text}");
    let config: Value = serde_json::from_str(&text).expect("is JSON");
    let env: Vec<String> = config["process"]["env"]
        .as_array()
        .expect("is a list")
        .iter()
        .map(|one| return one.as_str().expect("is text").to_owned())
        .collect();
    for kept in ["HTTPS_PROXY=http://custom", "CURL_CA_BUNDLE=/custom"] {
        assert_eq!(
            env.iter().filter(|one| return **one == kept).count(),
            1,
            "{kept}"
        );
    }
    for expected in [
        "NODE_EXTRA_CA_CERTS=/dev/secret-store/ours.pem",
        "SSL_CERT_FILE=/dev/secret-store/all-and-ours.pem",
        "AWS_CA_BUNDLE=/dev/secret-store/all-and-ours.pem",
        "NODE_USE_ENV_PROXY=1",
        "https_proxy=http://127.0.0.1:4242",
    ] {
        assert!(env.contains(&String::from(expected)), "{expected} {env:?}");
    }
    assert!(!env.contains(&String::from("HTTPS_PROXY=http://127.0.0.1:4242")));
    let mount = mount_at(&config, "/dev/secret-store").expect("is mounted");
    let folder = PathBuf::from(mount["source"].as_str().expect("is a path"));
    assert_eq!(fs::read(folder.join("ours.pem")).expect("reads"), b"OURS\n");
    assert_eq!(
        fs::read(folder.join("all-and-ours.pem")).expect("reads"),
        b"IMAGE\nOURS\n"
    );
    let options: Vec<&str> = mount["options"]
        .as_array()
        .expect("is a list")
        .iter()
        .map(|one| return one.as_str().expect("is text"))
        .collect();
    assert_eq!(options, ["bind", "ro", "nosuid", "nodev"]);
    let hooks = config["hooks"]["createRuntime"]
        .as_array()
        .expect("is a list");
    let last = hooks.last().expect("has a hook");
    assert_eq!(last["path"], "/usr/local/bin/secret");
    let expected_args: Value = serde_json::from_str(&format!(
        "[\"secret\", \"open-the-door\", \"--port\", \"4242\", \"--names\", \"{}\", \"--hosts\", \"{}\", \"--certificates\", \"{}\"]",
        trial.names.display(),
        trial.hosts.display(),
        folder.display()
    ))
    .expect("is JSON");
    assert_eq!(last["args"], expected_args);
}

/// On the host's network the service is in reach already,
/// so there is no hook,
/// but the variables and the lists are there.
#[test]
fn the_hosts_network_gets_no_door() {
    let trial = trial("settings-host-network");
    let (output, log) = change(&trial, &settings(&trial, HOST));
    assert!(log.is_empty(), "{log:?}");
    let config: Value = serde_json::from_slice(&output.expect("is changed")).expect("is JSON");
    assert!(mount_at(&config, "/dev/secret-store").is_some());
    assert!(config.get("hooks").is_none(), "{config}");
    assert_eq!(
        fs::read_dir(&trial.around.folder_base)
            .expect("reads")
            .count(),
        0,
        "a container on the host's network leaves no folder of its own"
    );
}

/// A list that the image has is used;
/// an image without one uses the list of this computer.
#[test]
fn the_list_of_the_image_or_of_this_computer() {
    let trial = trial("settings-no-image-list");
    fs::remove_file(trial.root.join("etc/ssl/certs/ca-certificates.crt")).expect("removes");
    let (output, log) = change(&trial, &settings(&trial, ITS_OWN));
    assert!(log.is_empty(), "{log:?}");
    let config: Value = serde_json::from_slice(&output.expect("is changed")).expect("is JSON");
    let mount = mount_at(&config, "/dev/secret-store").expect("is mounted");
    let folder = PathBuf::from(mount["source"].as_str().expect("is a path"));
    assert_eq!(
        fs::read(folder.join("all-and-ours.pem")).expect("reads"),
        b"COMPUTER\nOURS\n"
    );
}

/// A missing names or hosts file is replaced by an empty one in the certificate folder.
#[test]
fn a_missing_names_or_hosts_file_gets_an_empty_one() {
    for kind in ["hosts-missing", "names-missing", "both-missing"] {
        let trial = trial(&format!("settings-{kind}"));
        let mut mounts: Vec<String> = Vec::new();
        if kind != "hosts-missing" && kind != "both-missing" {
            mounts.push(format!(
                r#"{{ "destination": "/etc/hosts", "type": "bind", "source": "{}" }}"#,
                trial.hosts.display()
            ));
        }
        if kind != "names-missing" && kind != "both-missing" {
            mounts.push(format!(
                r#"{{ "destination": "/etc/resolv.conf", "type": "bind", "source": "{}" }}"#,
                trial.names.display()
            ));
        }
        let input: String = format!(
            r#"{{ "process": {{ "env": ["GH_TOKEN={}"] }}, "root": {{ "path": "rootfs" }}, "mounts": [{}], "linux": {{ "namespaces": [{}] }} }}"#,
            stand_in(),
            mounts.join(", "),
            ITS_OWN,
        );
        let (output, log) = change(&trial, &input);
        assert!(log.is_empty(), "{kind}: {log:?}");
        let config: Value = serde_json::from_slice(&output.expect("is changed")).expect("is JSON");
        let folder = PathBuf::from(
            mount_at(&config, "/dev/secret-store").expect("is mounted")["source"]
                .as_str()
                .expect("is a path"),
        );
        let hooks = config["hooks"]["createRuntime"]
            .as_array()
            .expect("is a list");
        let args: Vec<String> = hooks.last().expect("has a hook")["args"]
            .as_array()
            .expect("is a list")
            .iter()
            .map(|one| return one.as_str().expect("is text").to_owned())
            .collect();
        let names = PathBuf::from(
            &args[args
                .iter()
                .position(|one| return one == "--names")
                .expect("names")
                + 1],
        );
        let hosts = PathBuf::from(
            &args[args
                .iter()
                .position(|one| return one == "--hosts")
                .expect("hosts")
                + 1],
        );
        assert!(names.is_file(), "{kind}: names exists");
        assert!(hosts.is_file(), "{kind}: hosts exists");
        if kind == "hosts-missing" || kind == "both-missing" {
            assert_eq!(fs::read(&hosts).expect("reads"), b"", "{kind}");
            assert_eq!(hosts.parent(), Some(folder.as_path()), "{kind}");
        }
        if kind == "names-missing" || kind == "both-missing" {
            assert_eq!(fs::read(&names).expect("reads"), b"", "{kind}");
            assert_eq!(names.parent(), Some(folder.as_path()), "{kind}");
        }
        if kind == "hosts-missing" {
            assert_eq!(names, trial.names);
        }
        if kind == "names-missing" {
            assert_eq!(hosts, trial.hosts);
        }
    }
}

/// A later failure of one container keeps its own folder for the door to remove.
#[test]
fn a_later_failure_keeps_the_folder_of_this_container() {
    let trial = trial("settings-own-folder-failure");
    let (output, log) = change(&trial, &settings(&trial, ITS_OWN));
    assert!(log.is_empty(), "{log:?}");
    let config: Value = serde_json::from_slice(&output.expect("is changed")).expect("is JSON");
    let mount = mount_at(&config, "/dev/secret-store").expect("is mounted");
    let folder = PathBuf::from(mount["source"].as_str().expect("is a path"));
    assert!(folder.is_dir());
    let failing: String = format!(
        r#"{{ "process": {{ "env": ["GH_TOKEN={}"] }}, "root": {{ "path": "rootfs" }}, "mounts": "not a list", "linux": {{ "namespaces": [{ITS_OWN}] }} }}"#,
        stand_in(),
    );
    let (none, failed_log) = change(&trial, &failing);
    assert_eq!(none, None);
    assert!(!failed_log.is_empty());
    assert!(folder.is_dir(), "the folder of this container stays");
    assert_eq!(fs::read(folder.join("ours.pem")).expect("reads"), b"OURS\n");
    assert_eq!(
        fs::read(folder.join("all-and-ours.pem")).expect("reads"),
        b"IMAGE\nOURS\n"
    );
}

/// A stand-in in a file under `/run/secrets` counts for a build step.
#[test]
fn a_file_under_run_secrets_counts_for_a_build_step() {
    let mut trial = trial("settings-secret-file");
    let secret: PathBuf = trial.bundle.join("secret-file");
    fs::write(&secret, format!("{}\n", stand_in())).expect("writes");
    let input: String = format!(
        r#"{{ "process": {{ "env": ["PATH=/usr/bin"] }}, "root": {{ "path": "rootfs" }},
          "mounts": [ {{ "destination": "/run/secrets/GH_TOKEN", "type": "bind", "source": "{}" }},
                      {{ "destination": "/etc/resolv.conf", "type": "bind", "source": "{}" }},
                      {{ "destination": "/etc/hosts", "type": "bind", "source": "{}" }} ],
          "linux": {{ "namespaces": [{ITS_OWN}] }} }}"#,
        secret.display(),
        trial.names.display(),
        trial.hosts.display(),
    );
    let (none, _) = change(&trial, &input);
    assert_eq!(none, None);
    trial.around.look_in_run_secrets = true;
    let (some, log) = change(&trial, &input);
    assert!(log.is_empty(), "{log:?}");
    assert!(some.is_some());
}

/// A link to a magic file,
/// a link to a file of this computer,
/// a link to a folder,
/// a folder instead of a list and a list that is too large
/// are passed over,
/// and the list of this computer counts.
#[test]
fn a_strange_list_falls_back_to_the_computer_list() {
    let outside: PathBuf = fixture("settings-outside").join("outside.pem");
    fs::write(&outside, b"OUTSIDE\n").expect("writes");
    let outside_folder: PathBuf = fixture("settings-outside-folder");
    for kind in [
        "magic-link",
        "computer-file",
        "link-to-folder",
        "folder",
        "large",
    ] {
        let trial = trial(&format!("settings-bad-{kind}"));
        let path: PathBuf = trial.root.join("etc/ssl/certs/ca-certificates.crt");
        fs::remove_file(&path).expect("removes");
        match kind {
            "magic-link" => symlink("/proc/self/mem", &path).expect("links"),
            "computer-file" => symlink(&outside, &path).expect("links"),
            "link-to-folder" => symlink(&outside_folder, &path).expect("links"),
            "folder" => fs::create_dir(&path).expect("makes a folder"),
            _ => fs::write(
                &path,
                vec![
                    b'x';
                    usize::try_from(
                        super::super::certificate_lists_for_a_container::IMAGE_LIST_LIMIT
                    )
                    .expect("fits")
                        + 1
                ],
            )
            .expect("writes"),
        }
        let input: String = settings(&trial, ITS_OWN);
        let (output, log) = change(&trial, &input);
        assert!(log.is_empty(), "{kind}: {log:?}");
        let config: Value = serde_json::from_slice(&output.expect("is changed")).expect("is JSON");
        let mount = mount_at(&config, "/dev/secret-store").expect("is mounted");
        let folder = PathBuf::from(mount["source"].as_str().expect("is a path"));
        assert_eq!(
            fs::read(folder.join("all-and-ours.pem")).expect("reads"),
            b"COMPUTER\nOURS\n",
            "{kind}"
        );
    }
}
