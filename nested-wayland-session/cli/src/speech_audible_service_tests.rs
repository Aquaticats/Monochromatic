//! Tests for the SSIP client and audible forwarding through the recording module.

/// Imports the client under test.
use super::AudibleSpeechService;

/// Imports the private capture seam that runs the real recording module.
use crate::speech_capture::SpeechCapture;

use crate::helper_process_lifetime::supervisor_program;
/// Imports the host program locators used by the private server seam.
use crate::speech_capture::find_speech_dispatcher;

/// Imports reading and writing traits for the fake SSIP server.
use std::io::{
    self,
    BufRead,
    BufReader,
    Write,
};

/// Imports the Unix listener and stream used by the fake SSIP server.
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};

/// Imports the owned path type for the fake socket.
use std::path::PathBuf;

/// Imports process spawning for the real `spd-say` client.
use std::process::Command;

/// Imports synchronization types shared between the fake server thread and its test.
use std::sync::{
    Arc,
    Mutex,
    MutexGuard,
};

/// Imports the thread join handle and thread spawner.
use std::thread::{
    self,
    JoinHandle,
};

/// Imports durations and instants for bounded fake-server waits.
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

/// Quiet window used by the private capture assertions.
const QUIET: Duration = Duration::from_millis(150);

/// Timeout used by the private capture assertions.
const READ_TIMEOUT: Duration = Duration::from_secs(10);

/// How the fake SSIP server answers the client-name handshake.
#[derive(Clone, Copy)]
enum FakeReplyMode {
    /// Accept commands and reply with success.
    Accept,
    /// Refuse the client-name handshake with a 3xx code.
    RefuseClientName,
}

/// Locks the fake server's request list.
fn lock_requests(requests: &Mutex<Vec<String>>) -> MutexGuard<'_, Vec<String>> {
    return requests
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

/// Writes one fake server reply and flushes it.
fn write_reply(
    stream: &mut UnixStream,
    text: &str,
) -> Result<()> {
    stream
        .write_all(text.as_bytes())
        .context("writing a fake speech service reply")?;
    return stream
        .flush()
        .context("flushing a fake speech service reply");
}

/// Reads one line from the fake server's client and records it.
fn read_recorded_line(
    reader: &mut BufReader<UnixStream>,
    requests: &Mutex<Vec<String>>,
) -> Result<Option<String>> {
    let mut line = String::new();
    let bytes = reader
        .read_line(&mut line)
        .context("reading a fake speech service request")?;
    if bytes == 0 {
        return Ok(None);
    }
    let trimmed = line.trim_end_matches(['\r', '\n']).to_owned();
    lock_requests(requests).push(trimmed.clone());
    // What: `Some(trimmed)` marks that a line arrived.
    // Why:  `None` is reserved for the client closing the connection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return trimmed;
    // ```
    return Ok(Some(trimmed));
}

/// Runs the fake SSIP server until its client closes the connection.
fn serve_fake_speech_service(
    listener: UnixListener,
    requests: Arc<Mutex<Vec<String>>>,
    mode: FakeReplyMode,
) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut stream = loop {
        match listener.accept() {
            Ok((stream, _address)) => break stream,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    bail!("the fake speech service received no connection within 5 s");
                }
                thread::sleep(Duration::from_millis(5));
            }
            Err(error) => return Err(error).context("accepting a fake speech service client"),
        }
    };
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .context("setting the fake speech service read timeout")?;
    let mut reader = BufReader::new(
        stream
            .try_clone()
            .context("cloning the fake speech service stream")?,
    );
    loop {
        let Some(line) = read_recorded_line(&mut reader, requests.as_ref())? else {
            return Ok(());
        };
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("SET SELF CLIENT_NAME") {
            if matches!(mode, FakeReplyMode::RefuseClientName) {
                write_reply(&mut stream, "303 ERR CLIENT NAME REFUSED\r\n")?;
            } else {
                write_reply(&mut stream, "208 OK CLIENT NAME SET\r\n")?;
            }
        } else if upper == "SPEAK" {
            write_reply(&mut stream, "230 OK RECEIVING DATA\r\n")?;
            loop {
                let Some(body_line) = read_recorded_line(&mut reader, requests.as_ref())? else {
                    bail!("the client closed during the fake speech body");
                };
                if body_line == "." {
                    break;
                }
            }
            write_reply(&mut stream, "225-1\r\n225 OK MESSAGE QUEUED\r\n")?;
        } else if upper.starts_with("STOP") {
            write_reply(&mut stream, "204 OK STOPPED\r\n")?;
        } else if upper == "QUIT" {
            write_reply(&mut stream, "231 HAPPY HACKING\r\n")?;
            return Ok(());
        } else {
            write_reply(&mut stream, "500 ERR UNKNOWN COMMAND\r\n")?;
        }
    }
}

/// A fake SSIP server listening on a private Unix socket for one test.
struct FakeSpeechService {
    /// Socket path the fake server listens on.
    socket: PathBuf,
    /// Request lines the server recorded,
    /// including body lines and `.`.
    requests: Arc<Mutex<Vec<String>>>,
    /// Server thread joined by `finish` or `drop`.
    thread: Option<JoinHandle<Result<()>>>,
}

/// Starting,
/// inspecting,
/// and stopping the fake server.
impl FakeSpeechService {
    /// Starts a fake server on a unique socket under the test runtime directory.
    fn start(
        name: &str,
        mode: FakeReplyMode,
    ) -> Result<Self> {
        let runtime_directory = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .context("XDG_RUNTIME_DIR is not set")?;
        let socket = runtime_directory.join(format!(
            "nws-audible-fake-{}-{name}.sock",
            std::process::id(),
        ));
        if let Err(error) = std::fs::remove_file(&socket)
            && error.kind() != io::ErrorKind::NotFound
        {
            return Err(error).context("removing a stale fake speech service socket");
        }
        let listener =
            UnixListener::bind(&socket).context("binding a fake speech service socket")?;
        listener
            .set_nonblocking(true)
            .context("making the fake speech service listener nonblocking")?;
        let requests = Arc::new(Mutex::new(Vec::new()));
        let thread_requests = Arc::clone(&requests);
        let thread = thread::spawn(move || {
            return serve_fake_speech_service(listener, thread_requests, mode);
        });
        return Ok(Self {
            socket,
            requests,
            thread: Some(thread),
        });
    }

    /// Canonical `unix_socket:PATH` address of this fake server.
    fn address(&self) -> String {
        return format!("unix_socket:{}", self.socket.display());
    }

    /// Joins the server thread and returns the recorded request lines.
    fn finish(mut self) -> Result<Vec<String>> {
        let handle = self
            .thread
            .take()
            .context("the fake speech service thread is missing")?;
        handle
            .join()
            .map_err(|_panic| anyhow::anyhow!("the fake speech service thread panicked"))??;
        let recorded = lock_requests(self.requests.as_ref()).clone();
        // What: `remove_file` deletes the fake socket this test created.
        // Why:  Tests leave no socket entry behind in the runtime directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // unlinkSync(socket);
        // ```
        let _ = std::fs::remove_file(&self.socket);
        return Ok(recorded);
    }
}

/// Removing the fake socket and joining the server if a test ended early.
impl Drop for FakeSpeechService {
    /// Cleans up the server thread and socket.
    fn drop(&mut self) {
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
        let _ = std::fs::remove_file(&self.socket);
    }
}

/// One forwarded utterance sends the handshake,
///  escaped body,
///  and stop command to the fake service.
#[test]
fn an_utterance_is_forwarded_with_escaped_body_and_stop() -> Result<()> {
    let fake = FakeSpeechService::start("forward", FakeReplyMode::Accept)?;
    let mut service = AudibleSpeechService::connect(fake.address().as_str())?;
    service.speak("Hello\n.second line")?;
    service.stop()?;
    drop(service);
    let requests = fake.finish()?;
    assert_eq!(
        requests,
        vec![
            "SET SELF CLIENT_NAME \"orca:recorder:audible\"".to_owned(),
            "SPEAK".to_owned(),
            "Hello".to_owned(),
            "..second line".to_owned(),
            ".".to_owned(),
            "STOP self".to_owned(),
        ],
    );
    return Ok(());
}

/// Refusing the handshake is an error naming the service address.
#[test]
fn a_refused_handshake_names_the_speech_service() -> Result<()> {
    let fake = FakeSpeechService::start("refuse", FakeReplyMode::RefuseClientName)?;
    let address = fake.address();
    let error = match AudibleSpeechService::connect(address.as_str()) {
        Ok(_service) => bail!("a refused handshake must fail"),
        Err(error) => error,
    };
    let message = format!("{error:#}");
    assert!(message.contains("user speech service"), "{message}");
    let socket_path = address
        .strip_prefix("unix_socket:")
        .unwrap_or(address.as_str());
    assert!(message.contains(socket_path), "{message}");
    assert!(message.contains("303 ERR CLIENT NAME REFUSED"), "{message}");
    let _requests = fake.finish()?;
    return Ok(());
}

/// A missing service socket is an error naming its address instead of silence.
#[test]
fn an_unreachable_service_names_its_address() -> Result<()> {
    let missing = format!(
        "unix_socket:/nonexistent/nws-audible-missing-{}.sock",
        std::process::id(),
    );
    let error = match AudibleSpeechService::connect(missing.as_str()) {
        Ok(_service) => bail!("a missing service must fail"),
        Err(error) => error,
    };
    let message = format!("{error:#}");
    assert!(message.contains("user speech service"), "{message}");
    assert!(message.contains("nonexistent"), "{message}");
    return Ok(());
}

/// Runs the real `spd-say` client against one private speech capture.
fn run_spd_say(
    capture: &SpeechCapture,
    text: &str,
) -> Result<()> {
    let output = Command::new("spd-say")
        .arg(text)
        .env("SPEECHD_ADDRESS", capture.address())
        .output()
        .context("running spd-say against the private speech capture")?;
    if !output.status.success() {
        bail!(
            "spd-say failed with {}: stderr={}",
            output.status,
            String::from_utf8_lossy(&output.stderr),
        );
    }
    return Ok(());
}

/// The recording module forwards each utterance to a private target speech-dispatcher,
///  and the source capture still records the same utterance.
#[test]
fn the_recording_module_forwards_to_a_private_speech_dispatcher() -> Result<()> {
    let mut target = SpeechCapture::start()?;
    let dispatcher = find_speech_dispatcher()?;
    let module = supervisor_program()
        .context("locating the speech recording module executable for the test")?;
    let mut source = SpeechCapture::start_with_programs_and_audible_service(
        &dispatcher,
        &module,
        Some(target.address()),
    )
    .context("starting a private capture with audible forwarding")?;
    run_spd_say(&source, "Audible check message")?;
    let source_records = source.read_since(0, QUIET, READ_TIMEOUT)?;
    assert_eq!(source_records.len(), 1, "{source_records:?}");
    assert_eq!(source_records[0].text, "Audible check message");
    let target_records = target.read_since(0, QUIET, READ_TIMEOUT)?;
    assert_eq!(target_records.len(), 1, "{target_records:?}");
    assert_eq!(target_records[0].text, "Audible check message");
    return Ok(());
}

/// An unreachable user speech service fails capture startup naming it.
#[test]
fn startup_with_an_unreachable_speech_service_names_it() -> Result<()> {
    let dispatcher = find_speech_dispatcher()?;
    let module = supervisor_program()
        .context("locating the speech recording module executable for the test")?;
    let missing = format!(
        "unix_socket:/nonexistent/nws-audible-startup-missing-{}.sock",
        std::process::id(),
    );
    let outcome = SpeechCapture::start_with_programs_and_audible_service(
        &dispatcher,
        &module,
        Some(missing.as_str()),
    );
    let error = match outcome {
        Ok(_capture) => bail!("an unreachable speech service must not start a capture"),
        Err(error) => error,
    };
    let message = format!("{error:#}");
    assert!(message.contains("user speech service"), "{message}");
    assert!(message.contains("nonexistent"), "{message}");
    return Ok(());
}
