//! What:
//! The cases that run inside a test network of this computer.
//! Why:
//! They start real containers,
//! run the hook command,
//! and connect through the door.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the door inside a container', () => {});
//! ```

/// What:
/// Files and folders.
/// Why:
/// Names,
/// hosts and a sentinel file live in the test folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync, readlinkSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The numbers of open files.
/// Why:
/// The sentinel is inherited across the start of the hook command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number.
/// ```
use std::os::fd::AsRawFd;

/// What:
/// The type for paths that own their text.
/// Why:
/// Every file of the test has one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// A small pause in a test.
/// Why:
/// A holding client must reach the door before the next request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// The limits of the door under test.
/// Why:
/// The tests send one byte more than the door reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LONGEST_REQUEST } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::starting_programs::{
    limits_of_the_door::LONGEST_REQUEST,
    sockets_and_mounts_between_namespaces::switch_the_network_on,
};

/// What:
/// The lock that the door takes on its certificate folder.
/// Why:
/// The test checks that a running door holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lockCertificateFolderForItsDoor } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::certificate_folder_of_a_container::locks_and_stale_folders_of_certificates::lock_certificate_folder_for_its_door;

/// What:
/// The soft and hard open file limits for the bounded door test.
/// Why:
/// A hard limit of 32 leaves four connections after the helper's rest,
/// and a lower soft limit shows the helper raises it to the hard one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOUNDED_DOOR_OPEN_FILES = { soft: 24, hard: 32, connections: 4 };
/// ```
const BOUNDED_DOOR_SOFT_OPEN_FILES: u64 = 24;
const BOUNDED_DOOR_HARD_OPEN_FILES: u64 = 32;
const BOUNDED_DOOR_CONNECTIONS: usize = 4;

/// What:
/// The helpers that run the service,
/// container,
/// client and hook.
/// Why:
/// This file only says what each case expects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as actors from './the_door_actors.ts';
/// ```
use crate::the_door_actors::{
    CommandEnd,
    ServiceForTheDoor,
    StartedContainer,
    certificates_folder,
    end_a_container,
    end_a_process,
    helpers_for_port,
    kill_a_container,
    reap_orphans,
    requests_at_the_service,
    run_a_client,
    run_the_cleanup_role,
    run_the_door_command,
    run_the_door_command_with_open_file_limit,
    split_an_answer,
    start_a_client,
    start_a_container,
    start_a_holding_client,
    start_a_process_in_the_netns,
    start_a_service,
    status_of,
    wait_for_a_child,
    wait_for_a_file,
    wait_until_no_helper,
    wait_until_only_helpers,
};

/// What:
/// Runs every case of the door in this test process.
/// Why:
/// The first process of its process namespace is the one the helper is left to.
pub fn run_the_world(folder_text: &str) {
    let folder: PathBuf = PathBuf::from(folder_text);
    let program: String =
        std::env::var("SECRET_DOOR_TEST_PROGRAM").expect("the hook command is named");
    switch_the_network_on().expect("the test network turns on");
    let names_folder = folder.join("names");
    fs::create_dir(&names_folder).expect("the names folder is made");
    let names = names_folder.join("names.conf");
    let hosts = names_folder.join("hosts.conf");
    fs::write(&names, "nameserver 127.0.0.1\n").expect("names file is written");
    fs::write(&hosts, "127.0.0.1 found.by.hosts\n").expect("hosts file is written");
    check_the_cleanup_role(&folder);
    let service = start_a_service();
    let port = service.address.port();
    check_the_door_waits_at_its_bound(&folder, &program, &names, &hosts, port);
    let mut first = start_a_container(&folder, "first");
    wait_for_a_file(&first.ready, 5);
    let sentinel = folder.join("inherited-sentinel");
    fs::write(&sentinel, "sentinel").expect("the sentinel is written");
    let sentinel_file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&sentinel)
        .expect("the sentinel opens");
    let sentinel_number = sentinel_file.as_raw_fd();
    // SAFETY: the file is open, and the flag is changed only for the next start.
    let _ = unsafe { libc::fcntl(sentinel_number, libc::F_SETFD, 0) };
    let started = run_the_door_command(&program, port, first.pid, &names, &hosts, &folder);
    // SAFETY: the file is still open in this process.
    let _ = unsafe { libc::fcntl(sentinel_number, libc::F_SETFD, libc::FD_CLOEXEC) };
    drop(sentinel_file);
    assert!(
        started.success,
        "the door command failed: {}",
        String::from_utf8_lossy(&started.stderr)
    );
    assert!(
        lock_certificate_folder_for_its_door(&certificates_folder(&folder, first.pid)).is_err(),
        "the door holds the lock on its certificate folder while it runs"
    );
    check_the_helpers(&sentinel, port);
    check_not_connect(&folder, &service, first.pid, port);
    check_in_the_rules(&folder, &service, first.pid, port);
    check_found_by_hosts(&folder, first.pid, port);
    check_found_by_names(&folder, first.pid, port);
    check_a_bracketed_address(&folder, first.pid, port);
    check_more_connections_than_the_old_bound(&folder, first.pid, port);
    check_a_hanging_site_does_not_hold_another(&folder, first.pid, port);
    check_other_names_refused(&folder, first.pid, port);
    check_service_refused(&folder, first.pid, port);
    check_service_answers_without_mark(&folder, &service, first.pid, port);
    check_bad_requests_do_not_block(&folder, &service, first.pid, port);
    check_a_long_request(&folder, first.pid, port);
    assert!(!helpers_for_port(port).is_empty());
    end_a_container(&mut first);
    wait_until_no_helper(port, 5);
    assert!(
        !certificates_folder(&folder, first.pid).exists(),
        "the certificate folder of the ended container stays"
    );
    check_no_service(&folder, &program, &names, &hosts);
    check_killed_container(&folder, &program, &names, &hosts, port);
    check_a_quick_end(&folder, &program, &names, &hosts, port);
    check_shared_network(&folder, &program, &names, &hosts, port);
    check_names_folder(&names_folder);
    reap_orphans();
}

/// What:
/// Checks that the names folder holds only the two files the test put there.
/// Why:
/// The door prepares no file for name lookup,
/// and none is left behind.
fn check_names_folder(names_folder: &std::path::Path) {
    let mut found: Vec<String> = Vec::new();
    for item in fs::read_dir(names_folder).expect("the names folder can be read") {
        let entry = item.expect("an entry can be read");
        found.push(entry.file_name().to_string_lossy().into_owned());
    }
    found.sort();
    assert_eq!(found, ["hosts.conf", "names.conf"]);
}

/// What:
/// Checks that a service answer without the mark or ending early is a 502.
/// Why:
/// A service from before knows no condition,
/// and a broken answer must not loop.
fn check_service_answers_without_mark(
    folder: &std::path::Path,
    service: &ServiceForTheDoor,
    pid: u32,
    port: u16,
) {
    let before = requests_at_the_service(service).len();
    for (name, target, words) in [
        ("unmarked", "unmarked.test:443", "only-in-the-rules: yes"),
        ("early", "early.test:443", "ended"),
    ] {
        let request = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n");
        let answer_in_loop =
            run_a_client(pid, folder, name, port, request.as_bytes(), "simple", b"");
        let (head_in_loop, body_in_loop) = split_an_answer(&answer_in_loop);
        assert_eq!(status_of(&head_in_loop), 502, "{answer_in_loop:?}");
        assert!(body_in_loop.contains(words), "{answer_in_loop:?}");
    }
    assert!(requests_at_the_service(service).len() >= before + 2);
}

/// What:
/// Checks that a bad or slow request does not stop another connection.
/// Why:
/// One program must not be able to hold the door for the others.
fn check_bad_requests_do_not_block(
    folder: &std::path::Path,
    service: &ServiceForTheDoor,
    pid: u32,
    port: u16,
) {
    let before = requests_at_the_service(service).len();
    for (name, request) in [
        (
            "malformed-site",
            b"CONNECT user@host:443 HTTP/1.1\r\n\r\n".as_slice(),
        ),
        (
            "injected-header",
            b"CONNECT a:443\r\nOnly-In-The-Rules:no HTTP/1.1\r\n\r\n".as_slice(),
        ),
    ] {
        let refused = run_a_client(pid, folder, name, port, request, "simple", b"");
        let (refused_head, _refused_body) = split_an_answer(&refused);
        assert_eq!(status_of(&refused_head), 400, "{refused:?}");
    }
    let long_name = format!("CONNECT {}:443 HTTP/1.1\r\n\r\n", "a".repeat(700));
    let long_answer = run_a_client(
        pid,
        folder,
        "long-name",
        port,
        long_name.as_bytes(),
        "simple",
        b"",
    );
    let (long_head, _long_body) = split_an_answer(&long_answer);
    assert_eq!(status_of(&long_head), 400, "{long_answer:?}");
    assert_eq!(requests_at_the_service(service).len(), before);
    let mut holder = start_a_holding_client(pid, folder, "holder", port, b"CONNECT partial");
    std::thread::sleep(Duration::from_millis(150));
    let held_answer = run_a_client(
        pid,
        folder,
        "while-held",
        port,
        b"CONNECT in-the-rules.test:443 HTTP/1.1\r\nHost: in-the-rules.test:443\r\n\r\n",
        "tunnel",
        b"ping\n",
    );
    let (held_head, held_body) = split_an_answer(&held_answer);
    assert_eq!(status_of(&held_head), 200, "{held_answer:?}");
    assert_eq!(held_body, "from-service\nping\n", "{held_answer:?}");
    let _ = holder.kill();
    let _ = wait_for_a_child(&mut holder, 5);
}

/// What:
/// Checks that two doors in one network both work and one survives the other.
/// Why:
/// Pods and `--network container:NAME` share a network,
/// and both ends are tried in both orders.
fn check_shared_network(
    folder: &std::path::Path,
    program: &str,
    names: &std::path::Path,
    hosts: &std::path::Path,
    port: u16,
) {
    let mut first = start_a_container(folder, "shared-first");
    wait_for_a_file(&first.ready, 5);
    let started_first = run_the_door_command(program, port, first.pid, names, hosts, folder);
    assert!(
        started_first.success,
        "the first shared door failed: {}",
        String::from_utf8_lossy(&started_first.stderr)
    );
    let mut first_helpers = helpers_for_port(port);
    first_helpers.sort_unstable();
    assert_eq!(first_helpers.len(), 2);
    let mut second = start_a_process_in_the_netns(first.pid);
    let second_pid = second.id();
    let started_second = run_the_door_command(program, port, second_pid, names, hosts, folder);
    assert!(
        started_second.success,
        "the second shared door failed: {}",
        String::from_utf8_lossy(&started_second.stderr)
    );
    let mut second_helpers: Vec<u32> = helpers_for_port(port)
        .into_iter()
        .filter(|one| return !first_helpers.contains(one))
        .collect();
    second_helpers.sort_unstable();
    assert_eq!(second_helpers.len(), 2);
    end_a_container(&mut first);
    wait_until_only_helpers(port, &second_helpers, 5);
    let answer_second = run_a_client(
        second_pid,
        folder,
        "shared-second",
        port,
        b"CONNECT in-the-rules.test:443 HTTP/1.1\r\nHost: in-the-rules.test:443\r\n\r\n",
        "tunnel",
        b"ping\n",
    );
    let (head_second, body_second) = split_an_answer(&answer_second);
    assert_eq!(status_of(&head_second), 200, "{answer_second:?}");
    assert_eq!(body_second, "from-service\nping\n", "{answer_second:?}");
    end_a_process(&mut second);
    wait_until_no_helper(port, 5);
    let mut third = start_a_container(folder, "shared-third");
    wait_for_a_file(&third.ready, 5);
    let started_third = run_the_door_command(program, port, third.pid, names, hosts, folder);
    assert!(
        started_third.success,
        "the third shared door failed: {}",
        String::from_utf8_lossy(&started_third.stderr)
    );
    let mut third_helpers = helpers_for_port(port);
    third_helpers.sort_unstable();
    assert_eq!(third_helpers.len(), 2);
    let mut fourth = start_a_process_in_the_netns(third.pid);
    let fourth_pid = fourth.id();
    let started_fourth = run_the_door_command(program, port, fourth_pid, names, hosts, folder);
    assert!(
        started_fourth.success,
        "the fourth shared door failed: {}",
        String::from_utf8_lossy(&started_fourth.stderr)
    );
    let mut fourth_helpers: Vec<u32> = helpers_for_port(port)
        .into_iter()
        .filter(|one| return !third_helpers.contains(one))
        .collect();
    fourth_helpers.sort_unstable();
    assert_eq!(fourth_helpers.len(), 2);
    end_a_process(&mut fourth);
    wait_until_only_helpers(port, &third_helpers, 5);
    let answer_third = run_a_client(
        third.pid,
        folder,
        "shared-third-survives",
        port,
        b"CONNECT in-the-rules.test:443 HTTP/1.1\r\nHost: in-the-rules.test:443\r\n\r\n",
        "tunnel",
        b"ping\n",
    );
    let (head_third, body_third) = split_an_answer(&answer_third);
    assert_eq!(status_of(&head_third), 200, "{answer_third:?}");
    assert_eq!(body_third, "from-service\nping\n", "{answer_third:?}");
    end_a_container(&mut third);
    wait_until_no_helper(port, 5);
}

/// What:
/// Checks that a helper gives up its environment,
/// files and folder and gains no rights.
/// Why:
/// It must carry nothing of the program that started it.
fn check_the_cleanup_role(folder: &std::path::Path) {
    let cleanup = run_the_cleanup_role(folder);
    for expected in [
        "environment=0",
        "folder=/",
        "no-new-privs=true",
        "sentinel-closed=true",
        "marker-present=false",
    ] {
        assert!(cleanup.contains(expected), "{cleanup}");
    }
}

/// What:
/// Checks both helpers of the open door.
/// Why:
/// They work in `/`,
/// gain no rights and kept no inherited file.
fn check_the_helpers(
    sentinel: &std::path::Path,
    port: u16,
) {
    let helpers = helpers_for_port(port);
    assert!(
        helpers.len() >= 2,
        "the two helpers are running: {helpers:?}"
    );
    for pid in helpers {
        let cwd = fs::read_link(format!("/proc/{pid}/cwd")).expect("can read the folder");
        assert_eq!(cwd, PathBuf::from("/"), "the helper works in /");
        let status = fs::read_to_string(format!("/proc/{pid}/status")).expect("can read status");
        assert!(
            status.contains("NoNewPrivs:\t1"),
            "a helper gains no rights: {status}"
        );
        let entries = fs::read_dir(format!("/proc/{pid}/fd")).expect("can list files");
        for entry in entries.flatten() {
            if let Ok(target) = fs::read_link(entry.path()) {
                assert_ne!(target, sentinel, "a helper kept an inherited file");
            }
        }
    }
}

/// What:
/// Checks that a request that is not CONNECT is refused before the service.
/// Why:
/// Only a tunnel to a site may reach the service.
fn check_not_connect(
    folder: &std::path::Path,
    service: &ServiceForTheDoor,
    pid: u32,
    port: u16,
) {
    let before = requests_at_the_service(service).len();
    let answer = run_a_client(
        pid,
        folder,
        "not-connect",
        port,
        b"GET / HTTP/1.1\r\nHost: in-the-rules.test\r\n\r\n",
        "simple",
        b"",
    );
    let (head, body) = split_an_answer(&answer);
    assert_eq!(status_of(&head), 400, "{answer:?}");
    assert!(!body.trim().is_empty(), "{answer:?}");
    assert_eq!(requests_at_the_service(service).len(), before);
}

/// What:
/// Checks a site in the rules through the service with the marking header.
/// Why:
/// The service decides by the header and must see the site unchanged.
fn check_in_the_rules(
    folder: &std::path::Path,
    service: &ServiceForTheDoor,
    pid: u32,
    port: u16,
) {
    let answer = run_a_client(
        pid,
        folder,
        "in-the-rules",
        port,
        b"CONNECT in-the-rules.test:0443 HTTP/1.1\r\nHost: in-the-rules.test:443\r\nonly-in-the-rules: no\r\n\r\n",
        "tunnel",
        b"ping\n",
    );
    let (head, body) = split_an_answer(&answer);
    assert_eq!(status_of(&head), 200, "{answer:?}");
    assert_eq!(body, "from-service\nping\n", "{answer:?}");
    let asked = requests_at_the_service(service);
    assert!(
        asked.iter().any(|one| {
            return one.starts_with("CONNECT in-the-rules.test:443 HTTP/1.1\r\n")
                && one
                    .to_ascii_lowercase()
                    .contains("only-in-the-rules: yes\r\n")
                && !one.to_ascii_lowercase().contains("only-in-the-rules: no");
        }),
        "{asked:?}"
    );
}

/// What:
/// Checks a 421 site found through the hosts file inside the container.
/// Why:
/// The hosts file of the container is the one that answers.
fn check_found_by_hosts(
    folder: &std::path::Path,
    pid: u32,
    port: u16,
) {
    let answer = run_a_client(
        pid,
        folder,
        "found-by-hosts",
        port,
        b"CONNECT found.by.hosts:18080 HTTP/1.1\r\nHost: found.by.hosts:18080\r\n\r\n",
        "tunnel",
        b"ping\n",
    );
    let (head, body) = split_an_answer(&answer);
    assert_eq!(status_of(&head), 200, "{answer:?}");
    assert_eq!(body, "from-container\nping\n", "{answer:?}");
}

/// What:
/// Checks a 421 site found through the names file inside the container.
/// Why:
/// The names file of the container names the resolver inside it.
fn check_found_by_names(
    folder: &std::path::Path,
    pid: u32,
    port: u16,
) {
    let answer = run_a_client(
        pid,
        folder,
        "found-by-names",
        port,
        b"CONNECT found.by.names:18080 HTTP/1.1\r\nHost: found.by.names:18080\r\n\r\n",
        "tunnel",
        b"ping\n",
    );
    let (head, body) = split_an_answer(&answer);
    assert_eq!(status_of(&head), 200, "{answer:?}");
    assert_eq!(body, "from-container\nping\n", "{answer:?}");
}

/// What:
/// Checks an address in brackets outside of the rules.
/// Why:
/// The address must be given to the resolver without its brackets.
fn check_a_bracketed_address(
    folder: &std::path::Path,
    pid: u32,
    port: u16,
) {
    let answer = run_a_client(
        pid,
        folder,
        "bracketed-address",
        port,
        b"CONNECT [::1]:18080 HTTP/1.1\r\nHost: [::1]:18080\r\n\r\n",
        "tunnel",
        b"ping\n",
    );
    let (head, body) = split_an_answer(&answer);
    assert_eq!(status_of(&head), 200, "{answer:?}");
    assert_eq!(body, "from-ipv6\nping\n", "{answer:?}");
}

/// What:
/// Checks that more connections than the old bound all get their answer.
/// Why:
/// A package manager opens more than 64 connections at once.
fn check_more_connections_than_the_old_bound(
    folder: &std::path::Path,
    pid: u32,
    port: u16,
) {
    let answer = run_a_client(
        pid,
        folder,
        "many-at-once",
        port,
        b"CONNECT found.by.names:18080 HTTP/1.1\r\nHost: found.by.names:18080\r\n\r\n",
        "many_at_once",
        b"",
    );
    let text = String::from_utf8_lossy(&answer);
    assert_eq!(text, "failed=0\n", "{text}");
}

/// What:
/// Checks that a connection at the bound waits until another one ends.
/// Why:
/// Connections wait in the listener's queue instead of getting a 502.
fn check_the_door_waits_at_its_bound(
    folder: &std::path::Path,
    program: &str,
    names: &std::path::Path,
    hosts: &std::path::Path,
    port: u16,
) {
    let mut bounded = start_a_container(folder, "bounded");
    wait_for_a_file(&bounded.ready, 5);
    let started = run_the_door_command_with_open_file_limit(
        program,
        port,
        bounded.pid,
        names,
        hosts,
        folder,
        Some((BOUNDED_DOOR_SOFT_OPEN_FILES, BOUNDED_DOOR_HARD_OPEN_FILES)),
    );
    assert!(
        started.success,
        "the bounded door failed: {}",
        String::from_utf8_lossy(&started.stderr)
    );
    let mut holders: Vec<std::process::Child> = Vec::new();
    for index in 0..BOUNDED_DOOR_CONNECTIONS {
        let name = format!("bounded-holder-{index}");
        holders.push(start_a_holding_client(
            bounded.pid,
            folder,
            &name,
            port,
            b"CONNECT partial",
        ));
    }
    // The kernel hands connections to the door in the order they were made, and every holder's stands by now.
    let (mut fifth, fifth_response) = start_a_client(
        bounded.pid,
        folder,
        "bounded-fifth",
        port,
        b"CONNECT in-the-rules.test:443 HTTP/1.1\r\nHost: in-the-rules.test:443\r\n\r\n",
        "tunnel",
        b"ping\n",
    );
    // A door without a bound answers within this pause. A slow computer can only hide that, never turn the test red.
    std::thread::sleep(Duration::from_millis(200));
    let waited: bool = !fifth_response.exists();
    if waited {
        if let Some(holder) = holders.first_mut() {
            let _ = holder.kill();
            let _ = wait_for_a_child(holder, 5);
        }
        let status = wait_for_a_child(&mut fifth, 5);
        assert!(status.success(), "the fifth client failed with {status}");
    }
    let fifth_answer = if waited {
        fs::read(&fifth_response).expect("the fifth client wrote its answer")
    } else {
        Vec::new()
    };
    for holder in &mut holders {
        if holder.try_wait().expect("can look at the holder").is_none() {
            let _ = holder.kill();
            let _ = wait_for_a_child(holder, 5);
        }
    }
    if fifth.try_wait().expect("can look at the fifth").is_none() {
        let _ = fifth.kill();
        let _ = wait_for_a_child(&mut fifth, 5);
    }
    end_a_container(&mut bounded);
    wait_until_no_helper(port, 5);
    assert!(
        waited,
        "a connection at the bound must wait for a free place"
    );
    let (head, body) = split_an_answer(&fifth_answer);
    assert_eq!(status_of(&head), 200, "{fifth_answer:?}");
    assert_eq!(body, "from-service\nping\n", "{fifth_answer:?}");
}

/// What:
/// Checks that a site whose lookup hangs does not hold another site.
/// Why:
/// Each connection must get its answer without waiting for another one.
fn check_a_hanging_site_does_not_hold_another(
    folder: &std::path::Path,
    pid: u32,
    port: u16,
) {
    let (mut hanging, _response) = start_a_client(
        pid,
        folder,
        "hanging-lookup",
        port,
        b"CONNECT hangs.by.names:18080 HTTP/1.1\r\nHost: hangs.by.names:18080\r\n\r\n",
        "simple",
        b"",
    );
    std::thread::sleep(Duration::from_millis(200));
    let second = run_a_client(
        pid,
        folder,
        "while-lookup-hangs",
        port,
        b"CONNECT found.by.names:18080 HTTP/1.1\r\nHost: found.by.names:18080\r\n\r\n",
        "tunnel",
        b"ping\n",
    );
    let _ = hanging.kill();
    let _ = wait_for_a_child(&mut hanging, 5);
    let (head, body) = split_an_answer(&second);
    assert_eq!(status_of(&head), 200, "{second:?}");
    assert_eq!(body, "from-container\nping\n", "{second:?}");
}

/// What:
/// Checks that a name only this computer knows is not resolved.
/// Why:
/// The settings of the container replace the host's files.
fn check_other_names_refused(
    folder: &std::path::Path,
    pid: u32,
    port: u16,
) {
    let answer = run_a_client(
        pid,
        folder,
        "host-names-only",
        port,
        b"CONNECT localhost:18080 HTTP/1.1\r\nHost: localhost:18080\r\n\r\n",
        "simple",
        b"",
    );
    let (head, body) = split_an_answer(&answer);
    assert_eq!(status_of(&head), 502, "{answer:?}");
    assert!(body.contains("not in the rules"), "{answer:?}");
    assert!(
        body.contains("cannot be reached") || body.contains("looked up"),
        "{answer:?}"
    );
}

/// What:
/// Checks that any other service answer becomes a 502 with what was wrong.
/// Why:
/// Only 200 and 421 have meanings at the door.
fn check_service_refused(
    folder: &std::path::Path,
    pid: u32,
    port: u16,
) {
    let answer = run_a_client(
        pid,
        folder,
        "service-refused",
        port,
        b"CONNECT refused.test:443 HTTP/1.1\r\nHost: refused.test:443\r\n\r\n",
        "simple",
        b"",
    );
    let (head, body) = split_an_answer(&answer);
    assert_eq!(status_of(&head), 502, "{answer:?}");
    assert!(body.contains("403"), "{answer:?}");
}

/// What:
/// Checks that a request longer than the limit is refused.
/// Why:
/// The door reads only a bounded amount of a request.
fn check_a_long_request(
    folder: &std::path::Path,
    pid: u32,
    port: u16,
) {
    let mut long_request: Vec<u8> = b"GET / HTTP/1.1\r\nX: ".to_vec();
    long_request.resize(LONGEST_REQUEST + 64, b'a');
    let answer = run_a_client(pid, folder, "too-long", port, &long_request, "simple", b"");
    let (head, body) = split_an_answer(&answer);
    assert_eq!(status_of(&head), 400, "{answer:?}");
    assert!(body.contains("longer than"), "{answer:?}");
}

/// What:
/// Checks that a site without a service becomes a 502 that says so.
/// Why:
/// The door never falls back to the container when the service is gone.
fn check_no_service(
    folder: &std::path::Path,
    program: &str,
    names: &std::path::Path,
    hosts: &std::path::Path,
) {
    let none_port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a port is chosen");
        let chosen = listener.local_addr().expect("has an address").port();
        drop(listener);
        chosen
    };
    let mut second = start_a_container(folder, "second");
    wait_for_a_file(&second.ready, 5);
    let started: CommandEnd =
        run_the_door_command(program, none_port, second.pid, names, hosts, folder);
    assert!(
        started.success,
        "the second door failed: {}",
        String::from_utf8_lossy(&started.stderr)
    );
    let answer = run_a_client(
        second.pid,
        folder,
        "no-service",
        none_port,
        b"CONNECT in-the-rules.test:443 HTTP/1.1\r\nHost: in-the-rules.test:443\r\n\r\n",
        "simple",
        b"",
    );
    let (head, body) = split_an_answer(&answer);
    assert_eq!(status_of(&head), 502, "{answer:?}");
    assert!(body.contains("service"), "{answer:?}");
    assert!(body.contains("could not be reached"), "{answer:?}");
    end_a_container(&mut second);
    wait_until_no_helper(none_port, 5);
}

/// What:
/// Checks that killing the container ends both helpers.
/// Why:
/// A pidfd rings also when the container is killed.
fn check_killed_container(
    folder: &std::path::Path,
    program: &str,
    names: &std::path::Path,
    hosts: &std::path::Path,
    port: u16,
) {
    let mut third: StartedContainer = start_a_container(folder, "third");
    wait_for_a_file(&third.ready, 5);
    let started = run_the_door_command(program, port, third.pid, names, hosts, folder);
    assert!(
        started.success,
        "the third door failed: {}",
        String::from_utf8_lossy(&started.stderr)
    );
    assert!(!helpers_for_port(port).is_empty());
    kill_a_container(&mut third);
    wait_until_no_helper(port, 5);
    assert!(
        !certificates_folder(folder, third.pid).exists(),
        "the certificate folder of the killed container stays"
    );
}

/// What:
/// Checks that a container that ends right after the door opens leaves nothing.
/// Why:
/// The helper must watch the container from the start.
fn check_a_quick_end(
    folder: &std::path::Path,
    program: &str,
    names: &std::path::Path,
    hosts: &std::path::Path,
    port: u16,
) {
    let mut fourth = start_a_container(folder, "fourth");
    wait_for_a_file(&fourth.ready, 5);
    let started = run_the_door_command(program, port, fourth.pid, names, hosts, folder);
    assert!(
        started.success,
        "the fourth door failed: {}",
        String::from_utf8_lossy(&started.stderr)
    );
    end_a_container(&mut fourth);
    wait_until_no_helper(port, 5);
}
