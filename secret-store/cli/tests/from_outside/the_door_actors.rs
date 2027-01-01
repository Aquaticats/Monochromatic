//! What:
//! The small services,
//! container and client that the door tests use.
//! Why:
//! They run in separate processes and networks so the door is tested from outside.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Test helpers that start real sockets and processes.
//! ```

/// What:
/// Files and folders.
/// Why:
/// The test writes its settings files and reads records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Running other programs and using their streams.
/// Why:
/// The door,
/// the container and the client are real processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Child,
    ChildStdin,
    Command,
    Output,
    Stdio,
};

/// What:
/// Reading and writing on connections.
/// Why:
/// The service records request heads and answers them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createConnection, createServer } from 'node:net';
/// ```
use std::io::{
    self,
    Read,
    Write,
};

/// What:
/// Addresses and listeners.
/// Why:
/// The service listens at a port Linux chooses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `AddressInfo`.
/// ```
use std::net::{
    Ipv4Addr,
    SocketAddr,
    TcpListener,
    TcpStream,
};

/// What:
/// Sharing the list of requests the service got.
/// Why:
/// The test looks at it from another thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript runs on one thread.
/// ```
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
    PoisonError,
};

/// What:
/// A length of time.
/// Why:
/// Nothing in a test waits for ever.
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
/// The number of a file.
/// Why:
/// A sentinel file is inherited without being closed at the start of a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number.
/// ```
use std::os::fd::AsRawFd;

/// What:
/// Starting a program with a changed open file limit in the child.
/// Why:
/// The door's bound follows its open file limit,
/// so a test can give it a small limit without changing the test process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `child_process.spawn` has no resource limit option.
/// ```
use std::os::unix::process::CommandExt;

/// What:
/// The names of the ignored tests that act as helper programs.
/// Why:
/// The test binary starts itself again in another network or process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORLD_ROLE = 'serves_as_the_door_world_fixture';
/// ```
pub const WORLD_ROLE: &str = "the_door::serves_as_the_door_world_fixture";
/// The role that runs inside the container's network.
pub const CONTAINER_ROLE: &str = "the_door::serves_as_the_container_fixture";
/// The role that connects to the door from inside the container.
pub const CLIENT_ROLE: &str = "the_door::serves_as_the_door_client_fixture";
/// The role that checks what a helper gave up.
pub const CLEANUP_ROLE: &str = "the_door::serves_as_the_cleanup_fixture";

/// What:
/// The port at which the container-side test server listens.
/// Why:
/// The container is a network of its own,
/// so a fixed port there clashes with nothing on this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTAINER_TARGET_PORT = 18080;
/// ```
pub const CONTAINER_TARGET_PORT: u16 = 18080;

/// What:
/// How many connections a test opens at the same time to pass the old bound.
/// Why:
/// The old bound was 64 connections,
/// and a package manager inside a container opens more at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MORE_CONNECTIONS_THAN_THE_OLD_BOUND = 80;
/// ```
pub const MORE_CONNECTIONS_THAN_THE_OLD_BOUND: usize = 80;

/// What:
/// The port of name lookup in the container's network.
/// Why:
/// Every resolver tries this port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMES_PORT = 53;
/// ```
pub const NAMES_PORT: u16 = 53;

/// What:
/// The address of the test service and whether it was asked.
/// Why:
/// The tests both answer requests and check that a refused one never arrived.
pub struct ServiceForTheDoor {
    /// Where it listens.
    pub address: SocketAddr,
    /// Every request head it received.
    pub asked: Arc<Mutex<Vec<String>>>,
}

/// What:
/// Starts the small service that plays the real one.
/// Why:
/// It answers 200,
/// 421 or 403 by the name in the request and records each head.
pub fn start_a_service() -> ServiceForTheDoor {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("the service listens");
    let address = listener.local_addr().expect("the service has an address");
    let asked: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let records = Arc::clone(&asked);
    std::thread::spawn(move || {
        for incoming in listener.incoming() {
            let Ok(stream) = incoming else {
                return;
            };
            let per_connection = Arc::clone(&records);
            std::thread::spawn(move || answer_a_service_request(stream, &per_connection));
        }
    });
    return ServiceForTheDoor {
        address,
        asked,
    };
}

/// What:
/// Requests the service received so far.
/// Why:
/// A test checks that a non-CONNECT request never reached it.
pub fn requests_at_the_service(service: &ServiceForTheDoor) -> Vec<String> {
    let held: MutexGuard<'_, Vec<String>> =
        service.asked.lock().unwrap_or_else(PoisonError::into_inner);
    return held.clone();
}

/// What:
/// Reads one request head from a connection.
/// Why:
/// The service decides by its request line.
pub fn read_a_head_from(stream: &mut TcpStream) -> Vec<u8> {
    let mut head: Vec<u8> = Vec::new();
    let mut one = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") && head.len() < 64 * 1024 {
        match stream.read(&mut one) {
            Ok(1) => head.push(one[0]),
            _ => break,
        }
    }
    return head;
}

/// What:
/// Answers one connection of the test service.
/// Why:
/// The authority in the request decides which status it gets.
fn answer_a_service_request(
    mut stream: TcpStream,
    records: &Mutex<Vec<String>>,
) {
    let head = read_a_head_from(&mut stream);
    let text = String::from_utf8_lossy(&head).into_owned();
    {
        let mut held = records.lock().unwrap_or_else(PoisonError::into_inner);
        held.push(text.clone());
    }
    let authority = text
        .split_whitespace()
        .nth(1)
        .unwrap_or_default()
        .to_owned();
    if authority.starts_with("in-the-rules.") {
        send_a_tunnel_banner(&mut stream, b"from-service\n");
        return;
    }
    if authority.starts_with("unmarked.") {
        let _ = stream.write_all(b"HTTP/1.1 200 Connection established\r\n\r\nnot used");
        return;
    }
    if authority.starts_with("early.") {
        let _ = stream.write_all(b"HTTP/1.1 200 OK\r\n");
        return;
    }
    if authority.starts_with("refused.") {
        let _ = stream.write_all(
            b"HTTP/1.1 403 Forbidden\r\nContent-Length: 7\r\nConnection: close\r\n\r\nrefused",
        );
        return;
    }
    let _ = stream.write_all(b"HTTP/1.1 421 Not In The Rules\r\nConnection: close\r\n\r\n");
}

/// What:
/// Answers 200 and then sends a banner and copies back what the program sends.
/// Why:
/// The test proves that bytes pass in both directions.
pub fn send_a_tunnel_banner(
    stream: &mut TcpStream,
    banner: &[u8],
) {
    let _ =
        stream.write_all(b"HTTP/1.1 200 Connection established\r\nonly-in-the-rules: yes\r\n\r\n");
    send_a_banner_and_echo(stream, banner);
}

/// What:
/// Sends a banner and copies back what the program sends.
/// Why:
/// The container-side target is behind the tunnel already and sends no HTTP answer.
pub fn send_a_banner_and_echo(
    stream: &mut TcpStream,
    banner: &[u8],
) {
    let _ = stream.write_all(banner);
    let mut buffer = [0u8; 4096];
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => return,
            Ok(read) => {
                if stream.write_all(&buffer[..read]).is_err() {
                    return;
                }
            }
            Err(_) => return,
        }
    }
}

/// What:
/// Waits for a file to appear.
/// Why:
/// The container role says that its servers and network are ready through a file.
pub fn wait_for_a_file(
    path: &std::path::Path,
    seconds: u64,
) {
    let started = Instant::now();
    while !path.is_file() {
        assert!(
            started.elapsed() < Duration::from_secs(seconds),
            "{} did not appear",
            path.display()
        );
        reap_orphans();
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
/// Reaps children that were given up to this test process as first process.
/// Why:
/// A helper is left to the first process when the hook command ends.
pub fn reap_orphans() {
    let mut status: libc::c_int = 0;
    loop {
        // SAFETY: `waitpid` only looks for any child of this process.
        let child: libc::pid_t = unsafe { libc::waitpid(-1, &raw mut status, libc::WNOHANG) };
        if child <= 0 {
            return;
        }
    }
}

/// What:
/// A container process started for one test.
/// Why:
/// Its pid and network outlive the hook command.
pub struct StartedContainer {
    /// The process that lives in the container's network.
    pub child: Child,
    /// Its process number as this test sees it.
    pub pid: u32,
    /// Its standard input,
    /// which keeps it running until closed.
    pub input: Option<ChildStdin>,
    /// The file it writes when its servers are ready.
    pub ready: std::path::PathBuf,
}

/// What:
/// Starts the test container in a network of its own.
/// Why:
/// The door enters that network from the hook.
pub fn start_a_container(
    folder: &std::path::Path,
    name: &str,
) -> StartedContainer {
    let ready = folder.join(format!("{name}-ready"));
    let program = std::env::current_exe().expect("the test binary path");
    let mut child = Command::new("unshare")
        .args([
            "--net",
            program.to_str().expect("a UTF-8 test path"),
            "--ignored",
            "--nocapture",
            "--exact",
            CONTAINER_ROLE,
        ])
        .env("SECRET_DOOR_TEST_READY", &ready)
        .env("SECRET_DOOR_TEST_FOLDER", folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the container process starts");
    let pid = child.id();
    let input = child.stdin.take();
    return StartedContainer {
        child,
        pid,
        input,
        ready,
    };
}

/// What:
/// Ends a container in an ordinary way.
/// Why:
/// Its process then exits and the door must leave no process.
pub fn end_a_container(container: &mut StartedContainer) {
    drop(container.input.take());
    wait_for_a_child(&mut container.child, 5);
}

/// What:
/// Kills a container with `SIGKILL`.
/// Why:
/// The door must end then too.
pub fn kill_a_container(container: &mut StartedContainer) {
    let _ = container.child.kill();
    wait_for_a_child(&mut container.child, 5);
}

/// What:
/// Waits for a child process to end within a bound.
/// Why:
/// No test may wait for ever.
pub fn wait_for_a_child(
    child: &mut Child,
    seconds: u64,
) -> std::process::ExitStatus {
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().expect("can look at the child") {
            return status;
        }
        assert!(
            started.elapsed() < Duration::from_secs(seconds),
            "the child did not end"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
/// What the command wrote and whether it succeeded.
/// Why:
/// The hook command reports readiness through its exit status.
pub struct CommandEnd {
    /// Whether it ended with code zero.
    pub success: bool,
    /// What it wrote to standard error.
    pub stderr: Vec<u8>,
}

/// What:
/// The certificate folder that the door of one container removes.
/// Why:
/// The test checks that it is gone when the container ends.
pub fn certificates_folder(
    folder: &std::path::Path,
    pid: u32,
) -> std::path::PathBuf {
    return folder.join(format!("certificates-{pid}"));
}

/// What:
/// Runs `secret open-the-door` with the OCI state of a container.
/// Why:
/// This is how Podman runs a `createRuntime` hook.
pub fn run_the_door_command(
    program: &str,
    port: u16,
    pid: u32,
    names: &std::path::Path,
    hosts: &std::path::Path,
    folder: &std::path::Path,
) -> CommandEnd {
    return run_the_door_command_with_open_file_limit(
        program, port, pid, names, hosts, folder, None,
    );
}

/// What:
/// Runs `secret open-the-door` with a chosen open file limit for the child.
/// Why:
/// The test gives the door a small limit to make its connection bound small.
///
pub fn run_the_door_command_with_open_file_limit(
    program: &str,
    port: u16,
    pid: u32,
    names: &std::path::Path,
    hosts: &std::path::Path,
    folder: &std::path::Path,
    open_file_limit: Option<(u64, u64)>,
) -> CommandEnd {
    let certificates = certificates_folder(folder, pid);
    fs::create_dir_all(&certificates).expect("the certificate folder is made");
    fs::write(certificates.join("ours.pem"), b"OURS\n").expect("the certificate is written");
    let mut command = Command::new(program);
    command
        .args([
            "open-the-door",
            "--port",
            &port.to_string(),
            "--names",
            names.to_str().expect("a UTF-8 names path"),
            "--hosts",
            hosts.to_str().expect("a UTF-8 hosts path"),
            "--certificates",
            certificates.to_str().expect("a UTF-8 certificates path"),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some((soft, hard)) = open_file_limit {
        // What:
        // Sets the open file limit of the child before the hook runs.
        // Why:
        // The helper inherits the limit and finds its bound from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawn(program, { preExec: () => setrlimit(RLIMIT_NOFILE, { soft, hard }) });
        // ```
        //
        // SAFETY: the closure runs in the child before `exec` and calls only `setrlimit`.
        unsafe {
            command.pre_exec(move || {
                let limit = libc::rlimit {
                    rlim_cur: soft,
                    rlim_max: hard,
                };
                // SAFETY: `limit` lives until the call returns, and only this child is changed.
                if libc::setrlimit(libc::RLIMIT_NOFILE, &raw const limit) != 0 {
                    return Err(io::Error::last_os_error());
                }
                return Ok(());
            });
        }
    }
    let mut child = command.spawn().expect("the door command starts");
    let state = format!(
        "{{\"ociVersion\":\"1.0.2\",\"id\":\"door-test\",\"status\":\"creating\",\"pid\":{pid},\"bundle\":\"{}\"}}",
        folder.display()
    );
    child
        .stdin
        .take()
        .expect("the state goes in")
        .write_all(state.as_bytes())
        .expect("the state is written");
    let started = Instant::now();
    loop {
        if child.try_wait().expect("can look at the hook").is_some() {
            break;
        }
        if started.elapsed() > Duration::from_secs(5) {
            let _ = child.kill();
            panic!("the door command did not return");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let output: Output = child.wait_with_output().expect("can read the answer");
    return CommandEnd {
        success: output.status.success(),
        stderr: output.stderr,
    };
}

/// What:
/// The processes of the door that are still alive for a port.
/// Why:
/// The test checks that none is left when the container ends.
pub fn helpers_for_port(port: u16) -> Vec<u32> {
    let mut found: Vec<u32> = Vec::new();
    let marker = format!("--port\u{0}{port}\u{0}");
    let entries = fs::read_dir("/proc").expect("can list processes");
    for item in entries {
        let Ok(entry) = item else {
            continue;
        };
        let Ok(number) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let Ok(bytes) = fs::read(format!("/proc/{number}/cmdline")) else {
            continue;
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        if text.contains("open-the-door") && text.contains(&marker) {
            found.push(number);
        }
    }
    return found;
}

/// What:
/// Waits until no helper for a port is left.
/// Why:
/// Ending a container must leave no process.
pub fn wait_until_no_helper(
    port: u16,
    seconds: u64,
) {
    let started = Instant::now();
    loop {
        reap_orphans();
        let found = helpers_for_port(port);
        if found.is_empty() {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(seconds),
            "helpers left for port {port}: {found:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
/// Waits until only the named helpers remain for a port.
/// Why:
/// One container's door ends while another door in the same network keeps working.
pub fn wait_until_only_helpers(
    port: u16,
    expected: &[u32],
    seconds: u64,
) {
    let started = Instant::now();
    loop {
        reap_orphans();
        let mut found = helpers_for_port(port);
        found.sort_unstable();
        let mut wanted = expected.to_vec();
        wanted.sort_unstable();
        if found == wanted {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(seconds),
            "helpers for port {port} are {found:?}, expected {wanted:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
/// Starts a second process in the same network as a container.
/// Why:
/// Two containers can share one network,
/// and each one has its own process number.
pub fn start_a_process_in_the_netns(container_pid: u32) -> Child {
    return Command::new("nsenter")
        .args([
            &format!("--net=/proc/{container_pid}/ns/net"),
            "sleep",
            "300",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the second process starts");
}

/// What:
/// Ends a process that was started beside a test.
/// Why:
/// Its network namespace stays while another door is still in it.
pub fn end_a_process(child: &mut Child) {
    let _ = child.kill();
    let _ = wait_for_a_child(child, 5);
}

/// What:
/// Starts one client inside the container's network.
/// Why:
/// A client that must run beside the test is started without waiting.
pub fn start_a_client(
    container_pid: u32,
    folder: &std::path::Path,
    name: &str,
    port: u16,
    request: &[u8],
    mode: &str,
    after: &[u8],
) -> (Child, std::path::PathBuf) {
    let request_file = folder.join(format!("{name}-request"));
    let after_file = folder.join(format!("{name}-after"));
    let response_file = folder.join(format!("{name}-response"));
    fs::write(&request_file, request).expect("the request is written");
    fs::write(&after_file, after).expect("the after text is written");
    let program = std::env::current_exe().expect("the test binary path");
    let child = Command::new("nsenter")
        .args([
            &format!("--net=/proc/{container_pid}/ns/net"),
            program.to_str().expect("a UTF-8 test path"),
            "--ignored",
            "--nocapture",
            "--exact",
            CLIENT_ROLE,
        ])
        .env("SECRET_DOOR_TEST_REQUEST", &request_file)
        .env("SECRET_DOOR_TEST_AFTER", &after_file)
        .env("SECRET_DOOR_TEST_RESPONSE", &response_file)
        .env("SECRET_DOOR_TEST_PORT", port.to_string())
        .env("SECRET_DOOR_TEST_MODE", mode)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the client starts");
    return (child, response_file);
}

/// What:
/// Runs one client inside the container's network.
/// Why:
/// The door listens only in that network.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runAClient(pid: number, name: string, port: number, request: Uint8Array, mode: string, after: Uint8Array): Promise<Uint8Array>;
/// ```
pub fn run_a_client(
    container_pid: u32,
    folder: &std::path::Path,
    name: &str,
    port: u16,
    request: &[u8],
    mode: &str,
    after: &[u8],
) -> Vec<u8> {
    let (mut child, response_file) =
        start_a_client(container_pid, folder, name, port, request, mode, after);
    let status = wait_for_a_child(&mut child, 10);
    assert!(
        status.success(),
        "the client for {name} failed with {status}"
    );
    return fs::read(&response_file).expect("the client wrote its response");
}

/// What:
/// Starts a client that sends a request and holds its connection open,
/// and returns once that connection stands.
/// Why:
/// A bad request must not stop another connection to the door,
/// and a test that fills every place of the door must know that each one is taken
/// before it asks for one more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startAHoldingClient(pid: number, name: string, port: number, request: Uint8Array): ChildProcess;
/// ```
pub fn start_a_holding_client(
    container_pid: u32,
    folder: &std::path::Path,
    name: &str,
    port: u16,
    request: &[u8],
) -> Child {
    let (child, connected_file) =
        start_a_client(container_pid, folder, name, port, request, "hold", b"");
    wait_for_a_file(&connected_file, 5);
    return child;
}

/// What:
/// Splits an HTTP answer into its head and body.
/// Why:
/// The tests check the status line and the sentence.
pub fn split_an_answer(answer: &[u8]) -> (String, String) {
    let text = String::from_utf8_lossy(answer).into_owned();
    let Some(position) = text.find("\r\n\r\n") else {
        return (text, String::new());
    };
    return (text[..position].to_owned(), text[position + 4..].to_owned());
}

/// What:
/// The number in the status line of an HTTP answer.
/// Why:
/// Every test checks which answer the door gave.
pub fn status_of(head: &str) -> u16 {
    return head
        .split_whitespace()
        .nth(1)
        .and_then(|word| return word.parse().ok())
        .unwrap_or(0);
}

/// What:
/// Runs the cleanup role in its own process with a sentinel file inherited.
/// Why:
/// It shows that a helper gives up its environment,
/// files and folder and gains no rights.
pub fn run_the_cleanup_role(folder: &std::path::Path) -> String {
    let sentinel = folder.join("cleanup-sentinel");
    let result = folder.join("cleanup-result");
    fs::write(&sentinel, "sentinel").expect("the sentinel is written");
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&sentinel)
        .expect("the sentinel opens");
    let number = file.as_raw_fd();
    // SAFETY: the file is open, and the flag is set for the process that will start next.
    let _ = unsafe { libc::fcntl(number, libc::F_SETFD, 0) };
    let program = std::env::current_exe().expect("the test binary path");
    let mut child = Command::new(program)
        .args(["--ignored", "--nocapture", "--exact", CLEANUP_ROLE])
        .env("SECRET_DOOR_TEST_RESULT", &result)
        .env("SECRET_DOOR_TEST_SENTINEL_NUMBER", number.to_string())
        .env("SECRET_DOOR_TEST_SENTINEL_PATH", &sentinel)
        .env("SECRET_DOOR_TEST_MARKER", "must-be-gone")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the cleanup helper starts");
    // SAFETY: the file is still open in this process.
    let _ = unsafe { libc::fcntl(number, libc::F_SETFD, libc::FD_CLOEXEC) };
    drop(file);
    let status = wait_for_a_child(&mut child, 5);
    assert!(status.success(), "the cleanup helper failed with {status}");
    return fs::read_to_string(&result).expect("the cleanup helper wrote a result");
}
