//! What:
//!  The real commit service under the two states the decision record names:
//!  no open file left,
//!  and ending while it still waits for work it began.
//! Why:
//!  The decision says a server takes a connection and says something to it within a short time,
//!  whatever else it is doing,
//!  and a client never sits in front of a door nobody opens.
//!  A service with no descriptor in reserve only sleeps on its failed accept,
//!  and a commit that arrives after the stop was recorded is queued and never answered,
//!  so both states leave the client silent until the process ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const service = startBuiltService(); fillItsDescriptors(); expect(await probe(service)).toSayUnavailable();
//! ```

/// Import the fixture helper that makes a disposable directory.
/// What:
///  `fixture` builds a throwaway fixture root and its wrapper link.
///  Its sibling `Fixture` is the type it returns.
/// Why:
///  Every control here runs against a fixture of its own and removes it at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './support_fixture_directories.ts';
/// ```
use crate::support_fixture_directories::fixture;
/// Import the fixture type.
/// What:
///  `Fixture` holds the disposable directory,
/// its wrapper link and its service state.
///  Its sibling `&Fixture` borrows it.
/// Why:
///  The controls pass the fixture to the helper that starts a service and to the one that removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Fixture } from './support_fixture_service.ts';
/// ```
use crate::support_fixture_service::Fixture;
/// Import the open-file limit setter.
/// What:
///  `LimitKind` names a resource limit and its `lift_for` changes a running process's soft and hard limits.
///  Its sibling `apply` sets a limit before a child starts.
/// Why:
///  The service raises its soft open-file limit to its hard one at start,
///  so the control lowers the running service's limit after it serves to reach no open file left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LimitKind } from './binary_support_resource_limits.ts';
/// ```
use crate::support_resource_limits::LimitKind;
/// Import the process starter that owns the child's process group.
/// What:
///  `spawn_owned` starts a child in a group of its own and records the group with this test process.
///  Its sibling `Command::spawn` leaves the child in the test process's group.
/// Why:
///  The service process must end with its control and must not outlive a panicking assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnOwned } from '@monochromatic-dev/test-process-owner';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
/// Import the bounded child wait.
/// What:
///  `wait_within` waits for a child under a deadline and kills it at the bound.
///  Its sibling `Child::wait` waits with no end.
/// Why:
///  A service or client that fails to end must fail the control at its bound instead of holding the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// Import the service message decoder.
/// What:
///  `decode_service` turns one line of the service's protocol into a `ServiceMessage`.
///  Its sibling `encode_service` writes one.
/// Why:
///  The controls read the real service's greeting and its refusal by the protocol's own shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeService } from './service_protocol_decode_service_answers.ts';
/// ```
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_decode_service_answers::decode_service;
/// Import the client message encoder.
/// What:
///  `encode_client` writes one client message as a protocol line.
///  Its sibling `encode_service` writes the other direction.
/// Why:
///  The probes send the same commit line a command sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { encodeClient } from './service_protocol_encode_client_messages.ts';
/// ```
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_client_messages::encode_client;
/// Import the protocol's message shapes and failure codes.
/// What:
///  `ClientMessage`,
/// `CommitRequest`,
/// `FailureCode`,
/// `Change`,
/// `ALLOWED_MODES` and `ServiceMessage` are the structs the protocol carries.
///  Their sibling `PROTOCOL_VERSION` is the number this build announces.
/// Why:
///  The controls build a commit line and compare the answer with `Failed` and `Unavailable`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ALLOWED_MODES, ClientMessage, CommitRequest, FailureCode, ServiceMessage } from './service_protocol_messages_and_name_checks.ts';
/// ```
use monochromatic_waits_logs_and_checksums::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ALLOWED_MODES,
    Change,
    ClientMessage,
    CommitRequest,
    FailureCode,
    ServiceMessage,
};
/// Import the reference name constructor.
/// What:
///  `RefName::from_text` wraps a branch name the protocol checks.
///  Its sibling `RefName` is the wrapper itself.
/// Why:
///  A commit request names its branch `refs/heads/main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefName } from './ref_name.ts';
/// ```
use monochromatic_waits_logs_and_checksums::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName;
/// Import the socket path helper.
/// What:
///  `socket_for` builds the socket path of one worktree's service instance.
///  Its sibling `Bind` is another way to name the address.
/// Why:
///  The shared check starts the service at the path the wrapper's client computes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { socketFor } from './service_instance.ts';
/// ```
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_for;
/// Import a socket address for an abstract name.
/// What:
///  `SocketAddrExt::from_abstract_name` builds the Linux abstract address of a Unix socket.
///  Its sibling is a socket bound to a path.
/// Why:
///  The service of the first control listens on an abstract name,
/// so it leaves no socket file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new net.Server().listen('\\0name')`.
/// ```
use std::os::linux::net::SocketAddrExt;
/// Import buffered reading of a socket.
/// What:
///  `BufRead` and `BufReader` read one protocol line at a time.
///  Their sibling `Read` reads raw bytes.
/// Why:
///  Both the service's greeting and its answer are newline-terminated lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `readline.createInterface({ input: socket })`.
/// ```
use std::io::{
    BufRead,
    BufReader,
    Write,
};
/// Import Unix socket types.
/// What:
///  `SocketAddr` is an abstract or path address and `UnixStream` is a connected client socket.
///  Their sibling `UnixListener` is the server's door.
/// Why:
///  The controls connect to the real service as a client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import net from 'node:net';
/// ```
use std::os::unix::net::{
    SocketAddr,
    UnixStream,
};
/// Import path types.
/// What:
///  `Path` borrows a filesystem path and `PathBuf` owns one.
///  Their sibling `str` is path text without filesystem methods.
/// Why:
///  The helper builds a commit request naming a repository and a branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `string`.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import child process types.
/// What:
///  `Command` describes a program start and `Child` is a started program;
/// `Stdio` sets its streams.
///  Their sibling is a bare process number.
/// Why:
///  The controls start the built service and the stalling client as children they own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn, type ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    Stdio,
};
/// Import the shared server check and its connection types.
/// What:
///  `a_server_always_takes_connections` runs one real server through the six states of the decision,
///  with `ServerUnderCheck` holding the caller's steps and `ServerConnection` a client's connection.
///  Its sibling `ServerAnswer` is what the client met.
/// Why:
///  The commit service's controls use the shared check now that it is on main.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aServerAlwaysTakesConnections, type ServerUnderCheck } from 'a-server-always-takes-connections';
/// ```
use a_server_always_takes_connections::{
    ServerAnswer,
    ServerConnection,
    ServerUnderCheck,
    a_server_always_takes_connections,
};
/// Import atomic counters.
/// What:
///  `AtomicUsize` is a count shared between closures and `Ordering` sets the memory order.
///  Its sibling `AtomicBool` is a flag.
/// Why:
///  The shared check calls the start closure once per state,
/// and each state needs its own journal folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a plain object counter.
/// ```
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// Import time types.
/// What:
///  `Duration` is a span and `Instant` is a clock reading.
///  Their sibling `SystemTime` is the wall clock that can step.
/// Why:
///  Every wait is bounded and every "within a second" is measured with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Date.now()` and milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};
/// Import the edited repository helper,
/// the served command builder and the service launcher with a log.
/// What:
///  `edited_repository` makes a repository with one edited file,
///  `served` builds a wrapped command against a named runtime directory,
///  and `service_with_git_and_variables_in_log` starts the service with a named Git and a log file.
///  Their sibling `stalling_git` below makes the Git that pauses at the branch write.
/// Why:
///  The ending control needs a landing still in flight so the service stays alive after the stop was recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { editedRepository, served, serviceWithGitInLog } from './binary_client_service_tests.ts';
/// ```
use super::client_service::{
    edited_repository,
    served,
    service_with_git_and_variables_in_log,
};
/// Import the fixture removal that waits for a landing's last write.
/// What:
///  `remove_settled` retries removing a fixture root until no child writes there.
///  Its sibling `std::fs::remove_dir_all` fails at once when an entry is still arriving.
/// Why:
///  A service stopped while landing may leave a Git child finishing for a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeSettled } from './commit.ts';
/// ```
use super::commit::remove_settled;

/// The longest a control waits for a state it started,
/// far beyond what a healthy run needs,
/// so only a hang reaches it.
const PATIENCE: Duration = Duration::from_secs(60);

/// How long the service must keep its open descriptor count unchanged before the control takes that count as its fully started set.
/// Why:
///  The service starts its acceptor before it finishes reading its journal and starting its work loops,
///  so a count taken at the first greeting still grows;
///  a steady count over this window is the state the control lowers the limit from.
const STARTUP_SETTLED_FOR: Duration = Duration::from_millis(500);

/// The longest a new client waits for the service's word in the states the decision names.
/// It is the second the task's result gives the command to hear a word.
const A_WORD_INSIDE: Duration = Duration::from_secs(1);

/// How many connections the control holds open above the service's settled descriptor count.
/// It is more than one so the service is already serving other clients when the probe arrives.
const CLIENTS_UNTIL_FULL: usize = 4;

/// A service process this control owns and kills when the control ends.
/// Its sibling is a bare `Child`,
/// which leaves its process running when an assertion unwinds.
struct Held {
    /// The process,
    /// taken by `Drop` so the wait that reaps it can own it.
    child: Option<Child>,
}

impl Drop for Held {
    fn drop(&mut self) {
        // What: `take` moves the child out of the hold, since `wait_within` needs the child itself.
        // Why:  the hold must end the service on every path, including a panic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = this.child; this.child = undefined; if (child) { child.kill(); waitWithin(child, PATIENCE); }
        // ```
        let Some(mut child) = self.child.take() else {
            return;
        };
        let _killed = child.kill();
        let _waited: std::io::Result<std::process::ExitStatus> = wait_within(child, PATIENCE);
    }
}

/// A connection to the abstract socket named `name`.
fn connect(name: &str) -> std::io::Result<UnixStream> {
    let socket: SocketAddr = SocketAddr::from_abstract_name(name.as_bytes())?;
    return UnixStream::connect_addr(&socket);
}

/// The number of open descriptors of the process `pid`.
fn open_descriptors_of(pid: u32) -> usize {
    return std::fs::read_dir(format!("/proc/{pid}/fd"))
        .expect("the service's descriptors")
        .count();
}

/// The smallest descriptor number the process `pid` does not hold.
/// Why:
///  `RLIMIT_NOFILE` bounds descriptor numbers,
/// not the count of open ones,
///  so a limit made from the count leaves a gap below it free and an accept succeeds beside the limit.
fn lowest_free_descriptor(pid: u32) -> usize {
    let mut held: Vec<usize> = std::fs::read_dir(format!("/proc/{pid}/fd"))
        .expect("the service's descriptors")
        .flatten()
        .filter_map(|entry| return entry.file_name().to_string_lossy().parse().ok())
        .collect();
    held.sort_unstable();
    let mut next: usize = 0;
    for number in held {
        if number == next {
            next += 1;
        } else if number > next {
            break;
        }
    }
    return next;
}

/// Waits until the service's open descriptor count stays one number for `STARTUP_SETTLED_FOR`,
/// and answers that number.
fn settled_open_descriptors(pid: u32) -> usize {
    let began: Instant = Instant::now();
    let mut last: usize = open_descriptors_of(pid);
    let mut unchanged_since: Instant = Instant::now();
    loop {
        assert!(
            began.elapsed() < PATIENCE,
            "the service's open descriptor count never settled"
        );
        std::thread::sleep(Duration::from_millis(50));
        let now: usize = open_descriptors_of(pid);
        if now != last {
            last = now;
            unchanged_since = Instant::now();
            continue;
        }
        if unchanged_since.elapsed() >= STARTUP_SETTLED_FOR {
            return last;
        }
    }
}

/// Starts the built service on an abstract socket named `name` and waits for its first greeting.
fn start_built_service(
    fixture: &Fixture,
    name: &str,
) -> Held {
    let journal: PathBuf = fixture.root.join("journal");
    let mut command: Command = crate::support_fixture_service_start::service_command();
    command
        .args(["--journal"])
        .arg(journal)
        .args(["--abstract", name]);
    let child: Child = spawn_owned(&mut command).expect("the service starts");
    let held: Held = Held {
        child: Some(child),
    };
    let began: Instant = Instant::now();
    let stream: UnixStream = loop {
        match connect(name) {
            Ok(stream) => break stream,
            Err(_) => {
                assert!(began.elapsed() < PATIENCE, "the service never listened");
                std::thread::sleep(Duration::from_millis(10));
            }
        }
    };
    let _timeout = stream.set_read_timeout(Some(PATIENCE));
    let mut line: String = String::new();
    let read: std::io::Result<usize> = BufReader::new(stream).read_line(&mut line);
    assert!(
        read.is_ok_and(|count| return count > 0)
            && matches!(
                decode_service(line.trim_end_matches('\n')),
                Ok(ServiceMessage::Welcome { .. })
            ),
        "the service greets the control: {line}"
    );
    return held;
}

/// Reads one protocol line from `reader` within `bound`,
/// and answers it or says that no line arrived.
fn line_within(
    reader: &mut BufReader<UnixStream>,
    bound: Duration,
) -> Option<ServiceMessage> {
    let _timeout = reader.get_ref().set_read_timeout(Some(bound));
    let mut line: String = String::new();
    let read: std::io::Result<usize> = reader.read_line(&mut line);
    if !read.is_ok_and(|count| return count > 0) {
        return None;
    }
    return decode_service(line.trim_end_matches('\n')).ok();
}

/// A commit request of the protocol's shape naming `repository`.
/// Why a stand-in body:
///  the controls need a commit line the protocol reads,
/// and the service refuses it before reading its objects.
fn a_commit_request(
    id: &str,
    repository: &Path,
) -> CommitRequest {
    let git_dir: PathBuf = repository.join(".git");
    return CommitRequest {
        id: id.to_string(),
        repository: repository.to_path_buf(),
        common_dir: git_dir.clone(),
        git_dir: git_dir.clone(),
        reference: RefName::from_text("refs/heads/main"),
        base: "a".repeat(40),
        changes: vec![Change {
            path: PathBuf::from("a.txt"),
            mode: ALLOWED_MODES[0],
            blob: Some("b".repeat(40)),
        }],
        message: format!("message of {id}\n"),
        author: None,
        committer: String::from("T <t@example.invalid> 1793535889 +0000"),
        amend: false,
        tree: None,
        commit: None,
        cleanup: None,
        index: git_dir.join("index"),
        scratch: git_dir
            .join("monochromatic-git-policy-cli-scratch")
            .join(format!("monochromatic-git-policy-cli-service-{id}-0")),
        shadow: None,
        captured: 0,
        holder: String::new(),
        programs: None,
        staging: None,
        named_paths: Vec::new(),
    };
}

/// Sends a commit and waits at most `bound` for the service's answer.
fn answer_to_a_commit(
    stream: &UnixStream,
    reader: &mut BufReader<UnixStream>,
    id: &str,
    repository: &Path,
    bound: Duration,
) -> (Option<ServiceMessage>, Duration) {
    let mut line: String = encode_client(&ClientMessage::Commit(Box::new(a_commit_request(
        id, repository,
    ))));
    line.push('\n');
    let began: Instant = Instant::now();
    (&*stream)
        .write_all(line.as_bytes())
        .expect("the commit line reaches the service");
    let answer: Option<ServiceMessage> = line_within(reader, bound);
    return (answer, began.elapsed());
}

/// What:
///  A client that arrives when the service has no open file left hears its greeting and its `Unavailable` refusal inside a second,
///  and the service keeps that answer for the next client too.
/// Why:
///  Without a descriptor in reserve the failed accept only logs and sleeps,
///  so the client in the queue hears nothing until the pressure passes.
///  The control fills the real service to its own open-file limit,
///  sends one warm-up probe,
///  then probes it twice with a commit
///  and expects `Failed` `Unavailable` with no id both times after the greeting.
///  Its descriptor is filled by clients accepted before the limit,
///  so the probes meet the failed accept of the state itself.
///  A server blocked in `accept` keeps its old limit for that one call,
///  so the warm-up probe absorbs any connection the old limit still accepts
///  and leaves the next `accept` call under the lowered limit.
#[test]
fn a_client_hears_the_service_when_it_has_no_open_file_left() {
    let fixture: Fixture = fixture("service-no-open-file");
    let name: String = format!("cs-serve-open-{}", std::process::id());
    let service: Held = start_built_service(&fixture, name.as_str());
    let pid: u32 = service.child.as_ref().expect("the service is held").id();
    let mut held: Vec<UnixStream> = Vec::new();
    for _ in 0..CLIENTS_UNTIL_FULL {
        let stream: UnixStream = connect(name.as_str()).expect("a client before the limit");
        let _timeout = stream.set_read_timeout(Some(PATIENCE));
        assert!(
            matches!(
                line_within(
                    &mut BufReader::new(stream.try_clone().expect("a second handle")),
                    PATIENCE,
                ),
                Some(ServiceMessage::Welcome { .. })
            ),
            "the service greets a client before its descriptor limit"
        );
        held.push(stream);
    }
    let full: usize = settled_open_descriptors(pid);
    let first_free: usize = lowest_free_descriptor(pid);
    let limit: u64 = u64::try_from(first_free).expect("a small descriptor count");
    LimitKind::OpenFiles.lift_for(pid, limit, limit).expect(
        "the control lowers the service's open-file limit to the first free descriptor number",
    );
    assert_eq!(
        lowest_free_descriptor(pid),
        first_free,
        "no descriptor number below the service's limit is free"
    );
    let warm_id: &str = "no-open-file-warm";
    let warm_stream: UnixStream = connect(name.as_str()).expect("the warm probe connects");
    let mut warm_reader: BufReader<UnixStream> = BufReader::new(
        warm_stream
            .try_clone()
            .expect("a second handle on the warm probe"),
    );
    let warm_greeting: Option<ServiceMessage> = line_within(&mut warm_reader, A_WORD_INSIDE);
    let (warm_answer, warm_waited): (Option<ServiceMessage>, Duration) = answer_to_a_commit(
        &warm_stream,
        &mut warm_reader,
        warm_id,
        Path::new("/nowhere"),
        A_WORD_INSIDE,
    );
    drop(warm_stream);
    let warmed: Instant = Instant::now();
    while open_descriptors_of(pid) != full {
        assert!(
            warmed.elapsed() < PATIENCE,
            "the service gave the warm probe's descriptor back (holds {} of {full})",
            open_descriptors_of(pid)
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let first: Instant = Instant::now();
    let first_stream: UnixStream = connect(name.as_str()).expect("the first probe connects");
    let mut first_reader: BufReader<UnixStream> = BufReader::new(
        first_stream
            .try_clone()
            .expect("a second handle on the first probe"),
    );
    let first_greeting: Option<ServiceMessage> = line_within(&mut first_reader, A_WORD_INSIDE);
    let first_greeting_waited: Duration = first.elapsed();
    let (first_answer, first_waited): (Option<ServiceMessage>, Duration) = answer_to_a_commit(
        &first_stream,
        &mut first_reader,
        "no-open-file-first",
        Path::new("/nowhere"),
        A_WORD_INSIDE,
    );
    drop(first_stream);
    let second: Instant = Instant::now();
    let second_stream: UnixStream = connect(name.as_str()).expect("the second probe connects");
    let mut second_reader: BufReader<UnixStream> = BufReader::new(
        second_stream
            .try_clone()
            .expect("a second handle on the second probe"),
    );
    let second_greeting: Option<ServiceMessage> = line_within(&mut second_reader, A_WORD_INSIDE);
    let second_greeting_waited: Duration = second.elapsed();
    let (second_answer, second_waited): (Option<ServiceMessage>, Duration) = answer_to_a_commit(
        &second_stream,
        &mut second_reader,
        "no-open-file-second",
        Path::new("/nowhere"),
        A_WORD_INSIDE,
    );
    drop(second_stream);
    drop(held);
    drop(service);
    remove_settled(&fixture);
    let refused: ServiceMessage = ServiceMessage::Failed {
        id: String::new(),
        code: FailureCode::Unavailable,
        cause: None,
    };
    assert!(
        matches!(warm_greeting, Some(ServiceMessage::Welcome { .. })),
        "the warm probe hears the greeting within {A_WORD_INSIDE:?}: {warm_greeting:?}"
    );
    assert!(
        warm_waited < A_WORD_INSIDE,
        "the warm probe hears its refusal within {A_WORD_INSIDE:?} after {warm_waited:?}"
    );
    assert!(
        matches!(warm_answer, Some(ServiceMessage::Failed { ref id, code: FailureCode::Unavailable, .. }) if id.is_empty() || id == warm_id),
        "the warm probe hears unavailable after {warm_waited:?}: {warm_answer:?}"
    );
    assert!(
        matches!(first_greeting, Some(ServiceMessage::Welcome { .. }))
            && first_greeting_waited < A_WORD_INSIDE,
        "the first probe hears the greeting within {A_WORD_INSIDE:?}: {first_greeting:?} after {first_greeting_waited:?}"
    );
    assert!(
        first_waited < A_WORD_INSIDE,
        "the first probe hears its refusal within {A_WORD_INSIDE:?} after {first_waited:?}"
    );
    assert_eq!(
        first_answer,
        Some(refused.clone()),
        "the first probe is told unavailable after {first_waited:?}"
    );
    assert!(
        matches!(second_greeting, Some(ServiceMessage::Welcome { .. }))
            && second_greeting_waited < A_WORD_INSIDE,
        "the second probe hears the greeting within {A_WORD_INSIDE:?}: {second_greeting:?} after {second_greeting_waited:?}"
    );
    assert!(
        second_waited < A_WORD_INSIDE,
        "the second probe hears its refusal within {A_WORD_INSIDE:?} after {second_waited:?}"
    );
    assert_eq!(
        second_answer,
        Some(refused),
        "the reserve was opened again before the next accept, so the second probe is told unavailable after {second_waited:?}"
    );
}

/// A Git for the service that pauses at its branch write until the release file exists,
/// and writes its own process number to the entered file when the pause begins.
fn stalling_git(fixture: &Fixture) -> (PathBuf, PathBuf, PathBuf) {
    let entered: PathBuf = fixture.root.join("landing-entered");
    let release: PathBuf = fixture.root.join("landing-release");
    let program: PathBuf = fixture.root.join("stalling-git");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nfor argument in \"$@\"; do\n  if [ \"$argument\" = update-ref ]; then\n    : > '{}'\n    while [ ! -e '{}' ] && {}; do sleep 0.02; done\n    break\n  fi\ndone\nexec /usr/bin/git \"$@\"\n",
            entered.display(),
            release.display(),
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_alive::while_test_lives(fixture.root.as_path())
        )
        .as_bytes(),
    );
    return (program, entered, release);
}

/// A landed work stuck in the branch write,
/// owned by the shared check's state until it ends.
struct StuckLanding {
    /// The wrapper commit whose landing waits in the branch write.
    child: Option<Child>,
    /// The file the stalling Git writes when it reaches the branch write.
    entered: PathBuf,
    /// The file whose existence releases the stalling Git.
    release: PathBuf,
    /// The service's index lock left behind by the killed landing.
    index_lock: PathBuf,
}

impl Drop for StuckLanding {
    fn drop(&mut self) {
        // What: `take` moves the child out so the bounded wait can own and reap it.
        // Why:  the shared check ends each state with the wrapper commit still waiting, and it must not outlive the control.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = this.child; if (child) { child.kill(); waitWithin(child, PATIENCE); }
        // ```
        let Some(mut child) = self.child.take() else {
            return;
        };
        let _killed = child.kill();
        let _waited: std::io::Result<std::process::ExitStatus> = wait_within(child, PATIENCE);
        let _removed = std::fs::remove_file(&self.entered);
        let _removed_release = std::fs::remove_file(&self.release);
        let _removed_lock = std::fs::remove_file(&self.index_lock);
    }
}

/// The command that starts the real service for the shared check:
/// the wrapper script writes the service's process number and hands over to the service.
fn shared_check_service_command(
    fixture_root: &Path,
    journal: &Path,
    socket: &Path,
    git_dir: &Path,
    git_program: &Path,
    script: &Path,
    log: &Path,
) -> Command {
    let mut command: Command = Command::new(script);
    command
        .arg(crate::support_fixture_service_start::service_executable())
        .args(git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::SERVICE_WORDS)
        .args(["--journal"])
        .arg(journal)
        .args(["--path"])
        .arg(socket)
        .args(["--instance"])
        .arg(git_policy_cli::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(git_dir))
        .args(["--git"])
        .arg(git_program)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", fixture_root.join("home"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env(
            "GIT_CONFIG_GLOBAL",
            crate::support_program_names_and_time_bound::FIXTURE_GLOBAL_CONFIG,
        )
        .env(
            monochromatic_waits_logs_and_checksums::sending_log_entries_to_the_system_journal::journald_native_the_sink::TEST_SOCKET_VARIABLE,
            crate::support_fixture_service_start::journal_nobody_listens_at(),
        )
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(
            std::fs::File::create(log).expect("the service log"),
        ));
    return command;
}

/// What:
///  The commit service takes a new client and says a word to it in every state the decision names,
///  through the shared check on main.
/// Why:
///  The shared check holds the six states once for every server of the repository;
///  this control brings the real commit service into each with its own protocol and real work.
///  The work it makes stick is a real commit stalled in the branch write,
///  and the ending request is the service's own stop signal.
#[test]
fn the_commit_service_takes_connections_in_every_state_the_shared_check_names() {
    let fixture: Fixture = fixture("cs-serve-shared-check");
    let repo: PathBuf = edited_repository(&fixture);
    let (program, entered, release): (PathBuf, PathBuf, PathBuf) = stalling_git(&fixture);
    let name: String = format!("cs-serve-shared-{}", std::process::id());
    let runtime: PathBuf = super::service_commit::runtime_for(name.as_str());
    let socket: PathBuf = socket_for(runtime.as_path(), repo.join(".git").as_path());
    std::fs::create_dir_all(socket.parent().expect("the socket folder"))
        .expect("the socket folder");
    let script: PathBuf = fixture.root.join("start-service.sh");
    let pid_file: PathBuf = fixture.root.join("start-service.pid");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        script.as_path(),
        format!("#!/bin/sh\necho $$ > '{}'\nexec \"$@\"\n", pid_file.display()).as_bytes(),
    );
    let checked: Result<(), a_server_always_takes_connections::ServerTookNobody> = {
        let journal_counter: AtomicUsize = AtomicUsize::new(0);
        let start_root: PathBuf = fixture.root.clone();
        let start_socket: PathBuf = socket.clone();
        let start_repo: PathBuf = repo.clone();
        let start_program: PathBuf = program.clone();
        let start_script: PathBuf = script.clone();
        let start_log: PathBuf = fixture.root.join("shared-service.log");
        let start = move || -> Command {
            let number: usize = journal_counter.fetch_add(1, Ordering::SeqCst);
            let journal: PathBuf = start_root.join(format!("shared-journal-{number}"));
            let log: PathBuf = start_log.clone();
            return shared_check_service_command(
                start_root.as_path(),
                journal.as_path(),
                start_socket.as_path(),
                start_repo.join(".git").as_path(),
                start_program.as_path(),
                start_script.as_path(),
                log.as_path(),
            );
        };
        let connect_socket: PathBuf = socket.clone();
        let connect = move |_time_left: Duration| -> std::io::Result<Box<dyn ServerConnection>> {
            let stream: UnixStream = UnixStream::connect(connect_socket.as_path())?;
            return Ok(Box::new(stream) as Box<dyn ServerConnection>);
        };
        let mut probe_line: String = encode_client(&ClientMessage::ForgetPrograms {
            git_dir: repo.join(".git"),
            records: Vec::new(),
        });
        probe_line.push('\n');
        let first_words: Vec<u8> = probe_line.into_bytes();
        let said_something = |connection: &mut dyn ServerConnection| -> ServerAnswer {
            let mut word: [u8; 64] = [0; 64];
            return match connection.read(&mut word) {
                Ok(0) => ServerAnswer::ClosedWithoutWord,
                Ok(_) => ServerAnswer::SaidSomething,
                Err(error)
                    if error.kind() == std::io::ErrorKind::ConnectionReset
                        || error.kind() == std::io::ErrorKind::BrokenPipe =>
                {
                    ServerAnswer::ClosedWithoutWord
                }
                Err(_) => ServerAnswer::SaidNothing,
            };
        };
        let make_work_stick = |bound: Duration| -> std::io::Result<Box<dyn std::any::Any>> {
            let mut command: Command = served(
                &fixture,
                repo.as_path(),
                name.as_str(),
                &["commit", "--quiet", "-m", "stuck landing", "--", "a.txt"],
            );
            command
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            let mut child: Child = spawn_owned(&mut command)?;
            let began: Instant = Instant::now();
            while !entered.exists() {
                if began.elapsed() >= bound {
                    let _killed = child.kill();
                    let _waited: std::io::Result<std::process::ExitStatus> =
                        wait_within(child, PATIENCE);
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::TimedOut,
                        "the landing never reached its branch write",
                    ));
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            return Ok(Box::new(StuckLanding {
                child: Some(child),
                entered: entered.clone(),
                release: release.clone(),
                index_lock: repo.join(".git/index.lock"),
            }) as Box<dyn std::any::Any>);
        };
        let ask_pid_file: PathBuf = pid_file.clone();
        let ask_log: PathBuf = fixture.root.join("shared-service.log");
        let ask_to_end = move |bound: Duration| -> std::io::Result<()> {
            let text: String = std::fs::read_to_string(ask_pid_file.as_path())?;
            let pid: libc::pid_t = text
                .trim()
                .parse()
                .map_err(|_| return std::io::Error::other("the service's process number"))?;
            // SAFETY: `kill` takes a process number and a signal number and touches no memory of this process.
            if unsafe { libc::kill(pid, libc::SIGTERM) } != 0 {
                return Err(std::io::Error::last_os_error());
            }
            let began: Instant = Instant::now();
            while began.elapsed() < bound {
                if std::fs::read_to_string(ask_log.as_path())
                    .is_ok_and(|written| return written.contains("exiting reason=signal-"))
                {
                    return Ok(());
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "the service never recorded the stop",
            ));
        };
        let server = ServerUnderCheck {
            start: &start,
            connect: &connect,
            first_words: first_words.as_slice(),
            said_something: &said_something,
            make_work_stick: &make_work_stick,
            ask_to_end: &ask_to_end,
            serves_at_once: 4,
            bound: Some(PATIENCE),
            left_out_states: &[],
        };
        a_server_always_takes_connections(server)
    };
    remove_settled(&fixture);
    checked.expect("the commit service takes a connection and says a word in every state");
}

/// What:
///  A commit that arrives after the service recorded a stop is told `Unavailable` at once,
///  while the service still waits for the branch write it began.
/// Why:
///  The loop skips every queued job once a stop is recorded,
///  so a commit queued after the stop is never answered and its client waits until the process ends.
///  The control keeps a real landing in its branch write,
///  stops the service,
///  waits for the handler's own line that the stop was recorded,
///  and then sends a commit on a raw connection.
///  The answer must be `Failed` `Unavailable` inside a second,
///  not a beat and not silence.
#[test]
fn a_commit_arriving_while_the_service_is_ending_is_told_unavailable_at_once() {
    let fixture: Fixture = fixture("cs-serve-ending");
    let repo: PathBuf = edited_repository(&fixture);
    let (program, entered, release): (PathBuf, PathBuf, PathBuf) = stalling_git(&fixture);
    let name: String = format!("cs-serve-ending-{}", std::process::id());
    let log: PathBuf = fixture.root.join("service.log");
    let mut service = service_with_git_and_variables_in_log(
        &fixture,
        name.as_str(),
        repo.join(".git").as_path(),
        program.as_path(),
        &[],
        log.as_path(),
    );
    let mut landing_command: Command = served(
        &fixture,
        &repo,
        name.as_str(),
        &["commit", "--quiet", "-m", "slow landing", "--", "a.txt"],
    );
    landing_command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut landing: Child = spawn_owned(&mut landing_command).expect("the landing starts");
    let began: Instant = Instant::now();
    while !entered.exists() {
        assert!(
            began.elapsed() < PATIENCE,
            "the landing never reached the branch write"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let pid: libc::pid_t =
        libc::pid_t::try_from(service.child.as_ref().expect("the service is held").id())
            .expect("a process number");
    // SAFETY: `kill` takes a process number and a signal number and touches no memory of this process.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
    let stopped: Instant = Instant::now();
    while !std::fs::read_to_string(log.as_path())
        .is_ok_and(|text| return text.contains("exiting reason=signal-"))
    {
        assert!(
            stopped.elapsed() < PATIENCE,
            "the service never recorded the stop"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let socket: PathBuf =
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_for(
            super::service_commit::runtime_for(name.as_str()).as_path(),
            repo.join(".git").as_path(),
        );
    let stream: UnixStream =
        UnixStream::connect(socket.as_path()).expect("the ending service listens");
    let mut reader: BufReader<UnixStream> = BufReader::new(
        stream
            .try_clone()
            .expect("a second handle on the ending probe"),
    );
    let greeting: Option<ServiceMessage> = line_within(&mut reader, A_WORD_INSIDE);
    let (answer, waited): (Option<ServiceMessage>, Duration) = answer_to_a_commit(
        &stream,
        &mut reader,
        "after-stop",
        repo.as_path(),
        A_WORD_INSIDE,
    );
    drop(stream);
    let _released: std::io::Result<()> = std::fs::write(&release, b"");
    let ended: Instant = Instant::now();
    loop {
        let looked: std::io::Result<Option<std::process::ExitStatus>> = service
            .child
            .as_mut()
            .expect("the service is held")
            .try_wait();
        if matches!(looked, Ok(Some(_))) {
            break;
        }
        assert!(
            ended.elapsed() < PATIENCE,
            "the stopped service never ended after the branch write was released"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let _killed = landing.kill();
    let _waited: std::io::Result<std::process::ExitStatus> = wait_within(landing, PATIENCE);
    drop(service);
    remove_settled(&fixture);
    assert!(
        matches!(greeting, Some(ServiceMessage::Welcome { .. })),
        "the ending service greets the probe: {greeting:?}"
    );
    assert_eq!(
        answer,
        Some(ServiceMessage::Failed {
            id: String::new(),
            code: FailureCode::Unavailable,
            cause: None,
        }),
        "the commit that arrived while the service was ending was told unavailable in {waited:?}"
    );
    assert!(
        waited < A_WORD_INSIDE,
        "the answer came at once, within {A_WORD_INSIDE:?}: {waited:?}"
    );
}
