//! What:
//! Prepares settings the way Podman's rootless hook does inside a user namespace.
//! Why:
//! Podman gives the hook the person's files as uid 0 inside a namespace,
//! while the person's places on this computer carry the person's number outside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('preparing a container', () => {});
//! ```

/// What:
/// Files and folders.
/// Why:
/// The test mounts a private folder for the door and a folder for the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Sending a line and writing an answer back.
/// Why:
/// The test starts a service of its own and asks it for its port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::io::Write;

/// What:
/// A connection within this computer.
/// Why:
/// The door of the service is a socket file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer } from 'node:net';
/// ```
use std::os::unix::net::UnixListener;

/// What:
/// Starting a child process.
/// Why:
/// The test runs itself inside a new user and mount namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// Mounting a temporary folder in memory.
/// Why:
/// The test needs a door at the place the service uses without touching this computer's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: a container mounts a tmpfs by kernel call.
/// ```
use rustix::mount::{
    MountFlags,
    mount,
};

/// What:
/// A program and when it started.
/// Why:
/// A stand-in counts only while the program that made it belongs to the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningProgram } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::making_stand_ins::programs_that_are_running::RunningProgram;

/// What:
/// Recognising a stand-in for the person of the current namespace.
/// Why:
/// `/proc` shows the owner as the reader's namespace sees it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aStandInThatCounts } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::making_stand_ins::stand_ins::a_stand_in_that_counts;

/// What:
/// The places of the person and the question about the port.
/// Why:
/// Both must use the person outside the namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Around } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::preparing_containers::{
    certificate_lists_for_a_container::folder_base,
    port_of_the_service::port_of_the_service,
    settings_for_a_container::Around,
};

/// What:
/// The numbers and paths of the person.
/// Why:
/// The test compares the settings with these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { certificateOf, allCertificatesOf, folderBase } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::places_on_this_computer::where_everything_is::{
    all_certificates_of,
    certificate_of,
};

/// What:
/// Messages on the way to the service.
/// Why:
/// The test's own service answers a question of the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { asLine, readQuestion } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::speaking_with_the_service::{
    one_message_at_a_time::{
        as_line,
        read_question,
    },
    questions_and_answers::Answer,
};

/// What:
/// The marker that tells the test it is the child inside a namespace.
/// Why:
/// The parent starts the same test binary again for the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IN_NAMESPACE = 'SECRET_STORE_TEST_IN_USER_NAMESPACE';
/// ```
const IN_NAMESPACE: &str = "SECRET_STORE_TEST_IN_USER_NAMESPACE";

/// What:
/// The name of the test the parent runs again inside the namespace.
/// Why:
/// `--exact` needs the whole test name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_TEST = 'preparing_a_container::the_person_outside_the_namespace_is_used_for_places';
/// ```
const CHILD_TEST: &str =
    "preparing_a_container::the_person_outside_the_namespace_is_used_for_places";

/// What:
/// The port that the test's own service says it listens at.
/// Why:
/// The command must read this number out of the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PORT = 4242;
/// ```
const PORT: u16 = 4242;

/// What:
/// Reads the person outside the user namespace from the first line of `uid_map`.
/// Why:
/// The parent knows its number outside and hands it to the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outsideNumberOf = (map: string): number => Number(map.trim().split(/\s+/)[1]);
/// ```
fn outside_number_from_map(map: &str) -> u32 {
    let first: &str = map.lines().next().expect("has a first line");
    let parts: Vec<&str> = first.split_ascii_whitespace().collect();
    return parts[1].parse::<u32>().expect("names a number");
}

/// What:
/// Starts the service of the test at the person's door and answers one question.
/// Why:
/// The command asks the service for its port over that door.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startService(door: string): Promise<void>
/// ```
fn start_service_answering_with_the_port(door: &std::path::Path) -> std::thread::JoinHandle<()> {
    let listener: UnixListener = UnixListener::bind(door).expect("can listen");
    return std::thread::spawn(move || {
        let (mut connection, _) = listener.accept().expect("someone connects");
        let _question = read_question(&connection).expect("a question comes");
        let answer: Answer = Answer::Shell {
            variables: Vec::new(),
            for_ssh: None,
            go_between: format!("127.0.0.1:{PORT}"),
            by_folder: false,
            programs: Vec::new(),
        };
        connection
            .write_all(&as_line(&answer).expect("can be written"))
            .expect("can be sent");
    });
}

/// What:
/// Checks the places and the port of the person inside a user namespace.
/// Why:
/// Podman runs its hook as uid 0 inside the namespace of the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('uses the person outside the user namespace for places', () => {
///   const map = readFileSync('/proc/self/uid_map', 'utf8');
///   expect(around().oursList).toBe(certificateOf(outsideNumberOf(map)));
/// });
/// ```
#[test]
fn the_person_outside_the_namespace_is_used_for_places() {
    if std::env::var(IN_NAMESPACE).is_err() {
        let outside: u32 = rustix::process::getuid().as_raw();
        let program: RunningProgram = RunningProgram::look_up(std::process::id())
            .expect("can look")
            .expect("this test runs");
        let output: Output = Command::new("unshare")
            .args([
                "--user",
                "--map-root-user",
                "--mount",
                "--propagation",
                "private",
            ])
            .arg(std::env::current_exe().expect("has a path"))
            .args(["--exact", CHILD_TEST, "--nocapture"])
            .env(IN_NAMESPACE, "yes")
            .env("SECRET_STORE_TEST_OUTSIDE_UID", outside.to_string())
            .env("SECRET_STORE_TEST_PARENT_PID", program.process.to_string())
            .env("SECRET_STORE_TEST_PARENT_STARTED", program.started.to_string())
            .output()
            .expect("unshare starts the test again");
        assert!(
            output.status.success(),
            "the test inside the namespace failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        return;
    }
    let map: String = fs::read_to_string("/proc/self/uid_map").expect("can be read");
    let outside: u32 = outside_number_from_map(&map);
    let inside: u32 = rustix::process::getuid().as_raw();
    assert_eq!(inside, 0, "the child is root inside its namespace");
    assert_eq!(
        outside,
        std::env::var("SECRET_STORE_TEST_OUTSIDE_UID")
            .expect("is given")
            .parse::<u32>()
            .expect("is a number"),
        "the namespace maps root to the person outside"
    );
    // What:
    // A memory folder hides this computer's doors and holds the test's own.
    // Why:
    // The command connects to the path of the door on this computer.
    // In TS you'd write (pseudocode):
    // ```ts
    // mount('tmpfs', '/run', 'tmpfs');
    // ```
    mount(
        "tmpfs",
        "/run",
        "tmpfs",
        MountFlags::empty(),
        None,
    )
    .expect("can hide the doors of this computer");
    let doors: std::path::PathBuf = std::path::PathBuf::from("/run/secret-store");
    fs::create_dir(&doors).expect("makes the folder of the doors");
    let door: std::path::PathBuf = doors.join(format!("{outside}.socket"));
    let service = start_service_answering_with_the_port(&door);
    assert_eq!(
        port_of_the_service().expect("reads the port from the person's door"),
        PORT
    );
    service.join().expect("the service ends");
    let around: Around = Around::for_this_person(true).expect("finds the person outside");
    assert_eq!(around.ours_list, certificate_of(outside));
    assert_eq!(around.computer_list, all_certificates_of(outside));
    assert_eq!(around.folder_base, folder_base(outside));
    let parent: u32 = std::env::var("SECRET_STORE_TEST_PARENT_PID")
        .expect("is given")
        .parse::<u32>()
        .expect("is a number");
    let started: u64 = std::env::var("SECRET_STORE_TEST_PARENT_STARTED")
        .expect("is given")
        .parse::<u64>()
        .expect("is a number");
    let stand_in: String = format!(
        "standin-GH_TOKEN-{parent}-{started}-{}",
        "0".repeat(32)
    );
    assert!(
        a_stand_in_that_counts(&stand_in, inside),
        "/proc shows the parent as the person of this namespace"
    );
    assert!(
        !a_stand_in_that_counts(&stand_in, outside),
        "the outside number is not how /proc shows the owner here"
    );
}
