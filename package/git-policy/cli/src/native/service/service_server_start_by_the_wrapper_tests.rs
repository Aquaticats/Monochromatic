//! Controls of the one start of a worktree's service:
//! the starter marker,
//! its takeover when its owner is gone,
//! and the greeting that says a service is there.

use super::*;

/// What:
///  A folder of this test's own,
///  short enough for a socket path.
/// Why:
///  A socket path holds about a hundred bytes,
///  which a fixture root the person points the tests at would not leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = join(home, 'temp/agent', `ss-${process.pid}-${name}`);
/// ```
fn folder(name: &str) -> PathBuf {
    let home: PathBuf =
        PathBuf::from(std::env::var_os("HOME").expect("a home directory for the short folder"));
    let directory: PathBuf = home
        .join("temp/agent")
        .join(format!("ss-{}-{name}", std::process::id()));
    let _stale: std::io::Result<()> = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("a folder short enough for a socket path");
    return directory;
}

/// What:
///  One taker of the marker wins and a second finds it held.
/// Why:
///  Two commands that both found no service must not both start one;
///  the marker is the one publication the kernel grants to a single process.
#[test]
fn one_taker_of_the_marker_wins() {
    let root: PathBuf = folder("marker");
    let marker: PathBuf = root.join("3f9a.starting");
    let first: StarterMarker = StarterMarker::take(marker.as_path())
        .expect("the marker is created")
        .expect("the first command takes the marker");
    assert!(
        StarterMarker::take(marker.as_path())
            .expect("the marker is there")
            .is_none(),
        "the second command finds it held"
    );
    drop(first);
    assert!(!marker.exists(), "the marker goes when the start is over");
    assert!(
        StarterMarker::take(marker.as_path())
            .expect("the marker is created")
            .is_some(),
        "and the next start takes it again"
    );
}

/// What:
///  A marker whose owner is gone is nobody's and is taken over.
/// Why:
///  A command killed between the marker and the greeting must not block every later start;
///  a process number the kernel has since given to another process is no owner either,
///  which is why the birth identity is what the marker holds.
#[test]
fn a_marker_whose_owner_is_gone_is_taken_over() {
    let root: PathBuf = folder("takeover");
    let marker: PathBuf = root.join("3f9a.starting");
    std::fs::write(marker.as_path(), "1 linux:000000\n").expect("a killed command's marker");
    assert!(
        !holder_is_alive(marker.as_path()),
        "the marker names no living process"
    );
    assert!(
        StarterMarker::take(marker.as_path())
            .expect("the marker is created")
            .is_some(),
        "the next start takes it"
    );
}

/// What:
///  A marker a live command holds is left alone,
///  by its own text and by the takeover.
/// Why:
///  The takeover asks whether the marker names a live command before it takes the place,
///  and a marker removed by path alone would let a second command start beside the first.
#[test]
fn a_marker_a_live_command_holds_is_not_taken() {
    let root: PathBuf = folder("live-owner");
    let marker: PathBuf = root.join("3f9a.starting");
    let held: StarterMarker = StarterMarker::take(marker.as_path())
        .expect("the marker is created")
        .expect("this control takes the marker");
    assert!(
        holder_is_alive(marker.as_path()),
        "the marker this control holds names a live process"
    );
    assert!(
        StarterMarker::take(marker.as_path())
            .expect("the marker is there")
            .is_none(),
        "a marker a live command holds is nobody else's"
    );
    drop(held);
}

/// What:
///  Nothing at an address answers,
///  and a service that greets does.
/// Why:
///   The greeting is what tells this service from a file someone left at its address.
#[test]
fn only_a_service_that_greets_answers() {
    let root: PathBuf = folder("greeting");
    let socket: PathBuf = root.join("3f9a.sock");
    assert!(
        !answered(&Bind::Path(socket.to_path_buf())),
        "nothing at a path that is not there answers"
    );
    let listener: std::os::unix::net::UnixListener =
        std::os::unix::net::UnixListener::bind(socket.as_path()).expect("a socket");
    assert!(
        !answered(&Bind::Path(socket.to_path_buf())),
        "a connection nothing answers on is not a greeting"
    );
    let line: String = format!(
        "{}\n",
        crate::service_protocol_encode_messages_to_lines::encode_service(
            &crate::service_protocol::ServiceMessage::Welcome {
                version: crate::service_protocol::PROTOCOL_VERSION,
                release: Some(String::from("test"))
            }
        )
    );
    let greeter = std::thread::spawn(move || {
        use std::io::Write;
        // Every connection is greeted, because the probes before the start left connections nobody read. The loop greets a few
        //  and ends, so a greeter that accepted for ever would not hold this test at its join.
        for _connection in 0..4 {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let _sent = stream.write_all(line.as_bytes());
            std::thread::sleep(Duration::from_millis(20));
        }
    });
    assert!(
        waits_for_a_greeting(&Bind::Path(socket.clone()), START_WAIT),
        "a service that greets answers"
    );
    // The greeter's thread ends by itself, and a control that waited for it would wait on the socket it still holds.
    std::mem::forget(greeter);
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(root.as_path());
}

/// A wait with no service ends at its bound and does not hang.
#[test]
fn a_wait_with_nothing_at_the_address_ends_at_its_bound() {
    let root: PathBuf = folder("wait");
    let began: Instant = Instant::now();
    assert!(!waits_for_a_greeting(
        &Bind::Path(root.join("none.sock")),
        Duration::from_millis(50)
    ));
    assert!(
        began.elapsed() < Duration::from_secs(5),
        "the bound is the bound"
    );
}

/// What:
///  A command that finds an address accepting but greeting nothing starts no server and keeps waiting.
/// Why:
///   A service that is recovering,
///  starved or stopped in a debugger holds its address and says nothing;
///  a server started beside it could not bind and would exit,
///  and the command would report a start that did not greet while a live service was there all along.
///  The waiting is what makes the address's silence safe:
///  the command's own ceiling bounds it.
#[test]
fn a_command_waits_at_an_address_that_accepts_and_greets_nothing() {
    let root: PathBuf = folder("waits-while-silent");
    let socket: PathBuf = root.join("3f9a.sock");
    // A service that holds the address, accepts every connection, and greets nothing: alive and slow.
    let silent: std::os::unix::net::UnixListener =
        std::os::unix::net::UnixListener::bind(socket.as_path()).expect("the service's address");
    let holding = std::thread::spawn(move || {
        let mut held: Vec<std::os::unix::net::UnixStream> = Vec::new();
        while let Ok((stream, _)) = silent.accept() {
            held.push(stream);
            if held.len() > 16 {
                break;
            }
        }
    });
    let server: ServerToStart = server_at(root.as_path(), socket.clone());
    let began: Instant = Instant::now();
    let attempt: StartAttempt = start(&server);
    assert_eq!(
        attempt,
        StartAttempt::AnotherCommandStartsIt,
        "the command waits for the service that is there"
    );
    // Two greeting reads precede the decision, so the wait is seconds at most and never the start wait a spawned server
    //  would be given.
    assert!(
        began.elapsed() < Duration::from_secs(4),
        "it returns in seconds, not after a start wait: {:?}",
        began.elapsed()
    );
    assert!(
        !server.log().exists(),
        "no server was started beside the live one"
    );
    let _removed: std::io::Result<()> = std::fs::remove_file(socket.as_path());
    std::mem::forget(holding);
}

/// What:
///  A server to start at `socket`,
///  whose program runs and exits without binding.
/// Why:
///  Nothing about these controls then depends on the wrapper:
///  what is started is a program of the machine's own,
///  and the address is what the control judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const server = { address: { path: socket }, directory: socketFolder, runtimeDir: root, instance: '3f9a', gitDir: join(root, 'repo/.git'), journal: join(root, 'journal'), git: '/usr/bin/git', program: '/bin/true' };
/// ```
fn server_at(
    root: &Path,
    socket: PathBuf,
) -> ServerToStart {
    let directory: PathBuf = socket.parent().map(Path::to_path_buf).unwrap_or_else(|| {
        return root.to_path_buf();
    });
    return ServerToStart {
        address: Bind::Path(socket),
        directory,
        runtime_dir: root.to_path_buf(),
        instance: String::from("3f9a"),
        git_dir: root.join("repo").join(".git"),
        journal: root.join("journal"),
        git: PathBuf::from("/usr/bin/git"),
        program: PathBuf::from("/bin/true"),
    };
}

/// What:
///  A start whose program exits without binding reports the file its output went to,
///  inside the bound it was given.
/// Why:
///  The one failure left on the commit path is a service the wrapper started that never came up,
///  and the only record of why is that file.
#[test]
fn a_start_that_cannot_greet_names_its_log_within_its_bound() {
    let root: PathBuf = folder("no-greeting");
    let socket: PathBuf = root.join("3f9a.sock");
    let server: ServerToStart = server_at(root.as_path(), socket);
    let bound: Duration = Duration::from_millis(400);
    let began: Instant = Instant::now();
    let attempt: StartAttempt = start_within(&server, bound);
    let took: Duration = began.elapsed();
    assert_eq!(
        attempt,
        StartAttempt::DidNotGreet(server.log()),
        "the start names the file the program's output went to"
    );
    assert!(
        took < bound + Duration::from_secs(2),
        "the start spends the bound it was given ({took:?})"
    );
    assert!(
        server.log().exists(),
        "the file the output went to is there, which is what the message sends a person to"
    );
}
