//! What:
//!  Controls of the two one-way messages the client writes:
//!  what a running service is told,
//!  and that giving a record's programs up starts no service.
//! Why:
//!  The message that names the records which can no longer run is best effort,
//!  and it is the only step of a command that has nothing to wait for;
//!  a connection to the socket of a socket-activated unit is what asks the manager to start the service,
//!  so the controls read the manager's own answers rather than a service's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! forgetPrograms(configWithInactiveUnit, gitDir, ids); expect(startsAsked).toBe(0);
//! ```

use super::{
    forget_programs,
    wake_and_answer,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::{
    Activation,
    ClientConfig,
    ManagerAnswer,
    ManagerWatch,
};
use crate::the_commit_command::reading_the_line_a_client_sent_as_a_message::service_protocol_decode_lines_to_messages::decode_client;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ClientMessage,
    PROTOCOL_VERSION,
    RELEASE,
    ServiceMessage,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
use std::io::{
    BufRead,
    Write,
};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::time::Duration;

/// How many times the stand-in manager of these controls was asked to start the service,
/// which is the one act a command that only settles a record must never cause.
static STARTS_ASKED: AtomicUsize = AtomicUsize::new(0);

/// How long a control's stand-in service may take to answer:
/// a bound of its own,
/// so no control waits on a thread that never ends.
const STAND_IN_PATIENCE: Duration = Duration::from_secs(30);

/// The manager's word for a service that is running now.
fn running(
    _bus: &Path,
    _unit: &str,
) -> ManagerAnswer {
    return ManagerAnswer::State(String::from("active"));
}

/// The manager's word for a service that is not running:
/// the state a person's own stop leaves,
/// which a command may not repair by connecting.
fn stopped(
    _bus: &Path,
    _unit: &str,
) -> ManagerAnswer {
    return ManagerAnswer::State(String::from("inactive"));
}

/// A start the manager takes,
/// counted,
/// because a start is what these controls prove does not happen.
fn a_start_is_asked_for(
    _bus: &Path,
    _unit: &str,
) -> bool {
    let _counted = STARTS_ASKED.fetch_add(1, Ordering::SeqCst);
    return true;
}

/// A reset and a restart the manager takes,
/// which no message of this file asks for.
fn a_repair_is_asked_for(
    _bus: &Path,
    _unit: &str,
) -> bool {
    return true;
}

/// A watch on a manager that answers `answer`,
/// counts every start it is asked for,
/// and asks it nothing else.
fn watching(answer: fn(&Path, &str) -> ManagerAnswer) -> ManagerWatch {
    return ManagerWatch {
        bus: std::path::PathBuf::from("/nowhere/the-session-bus"),
        unit: String::from("cli-git-test.service"),
        socket_unit: String::from("cli-git-test.socket"),
        every: Duration::from_millis(25),
        state: answer,
        start: a_start_is_asked_for,
        reset: a_repair_is_asked_for,
    };
}

/// The settings of a client that reaches `address` and asks the manager in `watch`:
/// the waits are milliseconds,
/// so a control ends in well under a second.
fn a_config(
    address: &str,
    watch: Option<ManagerWatch>,
) -> ClientConfig {
    return ClientConfig {
        started_by_this_command: false,
        address: Bind::Abstract(String::from(address)),
        activation: Activation::Managed,
        start_wait: Duration::from_millis(400),
        heartbeat_silence: Duration::from_millis(200),
        start_watch: watch,
        keep_fresh: None,
        answer_ceiling: Duration::from_millis(400),
        withdraw_ceiling: Duration::from_millis(400),
        waiting_notice_after: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WAITING_NOTICE_AFTER,
        extra_wait: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::SHORT_EXTRA_WAIT,
        start_ceiling: Duration::from_millis(400),
    };
}

/// An address no other control of this process uses.
fn an_address(label: &str) -> String {
    return format!("cli-git-wake-test-{}-{label}", std::process::id());
}

/// A listener on the abstract name `name`.
fn a_listener_on(name: &str) -> UnixListener {
    use std::os::linux::net::SocketAddrExt;
    let socket: std::os::unix::net::SocketAddr =
        std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes()).expect("name");
    return UnixListener::bind_addr(&socket).expect("bind the stand-in service");
}

/// What:
///  A command that only settles a push record asks the manager nothing and starts no service,
///  and nothing answers it,
///  which is no failure:
///  a service that is not running holds none of the values this message would give up.
/// Why:
///   The message is best effort and the command has nothing to wait for,
///  so a connection made to a stopped service's socket would start a commit service for a command that only
///  wants to tell the memory of a service that ran before it,
///  and the person's command would wait for that start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = await forget(stoppedUnit, gitDir, ids); expect(asked).toBe(0); expect(result).toBe('done');
/// ```
#[test]
fn a_record_settled_where_no_service_runs_starts_none_to_tell_it() {
    STARTS_ASKED.store(0, Ordering::SeqCst);
    let config: ClientConfig =
        a_config(an_address("cold-service").as_str(), Some(watching(stopped)));
    let records: Vec<String> = vec![String::from("push-0123456789abcdef")];
    let told: Result<
        (),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure,
    > = forget_programs(&config, Path::new("/repository/.git"), records.as_slice());
    assert!(
        told.is_ok(),
        "nothing to tell a service that does not run is no failure: {told:?}"
    );
    assert_eq!(
        STARTS_ASKED.load(Ordering::SeqCst),
        0,
        "the manager was asked to start a service a command only wanted to tell nothing"
    );
}

/// What:
///  A service that is running is told exactly the records the command named.
/// Why:
///   The values live in that process's memory and the message is the only way they go,
///  so a message that named other records,
///  or none,
///  would leave them for the life of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await forget(runningUnit, gitDir, ids); expect(capturedLine).toBe({ type: 'forget-programs', gitDir, records: ids });
/// ```
#[test]
fn a_running_service_is_told_which_records_can_no_longer_run() {
    STARTS_ASKED.store(0, Ordering::SeqCst);
    let name: String = an_address("running-service");
    let service: UnixListener = a_listener_on(name.as_str());
    let (sender, receiver) = std::sync::mpsc::channel::<String>();
    let serving = std::thread::spawn(move || {
        let (stream, _address) = service
            .accept()
            .expect("the client connects to a service that is running");
        let mut greeting: String = encode_service(&ServiceMessage::Welcome {
            version: PROTOCOL_VERSION,
            release: Some(String::from(RELEASE)),
        });
        greeting.push('\n');
        (&stream).write_all(greeting.as_bytes()).expect("greet");
        let mut line: String = String::new();
        std::io::BufReader::new(&stream)
            .read_line(&mut line)
            .expect("the client sends its message");
        sender.send(line).expect("the captured line");
        drop(stream);
    });
    let config: ClientConfig = a_config(name.as_str(), Some(watching(running)));
    let records: Vec<String> = vec![
        String::from("push-0123456789abcdef"),
        String::from("push-456789abcdef0123"),
    ];
    let told: Result<
        (),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure,
    > = forget_programs(&config, Path::new("/repository/.git"), records.as_slice());
    assert!(told.is_ok(), "the service read the line: {told:?}");
    let line: String = receiver
        .recv_timeout(STAND_IN_PATIENCE)
        .expect("the client wrote its message");
    let _joined = serving.join();
    assert_eq!(
        decode_client(line.as_str()),
        Ok(ClientMessage::ForgetPrograms {
            git_dir: std::path::PathBuf::from("/repository/.git"),
            records
        }),
        "the service is told the records the command settled and no others"
    );
    assert_eq!(
        STARTS_ASKED.load(Ordering::SeqCst),
        0,
        "a service that answered needed no start"
    );
}

/// What:
///  The greeting a stand-in service sends,
///  and a helper that reads one line and closes,
///  reads one line and holds the connection open,
///  greets and reads nothing,
///  or answers a refusal.
///  A test of `wake` drives each so the client's own answer is checked against what the service did.
fn greet(stream: &std::os::unix::net::UnixStream) {
    let mut greeting: String = encode_service(&ServiceMessage::Welcome {
        version: PROTOCOL_VERSION,
        release: Some(String::from(RELEASE)),
    });
    greeting.push('\n');
    (&*stream).write_all(greeting.as_bytes()).expect("greet");
}

/// What:
///  A wake line the service reads and closes is answered `Taken`.
/// Why:
///   The close after reading a work line is the confirmation a caller waits for,
///  and a client that waited for its own write alone would call a service that never read it a holder.
#[test]
fn a_wake_the_service_reads_and_closes_is_taken() {
    let name: String = an_address("wake-reads-and-closes");
    let service: UnixListener = a_listener_on(name.as_str());
    let serving = std::thread::spawn(move || {
        let (stream, _) = service.accept().expect("the client connects");
        greet(&stream);
        let mut line: String = String::new();
        let _read = std::io::BufReader::new(&stream).read_line(&mut line);
        drop(stream);
    });
    let config: ClientConfig = a_config(name.as_str(), None);
    let spoken: Result<
        crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure,
    > = wake_and_answer(&config, Path::new("/repository/.git"), None, &[], &mut std::io::sink());
    let _joined = serving.join();
    assert!(
        matches!(
            spoken,
            Ok(crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken::Taken)
        ),
        "the service read the line and closed, so the wake was taken: {spoken:?}"
    );
}

/// What:
///  A service that takes the line and keeps the connection open is `Taken`,
///  because the connection holds none of the line after it was read.
/// Why:
///   The bytes the peer has not consumed are charged to this end (`TIOCOUTQ`),
///  and a service that read and kept talking is work this wake reached.
#[test]
fn a_wake_the_service_reads_without_closing_is_taken() {
    let name: String = an_address("wake-reads-without-closing");
    let service: UnixListener = a_listener_on(name.as_str());
    let serving = std::thread::spawn(move || {
        let (stream, _) = service.accept().expect("the client connects");
        greet(&stream);
        let mut line: String = String::new();
        let _read = std::io::BufReader::new(&stream).read_line(&mut line);
        std::thread::sleep(Duration::from_millis(500));
        drop(stream);
    });
    let config: ClientConfig = a_config(name.as_str(), None);
    let spoken: Result<
        crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure,
    > = wake_and_answer(&config, Path::new("/repository/.git"), None, &[], &mut std::io::sink());
    let _joined = serving.join();
    assert!(
        matches!(
            spoken,
            Ok(crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken::Taken)
        ),
        "the service read the line, so the wake was taken: {spoken:?}"
    );
}

/// What:
///  A service that greets and reads nothing leaves the wake `Buffered`,
///  not taken.
/// Why:
///   The wake fits the socket's buffers,
///  so its write returns even though the service read nothing;
///  the connection still holds the line,
///  and the caller must do the work itself.
#[test]
fn a_wake_the_service_reads_nothing_is_buffered() {
    let name: String = an_address("wake-reads-nothing");
    let service: UnixListener = a_listener_on(name.as_str());
    let serving = std::thread::spawn(move || {
        let (stream, _) = service.accept().expect("the client connects");
        greet(&stream);
        std::thread::sleep(Duration::from_millis(500));
        drop(stream);
    });
    let config: ClientConfig = a_config(name.as_str(), None);
    let spoken: Result<
        crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure,
    > = wake_and_answer(&config, Path::new("/repository/.git"), None, &[], &mut std::io::sink());
    let _joined = serving.join();
    assert!(
        matches!(
            spoken,
            Ok(crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken::Buffered)
        ),
        "the service read nothing of the line: {spoken:?}"
    );
}

/// What:
///  A service that refuses the work line is `Refused`,
///  not taken.
/// Why:
///   The service answers a work line it will not act on with `Failed`,
///  and a caller that read the close after that message as a take would promise work nothing runs.
#[test]
fn a_wake_the_service_refuses_is_refused() {
    let name: String = an_address("wake-refused");
    let service: UnixListener = a_listener_on(name.as_str());
    let serving = std::thread::spawn(move || {
        let (stream, _) = service.accept().expect("the client connects");
        greet(&stream);
        let mut line: String = String::new();
        let _read = std::io::BufReader::new(&stream).read_line(&mut line);
        let mut failure: String = encode_service(&ServiceMessage::Failed {
            id: String::new(),
            code: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode::Rejected,
            cause: None,
        });
        failure.push('\n');
        (&stream).write_all(failure.as_bytes()).expect("refuse");
        drop(stream);
    });
    let config: ClientConfig = a_config(name.as_str(), None);
    let spoken: Result<
        crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure,
    > = wake_and_answer(&config, Path::new("/repository/.git"), None, &[], &mut std::io::sink());
    let _joined = serving.join();
    assert!(
        matches!(
            spoken,
            Ok(crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_became_of_a_wake::Woken::Refused {
                code: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::FailureCode::Rejected
            })
        ),
        "the service refused the line: {spoken:?}"
    );
}
