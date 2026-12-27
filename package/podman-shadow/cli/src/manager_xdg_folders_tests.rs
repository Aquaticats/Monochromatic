//! Tests of reading the manager's environment from a D-Bus reply body
//! and of the bound on a manager that never answers.

/// Import the open folder whose descriptor makes a short spelling of the socket path.
use std::fs::File;
/// Import the descriptor accessor that spells the folder as `/proc/self/fd/<n>`.
use std::os::fd::AsRawFd;
/// Import the Unix socket listener and stream the silent manager uses.
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the span and the instant the bound is measured with.
use std::time::{
    Duration,
    Instant,
};

/// Import the answer bound,
/// the question against a named socket,
/// the reply reader and the usual folders.
use super::{
    ANSWER_LIMIT,
    ManagerXdgFolders,
    ask_the_accounts_manager_at,
    read_environment,
};
/// Import the disposable folder of one test.
use crate::lean::test_support::scratch;

/// A hand-built reply body for a `v` holding `as`:
/// one variant signature and two strings.
fn body_of(values: &[&str]) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::new();
    body.push(2);
    body.extend(b"as");
    body.push(0);
    while body.len() % 4 != 0 {
        body.push(0);
    }
    let length_at: usize = body.len();
    body.extend([0; 4]);
    while body.len() % 4 != 0 {
        body.push(0);
    }
    let content_start: usize = body.len();
    for value in values {
        while body.len() % 4 != 0 {
            body.push(0);
        }
        body.extend(u32::try_from(value.len()).expect("short").to_le_bytes());
        body.extend(value.as_bytes());
        body.push(0);
    }
    let content_length: u32 =
        u32::try_from(body.len() - content_start).expect("short array content");
    body[length_at..length_at + 4].copy_from_slice(&content_length.to_le_bytes());
    return body;
}

#[test]
fn an_environment_variant_is_read_as_its_entries() {
    let body: Vec<u8> = body_of(&["HOME=/home/person", "XDG_RUNTIME_DIR=/run/user/1000"]);
    assert_eq!(
        read_environment(&body, 0),
        Some(vec![
            String::from("HOME=/home/person"),
            String::from("XDG_RUNTIME_DIR=/run/user/1000"),
        ])
    );
}

#[test]
fn a_reply_of_another_type_is_refused() {
    let mut body: Vec<u8> = body_of(&["HOME=/home/person"]);
    body[1] = b's';
    assert_eq!(read_environment(&body, 0), None);
}

/// What:
/// `fn silent_manager(root: &Path) -> (File, PathBuf, std::thread::JoinHandle<UnixStream>)` binds a socket that
/// accepts one connection and never writes a byte,
/// and hands back its stream.
/// Why:
/// It is the manager that does not answer,
/// and the open folder is kept so its `/proc/self/fd/<n>` spelling of the socket path stays valid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function silentManager(root: string): [FileHandle, string, Promise<Socket>] { const folder = openSync(root); const path = `/proc/self/fd/${folder}/private`; const listener = createServer(); listener.listen(path); const accepted = new Promise<Socket>((resolve) => listener.once('connection', resolve)); return [folder, path, accepted]; }
/// ```
fn silent_manager(root: &Path) -> (File, PathBuf, std::thread::JoinHandle<UnixStream>) {
    let folder: File = File::open(root).expect("open the socket folder");
    let path: PathBuf = PathBuf::from(format!("/proc/self/fd/{}/private", folder.as_raw_fd()));
    let listener: UnixListener = UnixListener::bind(&path).expect("bind the silent manager socket");
    let thread: std::thread::JoinHandle<UnixStream> = std::thread::spawn(move || {
        let (stream, _address) = listener.accept().expect("accept the question");
        return stream;
    });
    return (folder, path, thread);
}

#[test]
fn a_manager_that_never_answers_ends_after_the_bound() {
    let root: tempfile::TempDir = scratch();
    let (folder, path, thread) = silent_manager(root.path());
    let started: Instant = Instant::now();
    let answer: Option<ManagerXdgFolders> = ask_the_accounts_manager_at(&path, 1000);
    let elapsed: Duration = started.elapsed();
    let held: UnixStream = thread.join().expect("the accepting thread");
    assert!(
        answer.is_none(),
        "a manager that says nothing must answer nothing"
    );
    assert!(
        elapsed <= ANSWER_LIMIT * 4,
        "the question waited {elapsed:?}, past the bound of {ANSWER_LIMIT:?}"
    );
    drop(held);
    drop(folder);
}

/// What:
/// `fn a_real_user_manager_answers_the_question_within_the_bound()` asks a running user manager,
/// named by
/// `PODMAN_SHADOW_MANAGER_SOCKET` and `PODMAN_SHADOW_MANAGER_UID`,
/// for its XDG folders.
/// Why:
/// The other tests decode hand-built replies;
/// this one checks the real exchange against a real user manager in a container,
/// and runs only under `--ignored` with those variables set.
#[test]
#[ignore = "asks a real user manager; run in a container with PODMAN_SHADOW_MANAGER_SOCKET and PODMAN_SHADOW_MANAGER_UID"]
fn a_real_user_manager_answers_the_question_within_the_bound() {
    let socket: PathBuf =
        PathBuf::from(std::env::var("PODMAN_SHADOW_MANAGER_SOCKET").expect("the socket variable"));
    let uid: u32 = std::env::var("PODMAN_SHADOW_MANAGER_UID")
        .expect("the uid variable")
        .parse()
        .expect("a number");
    let expected_runtime: PathBuf = socket
        .parent()
        .and_then(|systemd| return systemd.parent())
        .map(Path::to_path_buf)
        .expect("the runtime folder above systemd/private");
    let started: Instant = Instant::now();
    let answer: Option<ManagerXdgFolders> = ask_the_accounts_manager_at(&socket, uid);
    let elapsed: Duration = started.elapsed();
    let folders: ManagerXdgFolders = answer.expect("the manager answered");
    assert_eq!(folders.runtime_dir, Some(expected_runtime), "{folders:?}");
    assert!(
        elapsed <= ANSWER_LIMIT * 4,
        "the question waited {elapsed:?}, past the bound of {ANSWER_LIMIT:?}"
    );
    println!("the manager question took {elapsed:?}");
}

#[test]
fn a_path_that_is_not_a_socket_answers_nothing_at_once() {
    let root: tempfile::TempDir = scratch();
    let plain: PathBuf = root.path().join("plain");
    std::fs::write(&plain, "not a socket").expect("write the plain file");
    let started: Instant = Instant::now();
    let answer: Option<ManagerXdgFolders> = ask_the_accounts_manager_at(&plain, 1000);
    let elapsed: Duration = started.elapsed();
    assert!(answer.is_none());
    assert!(elapsed < ANSWER_LIMIT, "the question took {elapsed:?}");
    let missing: PathBuf = root.path().join("missing");
    assert!(
        ask_the_accounts_manager_at(&missing, 1000).is_none(),
        "a missing socket"
    );
}
