//! What:
//! Tests that a program started by `secret run` keeps its way out.
//! Why:
//! One failed accept or one connection that says nothing must not end the leading of all others.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('leading connections', () => {});
//! ```

/// What:
/// Reading and writing on connections.
/// Why:
/// The tests read a reply and write a greeting on real connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::io::{
    Read,
    Write,
};

/// What:
/// Files,
/// folders and their names.
/// Why:
/// The helper process reports its port through a file,
/// and the bound test counts its open files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Addresses and connections of the standard library.
/// Why:
/// The helper process and the stand-in service use blocking sockets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createServer, connect, createSocket } from 'node:net';
/// ```
use std::net::{
    SocketAddr,
    TcpListener,
    TcpStream,
    UdpSocket,
};

/// What:
/// A borrowed and an owned path.
/// `Path` borrows one place in the tree and `PathBuf` owns it;
/// their sibling `&str` would leave the joining to hand-written separators.
/// Why:
/// The tests pass the temporary folder to helpers and keep a copy of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// A child process and the tools to start one.
/// Why:
/// A resource limit belongs to a whole process,
/// so the helper runs the leader in a child of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};

/// What:
/// A value that several owners share.
/// Why:
/// The connection logic shares its rules among its tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// A one-way channel between threads.
/// Why:
/// The stand-in service tells the test what request arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: MessageChannel.
/// ```
use std::sync::mpsc::{
    self,
    Sender,
};

/// What:
/// A thread that runs beside the test.
/// Why:
/// The stand-in service accepts while the test drives the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// What:
/// A length of time and a point in time.
/// Why:
/// Every wait in the tests has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date and setTimeout.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// A folder for one test.
/// Why:
/// The helper process reports its port and reads its go sign through files there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// Making and reading the greeting of a secure connection.
/// Why:
/// The leader knows the site from the name inside that greeting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect } from 'node:tls';
/// ```
use rustls::{
    ClientConfig,
    ClientConnection,
    RootCertStore,
    crypto::aws_lc_rs,
    pki_types::ServerName,
};

/// What:
/// Reading and writing on connections of Tokio.
/// Why:
/// The async tests speak to the leader through Tokio sockets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: streams.
/// ```
use tokio::io::{
    AsyncReadExt,
    AsyncWriteExt,
};

/// What:
/// The function under test and where it leads connections.
/// Why:
/// The tests start the real leading of a network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lead, LeadTo } from './leading_connections.ts';
/// ```
use super::{
    LeadTo,
    lead,
};

/// What:
/// The sockets a network is served on and the secure port number.
/// Why:
/// The tests build the same three sockets that `secret run` hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Doors, SECURE } from './a_network_of_its_own.ts';
/// ```
use crate::starting_programs::a_network_of_its_own::{
    Doors,
    SECURE,
};

use crate::starting_programs::limits_of_the_door::{
    WAITING_LIMIT,
    most_connections_at_once,
};
/// What:
/// The waiting limit and the connection bound of the door.
/// Why:
/// The leader takes the same bound and the same limits as the door of the container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WAITING_LIMIT, mostConnectionsAtOnce } from './limits_of_the_door.ts';
/// ```
use crate::starting_programs::reaching_a_site_through_the_service::answer_of_the_service;

/// What:
/// A short bound for the tests that hand a bound in.
/// Why:
/// They show which of two bounds ends a wait,
/// and need no long one for it.
const SHORT_BOUND: Duration = Duration::from_millis(100);

/// What:
/// The site name the test program asks for.
/// Why:
/// A made-up name needs no address,
/// and nothing here claims what the real name resolves to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_SITE = 'a-site.test';
/// ```
const TEST_SITE: &str = "a-site.test";

/// What:
/// How long the test waits for a helper process to answer.
/// Why:
/// Nothing in the tests waits for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHILD_DEADLINE = 5_000;
/// ```
const CHILD_DEADLINE: Duration = Duration::from_secs(5);

/// What:
/// How long the test sleeps between two looks at a file or a count.
/// Why:
/// A tight loop would make the test busy without reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_PAUSE = 10;
/// ```
const POLL_PAUSE: Duration = Duration::from_millis(10);

/// What:
/// How the child helper learns which folder to use.
/// Why:
/// Its ready file and go sign live in a disposable folder of the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_VARIABLE = 'SECRET_LEADING_TEST_FOLDER';
/// ```
const FOLDER_VARIABLE: &str = "SECRET_LEADING_TEST_FOLDER";

/// What:
/// How the child helper learns where the stand-in service listens.
/// Why:
/// The accepted connection is led through that address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_VARIABLE = 'SECRET_LEADING_TEST_SERVICE';
/// ```
const SERVICE_VARIABLE: &str = "SECRET_LEADING_TEST_SERVICE";

/// What:
/// How many open files the child helper allows itself.
/// Why:
/// A low limit lets the test fill every descriptor and make one accept fail.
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
/// How many descriptors the child helper frees after the failed accept.
/// Why:
/// One accepted connection and its connection to the service need room.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FREE_DESCRIPTORS = 4;
/// ```
const FREE_DESCRIPTORS: usize = 4;

/// What:
/// How long the child helper stays alive after freeing descriptors.
/// Why:
/// The parent reads its answer before the helper goes away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAY_AFTER_FREE = 2_000;
/// ```
const STAY_AFTER_FREE: Duration = Duration::from_secs(2);

/// What:
/// One complete status line the service sends for a tunnel.
/// Why:
/// The service builds a 200 answer with hyper (`src/passing_requests_on/the_go_between.rs:348-350`),
/// which writes `HTTP/1.1 200 OK` here;
/// this is that answer's stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_ANSWER = Buffer.from('HTTP/1.1 200 OK\r\n\r\n');
/// ```
const SERVICE_ANSWER: &[u8] = b"HTTP/1.1 200 OK\r\n\r\n";

/// What:
/// How many open files the bound helper allows itself.
/// Why:
/// The leader reads this soft limit and bounds its waiting connections from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOUND_TEST_OPEN_FILES = 64;
/// ```
const BOUND_TEST_OPEN_FILES: u64 = 64;

/// What:
/// A helper program the test started.
/// Why:
/// A panic in the test still ends it,
/// so no helper process stays behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HelperProcess {
///   constructor(private child: ChildProcess) {}
/// }
/// ```
struct HelperProcess(
    /// The process that runs the helper test.
    Child,
);

/// What:
/// Ending the helper when the test is over.
/// Why:
/// A failed assertion must not leave the process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { this.child.kill(); }
/// ```
impl Drop for HelperProcess {
    /// What:
    /// Kills the helper and waits until it is gone.
    /// Why:
    /// The test then holds no process of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.child.kill('SIGKILL');
    /// ```
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// What:
/// The full name of an ignored helper test.
/// Why:
/// The test starts itself again to run that one test in a fresh process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function helperTestName(role: string): string;
/// ```
fn helper_test_name(role: &str) -> String {
    let module: &str = module_path!();
    let without_crate: &str = module.strip_prefix("secret_store::").unwrap_or(module);
    return format!("{without_crate}::{role}");
}

/// What:
/// The three sockets of a network on loopback ports the system picks.
/// Why:
/// The tests serve real connections without port numbers another program needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doorsOnLoopback(): { doors: Doors; address: AddressInfo };
/// ```
fn doors_on_loopback() -> (Doors, SocketAddr) {
    let secure: TcpListener =
        TcpListener::bind("127.0.0.1:0").expect("the socket of the program listens");
    let address: SocketAddr = secure.local_addr().expect("the socket has an address");
    secure
        .set_nonblocking(true)
        .expect("the socket is nonblocking");
    let http3: UdpSocket = UdpSocket::bind("127.0.0.1:0").expect("the packet socket listens");
    http3
        .set_nonblocking(true)
        .expect("the packet socket is nonblocking");
    let names: UdpSocket = UdpSocket::bind("127.0.0.1:0").expect("the name socket listens");
    names
        .set_nonblocking(true)
        .expect("the name socket is nonblocking");
    return (
        Doors {
            secure,
            http3,
            names,
        },
        address,
    );
}

/// What:
/// One secure connection's greeting for a site.
/// Why:
/// The leader reads the site name from a real ClientHello,
/// built the way the producer's own rustls builds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clientHello(site: string): Buffer;
/// ```
fn client_hello(site: &str) -> Vec<u8> {
    let config: ClientConfig =
        ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
            .with_safe_default_protocol_versions()
            .expect("the provider has versions")
            .with_root_certificates(RootCertStore::empty())
            .with_no_client_auth();
    let name: ServerName<'static> =
        ServerName::try_from(site.to_owned()).expect("the site is a valid name");
    let mut connection: ClientConnection =
        ClientConnection::new(Arc::new(config), name).expect("a secure connection begins");
    let mut hello: Vec<u8> = Vec::new();
    while connection.wants_write() {
        connection
            .write_tls(&mut hello)
            .expect("the greeting can be written");
    }
    return hello;
}

/// What:
/// Writes the port of a helper into its folder and makes it visible atomically.
/// Why:
/// The parent never reads a half-written port file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function announceReady(folder: string, port: number): void;
/// ```
fn announce_ready(
    folder: &Path,
    port: u16,
) {
    let temporary: PathBuf = folder.join("ready.tmp");
    let ready: PathBuf = folder.join("ready");
    let mut file = fs::File::create(&temporary).expect("the ready file opens");
    writeln!(file, "{port}").expect("the ready file is written");
    file.flush().expect("the ready file is flushed");
    drop(file);
    fs::rename(&temporary, &ready).expect("the ready file appears");
}

/// What:
/// Waits for a helper's ready file and reads its port.
/// Why:
/// The parent then knows where to connect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForThePort(folder: string): number;
/// ```
fn wait_for_the_port(folder: &Path) -> u16 {
    let ready: PathBuf = folder.join("ready");
    let started: Instant = Instant::now();
    while !ready.is_file() {
        assert!(
            started.elapsed() < CHILD_DEADLINE,
            "the helper process did not become ready"
        );
        thread::sleep(POLL_PAUSE);
    }
    let text: String = fs::read_to_string(&ready).expect("the helper wrote its port");
    return text.trim().parse().expect("the port is a number");
}

/// What:
/// Starts one of this test binary's ignored helper roles.
/// Why:
/// A resource limit belongs to a whole process,
/// so the helper runs in a process of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startHelper(folder: string, role: string, service?: AddressInfo): HelperProcess;
/// ```
fn start_helper(
    folder: &Path,
    role: &str,
    service: Option<SocketAddr>,
) -> HelperProcess {
    let program: PathBuf = std::env::current_exe().expect("the test binary path");
    let exact: String = helper_test_name(role);
    let mut command = Command::new(program);
    command
        .args(["--ignored", "--nocapture", "--exact", exact.as_str()])
        .env(FOLDER_VARIABLE, folder)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    if let Some(address) = service {
        command.env(SERVICE_VARIABLE, address.to_string());
    }
    return HelperProcess(command.spawn().expect("the helper process starts"));
}

/// What:
/// Counts the open file descriptors of a helper process this test started.
/// Why:
/// The bound test sees how many silent connections the leader took at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFileCount(processId: number): number;
/// ```
fn open_file_count(process_id: u32) -> usize {
    let folder: String = format!("/proc/{process_id}/fd");
    return fs::read_dir(&folder)
        .expect("the helper's open files can be listed")
        .count();
}

/// What:
/// Answers one CONNECT request twice:
/// with a status line and with silence.
/// Why:
/// The program reaches the service only after the failed accept was survived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerAConnectRequest(listener: Server, heard: Sender<string>): Worker;
/// ```
fn answer_a_connect_request(
    listener: TcpListener,
    heard: Sender<String>,
) -> thread::JoinHandle<()> {
    return thread::spawn(move || {
        listener
            .set_nonblocking(true)
            .expect("the service listener is nonblocking");
        let started: Instant = Instant::now();
        let mut stream: TcpStream = loop {
            match listener.accept() {
                Ok((connection, _)) => break connection,
                Err(problem) if problem.kind() == std::io::ErrorKind::WouldBlock => {
                    if started.elapsed() > CHILD_DEADLINE {
                        return;
                    }
                    thread::sleep(POLL_PAUSE);
                }
                Err(_) => return,
            }
        };
        let _ = stream.set_read_timeout(Some(CHILD_DEADLINE));
        let _ = stream.set_write_timeout(Some(CHILD_DEADLINE));
        let mut head: Vec<u8> = Vec::new();
        let mut one = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            match stream.read(&mut one) {
                Ok(0) => break,
                Ok(_) => head.push(one[0]),
                Err(_) => break,
            }
        }
        let _ = heard.send(String::from_utf8_lossy(&head).into_owned());
        let _ = stream.write_all(SERVICE_ANSWER);
        let _ = stream.flush();
        let mut rest: Vec<u8> = Vec::new();
        let _ = stream.read_to_end(&mut rest);
    });
}

/// What:
/// Runs the leader in a fresh process whose descriptors are all taken when the first connection arrives.
/// Why:
/// The failed accept must not end the leader,
/// and the connection that follows must reach the service.
#[test]
#[ignore = "run as a helper process by the failed accept test"]
fn leads_the_network_after_a_failed_accept() {
    let Ok(folder_text) = std::env::var(FOLDER_VARIABLE) else {
        return;
    };
    let Ok(service_text) = std::env::var(SERVICE_VARIABLE) else {
        return;
    };
    let folder: PathBuf = PathBuf::from(folder_text);
    let service: SocketAddr = service_text.parse().expect("the service address is valid");
    let limit = libc::rlimit {
        rlim_cur: ACCEPT_TEST_OPEN_FILES,
        rlim_max: ACCEPT_TEST_OPEN_FILES,
    };
    // SAFETY: this is a fresh helper process and `limit` lives until the call returns.
    assert_eq!(
        unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const limit) },
        0,
        "the helper takes its low open file limit"
    );
    let (doors, address) = doors_on_loopback();
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the runtime starts");
    announce_ready(&folder, address.port());
    let go: PathBuf = folder.join("go");
    let started: Instant = Instant::now();
    while !go.is_file() {
        assert!(
            started.elapsed() < CHILD_DEADLINE,
            "the test did not give the go sign"
        );
        thread::sleep(POLL_PAUSE);
    }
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
    runtime.block_on(async move {
        let serving = tokio::spawn(lead(
            doors,
            LeadTo::TheService {
                go_between: service.to_string(),
                for_http3: "127.0.0.1:1".to_owned(),
            },
        ));
        tokio::time::sleep(FREE_AFTER_FAILED_ACCEPT).await;
        for _ in 0..FREE_DESCRIPTORS {
            let _ = filler.pop();
        }
        tokio::time::sleep(STAY_AFTER_FREE).await;
        serving.abort();
    });
}

/// What:
/// Runs the leader in a fresh process with a low open file limit and silent clients.
/// Why:
/// The bound test counts how many of them it takes at once.
#[test]
#[ignore = "run as a helper process by the waiting connection bound test"]
fn leads_the_network_with_a_low_open_file_limit() {
    let Ok(folder_text) = std::env::var(FOLDER_VARIABLE) else {
        return;
    };
    let folder: PathBuf = PathBuf::from(folder_text);
    let limit = libc::rlimit {
        rlim_cur: BOUND_TEST_OPEN_FILES,
        rlim_max: BOUND_TEST_OPEN_FILES,
    };
    // SAFETY: this is a fresh helper process and `limit` lives until the call returns.
    assert_eq!(
        unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const limit) },
        0,
        "the helper takes its low open file limit"
    );
    let (doors, address) = doors_on_loopback();
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("the runtime starts");
    announce_ready(&folder, address.port());
    let _ended = runtime.block_on(lead(
        doors,
        LeadTo::TheService {
            go_between: "127.0.0.1:1".to_owned(),
            for_http3: "127.0.0.1:1".to_owned(),
        },
    ));
}

/// What:
/// A program connection's greeting is cut off before its site name is read.
/// Why:
/// The leader must end it at the door's waiting limit,
/// so its task and descriptors do not stay for ever.
#[tokio::test]
async fn a_connection_that_stops_before_its_name_ends_at_the_bound() {
    let (doors, address) = doors_on_loopback();
    let serving = tokio::spawn(lead(
        doors,
        LeadTo::TheService {
            go_between: "127.0.0.1:1".to_owned(),
            for_http3: "127.0.0.1:1".to_owned(),
        },
    ));
    let mut client = tokio::net::TcpStream::connect(address)
        .await
        .expect("the program connects to its network");
    let hello: Vec<u8> = client_hello(TEST_SITE);
    let part: &[u8] = &hello[..hello.len() / 2];
    client
        .write_all(part)
        .await
        .expect("the program sends the beginning of its greeting");
    let mut one = [0u8; 1];
    let waited = tokio::time::timeout(WAITING_LIMIT * 2, client.read(&mut one)).await;
    serving.abort();
    let read = waited.expect("the connection is ended at the bound");
    assert_eq!(
        read.expect("the connection can be read"),
        0,
        "the program sees its connection end"
    );
}

/// What:
/// The service stops in the middle of its answer for a site.
/// Why:
/// The leader must end the program connection at the door's waiting limit,
/// so its task and descriptors do not stay for ever.
#[tokio::test]
async fn a_connection_that_stops_in_the_middle_of_a_site_answer_ends_at_the_bound() {
    let service = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("the stand-in service listens");
    let service_address: SocketAddr = service
        .local_addr()
        .expect("the stand-in service has an address");
    let (heard, hearing) = tokio::sync::oneshot::channel::<()>();
    let answering = tokio::spawn(async move {
        let Ok((mut stream, _)) = service.accept().await else {
            return;
        };
        let mut head: Vec<u8> = Vec::new();
        let mut one = [0u8; 1];
        while !head.ends_with(b"\r\n\r\n") {
            match stream.read(&mut one).await {
                Ok(0) => break,
                Ok(_) => head.push(one[0]),
                Err(_) => break,
            }
        }
        let _ = heard.send(());
        let _ = stream
            .write_all(&SERVICE_ANSWER[..SERVICE_ANSWER.len() - 2])
            .await;
        std::future::pending::<()>().await;
    });
    let (doors, address) = doors_on_loopback();
    let serving = tokio::spawn(lead(
        doors,
        LeadTo::TheService {
            go_between: service_address.to_string(),
            for_http3: "127.0.0.1:1".to_owned(),
        },
    ));
    let mut client = tokio::net::TcpStream::connect(address)
        .await
        .expect("the program connects to its network");
    let hello: Vec<u8> = client_hello(TEST_SITE);
    client
        .write_all(&hello)
        .await
        .expect("the program sends its greeting");
    let arrival = tokio::time::timeout(WAITING_LIMIT, hearing).await;
    assert!(arrival.is_ok(), "the service hears the request");
    let mut one = [0u8; 1];
    let waited = tokio::time::timeout(WAITING_LIMIT * 2, client.read(&mut one)).await;
    serving.abort();
    answering.abort();
    let read = waited.expect("the connection is ended at the bound");
    assert_eq!(
        read.expect("the connection can be read"),
        0,
        "the program sees its connection end"
    );
}

/// What:
/// The service begins its answer later than the bound between two bytes,
/// as it does when a site is slow to reach.
/// Why:
/// A slow site is not a service that hangs:
/// the connection must not be ended.
#[tokio::test]
async fn a_site_that_is_slow_to_reach_is_waited_for() {
    let (mut leader, mut service) = tokio::io::duplex(SERVICE_ANSWER.len());
    let answering = tokio::spawn(async move {
        tokio::time::sleep(SHORT_BOUND * 3).await;
        service
            .write_all(SERVICE_ANSWER)
            .await
            .expect("the stand-in service answers");
        return service;
    });
    let answered = answer_of_the_service(&mut leader, TEST_SITE, WAITING_LIMIT, SHORT_BOUND).await;
    let _service = answering.await.expect("the stand-in service ends");
    assert_eq!(
        answered.expect("the late answer is taken"),
        SERVICE_ANSWER.to_vec()
    );
}

/// What:
/// The service never begins its answer.
/// Why:
/// A service that hangs must not hold the program's connection for ever.
#[tokio::test]
async fn a_service_that_never_answers_is_given_up_at_its_bound() {
    let (mut leader, _service) = tokio::io::duplex(SERVICE_ANSWER.len());
    let answered = answer_of_the_service(&mut leader, TEST_SITE, SHORT_BOUND, WAITING_LIMIT).await;
    assert_eq!(
        answered.expect_err("a silent service is given up").kind(),
        std::io::ErrorKind::TimedOut
    );
}

/// What:
/// One connection arrives while the helper has no free descriptor,
/// then the helper frees some.
/// Why:
/// The program must still reach the service through the leader.
#[test]
fn a_failed_accept_does_not_end_the_leading() {
    let folder: PathBuf = fixture("leading-accept-error");
    let service: TcpListener =
        TcpListener::bind("127.0.0.1:0").expect("the stand-in service listens");
    let service_address: SocketAddr = service
        .local_addr()
        .expect("the stand-in service has an address");
    let (heard, request) = mpsc::channel::<String>();
    let service_thread = answer_a_connect_request(service, heard);
    let _helper = start_helper(
        &folder,
        "leads_the_network_after_a_failed_accept",
        Some(service_address),
    );
    let port: u16 = wait_for_the_port(&folder);
    let address: SocketAddr = format!("127.0.0.1:{port}")
        .parse()
        .expect("the address is valid");
    let mut client: TcpStream =
        TcpStream::connect(address).expect("the program connects to its network");
    client
        .set_nodelay(true)
        .expect("the connection sends its greeting at once");
    let hello: Vec<u8> = client_hello(TEST_SITE);
    client
        .write_all(&hello)
        .expect("the program sends its greeting");
    fs::write(folder.join("go"), b"go").expect("the helper is given the go sign");
    let arrived = request.recv_timeout(CHILD_DEADLINE);
    drop(client);
    let _ = service_thread.join();
    let head: String =
        arrived.expect("the next connection reaches the service after a failed accept");
    let expected: String = format!("CONNECT {TEST_SITE}:{SECURE} HTTP/1.1");
    assert!(head.starts_with(&expected), "{head}");
}

/// What:
/// More silent connections arrive than the helper's open file limit fits.
/// Why:
/// The leader must take no more at once than its bound allows,
/// so the process keeps descriptors for the connections it leads.
#[test]
fn waiting_connections_are_bounded_by_the_open_file_limit() {
    let folder: PathBuf = fixture("leading-connection-bound");
    let helper = start_helper(
        &folder,
        "leads_the_network_with_a_low_open_file_limit",
        None,
    );
    let port: u16 = wait_for_the_port(&folder);
    let address: SocketAddr = format!("127.0.0.1:{port}")
        .parse()
        .expect("the address is valid");
    let process_id: u32 = helper.0.id();
    let baseline: usize = open_file_count(process_id);
    let bound: usize = most_connections_at_once(BOUND_TEST_OPEN_FILES);
    let mut clients: Vec<TcpStream> = Vec::new();
    for _ in 0..bound * 2 {
        clients.push(TcpStream::connect(address).expect("a silent program connects"));
    }
    let started: Instant = Instant::now();
    let mut most: usize = baseline;
    while started.elapsed() < WAITING_LIMIT / 5 {
        let count: usize = open_file_count(process_id);
        if count > most {
            most = count;
        }
        thread::sleep(POLL_PAUSE);
    }
    drop(clients);
    let accepted: usize = most - baseline;
    assert_eq!(
        accepted, bound,
        "the leader takes no more silent connections than its open files fit"
    );
}
