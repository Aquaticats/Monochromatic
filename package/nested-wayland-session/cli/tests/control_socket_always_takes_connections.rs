//! What:
//!  The real compositor's control socket answers a new client in each of the six states the decision record names,
//!  checked through the shared test harness.
//! Why:
//!  The control server must take a connection and say something to it within a bound,
//!  whatever else the compositor is doing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // aServerAlwaysTakesConnections({ start, connect, ... });
//! ```
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

/// What:
///  The shared six-state server check and the types its caller fills in.
/// Why:
///  One check holds all six states,
///  so this test supplies only what only this program knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aServerAlwaysTakesConnections } from 'a-server-always-takes-connections';
/// ```
use a_server_always_takes_connections::{
    ServerAnswer,
    ServerConnection,
    ServerUnderCheck,
    a_server_always_takes_connections,
};
/// What:
///  The control server's wait for the event loop and its conversation cap.
/// Why:
///  The test's probe bound stays above the server's timeout,
///  and the harness opens as many clients as the cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EVENT_LOOP_WAIT_BOUND, MAX_CONVERSATIONS } from 'nested-wayland-session/control';
/// ```
use nested_wayland_session::control::{
    EVENT_LOOP_WAIT_BOUND,
    MAX_CONVERSATIONS,
};
/// What:
///  Standard library items for the started program,
///  its socket and bounded waits.
/// Why:
///  The check hands closures that build a command,
///  connect,
///  send and read bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process'; import net from 'node:net';
/// ```
use std::{
    any::Any,
    collections::BTreeSet,
    fs,
    io::{
        self,
        Read,
        Write,
    },
    os::unix::{
        net::UnixStream,
        process::CommandExt,
    },
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Stdio,
    },
    sync::atomic::{
        AtomicU32,
        Ordering,
    },
    time::{
        Duration,
        Instant,
    },
};

/// The first line a new client sends,
/// a command that needs no compositor state.
const FIRST_WORDS: &[u8] = b"ping\n";

/// How long the harness waits for one new client to get a word.
///
/// What:
///  The event loop wait bound plus room for the command's own reply,
///  which is longer than the red server's bound by design.
/// Why:
///  The server answers a stuck event loop with its own timeout line before this bound passes.
const CHECK_BOUND: Duration = Duration::from_secs(EVENT_LOOP_WAIT_BOUND.as_secs() + 5);

/// The hosted program's command,
/// a sleeper that stays alive until the check kills it.
const HOSTED_PROGRAM: &[&str] = &["/bin/sleep", "60"];

/// The fictional screen size for the headless software renderer.
const SCREEN_SIZE: &str = "400x300";

/// A sequence number that keeps each FIFO of one test run apart.
static FIFO_SEQUENCE: AtomicU32 = AtomicU32::new(0);

/// How long a connect retry sleeps while the compositor is still starting.
const CONNECT_RETRY_PAUSE: Duration = Duration::from_millis(10);

/// Connects to `path` before `deadline`,
/// retrying while the compositor starts.
///
/// What:
///  `UnixStream::connect` returns `ConnectionRefused` or `NotFound` until the compositor binds its control socket;
///  the loop retries until `deadline` and returns the last error.
/// Why:
///  The shared check starts the program and calls the setup immediately,
///  before the event loop has bound the socket.
fn connect_before(
    path: &Path,
    deadline: Instant,
) -> io::Result<UnixStream> {
    loop {
        match UnixStream::connect(path) {
            Ok(stream) => return Ok(stream),
            Err(error) => {
                let now = Instant::now();
                if now >= deadline {
                    return Err(error);
                }
                let left = deadline.saturating_duration_since(now);
                std::thread::sleep(left.min(CONNECT_RETRY_PAUSE));
            }
        }
    }
}

/// The private runtime folder that holds the socket and FIFO paths of one test.
///
/// What:
///  A folder under the test process's short runtime directory,
///  removed when dropped.
/// Why:
///  A Unix socket path must fit the kernel's address limit,
///  and the FIFO is disposable with the test.
struct Scratch {
    /// The directory that holds the control socket and FIFO files.
    directory: PathBuf,
}

impl Scratch {
    /// Creates the short private directory for this test process.
    ///
    /// What:
    ///  `std::env::var_os("XDG_RUNTIME_DIR")` names the process's short runtime folder;
    ///  the test makes one child directory named `k` under it.
    /// Why:
    ///  The socket path `k/c` leaves room for the socket name inside the runtime folder.
    fn new() -> io::Result<Scratch> {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR")
            .ok_or_else(|| return io::Error::other("XDG_RUNTIME_DIR is not set"))?;
        let directory = PathBuf::from(runtime).join("k");
        let _ = std::fs::remove_dir_all(&directory);
        std::fs::create_dir_all(&directory)?;
        return Ok(Scratch {
            directory,
        });
    }

    /// Path of the compositor's control socket.
    fn socket(&self) -> PathBuf {
        return self.directory.join("c");
    }
}

impl Drop for Scratch {
    /// Removes the runtime folder and everything inside it.
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

/// A fresh compositor's control socket takes a new client and says something in every state.
///
/// What:
///  Runs the shared six-state check against the built compositor binary.
/// Why:
///  One real run shows the accept thread,
///  conversation cap,
///  inclusive timeout and ending path keep a new client from sitting in front of a door nobody opens.
#[test]
fn the_control_socket_takes_a_new_client_in_each_of_the_six_states() {
    let scratch = match Scratch::new() {
        Ok(value) => value,
        Err(error) => panic!("could not make the test runtime folder: {error}"),
    };
    let start_socket = scratch.socket();
    let connect_socket = scratch.socket();
    let work_socket = scratch.socket();
    let end_socket = scratch.socket();
    let work_directory = scratch.directory.clone();
    let start = move || -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
        command
            .args([
                "--headless",
                "--gpu",
                "software",
                "--size",
                SCREEN_SIZE,
                "--socket",
            ])
            .arg(&start_socket)
            .arg("--");
        command.args(HOSTED_PROGRAM);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .env_remove("DISPLAY")
            .env_remove("XAUTHORITY")
            .env_remove("WAYLAND_DISPLAY")
            .env_remove("WAYLAND_SOCKET")
            .env_remove("DBUS_SESSION_BUS_ADDRESS")
            .env_remove("DBUS_STARTER_ADDRESS")
            .env_remove("DBUS_STARTER_BUS_TYPE");
        return command;
    };
    let connect = move |_time_left: Duration| -> io::Result<Box<dyn ServerConnection>> {
        let stream = UnixStream::connect(&connect_socket)?;
        return Ok(Box::new(stream) as Box<dyn ServerConnection>);
    };
    let said_something = |connection: &mut dyn ServerConnection| -> ServerAnswer {
        let mut word = [0u8; 16];
        match connection.read(&mut word) {
            Ok(0) => return ServerAnswer::ClosedWithoutWord,
            Ok(_) => return ServerAnswer::SaidSomething,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::ConnectionReset | io::ErrorKind::BrokenPipe
                ) =>
            {
                return ServerAnswer::ClosedWithoutWord;
            }
            Err(_) => return ServerAnswer::SaidNothing,
        }
    };
    let make_work_stick = move |time_left: Duration| -> io::Result<Box<dyn Any>> {
        let number = FIFO_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let fifo = work_directory.join(format!("f{number}"));
        let created = Command::new("mkfifo").arg(&fifo).status()?;
        if !created.success() {
            return Err(io::Error::other(format!(
                "making the blocking FIFO {} failed: {created}",
                fifo.display()
            )));
        }
        let deadline = Instant::now() + time_left;
        let mut stream = connect_before(&work_socket, deadline)?;
        let left = deadline.saturating_duration_since(Instant::now());
        stream.set_write_timeout(Some(left))?;
        stream.write_all(format!("screenshot {}\n", fifo.display()).as_bytes())?;
        return Ok(Box::new(()) as Box<dyn Any>);
    };
    let ask_to_end = move |time_left: Duration| -> io::Result<()> {
        let deadline = Instant::now() + time_left;
        let mut stream = connect_before(&end_socket, deadline)?;
        let left = deadline.saturating_duration_since(Instant::now());
        stream.set_write_timeout(Some(left))?;
        stream.set_read_timeout(Some(time_left))?;
        stream.write_all(b"quit\n")?;
        let mut answer = [0u8; 8];
        let read = stream.read(&mut answer).map_err(|error| {
            return io::Error::new(
                error.kind(),
                format!("the server did not answer the ending request before the bound: {error}"),
            );
        })?;
        if read == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the server said nothing before closing the ending request",
            ));
        }
        return Ok(());
    };
    let server = ServerUnderCheck {
        start: &start,
        connect: &connect,
        first_words: FIRST_WORDS,
        said_something: &said_something,
        make_work_stick: &make_work_stick,
        ask_to_end: &ask_to_end,
        serves_at_once: MAX_CONVERSATIONS,
        bound: Some(CHECK_BOUND),
    };
    if let Err(error) = a_server_always_takes_connections(server) {
        panic!("the control socket did not take a new client in every state:\n{error}");
    }
}

/// The files a process holds open,
/// by descriptor number.
///
/// What:
///  Reads `/proc/<pid>/fd` and parses each entry's name as a number.
/// Why:
///  The open-file limit bounds descriptor numbers,
///  so the test names the one free number below the limit it sets.
fn open_descriptor_numbers(pid: u32) -> BTreeSet<u64> {
    let mut open: BTreeSet<u64> = BTreeSet::new();
    for entry in fs::read_dir(format!("/proc/{pid}/fd")).expect("reading the server's descriptors")
    {
        let entry = entry.expect("reading one server descriptor entry");
        if let Some(number) = entry
            .file_name()
            .to_str()
            .and_then(|text| return text.parse::<u64>().ok())
        {
            open.insert(number);
        }
    }
    return open;
}

/// The soft open-file limit that leaves exactly one descriptor number free below it.
///
/// What:
///  Counts upward until it finds the one number under the returned limit that the server lacks.
/// Why:
///  One free place lets the server accept the client that fills its table,
///  and leaves no place for a second accept while the reserve is still held.
fn limit_leaving_one_free_place(open: &BTreeSet<u64>) -> u64 {
    let mut free: usize = 0;
    let mut limit: u64 = 0;
    while free < 1 {
        if !open.contains(&limit) {
            free += 1;
        }
        limit += 1;
    }
    return limit;
}

/// Sets one running process's soft open-file limit through `prlimit`.
///
/// What:
///  Reads the hard limit and writes the smaller soft limit.
/// Why:
///  The server's table fills without touching this test process's own descriptors.
fn set_open_file_limit(
    pid: u32,
    limit: u64,
) {
    let target = pid as libc::pid_t;
    let mut current = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `prlimit` reads the limit into the local `current` and changes nothing.
    let read =
        unsafe { libc::prlimit(target, libc::RLIMIT_NOFILE, std::ptr::null(), &raw mut current) };
    assert_eq!(read, 0, "the server's open-file limit can be read");
    let wanted = libc::rlimit {
        rlim_cur: libc::rlim_t::try_from(limit)
            .expect("the limit fits in the platform's limit type")
            .min(current.rlim_max),
        rlim_max: current.rlim_max,
    };
    // SAFETY: `prlimit` writes the local `wanted` as the server's soft limit.
    let written = unsafe {
        libc::prlimit(
            target,
            libc::RLIMIT_NOFILE,
            &raw const wanted,
            std::ptr::null_mut(),
        )
    };
    assert_eq!(written, 0, "the server's open-file limit can be lowered");
}

/// How many of the server's descriptors lie below `limit`.
///
/// What:
///  Counts the numeric names in `/proc/<pid>/fd` below `limit`.
/// Why:
///  A held reserve fills a place below the limit while no client waits.
fn descriptors_below_limit(
    pid: u32,
    limit: u64,
) -> usize {
    let mut count: usize = 0;
    for entry in fs::read_dir(format!("/proc/{pid}/fd")).expect("reading the server's descriptors")
    {
        let entry = entry.expect("reading one server descriptor entry");
        if let Some(number) = entry
            .file_name()
            .to_str()
            .and_then(|text| return text.parse::<u64>().ok())
            && number < limit
        {
            count += 1;
        }
    }
    return count;
}

/// Lists every descriptor the process holds with the path its open file names.
///
/// What:
///  Reads `/proc/<pid>/fd` and the symbolic link of each entry.
/// Why:
///  A failed count names every place,
///  including any number at or above the limit.
fn describe_descriptors(pid: u32) -> String {
    let mut entries: Vec<(u64, String)> = Vec::new();
    for entry in fs::read_dir(format!("/proc/{pid}/fd")).expect("reading the server's descriptors")
    {
        let entry = entry.expect("reading one server descriptor entry");
        let Ok(number) = entry
            .file_name()
            .to_str()
            .and_then(|text| return text.parse::<u64>().ok())
            .ok_or(())
        else {
            continue;
        };
        let target: String = match fs::read_link(entry.path()) {
            Ok(target) => target.display().to_string(),
            Err(_error) => String::from("unreadable"),
        };
        // What:     `(number, target)` is the one line of this descriptor number.
        // Why:      The failure message sorts them by number.
        entries.push((number, target));
    }
    entries.sort();
    return entries
        .into_iter()
        .map(|(number, target)| return format!("{number}: {target}"))
        .collect::<Vec<String>>()
        .join("\n");
}

/// Describes every thread of the server and the system call it waits in.
///
/// What:
///  Reads each `/proc/<pid>/task/<tid>/comm`,
///  `wchan` and `syscall` and puts them on one line per thread.
/// Why:
///  A failed count shows whether the control thread is waiting in `accept` or somewhere else.
fn describe_threads(pid: u32) -> String {
    let mut lines: Vec<String> = Vec::new();
    let tasks = match fs::read_dir(format!("/proc/{pid}/task")) {
        Ok(entries) => entries,
        Err(error) => return format!("task listing failed: {error}"),
    };
    for entry in tasks {
        let Ok(entry) = entry else { continue };
        let tid: String = entry.file_name().to_string_lossy().into_owned();
        let comm: String = fs::read_to_string(format!("/proc/{pid}/task/{tid}/comm"))
            .unwrap_or_default()
            .trim()
            .to_string();
        let wchan: String = fs::read_to_string(format!("/proc/{pid}/task/{tid}/wchan"))
            .unwrap_or_default()
            .trim()
            .to_string();
        let syscall: String = fs::read_to_string(format!("/proc/{pid}/task/{tid}/syscall"))
            .unwrap_or_default()
            .trim()
            .to_string();
        lines.push(format!("{tid} {comm} wchan={wchan} syscall={syscall}"));
    }
    let unix_table: String = fs::read_to_string(format!("/proc/{pid}/net/unix"))
        .unwrap_or_default()
        .lines()
        .filter(|line| line.contains("k/c") || line.contains("wayland-1"))
        .collect::<Vec<&str>>()
        .join("\n");
    lines.push(format!("unix:\n{unix_table}"));
    return lines.join("\n");
}

/// A started session killed with its process group when the test ends.
struct ChildGuard {
    /// The running session process.
    child: std::process::Child,
}

impl Drop for ChildGuard {
    /// Kills the process group and reaps the child.
    fn drop(&mut self) {
        let group = self.child.id() as libc::pid_t;
        // SAFETY: `killpg` signals the process group this guard started.
        let _ = unsafe { libc::killpg(group, libc::SIGKILL) };
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// A full control door keeps its reserve when no client waits.
///
/// What:
///  Starts a session,
///  lowers its open-file limit until one descriptor place is free,
///  fills that place with a silent client,
///  and checks the reserve still holds its place after the accept loop meets `EMFILE`.
/// Why:
///  Linux answers `accept` with `EMFILE` before it looks whether a client waits,
///  so a door that gives its reserve up there leaves the freed place for another open to take.
#[test]
fn a_full_control_door_keeps_its_reserve_when_no_client_waits() {
    let scratch = Scratch::new().expect("making the test runtime folder");
    let path = scratch.socket();
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
    command
        .args([
            "--headless",
            "--gpu",
            "software",
            "--size",
            SCREEN_SIZE,
            "--socket",
        ])
        .arg(&path)
        .arg("--")
        .args(HOSTED_PROGRAM);
    let stderr_path: PathBuf = scratch.directory.join("stderr.log");
    let stderr_file: fs::File =
        fs::File::create(&stderr_path).expect("creating the session's standard error file");
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(stderr_file))
        .env_remove("DISPLAY")
        .env_remove("XAUTHORITY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("DBUS_STARTER_ADDRESS")
        .env_remove("DBUS_STARTER_BUS_TYPE");
    command.process_group(0);
    let child = command.spawn().expect("starting the compositor session");
    let guard = ChildGuard {
        child,
    };
    let deadline = Instant::now() + Duration::from_secs(10);
    drop(connect_before(&path, deadline).expect("connecting to the control socket"));
    std::thread::sleep(Duration::from_millis(100));
    let pid = guard.child.id();
    let open = open_descriptor_numbers(pid);
    let limit = limit_leaving_one_free_place(&open);
    let before_descriptors: String = describe_descriptors(pid);
    set_open_file_limit(pid, limit);
    let _client = UnixStream::connect(&path).expect("connecting the one client the free place takes");
    std::thread::sleep(Duration::from_millis(300));
    let below = descriptors_below_limit(pid, limit);
    let after_descriptors: String = describe_descriptors(pid);
    let session_errors: String = fs::read_to_string(&stderr_path).unwrap_or_default();
    let threads: String = describe_threads(pid);
    assert_eq!(
        below,
        usize::try_from(limit).expect("the limit is a machine count"),
        "the control door gave its reserve up while no client waited; it holds {below} of {limit} open-file places; open before lowering: {open:?}\nbefore:\n{before_descriptors}\nafter:\n{after_descriptors}\nthreads:\n{threads}\nstderr:\n{session_errors}"
    );
}
