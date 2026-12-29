//! What:
//! Tests the door inside a container's network with real processes and connections.
//! Why:
//! The door runs as a hook,
//! forks a helper and enters another network,
//! which only real calls can show.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the door inside a container', () => {});
//! ```

/// What:
/// Files and folders.
/// Why:
/// The test folder holds names,
/// hosts and captured output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Reading and writing connections and files.
/// Why:
/// The client and the cleanup helper talk over real files and sockets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams.
/// ```
use std::io::{
    Read,
    Write,
};

/// What:
/// Addresses,
/// connections and packets in the container's network.
/// Why:
/// The container role serves one target site and name lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer, dgram } from 'node:net';
/// ```
use std::net::{
    Ipv4Addr,
    Ipv6Addr,
    TcpListener,
    TcpStream,
    UdpSocket,
};

/// What:
/// The type for paths that own their text.
/// Why:
/// The role reads its folder and result files from the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// Starting programs.
/// Why:
/// The outer test starts the isolated world.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
/// A length of time.
/// Why:
/// Nothing in the test waits for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// A folder for one test,
/// deleted afterwards.
/// Why:
/// Every test has files of its own in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The limits and steps under test.
/// Why:
/// The client and the cleanup helper test the same code the door uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { giveUpWhatAHelperDoesNotNeed, switchTheNetworkOn } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::starting_programs::{
    sockets_and_mounts_between_namespaces::switch_the_network_on,
    what_a_helper_gives_up::give_up_what_a_helper_does_not_need,
};

/// What:
/// The roles and helpers of the door tests.
/// Why:
/// Each role runs in its own process and network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLIENT_ROLE, CONTAINER_ROLE, CONTAINER_TARGET_PORT, NAMES_PORT, WORLD_ROLE, sendATunnelBanner } from './the_door_actors.ts';
/// ```
use crate::the_door_actors::{
    CONTAINER_TARGET_PORT,
    WORLD_ROLE,
    send_a_banner_and_echo,
};

/// The test runs the whole world inside its own user,
/// network,
/// mount and process namespaces.
#[test]
fn the_door_works_inside_a_container_like_place() {
    let folder = fixture("a-door-inside-a-container");
    let program = env!("CARGO_BIN_EXE_secret");
    let program_path = std::env::current_exe().expect("the test binary path");
    let stdout_path = folder.join("world-stdout");
    let stderr_path = folder.join("world-stderr");
    let stdout_file = fs::File::create(&stdout_path).expect("the output file opens");
    let stderr_file = fs::File::create(&stderr_path).expect("the error file opens");
    let mut world = Command::new("unshare")
        .args([
            "--user",
            "--map-root-user",
            "--mount",
            "--propagation",
            "private",
            "--net",
            "--pid",
            "--fork",
            "--mount-proc",
            program_path.to_str().expect("a UTF-8 test path"),
            "--ignored",
            "--nocapture",
            "--exact",
            WORLD_ROLE,
        ])
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", &folder)
        .env("LANG", "C.UTF-8")
        .env("SECRET_DOOR_TEST_FOLDER", &folder)
        .env("SECRET_DOOR_TEST_PROGRAM", program)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout_file))
        .stderr(Stdio::from(stderr_file))
        .spawn()
        .expect("the test world starts");
    let started = Instant::now();
    let status = loop {
        if let Some(status) = world.try_wait().expect("can look at the world") {
            break status;
        }
        if started.elapsed() > Duration::from_secs(90) {
            let _ = world.kill();
            panic!("the test world did not end");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let out = fs::read_to_string(&stdout_path).unwrap_or_default();
    let err = fs::read_to_string(&stderr_path).unwrap_or_default();
    assert!(
        status.success(),
        "the test world failed with {status}\nstdout:\n{out}\nstderr:\n{err}"
    );
}

/// What:
/// The first process of the test's own namespaces.
/// Why:
/// It starts the service,
/// containers,
/// clients and hook commands.
#[test]
#[ignore = "run as a helper process by the door tests"]
fn serves_as_the_door_world_fixture() {
    let Ok(folder) = std::env::var("SECRET_DOOR_TEST_FOLDER") else {
        return;
    };
    crate::the_door_cases::run_the_world(&folder);
}

/// What:
/// A process in the container's network.
/// Why:
/// It serves a target site and name lookup for the container side of the door.
#[test]
#[ignore = "run as a helper process by the door tests"]
fn serves_as_the_container_fixture() {
    if std::env::var("SECRET_DOOR_TEST_FOLDER").is_err() {
        return;
    }
    if std::env::var("SECRET_DOOR_TEST_EXIT_AT_ONCE").as_deref() == Ok("1") {
        return;
    }
    switch_the_network_on().expect("the container network turns on");
    let target = TcpListener::bind((Ipv4Addr::LOCALHOST, CONTAINER_TARGET_PORT))
        .expect("the container target listens");
    std::thread::spawn(move || {
        for incoming in target.incoming() {
            let Ok(mut stream) = incoming else {
                return;
            };
            std::thread::spawn(move || {
                send_a_banner_and_echo(&mut stream, b"from-container\n");
            });
        }
    });
    let target_six = TcpListener::bind((Ipv6Addr::LOCALHOST, CONTAINER_TARGET_PORT))
        .expect("the container target listens on the address in brackets");
    std::thread::spawn(move || {
        for incoming in target_six.incoming() {
            let Ok(mut stream) = incoming else {
                return;
            };
            std::thread::spawn(move || {
                send_a_banner_and_echo(&mut stream, b"from-ipv6\n");
            });
        }
    });
    let names = UdpSocket::bind((Ipv4Addr::LOCALHOST, crate::the_door_actors::NAMES_PORT))
        .expect("the container name server listens");
    std::thread::spawn(move || answer_name_questions(names));
    let ready =
        PathBuf::from(std::env::var("SECRET_DOOR_TEST_READY").expect("the ready file is named"));
    fs::write(&ready, "ready").expect("the ready file is written");
    let mut sink = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut sink);
}

/// What:
/// Answers the name questions of the container's resolver.
/// Why:
/// Only `found.by.names` gets an address,
/// so name lookup proves the names file is used.
fn answer_name_questions(socket: UdpSocket) {
    let mut packet = [0u8; 512];
    loop {
        let Ok((length, from)) = socket.recv_from(&mut packet) else {
            return;
        };
        let Some(reply) = dns_reply(&packet[..length]) else {
            continue;
        };
        let _ = socket.send_to(&reply, from);
    }
}

/// What:
/// Builds one DNS answer or a refusal for a question.
/// Why:
/// The resolver must answer for one name of the names file and refuse other names.
fn dns_reply(query: &[u8]) -> Option<Vec<u8>> {
    if query.len() < 12 {
        return None;
    }
    let mut at = 12;
    let mut name = String::new();
    while at < query.len() && query[at] != 0 {
        let length = query[at] as usize;
        if length == 0 || at + 1 + length > query.len() {
            return None;
        }
        let label = std::str::from_utf8(&query[at + 1..at + 1 + length]).ok()?;
        name.push_str(label);
        name.push('.');
        at += 1 + length;
    }
    if at >= query.len() {
        return None;
    }
    let question_end = at + 1 + 4;
    if question_end > query.len() {
        return None;
    }
    let kind = u16::from_be_bytes([query[question_end - 4], query[question_end - 3]]);
    if name.eq_ignore_ascii_case("hangs.by.names.") && kind == 1 {
        return None;
    }
    let found = name.eq_ignore_ascii_case("found.by.names.") && kind == 1;
    let mut reply: Vec<u8> = Vec::new();
    reply.extend_from_slice(&query[0..2]);
    if found {
        reply.extend_from_slice(&[0x81, 0x80, 0, 1, 0, 1, 0, 0, 0, 0]);
    } else {
        reply.extend_from_slice(&[0x81, 0x83, 0, 1, 0, 0, 0, 0, 0, 0]);
    }
    reply.extend_from_slice(&query[12..question_end]);
    if found {
        reply.extend_from_slice(&[0xc0, 0x0c, 0, 1, 0, 1, 0, 0, 0, 60, 0, 4, 127, 0, 0, 1]);
    }
    return Some(reply);
}

/// What:
/// A program in the container's network that talks to the door.
/// Why:
/// It sends one request and records the answer for the test.
#[test]
#[ignore = "run as a helper process by the door tests"]
fn serves_as_the_door_client_fixture() {
    let Ok(request_file) = std::env::var("SECRET_DOOR_TEST_REQUEST") else {
        return;
    };
    let request = fs::read(&request_file).expect("the request is read");
    let after = fs::read(std::env::var("SECRET_DOOR_TEST_AFTER").expect("after is named"))
        .expect("the after text is read");
    let response_path = PathBuf::from(
        std::env::var("SECRET_DOOR_TEST_RESPONSE").expect("the response file is named"),
    );
    let port: u16 = std::env::var("SECRET_DOOR_TEST_PORT")
        .expect("the port is named")
        .parse()
        .expect("the port is a number");
    let mode = std::env::var("SECRET_DOOR_TEST_MODE").expect("the mode is named");
    let address = (Ipv4Addr::LOCALHOST, port);
    let limit = Some(Duration::from_secs(3));
    let mut response: Vec<u8> = Vec::new();
    if mode == "hold" {
        let mut stream = TcpStream::connect(address).expect("the holder connects");
        let _ = stream.write_all(&request);
        // The file tells the test that this connection stands.
        fs::write(&response_path, "connected").expect("the holder says that it is connected");
        loop {
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    if mode == "many_at_once" {
        let mut held: Vec<TcpStream> = Vec::new();
        for _ in 0..crate::the_door_actors::MORE_CONNECTIONS_THAN_THE_OLD_BOUND {
            let stream = TcpStream::connect(address).expect("a holder connects");
            stream.set_read_timeout(limit).expect("has a timeout");
            stream.set_write_timeout(limit).expect("has a timeout");
            held.push(stream);
        }
        std::thread::sleep(Duration::from_millis(300));
        let mut failed: usize = 0;
        for mut stream in held {
            let _ = stream.write_all(&request);
            let mut head: Vec<u8> = Vec::new();
            let mut one = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") && head.len() < 4096 {
                match stream.read(&mut one) {
                    Ok(1) => head.push(one[0]),
                    _ => break,
                }
            }
            let text = String::from_utf8_lossy(&head);
            let status = text.split_whitespace().nth(1).unwrap_or("0");
            if status != "200" {
                failed += 1;
            }
        }
        response.extend_from_slice(format!("failed={failed}\n").as_bytes());
    } else if mode == "tunnel" {
        let mut stream = TcpStream::connect(address).expect("the client connects");
        stream.set_read_timeout(limit).expect("has a timeout");
        stream.set_write_timeout(limit).expect("has a timeout");
        stream.write_all(&request).expect("the request goes");
        let mut one = [0u8; 1];
        while !response.ends_with(b"\r\n\r\n") {
            match stream.read(&mut one) {
                Ok(0) => break,
                Ok(_) => response.push(one[0]),
                Err(_) => break,
            }
        }
        let text = String::from_utf8_lossy(&response);
        let head = text.split("\r\n\r\n").next().unwrap_or_default();
        let status = head.split_whitespace().nth(1).unwrap_or("0");
        if status == "200" {
            let header_end = response.len();
            stream.write_all(&after).expect("the after text goes");
            let mut buffer = [0u8; 4096];
            loop {
                match stream.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(read) => {
                        response.extend_from_slice(&buffer[..read]);
                        if response[header_end..].ends_with(&after) {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        }
    } else {
        let mut stream = TcpStream::connect(address).expect("the client connects");
        stream.set_read_timeout(limit).expect("has a timeout");
        stream.set_write_timeout(limit).expect("has a timeout");
        let _ = stream.write_all(&request);
        let mut buffer = [0u8; 4096];
        loop {
            match stream.read(&mut buffer) {
                Ok(0) => break,
                Ok(read) => response.extend_from_slice(&buffer[..read]),
                Err(_) => break,
            }
        }
    }
    fs::write(&response_path, response).expect("the response is written");
}

/// What:
/// A process that checks what a helper gives up.
/// Why:
/// It starts with an environment,
/// a folder and an inherited file and reports what remains after cleanup.
#[test]
#[ignore = "run as a helper process by the door tests"]
fn serves_as_the_cleanup_fixture() {
    let Ok(result_text) = std::env::var("SECRET_DOOR_TEST_RESULT") else {
        return;
    };
    let result_path = PathBuf::from(result_text);
    let sentinel_number: i32 = std::env::var("SECRET_DOOR_TEST_SENTINEL_NUMBER")
        .expect("the sentinel number is named")
        .parse()
        .expect("the sentinel number is a number");
    give_up_what_a_helper_does_not_need(&[]).expect("the helper gives up what it does not need");
    let environment = std::env::vars_os().count();
    let folder = std::env::current_dir()
        .expect("the folder can be read")
        .display()
        .to_string();
    let no_new_privs = rustix::thread::no_new_privs().unwrap_or(false);
    // SAFETY: the number names an inherited file; asking about it touches nothing.
    let sentinel_closed = unsafe { libc::fcntl(sentinel_number, libc::F_GETFD) } == -1;
    let marker_present = std::env::var_os("SECRET_DOOR_TEST_MARKER").is_some();
    let mut result = fs::File::create(&result_path).expect("the result file opens");
    writeln!(
        result,
        "environment={environment}\nfolder={folder}\nno-new-privs={no_new_privs}\nsentinel-closed={sentinel_closed}\nmarker-present={marker_present}"
    )
    .expect("the result is written");
}
