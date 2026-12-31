//! End-to-end test of the AT Driver endpoint with refused handshakes and a real Orca.
//!
//! The session is started headless with `zenity --question` as its hosted client and
//! `--screen-reader orca --at-driver PORT`.
//! The test first checks that handshakes without the secret,
//! with a wrong secret,
//! and with a browser `Origin` header are refused,
//! then connects a small WebSocket client,
//! creates a session,
//! reads Orca's settings,
//! presses Orca's Insert+v verbosity shortcut through `interaction.userIntent`,
//! and asserts that an `interaction.capturedOutput` event carries the new speech.

use monochromatic_empty_home as _;

/// Imports the socket read and write traits for the control socket and WebSocket client.
use std::io::{
    BufRead,
    BufReader,
    Read,
    Write,
};
/// Imports the loopback TCP types used by the test client and refusal probes.
use std::net::{
    TcpListener,
    TcpStream,
};
/// Imports the Unix control socket type.
use std::os::unix::net::UnixStream;
/// Imports process spawning and guards for the hosted session.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Imports the deadline and timeout types.
use std::time::{
    Duration,
    Instant,
};
/// Imports the log file and path types.
use std::{
    fs::File,
    path::{
        Path,
        PathBuf,
    },
};

/// Imports error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// The per-run scratch directory in the build output directory.
fn test_directory() -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("nws-orca-at-driver-{}", std::process::id()));
    std::fs::create_dir_all(&directory).expect("make the test directory");
    return directory;
}

/// The short per-user runtime directory where the session sockets fit.
fn runtime_directory() -> PathBuf {
    return PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR").expect("XDG_RUNTIME_DIR is set"));
}

/// A child session process killed and reaped when the test ends or panics.
struct ChildGuard {
    /// The running session process.
    child: Child,
    /// The file holding the session's stderr for URL parsing and failure messages.
    log_path: PathBuf,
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

/// Picks a free loopback port and releases it for the session to bind.
fn free_loopback_port() -> Result<u16> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).context("binding a probe loopback port")?;
    let port = listener
        .local_addr()
        .context("reading the probe loopback address")?
        .port();
    drop(listener);
    return Ok(port);
}

/// Starts a headless screen reader session with the AT Driver endpoint.
fn start_session(
    name: &str,
    port: u16,
) -> Result<(PathBuf, ChildGuard)> {
    let runtime = runtime_directory();
    let directory = test_directory();
    let socket = runtime.join(format!(
        "nws-orca-at-driver-{}-{name}.sock",
        std::process::id()
    ));
    let _ = std::fs::remove_file(&socket);
    let log_path = directory.join(format!("{name}-session.log"));
    let log_file = File::create(&log_path).context("creating the session log")?;
    let mut command = Command::new(env!("CARGO_BIN_EXE_monochromatic-nested-wayland-session"));
    command.args(["--headless", "--gpu", "software", "--screen-reader", "orca"]);
    command
        .arg("--at-driver")
        .arg(port.to_string())
        .arg("--socket")
        .arg(&socket)
        .arg("--")
        .args([
            "zenity",
            "--question",
            "--title",
            "Question dialogue",
            "--text",
            "Hello?",
        ])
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

/// Sends one control command line and returns the reply line without its newline.
fn control(
    socket: &Path,
    line: &str,
) -> Result<String> {
    let mut stream = UnixStream::connect(socket)
        .with_context(|| format!("connecting to control socket {}", socket.display()))?;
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
                session.log_path.display()
            );
        }
        if Instant::now() >= deadline {
            bail!(
                "the session did not answer ping within 60 s; session log: {}",
                session.log_path.display()
            );
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Waits until Orca's D-Bus interface answers its version and the hosted dialog has focus.
fn wait_for_ready(socket: &Path) -> Result<()> {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let version_reply = control(socket, "orca version").unwrap_or_default();
        let tree_reply = control(socket, "a11y").unwrap_or_default();
        let dialog_focused = tree_reply.contains("name=Question%20dialogue")
            && tree_reply.contains("name=Yes")
            && tree_reply.contains("focused");
        if version_reply.starts_with("ok version=") && dialog_focused {
            return Ok(());
        }
        if Instant::now() >= deadline {
            bail!(
                "Orca or the hosted dialog was not ready; version reply: {version_reply}; a11y reply: {tree_reply}"
            );
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Waits for the logged AT Driver URL and returns it.
fn wait_for_url(session: &mut ChildGuard) -> Result<String> {
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let content = std::fs::read_to_string(&session.log_path).unwrap_or_default();
        if let Some(start) = content.find("ws://127.0.0.1:")
            && let Some(url) = extract_url(&content[start..])
        {
            return Ok(url);
        }
        if let Some(status) = session
            .child
            .try_wait()
            .context("checking the session process")?
        {
            bail!(
                "the session exited before logging its AT Driver URL: {status}; session log: {}",
                session.log_path.display()
            );
        }
        if Instant::now() >= deadline {
            bail!(
                "the AT Driver URL did not appear in {}",
                session.log_path.display()
            );
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Extracts the URL token starting at the beginning of one log suffix.
fn extract_url(text: &str) -> Option<String> {
    let mut end: usize = 0;
    for character in text.chars() {
        if character.is_whitespace() || character == '"' || character == '\u{1b}' {
            break;
        }
        end += character.len_utf8();
    }
    let candidate = &text[..end];
    if candidate.ends_with("/session") {
        return Some(candidate.to_string());
    }
    return None;
}

/// Splits a `ws://host:port/path` URL into its authority and leading-slash path.
fn split_url(url: &str) -> Result<(String, String)> {
    let rest = url
        .strip_prefix("ws://")
        .with_context(|| format!("URL {url:?} does not start with ws://"))?;
    let Some((authority, path)) = rest.split_once('/') else {
        bail!("URL {url:?} has no path");
    };
    return Ok((authority.to_string(), format!("/{path}")));
}

/// Sends a plain HTTP opening handshake probe and returns its response status line.
fn probe_http_status(
    authority: &str,
    target: &str,
    origin: Option<&str>,
) -> Result<String> {
    let mut stream =
        TcpStream::connect(authority).with_context(|| format!("connecting to {authority}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .context("setting the refusal probe read timeout")?;
    let mut request = format!(
        "GET {target} HTTP/1.1\r\nHost: {authority}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n"
    );
    if let Some(origin_value) = origin {
        request.push_str(&format!("Origin: {origin_value}\r\n"));
    }
    request.push_str("\r\n");
    stream
        .write_all(request.as_bytes())
        .context("writing the refusal probe")?;
    let mut response = Vec::new();
    let mut chunk = [0_u8; 512];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => {
                response.extend_from_slice(&chunk[..count]);
                if response
                    .windows(4)
                    .any(|window| return window == b"\r\n\r\n")
                {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let text = String::from_utf8_lossy(&response);
    let Some(line) = text.lines().next() else {
        bail!("the refusal probe got no HTTP status line");
    };
    return Ok(line.trim_end().to_string());
}

/// A minimal RFC 6455 client for the AT Driver endpoint.
struct WsClient {
    /// The loopback stream after the upgrade.
    stream: TcpStream,
    /// Text messages read while waiting for a command response,
    ///  kept for later event assertions.
    queued: Vec<String>,
}

/// Opening handshakes and frame I/O for the test client.
impl WsClient {
    /// Connects and completes the WebSocket upgrade without an `Origin` header.
    fn connect(
        authority: &str,
        path: &str,
    ) -> Result<Self> {
        let mut stream =
            TcpStream::connect(authority).with_context(|| format!("connecting to {authority}"))?;
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .context("setting the WebSocket read timeout")?;
        stream
            .set_write_timeout(Some(Duration::from_secs(10)))
            .context("setting the WebSocket write timeout")?;
        let request = format!(
            "GET {path} HTTP/1.1\r\nHost: {authority}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
        );
        stream
            .write_all(request.as_bytes())
            .context("writing the WebSocket upgrade request")?;
        let mut response = Vec::new();
        let mut byte = [0_u8; 1];
        while !response
            .windows(4)
            .any(|window| return window == b"\r\n\r\n")
        {
            stream
                .read_exact(&mut byte)
                .context("reading the WebSocket upgrade response")?;
            response.push(byte[0]);
            if response.len() > 16_384 {
                bail!("the WebSocket upgrade response was too long");
            }
        }
        let head = String::from_utf8_lossy(&response);
        let Some(status_line) = head.lines().next() else {
            bail!("the WebSocket upgrade response has no status line");
        };
        if !status_line.starts_with("HTTP/1.1 101 ") {
            bail!("the WebSocket upgrade was refused: {status_line}");
        }
        if !head
            .to_ascii_lowercase()
            .contains("sec-websocket-accept: s3pplmbitxaq9kygzzhzrbk+xoo=")
        {
            bail!("the WebSocket upgrade accept value is missing or wrong: {head}");
        }
        return Ok(Self {
            stream,
            queued: Vec::new(),
        });
    }

    /// Sends one masked text frame.
    fn send_text(
        &mut self,
        text: &str,
    ) -> Result<()> {
        let payload = text.as_bytes();
        let mut frame: Vec<u8> = Vec::with_capacity(payload.len() + 14);
        frame.push(0x81);
        if payload.len() <= 125 {
            frame.push(0x80 | payload.len() as u8);
        } else if payload.len() <= 65_535 {
            frame.push(0x80 | 126);
            frame.extend_from_slice(&(payload.len() as u16).to_be_bytes());
        } else {
            frame.push(0x80 | 127);
            frame.extend_from_slice(&(payload.len() as u64).to_be_bytes());
        }
        let mask = [0x11_u8, 0x22, 0x33, 0x44];
        frame.extend_from_slice(&mask);
        for (index, byte) in payload.iter().enumerate() {
            frame.push(byte ^ mask[index % 4]);
        }
        self.stream
            .write_all(&frame)
            .context("writing a WebSocket text frame")?;
        self.stream
            .flush()
            .context("flushing a WebSocket text frame")?;
        return Ok(());
    }

    /// Reads one next server text message or reports a close frame.
    fn read_text(
        &mut self,
        deadline: Instant,
    ) -> Result<String> {
        loop {
            let now = Instant::now();
            if now >= deadline {
                bail!("timed out waiting for a WebSocket message");
            }
            let remaining = deadline.duration_since(now);
            self.stream
                .set_read_timeout(Some(remaining.max(Duration::from_millis(1))))
                .context("setting the WebSocket frame deadline")?;
            let mut header = [0_u8; 2];
            self.stream
                .read_exact(&mut header)
                .context("reading a WebSocket frame header")?;
            let opcode = header[0] & 0x0f;
            let mut length = u64::from(header[1] & 0x7f);
            if length == 126 {
                let mut extended = [0_u8; 2];
                self.stream
                    .read_exact(&mut extended)
                    .context("reading a 16-bit WebSocket frame length")?;
                length = u64::from(u16::from_be_bytes(extended));
            } else if length == 127 {
                let mut extended = [0_u8; 8];
                self.stream
                    .read_exact(&mut extended)
                    .context("reading a 64-bit WebSocket frame length")?;
                length = u64::from_be_bytes(extended);
            }
            let mut payload = vec![0_u8; usize::try_from(length).unwrap_or(0)];
            if !payload.is_empty() {
                self.stream
                    .read_exact(&mut payload)
                    .context("reading a WebSocket frame payload")?;
            }
            if opcode == 0x8 {
                let code = if payload.len() >= 2 {
                    u16::from_be_bytes([payload[0], payload[1]])
                } else {
                    1005
                };
                let reason = if payload.len() > 2 {
                    String::from_utf8_lossy(&payload[2..]).into_owned()
                } else {
                    String::new()
                };
                bail!("the server closed the WebSocket with code {code}: {reason}");
            }
            if opcode == 0x9 {
                continue;
            }
            if opcode != 0x1 {
                continue;
            }
            return Ok(String::from_utf8_lossy(&payload).into_owned());
        }
    }

    /// Sends a command and waits for the response with the matching id.
    fn command(
        &mut self,
        id: u64,
        method: &str,
        params_json: &str,
        deadline: Instant,
    ) -> Result<String> {
        let request = format!(r#"{{"id":{id},"method":"{method}","params":{params_json}}}"#);
        self.send_text(&request)?;
        let marker = format!(r#""id":{id},"#);
        loop {
            let message = self.read_text(deadline)?;
            if message.contains(&marker) {
                return Ok(message);
            }
            self.queued.push(message);
        }
    }

    /// Waits for an event or queued message containing the needed text.
    fn wait_for_text(
        &mut self,
        needle: &str,
        deadline: Instant,
    ) -> Result<String> {
        let mut index = 0;
        while index < self.queued.len() {
            if self.queued[index].contains(needle) {
                return Ok(self.queued.remove(index));
            }
            index += 1;
        }
        loop {
            let message = self.read_text(deadline)?;
            if message.contains(needle) {
                return Ok(message);
            }
            self.queued.push(message);
        }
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

/// Refused handshakes,
/// settings,
/// an Orca shortcut through `interaction.userIntent`,
/// and its captured-output event all work over the AT Driver endpoint.
#[test]
fn refused_connections_and_a_real_orca_exchange() -> Result<()> {
    let runtime = runtime_directory();
    let _ = std::fs::remove_dir_all(test_directory());
    let port = free_loopback_port()?;
    let (socket, mut session) = start_session("driver", port)?;
    wait_for_ping(&socket, &mut session)?;
    let url = wait_for_url(&mut session)?;
    let (authority, path) = split_url(&url)?;
    wait_for_ready(&socket)?;

    let no_secret = probe_http_status(&authority, "/session", None)?;
    assert!(
        no_secret.starts_with("HTTP/1.1 404 "),
        "a URL without the secret must be refused with 404, got: {no_secret}"
    );
    let secret = path
        .trim_start_matches('/')
        .split('/')
        .next()
        .context("the logged URL has no secret segment")?;
    let wrong_path = format!("/{secret}-wrong/session");
    let wrong_secret = probe_http_status(&authority, &wrong_path, None)?;
    assert!(
        wrong_secret.starts_with("HTTP/1.1 404 "),
        "a wrong secret must be refused with 404, got: {wrong_secret}"
    );
    let origin_refused = probe_http_status(&authority, &path, Some("http://example.test"))?;
    assert!(
        origin_refused.starts_with("HTTP/1.1 403 "),
        "an Origin header must be refused with 403, got: {origin_refused}"
    );

    let mut client = WsClient::connect(&authority, &path)?;
    let deadline = Instant::now() + Duration::from_secs(30);
    let session_reply = client.command(
        1,
        "session.new",
        r#"{"capabilities":{"alwaysMatch":{"atName":"orca","platformName":"linux"}}}"#,
        deadline,
    )?;
    assert!(
        session_reply.contains(r#""id":1,"result":"#),
        "session.new did not succeed: {session_reply}"
    );
    assert!(
        session_reply.contains(r#""sessionId":""#)
            && session_reply.contains(r#""atName":"orca""#)
            && session_reply.contains(r#""atVersion":""#)
            && session_reply.contains(r#""platformName":"linux""#),
        "session.new capabilities are incomplete: {session_reply}"
    );
    let supported = client.command(2, "settings.getSupportedSettings", r#"{}"#, deadline)?;
    assert!(
        supported.contains(r#""name":"speech.verbosityLevel""#)
            && supported.contains(r#""value":"verbose""#),
        "getSupportedSettings did not report the default verbosity: {supported}"
    );
    let intent_reply = client.command(
        3,
        "interaction.userIntent",
        r#"{"name":"pressKeys","keys":["\uE016","v"]}"#,
        deadline,
    )?;
    assert!(
        intent_reply.contains(r#""id":3,"result":{}"#),
        "interaction.userIntent did not succeed: {intent_reply}"
    );
    let event = client.wait_for_text(
        "Verbosity level: brief",
        Instant::now() + Duration::from_secs(30),
    )?;
    assert!(
        event.contains(r#""method":"interaction.capturedOutput""#),
        "the speech event has the wrong shape: {event}"
    );
    let after_toggle = client.command(
        4,
        "settings.getSettings",
        r#"{"settings":[{"name":"speech.verbosityLevel"}]}"#,
        deadline,
    )?;
    assert!(
        after_toggle.contains(r#""value":"brief""#),
        "the pressed Orca shortcut did not change the queried setting: {after_toggle}"
    );
    let set_reply = client.command(
        5,
        "settings.setSettings",
        r#"{"settings":[{"name":"speech.verbosityLevel","value":"verbose"}]}"#,
        deadline,
    )?;
    assert!(
        set_reply.contains(r#""id":5,"result":{}"#),
        "settings.setSettings did not succeed: {set_reply}"
    );
    let unknown_setting = client.command(
        6,
        "settings.getSettings",
        r#"{"settings":[{"name":"no.such"}]}"#,
        deadline,
    )?;
    assert!(
        unknown_setting.contains(r#""id":6,"error":"invalid argument""#),
        "an unknown setting must answer invalid argument: {unknown_setting}"
    );

    drop(client);
    let session_pid = session.child.id();
    assert_eq!(control(&socket, "quit")?, "ok");
    let _status = wait_for_exit(&mut session.child, Duration::from_secs(20))?;
    remove_runtime_entries_for_process(&runtime, session_pid);
    let _ = std::fs::remove_dir_all(test_directory());
    return Ok(());
}

/// The AT Driver option is refused without the screen reader and validates its port range.
#[test]
fn at_driver_option_requires_screen_reader_and_a_nonzero_port() {
    let missing_reader = vec![
        "--at-driver".to_string(),
        "4321".to_string(),
        "true".to_string(),
    ];
    assert!(nested_wayland_session::parse_args(&missing_reader).is_err());
    let zero_port = vec![
        "--screen-reader".to_string(),
        "orca".to_string(),
        "--at-driver".to_string(),
        "0".to_string(),
        "true".to_string(),
    ];
    assert!(nested_wayland_session::parse_args(&zero_port).is_err());
    let accepted = vec![
        "--screen-reader".to_string(),
        "orca".to_string(),
        "--at-driver".to_string(),
        "4321".to_string(),
        "true".to_string(),
    ];
    let config = nested_wayland_session::parse_args(&accepted).expect("accept --at-driver");
    assert_eq!(config.at_driver_port, Some(4321));
}
