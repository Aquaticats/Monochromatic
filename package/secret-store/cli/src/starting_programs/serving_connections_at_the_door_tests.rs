//! What:
//! Tests that each connection at the door gets only its own answer.
//! Why:
//! A late answer or a waiting site must not reach another connection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('serving connections at the door', () => {});
//! ```

/// What:
/// Reading and writing on connections.
/// Why:
/// The test reads the marker that names the site it reached.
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
/// Files and folders.
/// Why:
/// The test's helper writes its chosen port and fills its descriptor table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync, renameSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Starting the helper process and using its streams.
/// Why:
/// A resource limit belongs to a whole process,
/// so the test gives it to a child of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};

/// What:
/// Addresses and connections.
/// Why:
/// The helper and the two sites use real local sockets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer, connect } from 'node:net';
/// ```
use std::net::{
    SocketAddr,
    TcpListener,
    TcpStream,
};

/// What:
/// Borrowed and owned file numbers.
/// Why:
/// The socket of the site is handed through the helper connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number.
/// ```
use std::os::fd::{
    AsFd,
    OwnedFd,
};

/// What:
/// A folder for one test.
/// Why:
/// The child helper reports its port and readiness through a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// A connection within this computer.
/// Why:
/// It stands in for the connection between the two helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// Sharing the helper connection between the test's calls.
/// Why:
/// Both requests use the same connection to the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript runs on one thread.
/// ```
use std::sync::Mutex;

/// What:
/// A thread that runs beside the test.
/// Why:
/// The helper must answer while the test waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// What:
/// A length of time.
/// Why:
/// The timeout for the first site is short so the test stays quick.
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
/// The function under test.
/// Why:
/// It asks the helper inside for a connection to one site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { reachFromInside } from './serving_connections_at_the_door.ts';
/// ```
use super::{
    reach_from_inside,
    serve_the_door,
};

/// What:
/// The pieces that carry sockets and messages between the helpers.
/// Why:
/// The stand-in helper speaks both the old and the new form of a request,
/// so the same test shows the defect and the fixed behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { receiveSockets, sendSockets } from './sockets_and_mounts_between_namespaces.ts';
/// ```
use crate::starting_programs::sockets_and_mounts_between_namespaces::{
    receive_sockets,
    send_sockets,
};

/// What:
/// How long the slow site waits before its answer.
/// Why:
/// It must outlast the short timeout of the request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SLOW_ANSWER = 300;
/// ```
const SLOW_ANSWER: Duration = Duration::from_millis(300);

/// What:
/// How long the request waits for its answer.
/// Why:
/// It must give up before the slow site answers,
/// without waiting for the door's full limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_WAIT = 100;
/// ```
const SHORT_WAIT: Duration = Duration::from_millis(100);

/// What:
/// Starts a site that sends one marker byte and closes.
/// Why:
/// The marker shows which site a connection reached.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startASite(marker: number): Address;
/// ```
fn start_a_site(marker: u8) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a site listens");
    let address = listener.local_addr().expect("the site has an address");
    thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let _ = stream.write_all(&[marker]);
    });
    return address;
}

/// What:
/// Reads one line from a helper connection.
/// Why:
/// The new form of a request carries one line naming its site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readALine(stream: Socket): Promise<string>;
/// ```
fn read_a_line(stream: &mut UnixStream) -> String {
    let mut line: Vec<u8> = Vec::new();
    let mut one = [0u8; 1];
    loop {
        match stream.read(&mut one) {
            Ok(0) => break,
            Ok(_) => {
                line.push(one[0]);
                if one[0] == b'\n' {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let text: String = String::from_utf8_lossy(&line).into_owned();
    return text.trim_end().to_owned();
}

/// What:
/// Plays the helper inside the container for the test.
/// Why:
/// It answers the slow site late and the fast site at once,
/// over the connection the outer helper gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerAsTheInnerHelper(channel: Socket, slow: Address, fast: Address): void;
/// ```
fn answer_as_the_inner_helper(
    mut channel: UnixStream,
    slow: SocketAddr,
    fast: SocketAddr,
) {
    let mut message = [0u8; 4096];
    loop {
        let (received, sockets) = match receive_sockets(&channel, &mut message) {
            Ok(answer) => answer,
            Err(_) => return,
        };
        if received == 0 && sockets.is_empty() {
            return;
        }
        let Ok([request_descriptor]) = <[OwnedFd; 1]>::try_from(sockets) else {
            let text: String = String::from_utf8_lossy(&message[..received]).into_owned();
            let authority: String = text.trim().to_owned();
            let target: SocketAddr = if authority.starts_with("slow.") {
                thread::sleep(SLOW_ANSWER);
                slow
            } else {
                fast
            };
            match TcpStream::connect(target) {
                Ok(stream) => {
                    let _ = send_sockets(&channel, b"C", &[stream.as_fd()]);
                }
                Err(_) => {
                    let _ = channel.write_all(b"Eno site\n");
                }
            }
            continue;
        };
        let mut request = UnixStream::from(request_descriptor);
        let authority: String = read_a_line(&mut request);
        let target: SocketAddr = if authority.starts_with("slow.") {
            thread::sleep(SLOW_ANSWER);
            slow
        } else {
            fast
        };
        match TcpStream::connect(target) {
            Ok(stream) => {
                let _ = send_sockets(&request, b"C", &[stream.as_fd()]);
            }
            Err(_) => {
                let _ = request.write_all(b"Eno site\n");
            }
        }
    }
}

/// What:
/// A late answer after a timeout does not become the answer of the next request.
/// Why:
/// The next request must reach its own site,
/// not the site of the timed out one.
#[test]
fn a_late_answer_does_not_go_to_the_next_request() {
    let slow = start_a_site(b'A');
    let fast = start_a_site(b'B');
    let (outer, inner) = UnixStream::pair().expect("the helper pair is made");
    let helper = thread::spawn(move || {
        answer_as_the_inner_helper(inner, slow, fast);
    });
    let channel = Mutex::new(outer);
    let started = Instant::now();
    let first = reach_from_inside(&channel, "slow.test:443", SHORT_WAIT);
    let first_failed = first.is_err();
    let first_fast = started.elapsed() < Duration::from_secs(2);
    thread::sleep(SLOW_ANSWER);
    let second = reach_from_inside(&channel, "fast.test:443", SHORT_WAIT);
    let mut marker = [0u8; 1];
    let marker_result = match second {
        Ok(mut stream) => stream.read(&mut marker).map(|read| {
            assert_eq!(read, 1, "the fast site sends its marker");
            return marker[0];
        }),
        Err(words) => Err(std::io::Error::other(words)),
    };
    drop(channel);
    let _ = helper.join();
    assert!(first_failed, "the slow site must time out");
    assert!(first_fast, "the timeout uses the short wait given to it");
    assert_eq!(
        marker_result.expect("the next request reaches its own site"),
        b'B',
        "the next request must reach the fast site, not the late slow site"
    );
}

/// What:
/// How the child helper learns which folder to use.
/// Why:
/// A resource limit belongs to a whole process,
/// so this test runs the door in a child of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_VARIABLE = 'SECRET_DOOR_ACCEPT_TEST_FOLDER';
/// ```
const FOLDER_VARIABLE: &str = "SECRET_DOOR_ACCEPT_TEST_FOLDER";

/// What:
/// How many open files the child helper allows itself.
/// Why:
/// A small limit can be filled to the last descriptor,
/// which makes the next accept fail while the door goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCEPT_TEST_OPEN_FILES = 64;
/// ```
const ACCEPT_TEST_OPEN_FILES: u64 = 64;

/// What:
/// How long the child helper waits before freeing a descriptor.
/// Why:
/// The first connection reaches the failed accept before a place is free again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FREE_AFTER_FAILED_ACCEPT = 500;
/// ```
const FREE_AFTER_FAILED_ACCEPT: Duration = Duration::from_millis(500);

/// What:
/// How long the test waits for a child's file or answer.
/// Why:
/// Nothing in the test waits for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_DEADLINE = 5;
/// ```
const CHILD_DEADLINE: Duration = Duration::from_secs(5);

/// What:
/// The full name of the ignored helper test.
/// Why:
/// The test starts itself again to run that one test in a fresh process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function helperTestName(): string;
/// ```
fn helper_test_name() -> String {
    let module = module_path!();
    let without_crate = module.strip_prefix("secret_store::").unwrap_or(module);
    return format!("{without_crate}::serves_as_the_door_with_no_free_file");
}

/// What:
/// The child process that serves the door with no free descriptor.
/// Why:
/// Its failed accept must not end the door for the next ordinary connection.
#[test]
#[ignore = "run as a helper process by the accept error test"]
fn serves_as_the_door_with_no_free_file() {
    let Ok(folder_text) = std::env::var(FOLDER_VARIABLE) else {
        return;
    };
    let folder = std::path::PathBuf::from(folder_text);
    let limit = libc::rlimit {
        rlim_cur: ACCEPT_TEST_OPEN_FILES,
        rlim_max: ACCEPT_TEST_OPEN_FILES,
    };
    // SAFETY: this is a fresh helper process and `limit` lives until the call returns.
    assert_eq!(
        unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const limit) },
        0
    );
    let listener = TcpListener::bind("127.0.0.1:0").expect("the door listens");
    let port = listener
        .local_addr()
        .expect("the door has an address")
        .port();
    let (channel_outer, _channel_inner) = UnixStream::pair().expect("a helper channel is made");
    let (_pid_hold, pid_reader) = UnixStream::pair().expect("a pidfd stand-in is made");
    let pidfd: OwnedFd = pid_reader.into();
    thread::spawn(move || {
        let _ = serve_the_door(port, listener, pidfd, channel_outer);
    });
    thread::sleep(Duration::from_millis(100));
    let temporary = folder.join("ready.tmp");
    let ready = folder.join("ready");
    let mut ready_file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&temporary)
        .expect("the ready file opens");
    let mut filler: Vec<fs::File> = Vec::new();
    loop {
        match fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/null")
        {
            Ok(file) => filler.push(file),
            Err(problem)
                if problem.raw_os_error() == Some(libc::EMFILE)
                    || problem.raw_os_error() == Some(libc::ENFILE) =>
            {
                break;
            }
            Err(problem) => panic!("a descriptor cannot be filled: {problem}"),
        }
    }
    writeln!(ready_file, "{port}").expect("the ready file is written");
    ready_file.flush().expect("the ready file is flushed");
    drop(ready_file);
    filler.push(
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/null")
            .expect("the freed descriptor is filled again"),
    );
    fs::rename(&temporary, &ready).expect("the ready file appears");
    thread::sleep(FREE_AFTER_FAILED_ACCEPT);
    let _ = filler.pop();
    thread::sleep(Duration::from_millis(200));
    let _ = filler.pop();
    loop {
        thread::sleep(Duration::from_secs(1));
    }
}

/// What:
/// A connection that ends before it is accepted,
/// then an ordinary one.
/// Why:
/// A failed accept,
/// such as a moment without a free descriptor,
/// must not end the door for the whole container.
#[test]
fn a_failed_accept_does_not_end_the_door() {
    let folder = fixture("door-accept-error");
    let ready = folder.join("ready");
    let role = helper_test_name();
    let program = std::env::current_exe().expect("the test binary path");
    let mut child = Command::new(program)
        .args(["--ignored", "--nocapture", "--exact", &role])
        .env(FOLDER_VARIABLE, &folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the helper process starts");
    let started = Instant::now();
    while !ready.is_file() {
        if started.elapsed() > CHILD_DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the helper process did not become ready");
        }
        thread::sleep(Duration::from_millis(10));
    }
    let port: u16 = fs::read_to_string(&ready)
        .expect("the helper wrote its port")
        .trim()
        .parse()
        .expect("the port is a number");
    let address: SocketAddr = format!("127.0.0.1:{port}")
        .parse()
        .expect("the address is valid");
    let first = TcpStream::connect(address).expect("the first client connects");
    drop(first);
    thread::sleep(FREE_AFTER_FAILED_ACCEPT);
    let answer = match TcpStream::connect(address) {
        Ok(mut stream) => {
            let _ = stream.set_read_timeout(Some(CHILD_DEADLINE));
            let _ = stream.set_write_timeout(Some(CHILD_DEADLINE));
            let sent = stream.write_all(b"GET / HTTP/1.1\r\n\r\n");
            let mut response: Vec<u8> = Vec::new();
            if sent.is_ok() {
                let _ = stream.read_to_end(&mut response);
            }
            Ok(response)
        }
        Err(problem) => Err(problem),
    };
    let _ = child.kill();
    let _ = child.wait();
    let response = answer.expect("the ordinary connection reaches the door");
    let text = String::from_utf8_lossy(&response);
    assert!(text.starts_with("HTTP/1.1 400 Bad Request\r\n"), "{text}");
}
