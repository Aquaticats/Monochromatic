//! End-to-end test of `--screen-reader orca` with a real Orca and a GTK 4 dialog.
//!
//! The session is started headless with the GTK 4 dialog fixture as its hosted client.
//! The test waits for the dialog's accessibility tree and reads Orca's speech over the control socket,
//! asserts the title and focused button were spoken and that the dialog has a focused widget,
//!  then checks that Orca's debug log is kept and that a `SIGKILL` of the session leaves no
//!  helper or Orca process behind.

use monochromatic_empty_home as _;

/// Shares the evidence builder every failed speech wait uses.
#[path = "real_orca_session/what_a_failed_session_leaves.rs"]
mod what_a_failed_session_leaves;

/// Imports the shared evidence builder for a failed session.
use what_a_failed_session_leaves::speech_failure_evidence;

/// Imports the parent table used to walk one process's descendant tree.
use std::collections::HashMap;

/// Imports the socket I/O types used to speak to the control socket.
use std::{
    io::{
        BufRead,
        BufReader,
        Write,
    },
    os::unix::net::UnixStream,
};

/// Imports process spawning and guards for the hosted session.
use std::process::{
    Child,
    Command,
    Stdio,
};

/// Imports path and directory types for fixtures and runtime entries.
use std::{
    fs::File,
    path::{
        Path,
        PathBuf,
    },
};

/// Imports the instant and duration types for bounded waits.
use std::time::{
    Duration,
    Instant,
};

/// Imports error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// The test scratch directory in the build output directory.
fn test_directory() -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("nws-orca-real-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("make the test directory");
    return directory;
}

/// The short per-user runtime directory where the sockets fit.
fn runtime_directory() -> PathBuf {
    return PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set"));
}

/// Reads the process name and state of one `/proc/<pid>/stat` entry.
fn proc_stat_name_and_state(pid: &str) -> Option<(String, char)> {
    let content = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let open = content.find('(')?;
    let close = content.rfind(')')?;
    let name = content.get(open + 1..close)?.to_owned();
    let state = content.get(close + 1..)?.trim_start().chars().next()?;
    return Some((name, state));
}

/// Lists live non-zombie Orca processes among the descendants of one session.
fn session_orca_pids(session_pid: u32) -> Vec<u32> {
    let mut pids: Vec<u32> = Vec::new();
    for pid in all_descendants(session_pid) {
        if let Some((name, state)) = proc_stat_name_and_state(&pid.to_string())
            && name == "orca"
            && !matches!(state, 'Z' | 'X')
        {
            pids.push(pid);
        }
    }
    return pids;
}

/// Lists the direct child processes of `parent` from `/proc`.
fn child_pids_of(parent: u32) -> Vec<u32> {
    let mut children: Vec<u32> = Vec::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return children;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name
            .chars()
            .all(|character| return character.is_ascii_digit())
        {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(entry.path().join("stat")) else {
            continue;
        };
        let Some((_comm_and_before, rest)) = content.rsplit_once(") ") else {
            continue;
        };
        let ppid = rest
            .split_whitespace()
            .nth(1)
            .and_then(|value| return value.parse::<u32>().ok());
        if ppid == Some(parent)
            && let Ok(pid) = name.parse::<u32>()
        {
            children.push(pid);
        }
    }
    return children;
}

/// Sends one request line to the control socket and returns its reply line.
fn control(
    socket: &Path,
    line: &str,
) -> Result<String> {
    let mut stream = UnixStream::connect(socket)
        .with_context(|| return format!("connecting to control socket {}", socket.display()))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(60)))
        .context("setting the control read timeout")?;
    stream
        .write_all(line.as_bytes())
        .context("writing the control request")?;
    stream
        .write_all(b"\n")
        .context("writing the request newline")?;
    let mut reader = BufReader::new(stream);
    let mut reply = String::new();
    reader
        .read_line(&mut reply)
        .context("reading the control reply")?;
    return Ok(reply.trim_end().to_string());
}

/// Waits until the control socket answers `ping` with `ok`.
fn wait_for_ping(
    socket: &Path,
    session: &mut ChildGuard,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if let Ok(reply) = control(socket, "ping")
            && reply == "ok"
        {
            return Ok(());
        }
        if let Some(status) = session
            .child
            .try_wait()
            .context("checking the session process")?
        {
            bail!(
                "the session exited before answering ping: {status}; session log: {}",
                session.log_path.display(),
            );
        }
        if Instant::now() >= deadline {
            bail!(
                "the session did not answer ping within 60 s; session log: {}",
                session.log_path.display(),
            );
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Removes runtime directory entries whose name contains one session's process number.
fn remove_runtime_entries_for_process(
    runtime: &Path,
    process: u32,
) {
    let marker = format!("-{process}-");
    let Ok(entries) = std::fs::read_dir(runtime) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_ours = name.starts_with("monochromatic-nested-wayland-session")
            || name.starts_with("nws-orca");
        if is_ours && name.contains(&marker) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Finds runtime entries whose names start with `prefix`.
fn runtime_entries_with_prefix(
    runtime: &Path,
    prefix: &str,
) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let Ok(entries) = std::fs::read_dir(runtime) else {
        return found;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(prefix) {
            found.push(entry.path());
        }
    }
    return found;
}

/// Answers whether `/proc` names a live non-zombie process.
fn process_is_alive(pid: u32) -> bool {
    let Some((_name, state)) = proc_stat_name_and_state(&pid.to_string()) else {
        return false;
    };
    return !matches!(state, 'Z' | 'X');
}

/// Lists every descendant process number of `root` from `/proc`.
fn all_descendants(root: u32) -> Vec<u32> {
    let mut parents: HashMap<u32, u32> = HashMap::new();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name
            .chars()
            .all(|character| return character.is_ascii_digit())
        {
            continue;
        }
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        let Ok(content) = std::fs::read_to_string(entry.path().join("stat")) else {
            continue;
        };
        let Some((_comm_and_before, rest)) = content.rsplit_once(") ") else {
            continue;
        };
        let ppid = rest
            .split_whitespace()
            .nth(1)
            .and_then(|value| return value.parse::<u32>().ok());
        if let Some(parent) = ppid {
            parents.insert(pid, parent);
        }
    }
    let mut descendants: Vec<u32> = Vec::new();
    let mut frontier: Vec<u32> = vec![root];
    while let Some(current) = frontier.pop() {
        for (pid, parent) in &parents {
            if *parent == current && *pid != root {
                descendants.push(*pid);
                frontier.push(*pid);
            }
        }
    }
    return descendants;
}

/// Answers whether one process's name is `sleep`,
/// the hosted client in the kill test.
fn is_sleep_process(pid: u32) -> bool {
    return matches!(proc_stat_name_and_state(&pid.to_string()), Some((name, _)) if name == "sleep");
}

/// A child session process killed and reaped when the test ends or panics.
struct ChildGuard {
    /// The running session process.
    child: Child,
    /// The file holding the session's stderr for failure messages.
    log_path: PathBuf,
}

/// Evidence that explains what one session saw when a speech wait fails.
impl ChildGuard {
    /// Builds the session,
    /// Orca,
    /// listener,
    /// and process evidence for this child session.
    fn failure_evidence(&self) -> String {
        // The shared builder reads the log and Orca files while the session still runs.
        let runtime: PathBuf = runtime_directory();
        return speech_failure_evidence(
            self.log_path.as_path(),
            runtime.as_path(),
            self.child.id(),
        );
    }
}

/// Stops a session that is still running when the test ends.
impl Drop for ChildGuard {
    /// Kills and reaps the child.
    fn drop(&mut self) {
        if let Ok(Some(_status)) = self.child.try_wait() {
            return;
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Starts a headless screen reader session and returns its control socket and child guard.
fn start_session(
    name: &str,
    with_screen_reader: bool,
    client_arguments: &[&str],
) -> Result<(PathBuf, ChildGuard)> {
    let runtime = runtime_directory();
    let directory = test_directory();
    let socket = runtime.join(format!("nws-orca-test-{}-{name}.sock", std::process::id()));
    let _ = std::fs::remove_file(&socket);
    let log_path = directory.join(format!("{name}-session.log"));
    let log_file = File::create(&log_path).context("creating the session log")?;
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
    command.args(["--headless", "--gpu", "software"]);
    if with_screen_reader {
        command.args(["--screen-reader", "orca"]);
    }
    command
        .arg("--socket")
        .arg(&socket)
        .arg("--")
        .args(client_arguments)
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env_remove("WAYLAND_SOCKET")
        .env_remove("XAUTHORITY")
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .env_remove("DBUS_STARTER_ADDRESS")
        .env_remove("DBUS_STARTER_BUS_TYPE")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log_file));
    let child = command
        .spawn()
        .context("starting the screen reader session")?;
    return Ok((
        socket,
        ChildGuard {
            child,
            log_path,
        },
    ));
}

/// Extracts the `states` token of one `a11y` record.
fn states_of_record(record: &str) -> &str {
    for token in record.split_whitespace() {
        if let Some(states) = token.strip_prefix("states=") {
            return states;
        }
    }
    return "";
}

/// Waits for the dialog's accessibility tree and returns its `a11y` records.
fn wait_for_dialog_tree(socket: &Path) -> Result<Vec<String>> {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let reply = control(socket, "a11y")?;
        if let Some(rest) = reply.strip_prefix("ok ")
            && let Some((_count, records)) = rest.split_once(' ')
        {
            let list: Vec<String> = records.split("; ").map(str::to_owned).collect();
            let dialog = list.iter().any(|record| {
                return (record.contains("role=frame") || record.contains("role=dialog"))
                    && record.contains("name=Question%20dialogue");
            });
            let focused_button = list.iter().any(|record| {
                return record.contains("role=push%20button")
                    && record.contains("name=Yes")
                    && states_of_record(record).contains("focused");
            });
            if dialog && focused_button {
                return Ok(list);
            }
        }
        if Instant::now() >= deadline {
            bail!("the GTK 4 dialog tree with a focused Yes button did not appear: {reply}");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Waits for a button with `name` to have the focused state in the dialog's tree.
fn wait_for_focused_button(
    socket: &Path,
    button_name: &str,
) -> Result<Vec<String>> {
    let deadline = Instant::now() + Duration::from_secs(30);
    let encoded_name = button_name.replace(' ', "%20");
    let wanted = format!("name={encoded_name}");
    loop {
        let reply = control(socket, "a11y")?;
        if let Some(rest) = reply.strip_prefix("ok ")
            && let Some((_count, records)) = rest.split_once(' ')
        {
            let list: Vec<String> = records.split("; ").map(str::to_owned).collect();
            let focused = list.iter().any(|record| {
                return record.contains("role=push%20button")
                    && record.contains(&wanted)
                    && states_of_record(record).contains("focused");
            });
            if focused {
                return Ok(list);
            }
        }
        if Instant::now() >= deadline {
            bail!("button {button_name} did not gain focus; last answer: {reply}");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Reads recorded speech after `since` until `predicate` sees the expected texts or the deadline passes.
fn read_speech_until(
    socket: &Path,
    session: &ChildGuard,
    initial_since: u64,
    predicate: impl Fn(&str) -> bool,
) -> Result<(u64, String)> {
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut since: u64 = initial_since;
    let mut transcript: String = String::new();
    loop {
        let request = format!("speech --since {since} --quiet-ms 300 --timeout-ms 4000");
        let reply = control(socket, &request)?;
        if reply == "ok 0" {
            // No utterance arrived after the last sequence number yet.
        } else if let Some(rest) = reply.strip_prefix("ok ")
            && let Some((_count, records)) = rest.split_once(' ')
        {
            for record in records.split("; ") {
                let mut fields = record.split_whitespace();
                let sequence = fields
                    .next()
                    .and_then(|field| return field.strip_prefix("sequence="))
                    .and_then(|value| return value.parse::<u64>().ok());
                if let Some(value) = sequence {
                    since = since.max(value);
                }
                if let Some(text) = record.find("text=") {
                    transcript.push_str(&record[text + 5..]);
                    transcript.push('\n');
                }
            }
            if predicate(&transcript) {
                return Ok((since, transcript));
            }
        } else if !reply.starts_with("err speech read after sequence")
            && !reply.starts_with("err no application registered")
            && !reply.starts_with("err Orca screen reader is not ready yet")
        {
            bail!(
                "unexpected speech answer: {reply};{}",
                session.failure_evidence()
            );
        }
        if Instant::now() >= deadline {
            bail!(
                "expected speech did not arrive; transcript: {transcript}; last answer: {reply};{}",
                session.failure_evidence()
            );
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Waits up to `bound` for `condition` and reports whether it became true.
fn wait_until(
    bound: Duration,
    condition: impl Fn() -> bool,
) -> bool {
    let deadline = Instant::now() + bound;
    loop {
        if condition() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// A real Orca speaks a GTK 4 dialog's title and focused button,
///  its debug log is kept,
///  and no helper outlives the session,
///  even when the session is killed with `SIGKILL`.
#[test]
fn a_real_orca_speaks_a_gtk4_dialog_and_no_helper_outlives_the_session() -> Result<()> {
    let runtime = runtime_directory();
    let _ = std::fs::remove_dir_all(test_directory());
    // What: the fixture path inside the package tree; `PathBuf` keeps the path owned
    //           across spawning the session.
    // Why: GTK emits a startup-focused button's event before the dialog activation event,
    //           so the fixture focuses Yes only after the window is active.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = join(import.meta.dirname, 'fixtures/gtk4_question_dialog.py');
    // ```
    let fixture =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gtk4_question_dialog.py");
    // What: `to_string_lossy().into_owned()` yields an owned command-line argument from the path.
    // Why: `start_session` borrows string slices for the child's argument list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixtureText = fixture.toString();
    // ```
    let fixture_text = fixture.to_string_lossy().into_owned();
    let (socket, mut session) = start_session("dialog", true, &["python3", fixture_text.as_str()])?;
    wait_for_ping(&socket, &mut session)?;
    // Read speech before polling `a11y`: an early accessibility read of a toolkit still
    // mapping its first window can hold the compositor thread to the read budget while the
    // toolkit waits for Wayland events, which stalls Orca's event handling too.
    let (mut speech_cursor, transcript) = read_speech_until(&socket, &session, 0, |text| {
        return text.contains("Question%20dialogue") && text.contains("Yes%20button");
    })?;
    let tree = wait_for_dialog_tree(&socket)?;
    let focused = tree
        .iter()
        .find(|record| {
            return record.contains("name=Yes") && states_of_record(record).contains("focused");
        })
        .expect("a focused widget in the dialog tree");
    assert!(
        focused.contains("role=push%20button"),
        "the focused dialog widget is not the Yes button: {focused}"
    );
    assert!(
        transcript.contains("Question%20dialogue"),
        "the dialog title was not spoken: {transcript}"
    );
    assert!(
        transcript.contains("Yes%20button"),
        "the focused button was not spoken: {transcript}"
    );
    // Pressing Insert+v runs Orca's own toggle_verbosity shortcut through the keyboard monitor.
    assert_eq!(control(&socket, "key insert+v")?, "ok");
    let (shortcut_cursor, shortcut_transcript) =
        read_speech_until(&socket, &session, speech_cursor, |text| {
            return text.contains("Verbosity%20level%3A%20brief");
        })?;
    speech_cursor = shortcut_cursor;
    assert!(
        shortcut_transcript.contains("Verbosity%20level%3A%20brief"),
        "the pressed Orca shortcut did not speak the verbosity change: {shortcut_transcript}"
    );
    // Calling the same Orca command over its D-Bus interface toggles it back and speaks.
    assert_eq!(
        control(&socket, "orca command SpeechPresenter ToggleVerbosity")?,
        "ok"
    );
    let (command_cursor, command_transcript) =
        read_speech_until(&socket, &session, speech_cursor, |text| {
            return text.contains("Verbosity%20level%3A%20verbose");
        })?;
    speech_cursor = command_cursor;
    assert!(
        command_transcript.contains("Verbosity%20level%3A%20verbose"),
        "the Orca D-Bus command did not speak the verbosity change: {command_transcript}"
    );
    let _ = speech_cursor;
    let command_error_reply = control(&socket, "orca command NoSuchModule NoSuchCommand")?;
    assert!(
        command_error_reply.starts_with("err ") && command_error_reply.contains("NoSuchModule"),
        "a command that cannot reach the Orca interface must be an error naming it: {command_error_reply}"
    );
    // An ordinary key is not grabbed and still reaches the hosted dialog.
    assert_eq!(control(&socket, "key Tab")?, "ok");
    let _ = wait_for_focused_button(&socket, "No")?;
    // A second screen reader session runs beside the first:
    // each Orca sees only its own sandbox, so neither one-instance check refuses the other.
    let (second_socket, mut second_session) = start_session("second", true, &["sleep", "30"])?;
    wait_for_ping(&second_socket, &mut second_session)?;
    assert_eq!(
        wait_for_unregistered_status(&second_socket)?,
        "ok status=unregistered"
    );
    let second_pid = second_session.child.id();
    let second_orca_pids = session_orca_pids(second_pid);
    assert!(
        !second_orca_pids.is_empty(),
        "the second session must have a running Orca before it stops"
    );
    assert_eq!(control(&second_socket, "quit")?, "ok");
    let _second_status = wait_for_exit(&mut second_session.child, Duration::from_secs(15))?;
    assert!(
        wait_until(Duration::from_secs(10), || {
            return second_orca_pids
                .iter()
                .all(|pid| return !process_is_alive(*pid));
        }),
        "an Orca process of the second session outlived it: {:?}",
        second_orca_pids
    );
    remove_runtime_entries_for_process(&runtime, second_pid);

    let session_pid = session.child.id();
    let log_directories =
        runtime_entries_with_prefix(&runtime, &format!("nws-orca-log-{session_pid}-"));
    assert_eq!(
        log_directories.len(),
        1,
        "expected one Orca log directory for session {session_pid}: {log_directories:?}"
    );
    let debug_log = log_directories[0].join("orca-debug.log");
    assert!(debug_log.is_file(), "{} is missing", debug_log.display());
    let first_orca_pids = session_orca_pids(session_pid);
    assert!(
        !first_orca_pids.is_empty(),
        "the session must have a running Orca before it stops"
    );
    let reply = control(&socket, "quit")?;
    assert_eq!(reply, "ok");
    let _exit_status = wait_for_exit(&mut session.child, Duration::from_secs(15))?;
    let log_text = std::fs::read_to_string(&debug_log).expect("read kept Orca debug log");
    assert!(
        log_text.contains("SPEECH OUTPUT"),
        "the kept Orca debug log has no speech output: {debug_log:?}"
    );
    assert!(
        log_text.contains("Question dialogue") && log_text.contains("Yes button"),
        "the kept Orca debug log lacks the dialog speech: {debug_log:?}"
    );
    assert!(
        log_text.contains("sound/enabled = False"),
        "the session keyfile must disable Orca sounds: {debug_log:?}"
    );
    assert!(
        log_text.contains("braille/enabled = False"),
        "the session keyfile must disable braille: {debug_log:?}"
    );
    assert!(
        wait_until(Duration::from_secs(10), || {
            return first_orca_pids
                .iter()
                .all(|pid| return !process_is_alive(*pid));
        }),
        "an Orca process outlived the stopped session: {:?}",
        first_orca_pids
    );
    remove_runtime_entries_for_process(&runtime, session_pid);

    // Second session: SIGKILL the session process and prove the sandboxed Orca dies with it.
    let (kill_socket, mut killed_session) = start_session("killed", true, &["sleep", "30"])?;
    wait_for_ping(&kill_socket, &mut killed_session)?;
    let status_reply = wait_for_unregistered_status(&kill_socket)?;
    assert_eq!(status_reply, "ok status=unregistered");
    let error_reply = control(
        &kill_socket,
        "speech --since 999999 --quiet-ms 50 --timeout-ms 1000",
    )?;
    assert!(
        error_reply.starts_with("err no application registered on the accessibility bus"),
        "an unregistered app must make silence an error: {error_reply}"
    );
    let killed_pid = killed_session.child.id();
    let killed_orca_pids = session_orca_pids(killed_pid);
    assert!(
        !killed_orca_pids.is_empty(),
        "the Orca process must be running before the session is killed"
    );
    let descendants = all_descendants(killed_pid);
    let hosted_children: Vec<u32> = descendants
        .iter()
        .copied()
        .filter(|pid| return is_sleep_process(*pid))
        .collect();
    let helpers: Vec<u32> = descendants
        .into_iter()
        .filter(|pid| return !hosted_children.contains(pid))
        .collect();
    assert!(
        !helpers.is_empty(),
        "the session must have running helpers before it is killed"
    );
    // SAFETY: the process number is the test's own spawned session child.
    unsafe {
        libc::kill(killed_pid as libc::pid_t, libc::SIGKILL);
    }
    let _ = killed_session.child.wait();
    assert!(
        wait_until(Duration::from_secs(10), || {
            return killed_orca_pids
                .iter()
                .all(|pid| return !process_is_alive(*pid));
        }),
        "an Orca process outlived a session killed with SIGKILL: {:?}",
        killed_orca_pids
    );
    assert!(
        wait_until(Duration::from_secs(10), || {
            return helpers.iter().all(|pid| return !process_is_alive(*pid));
        }),
        "helpers still run after the session was killed with SIGKILL: {:?}",
        helpers
            .iter()
            .copied()
            .filter(|pid| return process_is_alive(*pid))
            .collect::<Vec<u32>>()
    );
    for child_pid in hosted_children {
        // SAFETY: the process number was read as a child of the killed test session.
        unsafe {
            libc::kill(child_pid as libc::pid_t, libc::SIGKILL);
        }
    }
    remove_runtime_entries_for_process(&runtime, killed_pid);
    let _ = std::fs::remove_dir_all(test_directory());
    return Ok(());
}

/// Waits until the speech status flag reports that no hosted application registered.
fn wait_for_unregistered_status(socket: &Path) -> Result<String> {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let reply = control(
            socket,
            "speech --since 999999 --quiet-ms 50 --timeout-ms 1000 --unregistered-app=status",
        )?;
        if reply == "ok status=unregistered" {
            return Ok(reply);
        }
        if Instant::now() >= deadline {
            bail!("the unregistered-app status did not arrive: {reply}");
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// A session without `--screen-reader` refuses speech and names the option.
#[test]
fn speech_without_screen_reader_names_the_option() -> Result<()> {
    let runtime = runtime_directory();
    let _ = std::fs::remove_dir_all(test_directory());
    let (socket, mut session) = start_session("plain", false, &["sleep", "30"])?;
    wait_for_ping(&socket, &mut session)?;
    let reply = control(&socket, "speech --since 0 --quiet-ms 10")?;
    assert_eq!(
        reply,
        "err no screen reader (start with --screen-reader orca)"
    );
    let orca_reply = control(&socket, "orca speak hello")?;
    assert_eq!(
        orca_reply,
        "err no screen reader (start with --screen-reader orca)"
    );
    let session_pid = session.child.id();
    let hosted_children = child_pids_of(session_pid);
    for child_pid in hosted_children {
        // SAFETY: the process number was read as a child of the test's own session.
        unsafe {
            libc::kill(child_pid as libc::pid_t, libc::SIGKILL);
        }
    }
    let _exit_status = wait_for_exit(&mut session.child, Duration::from_secs(10))?;
    remove_runtime_entries_for_process(&runtime, session_pid);
    let _ = std::fs::remove_dir_all(test_directory());
    return Ok(());
}

/// Waits for a child process to exit within `bound`.
fn wait_for_exit(
    child: &mut Child,
    bound: Duration,
) -> Result<std::process::ExitStatus> {
    let deadline = Instant::now() + bound;
    loop {
        if let Some(status) = child.try_wait().context("checking the session process")? {
            return Ok(status);
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            bail!("the session did not exit within {bound:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
