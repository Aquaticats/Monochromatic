//! End-to-end controls of `chromapm install --frozen-lockfile --background`
//! and `chromapm fetch status`:
//! the command answers without opening a connection,
//! the worker downloads and publishes with the existing staging,
//! a refused connection leaves its cause in the record,
//! a killed worker leaves a record the next look takes up,
//! and two installs at once make one download;
//! a launcher whose tool is still downloading waits,
//! runs it when the download finishes,
//! ends with the cause when it fails,
//! installs it itself when the worker died,
//! shares one download between several calls,
//! and leaves the download going when Ctrl-C ends the wait.

use monochromatic_empty_home as _;

use std::cell::Cell;
use std::collections::HashMap;
use std::fs;
use std::io::{
    Read,
    Write,
};
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    ChildStdin,
    Command,
    Stdio,
};
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
use std::sync::mpsc::{
    self,
    Receiver,
    Sender,
};
use std::sync::{
    Arc,
    Mutex,
};
use std::thread::JoinHandle;
use std::time::{
    Duration,
    Instant,
};

use chromapm::constants::NOT_FOUND_EXIT_CODE;
use chromapm::toolchain::hash::sha256_hex;
use chromapm::toolchain::launcher::{
    LaunchRecord,
    record_path,
    render_record,
};
use chromapm::toolchain::lock::{
    parse_lock,
    render_lock,
};
use chromapm::toolchain::scope::ScopeKind;
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};

/// The archive's bytes served by the local TLS server.
const PROGRAM: &[u8] = b"#!/bin/sh\nprintf 'trimly'\nfor argument in \"$@\"; do printf '[%s]' \"$argument\"; done\nprintf '\\n'\nprintf 'env:%s\\n' \"$TOOL_ENV\"\nprintf 'err-from-tool\\n' >&2\ncat\nexit ${TOOL_EXIT:-0}\n";

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

use through_a_child_process::copy_program;

/// Counts fixture run files so two commands at once write separate logs.
static RUN_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// What one run of the built command wrote.
struct RunResult {
    /// The exit code,
    /// if the process ended by exiting.
    code: Option<i32>,
    /// Standard output.
    stdout: String,
    /// Standard error.
    stderr: String,
    /// The command process's id.
    pid: u32,
}

/// A disposable project,
/// home and TLS materials.
struct Fixture {
    /// The root of this control's disposable tree.
    directory: tempfile::TempDir,
    /// The archive downloaded by the lock.
    archive: Vec<u8>,
    /// The local port named in the lock.
    port: u16,
    /// How many background installs this fixture started.
    background_runs: Cell<u32>,
}

impl Fixture {
    /// Builds a project with one missing locked archive tool.
    fn new(port: u16) -> Fixture {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make fixture root");
        let mut fixture = Fixture {
            directory,
            archive: Vec::new(),
            port,
            background_runs: Cell::new(0),
        };
        fs::create_dir_all(fixture.home()).expect("make home");
        fs::create_dir_all(fixture.work()).expect("make work");
        fs::create_dir_all(fixture.table()).expect("make process table folder");
        fs::create_dir_all(fixture.bin()).expect("make stand-in folder");
        fixture.openssl(&[
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-keyout",
            fixture.ca_key_path().to_str().expect("ca key path"),
            "-out",
            fixture.ca_path().to_str().expect("ca cert path"),
            "-days",
            "1",
            "-subj",
            "/CN=chromapm-test-ca",
            "-addext",
            "basicConstraints=critical,CA:TRUE",
            "-addext",
            "keyUsage=critical,keyCertSign,cRLSign",
        ]);
        let leaf_extension = fixture.directory.path().join("leaf.ext");
        fs::write(
            &leaf_extension,
            "subjectAltName=IP:127.0.0.1,DNS:localhost\n\
             basicConstraints=critical,CA:FALSE\n\
             keyUsage=digitalSignature,keyEncipherment\n\
             extendedKeyUsage=serverAuth\n",
        )
        .expect("write leaf extensions");
        let leaf_request = fixture.directory.path().join("leaf.csr");
        fixture.openssl(&[
            "req",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-keyout",
            fixture.key_path().to_str().expect("key path"),
            "-out",
            leaf_request.to_str().expect("leaf request path"),
            "-subj",
            "/CN=localhost",
        ]);
        fixture.openssl(&[
            "x509",
            "-req",
            "-in",
            leaf_request.to_str().expect("leaf request path"),
            "-CA",
            fixture.ca_path().to_str().expect("ca cert path"),
            "-CAkey",
            fixture.ca_key_path().to_str().expect("ca key path"),
            "-CAcreateserial",
            "-out",
            fixture.cert_path().to_str().expect("cert path"),
            "-days",
            "1",
            "-extfile",
            leaf_extension.to_str().expect("leaf extension path"),
        ]);
        let source = fixture.directory.path().join("archive-src");
        fs::create_dir_all(&source).expect("make archive source");
        let program = source.join("trimly");
        fs::write(&program, PROGRAM).expect("write program");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("make executable");
        let archive_path = fixture.directory.path().join("trimly-1.0.0.tar.gz");
        let status = Command::new("tar")
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", fixture.home())
            .args([
                "--create",
                "--gzip",
                "--file",
                archive_path.to_str().expect("archive path"),
                "--directory",
                source.to_str().expect("source path"),
                "trimly",
            ])
            .status()
            .expect("start tar");
        assert!(status.success(), "tar made the archive");
        let archive = fs::read(&archive_path).expect("read archive");
        let digest = sha256_hex(&archive);
        let url = format!("https://127.0.0.1:{}/trimly-1.0.0.tar.gz", port);
        let plan = r#"{
  "schemaVersion": 1,
  "tools": {
    "trimly": {
      "request": "github:example/trimly@1.0.0",
      "route": "archive",
      "bins": ["trimly"]
    }
  }
}
"#;
        let unsigned = format!(
            r#"{{
  "schemaVersion": 1,
  "generatedFrom": "chromapm.plan.jsonc",
  "tools": {{
    "trimly": {{
      "request": "github:example/trimly@1.0.0",
      "version": "1.0.0",
      "route": "archive",
      "bins": ["trimly"],
      "env": {{}},
      "options": {{}},
      "artifacts": {{
        "linux-x64": {{ "url": "{url}", "sha256": "{digest}" }}
      }}
    }}
  }}
}}
"#
        );
        let parsed =
            parse_lock(ScopeKind::Repo, &unsigned, "chromapm.lock.json").expect("lock parses");
        fs::write(fixture.work().join("chromapm.plan.jsonc"), plan).expect("write plan");
        fs::write(
            fixture.work().join("chromapm.lock.json"),
            render_lock(&parsed.lock),
        )
        .expect("write lock");
        fixture.archive = archive;
        return fixture;
    }

    /// The disposable home.
    fn home(&self) -> PathBuf {
        return self.directory.path().join("home");
    }

    /// The checkout holding plan and lock.
    fn work(&self) -> PathBuf {
        return self.directory.path().join("work");
    }

    /// An empty process-table stand-in for the built command.
    fn table(&self) -> PathBuf {
        return self.directory.path().join("process-table");
    }

    /// The folder holding stand-in programs put first on PATH.
    fn bin(&self) -> PathBuf {
        return self.directory.path().join("bin");
    }

    /// The file the stand-in programs append their calls to.
    fn calls(&self) -> PathBuf {
        return self.directory.path().join("calls");
    }

    /// Writes an executable stand-in program into the fixture's bin folder.
    fn stand_in(
        &self,
        name: &str,
        body: &str,
    ) {
        let path = self.bin().join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write stand-in");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
            .expect("make stand-in executable");
    }

    /// Replaces the fixture's plan and lock with the given texts.
    fn set_plan_and_lock(
        &self,
        plan: &str,
        unsigned_lock: &str,
    ) {
        let parsed =
            parse_lock(ScopeKind::Repo, unsigned_lock, "chromapm.lock.json").expect("lock parses");
        fs::write(self.work().join("chromapm.plan.jsonc"), plan).expect("write plan");
        fs::write(
            self.work().join("chromapm.lock.json"),
            render_lock(&parsed.lock),
        )
        .expect("write lock");
    }

    /// Files left in the fetch record folder.
    fn fetch_files(&self) -> Vec<String> {
        let folder = self
            .home()
            .join(".local/share/monochromatic-dev/chromapm/fetches");
        let Ok(entries) = fs::read_dir(&folder) else {
            return Vec::new();
        };
        return entries
            .flatten()
            .map(|entry| return entry.file_name().to_string_lossy().into_owned())
            .collect();
    }

    /// The TLS certificate the client trusts.
    fn cert_path(&self) -> PathBuf {
        return self.directory.path().join("cert.pem");
    }

    /// The TLS key the local server uses.
    fn key_path(&self) -> PathBuf {
        return self.directory.path().join("key.pem");
    }

    /// The test certificate authority the client trusts.
    fn ca_path(&self) -> PathBuf {
        return self.directory.path().join("ca.pem");
    }

    /// The test certificate authority's key.
    fn ca_key_path(&self) -> PathBuf {
        return self.directory.path().join("ca-key.pem");
    }

    /// Runs `openssl` with the test's environment.
    fn openssl(
        &self,
        arguments: &[&str],
    ) {
        let status = Command::new("openssl")
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .env("HOME", self.home())
            .args(arguments)
            .status()
            .expect("start openssl");
        assert!(status.success(), "openssl {arguments:?}");
    }

    /// Creates a command pointed at the fixture.
    fn command(
        &self,
        arguments: &[&str],
    ) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_chromapm"));
        command
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", format!("{}:/usr/bin:/bin", self.bin().display()))
            .env("SSL_CERT_FILE", self.ca_path())
            .env("GIT_CEILING_DIRECTORIES", self.directory.path())
            .env("CHROMAPM_TEST_PROCESS_TABLE", self.table())
            .current_dir(self.work())
            .args(arguments)
            .stdin(Stdio::null());
        return command;
    }

    /// Spawns the built command and saves its streams to files.
    fn spawn(
        &self,
        arguments: &[&str],
    ) -> (Child, PathBuf, PathBuf) {
        if arguments.contains(&"--background") {
            self.background_runs.set(self.background_runs.get() + 1);
        }
        let number = RUN_COUNTER.fetch_add(1, Ordering::SeqCst);
        let out = self.directory.path().join(format!("out-{number}"));
        let err = self.directory.path().join(format!("err-{number}"));
        let out_file = fs::File::create(&out).expect("create stdout file");
        let err_file = fs::File::create(&err).expect("create stderr file");
        let mut command = self.command(arguments);
        command.stdout(Stdio::from(out_file));
        command.stderr(Stdio::from(err_file));
        let child = command.spawn().expect("start chromapm");
        return (child, out, err);
    }

    /// The path the lock's trimly archive is installed at.
    fn installed_program(&self) -> PathBuf {
        return self
            .home()
            .join(".local/share/monochromatic-dev/toolchain/trimly/1.0.0/trimly");
    }

    /// This fixture's launcher for trimly.
    fn launcher(&self) -> PathBuf {
        return self.work().join(".cache/chromapm-launchers/trimly");
    }

    /// Makes the real launcher for trimly,
    /// copied from the built binary and given the record a tree's launcher carries.
    fn make_launcher(&self) -> PathBuf {
        let launcher = self.launcher();
        copy_program(Path::new(env!("CARGO_BIN_EXE_chromapm")), &launcher);
        let record = LaunchRecord {
            tool_id: "trimly".to_string(),
            lock_file: self.work().join("chromapm.lock.json"),
            real: self.installed_program(),
            scope: ScopeKind::Repo,
            source: None,
            placed: None,
        };
        fs::write(record_path(&launcher), render_record(&record)).expect("write launcher record");
        return launcher;
    }

    /// Creates a command that starts `launcher` in the fixture.
    fn launcher_command(
        &self,
        launcher: &Path,
        arguments: &[&str],
    ) -> Command {
        let mut command = Command::new(launcher);
        command
            .env_clear()
            .env("HOME", self.home())
            .env("PATH", format!("{}:/usr/bin:/bin", self.bin().display()))
            .env("SSL_CERT_FILE", self.ca_path())
            .env("GIT_CEILING_DIRECTORIES", self.directory.path())
            .env("CHROMAPM_TEST_PROCESS_TABLE", self.table())
            .env("TOOL_ENV", "passed")
            .current_dir(self.work())
            .args(arguments)
            .stdin(Stdio::piped());
        return command;
    }

    /// Spawns the launcher with its own streams saved to files.
    fn spawn_launcher(
        &self,
        launcher: &Path,
        arguments: &[&str],
        extra: &[(&str, &str)],
    ) -> (Child, PathBuf, PathBuf, ChildStdin) {
        let number = RUN_COUNTER.fetch_add(1, Ordering::SeqCst);
        let out = self.directory.path().join(format!("out-{number}"));
        let err = self.directory.path().join(format!("err-{number}"));
        let out_file = fs::File::create(&out).expect("create stdout file");
        let err_file = fs::File::create(&err).expect("create stderr file");
        let mut command = self.launcher_command(launcher, arguments);
        for (name, value) in extra {
            command.env(name, value);
        }
        command.stdout(Stdio::from(out_file));
        command.stderr(Stdio::from(err_file));
        let mut child = command.spawn().expect("start launcher");
        let stdin = child.stdin.take().expect("launcher stdin");
        return (child, out, err, stdin);
    }

    /// Waits until the launcher's standard error holds `needle` as a whole line,
    /// failing when the launcher ended first.
    fn wait_for_launcher_error(
        &self,
        child: &mut Child,
        err: &Path,
        needle: &str,
        deadline: Duration,
    ) -> String {
        let started = Instant::now();
        loop {
            let text = fs::read_to_string(err).unwrap_or_default();
            if text.contains(needle) && text.ends_with('\n') {
                return text;
            }
            if let Some(status) = child.try_wait().expect("poll launcher") {
                panic!("the launcher ended {status:?} before its line {needle:?}: {text}");
            }
            if started.elapsed() > deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("the launcher never printed {needle:?}: {text}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Waits for a spawned command,
    /// killing it at the deadline.
    fn wait(
        &self,
        mut child: Child,
        out: &PathBuf,
        err: &PathBuf,
        deadline: Duration,
    ) -> RunResult {
        let started = Instant::now();
        let pid = child.id();
        loop {
            match child.try_wait().expect("poll chromapm") {
                Some(status) => {
                    return RunResult {
                        code: status.code(),
                        stdout: fs::read_to_string(out).unwrap_or_default(),
                        stderr: fs::read_to_string(err).unwrap_or_default(),
                        pid,
                    };
                }
                None if started.elapsed() > deadline => {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!(
                        "chromapm did not answer before {deadline:?}: stdout {}, stderr {}",
                        fs::read_to_string(out).unwrap_or_default(),
                        fs::read_to_string(err).unwrap_or_default()
                    );
                }
                None => std::thread::sleep(Duration::from_millis(20)),
            }
        }
    }

    /// Runs one built command with a deadline.
    fn run(
        &self,
        arguments: &[&str],
        deadline: Duration,
    ) -> RunResult {
        let (child, out, err) = self.spawn(arguments);
        return self.wait(child, &out, &err, deadline);
    }

    /// Runs `fetch status --folder` and returns its text.
    fn fetch_status(&self) -> String {
        let folder = self.work().to_string_lossy().into_owned();
        let result = self.run(
            &["fetch", "status", "--folder", &folder],
            Duration::from_secs(10),
        );
        assert_eq!(result.code, Some(0), "{}{}", result.stdout, result.stderr);
        return format!("{}{}", result.stdout, result.stderr);
    }

    /// Polls `fetch status` until its text holds `needle`.
    fn wait_for_status(
        &self,
        needle: &str,
    ) -> String {
        let started = Instant::now();
        loop {
            let last = self.fetch_status();
            if last.contains(needle) {
                return last;
            }
            if started.elapsed() > Duration::from_secs(10) {
                panic!("fetch status never held {needle:?}: {last}");
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    /// The JSON in the one fetch record under the home.
    fn record(&self) -> serde_json::Value {
        let folder = self
            .home()
            .join(".local/share/monochromatic-dev/chromapm/fetches");
        let entries = fs::read_dir(&folder).expect("read fetch record folder");
        for entry in entries {
            let path = entry.expect("record entry").path();
            if path.extension().and_then(|part| return part.to_str()) == Some("json") {
                let text = fs::read_to_string(&path).expect("read fetch record");
                return serde_json::from_str(&text).expect("record is JSON");
            }
        }
        panic!("no fetch record in {}", folder.display());
    }

    /// Whether every record lock under the home is free.
    fn fetch_locks_are_free(&self) -> bool {
        let folder = self
            .home()
            .join(".local/share/monochromatic-dev/chromapm/fetches");
        let Ok(entries) = fs::read_dir(&folder) else {
            return true;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|part| return part.to_str()) != Some("lock") {
                continue;
            }
            let Ok(file) = fs::OpenOptions::new().read(true).write(true).open(&path) else {
                continue;
            };
            if file.try_lock().is_err() {
                return false;
            }
        }
        return true;
    }

    /// Polls the fetch record until it names a live worker process id.
    fn wait_for_worker_pid(&self) -> u32 {
        let started = Instant::now();
        loop {
            let record = self.record();
            if let Some(pid) = record
                .get("worker_pid")
                .and_then(|value| return value.as_u64())
                && pid != 0
            {
                return u32::try_from(pid).expect("pid fits");
            }
            if started.elapsed() > Duration::from_secs(5) {
                panic!("record never named a worker: {record}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Fixture {
    /// Stops any worker a failed control left running.
    fn drop(&mut self) {
        if self.background_runs.get() == 0 {
            return;
        }
        let folder = self
            .home()
            .join(".local/share/monochromatic-dev/chromapm/fetches");
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut killed: Vec<u32> = Vec::new();
        loop {
            let mut saw_record = false;
            let mut all_terminal = true;
            let mut worker_alive = false;
            if let Ok(entries) = fs::read_dir(&folder) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|part| return part.to_str()) != Some("json") {
                        continue;
                    }
                    let Ok(text) = fs::read_to_string(&path) else {
                        continue;
                    };
                    let Ok(record) = serde_json::from_str::<serde_json::Value>(&text) else {
                        continue;
                    };
                    saw_record = true;
                    if let Some(recorded) = record
                        .get("worker_pid")
                        .and_then(|value| return value.as_u64())
                        && recorded != 0
                    {
                        let pid = u32::try_from(recorded).expect("pid fits");
                        if !killed.contains(&pid) {
                            let _ =
                                kill_process(Pid::from_raw(pid as i32).expect("pid"), Signal::KILL);
                            killed.push(pid);
                        }
                        if std::path::Path::new(&format!("/proc/{pid}")).exists() {
                            worker_alive = true;
                        }
                    }
                    let terminal = record
                        .get("tools")
                        .and_then(|value| return value.as_array())
                        .map(|tools| {
                            return tools.iter().all(|tool| {
                                return matches!(
                                    tool.get("state").and_then(|value| return value.as_str()),
                                    Some("done") | Some("failed")
                                );
                            });
                        })
                        .unwrap_or(false);
                    if !terminal {
                        all_terminal = false;
                    }
                }
            }
            if !saw_record && killed.is_empty() {
                break;
            }
            if worker_alive {
                if Instant::now() > deadline {
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
                continue;
            }
            if !killed.is_empty() {
                break;
            }
            if all_terminal && self.fetch_locks_are_free() {
                break;
            }
            if Instant::now() > deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// One request line the local TLS server read.
struct Request {
    /// The connection it belongs to.
    id: u64,
    /// The `GET` line.
    line: String,
}

/// A local TLS server whose response waits until the test sends it.
struct TlsServer {
    /// The request lines the server received.
    requests: Receiver<Request>,
    /// The response channels keyed by request id.
    responders: Arc<Mutex<HashMap<u64, Sender<Vec<u8>>>>>,
    /// Set when the server is stopped.
    stop: Arc<AtomicBool>,
    /// The thread accepting connections.
    thread: Option<JoinHandle<()>>,
    /// Whether the server was already stopped.
    stopped: bool,
}

impl TlsServer {
    /// Starts a local TLS server on the fixture's port with the fixture certificate.
    fn start(fixture: &Fixture) -> TlsServer {
        use rustls::pki_types::pem::PemObject as _;
        let certificate = fs::read(fixture.cert_path()).expect("read certificate");
        let key = fs::read(fixture.key_path()).expect("read key");
        let chain: Vec<rustls::pki_types::CertificateDer<'static>> =
            rustls::pki_types::CertificateDer::pem_slice_iter(certificate.as_slice())
                .collect::<Result<_, _>>()
                .expect("the certificate");
        let private: rustls::pki_types::PrivateKeyDer<'static> =
            rustls::pki_types::PrivateKeyDer::from_pem_slice(key.as_slice()).expect("the key");
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = Arc::new(
            rustls::ServerConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .expect("protocol versions")
                .with_no_client_auth()
                .with_single_cert(chain, private)
                .expect("the server certificate"),
        );
        let listener = std::net::TcpListener::bind(("127.0.0.1", fixture.port))
            .expect("bind local TLS server");
        listener.set_nonblocking(true).expect("poll listener");
        let (requests_tx, requests) = mpsc::channel();
        let responders: Arc<Mutex<HashMap<u64, Sender<Vec<u8>>>>> =
            Arc::new(Mutex::new(HashMap::new()));
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let waiting = Arc::clone(&responders);
            let stop_asked = Arc::clone(&stop);
            std::thread::spawn(move || {
                let mut next_id: u64 = 1;
                while !stop_asked.load(Ordering::Relaxed) {
                    let (mut tcp, _) = match listener.accept() {
                        Ok(pair) => pair,
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(5));
                            continue;
                        }
                        Err(_) => break,
                    };
                    let id = next_id;
                    next_id += 1;
                    let (response_tx, response_rx) = mpsc::channel();
                    waiting.lock().expect("responders").insert(id, response_tx);
                    let config_of_this_one = Arc::clone(&config);
                    let heard = requests_tx.clone();
                    let waiting_here = Arc::clone(&waiting);
                    std::thread::spawn(move || {
                        let Ok(mut session) = rustls::ServerConnection::new(config_of_this_one)
                        else {
                            waiting_here.lock().expect("responders").remove(&id);
                            return;
                        };
                        let mut stream = rustls::Stream::new(&mut session, &mut tcp);
                        let mut seen: Vec<u8> = Vec::new();
                        let mut chunk = [0u8; 1024];
                        while !seen.windows(4).any(|window| return window == b"\r\n\r\n") {
                            match stream.read(&mut chunk) {
                                Ok(0) | Err(_) => break,
                                Ok(count) => seen.extend_from_slice(&chunk[..count]),
                            }
                        }
                        let text = String::from_utf8_lossy(&seen).into_owned();
                        let Some(line) = text
                            .lines()
                            .find(|line| return line.starts_with("GET "))
                            .map(str::to_owned)
                        else {
                            waiting_here.lock().expect("responders").remove(&id);
                            return;
                        };
                        if heard
                            .send(Request {
                                id,
                                line,
                            })
                            .is_err()
                        {
                            waiting_here.lock().expect("responders").remove(&id);
                            return;
                        }
                        let Ok(body) = response_rx.recv_timeout(Duration::from_secs(10)) else {
                            return;
                        };
                        let header = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        );
                        let _ = stream.write_all(header.as_bytes());
                        let _ = stream.write_all(&body);
                        let _ = stream.flush();
                    });
                }
            })
        };
        return TlsServer {
            requests,
            responders,
            stop,
            thread: Some(thread),
            stopped: false,
        };
    }

    /// Takes a request line if one has arrived.
    fn try_request(&self) -> Option<Request> {
        return self.requests.try_recv().ok();
    }

    /// Waits for one `GET` request line.
    fn request(
        &self,
        timeout: Duration,
    ) -> Request {
        return self
            .requests
            .recv_timeout(timeout)
            .unwrap_or_else(|error| panic!("no worker request: {error}"));
    }

    /// Stops the server and returns every request line it read.
    fn requests_after_stop(&mut self) -> Vec<String> {
        self.stop();
        let mut lines: Vec<String> = Vec::new();
        while let Ok(request) = self.requests.try_recv() {
            lines.push(request.line);
        }
        return lines;
    }

    /// Sends a complete HTTP response with `body`.
    fn respond(
        &self,
        request: &Request,
        body: &[u8],
    ) {
        let sender = self
            .responders
            .lock()
            .expect("responders")
            .remove(&request.id)
            .expect("the request is waiting for a response");
        let _ = sender.send(body.to_vec());
    }

    /// Stops the server and waits for it.
    fn stop(&mut self) {
        if !self.stopped {
            self.stop.store(true, Ordering::Relaxed);
            self.responders.lock().expect("responders").clear();
            if let Some(thread) = self.thread.take() {
                let _ = thread.join();
            }
            self.stopped = true;
        }
    }
}

impl Drop for TlsServer {
    /// Stops the server if a test ended early.
    fn drop(&mut self) {
        self.stop();
    }
}

/// Picks a localhost port with nothing listening.
fn free_port() -> u16 {
    let listener =
        std::net::TcpListener::bind(("127.0.0.1", 0)).expect("bind an unused localhost port");
    return listener.local_addr().expect("local address").port();
}

/// The command answers at once while the server holds the download,
/// and the connection comes from the worker.
#[test]
fn a_background_install_answers_before_the_download_and_the_worker_connects() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let refused = fixture.run(&["install", "--background"], Duration::from_secs(10));
    assert_eq!(
        refused.code,
        Some(2),
        "{}{}",
        refused.stdout,
        refused.stderr
    );
    assert_eq!(
        refused.stderr.lines().count(),
        1,
        "one line: {}",
        refused.stderr
    );
    assert!(
        refused
            .stderr
            .contains("--background requires --frozen-lockfile"),
        "{}",
        refused.stderr
    );
    let mut server = TlsServer::start(&fixture);
    let result = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(result.code, Some(0), "{}{}", result.stdout, result.stderr);
    assert!(
        result.stdout.contains("fetching trimly 1.0.0"),
        "{}",
        result.stdout
    );
    assert!(
        !fixture.work().join(".cache/chromapm-bin/trimly").exists(),
        "no link names the missing program"
    );
    assert!(
        !fixture
            .work()
            .join(".cache/chromapm-launchers/trimly")
            .exists(),
        "no launcher names the missing program"
    );
    let status = fixture.wait_for_status("downloading");
    assert!(status.contains("trimly 1.0.0"), "{status}");
    let started = Instant::now();
    let request = loop {
        if let Some(request) = server.try_request() {
            break request;
        }
        let now = fixture.fetch_status();
        if now.contains("failed") {
            panic!("worker failed: {now}");
        }
        if started.elapsed() > Duration::from_secs(10) {
            panic!("no worker request; status: {now}");
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    assert!(
        request.line.contains("GET /trimly-1.0.0.tar.gz"),
        "{}",
        request.line
    );
    server.respond(&request, &fixture.archive);
    fixture.wait_for_status("nothing is being fetched");
    let installed = fixture
        .home()
        .join(".local/share/monochromatic-dev/toolchain/trimly/1.0.0/trimly");
    assert!(installed.is_file(), "{}", installed.display());
    // The record goes first and its log and lock right after it, so the status can be silent before they are gone.
    let silent_since = Instant::now();
    while !fixture.fetch_files().is_empty() {
        assert!(
            silent_since.elapsed() < Duration::from_secs(10),
            "a finished fetch leaves no record files: {:?}",
            fixture.fetch_files()
        );
        std::thread::sleep(Duration::from_millis(25));
    }
    server.stop();
}

/// A refused connection leaves its cause in `fetch status`,
/// and the next install tries again instead of keeping the failed state.
#[test]
fn a_refused_connection_leaves_the_cause_and_the_next_install_tries_again() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let first = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(first.code, Some(0), "{}{}", first.stdout, first.stderr);
    let failed = fixture.wait_for_status("failed");
    assert!(failed.contains("trimly 1.0.0"), "{failed}");
    assert!(
        failed.to_lowercase().contains("refused"),
        "the cause is a refused connection: {failed}"
    );
    let mut server = TlsServer::start(&fixture);
    let second = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(second.code, Some(0), "{}{}", second.stdout, second.stderr);
    let request = server.request(Duration::from_secs(10));
    assert!(
        request.line.contains("GET /trimly-1.0.0.tar.gz"),
        "{}",
        request.line
    );
    server.respond(&request, &fixture.archive);
    fixture.wait_for_status("nothing is being fetched");
    server.stop();
}

/// A killed worker leaves a record whose next look starts a worker again.
#[test]
fn a_killed_worker_leaves_a_record_the_next_look_takes_up() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let mut server = TlsServer::start(&fixture);
    let result = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(result.code, Some(0), "{}{}", result.stdout, result.stderr);
    let _first_request = server.request(Duration::from_secs(10));
    fixture.wait_for_status("downloading");
    let pid = fixture.wait_for_worker_pid();
    kill_process(Pid::from_raw(pid as i32).expect("pid"), Signal::KILL).expect("kill the worker");
    let dead = Instant::now();
    loop {
        if !std::path::Path::new(&format!("/proc/{pid}")).exists() {
            break;
        }
        assert!(
            dead.elapsed() < Duration::from_secs(5),
            "worker stayed alive"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let ended = fixture.fetch_status();
    assert!(
        ended.contains("the worker ended before it was done"),
        "{ended}"
    );
    assert!(
        ended.contains("the next chromapm install tries again"),
        "{ended}"
    );
    let next = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(next.code, Some(0), "{}{}", next.stdout, next.stderr);
    let second_request = server.request(Duration::from_secs(10));
    assert!(
        second_request.line.contains("GET /trimly-1.0.0.tar.gz"),
        "{}",
        second_request.line
    );
    server.respond(&second_request, &fixture.archive);
    fixture.wait_for_status("nothing is being fetched");
    server.stop();
}

/// A worker that still holds its record and one that ended are told apart by `fetch status`.
/// Why:
/// A caller that waits for the work must know whether anything still runs,
/// and a failed or killed record stays after its worker ended while a running one holds the lock.
#[test]
fn fetch_status_names_a_running_worker_and_one_that_ended() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let mut server = TlsServer::start(&fixture);
    let result = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(result.code, Some(0), "{}{}", result.stdout, result.stderr);
    let _request = server.request(Duration::from_secs(10));
    let running = fixture.wait_for_status("downloading");
    assert!(
        running
            .lines()
            .any(|line| return line == "chromapm fetch: worker is running"),
        "the running worker is named: {running}"
    );
    let pid = fixture.wait_for_worker_pid();
    kill_process(Pid::from_raw(pid as i32).expect("pid"), Signal::KILL).expect("kill the worker");
    let ended_at = Instant::now();
    while Path::new(format!("/proc/{pid}").as_str()).exists() {
        assert!(
            ended_at.elapsed() < Duration::from_secs(5),
            "worker stayed alive"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let ended = fixture.fetch_status();
    assert!(
        ended
            .lines()
            .any(|line| return line == "chromapm fetch: no worker is running"),
        "the ended worker is named as not running: {ended}"
    );
    server.stop();
}

/// Two installs at once make one worker and one download.
#[test]
fn two_installs_at_once_make_one_download() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let mut server = TlsServer::start(&fixture);
    let (first, first_out, first_err) =
        fixture.spawn(&["install", "--frozen-lockfile", "--background"]);
    let (second, second_out, second_err) =
        fixture.spawn(&["install", "--frozen-lockfile", "--background"]);
    let first_result = fixture.wait(first, &first_out, &first_err, Duration::from_secs(15));
    let second_result = fixture.wait(second, &second_out, &second_err, Duration::from_secs(15));
    assert_eq!(
        first_result.code,
        Some(0),
        "{}{}",
        first_result.stdout,
        first_result.stderr
    );
    assert_eq!(
        second_result.code,
        Some(0),
        "{}{}",
        second_result.stdout,
        second_result.stderr
    );
    let request = server.request(Duration::from_secs(10));
    assert!(
        request.line.contains("GET /trimly-1.0.0.tar.gz"),
        "{}",
        request.line
    );
    server.respond(&request, &fixture.archive);
    fixture.wait_for_status("nothing is being fetched");
    let leftovers = server.requests_after_stop();
    assert!(
        leftovers.is_empty(),
        "a second worker requested {leftovers:?}"
    );
}

/// A background install runs no distribution package manager and prints its install line.
#[test]
fn a_background_install_never_runs_the_distribution_package_manager() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let calls = fixture.calls();
    for program in ["sudo", "pkexec"] {
        fixture.stand_in(
            program,
            &format!(
                "printf '%s %s\\n' \"{program} $*\" \"$PPID\" >> '{}'\nexit 1",
                calls.display()
            ),
        );
    }
    fixture.set_plan_and_lock(
        r#"{
  "schemaVersion": 1,
  "tools": {
    "blocked": {
      "request": "github:example/blocked@1.2.3",
      "route": "archive",
      "bins": ["blocked"],
      "options": {"systemPackage": "blocked-package"}
    }
  }
}
"#,
        r#"{
  "schemaVersion": 1,
  "generatedFrom": "chromapm.plan.jsonc",
  "tools": {
    "blocked": {
      "request": "github:example/blocked@1.2.3",
      "version": "1.2.3",
      "route": "archive",
      "bins": ["blocked"],
      "env": {},
      "options": {"systemPackage": "blocked-package"},
      "artifacts": {"linux-x64": {"url": "https://127.0.0.1:9/blocked.tar.gz", "sha256": "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791"}}
    }
  }
}
"#,
    );
    let result = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(result.code, Some(0), "{}{}", result.stdout, result.stderr);
    let text = format!("{}{}", result.stdout, result.stderr);
    assert!(
        text.contains("install the distribution package blocked-package"),
        "{text}"
    );
    assert!(text.contains("by running: sudo "), "{text}");
    assert!(
        !calls.exists() || fs::read_to_string(&calls).expect("read calls").is_empty(),
        "no package manager ran: {}",
        fs::read_to_string(&calls).unwrap_or_default()
    );
}

/// A missing component belongs to the worker,
/// not to the calling command.
#[test]
fn a_background_install_leaves_a_missing_component_to_the_worker() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let calls = fixture.calls();
    let installed = fixture.directory.path().join("rustup-installed");
    fixture.stand_in(
        "rustup",
        &format!(
            "printf '%s %s\\n' \"$*\" \"$PPID\" >> '{}'
if [ \"$1\" = \"component\" ] && [ \"$2\" = \"add\" ]; then
  printf 'clippy\\n' >> '{}'
fi
if [ \"$1\" = \"component\" ] && [ \"$2\" = \"list\" ]; then
  if [ -f '{}' ]; then cat '{}'; fi
fi
exit 0",
            calls.display(),
            installed.display(),
            installed.display(),
            installed.display()
        ),
    );
    fixture.set_plan_and_lock(
        r#"{
  "schemaVersion": 1,
  "tools": {
    "rust-tools": {
      "request": "rust@nightly",
      "route": "rustup-components",
      "packageId": "nightly-2026-10-30",
      "options": {"rustComponents": ["clippy"]}
    }
  }
}
"#,
        r#"{
  "schemaVersion": 1,
  "generatedFrom": "chromapm.plan.jsonc",
  "tools": {
    "rust-tools": {
      "request": "rust@nightly",
      "version": "nightly-2026-10-30",
      "route": "rustup-components",
      "packageId": "nightly-2026-10-30",
      "env": {},
      "options": {"rustComponents": ["clippy"]},
      "artifacts": {}
    }
  }
}
"#,
    );
    let result = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(result.code, Some(0), "{}{}", result.stdout, result.stderr);
    assert!(
        result.stdout.contains("fetching rust-tools"),
        "{}",
        result.stdout
    );
    fixture.wait_for_status("nothing is being fetched");
    let text = fs::read_to_string(&calls).unwrap_or_default();
    let parent = result.pid.to_string();
    let added: Vec<&str> = text
        .lines()
        .filter(|line| return line.starts_with("component add clippy"))
        .collect();
    assert!(!added.is_empty(), "the worker added the component: {text}");
    for line in added {
        assert!(
            !line.ends_with(&format!(" {parent}")),
            "the calling command added the component: {line}"
        );
    }
}

/// A launcher whose tool is downloading prints one line naming the tool and its version on standard error,
/// waits without touching standard output,
/// then runs the tool with its standard input,
/// arguments,
/// environment and exit status.
#[test]
fn a_launcher_waits_for_the_download_then_runs_the_tool() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let mut server = TlsServer::start(&fixture);
    let install = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(
        install.code,
        Some(0),
        "{}{}",
        install.stdout,
        install.stderr
    );
    let request = server.request(Duration::from_secs(10));
    let launcher = fixture.make_launcher();
    let (mut child, out, err, mut stdin) =
        fixture.spawn_launcher(&launcher, &["alpha beta", "--flag"], &[("TOOL_EXIT", "7")]);
    stdin.write_all(b"from-stdin\n").expect("write tool stdin");
    drop(stdin);
    let waiting =
        fixture.wait_for_launcher_error(&mut child, &err, "1.0.0", Duration::from_secs(5));
    assert_eq!(
        waiting.lines().count(),
        1,
        "one line while the download runs: {waiting}"
    );
    assert!(
        waiting.contains("trimly") && waiting.contains("1.0.0"),
        "the line names the tool and its version: {waiting}"
    );
    assert_eq!(
        fs::read_to_string(&out).unwrap_or_default(),
        "",
        "nothing is written on standard output while waiting"
    );
    assert!(
        child.try_wait().expect("poll launcher").is_none(),
        "the launcher waits for the download"
    );
    server.respond(&request, &fixture.archive);
    let result = fixture.wait(child, &out, &err, Duration::from_secs(15));
    assert_eq!(result.code, Some(7), "{}", result.stderr);
    assert_eq!(
        result.stdout, "trimly[alpha beta][--flag]\nenv:passed\nfrom-stdin\n",
        "the tool's own standard output"
    );
    let launcher_lines: Vec<&str> = result
        .stderr
        .lines()
        .filter(|line| return line.starts_with("chromapm:"))
        .collect();
    assert_eq!(
        launcher_lines.len(),
        1,
        "the launcher prints one line: {}",
        result.stderr
    );
    assert!(
        launcher_lines[0].contains("trimly") && launcher_lines[0].contains("1.0.0"),
        "{}",
        launcher_lines[0]
    );
    assert!(
        result.stderr.contains("err-from-tool"),
        "the tool's own standard error: {}",
        result.stderr
    );
    server.stop();
}

/// A launcher whose download failed ends with the recorded cause and runs nothing.
#[test]
fn a_launcher_ends_with_the_cause_when_the_download_failed() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let install = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(
        install.code,
        Some(0),
        "{}{}",
        install.stdout,
        install.stderr
    );
    let failed = fixture.wait_for_status("failed");
    assert!(failed.to_lowercase().contains("refused"), "{failed}");
    let launcher = fixture.make_launcher();
    let (child, out, err, stdin) = fixture.spawn_launcher(&launcher, &[], &[]);
    drop(stdin);
    let result = fixture.wait(child, &out, &err, Duration::from_secs(10));
    assert_eq!(
        result.code,
        Some(NOT_FOUND_EXIT_CODE),
        "{}{}",
        result.stdout,
        result.stderr
    );
    assert_eq!(result.stdout, "", "the tool did not run");
    assert!(
        result.stderr.contains("trimly") && result.stderr.contains("1.0.0"),
        "the failure names the tool and its version: {}",
        result.stderr
    );
    assert!(
        result.stderr.to_lowercase().contains("refused"),
        "the failure carries the recorded cause: {}",
        result.stderr
    );
    assert!(
        !result.stderr.contains("err-from-tool"),
        "the tool did not run: {}",
        result.stderr
    );
}

/// A launcher whose worker died starts the install itself,
/// waits for the download,
/// then runs the tool.
#[test]
fn a_launcher_installs_the_tool_itself_when_the_worker_died() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let mut server = TlsServer::start(&fixture);
    let install = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(
        install.code,
        Some(0),
        "{}{}",
        install.stdout,
        install.stderr
    );
    let _first_request = server.request(Duration::from_secs(10));
    fixture.wait_for_status("downloading");
    let pid = fixture.wait_for_worker_pid();
    kill_process(Pid::from_raw(pid as i32).expect("pid"), Signal::KILL).expect("kill the worker");
    let dead = Instant::now();
    loop {
        if !Path::new(&format!("/proc/{pid}")).exists() {
            break;
        }
        assert!(
            dead.elapsed() < Duration::from_secs(5),
            "worker stayed alive"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let launcher = fixture.make_launcher();
    let (mut child, out, err, stdin) = fixture.spawn_launcher(&launcher, &[], &[]);
    drop(stdin);
    let waiting =
        fixture.wait_for_launcher_error(&mut child, &err, "1.0.0", Duration::from_secs(5));
    assert!(
        waiting.contains("trimly") && waiting.contains("1.0.0"),
        "{waiting}"
    );
    let second_request = server.request(Duration::from_secs(10));
    assert!(
        second_request.line.contains("GET /trimly-1.0.0.tar.gz"),
        "{}",
        second_request.line
    );
    server.respond(&second_request, &fixture.archive);
    let result = fixture.wait(child, &out, &err, Duration::from_secs(15));
    assert_eq!(result.code, Some(0), "{}", result.stderr);
    assert!(
        result.stdout.contains("trimly"),
        "the tool ran after the download: {}",
        result.stdout
    );
    server.stop();
}

/// Several calls of one tool at once wait for one download and all run.
#[test]
fn several_launchers_wait_for_one_download_and_all_run() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let mut server = TlsServer::start(&fixture);
    let install = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(
        install.code,
        Some(0),
        "{}{}",
        install.stdout,
        install.stderr
    );
    let request = server.request(Duration::from_secs(10));
    let launcher = fixture.make_launcher();
    let (mut first, first_out, first_err, first_stdin) =
        fixture.spawn_launcher(&launcher, &[], &[]);
    let (mut second, second_out, second_err, second_stdin) =
        fixture.spawn_launcher(&launcher, &[], &[]);
    drop(first_stdin);
    drop(second_stdin);
    fixture.wait_for_launcher_error(&mut first, &first_err, "1.0.0", Duration::from_secs(5));
    fixture.wait_for_launcher_error(&mut second, &second_err, "1.0.0", Duration::from_secs(5));
    server.respond(&request, &fixture.archive);
    let first_result = fixture.wait(first, &first_out, &first_err, Duration::from_secs(15));
    let second_result = fixture.wait(second, &second_out, &second_err, Duration::from_secs(15));
    assert_eq!(first_result.code, Some(0), "{}", first_result.stderr);
    assert_eq!(second_result.code, Some(0), "{}", second_result.stderr);
    assert!(
        first_result.stdout.contains("trimly"),
        "{}",
        first_result.stdout
    );
    assert!(
        second_result.stdout.contains("trimly"),
        "{}",
        second_result.stdout
    );
    let leftovers = server.requests_after_stop();
    assert!(
        leftovers.is_empty(),
        "a second worker requested {leftovers:?}"
    );
}

/// Ctrl-C while waiting ends the call and leaves the download going.
#[test]
fn ctrl_c_while_waiting_ends_the_call_and_leaves_the_download_going() {
    let port = free_port();
    let fixture = Fixture::new(port);
    let mut server = TlsServer::start(&fixture);
    let install = fixture.run(
        &["install", "--frozen-lockfile", "--background"],
        Duration::from_secs(15),
    );
    assert_eq!(
        install.code,
        Some(0),
        "{}{}",
        install.stdout,
        install.stderr
    );
    let request = server.request(Duration::from_secs(10));
    let launcher = fixture.make_launcher();
    let (mut child, _out, err, stdin) = fixture.spawn_launcher(&launcher, &[], &[]);
    drop(stdin);
    let waiting =
        fixture.wait_for_launcher_error(&mut child, &err, "1.0.0", Duration::from_secs(5));
    assert_eq!(
        waiting.lines().count(),
        1,
        "one line while the download runs: {waiting}"
    );
    assert!(
        !waiting.contains("not starting"),
        "the launcher waits instead of reporting the program missing: {waiting}"
    );
    assert!(
        child.try_wait().expect("poll launcher").is_none(),
        "the launcher waits for the download"
    );
    kill_process(Pid::from_raw(child.id() as i32).expect("pid"), Signal::INT)
        .expect("send Ctrl-C to the launcher");
    let started = Instant::now();
    loop {
        if let Some(status) = child.try_wait().expect("poll launcher") {
            assert!(!status.success(), "the call ended: {status:?}");
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "Ctrl-C did not end the launcher"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    server.respond(&request, &fixture.archive);
    fixture.wait_for_status("nothing is being fetched");
    assert!(
        fixture.installed_program().is_file(),
        "the download went on and installed the tool"
    );
    server.stop();
}
