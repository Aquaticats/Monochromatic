//! What:
//! The fixture of the scenarios inside the container with its own user manager:
//! the test user's state folder and checkout,
//! the fake podman's call log,
//! the systemctl helpers and the bounded waits.
//! Why:
//! Every scenario uses the container's own manager and home,
//! never this account's.

/// Import the process-environment module for the binary path and the home folder.
use std::env;
/// Import the file-system calls of the fixture.
use std::fs;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process command,
/// output and standard-stream types.
use std::process::{
    Command,
    Output,
    Stdio,
};
/// Import the spans,
/// instant and wall clock of a bounded wait.
use std::time::{
    Duration,
    Instant,
    SystemTime,
    UNIX_EPOCH,
};

/// Import the state folder and the remembered checkout record.
use podman_shadow::lean::automatic_cleaning::service_state::touch_last_use;
use podman_shadow::lean::pass::state_directory;
use podman_shadow::remembered_checkouts::{
    record_file_of,
    write_record,
};

/// The path of the fake podman call log inside the container.
pub const FAKE_CALLS: &str = "/tmp/fake-podman-calls";

/// The home folder of the container's test user.
pub fn home() -> PathBuf {
    return PathBuf::from("/home/tester");
}

/// The state folder of the container's test user.
pub fn state_folder() -> PathBuf {
    return state_directory().expect("the test home names a state folder");
}

/// The built shadow binary copied into the container.
pub fn binary() -> PathBuf {
    return PathBuf::from(
        env::var("PODMAN_SHADOW_BINARY").expect("the shadow binary path is given"),
    );
}

/// Runs one user manager command with the manager flags of this repository.
pub fn systemctl(arguments: &[&str]) -> Output {
    let mut command: Command = Command::new("systemctl");
    command.args(["--user", "--no-ask-password"]);
    command.args(arguments);
    return command
        .stdin(Stdio::null())
        .output()
        .expect("start systemctl");
}

/// Answers whether one unit is active.
pub fn unit_is_active(unit: &str) -> bool {
    return systemctl(&["is-active", "--quiet", unit]).status.success();
}

/// Names the active service units of the automatic cleaning.
pub fn active_services() -> Vec<String> {
    let output: Output = systemctl(&[
        "list-units",
        "--all",
        "--no-pager",
        "--no-legend",
        "--plain",
    ]);
    let text: String = String::from_utf8_lossy(&output.stdout).to_string();
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let Some(unit) = fields.next() else {
            continue;
        };
        if !unit.starts_with("podman-shadow-lean-") || !unit.ends_with(".service") {
            continue;
        }
        let _load: Option<&str> = fields.next();
        if fields.next() == Some("active") {
            names.push(unit.to_string());
        }
    }
    names.sort();
    return names;
}

/// Stops every automatic service unit and waits until none stands active.
pub fn stop_all_services() {
    let _ = systemctl(&["stop", "podman-shadow-lean-*.service"]);
    wait_until("no automatic service unit is active", 10, || {
        return active_services().is_empty();
    });
}

/// What:
/// The most seconds that a scenario waits for one thing.
/// Why:
/// The service looks at its files every ten seconds,
/// and a loaded computer starts a container's programs late.
/// A scenario goes on as soon as the thing is there,
/// so only one that never comes costs all of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MOST_SECONDS = 90;
/// ```
pub const MOST_SECONDS: u64 = 90;

/// Waits until a condition holds or the deadline passes.
pub fn wait_until(
    what: &str,
    seconds: u64,
    mut holds: impl FnMut() -> bool,
) {
    let deadline: Instant = Instant::now() + Duration::from_secs(seconds);
    loop {
        if holds() {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the wait timed out: {what}; active units: {:?}",
            active_services()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Clears one marker file of the fake podman.
pub fn remove_marker(path: &str) {
    let _ = fs::remove_file(path);
}

/// Empties the fake podman call log.
pub fn clear_fake_calls() {
    let _ = fs::write(FAKE_CALLS, "");
}

/// Reads the fake podman call log.
pub fn fake_calls() -> Vec<String> {
    return fs::read_to_string(FAKE_CALLS)
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect();
}

/// Counts the calls of the pass's first question.
pub fn pass_count() -> usize {
    return fake_calls()
        .iter()
        .filter(|line| return line.starts_with("info --format"))
        .count();
}

/// Starts a fresh state folder and a remembered checkout for one scenario.
pub fn fresh_state_with_checkout() -> PathBuf {
    let state: PathBuf = state_folder();
    let _ = fs::remove_dir_all(&state);
    let checkout: PathBuf = home().join("repo");
    fs::create_dir_all(checkout.join(".git")).expect("make the checkout");
    let canonical: PathBuf = checkout.canonicalize().expect("canonical checkout");
    let record: PathBuf = record_file_of(&state, &canonical);
    write_record(&record, &canonical).expect("write the checkout record");
    clear_fake_calls();
    return state;
}

/// Sets the last use to `seconds` ago.
pub fn age_last_use(
    state: &Path,
    seconds: u64,
) {
    touch_last_use(state, SystemTime::now() - Duration::from_secs(seconds)).expect("the last use");
}

/// Writes a clock record whose last pass was `seconds` ago.
pub fn write_old_clock(
    state: &Path,
    seconds: i64,
) {
    let wall: i64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| return i64::try_from(since.as_secs()).expect("seconds"))
        .expect("a wall clock");
    let uptime_text: String = fs::read_to_string("/proc/uptime").expect("the boot clock");
    let uptime_now: i64 = uptime_text
        .split_whitespace()
        .next()
        .expect("a boot second")
        .split('.')
        .next()
        .expect("whole seconds")
        .parse()
        .expect("a number");
    fs::create_dir_all(state).expect("state folder");
    fs::write(
        state.join("clock"),
        format!(
            "podman-lean clock 1\nwall {wall}\nuptime {}\nskew 0\n",
            uptime_now - seconds
        ),
    )
    .expect("write the clock record");
}

/// Reads a process number from one fixture file.
pub fn read_pid(path: &str) -> u32 {
    let text: String = fs::read_to_string(path).expect("the pid file");
    return text.trim().parse().expect("a process number");
}

/// Answers whether a process of this container stands.
pub fn process_exists(pid: u32) -> bool {
    return std::path::Path::new(&format!("/proc/{pid}")).exists();
}
