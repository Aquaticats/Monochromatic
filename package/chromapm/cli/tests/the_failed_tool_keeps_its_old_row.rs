//! What:
//! End-to-end controls of the two `install` options that hold back only the tools that failed:
//! `--failed-tools-keep-their-rows-of <old lock file>` and `--write-failed-tools <json file>`.
//! Why:
//! The daily update moves several rows of the machine-global lock at once,
//! and an install of one of them that cannot be installed must put back that one row
//! while every other row stays new,
//! or the whole set goes back (issue 7393).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const result = runChromapm(['install', '--failed-tools-keep-their-rows-of', oldLock, '--write-failed-tools', report]);
//! expect(result.status).toBe(0);
//! ```

use monochromatic_empty_home as _;

/// Imports what this test uses from `std::fs`.
use std::fs;
/// Imports the read and write traits the local TLS server uses on its connection.
use std::io::{
    Read,
    Write,
};
/// Imports the symbolic-link call the published archive fixture uses for `current`.
use std::os::unix::fs::symlink;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the process types the controls start commands with.
use std::process::{
    Command,
    Output,
};
/// Imports the shared flag and thread handle of the local TLS server.
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Imports the TLS server's worker thread.
use std::thread::JoinHandle;
/// Imports the short wait the TLS server sleeps between polls.
use std::time::Duration;

/// Imports the archive marker writer the published archive fixture uses.
use chromapm::toolchain::archive_staging::write_complete_marker;
/// Imports the digest function the fixture signs archive rows with.
use chromapm::toolchain::hash::sha256_hex;
/// Imports the lock reader,
/// renderer and digest the fixture and the checks use.
use chromapm::toolchain::lock::{
    Lock,
    lock_digest,
    parse_lock,
    render_lock,
};
/// Imports the scope kind the lock is read in.
use chromapm::toolchain::scope::ScopeKind;
/// Imports the plan and lock file names and the exposure folder's relative path.
use chromapm::toolchain::scope::{
    EXPOSURE_DIR_RELATIVE,
    LOCK_FILE_NAME,
    PLAN_FILE_NAME,
};
/// Imports the programs record name the fixture writes.
use chromapm::toolchain::the_programs_a_finished_install_recorded::PROGRAMS_RECORD;

/// Imports the child-process program writer,
/// so a program the test starts is not held open for writing here.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

use through_a_child_process::write_program;

/// The variable that names the process table a test-seamed build reads.
const A_TABLE_A_CONTROL_NAMES: &str = "CHROMAPM_TEST_PROCESS_TABLE";

/// The name of the request GitHub fixture tools use.
const A_TEST_REQUEST: &str = "github:example/";

/// The sha256 a fixture lock uses for rows no download reaches.
const AN_UNCALLED_SHA256: &str = "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791";

/// One disposable checkout,
/// home and process table.
struct Tree {
    /// Keeps the whole fixture alive until the test ends.
    directory: tempfile::TempDir,
    /// The disposable home.
    home: PathBuf,
    /// The checkout holding the plan and lock.
    work: PathBuf,
    /// The empty process table a test-seamed run reads.
    table: PathBuf,
}

impl Tree {
    /// Makes a fixture tree with its folders.
    fn new() -> Tree {
        let directory =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make the fixture root");
        let home: PathBuf = directory.path().join("home");
        let work: PathBuf = directory.path().join("work");
        let table: PathBuf = directory.path().join("process-table");
        fs::create_dir_all(&home).expect("make the home");
        fs::create_dir_all(&work).expect("make the worktree");
        fs::create_dir_all(&table).expect("make the process table folder");
        return Tree {
            directory,
            home,
            work,
            table,
        };
    }

    /// The toolchain root under the fixture's home.
    fn toolchain_root(&self) -> PathBuf {
        return self
            .home
            .join(".local")
            .join("share")
            .join("monochromatic-dev")
            .join("toolchain");
    }

    /// Writes `plan` as the checkout's plan.
    fn write_plan(
        &self,
        plan: &str,
    ) {
        fs::write(self.work.join(PLAN_FILE_NAME), plan).expect("write the plan");
    }

    /// Signs and writes `rows` as a lock at `path`.
    fn write_lock(
        &self,
        path: &Path,
        rows: &[String],
    ) {
        let body: String = format!(
            r#"{{
  "schemaVersion": 1,
  "generatedFrom": "chromapm.plan.jsonc",
  "tools": {{
    {}
  }}
}}
"#,
            rows.join(",\n    ")
        );
        let parsed = parse_lock(ScopeKind::Repo, &body, "the fixture lock")
            .expect("the fixture lock parses");
        fs::write(path, render_lock(&parsed.lock)).expect("write the signed lock");
    }

    /// Runs the built binary in the fixture's checkout.
    fn run(
        &self,
        certificate: Option<&Path>,
        arguments: &[&str],
    ) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_chromapm"));
        command
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", "/usr/bin:/bin")
            .env(A_TABLE_A_CONTROL_NAMES, &self.table)
            .current_dir(&self.work)
            .args(arguments);
        if let Some(ca) = certificate {
            command.env("SSL_CERT_FILE", ca);
        }
        return command.output().expect("run chromapm");
    }

    /// Plants a finished third-party archive version under the toolchain root.
    fn plant_third_party_version(
        &self,
        id: &str,
        version: &str,
        bin: &str,
    ) {
        let version_dir: PathBuf = self.toolchain_root().join(id).join(version);
        write_program(
            &version_dir.join("bin").join(bin),
            format!("#!/bin/sh\necho '{bin} {version}'\n").as_bytes(),
        );
        fs::write(version_dir.join(PROGRAMS_RECORD), format!("{bin}\n"))
            .expect("write the programs record");
    }

    /// Plants a finished published archive version and its `current` link.
    fn plant_published_version(
        &self,
        id: &str,
        version: &str,
        bin: &str,
    ) {
        self.plant_third_party_version(id, version, bin);
        let version_dir: PathBuf = self.toolchain_root().join(id).join(version);
        write_complete_marker(&version_dir, id, version, AN_UNCALLED_SHA256)
            .expect("write the completion marker");
        symlink(version, self.toolchain_root().join(id).join("current"))
            .expect("point current at the planted version");
    }

    /// The exposure link of `bin` in this checkout.
    fn exposed(&self,
        bin: &str,
    ) -> PathBuf {
        return self.work.join(EXPOSURE_DIR_RELATIVE).join(bin);
    }
}

/// One archive plan entry.
fn plan_entry(
    id: &str,
    request: &str,
    bin: &str,
    options: &str,
) -> String {
    let mut entry: String = format!(
        r#""{id}": {{
      "request": "{request}",
      "route": "archive",
      "bins": ["{bin}"]"#,
    );
    if !options.is_empty() {
        entry.push_str(&format!(",\n      \"options\": {options}"));
    }
    entry.push_str("\n    }");
    return entry;
}

/// A plan made of the entries.
fn plan_text(entries: &[String]) -> String {
    return format!(
        r#"{{
  "schemaVersion": 1,
  "tools": {{
    {}
  }}
}}
"#,
        entries.join(",\n    ")
    );
}

/// One archive lock row.
fn lock_row(
    id: &str,
    request: &str,
    version: &str,
    bin: &str,
    options: &str,
    url: &str,
    sha256: &str,
) -> String {
    let options_text: &str = if options.is_empty() {
        "{}"
    } else {
        options
    };
    return format!(
        r#""{id}": {{
      "request": "{request}",
      "version": "{version}",
      "route": "archive",
      "bins": ["{bin}"],
      "env": {{}},
      "options": {options_text},
      "artifacts": {{
        "linux-x64": {{ "url": "{url}", "sha256": "{sha256}" }}
      }}
    }}"#,
    );
}

/// The request text of a third-party fixture tool.
fn test_request(id: &str) -> String {
    return format!("{A_TEST_REQUEST}{id}@latest");
}

/// Picks a localhost port with nothing listening.
fn a_closed_port() -> u16 {
    let listener =
        std::net::TcpListener::bind(("127.0.0.1", 0)).expect("bind an unused localhost port");
    return listener.local_addr().expect("local address").port();
}

/// Writes a tar.gz holding one executable program named `bin` under `source`,
/// and answers its bytes.
fn archive_with_program(
    directory: &Path,
    label: &str,
    bin: &str,
    program: &str,
) -> Vec<u8> {
    let source: PathBuf = directory.join(format!("source-{label}"));
    write_program(&source.join(bin), program.as_bytes());
    let archive: PathBuf = directory.join(format!("{label}.tar.gz"));
    let status = Command::new("tar")
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .args([
            "--create",
            "--gzip",
            "--file",
            archive.to_str().expect("archive path"),
            "--directory",
            source.to_str().expect("source path"),
            bin,
        ])
        .status()
        .expect("start tar");
    assert!(status.success(), "tar made the archive for {label}");
    return fs::read(&archive).expect("read the archive");
}

/// Writes a tar.gz holding one file that is not `bin`,
/// and answers its bytes.
fn archive_without_program(
    directory: &Path,
    label: &str,
) -> Vec<u8> {
    let source: PathBuf = directory.join(format!("source-{label}"));
    fs::create_dir_all(&source).expect("make the archive source folder");
    fs::write(source.join("readme.txt"), "no program here\n").expect("write the other file");
    let archive: PathBuf = directory.join(format!("{label}.tar.gz"));
    let status = Command::new("tar")
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .args([
            "--create",
            "--gzip",
            "--file",
            archive.to_str().expect("archive path"),
            "--directory",
            source.to_str().expect("source path"),
            "readme.txt",
        ])
        .status()
        .expect("start tar");
    assert!(status.success(), "tar made the archive for {label}");
    return fs::read(&archive).expect("read the archive");
}

/// The test certificate authority and leaf certificate the local TLS server and the client use.
struct Certificate {
    /// The certificate authority the client trusts through `SSL_CERT_FILE`.
    ca: PathBuf,
    /// The server's certificate.
    cert: PathBuf,
    /// The server's private key.
    key: PathBuf,
}

impl Certificate {
    /// Makes the authority and the leaf for `127.0.0.1` in `directory`.
    fn make(
        directory: &Path,
        home: &Path,
    ) -> Certificate {
        let ca: PathBuf = directory.join("ca.pem");
        let ca_key: PathBuf = directory.join("ca-key.pem");
        let cert: PathBuf = directory.join("cert.pem");
        let key: PathBuf = directory.join("key.pem");
        let run_openssl = |arguments: &[&str]| {
            let status = Command::new("openssl")
                .env_clear()
                .env("PATH", "/usr/bin:/bin")
                .env("HOME", home)
                .args(arguments)
                .status()
                .expect("start openssl");
            assert!(status.success(), "openssl {arguments:?}");
        };
        run_openssl(&[
            "req",
            "-x509",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-keyout",
            ca_key.to_str().expect("ca key path"),
            "-out",
            ca.to_str().expect("ca cert path"),
            "-days",
            "1",
            "-subj",
            "/CN=chromapm-failed-tools-test-ca",
            "-addext",
            "basicConstraints=critical,CA:TRUE",
            "-addext",
            "keyUsage=critical,keyCertSign,cRLSign",
        ]);
        let extension: PathBuf = directory.join("leaf.ext");
        fs::write(
            &extension,
            "subjectAltName=IP:127.0.0.1,DNS:localhost\n\
             basicConstraints=critical,CA:FALSE\n\
             keyUsage=digitalSignature,keyEncipherment\n\
             extendedKeyUsage=serverAuth\n",
        )
        .expect("write leaf extensions");
        let request: PathBuf = directory.join("leaf.csr");
        run_openssl(&[
            "req",
            "-newkey",
            "rsa:2048",
            "-nodes",
            "-keyout",
            key.to_str().expect("key path"),
            "-out",
            request.to_str().expect("leaf request path"),
            "-subj",
            "/CN=localhost",
        ]);
        run_openssl(&[
            "x509",
            "-req",
            "-in",
            request.to_str().expect("leaf request path"),
            "-CA",
            ca.to_str().expect("ca cert path"),
            "-CAkey",
            ca_key.to_str().expect("ca key path"),
            "-CAcreateserial",
            "-out",
            cert.to_str().expect("cert path"),
            "-days",
            "1",
            "-extfile",
            extension.to_str().expect("leaf extension path"),
        ]);
        return Certificate {
            ca,
            cert,
            key,
        };
    }
}

/// A local TLS server answering one archive body per request path.
struct ArchiveServer {
    /// The localhost port it listens on.
    port: u16,
    /// Set when the server should stop.
    stop: Arc<AtomicBool>,
    /// The thread that accepts connections.
    thread: Option<JoinHandle<()>>,
}

impl ArchiveServer {
    /// Starts the server on an ephemeral localhost port,
    /// serving each `(path, body)` pair.
    fn start(
        certificate: &Certificate,
        routes: Vec<(String, Vec<u8>)>,
    ) -> ArchiveServer {
        use rustls::pki_types::pem::PemObject as _;
        let certificate_bytes: Vec<u8> = fs::read(&certificate.cert).expect("read certificate");
        let key_bytes: Vec<u8> = fs::read(&certificate.key).expect("read key");
        let chain: Vec<rustls::pki_types::CertificateDer<'static>> =
            rustls::pki_types::CertificateDer::pem_slice_iter(certificate_bytes.as_slice())
                .collect::<Result<_, _>>()
                .expect("the certificate");
        let private: rustls::pki_types::PrivateKeyDer<'static> =
            rustls::pki_types::PrivateKeyDer::from_pem_slice(key_bytes.as_slice())
                .expect("the key");
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let config = Arc::new(
            rustls::ServerConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .expect("protocol versions")
                .with_no_client_auth()
                .with_single_cert(chain, private)
                .expect("the server certificate"),
        );
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0))
            .expect("bind the local TLS server");
        let port: u16 = listener.local_addr().expect("local address").port();
        listener
            .set_nonblocking(true)
            .expect("make the listener poll");
        let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let stop_asked: Arc<AtomicBool> = Arc::clone(&stop);
        let served: Arc<Vec<(String, Vec<u8>)>> = Arc::new(routes);
        let thread = std::thread::spawn(move || {
            while !stop_asked.load(Ordering::Relaxed) {
                let accepted = listener.accept();
                let (mut tcp, _) = match accepted {
                    Ok(pair) => pair,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    Err(_) => break,
                };
                let _ = tcp.set_read_timeout(Some(Duration::from_secs(5)));
                let Ok(mut session) = rustls::ServerConnection::new(Arc::clone(&config)) else {
                    continue;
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
                let path: String = text
                    .lines()
                    .find(|line| return line.starts_with("GET "))
                    .and_then(|line| return line.split_whitespace().nth(1))
                    .map(|word| return word.trim_start_matches('/').to_string())
                    .unwrap_or_default();
                let found: Option<&Vec<u8>> = served
                    .iter()
                    .find(|(route, _)| return route.as_str() == path.as_str())
                    .map(|(_, body)| return body);
                let response: Vec<u8> = match found {
                    Some(body) => {
                        let header: String = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        );
                        let mut bytes: Vec<u8> = header.into_bytes();
                        bytes.extend_from_slice(body);
                        bytes
                    }
                    None => b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .to_vec(),
                };
                let _ = stream.write_all(&response);
                let _ = stream.flush();
            }
        });
        return ArchiveServer {
            port,
            stop,
            thread: Some(thread),
        };
    }

    /// Stops the server and waits for its thread.
    fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for ArchiveServer {
    /// Stops the server if a test ended early.
    fn drop(&mut self) {
        self.stop();
    }
}

/// Reads the lock at `path` and checks its digest.
fn read_and_check_lock(path: &Path) -> Lock {
    let text: String = fs::read_to_string(path).expect("read the lock");
    let parsed = parse_lock(ScopeKind::Repo, &text, "the fixture lock").expect("the lock parses");
    let document: serde_json::Value =
        serde_json::from_str(&text).expect("the lock is JSON");
    assert_eq!(
        document.get("digest").and_then(serde_json::Value::as_str),
        Some(lock_digest(&parsed.lock).as_str()),
        "the lock's digest matches its contents"
    );
    return parsed.lock;
}

/// The failed tool ids and reasons in the JSON file at `path`.
fn read_failed_report(path: &Path) -> Vec<(String, String)> {
    let text: String = fs::read_to_string(path).expect("read the failed-tools file");
    let value: serde_json::Value = serde_json::from_str(&text).expect("the file is JSON");
    let entries = value
        .get("failed")
        .and_then(serde_json::Value::as_array)
        .expect("the file holds a failed list");
    let mut failures: Vec<(String, String)> = Vec::new();
    for entry in entries {
        failures.push((
            entry
                .get("id")
                .and_then(serde_json::Value::as_str)
                .expect("a failed entry holds an id")
                .to_string(),
            entry
                .get("reason")
                .and_then(serde_json::Value::as_str)
                .expect("a failed entry holds a reason")
                .to_string(),
        ));
    }
    return failures;
}

/// The text of a command's two streams for a failure message.
fn combined(output: &Output) -> String {
    return format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Four tools move to new rows of which three install and one cannot:
/// the lock keeps three new rows and the old row of the failed tool,
/// every tool accepted by a frozen install and by `list`,
/// the failed tool's old version still runs by its name,
/// the status is 0 and the failed-tools file names it.
#[test]
fn four_tools_of_which_one_cannot_be_installed_keep_only_the_failed_old_row() {
    let tree = Tree::new();
    let ids: [&str; 4] = ["alpha", "beta", "gamma", "delta"];
    let entries: Vec<String> = ids
        .iter()
        .map(|id| return plan_entry(id, &test_request(id), id, ""))
        .collect();
    tree.write_plan(&plan_text(&entries));
    let old_rows: Vec<String> = ids
        .iter()
        .map(|id| {
            return lock_row(
                id,
                &test_request(id),
                "1.0.0",
                id,
                "",
                &format!("https://127.0.0.1:9/old-{id}.tar.gz"),
                AN_UNCALLED_SHA256,
            );
        })
        .collect();
    let old_lock: PathBuf = tree.directory.path().join("old-lock.json");
    tree.write_lock(&old_lock, &old_rows);
    tree.write_lock(&tree.work.join(LOCK_FILE_NAME), &old_rows);
    for id in ids {
        tree.plant_third_party_version(id, "1.0.0", id);
    }
    let first = tree.run(None, &["install", "--frozen-lockfile"]);
    assert_eq!(first.status.code(), Some(0), "{}", combined(&first));

    let certificate: Certificate = Certificate::make(tree.directory.path(), &tree.home);
    let mut routes: Vec<(String, Vec<u8>)> = Vec::new();
    let mut digests: Vec<(String, String)> = Vec::new();
    for id in ["alpha", "beta", "gamma"] {
        let route: String = format!("{id}-2.0.0.tar.gz");
        let body: Vec<u8> = archive_with_program(
            tree.directory.path(),
            &format!("{id}-2.0.0"),
            id,
            &format!("#!/bin/sh\necho '{id} 2.0.0'\n"),
        );
        digests.push((route.clone(), sha256_hex(&body)));
        routes.push((route, body));
    }
    let mut server: ArchiveServer = ArchiveServer::start(&certificate, routes);
    let closed_port: u16 = a_closed_port();
    let new_rows: Vec<String> = ids
        .iter()
        .map(|id| {
            let url: String = if *id == "delta" {
                format!("https://127.0.0.1:{closed_port}/delta-2.0.0.tar.gz")
            } else {
                format!("https://127.0.0.1:{}/{id}-2.0.0.tar.gz", server.port)
            };
            let digest: String = if *id == "delta" {
                sha256_hex(b"the delta archive is never downloaded")
            } else {
                digests
                    .iter()
                    .find(|(route, _)| return route == &format!("{id}-2.0.0.tar.gz"))
                    .map(|(_, digest)| return digest.clone())
                    .expect("the route was built above")
            };
            return lock_row(id, &test_request(id), "2.0.0", id, "", &url, &digest);
        })
        .collect();
    tree.write_lock(&tree.work.join(LOCK_FILE_NAME), &new_rows);
    let failed_file: PathBuf = tree.directory.path().join("failed-tools.json");
    let old_word: &str = old_lock.to_str().expect("old lock path");
    let failed_word: &str = failed_file.to_str().expect("failed tools path");
    let run = tree.run(
        Some(&certificate.ca),
        &[
            "install",
            "--failed-tools-keep-their-rows-of",
            old_word,
            "--write-failed-tools",
            failed_word,
        ],
    );
    server.stop();
    assert_eq!(run.status.code(), Some(0), "{}", combined(&run));
    let said: String = combined(&run);
    assert!(
        !said.contains("\"failed\""),
        "the JSON is not printed among the report's words: {said}"
    );

    let failures: Vec<(String, String)> = read_failed_report(&failed_file);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_eq!(failures[0].0, "delta", "{failures:?}");
    assert!(!failures[0].1.is_empty(), "the reason is named");

    let restored: Lock = read_and_check_lock(&tree.work.join(LOCK_FILE_NAME));
    let before: Lock = read_and_check_lock(&old_lock);
    for id in ["alpha", "beta", "gamma"] {
        assert_eq!(
            restored.tool(id).expect("a kept tool row").version,
            "2.0.0",
            "{id} keeps its new row"
        );
    }
    assert_eq!(
        restored.tool("delta"),
        before.tool("delta"),
        "the failed tool has the row the old lock held"
    );

    let old_program = tree.exposed("delta");
    let started = Command::new(&old_program)
        .env_clear()
        .env("HOME", &tree.home)
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("start the failed tool's old program by its name");
    assert_eq!(started.status.code(), Some(0), "{}", combined(&started));
    assert_eq!(
        String::from_utf8_lossy(&started.stdout).trim(),
        "delta 1.0.0",
        "the old version of the failed tool still starts by its name"
    );

    let frozen = tree.run(Some(&certificate.ca), &["install", "--frozen-lockfile"]);
    assert_eq!(frozen.status.code(), Some(0), "{}", combined(&frozen));
    let listed = tree.run(Some(&certificate.ca), &["list"]);
    assert_eq!(listed.status.code(), Some(0), "{}", combined(&listed));
}

/// A published archive whose new archive holds no declared program cannot be installed:
/// the old row comes back,
/// the old version still starts by its name,
/// and the file names why.
#[test]
fn a_published_archive_without_its_program_keeps_its_old_row() {
    let tree = Tree::new();
    let id: &str = "monotool";
    let request: &str = "github:Aquaticats/Monochromatic@latest";
    let options: &str = r#"{ "tagPrefix": "monochromatic-" }"#;
    tree.write_plan(&plan_text(&[plan_entry(id, request, id, options)]));
    let old_rows: Vec<String> = vec![lock_row(
        id,
        request,
        "1.0.0",
        id,
        options,
        "https://127.0.0.1:9/old-monotool.tar.gz",
        AN_UNCALLED_SHA256,
    )];
    let old_lock: PathBuf = tree.directory.path().join("old-lock.json");
    tree.write_lock(&old_lock, &old_rows);
    tree.write_lock(&tree.work.join(LOCK_FILE_NAME), &old_rows);
    tree.plant_published_version(id, "1.0.0", id);
    let first = tree.run(None, &["install", "--frozen-lockfile"]);
    assert_eq!(first.status.code(), Some(0), "{}", combined(&first));

    let certificate: Certificate = Certificate::make(tree.directory.path(), &tree.home);
    let body: Vec<u8> = archive_without_program(tree.directory.path(), "monotool-2.0.0");
    let digest: String = sha256_hex(&body);
    let mut server = ArchiveServer::start(
        &certificate,
        vec![("monotool-2.0.0.tar.gz".to_string(), body)],
    );
    let new_rows: Vec<String> = vec![lock_row(
        id,
        request,
        "2.0.0",
        id,
        options,
        &format!("https://127.0.0.1:{}/monotool-2.0.0.tar.gz", server.port),
        &digest,
    )];
    tree.write_lock(&tree.work.join(LOCK_FILE_NAME), &new_rows);
    let failed_file: PathBuf = tree.directory.path().join("failed-tools.json");
    let run = tree.run(
        Some(&certificate.ca),
        &[
            "install",
            "--failed-tools-keep-their-rows-of",
            old_lock.to_str().expect("old lock path"),
            "--write-failed-tools",
            failed_file.to_str().expect("failed tools path"),
        ],
    );
    server.stop();
    assert_eq!(run.status.code(), Some(0), "{}", combined(&run));
    let failures: Vec<(String, String)> = read_failed_report(&failed_file);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_eq!(failures[0].0, id, "{failures:?}");
    assert!(
        failures[0].1.contains("holds no executable file named"),
        "the reason is the archive's own: {}",
        failures[0].1
    );
    let restored: Lock = read_and_check_lock(&tree.work.join(LOCK_FILE_NAME));
    assert_eq!(
        restored.tool(id).expect("the tool row").version,
        "1.0.0",
        "the old row came back"
    );
    let started = Command::new(tree.exposed(id))
        .env_clear()
        .env("HOME", &tree.home)
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("start the old published archive by its name");
    assert_eq!(started.status.code(), Some(0), "{}", combined(&started));
    assert_eq!(
        String::from_utf8_lossy(&started.stdout).trim(),
        "monotool 1.0.0"
    );
}

/// A failed tool the old lock never named loses its row and the rest of the lock stays new.
#[test]
fn a_failed_tool_the_old_lock_never_named_loses_its_row() {
    let tree = Tree::new();
    let entries: Vec<String> = ["alpha", "newbie"]
        .iter()
        .map(|id| return plan_entry(id, &test_request(id), id, ""))
        .collect();
    tree.write_plan(&plan_text(&entries));
    let old_rows: Vec<String> = vec![lock_row(
        "alpha",
        &test_request("alpha"),
        "1.0.0",
        "alpha",
        "",
        "https://127.0.0.1:9/old-alpha.tar.gz",
        AN_UNCALLED_SHA256,
    )];
    let old_lock: PathBuf = tree.directory.path().join("old-lock.json");
    tree.write_lock(&old_lock, &old_rows);

    let certificate: Certificate = Certificate::make(tree.directory.path(), &tree.home);
    let alpha_body: Vec<u8> = archive_with_program(
        tree.directory.path(),
        "alpha-2.0.0",
        "alpha",
        "#!/bin/sh\necho 'alpha 2.0.0'\n",
    );
    let alpha_digest: String = sha256_hex(&alpha_body);
    let mut server = ArchiveServer::start(
        &certificate,
        vec![("alpha-2.0.0.tar.gz".to_string(), alpha_body)],
    );
    let closed_port: u16 = a_closed_port();
    let new_rows: Vec<String> = vec![
        lock_row(
            "alpha",
            &test_request("alpha"),
            "2.0.0",
            "alpha",
            "",
            &format!("https://127.0.0.1:{}/alpha-2.0.0.tar.gz", server.port),
            &alpha_digest,
        ),
        lock_row(
            "newbie",
            &test_request("newbie"),
            "1.0.0",
            "newbie",
            "",
            &format!("https://127.0.0.1:{closed_port}/newbie-1.0.0.tar.gz"),
            &sha256_hex(b"the newbie archive is never downloaded"),
        ),
    ];
    tree.write_lock(&tree.work.join(LOCK_FILE_NAME), &new_rows);
    let failed_file: PathBuf = tree.directory.path().join("failed-tools.json");
    let run = tree.run(
        Some(&certificate.ca),
        &[
            "install",
            "--failed-tools-keep-their-rows-of",
            old_lock.to_str().expect("old lock path"),
            "--write-failed-tools",
            failed_file.to_str().expect("failed tools path"),
        ],
    );
    server.stop();
    assert_eq!(run.status.code(), Some(0), "{}", combined(&run));
    let failures: Vec<(String, String)> = read_failed_report(&failed_file);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_eq!(failures[0].0, "newbie", "{failures:?}");
    let lock: Lock = read_and_check_lock(&tree.work.join(LOCK_FILE_NAME));
    assert_eq!(
        lock.tool("alpha").expect("alpha's new row").version,
        "2.0.0"
    );
    assert!(
        lock.tool("newbie").is_none(),
        "a failed tool the old lock never named loses its row"
    );
}

/// A missing or unreadable old lock leaves the new lock as it was and ends as today.
#[test]
fn a_missing_or_unreadable_old_lock_leaves_the_new_lock_and_ends_as_today() {
    for broken in ["missing", "unreadable"] {
        let tree = Tree::new();
        let id: &str = "solo";
        tree.write_plan(&plan_text(&[plan_entry(id, &test_request(id), id, "")]));
        let closed_port: u16 = a_closed_port();
        let new_rows: Vec<String> = vec![lock_row(
            id,
            &test_request(id),
            "2.0.0",
            id,
            "",
            &format!("https://127.0.0.1:{closed_port}/solo-2.0.0.tar.gz"),
            &sha256_hex(b"the solo archive is never downloaded"),
        )];
        tree.write_lock(&tree.work.join(LOCK_FILE_NAME), &new_rows);
        let lock_before: Vec<u8> =
            fs::read(tree.work.join(LOCK_FILE_NAME)).expect("read the new lock");
        let old_lock: PathBuf = tree.directory.path().join("old-lock.json");
        if broken == "unreadable" {
            fs::write(&old_lock, "{ not a lock\n").expect("write an unreadable old lock");
        }
        let failed_file: PathBuf = tree.directory.path().join("failed-tools.json");
        let run = tree.run(
            None,
            &[
                "install",
                "--failed-tools-keep-their-rows-of",
                old_lock.to_str().expect("old lock path"),
                "--write-failed-tools",
                failed_file.to_str().expect("failed tools path"),
            ],
        );
        assert_eq!(
            run.status.code(),
            Some(1),
            "{broken}: {}",
            combined(&run)
        );
        assert_eq!(
            fs::read(tree.work.join(LOCK_FILE_NAME)).expect("read the new lock"),
            lock_before,
            "{broken}: the lock is left as it was"
        );
        let failures: Vec<(String, String)> = read_failed_report(&failed_file);
        assert_eq!(failures.len(), 1, "{broken}: {failures:?}");
        assert_eq!(failures[0].0, id, "{broken}: {failures:?}");
    }
}

/// Every tool failing puts every old row back and still ends 0.
#[test]
fn every_tool_failing_restores_every_old_row() {
    let tree = Tree::new();
    let ids: [&str; 2] = ["alpha", "beta"];
    let entries: Vec<String> = ids
        .iter()
        .map(|id| return plan_entry(id, &test_request(id), id, ""))
        .collect();
    tree.write_plan(&plan_text(&entries));
    let old_rows: Vec<String> = ids
        .iter()
        .map(|id| {
            return lock_row(
                id,
                &test_request(id),
                "1.0.0",
                id,
                "",
                &format!("https://127.0.0.1:9/old-{id}.tar.gz"),
                AN_UNCALLED_SHA256,
            );
        })
        .collect();
    let old_lock: PathBuf = tree.directory.path().join("old-lock.json");
    tree.write_lock(&old_lock, &old_rows);
    tree.write_lock(&tree.work.join(LOCK_FILE_NAME), &old_rows);
    for id in ids {
        tree.plant_third_party_version(id, "1.0.0", id);
    }
    let first = tree.run(None, &["install", "--frozen-lockfile"]);
    assert_eq!(first.status.code(), Some(0), "{}", combined(&first));
    let closed_port: u16 = a_closed_port();
    let new_rows: Vec<String> = ids
        .iter()
        .map(|id| {
            return lock_row(
                id,
                &test_request(id),
                "2.0.0",
                id,
                "",
                &format!("https://127.0.0.1:{closed_port}/{id}-2.0.0.tar.gz"),
                &sha256_hex(format!("the {id} archive is never downloaded").as_bytes()),
            );
        })
        .collect();
    tree.write_lock(&tree.work.join(LOCK_FILE_NAME), &new_rows);
    let failed_file: PathBuf = tree.directory.path().join("failed-tools.json");
    let run = tree.run(
        None,
        &[
            "install",
            "--failed-tools-keep-their-rows-of",
            old_lock.to_str().expect("old lock path"),
            "--write-failed-tools",
            failed_file.to_str().expect("failed tools path"),
        ],
    );
    assert_eq!(run.status.code(), Some(0), "{}", combined(&run));
    let failures: Vec<(String, String)> = read_failed_report(&failed_file);
    assert_eq!(failures.len(), 2, "{failures:?}");
    let lock: Lock = read_and_check_lock(&tree.work.join(LOCK_FILE_NAME));
    let before: Lock = read_and_check_lock(&old_lock);
    for id in ids {
        assert_eq!(lock.tool(id), before.tool(id), "{id} got its old row");
    }
}

/// A failure that belongs to no lock row leaves the lock as the install left it.
#[test]
fn a_failure_that_belongs_to_no_row_leaves_the_lock_as_it_was() {
    let tree = Tree::new();
    let id: &str = "alpha";
    let options: &str = r#"{ "postinstall": { "when": "always", "link": { "sourceBin": "alpha", "linkName": "alpha-alias", "linkDir": "blocked-dir" } } }"#;
    tree.write_plan(&plan_text(&[plan_entry(id, &test_request(id), id, options)]));
    let old_rows: Vec<String> = vec![lock_row(
        id,
        &test_request(id),
        "1.0.0",
        id,
        options,
        "https://127.0.0.1:9/old-alpha.tar.gz",
        AN_UNCALLED_SHA256,
    )];
    let old_lock: PathBuf = tree.directory.path().join("old-lock.json");
    tree.write_lock(&old_lock, &old_rows);
    fs::write(tree.work.join("blocked-dir"), "not a folder\n")
        .expect("make the postinstall link's parent a file");

    let certificate: Certificate = Certificate::make(tree.directory.path(), &tree.home);
    let body: Vec<u8> = archive_with_program(
        tree.directory.path(),
        "alpha-2.0.0",
        "alpha",
        "#!/bin/sh\necho 'alpha 2.0.0'\n",
    );
    let digest: String = sha256_hex(&body);
    let mut server = ArchiveServer::start(
        &certificate,
        vec![("alpha-2.0.0.tar.gz".to_string(), body)],
    );
    let new_rows: Vec<String> = vec![lock_row(
        id,
        &test_request(id),
        "2.0.0",
        id,
        options,
        &format!("https://127.0.0.1:{}/alpha-2.0.0.tar.gz", server.port),
        &digest,
    )];
    tree.write_lock(&tree.work.join(LOCK_FILE_NAME), &new_rows);
    let before: Vec<u8> = fs::read(tree.work.join(LOCK_FILE_NAME)).expect("read the new lock");
    let failed_file: PathBuf = tree.directory.path().join("failed-tools.json");
    let run = tree.run(
        Some(&certificate.ca),
        &[
            "install",
            "--failed-tools-keep-their-rows-of",
            old_lock.to_str().expect("old lock path"),
            "--write-failed-tools",
            failed_file.to_str().expect("failed tools path"),
        ],
    );
    server.stop();
    assert_eq!(run.status.code(), Some(1), "{}", combined(&run));
    let failures: Vec<(String, String)> = read_failed_report(&failed_file);
    assert_eq!(failures.len(), 1, "{failures:?}");
    assert_ne!(failures[0].0, id, "the failure is not the tool's own row: {failures:?}");
    assert_eq!(
        fs::read(tree.work.join(LOCK_FILE_NAME)).expect("read the new lock"),
        before,
        "a failure that belongs to no row leaves the lock as it was"
    );
}

/// The install help names both options.
#[test]
fn install_help_names_the_options_that_hold_failed_tools_rows() {
    let tree = Tree::new();
    let output = tree.run(None, &["install", "--help"]);
    assert_eq!(output.status.code(), Some(0), "{}", combined(&output));
    let help: String = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        help.contains("--failed-tools-keep-their-rows-of"),
        "{help}"
    );
    assert!(help.contains("--write-failed-tools"), "{help}");
}
