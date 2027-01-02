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
/// It asks the helper inside the container for a connection to one site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { reachFromInside } from './answering_a_connection_at_the_door.ts';
/// ```
use crate::starting_programs::answering_a_connection_at_the_door::reach_from_inside;

/// What:
/// The function under test.
/// Why:
/// It asks the helper inside for a connection to one site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { reachFromInside } from './serving_connections_at_the_door.ts';
/// ```
use super::serve_the_door;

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
/// The one line every refused connection at the door gets.
/// Why:
/// The tests check the exact words the door promises.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REFUSAL_SENTENCE } from './a_request_at_the_door.ts';
/// ```
use crate::starting_programs::a_request_at_the_door::REFUSAL_SENTENCE;

/// What:
/// How many connections the door serves at once from an open file limit.
/// Why:
/// The capacity state opens exactly that many silent clients before probing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mostConnectionsAtOnce } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::limits_of_the_door::most_connections_at_once;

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
        let _ = serve_the_door(port, listener, pidfd, channel_outer, A_PLACE_IS_WAITED_FOR);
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
    // What:
    // Two waits, because the helper frees one descriptor after one wait and the next 200 ms later.
    // Why:
    // The door now refuses at a failed accept at once, so the ordinary connection needs a free descriptor.
    thread::sleep(FREE_AFTER_FAILED_ACCEPT * 2);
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

/// What:
/// The environment variable that names the folder a state test's child writes its port in.
/// Why:
/// A resource limit belongs to a whole process,
/// so each state starts the door in a child of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_TEST_FOLDER_VARIABLE = 'SR_DOOR_STATE_TEST_FOLDER';
/// ```
const STATE_TEST_FOLDER_VARIABLE: &str = "SR_DOOR_STATE_TEST_FOLDER";

/// What:
/// The environment variable that names the state the child door is brought into.
/// Why:
/// One child helper serves every state so the start code lives once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_TEST_NAME_VARIABLE = 'SR_DOOR_STATE_TEST_STATE';
/// ```
const STATE_TEST_NAME_VARIABLE: &str = "SR_DOOR_STATE_TEST_STATE";

/// What:
/// How long the doors of these tests let a program wait for a free place.
/// Why:
/// The real bound would be waited out by the test of the full door,
/// and this one is well below the time a client waits here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_PLACE_IS_WAITED_FOR = 1_000;
/// ```
const A_PLACE_IS_WAITED_FOR: Duration = Duration::from_secs(1);

/// What:
/// How many open files the child door allows itself in the capacity and open-file states.
/// Why:
/// The door's places follow from this limit,
/// and thirty-two leaves room for the door and its few clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_TEST_OPEN_FILES = 32;
/// ```
const STATE_TEST_OPEN_FILES: u64 = 32;

/// What:
/// How long a client waits for the door's answer in a state test.
/// Why:
/// A right door answers at once,
/// and five seconds still covers a loaded machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_BOUND = 5000;
/// ```
const ANSWER_BOUND: Duration = Duration::from_secs(5);

/// What:
/// The full name of the ignored child helper test.
/// Why:
/// Each state test starts this same test binary again to run it in a fresh process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateChildRole(): string;
/// ```
fn state_child_role() -> String {
    let module = module_path!();
    let without_crate = module.strip_prefix("secret_store::").unwrap_or(module);
    return format!("{without_crate}::serves_the_door_as_a_child_in_a_state");
}

/// What:
/// Binds the door on a free loopback port for a child helper.
/// Why:
/// The client needs a port,
/// and the kernel picks one no other test holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bindTheDoorForTheState(): [Server, number];
/// ```
fn bind_the_door_for_the_state() -> (TcpListener, u16) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the state door binds");
    let port = listener
        .local_addr()
        .expect("the state door has an address")
        .port();
    return (listener, port);
}

/// What:
/// Writes the port the child door listens on,
/// so the parent learns it.
/// Why:
/// The parent connects only after the listener exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheReadyFile(folder: Path, port: number): void;
/// ```
fn write_the_ready_file(
    folder: &std::path::Path,
    port: u16,
) {
    let temporary = folder.join("ready.tmp");
    let ready = folder.join("ready");
    fs::write(&temporary, format!("{port}\n")).expect("the ready file is written");
    fs::rename(&temporary, &ready).expect("the ready file appears");
}

/// What:
/// Lowers the child's soft and hard open file limit.
/// Why:
/// The door's places follow from its own limit,
/// so a test fills them with few clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setOpenFileLimit(limit: number): void;
/// ```
fn set_open_file_limit(limit: u64) {
    let wanted = libc::rlimit {
        rlim_cur: limit,
        rlim_max: limit,
    };
    // SAFETY: this is the child helper process and `wanted` lives until the call returns.
    assert_eq!(
        unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const wanted) },
        0
    );
}

/// What:
/// Lowers the child's soft and hard process and thread limit.
/// Why:
/// The door under this limit has every new thread refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setThreadLimit(limit: number): void;
/// ```
fn set_thread_limit(limit: u64) {
    let wanted = libc::rlimit {
        rlim_cur: limit,
        rlim_max: limit,
    };
    // SAFETY: this is the child helper process and `wanted` lives until the call returns.
    assert_eq!(
        unsafe { libc::setrlimit(libc::RLIMIT_NPROC, &raw const wanted) },
        0
    );
}

/// What:
/// Sends the request a program sends as soon as it is connected,
/// and gives it time to arrive.
/// Why:
/// The door closes a refused connection with this request unread,
/// and the program must still find the refusal:
/// a client that says nothing would not show that.
fn ask_for_a_site(program: &mut TcpStream) {
    let _ = program.write_all(b"CONNECT a.site:443 HTTP/1.1\r\nHost: a.site:443\r\n\r\n");
    std::thread::sleep(Duration::from_millis(50));
}

/// What:
/// Reads an HTTP answer until the door closes the connection.
/// Why:
/// A refusal is one answer and a closed connection,
/// never a half-read line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readHttpAnswer(stream: Socket, bound: number): string;
/// ```
fn read_http_answer(
    stream: &mut TcpStream,
    bound: Duration,
) -> Result<String, String> {
    let _ = stream.set_read_timeout(Some(bound));
    let _ = stream.set_write_timeout(Some(bound));
    let mut answer: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 1024];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => answer.extend_from_slice(&chunk[..read]),
            Err(problem) if problem.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(problem) => {
                return Err(format!(
                    "the door gave no complete answer within {bound:?}: {problem}"
                ));
            }
        }
    }
    return Ok(String::from_utf8_lossy(&answer).into_owned());
}

/// What:
/// Checks that an answer is the door's refusal with its one plain line.
/// Why:
/// Every state where the door cannot serve a client answers the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertTheRefusal(answer: string): void;
/// ```
fn assert_the_refusal(answer: &str) {
    let Some((head, body)) = answer.split_once("\r\n\r\n") else {
        panic!("the door must answer with HTTP, not {answer:?}");
    };
    assert!(
        head.starts_with("HTTP/1.1 503 Service Unavailable\r\n"),
        "the refused door answers 503 Service Unavailable, not {head:?}"
    );
    assert_eq!(
        body,
        format!("{REFUSAL_SENTENCE}\n"),
        "the refusal is the one plain line"
    );
}

/// What:
/// Starts the door in a child process brought into one state.
/// Why:
/// The door's limits belong to its whole process,
/// so each state needs a fresh one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheDoorChild(state: string): [ChildProcess, Address];
/// ```
fn start_the_door_child(state: &str) -> (std::process::Child, SocketAddr) {
    let folder = fixture(&format!("door-state-{state}"));
    let ready = folder.join("ready");
    let role = state_child_role();
    let program = std::env::current_exe().expect("the test binary path");
    let input = if state == "ending" {
        Stdio::piped()
    } else {
        Stdio::null()
    };
    let mut child = Command::new(program)
        .args([
            "--ignored",
            "--nocapture",
            "--exact",
            &role,
            "--test-threads=1",
        ])
        .env(STATE_TEST_FOLDER_VARIABLE, &folder)
        .env(STATE_TEST_NAME_VARIABLE, state)
        .stdin(input)
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the door child starts");
    let started = Instant::now();
    while !ready.is_file() {
        if started.elapsed() > CHILD_DEADLINE {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the door child did not become ready for the state {state}");
        }
        thread::sleep(Duration::from_millis(10));
    }
    let port: u16 = fs::read_to_string(&ready)
        .expect("the child wrote its port")
        .trim()
        .parse()
        .expect("the port is a number");
    let address: SocketAddr = format!("127.0.0.1:{port}")
        .parse()
        .expect("the address is valid");
    return (child, address);
}

/// What:
/// Counts the threads a child process holds.
/// Why:
/// A new thread means the door has taken the client,
/// so a test waits for that before ending it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countThreads(pid: number): number;
/// ```
fn count_threads(pid: u32) -> usize {
    return fs::read_dir(format!("/proc/{pid}/task"))
        .map(|entries| return entries.count())
        .unwrap_or(0);
}

/// What:
/// Waits until a child process holds at least the wanted number of threads.
/// Why:
/// Ending the door before it takes the client would leave the client unserved for another reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForThreadCount(pid: number, wanted: number): void;
/// ```
fn wait_for_thread_count(
    pid: u32,
    wanted: usize,
) {
    let started = Instant::now();
    while count_threads(pid) < wanted {
        if started.elapsed() > CHILD_DEADLINE {
            panic!("the door did not take the client within {CHILD_DEADLINE:?}");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

/// What:
/// Waits for a child to end,
/// and kills it if it does not.
/// Why:
/// No test waits for ever on a program that should have ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForChildToEnd(child: ChildProcess): void;
/// ```
fn wait_for_child_to_end(child: &mut std::process::Child) {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_status)) => return,
            Ok(None) => {
                if started.elapsed() > CHILD_DEADLINE {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("the door did not end within {CHILD_DEADLINE:?}");
                }
                thread::sleep(Duration::from_millis(10));
            }
            Err(problem) => panic!("the door child cannot be awaited: {problem}"),
        }
    }
}

/// What:
/// The child process that serves the door in one named state.
/// Why:
/// The state's process limit is set before the door's own code runs.
#[test]
#[ignore = "run as a helper process by the door state tests"]
fn serves_the_door_as_a_child_in_a_state() {
    let Ok(folder_text) = std::env::var(STATE_TEST_FOLDER_VARIABLE) else {
        return;
    };
    let state = std::env::var(STATE_TEST_NAME_VARIABLE).unwrap_or_default();
    let folder = std::path::PathBuf::from(folder_text);
    match state.as_str() {
        "capacity" => {
            set_open_file_limit(STATE_TEST_OPEN_FILES);
            let (listener, port) = bind_the_door_for_the_state();
            let (channel_outer, _channel_inner) =
                UnixStream::pair().expect("a helper channel is made");
            let (_pid_hold, pid_reader) = UnixStream::pair().expect("a pidfd stand-in is made");
            let pidfd: OwnedFd = pid_reader.into();
            thread::spawn(move || {
                let _ = serve_the_door(port, listener, pidfd, channel_outer, A_PLACE_IS_WAITED_FOR);
            });
            write_the_ready_file(&folder, port);
            loop {
                thread::sleep(Duration::from_secs(60));
            }
        }
        "thread" => {
            set_thread_limit(1);
            let (listener, port) = bind_the_door_for_the_state();
            let (channel_outer, _channel_inner) =
                UnixStream::pair().expect("a helper channel is made");
            let (_pid_hold, pid_reader) = UnixStream::pair().expect("a pidfd stand-in is made");
            let pidfd: OwnedFd = pid_reader.into();
            write_the_ready_file(&folder, port);
            let _ = serve_the_door(port, listener, pidfd, channel_outer, A_PLACE_IS_WAITED_FOR);
        }
        "open-file" => {
            set_open_file_limit(STATE_TEST_OPEN_FILES);
            let (listener, port) = bind_the_door_for_the_state();
            let (channel_outer, _channel_inner) =
                UnixStream::pair().expect("a helper channel is made");
            let (_pid_hold, pid_reader) = UnixStream::pair().expect("a pidfd stand-in is made");
            let pidfd: OwnedFd = pid_reader.into();
            thread::spawn(move || {
                let _ = serve_the_door(port, listener, pidfd, channel_outer, A_PLACE_IS_WAITED_FOR);
            });
            let steady_threads: usize = count_threads(std::process::id());
            let probe_address: SocketAddr = format!("127.0.0.1:{port}")
                .parse()
                .expect("the address is valid");
            let mut probe = TcpStream::connect(probe_address).expect("the probe client connects");
            probe
                .write_all(b"GET / HTTP/1.1\r\n\r\n")
                .expect("the probe request is written");
            let _probe_answer: String = read_http_answer(&mut probe, CHILD_DEADLINE)
                .expect("the door answers before the open files are filled");
            drop(probe);
            let waited = Instant::now();
            while count_threads(std::process::id()) > steady_threads {
                if waited.elapsed() > CHILD_DEADLINE {
                    panic!("the probe connection did not finish before the open files are filled");
                }
                thread::sleep(Duration::from_millis(10));
            }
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
            loop {
                thread::sleep(Duration::from_secs(60));
            }
        }
        "ending" => {
            let (listener, port) = bind_the_door_for_the_state();
            let (channel_outer, _channel_inner) =
                UnixStream::pair().expect("a helper channel is made");
            let (pid_hold, pid_reader) = UnixStream::pair().expect("a pidfd stand-in is made");
            let pidfd: OwnedFd = pid_reader.into();
            let served = thread::spawn(move || {
                let _ = serve_the_door(port, listener, pidfd, channel_outer, A_PLACE_IS_WAITED_FOR);
            });
            write_the_ready_file(&folder, port);
            let mut byte = [0u8; 1];
            let _ = std::io::stdin().read(&mut byte);
            drop(pid_hold);
            let _ = served.join();
            // SAFETY: the hook ends as soon as the door returns, leaving no worker thread behind.
            unsafe { libc::_exit(0) };
        }
        _other => {}
    }
}

/// What:
/// A client beyond all the door's places gets the refusal line and its connection closes.
/// Why:
/// The door must take the next client and tell it the door is full,
/// never leave it in the queue.
#[test]
fn a_client_at_the_full_door_gets_the_refusal_line() {
    let (mut child, address) = start_the_door_child("capacity");
    let capacity: usize = most_connections_at_once(STATE_TEST_OPEN_FILES);
    let mut silent: Vec<TcpStream> = Vec::new();
    for _ in 0..capacity {
        silent.push(TcpStream::connect(address).expect("a silent client connects"));
    }
    let mut refused =
        TcpStream::connect(address).expect("the client beyond the door's places connects");
    ask_for_a_site(&mut refused);
    let answer = read_http_answer(&mut refused, ANSWER_BOUND);
    let _ = child.kill();
    let _ = child.wait();
    drop(silent);
    assert_the_refusal(&answer.expect("the client beyond the door's places must get an answer"));
}

/// What:
/// A client that meets a door with no free thread gets the refusal line.
/// Why:
/// A refused thread is one refused client,
/// and the door goes on for the next one.
#[test]
fn a_client_when_no_thread_can_be_started_gets_the_refusal_line() {
    let (mut child, address) = start_the_door_child("thread");
    let mut client = TcpStream::connect(address).expect("the client connects");
    ask_for_a_site(&mut client);
    let answer = read_http_answer(&mut client, ANSWER_BOUND);
    let _ = child.kill();
    let _ = child.wait();
    assert_the_refusal(&answer.expect("the client meeting a refused thread must get an answer"));
}

/// What:
/// A client meeting a door with no open file left gets the refusal line,
/// and so does the one after it.
/// Why:
/// The door gives up its reserved descriptor,
/// tells the client,
/// closes it,
/// and opens the reserved descriptor again.
#[test]
fn a_client_with_no_open_file_left_gets_the_refusal_line_and_the_next_one_too() {
    let (mut child, address) = start_the_door_child("open-file");
    let mut first = TcpStream::connect(address).expect("the first client connects");
    ask_for_a_site(&mut first);
    let first_answer = read_http_answer(&mut first, ANSWER_BOUND);
    let mut second = TcpStream::connect(address).expect("the second client connects");
    ask_for_a_site(&mut second);
    let second_answer = read_http_answer(&mut second, ANSWER_BOUND);
    let _ = child.kill();
    let _ = child.wait();
    assert_the_refusal(
        &first_answer.expect("the client with no open file left must get an answer"),
    );
    assert_the_refusal(
        &second_answer
            .expect("the door must have its reserved descriptor again for the next client"),
    );
}

/// What:
/// A client being served when the door ends gets the refusal line within a bound,
/// and the listener closes first.
/// Why:
/// Ending must not cut off a client without a word,
/// and a new client must find the door closed.
#[test]
fn a_client_being_served_when_the_door_ends_gets_the_refusal_line() {
    let (mut child, address) = start_the_door_child("ending");
    let baseline: usize = count_threads(child.id());
    let mut served = TcpStream::connect(address).expect("the client being served connects");
    wait_for_thread_count(child.id(), baseline + 1);
    let stdin = child.stdin.as_mut().expect("the child's stdin is a pipe");
    stdin.write_all(b"x").expect("the child is told to end");
    let answer = read_http_answer(&mut served, ANSWER_BOUND);
    wait_for_child_to_end(&mut child);
    assert_the_refusal(
        &answer.expect("a client being served when the door ends must get an answer"),
    );
    assert!(
        TcpStream::connect(address).is_err(),
        "the door must close its listener when it ends"
    );
}
