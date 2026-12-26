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

/// Folder of the private server.
use std::path::{
    Path,
    PathBuf,
};
/// The server programs and the second run of the test.
use std::process::{
    Child,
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

/// What `pw-dump` prints.
use serde_json::Value;

/// The environment variable that says this process already runs against a private server.
const INSIDE: &str = "MUSIC_PLAYER_PRIVATE_SOUND_SERVER";
/// The name of the null sink.
pub(super) const SINK: &str = "testsink";
/// The longest a server
/// or a node is waited for.
pub(super) const PATIENCE: Duration = Duration::from_secs(10);

/// The environment of everything that talks to the private server.
fn private_environment(
    command: &mut Command,
    root: &Path,
) {
    command
        .env("XDG_RUNTIME_DIR", root)
        .env("HOME", root)
        .env("XDG_CONFIG_HOME", root.join("config"))
        .env("XDG_STATE_HOME", root.join("state"))
        .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent")
        .env("DBUS_SYSTEM_BUS_ADDRESS", "unix:path=/nonexistent")
        .env(
            "PULSE_SERVER",
            format!("unix:{}/pulse/native", root.display()),
        )
        .env_remove("PIPEWIRE_REMOTE")
        .env_remove("PIPEWIRE_RUNTIME_DIR")
        .env_remove("PIPEWIRE_NODE")
        .env(INSIDE, "1");
}

/// The running server programs;
/// dropping it stops them and removes the folder.
struct Servers {
    /// The folder that is the servers' runtime,
    /// home,
    /// settings and state.
    root: PathBuf,
    /// The programs,
    /// in the order they were started.
    children: Vec<Child>,
}

/// Stops the server programs when the test is over,
/// also when it failed.
impl Drop for Servers {
    /// Ends the programs and waits for them,
    /// so none outlives the test.
    fn drop(&mut self) {
        // A failed test shows what the session manager said, since the folder goes away.
        if std::thread::panicking() {
            let log =
                std::fs::read_to_string(self.root.join("wireplumber.log")).unwrap_or_default();
            for line in log.lines().rev().take(15) {
                eprintln!("wireplumber: {line}");
            }
        }
        for child in self.children.iter_mut().rev() {
            drop(child.kill());
            drop(child.wait());
        }
        drop(std::fs::remove_dir_all(&self.root));
    }
}

/// Starts one server program with its own log file.
fn start(
    root: &Path,
    program: &str,
    arguments: &[&str],
) -> Child {
    let log = std::fs::File::create(root.join(format!("{program}.log"))).expect("a log file");
    let mut command = Command::new(program);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log);
    private_environment(&mut command, root);
    return command
        .spawn()
        .unwrap_or_else(|error| panic!("{program} did not start: {error}"));
}

/// Waits until `ready` answers yes,
/// and fails the test with `what` when it never does.
pub(super) fn wait_until(
    what: &str,
    mut ready: impl FnMut() -> bool,
) {
    let deadline = Instant::now() + PATIENCE;
    while !ready() {
        assert!(Instant::now() < deadline, "waited in vain: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Runs a program of the private server and gives what it printed;
/// only for use inside the second run.
pub(super) fn output_of(
    program: &str,
    arguments: &[&str],
) -> String {
    // `timeout` ends a program that a server never answers, so a test fails instead of hanging.
    let answer = Command::new("timeout")
        .arg(PATIENCE.as_secs().to_string())
        .arg(program)
        .args(arguments)
        .output()
        .expect("the program starts");
    return String::from_utf8_lossy(&answer.stdout).into_owned();
}

/// Makes the null sink every test plays into.
pub(super) fn make_the_sink() {
    output_of(
        "pw-cli",
        &[
            "create-node",
            "adapter",
            &format!(
                "{{ factory.name=support.null-audio-sink node.name={SINK} media.class=Audio/Sink object.linger=true audio.position=[FL FR] }}"
            ),
        ],
    );
    wait_until("the null sink", || return node_named(SINK).is_some());
    // The session manager is ready once it has made this sink the default one.
    wait_until("the session manager", || {
        return output_of("pw-metadata", &["-n", "default"]).contains(SINK);
    });
}

/// Every object the server knows,
/// as `pw-dump` tells it.
pub(super) fn objects() -> Vec<Value> {
    return serde_json::from_str(&output_of("pw-dump", &[])).unwrap_or_default();
}

/// The first node with this `node.name`.
pub(super) fn node_named(name: &str) -> Option<Value> {
    return objects().into_iter().find(|object| {
        return object["type"] == "PipeWire:Interface:Node"
            && object["info"]["props"]["node.name"] == name;
    });
}

/// Runs `body` against a private server;
/// `name` is the test function's name and `module` its `module_path!()`.
pub(super) fn in_a_private_server(
    module: &str,
    name: &str,
    body: impl FnOnce(),
) {
    if std::env::var_os(INSIDE).is_some() {
        make_the_sink();
        body();
        return;
    }
    /// One folder per test,
    /// also when several tests run one after another in one process.
    static NUMBER: AtomicUsize = AtomicUsize::new(0);
    let number = NUMBER.fetch_add(1, Ordering::Relaxed);
    // A socket's path is short, so no folder under the build directory serves; whoever runs these tests names one.
    let short = std::env::var_os("TMPDIR")
        .expect("TMPDIR names a folder with a path short enough for a socket");
    let root = PathBuf::from(short).join(format!("mp-sound-{}-{number}", std::process::id()));
    std::fs::create_dir_all(&root).expect("the private server's folder");
    let mut servers = Servers {
        root: root.clone(),
        children: Vec::new(),
    };
    servers.children.push(start(&root, "pipewire", &[]));
    wait_until("the server's socket", || {
        return root.join("pipewire-0").exists();
    });
    servers
        .children
        .push(start(&root, "wireplumber", &["--profile", "policy"]));
    servers.children.push(start(&root, "pipewire-pulse", &[]));
    wait_until("the PulseAudio socket", || {
        return root.join("pulse/native").exists();
    });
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
