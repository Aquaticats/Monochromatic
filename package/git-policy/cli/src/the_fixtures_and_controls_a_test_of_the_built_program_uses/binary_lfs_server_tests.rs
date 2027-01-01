//! Binary-level controls for the Git LFS upload against the real `git-lfs` and an LFS server written inline.
//! The server speaks the batch API and the basic transfer over a local socket and records,
//! for every uploaded object,
//!  what the origin's `main` was at that moment,
//! so the order "object first,
//! ref second" is observed and not assumed.
//! Hosts without `git-lfs` on PATH report that and check nothing;
//! the stand-in controls in `binary_lfs_pre_push_tests.rs` cover the same paths there.
//! A run that states the real program must be there,
//! which the container gate image does,
//! fails every control here instead of passing it
//! (`the_real_git_and_the_stand_ins_a_control_starts/real_git_lfs_the_run_requires.rs`).

use super::commit::remove_settled;
use super::support::decline_in_process_lfs_scan;
/// The harness's own reading of the bound one command's line states,
/// and the wait it keeps over a child with two pipes of its own.
use super::support_observation_bound::{
    line_bound_of,
    wait_under_bound,
};
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_native_git_command::direct;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_observation_bound_what_the_wait_answers_with::Answer;
use crate::support_program_names_and_time_bound::REAL_GIT;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    stderr_of,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::own_group;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::ffi::OsStr;
use std::io::{
    BufRead,
    BufReader,
    Read,
    Write,
};
use std::net::{
    TcpListener,
    TcpStream,
};
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::sync::{
    Arc,
    Mutex,
};
use std::thread::JoinHandle;
use std::time::Duration;

/// What the server saw of one uploaded object.
#[derive(Clone, Debug)]
struct Upload {
    /// The object name the client sent.
    oid: String,
    /// The bytes it sent.
    bytes: Vec<u8>,
    /// The origin's `refs/heads/main` when the object arrived,
    /// or `absent`.
    origin_main: String,
}

/// The server's shared record.
#[derive(Default)]
struct ServerState {
    /// Every stored object.
    uploads: Vec<Upload>,
    /// Whether the batch endpoint refuses,
    /// as a server that rejects the credentials would.
    refuse_batch: bool,
    /// Whether the batch endpoint asks for a login,
    /// as the Worker of the 2026-11-10 incident did:
    /// an HTTP 401 with the realm it wants.
    login_required: bool,
    /// How many of the next batch requests are answered with HTTP 503,
    /// as the incident's server did.
    fail_batches: usize,
    /// Every batch request received,
    /// answered or not.
    batches: usize,
    /// The object names every batch request asked about,
    /// in the order they were asked.
    asked: Vec<String>,
}

/// A running LFS server on a loopback port.
struct LfsServer {
    /// The port it listens on.
    port: u16,
    /// What it has seen.
    state: Arc<Mutex<ServerState>>,
    /// Set to end the accept loop.
    stop: Arc<AtomicBool>,
    /// The accept loop.
    thread: Option<JoinHandle<()>>,
    /// The repository's hooks directory,
    /// made read-only so `git-lfs` cannot write its shims into it again;
    ///  restored when the server ends so the fixture can be removed.
    hooks: Option<PathBuf>,
}

/// The origin's `main` for the server's record.
/// Why this read starts the bare program itself:
///  the server's upload arm asks this question of the bare origin while it answers a request,
///  where no `Fixture` is in hand,
///  so `direct(fixture)` cannot build the command.
///  The wait keeps a bound all the same:
///  the line states no `timeout` of the harness's form,
///  so the bound is the one every such command of this harness runs under (`UNSTATED_BOUND`,
///  the supervisor's shared backstop),
///  read by the harness's own reader of the command's line.
fn origin_main(origin: &Path) -> String {
    let mut command: std::process::Command = std::process::Command::new(REAL_GIT);
    command
        .arg(format!("--git-dir={}", origin.display()))
        .args(["rev-parse", "--verify", "--quiet", "refs/heads/main"]);
    let within: Duration = line_bound_of(&command).kept;
    let output = output_of_within_bound(&mut command, within).expect("rev-parse starts");
    let text: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
    return if text.is_empty() {
        String::from("absent")
    } else {
        text
    };
}

/// Read one request:
/// its request line,
/// its headers' content length,
/// and its body.
fn read_request(stream: &TcpStream) -> Option<(String, Vec<u8>)> {
    let mut reader: BufReader<&TcpStream> = BufReader::new(stream);
    let mut request_line: String = String::new();
    reader.read_line(&mut request_line).ok()?;
    let mut length: usize = 0;
    loop {
        let mut line: String = String::new();
        reader.read_line(&mut line).ok()?;
        if line == "\r\n" || line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().ok()?;
        }
    }
    let mut body: Vec<u8> = vec![0; length];
    reader.read_exact(body.as_mut_slice()).ok()?;
    return Some((request_line.trim_end().to_owned(), body));
}

/// Write one response with a body and close the connection.
fn respond(
    stream: &TcpStream,
    status: &str,
    body: &str,
) {
    return respond_with(stream, status, "", body);
}

/// Write one response with a body,
/// the headers `extra` adds
/// (each line terminated by `\r\n`) and a closed connection.
fn respond_with(
    mut stream: &TcpStream,
    status: &str,
    extra: &str,
    body: &str,
) {
    let text: String = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/vnd.git-lfs+json\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    // A client that went away is not a server failure.
    let _written = stream.write_all(text.as_bytes());
}

/// Answer one request of the batch API,
/// the lock-verification endpoint or the basic upload.
fn serve(
    stream: &TcpStream,
    port: u16,
    origin: &Path,
    state: &Mutex<ServerState>,
) {
    let Some((request_line, body)) = read_request(stream) else {
        return;
    };
    if request_line.starts_with("POST /lfs/objects/batch ") {
        {
            let mut seen = state.lock().expect("state");
            seen.batches += 1;
            if seen.fail_batches > 0 {
                seen.fail_batches -= 1;
                drop(seen);
                respond(stream, "503 Service Unavailable", "{}");
                return;
            }
        }
        if state.lock().expect("state").login_required {
            // The header a client reads as "send a login this way": the Worker's own answer (401 plus the realm).
            respond_with(
                stream,
                "401 Unauthorized",
                "LFS-Authenticate: Basic realm=\"monochromatic-lfs\"\r\n",
                "{\"message\":\"a login is needed\"}",
            );
            return;
        }
        if state.lock().expect("state").refuse_batch {
            respond(
                stream,
                "403 Forbidden",
                "{\"message\":\"the fixture server refuses every batch\"}",
            );
            return;
        }
        let asked: serde_json::Value = serde_json::from_slice(body.as_slice()).unwrap_or_default();
        let asked_names: Vec<String> = asked["objects"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|object| {
                return object["oid"].as_str().unwrap_or_default().to_owned();
            })
            .collect();
        state.lock().expect("state").asked.extend(asked_names);
        let known: Vec<String> = state
            .lock()
            .expect("state")
            .uploads
            .iter()
            .map(|upload| {
                return upload.oid.clone();
            })
            .collect();
        // Built as text: the objects only carry hexadecimal names and whole numbers.
        let objects: Vec<String> = asked["objects"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .map(|object| {
                let oid: String = object["oid"].as_str().unwrap_or_default().to_owned();
                let size: u64 = object["size"].as_u64().unwrap_or_default();
                if known.contains(&oid) {
                    return format!("{{\"oid\":\"{oid}\",\"size\":{size}}}");
                }
                return format!(
                    "{{\"oid\":\"{oid}\",\"size\":{size},\"actions\":{{\"upload\":{{\"href\":\"http://127.0.0.1:{port}/lfs/objects/{oid}\"}}}}}}"
                );
            })
            .collect();
        respond(
            stream,
            "200 OK",
            format!(
                "{{\"transfer\":\"basic\",\"objects\":[{}]}}",
                objects.join(",")
            )
            .as_str(),
        );
    } else if request_line.starts_with("POST /lfs/locks/verify ") {
        respond(stream, "200 OK", "{\"ours\":[],\"theirs\":[]}");
    } else if let Some(rest) = request_line.strip_prefix("PUT /lfs/objects/") {
        let oid: String = rest.split(' ').next().unwrap_or_default().to_owned();
        let seen: String = origin_main(origin);
        state.lock().expect("state").uploads.push(Upload {
            oid,
            bytes: body,
            origin_main: seen,
        });
        respond(stream, "200 OK", "{}");
    } else {
        respond(
            stream,
            "404 Not Found",
            "{\"message\":\"unknown endpoint\"}",
        );
    }
}

impl LfsServer {
    /// Start the accept loop on an unused loopback port.
    fn start(origin: PathBuf) -> Self {
        let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let port: u16 = listener.local_addr().expect("address").port();
        let state: Arc<Mutex<ServerState>> = Arc::new(Mutex::new(ServerState::default()));
        let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let thread_state: Arc<Mutex<ServerState>> = Arc::clone(&state);
        let thread_stop: Arc<AtomicBool> = Arc::clone(&stop);
        let thread: JoinHandle<()> = std::thread::spawn(move || {
            for connection in listener.incoming() {
                if thread_stop.load(Ordering::SeqCst) {
                    return;
                }
                let Ok(stream) = connection else {
                    continue;
                };
                // A client that stalls must not hold the loop for good.
                let _timeout = stream.set_read_timeout(Some(Duration::from_secs(20)));
                serve(&stream, port, origin.as_path(), &thread_state);
            }
        });
        return Self {
            port,
            state,
            stop,
            thread: Some(thread),
            hooks: None,
        };
    }

    /// The uploads so far.
    fn uploads(&self) -> Vec<Upload> {
        return self.state.lock().expect("state").uploads.clone();
    }
}

/// The server ends with its test:
/// the flag is set and a connection wakes the accept loop.
impl Drop for LfsServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(hooks) = self.hooks.as_deref() {
            // A directory that is already gone needs no restoring.
            let _restored = std::fs::set_permissions(hooks, std::fs::Permissions::from_mode(0o755));
        }
        // The wake-up connection only has to arrive; whether it is accepted does not matter.
        let _connected = TcpStream::connect(("127.0.0.1", self.port));
        if let Some(thread) = self.thread.take() {
            // A panic in the loop already failed the test that owned the server.
            let _joined = thread.join();
        }
    }
}

/// The real `git-lfs` on the test process's PATH,
/// or nothing with the line that says the real upload was not exercised.
fn real_lfs_program() -> Option<PathBuf> {
    return super::real_git_lfs_the_run_requires::required(
        "the real LFS upload against the server of this file",
    );
}

/// A repository wired to the real `git-lfs` and the server,
/// with one committed LFS file;
/// `None` without `git-lfs`.
fn lfs_world(fixture: &Fixture) -> Option<(PathBuf, PathBuf, LfsServer, Vec<u8>)> {
    let program: PathBuf = real_lfs_program()?;
    std::os::unix::fs::symlink(program, fixture.root.join("bin/git-lfs")).expect("git-lfs link");
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    let origin: PathBuf = fixture.root.join("origin.git");
    git(
        fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            "origin.git",
        ],
    );
    git(
        fixture,
        repo.as_path(),
        &["remote", "add", "origin", origin.to_str().expect("UTF-8")],
    );
    let mut server: LfsServer = LfsServer::start(origin.clone());
    let settings: [(&str, String); 6] = [
        ("filter.lfs.clean", String::from("git-lfs clean -- %f")),
        ("filter.lfs.smudge", String::from("git-lfs smudge -- %f")),
        ("filter.lfs.process", String::from("git-lfs filter-process")),
        ("filter.lfs.required", String::from("true")),
        ("lfs.url", format!("http://127.0.0.1:{}/lfs", server.port)),
        ("lfs.transfer.maxretries", String::from("1")),
    ];
    for (key, value) in settings {
        git(fixture, repo.as_path(), &["config", key, value.as_str()]);
    }
    std::fs::write(
        repo.join(".gitattributes"),
        b"*.bin filter=lfs diff=lfs merge=lfs -text\n",
    )
    .expect("attributes");
    let content: Vec<u8> = (0..4096_u32)
        .map(|index| {
            return u8::try_from(index % 251).expect("below 256");
        })
        .collect();
    std::fs::write(repo.join("big.bin"), content.as_slice()).expect("big.bin");
    // `git add` runs the clean filter, which needs `git-lfs` on PATH; the direct helper's PATH has none.
    let added: Observed = observe(
        &mut super::commit::wrapped_commit(
            fixture,
            repo.as_path(),
            &["add", "--", ".gitattributes", "big.bin"],
        ),
        b"",
    );
    assert_eq!(added.code, Some(0), "{}", stderr_of(&added));
    // Real Git commits, so no auto-push runs; its PATH names the fixture's `bin` so the filter finds `git-lfs`.
    let mut path: std::ffi::OsString = fixture.root.join("bin").into_os_string();
    path.push(":/usr/bin:/bin");
    let mut committed_command: std::process::Command = direct(fixture);
    committed_command
        .current_dir(repo.as_path())
        .env("PATH", path)
        .args(["commit", "--quiet", "--message=lfs"]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the commit where the line does.
    let within: Duration = line_bound_of(&committed_command).kept;
    let committed = output_of_within_bound(&mut committed_command, within).expect("commit starts");
    assert!(
        committed.status.success(),
        "{}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    // `git-lfs` writes its four hook shims into the repository whenever its filter runs, which would make the real
    //  program upload through a traditional hook and hide a missing wrapper hook. The shims go, and the directory
    //  stays read-only until the server is dropped, so the upload under test can only come from the wrapper.
    let hooks: PathBuf = repo.join(".git/hooks");
    for shim in ["pre-push", "post-checkout", "post-commit", "post-merge"] {
        // A shim that was never written needs no removal.
        let _removed = std::fs::remove_file(hooks.join(shim));
    }
    std::fs::set_permissions(&hooks, std::fs::Permissions::from_mode(0o555))
        .expect("read-only hooks directory");
    server.hooks = Some(hooks);
    return Some((repo, origin, server, content));
}

/// What:
///  A run that states the real `git-lfs` must be there fails this file's controls,
///  rather than passing them without an upload.
/// Why:
///   The gate image installs `git-lfs` and sets `CLI_GIT_REQUIRE_REAL_GIT_LFS`,
/// so an image that lost the program has to be red,
/// and the decision `real_lfs_program` makes is what turns the old line into a failure.
///  The absence and the statement are passed in because a control cannot change this process's environment beside the
/// other controls of this binary;
/// the variable itself is proved where a child process can set it
///  (`the_real_git_and_the_stand_ins_a_control_starts/real_git_lfs_the_run_requires_tests.rs`).
#[test]
#[should_panic(expected = "CLI_GIT_REQUIRE_REAL_GIT_LFS")]
fn the_real_upload_fails_where_the_run_requires_the_program_and_path_finds_none() {
    let _absent: Option<PathBuf> = super::real_git_lfs_the_run_requires::decided(
        "the real LFS upload against the server of this file",
        None,
        true,
    );
}

/// The object name a pointer file at `rev:path` records.
fn pointer_oid_at(
    fixture: &Fixture,
    repo: &Path,
    rev_path: &str,
) -> String {
    let pointer: String = super::commit::git_text(fixture, repo, &["cat-file", "blob", rev_path]);
    return pointer
        .lines()
        .find_map(|line| {
            return line.strip_prefix("oid sha256:");
        })
        .expect("a pointer file has an oid line")
        .to_owned();
}

/// The object name the pointer file at `HEAD:big.bin` records.
fn pointer_oid(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    return pointer_oid_at(fixture, repo, "HEAD:big.bin");
}

/// The origin's `main` seen from outside.
fn published_main(
    fixture: &Fixture,
    origin: &Path,
) -> String {
    let mut command: std::process::Command = direct(fixture);
    command
        .current_dir(origin)
        .args(["rev-parse", "--verify", "--quiet", "refs/heads/main"]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the query where the line does.
    let within: Duration = line_bound_of(&command).kept;
    let output = output_of_within_bound(&mut command, within).expect("rev-parse starts");
    let text: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
    return if text.is_empty() {
        String::from("absent")
    } else {
        text
    };
}

/// The object reaches the server before the ref reaches the origin,
/// and the origin then holds the pointer commit.
#[test]
fn the_real_upload_delivers_the_object_before_the_ref() {
    let fixture: Fixture = fixture("lfs-real");
    let Some((repo, origin, server, content)) = lfs_world(&fixture) else {
        return;
    };
    let pushed: Observed = observe(
        &mut super::commit::wrapped_commit(&fixture, repo.as_path(), &["push", "origin", "main"]),
        b"",
    );
    let stderr: String = stderr_of(&pushed);
    assert_eq!(pushed.code, Some(0), "{stderr}");
    let uploads: Vec<Upload> = server.uploads();
    assert_eq!(uploads.len(), 1, "one object was uploaded: {stderr}");
    assert_eq!(uploads[0].oid, pointer_oid(&fixture, repo.as_path()));
    assert_eq!(
        uploads[0].bytes, content,
        "the server holds the file's bytes"
    );
    assert_eq!(
        uploads[0].origin_main, "absent",
        "the object arrived before the ref moved"
    );
    assert_ne!(
        published_main(&fixture, origin.as_path()),
        "absent",
        "the ref moved after the upload: {stderr}"
    );
    drop(server);
    remove_settled(&fixture);
}

/// A server that refuses the upload stops the push:
/// the origin gets no ref and the caller gets the explanation.
#[test]
fn a_refused_upload_publishes_no_pointer() {
    let fixture: Fixture = fixture("lfs-real-refused");
    let Some((repo, origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    server.state.lock().expect("state").refuse_batch = true;
    let pushed: Observed = observe(
        &mut super::commit::wrapped_commit(&fixture, repo.as_path(), &["push", "origin", "main"]),
        b"",
    );
    let stderr: String = stderr_of(&pushed);
    assert_ne!(pushed.code, Some(0), "{stderr}");
    assert!(
        stderr.contains("`git-lfs push` exited with status"),
        "{stderr}"
    );
    assert!(stderr.contains("nothing was published"), "{stderr}");
    assert_eq!(
        published_main(&fixture, origin.as_path()),
        "absent",
        "{stderr}"
    );
    assert!(server.uploads().is_empty());
    assert_eq!(
        batches(&server),
        1,
        "a refused credential is asked once, never retried: {stderr}"
    );
    drop(server);
    remove_settled(&fixture);
}

/// The auto-push of a commit that adds an LFS file uploads the object first,
/// with the real program.
#[test]
fn the_real_upload_precedes_the_auto_push_of_a_commit() {
    let fixture: Fixture = fixture("lfs-real-auto");
    let Some((repo, origin, server, content)) = lfs_world(&fixture) else {
        return;
    };
    std::fs::write(
        repo.join("second.bin"),
        [content.as_slice(), b"second"].concat(),
    )
    .expect("second.bin");
    let added: Observed = observe(
        &mut super::commit::wrapped_commit(&fixture, repo.as_path(), &["add", "--", "second.bin"]),
        b"",
    );
    assert_eq!(added.code, Some(0), "{}", stderr_of(&added));
    let landed: Observed = observe(
        &mut super::commit::wrapped_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=second", "--", "second.bin"],
        ),
        b"",
    );
    let stderr: String = stderr_of(&landed);
    assert_eq!(landed.code, Some(0), "{stderr}");
    assert!(!stderr.contains("auto-push to origin failed"), "{stderr}");
    let uploads: Vec<Upload> = server.uploads();
    assert_eq!(
        uploads.len(),
        2,
        "both LFS objects of the branch were uploaded: {stderr}"
    );
    assert!(
        uploads.iter().all(|upload| {
            return upload.origin_main == "absent";
        }),
        "{uploads:?}"
    );
    assert_ne!(
        published_main(&fixture, origin.as_path()),
        "absent",
        "{stderr}"
    );
    drop(server);
    remove_settled(&fixture);
}

/// How many batch requests the server has seen.
fn batches(server: &LfsServer) -> usize {
    return server.state.lock().expect("state").batches;
}

/// Every object name the server was asked about,
/// in the order it was asked.
fn asked_objects(server: &LfsServer) -> Vec<String> {
    return server.state.lock().expect("state").asked.clone();
}

/// A wrapped `git push origin main` with extra environment variables.
fn push_main(
    fixture: &Fixture,
    repo: &Path,
    variables: &[(&str, &str)],
) -> Observed {
    let mut command = super::commit::wrapped_commit(fixture, repo, &["push", "origin", "main"]);
    command.envs(variables.iter().copied());
    return observe(&mut command, b"");
}

/// A commit that adds no file,
/// made by real Git so that no auto-push runs.
fn empty_commit(
    fixture: &Fixture,
    repo: &Path,
) {
    let mut path: std::ffi::OsString = fixture.root.join("bin").into_os_string();
    path.push(":/usr/bin:/bin");
    let mut command: std::process::Command = direct(fixture);
    command.current_dir(repo).env("PATH", path).args([
        "commit",
        "--quiet",
        "--allow-empty",
        "--message=no new object",
    ]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the commit where the line does.
    let within: Duration = line_bound_of(&command).kept;
    let committed = output_of_within_bound(&mut command, within).expect("commit starts");
    assert!(
        committed.status.success(),
        "{}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
}

/// Point the clone at the server through a URL that carries a user and a token,
/// as the incident's `lfs.url` did.
fn use_credentialed_url(
    fixture: &Fixture,
    repo: &Path,
    server: &LfsServer,
) {
    let url: String = format!("http://user:secret@127.0.0.1:{}/lfs", server.port);
    git(fixture, repo, &["config", "lfs.url", url.as_str()]);
}

/// A push of a commit that adds no LFS object sends no batch request:
/// git-lfs skips what the tracking refs reach.
#[test]
fn a_push_that_adds_no_object_sends_no_batch_request() {
    let fixture: Fixture = fixture("lfs-real-bounded");
    let Some((repo, origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    let first: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(first.code, Some(0), "{}", stderr_of(&first));
    let after_first: usize = batches(&server);
    assert!(
        after_first >= 1,
        "the first push uploaded its object through the batch API"
    );
    empty_commit(&fixture, repo.as_path());
    let second: Observed = push_main(&fixture, repo.as_path(), &[]);
    let stderr: String = stderr_of(&second);
    assert_eq!(second.code, Some(0), "{stderr}");
    assert_eq!(
        batches(&server),
        after_first,
        "the second push added no object, so no batch request: {stderr}"
    );
    assert_eq!(server.uploads().len(), 1);
    assert_eq!(
        published_main(&fixture, origin.as_path()),
        super::commit::git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim()
    );
    drop(server);
    remove_settled(&fixture);
}

/// What:
///  Make the destination hold `other` at this clone's `main`,
/// while this clone's tracking ref for `other` stays a commit behind.
/// Why:
///   That is a teammate pushing another branch this clone has not fetched:
/// the destination reports `other` at another commit,
/// so only the tracking ref of the pushed branch describes the destination.
fn stale_tracking_ref_for_another_branch(
    fixture: &Fixture,
    repo: &Path,
    origin: &Path,
) {
    let tip: String = super::commit::git_text(fixture, repo, &["rev-parse", "refs/heads/main"]);
    let behind: String =
        super::commit::git_text(fixture, repo, &["rev-parse", "refs/heads/main~1"]);
    git(
        fixture,
        origin,
        &["update-ref", "refs/heads/other", tip.trim()],
    );
    git(
        fixture,
        repo,
        &["update-ref", "refs/remotes/origin/other", behind.trim()],
    );
}

/// What:
///  A tracking ref the destination moved on drops only itself:
/// the push names the object it adds,
/// in one `git-lfs` run and one batch request,
/// as `main` does.
/// Why:
///   The whole-history fallback this guards against named every object of the pushed history to the LFS server
/// (the integration pass measured 21 batch requests and 2052 objects named on a 2000-commit fixture,
///  against `main`'s one and one),
/// and one tracking ref a teammate moved on is an ordinary clone.
#[test]
fn a_stale_tracking_ref_drops_only_itself() {
    let fixture: Fixture = fixture("lfs-real-stale-tracking-ref");
    let Some((repo, origin, server, content)) = lfs_world(&fixture) else {
        return;
    };
    let first: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(first.code, Some(0), "{}", stderr_of(&first));
    let known: String = commit_lfs_file(
        &fixture,
        repo.as_path(),
        "second.bin",
        [content.as_slice(), b"second"].concat().as_slice(),
    );
    let second: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(second.code, Some(0), "{}", stderr_of(&second));
    let log: PathBuf = record_git_lfs(&fixture);
    stale_tracking_ref_for_another_branch(&fixture, repo.as_path(), origin.as_path());
    let added: String = commit_lfs_file(
        &fixture,
        repo.as_path(),
        "third.bin",
        [content.as_slice(), b"third"].concat().as_slice(),
    );
    let after_second: usize = batches(&server);
    let asked_before: usize = asked_objects(&server).len();
    let third: Observed = push_main(&fixture, repo.as_path(), &[]);
    let stderr: String = stderr_of(&third);
    assert_eq!(third.code, Some(0), "{stderr}");
    assert_eq!(
        recorded_runs(log.as_path()),
        vec![format!("push --object-id origin {added}")],
        "only the object this push adds is named: {stderr}"
    );
    let asked: Vec<String> = asked_objects(&server)
        .into_iter()
        .skip(asked_before)
        .collect();
    assert_eq!(
        asked,
        vec![added.clone()],
        "the server is asked about one object, as `main` asks: {stderr}"
    );
    assert_eq!(
        batches(&server),
        after_second + 1,
        "one batch request, as `main` sends: {stderr}"
    );
    assert!(
        server.uploads().iter().any(|upload| {
            return upload.oid == known;
        }),
        "the object the earlier push sent reached the server"
    );
    drop(server);
    remove_settled(&fixture);
}

/// Positive control for the bound:
/// a remote with a push URL keeps the full scan,
/// which asks the server about every object again,
/// so the same push that sent nothing above sends one batch request here.
#[test]
fn a_remote_with_a_push_url_keeps_the_full_scan() {
    let fixture: Fixture = fixture("lfs-real-full-scan");
    let Some((repo, origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    git(
        &fixture,
        repo.as_path(),
        &[
            "config",
            "remote.origin.pushurl",
            origin.to_str().expect("UTF-8"),
        ],
    );
    let first: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(first.code, Some(0), "{}", stderr_of(&first));
    let after_first: usize = batches(&server);
    empty_commit(&fixture, repo.as_path());
    let second: Observed = push_main(&fixture, repo.as_path(), &[]);
    let stderr: String = stderr_of(&second);
    assert_eq!(second.code, Some(0), "{stderr}");
    assert_eq!(
        batches(&server),
        after_first + 1,
        "the full scan asked about the known object again: {stderr}"
    );
    assert_eq!(
        server.uploads().len(),
        1,
        "an object the server has is not sent twice"
    );
    drop(server);
    remove_settled(&fixture);
}

/// What:
///  A second bare origin and the server behind it,
/// with the remote name and `lfs.url` moved onto them.
/// Why:
///   `git remote set-url` leaves this clone's tracking refs describing the server it fetched from,
/// and a push that takes them as what the new server holds publishes pointers whose objects never travelled.
fn move_origin(
    fixture: &Fixture,
    repo: &Path,
) -> (PathBuf, LfsServer) {
    let origin: PathBuf = fixture.root.join("second.git");
    git(
        fixture,
        fixture.root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            "second.git",
        ],
    );
    let server: LfsServer = LfsServer::start(origin.clone());
    git(
        fixture,
        repo,
        &[
            "config",
            "lfs.url",
            format!("http://127.0.0.1:{}/lfs", server.port).as_str(),
        ],
    );
    git(
        fixture,
        repo,
        &[
            "remote",
            "set-url",
            "origin",
            origin.to_str().expect("UTF-8"),
        ],
    );
    return (origin, server);
}

/// What:
///  Real Git in the fixture with the fixture's `git-lfs` on the `PATH`,
/// so the branch's file can pass through the LFS filter.
/// Why:
///   Switching branches and committing run the clean and smudge filters,
/// and the hermetic `PATH` of the plain helper has no `git-lfs`.
fn real_git_with_lfs(
    fixture: &Fixture,
    repo: &Path,
) -> std::process::Command {
    let mut path: std::ffi::OsString = fixture.root.join("bin").into_os_string();
    path.push(":/usr/bin:/bin");
    let mut command: std::process::Command = direct(fixture);
    command.current_dir(repo).env("PATH", path);
    return command;
}

/// A commit that adds one LFS file on a branch of its own,
/// made by real Git so that no auto-push runs,
/// leaving the worktree on `main`.
fn side_branch_with_a_pointer(
    fixture: &Fixture,
    repo: &Path,
    content: &[u8],
) -> String {
    // Each of this helper's three commands is one query of real Git under this fixture's `git-lfs`, and each wait keeps
    //  the bound that command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared backstop), read by
    //  the harness's own reader of that line.
    let mut switching: std::process::Command = real_git_with_lfs(fixture, repo);
    switching.args(["switch", "--quiet", "--create", "side"]);
    let switch_within: Duration = line_bound_of(&switching).kept;
    let switched = output_of_within_bound(&mut switching, switch_within).expect("switch starts");
    assert!(
        switched.status.success(),
        "{}",
        String::from_utf8_lossy(switched.stderr.as_slice())
    );
    std::fs::write(repo.join("side.bin"), content).expect("side.bin");
    let added: Observed = observe(
        &mut super::commit::wrapped_commit(fixture, repo, &["add", "--", "side.bin"]),
        b"",
    );
    assert_eq!(added.code, Some(0), "{}", stderr_of(&added));
    let mut committing: std::process::Command = real_git_with_lfs(fixture, repo);
    committing.args(["commit", "--quiet", "--message=side"]);
    let side_commit_within: Duration = line_bound_of(&committing).kept;
    let committed =
        output_of_within_bound(&mut committing, side_commit_within).expect("commit starts");
    assert!(
        committed.status.success(),
        "{}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    let oid: String = pointer_oid_at(fixture, repo, "side:side.bin");
    let mut back_command: std::process::Command = real_git_with_lfs(fixture, repo);
    back_command.args(["switch", "--quiet", "main"]);
    let back_within: Duration = line_bound_of(&back_command).kept;
    let back = output_of_within_bound(&mut back_command, back_within).expect("switch starts");
    assert!(
        back.status.success(),
        "{}",
        String::from_utf8_lossy(back.stderr.as_slice())
    );
    return oid;
}

/// What:
///  A remote whose URL was moved to another server uploads the objects again,
/// to the server the push goes to.
/// Why:
///   The tracking refs describe the server the last fetch saw;
/// taking them as what the new server holds sends nothing and publishes a pointer whose content is nowhere.
#[test]
fn a_remote_whose_url_moved_uploads_its_objects_to_the_new_server() {
    let fixture: Fixture = fixture("lfs-real-moved-url");
    let Some((repo, first_origin, first, content)) = lfs_world(&fixture) else {
        return;
    };
    let pushed: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(pushed.code, Some(0), "{}", stderr_of(&pushed));
    assert_eq!(
        first.uploads().len(),
        1,
        "the first server holds the object: {}",
        stderr_of(&pushed)
    );
    let (second_origin, second): (PathBuf, LfsServer) = move_origin(&fixture, repo.as_path());
    let moved: Observed = push_main(&fixture, repo.as_path(), &[]);
    let stderr: String = stderr_of(&moved);
    assert_eq!(moved.code, Some(0), "{stderr}");
    assert_ne!(
        published_main(&fixture, second_origin.as_path()),
        "absent",
        "the ref moved on the new server: {stderr}"
    );
    let uploads: Vec<Upload> = second.uploads();
    assert_eq!(
        uploads.len(),
        1,
        "the object reached the server the push went to: {stderr}"
    );
    assert_eq!(
        uploads[0].bytes, content,
        "and it is the object's content: {stderr}"
    );
    drop(second);
    drop(first);
    remove_settled(&fixture);
    let _first_origin: PathBuf = first_origin;
}

/// What:
///  A mirror Git reads from a numeric true value publishes every branch and uploads every object.
/// Why:
///   `remote.<name>.mirror=2` is true to Git and was false to the plan,
/// so the other branches were published with pointers whose objects never travelled.
#[test]
fn a_numeric_mirror_uploads_the_objects_of_every_branch_it_publishes() {
    let fixture: Fixture = fixture("lfs-real-numeric-mirror");
    let Some((repo, origin, server, content)) = lfs_world(&fixture) else {
        return;
    };
    let side_oid: String = side_branch_with_a_pointer(
        &fixture,
        repo.as_path(),
        [content.as_slice(), b"side"].concat().as_slice(),
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "remote.origin.mirror", "2"],
    );
    let read: String = super::commit::git_text(
        &fixture,
        repo.as_path(),
        &["config", "--type=bool", "--get", "remote.origin.mirror"],
    );
    assert_eq!(read.trim(), "true", "Git reads the fixture's value as true");
    let pushed: Observed = observe(
        &mut super::commit::wrapped_commit(&fixture, repo.as_path(), &["push", "origin"]),
        b"",
    );
    let stderr: String = stderr_of(&pushed);
    assert_eq!(pushed.code, Some(0), "{stderr}");
    let mut asked: std::process::Command = direct(&fixture);
    asked.current_dir(origin.as_path()).args([
        "rev-parse",
        "--verify",
        "--quiet",
        "refs/heads/side",
    ]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the query where the line does.
    let within: Duration = line_bound_of(&asked).kept;
    let side_published = output_of_within_bound(&mut asked, within).expect("rev-parse starts");
    assert!(
        side_published.status.success(),
        "the mirror published the side branch: {stderr}"
    );
    let uploads: Vec<Upload> = server.uploads();
    let names: Vec<&str> = uploads
        .iter()
        .map(|upload| {
            return upload.oid.as_str();
        })
        .collect();
    assert!(
        names.contains(&side_oid.as_str()),
        "the side branch's object was uploaded: {names:?} {stderr}"
    );
    assert_eq!(
        uploads.len(),
        2,
        "both objects travelled once: {names:?} {stderr}"
    );
    drop(server);
    remove_settled(&fixture);
}

/// How long the service waits before its first new try of a push in the control that must see no new try:
/// far past the control.
const NO_NEW_TRY_SECONDS: &str = "600";

/// A typed push whose server answers HTTP 503 fails on the first answer:
/// the wrapper does not run `git-lfs push` again (pick 12 of the shipped-limits audit,
/// the coordinator's under the owner's delegation),
/// the program's words are relayed with the credentials hidden,
/// the explanation follows,
/// and nothing is published.
#[test]
fn a_server_error_ends_a_typed_push_at_once() {
    let fixture: Fixture = fixture("lfs-real-server-error-once");
    let Some((repo, origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    use_credentialed_url(&fixture, repo.as_path(), &server);
    server.state.lock().expect("state").fail_batches = 2;
    let pushed: Observed = push_main(&fixture, repo.as_path(), &[]);
    let stderr: String = stderr_of(&pushed);
    assert_ne!(pushed.code, Some(0), "{stderr}");
    assert_eq!(
        batches(&server),
        1,
        "one refused batch request and no second run: {stderr}"
    );
    assert!(!stderr.contains("retry 1"), "{stderr}");
    assert!(
        stderr.contains("from HTTP 503") && stderr.contains("nothing was published"),
        "{stderr}"
    );
    assert!(!stderr.contains("secret"), "{stderr}");
    assert_eq!(
        published_main(&fixture, origin.as_path()),
        "absent",
        "{stderr}"
    );
    assert!(server.uploads().is_empty());
    drop(server);
    remove_settled(&fixture);
}

/// The auto-push of a commit whose upload meets HTTP 503 is left to the service's push retry plan alone:
/// the push fails once,
///  the person's record says the service tries again by itself,
/// and no second run happens in place.
#[test]
fn an_auto_push_that_meets_a_server_error_is_left_to_the_services_retry_plan() {
    let fixture: Fixture = fixture("lfs-real-auto-plan");
    super::support::give_service_environment(
        &fixture,
        "CLI_GIT_PUSH_RETRY_SECONDS",
        NO_NEW_TRY_SECONDS,
    );
    let Some((repo, origin, server, content)) = lfs_world(&fixture) else {
        return;
    };
    use_credentialed_url(&fixture, repo.as_path(), &server);
    std::fs::write(
        repo.join("second.bin"),
        [content.as_slice(), b"second"].concat(),
    )
    .expect("second.bin");
    let added: Observed = observe(
        &mut super::commit::wrapped_commit(&fixture, repo.as_path(), &["add", "--", "second.bin"]),
        b"",
    );
    assert_eq!(added.code, Some(0), "{}", stderr_of(&added));
    server.state.lock().expect("state").fail_batches = 1;
    let mut commit = super::commit::wrapped_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=second", "--", "second.bin"],
    );
    let landed: Observed = observe(&mut commit, b"");
    let stderr: String = stderr_of(&landed);
    assert_eq!(landed.code, Some(0), "the commit stays saved: {stderr}");
    let report: String = super::support::push_report(repo.as_path(), &stderr);
    assert_eq!(
        batches(&server),
        1,
        "one refused batch request, and the new try is the plan's, far off: {report}"
    );
    assert!(
        report.contains("tries this push again by itself"),
        "{report}"
    );
    assert!(
        report.contains("http://<credentials>@127.0.0.1"),
        "{report}"
    );
    assert!(!report.contains("secret"), "{report}");
    assert_eq!(
        published_main(&fixture, origin.as_path()),
        "absent",
        "{report}"
    );
    drop(server);
    remove_settled(&fixture);
}

/// Put a recording script in place of the `git-lfs` link:
/// it appends its arguments to the returned file,
/// then runs the real program.
/// The file does not exist until the wrapper starts `git-lfs`.
fn record_git_lfs(fixture: &Fixture) -> PathBuf {
    let link: PathBuf = fixture.root.join("bin/git-lfs");
    let real: PathBuf = std::fs::read_link(&link).expect("the link to the real program");
    std::fs::remove_file(&link).expect("link removed");
    let log: PathBuf = fixture.root.join("git-lfs-runs.txt");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec '{}' \"$@\"\n",
        log.display(),
        real.display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        link.as_path(),
        script.as_bytes(),
    );
    return log;
}

/// The arguments of every `git-lfs push` run,
/// one run per line.
/// Git's own `filter-process` runs of the same program are not the upload and are left out.
fn recorded_runs(log: &Path) -> Vec<String> {
    return std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .filter(|line| {
            return line.starts_with("push");
        })
        .map(str::to_owned)
        .collect();
}

/// Add `name` with `content` as an LFS file through the wrapper (so the clean filter stores the object) and commit it with
///  real Git,
/// so that no auto-push runs;
/// the object name its pointer holds.
fn commit_lfs_file(
    fixture: &Fixture,
    repo: &Path,
    name: &str,
    content: &[u8],
) -> String {
    std::fs::write(repo.join(name), content).expect("lfs file");
    let added: Observed = observe(
        &mut super::commit::wrapped_commit(fixture, repo, &["add", "--", name]),
        b"",
    );
    assert_eq!(added.code, Some(0), "{}", stderr_of(&added));
    let mut path: std::ffi::OsString = fixture.root.join("bin").into_os_string();
    path.push(":/usr/bin:/bin");
    let mut command: std::process::Command = direct(fixture);
    command.current_dir(repo).env("PATH", path).args([
        "commit",
        "--quiet",
        &format!("--message={name}"),
        "--",
        name,
    ]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the commit where the line does.
    let within: Duration = line_bound_of(&command).kept;
    let committed = output_of_within_bound(&mut command, within).expect("commit starts");
    assert!(
        committed.status.success(),
        "{}",
        String::from_utf8_lossy(committed.stderr.as_slice())
    );
    let pointer: String = super::commit::git_text(
        fixture,
        repo,
        &["cat-file", "blob", &format!("HEAD:{name}")],
    );
    return pointer
        .lines()
        .find_map(|line| {
            return line.strip_prefix("oid sha256:");
        })
        .expect("an oid line")
        .to_owned();
}

/// A push of commits that add no pointer starts no `git-lfs` at all and makes no request to the LFS server.
#[test]
fn a_push_without_a_new_pointer_starts_no_git_lfs() {
    let fixture: Fixture = fixture("lfs-real-none");
    let Some((repo, _origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    let first: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(first.code, Some(0), "{}", stderr_of(&first));
    let log: PathBuf = record_git_lfs(&fixture);
    let after_first: usize = batches(&server);
    empty_commit(&fixture, repo.as_path());
    let second: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(second.code, Some(0), "{}", stderr_of(&second));
    assert_eq!(
        recorded_runs(log.as_path()),
        Vec::<String>::new(),
        "git-lfs was not started"
    );
    assert_eq!(
        batches(&server),
        after_first,
        "and no request reached the server"
    );
    drop(server);
    remove_settled(&fixture);
}

/// A repository whose configuration holds a key the typed-value proof cannot vouch for (the stand-in for a user-level
///  `core.fsmonitor = true`,
/// which would start a daemon in a test) is still read in process once Git has read the plan:
/// the push adds no pointer,
/// so it starts no `git-lfs`.
/// Before,
/// the reader declined it and `git-lfs` scanned the whole push.
#[test]
fn a_value_the_typed_proof_refuses_does_not_send_the_scan_to_git_lfs() {
    let fixture: Fixture = fixture("lfs-real-unprovable");
    let Some((repo, _origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    let first: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(first.code, Some(0), "{}", stderr_of(&first));
    let log: PathBuf = record_git_lfs(&fixture);
    let after_first: usize = batches(&server);
    git(
        &fixture,
        repo.as_path(),
        &["config", "diff.dirstat", "changes"],
    );
    empty_commit(&fixture, repo.as_path());
    let second: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(second.code, Some(0), "{}", stderr_of(&second));
    assert_eq!(
        recorded_runs(log.as_path()),
        Vec::<String>::new(),
        "git-lfs was not started"
    );
    assert_eq!(
        batches(&server),
        after_first,
        "and no request reached the server"
    );
    drop(server);
    remove_settled(&fixture);
}

/// The same for the auto-push,
/// which runs the push as a bounded child:
/// a commit that adds no pointer,
/// in a repository whose configuration holds a key the typed-value proof refuses,
/// reaches the remote without a `git-lfs` run.
#[test]
fn an_auto_push_with_a_value_the_typed_proof_refuses_starts_no_git_lfs() {
    let fixture: Fixture = fixture("lfs-real-auto-unprovable");
    let Some((repo, origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    let first: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(first.code, Some(0), "{}", stderr_of(&first));
    let log: PathBuf = record_git_lfs(&fixture);
    git(
        &fixture,
        repo.as_path(),
        &["config", "diff.dirstat", "changes"],
    );
    let landed: Observed = observe(
        &mut super::commit::wrapped_commit(
            &fixture,
            repo.as_path(),
            &["commit", "--quiet", "--allow-empty", "--message=second"],
        ),
        b"",
    );
    let stderr: String = stderr_of(&landed);
    assert_eq!(landed.code, Some(0), "{stderr}");
    assert!(!stderr.contains("auto-push to origin failed"), "{stderr}");
    assert_eq!(
        published_main(&fixture, origin.as_path()),
        super::commit::git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        "{stderr}"
    );
    assert_eq!(
        recorded_runs(log.as_path()),
        Vec::<String>::new(),
        "git-lfs was not started: {stderr}"
    );
    drop(server);
    remove_settled(&fixture);
}

/// A push that adds one pointer uploads exactly that object by name,
/// with one `git-lfs` run and one batch request.
#[test]
fn a_push_that_adds_one_pointer_uploads_exactly_that_object() {
    let fixture: Fixture = fixture("lfs-real-one");
    let Some((repo, origin, server, content)) = lfs_world(&fixture) else {
        return;
    };
    let first: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(first.code, Some(0), "{}", stderr_of(&first));
    let log: PathBuf = record_git_lfs(&fixture);
    let after_first: usize = batches(&server);
    let added: String = commit_lfs_file(
        &fixture,
        repo.as_path(),
        "second.bin",
        [content.as_slice(), b"second"].concat().as_slice(),
    );
    let second: Observed = push_main(&fixture, repo.as_path(), &[]);
    let stderr: String = stderr_of(&second);
    assert_eq!(second.code, Some(0), "{stderr}");
    assert_eq!(
        recorded_runs(log.as_path()),
        vec![format!("push --object-id origin {added}")],
        "{stderr}"
    );
    assert_eq!(batches(&server), after_first + 1, "{stderr}");
    let uploads: Vec<Upload> = server.uploads();
    assert_eq!(uploads.len(), 2, "{stderr}");
    assert_eq!(uploads[1].oid, added);
    assert_ne!(published_main(&fixture, origin.as_path()), "absent");
    drop(server);
    remove_settled(&fixture);
}

/// A pointer that one commit adds and the next removes is still uploaded,
/// because the commit that holds it is pushed.
#[test]
fn a_pointer_added_and_removed_between_pushes_is_still_uploaded() {
    let fixture: Fixture = fixture("lfs-real-transient");
    let Some((repo, _origin, server, content)) = lfs_world(&fixture) else {
        return;
    };
    let first: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(first.code, Some(0), "{}", stderr_of(&first));
    let log: PathBuf = record_git_lfs(&fixture);
    let transient: String = commit_lfs_file(
        &fixture,
        repo.as_path(),
        "transient.bin",
        [content.as_slice(), b"transient"].concat().as_slice(),
    );
    let mut path: std::ffi::OsString = fixture.root.join("bin").into_os_string();
    path.push(":/usr/bin:/bin");
    for arguments in [
        ["rm", "--quiet", "--", "transient.bin"],
        ["commit", "--quiet", "--message=remove it again", ""],
    ] {
        let kept: Vec<&str> = arguments
            .iter()
            .copied()
            .filter(|word| {
                return !word.is_empty();
            })
            .collect();
        let mut ran_command: std::process::Command = direct(&fixture);
        ran_command
            .current_dir(repo.as_path())
            .env("PATH", &path)
            .args(kept);
        // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
        //  backstop), read by the harness's own reader of that line, so this wait ends the command where the line does.
        let within: Duration = line_bound_of(&ran_command).kept;
        let ran = output_of_within_bound(&mut ran_command, within).expect("starts");
        assert!(
            ran.status.success(),
            "{}",
            String::from_utf8_lossy(ran.stderr.as_slice())
        );
    }
    let second: Observed = push_main(&fixture, repo.as_path(), &[]);
    let stderr: String = stderr_of(&second);
    assert_eq!(second.code, Some(0), "{stderr}");
    assert_eq!(
        recorded_runs(log.as_path()),
        vec![format!("push --object-id origin {transient}")],
        "{stderr}"
    );
    assert!(
        server.uploads().iter().any(|upload| {
            return upload.oid == transient;
        }),
        "{stderr}"
    );
    drop(server);
    remove_settled(&fixture);
}

/// The destination the tracking refs may not describe is scanned from the start:
/// the object the first push sent is named again (the server answers that it has it),
/// and only that,
/// by name.
#[test]
fn an_untrusted_destination_names_every_pointer_of_the_history() {
    let fixture: Fixture = fixture("lfs-real-untrusted");
    let Some((repo, origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    git(
        &fixture,
        repo.as_path(),
        &[
            "config",
            "remote.origin.pushurl",
            origin.to_str().expect("UTF-8"),
        ],
    );
    let first: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(first.code, Some(0), "{}", stderr_of(&first));
    let log: PathBuf = record_git_lfs(&fixture);
    empty_commit(&fixture, repo.as_path());
    let second: Observed = push_main(&fixture, repo.as_path(), &[]);
    let stderr: String = stderr_of(&second);
    assert_eq!(second.code, Some(0), "{stderr}");
    let runs: Vec<String> = recorded_runs(log.as_path());
    assert_eq!(runs.len(), 1, "{runs:?}");
    assert!(
        runs[0].starts_with("push --object-id origin ")
            && runs[0].len() == "push --object-id origin ".len() + 64,
        "{runs:?}"
    );
    assert_eq!(
        server.uploads().len(),
        1,
        "an object the server has is not sent twice"
    );
    drop(server);
    remove_settled(&fixture);
}

/// When the readers decline the repository,
/// `git-lfs` scans with the bounded form,
/// as before.
#[test]
fn a_repository_the_readers_decline_is_scanned_by_git_lfs() {
    let fixture: Fixture = fixture("lfs-real-declined");
    let Some((repo, _origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    let first: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(first.code, Some(0), "{}", stderr_of(&first));
    let log: PathBuf = record_git_lfs(&fixture);
    decline_in_process_lfs_scan(&fixture, repo.as_path());
    empty_commit(&fixture, repo.as_path());
    let second: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(second.code, Some(0), "{}", stderr_of(&second));
    assert_eq!(
        recorded_runs(log.as_path()),
        vec![String::from("push origin main")]
    );
    drop(server);
    remove_settled(&fixture);
}

/// A push that recurses into submodules and adds no pointer of its own starts no `git-lfs`,
/// and still prints the notice
///  that a submodule's LFS objects are not covered.
#[test]
fn a_submodule_push_without_a_new_pointer_still_gets_the_notice() {
    let fixture: Fixture = fixture("lfs-real-submodule-notice");
    let Some((repo, _origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    let first: Observed = push_main(&fixture, repo.as_path(), &[]);
    assert_eq!(first.code, Some(0), "{}", stderr_of(&first));
    let log: PathBuf = record_git_lfs(&fixture);
    empty_commit(&fixture, repo.as_path());
    let mut command = super::commit::wrapped_commit(
        &fixture,
        repo.as_path(),
        &["push", "--recurse-submodules=on-demand", "origin", "main"],
    );
    let second: Observed = observe(&mut command, b"");
    let stderr: String = stderr_of(&second);
    assert_eq!(second.code, Some(0), "{stderr}");
    assert!(
        stderr.contains("this push also pushes submodules"),
        "{stderr}"
    );
    assert_eq!(
        recorded_runs(log.as_path()),
        Vec::<String>::new(),
        "git-lfs was not started"
    );
    drop(server);
    remove_settled(&fixture);
}

//region A push nobody typed never opens the password dialog

/// The recording stand-in for the desktop password program a host names in `SSH_ASKPASS`,
/// as this machine names `/usr/bin/ksshaskpass`,
/// with the program and the log it writes.
/// It records every question and answers one,
/// so a route that asks a person is seen at once and never waits for an answer that will not come.
struct Recorder {
    /// The program itself,
    /// in the fixture's own root.
    program: PathBuf,
    /// Every question it was asked,
    /// one per line;
    /// absent until it starts.
    log: PathBuf,
}

/// How long the positive arm's `git-lfs` run may take before the bound ends it.
/// Why sixty:
///  it makes one batch request to a server on the loopback and asks one question,
///  and sixty is the bound one real-Git run of the harness carries,
///  ten times this host's slowest measured disk stall (4.74 s,
///  `doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`).
const ASKPASS_PROBE_BOUND_SECONDS: &str = "60";

/// Make the recording stand-in in the fixture's root.
fn recording_askpass(fixture: &Fixture) -> Recorder {
    let program: PathBuf = fixture.root.join("askpass");
    let log: PathBuf = fixture.root.join("askpass-questions.txt");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nprintf 'someone\\n'\n",
        log = log.display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        program.as_path(),
        script.as_bytes(),
    );
    return Recorder {
        program,
        log,
    };
}

/// Every question the stand-in password program was asked,
/// in order.
fn questions(log: &Path) -> Vec<String> {
    return std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect();
}

/// What:
///  Run `git-lfs` the way the wrapper's upload does,
///  against the server that demands a login,
///  with the recorder named as the program to ask,
///  and require the recorder's log to hold the question.
/// Why:
///   The controls beside this arm assert that the log stays empty,
///  and an empty log is proof only while the program that writes it can start under the confinement the run is under:
///  a program the confinement refuses leaves the log exactly as empty as the rule does
///  (`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
///  "The tests that would pass with their program refused").
///  The arm starts the same `git-lfs` link the fixture's `bin` holds,
///  which is the path the wrapper's own search finds and the one a profile attaches to,
///  in the same repository and against the same server,
///  so the program that would write the log in the push starts here or nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFileSync(gitLfs, ['push', '--object-id', 'origin', oid], { cwd: repo, env: { GIT_ASKPASS: recorder } });
/// expect(questions(log)).not.toBeEmpty();
/// ```
fn the_recording_program_logs_its_question(
    fixture: &Fixture,
    repo: &Path,
    recorder: &Recorder,
) {
    let mut version_command: std::process::Command = super::support::bounded_for(
        fixture,
        fixture.root.join("bin/git-lfs").as_path(),
        std::ffi::OsStr::new("/usr/bin:/bin"),
        ASKPASS_PROBE_BOUND_SECONDS,
    );
    version_command.arg("version");
    let version_within: Duration = line_bound_of(&version_command).kept;
    let version_output: std::process::Output = output_of_within_bound(&mut version_command, version_within)
        .expect("the positive arm's git-lfs version starts");
    let version_text: String = format!(
        "{}{}",
        String::from_utf8_lossy(version_output.stdout.as_slice()),
        String::from_utf8_lossy(version_output.stderr.as_slice())
    );
    if let Some(refusal) =
        super::real_git_lfs_the_run_requires::version_refusal(version_text.as_str())
    {
        panic!("{refusal}");
    }
    let oid: String = pointer_oid_at(fixture, repo, "HEAD:big.bin");
    // The real Git, never the wrapper: `git-lfs` runs `git` itself, and a PATH that led it to the wrapper would have the
    //  push tested here ask the wrapper instead.
    let mut command: std::process::Command = super::support::bounded_for(
        fixture,
        fixture.root.join("bin/git-lfs").as_path(),
        std::ffi::OsStr::new("/usr/bin:/bin"),
        ASKPASS_PROBE_BOUND_SECONDS,
    );
    command
        .current_dir(repo)
        .env("GIT_ASKPASS", recorder.program.as_os_str())
        .args(["push", "--object-id", "origin", oid.as_str()]);
    // The bound is the one this command's own line states (`ASKPASS_PROBE_BOUND_SECONDS`, through `bounded_for`), read
    //  by the harness's own reader of that line, so this wait ends the probe where the line does.
    let within: Duration = line_bound_of(&command).kept;
    let ran: std::process::Output =
        output_of_within_bound(&mut command, within).expect("the positive arm's git-lfs starts");
    let asked: Vec<String> = questions(recorder.log.as_path());
    assert!(
        !asked.is_empty(),
        "the recording program answered the login this server demands, so its empty log in the control means the rule \
         held rather than that the program never started; git-lfs ended {:?} and wrote: {}",
        ran.status.code(),
        String::from_utf8_lossy(ran.stderr.as_slice())
    );
}

/// A pseudo-terminal the test keeps open:
/// the master end,
/// which nothing writes into,
/// and the slave end,
/// which a child's standard input is made from.
struct Terminal {
    /// Kept open for the child's whole run.
    _master: std::fs::File,
    /// The end the child's standard input is made from.
    slave: std::fs::File,
}

/// Open a new pseudo-terminal.
fn terminal() -> Terminal {
    use std::os::fd::FromRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    // SAFETY: `posix_openpt` returns a descriptor nothing else owns, which `File` takes over at once; the two calls after it
    //  only read or change that descriptor. `O_NOCTTY` keeps the terminal from becoming this test process's own.
    let (master, descriptor): (std::fs::File, libc::c_int) = unsafe {
        let descriptor: libc::c_int = libc::posix_openpt(libc::O_RDWR | libc::O_NOCTTY);
        assert!(descriptor >= 0, "a pseudo-terminal is opened");
        let master: std::fs::File = std::fs::File::from_raw_fd(descriptor);
        assert_eq!(libc::grantpt(descriptor), 0, "the slave is granted");
        assert_eq!(libc::unlockpt(descriptor), 0, "the slave is unlocked");
        (master, descriptor)
    };
    let name: std::ffi::CString =
        crate::support_pipes_and_pseudo_terminals::pseudo_terminal_slave_name(descriptor);
    let slave: std::fs::File = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(name.to_str().expect("a UTF-8 terminal name"))
        .expect("the slave opens");
    return Terminal {
        _master: master,
        slave,
    };
}

/// What:
///  Run one wrapped push whose standard input is `/dev/null`
///  (or a terminal,
/// when `at` is given) and whose process is in a session of its own.
/// Why:
///   The incident's push came from a session with no controlling terminal,
/// and a control that inherited this host's terminal would exercise the other route;
/// the new session makes the control's meaning the same wherever the suite runs.
fn observe_push(
    fixture: &Fixture,
    repo: &Path,
    arguments: &[&str],
    variables: &[(&str, &str)],
    at: Option<&std::fs::File>,
) -> Observed {
    use std::os::unix::process::CommandExt;
    let mut command: std::process::Command =
        super::commit::wrapped_commit(fixture, repo, arguments);
    command
        .envs(variables.iter().copied())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    match at {
        Some(slave) => {
            command.stdin(std::process::Stdio::from(
                slave.try_clone().expect("duplicate the terminal"),
            ));
        }
        None => {
            command.stdin(std::process::Stdio::null());
        }
    }
    // SAFETY: between fork and exec only async-signal-safe calls run: `setsid`, and on the terminal route one `ioctl` on
    //  descriptor 0, which is the terminal the command was given.
    let with_terminal: bool = at.is_some();
    unsafe {
        command.pre_exec(move || {
            libc::setsid();
            if with_terminal {
                libc::ioctl(0, libc::TIOCSCTTY, 0);
            }
            return Ok(());
        });
    }
    let child: std::process::Child = command.spawn().expect("the wrapped push starts");
    // The helper asks `setsid` for a session of its own, which a child in a group `spawn_owned` made could not have,
    //  so its own group is handed to this thread's fixtures here instead.
    own_group(&child);
    let group: libc::pid_t = libc::pid_t::try_from(child.id()).expect("a pid fits the pid type");
    // The push keeps its two pipes, and the control reads both, so this site takes the third shape a
    //  `.wait_with_output()` site may take, with the harness's own wait over both pipes rather than the status alone
    //  (`wait_within`): the child is read where the session it asked for stands, and the wait keeps the bound its own
    //  command's line states (`COMMIT_BOUND_SECONDS`, through `bounded_for`), counted from the child's own start.
    let answer: Answer = wait_under_bound(child, Some(group), line_bound_of(&command), b"");
    let output: std::process::Output = std::process::Output {
        status: answer.status,
        stdout: answer.stdout,
        stderr: answer.stderr,
    };
    assert_ne!(
        std::os::unix::process::ExitStatusExt::signal(&output.status),
        Some(crate::support_observation::TIMED_OUT_SIGNAL),
        "the push hit the fixture's wall-clock bound: {arguments:?}"
    );
    return Observed {
        code: output.status.code(),
        stdout: output.stdout,
        stderr: output.stderr,
    };
}

/// The programs still running whose working directory is inside the fixture,
/// as `"pid:command"`,
/// after waiting a moment for the ones a finished run is ending.
fn processes_under(root: &Path) -> Vec<String> {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let mut found: Vec<String> = Vec::new();
        // What: A system with no `/proc` makes this check fail instead of passing with nothing looked at.
        // Why:  The control's point is that the run left no program behind, and a walk that cannot look would assert exactly
        //  the sentence it was meant to test.
        let entries: std::fs::ReadDir = std::fs::read_dir("/proc")
            .expect("this control needs /proc to look for leftover programs");
        for entry in entries.flatten() {
            let process: PathBuf = entry.path();
            let Ok(cwd) = std::fs::read_link(process.join("cwd")) else {
                continue;
            };
            if !cwd.starts_with(root) {
                continue;
            }
            let command: String = std::fs::read(process.join("cmdline"))
                .unwrap_or_default()
                .split(|byte| {
                    return *byte == 0;
                })
                .map(|word| {
                    return String::from_utf8_lossy(word).into_owned();
                })
                .collect::<Vec<String>>()
                .join(" ");
            found.push(format!("{}:{command}", entry.file_name().to_string_lossy()));
        }
        if found.is_empty() || std::time::Instant::now() > deadline {
            return found;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The second words of a push the incident's form names:
/// an explicit URL destination and a bare refspec.
const URL_FORM_DESTINATION: &str = "refs/heads/fixture-url-form";

/// The ref a push in the incident's form publishes.
fn published_url_form(
    fixture: &Fixture,
    origin: &Path,
) -> String {
    let mut command: std::process::Command = direct(fixture);
    command
        .current_dir(origin)
        .args(["rev-parse", "--verify", "--quiet", URL_FORM_DESTINATION]);
    // The bound is the one the command's own line states (`NATIVE_GIT_BOUND_SECONDS`, the supervisor's shared
    //  backstop), read by the harness's own reader of that line, so this wait ends the query where the line does.
    let within: Duration = line_bound_of(&command).kept;
    let output = output_of_within_bound(&mut command, within).expect("rev-parse starts");
    let text: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
    return if text.is_empty() {
        String::from("absent")
    } else {
        text
    };
}

/// A push nobody typed does not open the desktop password dialog:
/// the LFS server asks for a login,
/// `SSH_ASKPASS` names a recorder,
/// the command's session has no controlling terminal,
/// and the upload fails at once with the login the caller can act on,
/// under the same no-prompt rule a command a person typed runs under.
/// The arm before it shows the recorder answering this server,
/// so the empty log below means the rule held.
#[test]
fn an_unattended_push_without_a_controlling_terminal_never_opens_the_password_dialog() {
    let fixture: Fixture = fixture("lfs-real-no-terminal");
    let Some((repo, origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    server.state.lock().expect("state").login_required = true;
    let recorder: Recorder = recording_askpass(&fixture);
    the_recording_program_logs_its_question(&fixture, repo.as_path(), &recorder);
    std::fs::remove_file(recorder.log.as_path())
        .expect("the arm's log goes before the control reads it");
    let askpass: String = recorder.program.to_string_lossy().into_owned();
    let destination: String = format!("file://{}", origin.display());
    let refspec: String = format!("HEAD:{URL_FORM_DESTINATION}");
    let pushed: Observed = observe_push(
        &fixture,
        repo.as_path(),
        &["push", destination.as_str(), refspec.as_str()],
        &[("SSH_ASKPASS", askpass.as_str())],
        None,
    );
    let stderr: String = stderr_of(&pushed);
    assert!(
        !recorder.log.exists(),
        "the desktop password program was started: {:?}",
        questions(recorder.log.as_path())
    );
    assert_ne!(
        pushed.code,
        Some(0),
        "a login the caller does not have is a failure: {stderr}"
    );
    assert_eq!(
        published_url_form(&fixture, origin.as_path()),
        "absent",
        "nothing was published: {stderr}"
    );
    assert!(server.uploads().is_empty(), "{stderr}");
    assert_eq!(
        processes_under(fixture.root.as_path()),
        Vec::<String>::new(),
        "the run left a program behind"
    );
    // The refusal names the server that asked, from the program's own words, and says how to give it a login.
    let asked: String = format!("the server `127.0.0.1:{}`", server.port);
    assert!(
        stderr.contains(asked.as_str()),
        "the server that asked is named: {stderr}"
    );
    assert!(
        stderr.contains("never lets a command ask") && stderr.contains("credential.helper"),
        "{stderr}"
    );
    assert!(
        stderr.contains("doc/troubleshooting/lfs-credential-in-url.md"),
        "{stderr}"
    );
    assert!(
        stderr.contains("`git-lfs push` exited with status"),
        "the program's own status is kept: {stderr}"
    );
    drop(server);
    remove_settled(&fixture);
}

/// A push a person typed does not open the password dialog either:
/// with a controlling terminal in its session,
/// the same login-requiring server still reaches no password program,
/// because the owner decided on 2026-11-19 that no command the wrapper runs or forwards asks for a credential.
/// One recorder serves both controls of this region,
/// so each carries its own arm showing the recorder answering this server before the control reads its log.
#[test]
fn a_push_with_a_controlling_terminal_never_opens_the_password_dialog() {
    let fixture: Fixture = fixture("lfs-real-terminal");
    let Some((repo, origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    server.state.lock().expect("state").login_required = true;
    let recorder: Recorder = recording_askpass(&fixture);
    the_recording_program_logs_its_question(&fixture, repo.as_path(), &recorder);
    std::fs::remove_file(recorder.log.as_path())
        .expect("the arm's log goes before the control reads it");
    let at: Terminal = terminal();
    let askpass: String = recorder.program.to_string_lossy().into_owned();
    let destination: String = format!("file://{}", origin.display());
    let refspec: String = format!("HEAD:{URL_FORM_DESTINATION}");
    let pushed: Observed = observe_push(
        &fixture,
        repo.as_path(),
        &["push", destination.as_str(), refspec.as_str()],
        &[("SSH_ASKPASS", askpass.as_str())],
        Some(&at.slave),
    );
    let stderr: String = stderr_of(&pushed);
    assert!(
        !recorder.log.exists(),
        "the desktop password program was started at a terminal: {:?}",
        questions(recorder.log.as_path())
    );
    assert_ne!(
        pushed.code,
        Some(0),
        "a login the caller does not have is a failure: {stderr}"
    );
    assert!(
        stderr.contains("never lets a command ask"),
        "the refusal says the wrapper never asks: {stderr}"
    );
    drop(server);
    remove_settled(&fixture);
}

//endregion



/// What:
///  A wrapped push whose `git-lfs` is 3.7.1 and never returns after a server refuses the login is stopped,
///  its message names the program,
///  its version,
///  the refused login and 3.8.0,
///  nothing is published,
///  and the commit stays for the next push.
/// Why:
///  A 3.7.1 that met a refused login never ended in four of four runs on a rented machine
///  (`doc/troubleshooting/git-lfs-3-7-1-never-ends-after-a-server-refuses-the-login.md`);
///  the wrapper's bound must end the push and say what to do,
///  and a later push must publish the same commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = push(); expect(stopped.stderr).toContain('git-lfs'); expect(publishedMain()).toBe('absent');
/// const next = push(); expect(next.code).toBe(0); expect(publishedMain()).toBe(localHead)
/// ```
#[test]
fn a_push_stopped_for_no_progress_names_the_git_lfs_3_7_1_and_the_next_push_publishes_the_commit() {
    const REFUSED_LOGIN_LINE: &str = "too many authentication attempts";
    const DEADLINE_SECONDS: &str = "2";
    let fixture: Fixture = fixture("lfs-real-3-7-1-stopped");
    let Some((repo, origin, server, _content)) = lfs_world(&fixture) else {
        return;
    };
    server.state.lock().expect("state").login_required = true;
    let real: PathBuf = real_lfs_program().expect("the real git-lfs is on PATH");
    let link: PathBuf = fixture.root.join("bin/git-lfs");
    std::fs::remove_file(link.as_path()).expect("the old link goes");
    let source: String = format!(
        "#!/bin/sh\nif [ \"$1\" = version ]; then printf '%s\\n' '{}'; exit 0; fi\n\
         if [ \"$1\" = push ]; then printf '%s\\n' '{}' >&2; exec /usr/bin/sleep 3000; fi\n\
         exec '{}' \"$@\"\n",
        super::real_git_lfs_the_run_requires::GIT_LFS_3_7_1_VERSION_OUTPUT,
        REFUSED_LOGIN_LINE,
        real.display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        link.as_path(),
        source.as_bytes(),
    );
    let local_head: String = super::commit::git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]);
    let stopped: Observed = push_main(
        &fixture,
        repo.as_path(),
        &[("CLI_GIT_PUSH_DEADLINE_SECONDS", DEADLINE_SECONDS)],
    );
    let stderr: String = stderr_of(&stopped);
    assert_ne!(stopped.code, Some(0), "{stderr}");
    for said in [
        "`git-lfs` version 3.7.1",
        "the server refused the login",
        "3.8.0 or later ends by itself",
        "the commits stay saved for the next push",
        "no work is lost",
        "made no progress for 2 seconds and was stopped",
    ] {
        assert!(stderr.contains(said), "{said:?} in {stderr}");
    }
    assert_eq!(
        published_main(&fixture, origin.as_path()),
        "absent",
        "nothing was published: {stderr}"
    );
    assert_eq!(
        super::commit::git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD"]),
        local_head,
        "the local commit is still the same commit"
    );
    std::fs::remove_file(link.as_path()).expect("the stand-in goes");
    std::os::unix::fs::symlink(real.as_path(), link.as_path()).expect("the real program is linked back");
    server.state.lock().expect("state").login_required = false;
    let next: Observed = push_main(&fixture, repo.as_path(), &[]);
    let next_stderr: String = stderr_of(&next);
    assert_eq!(next.code, Some(0), "{next_stderr}");
    assert_eq!(
        published_main(&fixture, origin.as_path()),
        local_head.trim(),
        "the commit stayed and the next push published it: {next_stderr}"
    );
    drop(server);
    remove_settled(&fixture);
}


#[test]
fn lg_probe_real_3_7_1_with_a_login_the_server_refuses() {
    let typed_fixture: Fixture = fixture("lg-probe-cred-typed");
    let Some((typed_repo, typed_origin, typed_server, _content)) = lfs_world(&typed_fixture) else {
        return;
    };
    let downloads: PathBuf = typed_fixture.root.join("lfs-3.7.1");
    std::fs::create_dir_all(downloads.as_path()).expect("download directory");
    let tarball: PathBuf = downloads.join("git-lfs-3.7.1.tar.gz");
    let tarball_text: String = tarball.to_string_lossy().into_owned();
    let downloads_text: String = downloads.to_string_lossy().into_owned();
    let url = "https://github.com/git-lfs/git-lfs/releases/download/v3.7.1/git-lfs-linux-amd64-v3.7.1.tar.gz";
    let downloaded = std::process::Command::new("curl")
        .args(["--fail", "--silent", "--show-error", "--location", "--output", tarball_text.as_str(), url])
        .output()
        .expect("curl starts");
    assert!(downloaded.status.success(), "curl: {}", String::from_utf8_lossy(downloaded.stderr.as_slice()));
    let sums = std::process::Command::new("sha256sum").arg(tarball_text.as_str()).output().expect("sha256sum starts");
    let sums_text = String::from_utf8_lossy(sums.stdout.as_slice()).into_owned();
    let expected_sum = "1c0b6ee5200ca708c5cebebb18fdeb0e1c98f1af5c1a9cba205a4c0ab5a5ec08";
    assert!(sums_text.starts_with(expected_sum), "sha256sum: {sums_text}");
    let unpacked = std::process::Command::new("tar")
        .args(["-xzf", tarball_text.as_str(), "-C", downloads_text.as_str(), "--strip-components=1"])
        .output()
        .expect("tar starts");
    assert!(unpacked.status.success(), "tar: {}", String::from_utf8_lossy(unpacked.stderr.as_slice()));
    let real_3_7_1: PathBuf = downloads.join("git-lfs");
    let version = std::process::Command::new(real_3_7_1.as_path()).arg("version").output().expect("git-lfs version starts");
    let version_text: String = String::from_utf8_lossy(version.stdout.as_slice()).trim().to_owned();
    let link: PathBuf = typed_fixture.root.join("bin/git-lfs");
    std::fs::remove_file(link.as_path()).expect("old link goes");
    std::os::unix::fs::symlink(real_3_7_1.as_path(), link.as_path()).expect("3.7.1 linked");
    typed_server.state.lock().expect("state").login_required = true;
    let store: PathBuf = typed_fixture.root.join("credentials");
    std::fs::write(store.as_path(), format!("http://127.0.0.1:{}\nusername=someone\npassword=secret\n", typed_server.port)).expect("credential store");
    git(&typed_fixture, typed_repo.as_path(), &["config", "credential.helper", format!("store --file {}", store.display()).as_str()]);
    let recorder: Recorder = recording_askpass(&typed_fixture);
    let askpass: String = recorder.program.to_string_lossy().into_owned();
    let destination: String = format!("file://{}", typed_origin.display());
    let refspec: String = format!("HEAD:{URL_FORM_DESTINATION}");
    let typed_started = std::time::Instant::now();
    let pushed: Observed = observe_push(
        &typed_fixture,
        typed_repo.as_path(),
        &["push", destination.as_str(), refspec.as_str()],
        &[("SSH_ASKPASS", askpass.as_str())],
        None,
    );
    let typed_elapsed = typed_started.elapsed();
    let typed_code = pushed.code;
    let typed_stderr = stderr_of(&pushed);
    drop(typed_server);
    remove_settled(&typed_fixture);
    let service_fixture: Fixture = fixture("lg-probe-cred-service");
    let Some((repo, origin, server, content)) = lfs_world(&service_fixture) else {
        return;
    };
    let downloads2: PathBuf = service_fixture.root.join("lfs-3.7.1");
    std::fs::create_dir_all(downloads2.as_path()).expect("download directory");
    let tarball2: PathBuf = downloads2.join("git-lfs-3.7.1.tar.gz");
    let tarball2_text: String = tarball2.to_string_lossy().into_owned();
    let downloads2_text: String = downloads2.to_string_lossy().into_owned();
    let downloaded2 = std::process::Command::new("curl")
        .args(["--fail", "--silent", "--show-error", "--location", "--output", tarball2_text.as_str(), url])
        .output()
        .expect("curl starts");
    assert!(downloaded2.status.success());
    let unpacked2 = std::process::Command::new("tar")
        .args(["-xzf", tarball2_text.as_str(), "-C", downloads2_text.as_str(), "--strip-components=1"])
        .output()
        .expect("tar starts");
    assert!(unpacked2.status.success());
    let real2: PathBuf = downloads2.join("git-lfs");
    let link2: PathBuf = service_fixture.root.join("bin/git-lfs");
    std::fs::remove_file(link2.as_path()).expect("old link goes");
    std::os::unix::fs::symlink(real2.as_path(), link2.as_path()).expect("3.7.1 linked");
    server.state.lock().expect("state").login_required = true;
    let store2: PathBuf = service_fixture.root.join("credentials");
    std::fs::write(store2.as_path(), format!("http://127.0.0.1:{}\nusername=someone\npassword=secret\n", server.port)).expect("credential store");
    git(&service_fixture, repo.as_path(), &["config", "credential.helper", format!("store --file {}", store2.display()).as_str()]);
    std::fs::write(repo.join("second.bin"), [content.as_slice(), b"second"].concat()).expect("second.bin");
    let added: Observed = observe(
        &mut super::commit::wrapped_commit(&service_fixture, repo.as_path(), &["add", "--", "second.bin"]),
        b"",
    );
    assert_eq!(added.code, Some(0), "{}", stderr_of(&added));
    let service_started = std::time::Instant::now();
    let landed: Observed = observe(
        &mut super::commit::wrapped_commit(
            &service_fixture,
            repo.as_path(),
            &["commit", "--quiet", "--message=second", "--", "second.bin"],
        ),
        b"",
    );
    let landed_stderr = stderr_of(&landed);
    let report = super::support::push_report(repo.as_path(), landed_stderr.as_str());
    let service_elapsed = service_started.elapsed();
    let landed_code = landed.code;
    let origin_main = published_main(&service_fixture, origin.as_path());
    panic!(
        "LG PROBE version=[{version_text}]\nLG PROBE typed elapsed={typed_elapsed:?} code={typed_code:?} stderr=[{typed_stderr}]\nLG PROBE service elapsed={service_elapsed:?} code={landed_code:?} origin_main=[{origin_main}] report=[{report}]"
    );
}
