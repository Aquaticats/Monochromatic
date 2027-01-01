//! A private PipeWire for the tests of the sound output:
//! a server,
//! a session manager that links streams but drives no hardware (WirePlumber's `policy` profile),
//! the PulseAudio layer,
//! and one null sink.
//!
//! A test calls `in_a_private_server`.
//! The first call starts the servers in a folder of their own
//! and runs the same test again in a process whose environment points only at them,
//! so nothing reaches the sound server of a person's session and nothing sounds.
//! It needs the programs `pipewire`,
//! `wireplumber`,
//! `pipewire-pulse`,
//! `pw-cli`,
//! `pw-dump`,
//! `pw-link` and `pactl`.
//! The sockets live under `TMPDIR`,
//! whose path has to be short enough for a socket's name.
//! The server programs themselves live in `output_pipewire_private_server_processes.rs`.

/// Folder of the private server.
use std::path::{
    Path,
    PathBuf,
};
/// The second run of the test.
use std::process::{
    Command,
    Stdio,
};
/// Numbers the folders.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Waits and timestamps.
use std::time::{
    Duration,
    Instant,
};

/// The server programs,
/// started and stopped by a file of their own.
#[path = "output_pipewire_private_server_processes.rs"]
mod processes;
/// Import the server-program holder and its environment writer.
/// What:
///     `Servers` owns the started programs and stops them when dropped,
///     and `private_environment` points one program at the private server.
/// Why:
///     the test harness starts one server and runs every program against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Servers, privateEnvironment } from "./output_pipewire_private_server_processes";
/// ```
use processes::{
    Servers,
    private_environment,
};

/// What `pw-dump` prints.
use serde_json::Value;

/// The environment variable that says this process already runs against a private server.
const INSIDE: &str = "MUSIC_PLAYER_PRIVATE_SOUND_SERVER";
/// The name of the null sink.
pub(crate) const SINK: &str = "testsink";
/// The longest a server
/// or a node is waited for.
pub(crate) const PATIENCE: Duration = Duration::from_secs(10);
/// The file the child writes when it asks the outer test to stop the servers.
const RESTART_REQUEST: &str = "restart-request";
/// The file the outer test writes when the servers stopped.
const RESTART_STOPPED: &str = "restart-stopped";
/// The file the child writes when it asks the outer test to start the servers again.
const RESTART_PROCEED: &str = "restart-proceed";
/// The file the outer test writes when the servers are back and the sink is made.
const RESTART_BACK: &str = "restart-back";
/// How long a test may take while the servers are stopped and started again.
const RESTART_PATIENCE: Duration = Duration::from_secs(120);
/// How often the outer test looks for the child's files and its end.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Waits until `ready` answers yes,
/// and fails the test with `what` when it never does.
pub(crate) fn wait_until(
    what: &str,
    mut ready: impl FnMut() -> bool,
) {
    let deadline = Instant::now() + PATIENCE;
    while !ready() {
        assert!(Instant::now() < deadline, "waited in vain: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The folder of the private server this process talks to.
fn root_of_environment() -> PathBuf {
    return PathBuf::from(
        std::env::var_os("XDG_RUNTIME_DIR").expect("the private server's folder"),
    );
}

/// Runs a program of the private server in `root` and gives what it printed.
fn output_in(
    root: &Path,
    program: &str,
    arguments: &[&str],
) -> String {
    // `timeout` ends a program that a server never answers, so a test fails instead of hanging.
    let mut command = Command::new("timeout");
    command
        .arg(PATIENCE.as_secs().to_string())
        .arg(program)
        .args(arguments);
    private_environment(&mut command, root);
    let answer = command.output().expect("the program starts");
    return String::from_utf8_lossy(&answer.stdout).into_owned();
}

/// Runs a program of the private server and gives what it printed;
/// only for use inside the second run.
pub(crate) fn output_of(
    program: &str,
    arguments: &[&str],
) -> String {
    return output_in(&root_of_environment(), program, arguments);
}

/// Makes the null sink every test plays into.
pub(crate) fn make_the_sink() {
    return make_the_sink_in(&root_of_environment());
}

/// Makes the null sink in one private server's folder.
fn make_the_sink_in(root: &Path) {
    output_in(
        root,
        "pw-cli",
        &[
            "create-node",
            "adapter",
            &format!(
                "{{ factory.name=support.null-audio-sink node.name={SINK} media.class=Audio/Sink object.linger=true audio.position=[FL FR] }}"
            ),
        ],
    );
    wait_until("the null sink", || {
        return node_named_in(root, SINK).is_some();
    });
    // The session manager is ready once it has made this sink the default one.
    wait_until("the session manager", || {
        return output_in(root, "pw-metadata", &["-n", "default"]).contains(SINK);
    });
}

/// Every object the server knows,
/// as `pw-dump` tells it.
pub(crate) fn objects() -> Vec<Value> {
    return objects_in(&root_of_environment());
}

/// Every object one private server knows.
fn objects_in(root: &Path) -> Vec<Value> {
    return serde_json::from_str(&output_in(root, "pw-dump", &[])).unwrap_or_default();
}

/// The first node with this `node.name`.
pub(crate) fn node_named(name: &str) -> Option<Value> {
    return node_named_in(&root_of_environment(), name);
}

/// The first node with this `node.name` in one private server.
fn node_named_in(
    root: &Path,
    name: &str,
) -> Option<Value> {
    return objects_in(root).into_iter().find(|object| {
        return object["type"] == "PipeWire:Interface:Node"
            && object["info"]["props"]["node.name"] == name;
    });
}

/// Asks the outer test to stop the servers while this test runs.
pub(crate) fn ask_to_take_the_servers_apart() {
    std::fs::write(root_of_environment().join(RESTART_REQUEST), b"stop")
        .expect("the restart request is written");
}

/// Waits until the outer test stopped the servers.
pub(crate) fn wait_until_the_servers_are_stopped() {
    wait_until("the servers are stopped", || {
        return root_of_environment().join(RESTART_STOPPED).exists();
    });
}

/// Asks the outer test to start the servers again.
pub(crate) fn let_the_servers_start_again() {
    std::fs::write(root_of_environment().join(RESTART_PROCEED), b"start")
        .expect("the restart request is written");
}

/// Waits until the outer test started the servers and made the sink again.
pub(crate) fn wait_until_the_servers_are_back() {
    wait_until("the servers are back", || {
        return root_of_environment().join(RESTART_BACK).exists();
    });
}

/// The folder one private server test works in,
/// with a path short enough for a socket's name.
fn private_server_folder(number: usize) -> PathBuf {
    // A socket's path is short, so no folder under the build directory serves; whoever runs these tests names one.
    let short = std::env::var_os("TMPDIR")
        .expect("TMPDIR names a folder with a path short enough for a socket");
    let root = PathBuf::from(short).join(format!("mp-sound-{}-{number}", std::process::id()));
    std::fs::create_dir_all(&root).expect("the private server's folder");
    return root;
}

/// The folder of the next private server test in this process.
fn next_private_server_folder() -> PathBuf {
    /// One folder per test,
    /// also when several tests run one after another in one process.
    static NUMBER: AtomicUsize = AtomicUsize::new(0);
    let number = NUMBER.fetch_add(1, Ordering::Relaxed);
    return private_server_folder(number);
}

/// Runs `body` against a private server;
/// `name` is the test function's name and `module` its `module_path!()`.
pub(crate) fn in_a_private_server(
    module: &str,
    name: &str,
    body: impl FnOnce(),
) {
    if std::env::var_os(INSIDE).is_some() {
        make_the_sink();
        body();
        return;
    }
    let root = next_private_server_folder();
    let mut servers = Servers {
        root: root.clone(),
        children: Vec::new(),
    };
    servers.start_all();
    let (_crate_name, in_crate) = module.split_once("::").expect("a module of the crate");
    let mut again = Command::new(std::env::current_exe().expect("the test program"));
    again.args([
        "--exact",
        &format!("{in_crate}::{name}"),
        "--ignored",
        "--nocapture",
    ]);
    private_environment(&mut again, &root);
    let answer = again.output().expect("the test runs again");
    let printed = String::from_utf8_lossy(&answer.stdout).into_owned();
    eprintln!("{printed}{}", String::from_utf8_lossy(&answer.stderr));
    assert!(
        answer.status.success(),
        "the test against the private server failed"
    );
    assert!(printed.contains("1 passed"), "the second run ran no test");
}

/// Runs `body` against a private server that the outer test stops and starts again while `body` runs.
/// `body` asks at the points it chooses with [`ask_to_take_the_servers_apart`] and [`let_the_servers_start_again`].
pub(crate) fn in_a_private_server_taken_apart(
    module: &str,
    name: &str,
    body: impl FnOnce(),
) {
    if std::env::var_os(INSIDE).is_some() {
        make_the_sink();
        body();
        return;
    }
    let root = next_private_server_folder();
    let mut servers = Servers {
        root: root.clone(),
        children: Vec::new(),
    };
    servers.start_all();
    let (_crate_name, in_crate) = module.split_once("::").expect("a module of the crate");
    let mut again = Command::new(std::env::current_exe().expect("the test program"));
    again.args([
        "--exact",
        &format!("{in_crate}::{name}"),
        "--ignored",
        "--nocapture",
    ]);
    private_environment(&mut again, &root);
    // The child's output is read while the test runs so a full pipe cannot stop it.
    again.stdout(Stdio::piped()).stderr(Stdio::inherit());
    let mut child = again.spawn().expect("the test runs again");
    let mut stdout = child.stdout.take().expect("the child's output is piped");
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        drop(std::io::Read::read_to_string(&mut stdout, &mut text));
        return text;
    });
    let deadline = Instant::now() + RESTART_PATIENCE;
    let mut stopped = false;
    let mut back = false;
    loop {
        if let Some(status) = child.try_wait().expect("the child's state") {
            let printed = reader.join().expect("the output reader ends");
            eprintln!("{printed}");
            assert!(
                status.success(),
                "the test against the private server failed"
            );
            assert!(printed.contains("1 passed"), "the second run ran no test");
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the test against the private server did not end"
        );
        if !stopped && root.join(RESTART_REQUEST).exists() {
            servers.stop_all();
            std::fs::write(root.join(RESTART_STOPPED), b"stopped")
                .expect("the stopped answer is written");
            stopped = true;
        }
        if stopped && !back && root.join(RESTART_PROCEED).exists() {
            servers.start_all();
            make_the_sink_in(&root);
            std::fs::write(root.join(RESTART_BACK), b"back").expect("the back answer is written");
            back = true;
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}
