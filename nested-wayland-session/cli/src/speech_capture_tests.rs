//! Integration tests for the private speech-dispatcher and its recording module.

/// Imports the standard process,
///  path,
///  and time types used by the tests.
use std::{
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
        Stdio,
    },
    time::{
        Duration,
        Instant,
    },
};

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
};

/// Imports the capture entry points and the log readers used to wait for speech state.
use super::{
    SPEECH_DISPATCHER_NAME,
    SPEECH_RECORDING_MODULE_NAME,
    SpeechCapture,
    SpeechLogEvent,
    SpeechOutcome,
    assemble_messages,
    find_speech_dispatcher,
    read_log_events,
};

/// Imports the hidden supervisor program locator for the test seams.
use crate::helper_process_lifetime::supervisor_program;

/// Bounds how long a test waits for a killed process to disappear.
const PROCESS_EXIT_BOUND: Duration = Duration::from_secs(5);

/// How often tests poll for a process or log state.
const PROCESS_POLL_INTERVAL: Duration = Duration::from_millis(10);

/// Bounds how long a test waits for a client process to send speech.
const CLIENT_BOUND: Duration = Duration::from_secs(10);

/// Quiet window used by most read assertions.
const QUIET: Duration = Duration::from_millis(150);

/// Timeout used by most read assertions.
const READ_TIMEOUT: Duration = Duration::from_secs(10);

/// Environment variable that switches the re-executed test into the child session role.
const CHILD_ROLE_VARIABLE: &str = "NWS_SPEECH_CAPTURE_CHILD_ROLE";

/// Environment variable naming the file where the child session role writes its helper pids.
const CHILD_PID_FILE_VARIABLE: &str = "NWS_SPEECH_CAPTURE_CHILD_PID_FILE";

/// Answers whether a process number names a live,
///  non-zombie process.
///
/// What:
///      `fn process_is_alive(pid: u32) -> bool`.
/// Why:
///       A killed child may stay a zombie for a moment;
///  a zombie is already dead and must not count as surviving.
fn process_is_alive(pid: u32) -> bool {
    let path = format!("/proc/{pid}/stat");
    let Ok(content) = std::fs::read_to_string(path) else {
        return false;
    };
    let Some((_name, rest)) = content.rsplit_once(") ") else {
        return false;
    };
    let state = rest.chars().next();
    return !matches!(state, Some('Z') | Some('X'));
}

/// Waits up to `PROCESS_EXIT_BOUND` for every process in `pids` to end and returns survivors.
fn wait_until_gone(pids: &[u32]) -> Vec<u32> {
    let deadline = Instant::now() + PROCESS_EXIT_BOUND;
    loop {
        let survivors: Vec<u32> = pids
            .iter()
            .copied()
            .filter(|pid| return process_is_alive(*pid))
            .collect();
        if survivors.is_empty() || Instant::now() >= deadline {
            return survivors;
        }
        std::thread::sleep(PROCESS_POLL_INTERVAL);
    }
}

/// Sends `SIGKILL` to each live process number in `pids`.
fn kill_pids(pids: &[u32]) {
    for pid in pids {
        if process_is_alive(*pid) {
            // SAFETY: every number here was reported for a helper this test started.
            unsafe {
                libc::kill(*pid as libc::pid_t, libc::SIGKILL);
            }
        }
    }
}

/// Sends `SIGKILL` to one process number this test recorded.
fn kill_pid(pid: u32) {
    // SAFETY: the process number was reported for a helper this test started.
    unsafe {
        libc::kill(pid as libc::pid_t, libc::SIGKILL);
    }
}

/// Runs the real `spd-say` client against `capture` and returns its output.
///
/// What:
///      `fn run_spd_say(capture: &SpeechCapture, arguments: &[&str]) -> Result<()>`.
/// Why:
///       The tests drive the server through a real client without Orca and without sound.
fn run_spd_say(
    capture: &SpeechCapture,
    arguments: &[&str],
) -> Result<()> {
    let output = Command::new("spd-say")
        .args(arguments)
        .env("SPEECHD_ADDRESS", capture.address())
        .output()
        .context("running spd-say")?;
    if !output.status.success() {
        anyhow::bail!(
            "spd-say {arguments:?} failed with {}: stderr={} stdout={}",
            output.status,
            String::from_utf8_lossy(&output.stderr),
            String::from_utf8_lossy(&output.stdout),
        );
    }
    return Ok(());
}

/// Waits until the log shows `sequence` began and has not ended or stopped yet.
fn wait_until_speaking(
    capture: &SpeechCapture,
    sequence: u64,
) -> Result<()> {
    let deadline = Instant::now() + CLIENT_BOUND;
    loop {
        let events = read_log_events(&capture.record_file)?;
        let began = events.iter().any(|event| {
            return matches!(event, SpeechLogEvent::Begin { sequence: seen, .. } if *seen == sequence);
        });
        let finished = events.iter().any(|event| {
            return matches!(
                event,
                SpeechLogEvent::End { sequence: seen, .. }
                    | SpeechLogEvent::Stop { sequence: seen, .. } if *seen == sequence
            );
        });
        if began && !finished {
            return Ok(());
        }
        if Instant::now() >= deadline {
            anyhow::bail!("message {sequence} never became active; log events: {events:?}");
        }
        std::thread::sleep(PROCESS_POLL_INTERVAL);
    }
}

/// The private server uses a socket and configuration under the runtime directory and nothing else.
#[test]
fn the_private_speech_server_uses_a_private_socket_and_configuration() -> Result<()> {
    let capture = SpeechCapture::start()?;
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
    assert!(
        capture.socket_path().exists(),
        "{} is missing",
        capture.socket_path().display()
    );
    assert_eq!(capture.directory().parent(), Some(Path::new(&runtime)));
    assert!(capture.socket_path().starts_with(capture.directory()));
    assert_eq!(
        capture.address(),
        format!("unix_socket:{}", capture.socket_path().display()),
    );
    assert!(
        !capture
            .address()
            .contains("/speech-dispatcher/speechd.sock")
    );
    let config = std::fs::read_to_string(capture.directory().join("config/speechd.conf"))?;
    assert_eq!(config.matches("AddModule").count(), 1, "{config}");
    assert!(config.contains("\"recorder\""), "{config}");
    assert!(!config.contains("Include"), "{config}");
    assert!(!config.contains("/etc/speech-dispatcher"), "{config}");
    assert!(!config.contains("espeak"), "{config}");
    assert!(!config.contains("dummy"), "{config}");
    let helpers = [
        capture.dispatcher_process_id(),
        capture.module_process_id(),
        capture.supervisor_process_id(),
    ];
    assert!(
        helpers.iter().all(|pid| return process_is_alive(*pid)),
        "helpers must be alive after start: {helpers:?}",
    );
    return Ok(());
}

/// A missing speech-dispatcher fails with its name in the message.
#[test]
fn a_missing_speech_dispatcher_helper_is_an_error_that_names_it() -> Result<()> {
    let module = supervisor_program()?;
    let outcome =
        SpeechCapture::start_with_programs(Path::new("/nonexistent/speech-dispatcher"), &module);
    let error = match outcome {
        Ok(_capture) => anyhow::bail!("a missing speech-dispatcher must not start"),
        Err(error) => error,
    };
    let message = format!("{error:#}");
    assert!(message.contains(SPEECH_DISPATCHER_NAME), "{message}");
    return Ok(());
}

/// A speech-dispatcher that exits at startup fails with its name and status.
#[test]
fn an_exiting_speech_dispatcher_helper_is_an_error_that_names_it() -> Result<()> {
    let module = supervisor_program()?;
    let outcome = SpeechCapture::start_with_programs(Path::new("/bin/false"), &module);
    let error = match outcome {
        Ok(_capture) => anyhow::bail!("an exiting speech-dispatcher must not start"),
        Err(error) => error,
    };
    let message = format!("{error:#}");
    assert!(message.contains(SPEECH_DISPATCHER_NAME), "{message}");
    assert!(message.contains("exited"), "{message}");
    return Ok(());
}

/// A missing recording module fails with its role in the message.
#[test]
fn a_missing_recording_module_helper_is_an_error_that_names_it() -> Result<()> {
    let dispatcher = find_speech_dispatcher()?;
    let outcome = SpeechCapture::start_with_programs(
        &dispatcher,
        Path::new("/nonexistent/speech-recording-module"),
    );
    let error = match outcome {
        Ok(_capture) => anyhow::bail!("a missing recording module must not start"),
        Err(error) => error,
    };
    let message = format!("{error:#}");
    assert!(message.contains(SPEECH_RECORDING_MODULE_NAME), "{message}");
    return Ok(());
}

/// A recording module that exits before reporting ready fails startup naming its role.
#[test]
fn an_exiting_recording_module_helper_is_an_error_that_names_it() -> Result<()> {
    let dispatcher = find_speech_dispatcher()?;
    let outcome = SpeechCapture::start_with_programs(&dispatcher, Path::new("/bin/false"));
    let error = match outcome {
        Ok(_capture) => anyhow::bail!("an exiting recording module must not start"),
        Err(error) => error,
    };
    let message = format!("{error:#}");
    assert!(message.contains(SPEECH_RECORDING_MODULE_NAME), "{message}");
    return Ok(());
}

/// A real `spd-say` message is recorded as the spoken words with a natural end.
#[test]
fn a_real_client_speaks_and_the_record_holds_the_spoken_text() -> Result<()> {
    let mut capture = SpeechCapture::start()?;
    run_spd_say(&capture, &["Hello, world! Second sentence?"])?;
    let records = capture.read_since(0, QUIET, READ_TIMEOUT)?;
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].sequence, 1);
    assert_eq!(records[0].text, "Hello, world! Second sentence?");
    assert_eq!(records[0].outcome, SpeechOutcome::Spoken);
    return Ok(());
}

/// Reading after a sequence number returns only newer messages.
#[test]
fn reading_after_a_sequence_returns_only_newer_messages() -> Result<()> {
    let mut capture = SpeechCapture::start()?;
    run_spd_say(&capture, &["First message"])?;
    let first = capture.read_since(0, QUIET, READ_TIMEOUT)?;
    assert_eq!(first.len(), 1, "{first:?}");
    assert_eq!(first[0].sequence, 1);
    assert_eq!(first[0].text, "First message");
    run_spd_say(&capture, &["Second message"])?;
    let second = capture.read_since(1, QUIET, READ_TIMEOUT)?;
    assert_eq!(second.len(), 1, "{second:?}");
    assert_eq!(second[0].sequence, 2);
    assert_eq!(second[0].text, "Second message");
    let empty = capture.read_since(2, QUIET, Duration::from_secs(2))?;
    assert!(empty.is_empty(), "{empty:?}");
    return Ok(());
}

/// A quick second message interrupts the first while its hold is still running.
#[test]
fn a_quick_second_message_marks_the_first_interrupted() -> Result<()> {
    let mut capture = SpeechCapture::start()?;
    let long_first = "A long first announcement that stays active long enough to be replaced";
    run_spd_say(&capture, &[long_first])?;
    wait_until_speaking(&capture, 1)?;
    run_spd_say(&capture, &["Second message"])?;
    let records = capture.read_since(0, Duration::from_millis(200), READ_TIMEOUT)?;
    assert_eq!(records.len(), 2, "{records:?}");
    assert_eq!(records[0].text, long_first);
    assert_eq!(records[0].outcome, SpeechOutcome::Interrupted);
    assert_eq!(records[1].text, "Second message");
    assert_eq!(records[1].outcome, SpeechOutcome::Spoken);
    return Ok(());
}

/// Cancelling the speaking message marks it cancelled when nothing replaces it.
#[test]
fn cancelling_the_speaking_message_marks_it_cancelled() -> Result<()> {
    let mut capture = SpeechCapture::start()?;
    let message = "A long announcement that a cancel stops before its natural end";
    run_spd_say(&capture, &[message])?;
    wait_until_speaking(&capture, 1)?;
    run_spd_say(&capture, &["--cancel"])?;
    let records = capture.read_since(0, Duration::from_millis(200), READ_TIMEOUT)?;
    assert_eq!(records.len(), 1, "{records:?}");
    assert_eq!(records[0].text, message);
    assert_eq!(records[0].outcome, SpeechOutcome::Cancelled);
    return Ok(());
}

/// A quiet read waits the minimum time before it may report no speech.
#[test]
fn a_read_waits_the_minimum_time_before_reporting_quiet() -> Result<()> {
    let mut capture = SpeechCapture::start()?;
    let quiet = Duration::from_millis(250);
    let started = Instant::now();
    let records = capture.read_since(0, quiet, Duration::from_secs(2))?;
    let elapsed = started.elapsed();
    assert!(records.is_empty(), "{records:?}");
    assert!(
        elapsed >= quiet,
        "read returned after {elapsed:?}, less than {quiet:?}"
    );
    return Ok(());
}

/// A read that cannot reach quiet errors at its timeout.
#[test]
fn a_read_times_out_with_an_error_when_quiet_never_arrives() -> Result<()> {
    let mut capture = SpeechCapture::start()?;
    let outcome = capture.read_since(0, Duration::from_secs(2), Duration::from_millis(150));
    let error = match outcome {
        Ok(records) => anyhow::bail!("read should time out, returned {records:?}"),
        Err(error) => error,
    };
    let message = format!("{error:#}");
    assert!(message.contains("timed out"), "{message}");
    return Ok(());
}

/// Killing the dispatcher makes `ensure_running` error with its name.
#[test]
fn an_exited_dispatcher_is_an_error_that_names_it() -> Result<()> {
    let mut capture = SpeechCapture::start()?;
    let pid = capture.dispatcher_process_id();
    kill_pid(pid);
    let deadline = Instant::now() + PROCESS_EXIT_BOUND;
    loop {
        if let Err(error) = capture.ensure_running() {
            let message = format!("{error:#}");
            assert!(message.contains(SPEECH_DISPATCHER_NAME), "{message}");
            return Ok(());
        }
        if Instant::now() >= deadline {
            anyhow::bail!("{SPEECH_DISPATCHER_NAME} did not appear exited within the bound");
        }
        std::thread::sleep(PROCESS_POLL_INTERVAL);
    }
}

/// Killing the recording module makes `ensure_running` error with its role.
#[test]
fn an_exited_recording_module_is_an_error_that_names_it() -> Result<()> {
    let mut capture = SpeechCapture::start()?;
    let pid = capture.module_process_id();
    kill_pid(pid);
    let deadline = Instant::now() + PROCESS_EXIT_BOUND;
    loop {
        if let Err(error) = capture.ensure_running() {
            let message = format!("{error:#}");
            assert!(message.contains(SPEECH_RECORDING_MODULE_NAME), "{message}");
            return Ok(());
        }
        if Instant::now() >= deadline {
            anyhow::bail!("the recording module did not appear exited within the bound");
        }
        std::thread::sleep(PROCESS_POLL_INTERVAL);
    }
}

/// Dropping the capture stops every helper and removes its private directory.
#[test]
fn dropping_the_capture_stops_every_helper() -> Result<()> {
    let capture = SpeechCapture::start()?;
    let directory: PathBuf = capture.directory().to_path_buf();
    let pids = [
        capture.dispatcher_process_id(),
        capture.module_process_id(),
        capture.supervisor_process_id(),
    ];
    assert!(pids.iter().all(|pid| return process_is_alive(*pid)));
    drop(capture);
    let survivors = wait_until_gone(&pids);
    if !survivors.is_empty() {
        kill_pids(&survivors);
    }
    if !survivors.is_empty() {
        anyhow::bail!("speech helpers outlived the capture: {survivors:?}");
    }
    assert!(!directory.exists(), "{} remains", directory.display());
    return Ok(());
}

/// A child session process that must not survive a failed test.
struct KillOnDrop(Child);

/// Kills and reaps the child when the test ends before doing so itself.
impl Drop for KillOnDrop {
    /// Stops a still-running child so no helper outlives the test.
    fn drop(&mut self) {
        if let Ok(Some(_status)) = self.0.try_wait() {
            return;
        }
        if let Err(error) = self.0.kill() {
            tracing::warn!(%error, "failed to kill the speech helper child test process");
        }
        if let Err(error) = self.0.wait() {
            tracing::warn!(%error, "failed to reap the speech helper child test process");
        }
    }
}

/// Writes this child session's speech helper pids and directory to the requested file,
/// then waits to be killed.
fn run_helper_child() -> Result<()> {
    let file = std::env::var_os(CHILD_PID_FILE_VARIABLE)
        .context("the speech helper child role needs a process-number file")?;
    let capture = SpeechCapture::start()?;
    let mut text = String::new();
    for pid in [
        capture.dispatcher_process_id(),
        capture.module_process_id(),
        capture.supervisor_process_id(),
    ] {
        text.push_str(&format!("pid {pid}\n"));
    }
    text.push_str(&format!("dir {}\n", capture.directory().display()));
    std::fs::write(&file, text)?;
    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}

/// Killing the session process with `SIGKILL` leaves no dispatcher,
///  module,
///  or supervisor behind.
#[test]
fn helpers_do_not_outlive_the_session_process_when_it_is_killed() -> Result<()> {
    if std::env::var_os(CHILD_ROLE_VARIABLE).is_some() {
        return run_helper_child();
    }
    let scratch = crate::test_scratch::scratch_root()
        .join(format!("speech-capture-helper-kill-{}", std::process::id()));
    if let Err(error) = std::fs::remove_dir_all(&scratch)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return Err(error).context("clearing the speech helper child scratch directory");
    }
    std::fs::create_dir_all(&scratch)?;
    let pid_file = scratch.join("processes.txt");
    let (_crate_name, module) = module_path!()
        .split_once("::")
        .context("a module path below the crate name")?;
    let test_name =
        format!("{module}::helpers_do_not_outlive_the_session_process_when_it_is_killed");
    let executable = std::env::current_exe().context("locating this test binary")?;
    let child = Command::new(executable)
        .arg("--exact")
        .arg(&test_name)
        .arg("--nocapture")
        .env(CHILD_ROLE_VARIABLE, "1")
        .env(CHILD_PID_FILE_VARIABLE, &pid_file)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("starting the child session test process")?;
    let mut guard = KillOnDrop(child);
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut contents = String::new();
    while Instant::now() < deadline {
        if let Ok(text) = std::fs::read_to_string(&pid_file)
            && !text.trim().is_empty()
        {
            contents = text;
            break;
        }
        if let Ok(Some(status)) = guard.0.try_wait() {
            anyhow::bail!(
                "the child session process exited before reporting its helpers: {status}"
            );
        }
        std::thread::sleep(PROCESS_POLL_INTERVAL);
    }
    if contents.is_empty() {
        anyhow::bail!("the child session process reported no helpers in time");
    }
    let mut pids: Vec<u32> = Vec::new();
    let mut directories: Vec<PathBuf> = Vec::new();
    for line in contents.lines() {
        if let Some(pid) = line.strip_prefix("pid ") {
            pids.push(pid.parse::<u32>()?);
        } else if let Some(directory) = line.strip_prefix("dir ") {
            directories.push(PathBuf::from(directory));
        }
    }
    assert_eq!(
        pids.len(),
        3,
        "expected the dispatcher, the module, and its supervisor: {contents}"
    );
    assert!(
        pids.iter().all(|pid| return process_is_alive(*pid)),
        "every helper must be alive before the session is killed: {contents}"
    );
    guard
        .0
        .kill()
        .context("killing the child session process")?;
    guard
        .0
        .wait()
        .context("reaping the killed child session process")?;
    let survivors = wait_until_gone(&pids);
    if !survivors.is_empty() {
        kill_pids(&survivors);
    }
    for directory in &directories {
        if let Err(error) = std::fs::remove_dir_all(directory)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            return Err(error).context(format!("removing {}", directory.display()));
        }
    }
    if let Err(error) = std::fs::remove_dir_all(&scratch) {
        tracing::warn!(%error, "failed to remove the speech helper child scratch directory");
    }
    if !survivors.is_empty() {
        anyhow::bail!("speech helpers outlived the killed session process: {survivors:?}");
    }
    return Ok(());
}

/// Assembling messages refuses an end line with no matching begin.
#[test]
fn an_end_without_a_begin_is_an_error() {
    let events = [SpeechLogEvent::End {
        sequence: 9,
        at_ms: 1,
    }];
    let error = assemble_messages(&events).expect_err("orphan end must fail");
    assert!(format!("{error:#}").contains("unknown sequence 9"));
}
