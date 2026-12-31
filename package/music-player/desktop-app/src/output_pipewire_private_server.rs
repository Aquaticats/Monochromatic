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

/// Starts the servers in their folder and waits for their sockets.
impl Servers {
    /// Starts PipeWire,
    /// WirePlumber and the PulseAudio layer,
    /// and waits for each socket.
    fn start_all(&mut self) {
        self.children.push(start(&self.root, "pipewire", &[]));
        wait_until("the server's socket", || {
            return self.root.join("pipewire-0").exists();
        });
        let manager_arguments = session_manager_arguments(&self.root);
        let manager_argument_slices: Vec<&str> = manager_arguments
            .iter()
            .map(|argument| return argument.as_str())
            .collect();
        self.children
            .push(start(&self.root, "wireplumber", &manager_argument_slices));
        self.children.push(start(&self.root, "pipewire-pulse", &[]));
        wait_until("the PulseAudio socket", || {
            return self.root.join("pulse/native").exists();
        });
    }

    /// Stops the running server programs and waits for them,
    /// keeping the folder.
    fn stop_all(&mut self) {
        // A stop signal lets each server unlink its own socket before it ends.
        for child in self.children.iter_mut().rev() {
            drop(
                Command::new("kill")
                    .args(["-TERM", &child.id().to_string()])
                    .status(),
            );
        }
        let deadline = Instant::now() + PATIENCE;
        for child in self.children.iter_mut().rev() {
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    Ok(None) if Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(10));
                    }
                    Ok(None) | Err(_) => {
                        drop(child.kill());
                        drop(child.wait());
                        break;
                    }
                }
            }
        }
        self.children.clear();
        // A server killed after its patience leaves its socket file behind;
        // the next server in the same folder needs the path.
        for socket in ["pipewire-0", "pulse/native"] {
            drop(std::fs::remove_file(self.root.join(socket)));
        }
    }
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
        self.stop_all();
        drop(std::fs::remove_dir_all(&self.root));
    }
}

/// The arguments that make WirePlumber link streams without opening sound hardware.
/// `--profile policy` exists from 0.5;
/// 0.4 instead turns its hardware monitors off through the Lua settings it reads from the folder.
fn session_manager_arguments(root: &Path) -> Vec<String> {
    let help = Command::new("wireplumber")
        .arg("--help")
        .output()
        .map(|answer| {
            return format!(
                "{}{}",
                String::from_utf8_lossy(&answer.stdout),
                String::from_utf8_lossy(&answer.stderr)
            );
        })
        .unwrap_or_default();
    if help.contains("--profile") {
        return vec!["--profile".to_string(), "policy".to_string()];
    }
    // 0.4 enables its monitors in 90-enable-all.lua, so this file sorts before that one.
    let main = root.join("config/wireplumber/main.lua.d");
    std::fs::create_dir_all(&main).expect("the session manager's main settings folder");
    std::fs::write(
        main.join("60-private-server.lua"),
        "alsa_monitor.enabled = false\ndefault_access.properties[\"enable-flatpak-portal\"] = false\n",
    )
    .expect("the session manager's main settings");
    let bluetooth = root.join("config/wireplumber/bluetooth.lua.d");
    std::fs::create_dir_all(&bluetooth).expect("the session manager's bluetooth settings folder");
    std::fs::write(
        bluetooth.join("60-private-server.lua"),
        "bluez_monitor.enabled = false\n",
    )
    .expect("the session manager's bluetooth settings");
    return Vec::new();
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
