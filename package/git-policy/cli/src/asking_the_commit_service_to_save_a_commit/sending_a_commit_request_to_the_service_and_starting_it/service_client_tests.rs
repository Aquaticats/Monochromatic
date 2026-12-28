//! Controls for the client's wait bounds and for how it reads the lines the service sends.
//!
//!  The two controls that note a stop write one flag of the whole process,
//!  and a wait of any other control resets that flag when its watch starts and ends,
//!  so both run their body in a child of its own
//!  (`testing/process_wide_state_child_test_support.rs`,
//!  issue 6522).

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::read_message;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_send_and_wait::submit;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::Activation;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::ClientConfig;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_the_failure_a_person_reads::read_only_failure;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_what_a_request_came_to::Submitted;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_decode_service_answers::decode_service;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ClientMessage,
    CommitRequest,
    HEARTBEAT_EVERY,
    ServiceMessage,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    PROTOCOL_VERSION,
    RELEASE,
};
/// The socket a stand-in service listens on and the address it names.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
/// The silence a working service may keep,
/// which the client waits through.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::HEARTBEAT_SILENCE;
use std::io::{
    BufReader,
    Write,
};
use std::os::unix::net::{
    UnixListener,
    UnixStream,
};
use std::time::{
    Duration,
    Instant,
};

/// A commit queued behind a full batch of landings has no queue wait of its own,
/// so the wait ends on the silence of the service,
/// which is the service's own beat several times over,
/// or at `ANSWER_CEILING`.
#[test]
fn the_silence_bound_is_several_beats_so_one_late_beat_is_not_a_stopped_service() {
    assert!(
        HEARTBEAT_SILENCE >= HEARTBEAT_EVERY * MINIMUM_BEATS_MISSED,
        "{HEARTBEAT_SILENCE:?} against a beat every {HEARTBEAT_EVERY:?}"
    );
}

/// The fewest beats of silence a stopped service is told from a late one by.
const MINIMUM_BEATS_MISSED: u32 = 3;

/// A reader over a connection whose service sent `bytes` and then closed it.
fn reader_after(bytes: &[u8]) -> BufReader<UnixStream> {
    let (client, mut service) = UnixStream::pair().expect("a connected pair");
    service.write_all(bytes).expect("the service writes");
    drop(service);
    return BufReader::new(client);
}

/// A line the service sent is read as its message,
/// and a connection the service closed reads as no message.
#[test]
fn a_line_is_read_as_a_message_and_a_closed_connection_as_none() {
    let greeting: ServiceMessage = ServiceMessage::Welcome {
        version: PROTOCOL_VERSION,
        release: Some(String::from(RELEASE)),
    };
    let mut line: String = encode_service(&greeting);
    line.push('\n');
    let mut reader: BufReader<UnixStream> = reader_after(line.as_bytes());
    assert_eq!(read_message(&mut reader), Some(greeting));
    assert_eq!(
        read_message(&mut reader),
        None,
        "the service closed the connection after its line"
    );
    assert_eq!(
        read_message(&mut reader_after(b"")),
        None,
        "a connection closed with nothing sent"
    );
}

/// A line that is not a message reads as none,
/// which is what the empty line of a closed connection is too:
/// the check that a read took some bytes,
/// before decoding,
/// changes no result,
/// because the empty line decodes to nothing by itself.
#[test]
fn an_empty_or_damaged_line_decodes_to_no_message() {
    assert!(
        decode_service("").is_err(),
        "an empty line is not a message"
    );
    assert_eq!(read_message(&mut reader_after(b"not a message\n")), None);
}

/// A read-only failure is the frozen-move one only when the move's record covers the repository:
/// with no record,
/// or a record of another place,
/// it stays the plain read-only one.
#[test]
fn a_read_only_failure_is_the_frozen_move_one_only_when_the_move_record_covers_the_repository() {
    let state: std::path::PathBuf =
        crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("client-read-only-freeze");
    assert_eq!(
        read_only_failure("/work/repo", None),
        ClientFailure::RepositoryReadOnly(String::from("/work/repo")),
        "no state folder"
    );
    assert_eq!(
        read_only_failure("/work/repo", Some(state.as_path())),
        ClientFailure::RepositoryReadOnly(String::from("/work/repo")),
        "no manifest"
    );
    std::fs::write(state.join("freeze-manifest.tsv"), "0a1b\t/work/repo\n").expect("manifest");
    assert_eq!(
        read_only_failure("/work/repo/package/x", Some(state.as_path())),
        ClientFailure::RepositoryFrozen(String::from("/work/repo/package/x"))
    );
    assert_eq!(
        read_only_failure("/work/other", Some(state.as_path())),
        ClientFailure::RepositoryReadOnly(String::from("/work/other")),
        "a repository the move did not freeze"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(state.as_path());
}

/// What:
///  A commit the client sends carries this command's program search list and transport flag,
///  which is the only route those values have to the push the service runs.
/// Why:
///   They live only in the service's memory and nothing of them may be written,
/// so a client that sent none would leave every push on the manager's list,
/// which is the refusal two runs' commits met on 2026-11-12.
#[test]
fn a_sent_commit_carries_the_programs_of_this_command() {
    use crate::the_commit_command::reading_the_line_a_client_sent_as_a_message::service_protocol_decode_lines_to_messages::decode_client;
    use std::io::BufRead;
    let name: String = an_address("carries-programs");
    let service: UnixListener = a_listener_on(name.as_str());
    let (sender, receiver) = std::sync::mpsc::channel::<String>();
    let serving = std::thread::spawn(move || {
        let (stream, _address) = service.accept().expect("the client connects");
        (&stream)
            .write_all(
                the_line(&ServiceMessage::Welcome {
                    version: PROTOCOL_VERSION,
                    release: Some(String::from(RELEASE)),
                })
                .as_slice(),
            )
            .expect("greet");
        let mut request: String = String::new();
        std::io::BufReader::new(&stream)
            .read_line(&mut request)
            .expect("the client sends its request");
        sender.send(request).expect("the captured line");
        drop(stream);
    });
    // No answer comes, so the client ends on its silence bound; the line it wrote is captured before that.
    let _unanswered: Result<Submitted, ClientFailure> = submit(
        &reach_settings(name.as_str()),
        &a_request("carries-programs"),
        &mut std::io::sink(),
    );
    let line: String = receiver
        .recv_timeout(STAND_IN_PATIENCE)
        .expect("the client wrote its request");
    let _joined = serving.join();
    let decoded: ClientMessage =
        decode_client(line.as_str()).expect("the client writes a request the service accepts");
    let ClientMessage::Commit(sent) = decoded else {
        panic!("the client wrote no commit request")
    };
    assert_eq!(
        sent.programs,
        Some(crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_programs_of_a_request::of_this_process()),
        "the request carries this command's programs"
    );
}

/// What:
///  The settings of a client that reaches `address` and asks no manager:
/// the waits are milliseconds,
/// so a control ends in well under a second.
/// Why:
///   `reach` ends at the start wait when nothing answers and no manager can be asked,
/// which is the wait these controls turn into a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reachConfig({ socket: address, startWait: 300, silence: 200 })
/// ```
fn reach_settings(address: &str) -> ClientConfig {
    return ClientConfig {
        started_by_this_command: false,
        address: Bind::Abstract(String::from(address)),
        activation: Activation::Managed,
        start_wait: Duration::from_millis(300),
        heartbeat_silence: Duration::from_millis(200),
        start_watch: None,
        keep_fresh: None,
        answer_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::ANSWER_CEILING,
        withdraw_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WITHDRAW_CEILING,
        waiting_notice_after: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WAITING_NOTICE_AFTER,
        extra_wait: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::SHORT_EXTRA_WAIT,
        start_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::START_CEILING,
    };
}

/// A request the fake services below never look at,
/// so it needs no repository.
fn a_request(id: &str) -> CommitRequest {
    return CommitRequest {
        id: String::from(id),
        repository: std::path::PathBuf::from("/nowhere"),
        common_dir: std::path::PathBuf::from("/nowhere/.git"),
        git_dir: std::path::PathBuf::from("/nowhere/.git"),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
        base: "a".repeat(40),
        changes: Vec::new(),
        message: String::from("m\n"),
        author: None,
        committer: String::from("T <t@example.invalid> 1793535889 +0000"),
        amend: false,
        tree: None,
        commit: None,
        cleanup: None,
        index: std::path::PathBuf::from("/nowhere/.git/index"),
        scratch: std::path::PathBuf::from(
            "/nowhere/.git/monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-a-0",
        ),
        shadow: None,
        captured: 0,
        holder: String::new(),
        programs: None,
        staging: None,
        named_paths: Vec::new(),
    };
}

/// An address no other control of this process uses.
fn an_address(label: &str) -> String {
    return format!("cli-git-client-test-{}-{label}", std::process::id());
}

/// A listener on the abstract name `name`.
fn a_listener_on(name: &str) -> UnixListener {
    use std::os::linux::net::SocketAddrExt;
    let socket: std::os::unix::net::SocketAddr =
        std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes()).expect("name");
    return UnixListener::bind_addr(&socket).expect("bind the stand-in service");
}

/// The bytes of one line of `message`.
fn the_line(message: &ServiceMessage) -> Vec<u8> {
    let mut text: String = encode_service(message);
    text.push('\n');
    return text.into_bytes();
}

/// Greets as a service of this release and reads the request the client sends,
/// so the client's send is a send that happened.
fn greet_and_read(stream: &UnixStream) {
    use std::io::BufRead;
    (&*stream)
        .write_all(
            the_line(&ServiceMessage::Welcome {
                version: PROTOCOL_VERSION,
                release: Some(String::from(RELEASE)),
            })
            .as_slice(),
        )
        .expect("greet");
    let mut request: String = String::new();
    std::io::BufReader::new(stream)
        .read_line(&mut request)
        .expect("the client sends its request");
}

/// How many connections a stand-in service of these controls serves before its thread ends,
/// and how long it may take to serve them:
/// a bound of its own,
/// so no thread waits on a control that ended.
const SERVED: usize = 8;
const STAND_IN_PATIENCE: Duration = Duration::from_secs(30);

/// What:
///  A request that was sent and whose service could not be reached again is not reported as a commit that was not made.
/// Why:
///   The audit of service restarts and version skew (2026-11-09,
/// `~/temp/agent/sonnet-audits/service-restart-and-version-skew/final.md`)
/// saw exit 1 with "this commit was not made ... Nothing in the repository changed" while the commit was on the branch:
/// the client reached the service with `?` after a send,
/// and a failure to reach one became that sentence.
/// A request that was sent may have landed,
/// so no failure to reach a service again may say it did not;
/// the words for a result that is not known are the ones that are true.
#[test]
fn a_request_that_was_sent_is_not_reported_as_a_commit_that_was_not_made() {
    let name: String = an_address("sent-then-gone");
    let service: UnixListener = a_listener_on(name.as_str());
    let serving = std::thread::spawn(move || {
        // The one service this release has: it takes the request, and then it is gone.
        let (stream, _address) = service.accept().expect("the client connects");
        greet_and_read(&stream);
        drop(stream);
        drop(service);
    });
    let failure: ClientFailure = submit(
        &reach_settings(name.as_str()),
        &a_request("sent-then-gone"),
        &mut std::io::sink(),
    )
    .expect_err("the service is gone after the request was sent");
    let _joined = serving.join();
    assert_eq!(
        failure,
        ClientFailure::ServiceSilent,
        "a request that was sent may have landed, so nothing may say it was not made"
    );
}

/// What:
///  A request that was sent and then met by a service of a newer release,
/// which reads no retire of this one,
/// is not reported as a commit that was not made either.
/// Why:
///   The same audit reproduced this route on the worktree build
/// (`f1c_new_client_other_release_after_commit_landed.ts`:
/// the service was killed after the branch moved and the unit named another release),
/// and the sentence it printed was false.
#[test]
fn a_request_that_was_sent_is_not_reported_as_a_commit_that_was_not_made_when_a_newer_service_answers()
 {
    let name: String = an_address("sent-then-newer");
    let service: UnixListener = a_listener_on(name.as_str());
    let _set = service.set_nonblocking(true);
    let serving = std::thread::spawn(move || {
        let began: Instant = Instant::now();
        let mut served: usize = 0;
        while served < SERVED && began.elapsed() < STAND_IN_PATIENCE {
            match service.accept() {
                Ok((stream, _address)) => {
                    served += 1;
                    if served == 1 {
                        greet_and_read(&stream);
                        continue;
                    }
                    // From the second connection on: a service of a newer release, which this client cannot ask to retire.
                    let newer: ServiceMessage = ServiceMessage::Welcome {
                        version: PROTOCOL_VERSION + 1,
                        release: Some(String::from("a-newer-release")),
                    };
                    (&stream)
                        .write_all(the_line(&newer).as_slice())
                        .expect("greet as a newer release");
                }
                Err(_nothing_yet) => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    });
    let failure: ClientFailure = submit(
        &reach_settings(name.as_str()),
        &a_request("sent-then-newer"),
        &mut std::io::sink(),
    )
    .expect_err("a service of a newer release cannot answer this client");
    // The stand-in ends by its own bound: the client needs one greeting, and waiting for the thread would make this control
    //  as long as that bound.
    drop(serving);
    assert_eq!(
        failure,
        ClientFailure::ServiceSilent,
        "a request that was sent may have landed, so nothing may say it was not made"
    );
}

/// What:
///  A request that was never sent keeps the answer that nothing answered,
/// which is true when nothing was sent.
/// Why:
///   The control of the two controls above:
/// the words "did not start" are right only while no request reached a service,
/// so the change that keeps them from a sent request must not take them from an unsent one.
#[test]
fn a_request_that_was_never_sent_keeps_the_answer_that_nothing_answered() {
    let name: String = an_address("never-sent");
    let failure: ClientFailure = submit(
        &reach_settings(name.as_str()),
        &a_request("never-sent"),
        &mut std::io::sink(),
    )
    .expect_err("nothing listens at this address");
    assert_eq!(
        failure,
        ClientFailure::DidNotStart {
            unit: None,
            answer: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ManagerLastWords::Silent,
            asked: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::RequestedStart::Nothing
        },
        "nothing was sent, so nothing landed"
    );
}

/// What:
///  A stand-in service that takes one request,
///  says why the commit is waiting when it is asked about it,
///  and answers the withdrawal of the request with `answer`.
/// Why:
///  The interrupt arrives while the client waits,
///  so the commit must be one the service has not landed:
///  the answer to the withdrawal is what decides whether the person is told the commit was not made or that it landed.
fn a_service_that_withdraws(
    name: &str,
    wait_line: &str,
    answer: ServiceMessage,
) -> (std::sync::mpsc::Receiver<()>, std::thread::JoinHandle<()>) {
    let service: UnixListener = a_listener_on(name);
    let (arrived, seen) = std::sync::mpsc::channel::<()>();
    let line: String = wait_line.to_string();
    let serving = std::thread::spawn(move || {
        use std::io::BufRead as _;
        // The connection the request came on: it stays open, so the client's wait is on this service's silence.
        let (requested, _address) = service.accept().expect("the client connects");
        greet_and_read(&requested);
        let _sent = arrived.send(());
        // The connection the withdrawal comes on, which the client opens itself.
        let (withdrawing, _withdrawn) = service.accept().expect("the client asks to withdraw");
        let _greeting = (&withdrawing).write_all(
            the_line(&ServiceMessage::Welcome {
                version: PROTOCOL_VERSION,
                release: Some(String::from(RELEASE)),
            })
            .as_slice(),
        );
        let mut asked: String = String::new();
        std::io::BufReader::new(&withdrawing)
            .read_line(&mut asked)
            .expect("the withdrawal reaches the service");
        assert!(
            asked.contains("withdraw"),
            "the line the client sends asks to withdraw: {asked}"
        );
        let _waiting = (&withdrawing).write_all(
            the_line(&ServiceMessage::Waiting {
                text: line,
            })
            .as_slice(),
        );
        let _answer = (&withdrawing).write_all(the_line(&answer).as_slice());
    });
    return (seen, serving);
}

/// What:
///  A commit the person interrupts is withdrawn,
///  and the person is told that it was not made.
/// Why:
///   The request this command sent is the service's,
///  so ending the process where the signal arrives would leave it to land with nobody to read the answer;
///  the wrapper's own words for such a commit are "nothing lands later by itself".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [seen] = aServiceThatWithdraws('withdrawn', ServiceMessage.withdrawn(id)); stopOnArrival(seen); const failure = submit(...); expect(failure.kind).toBe('interrupted');
/// ```
#[test]
fn a_commit_the_person_interrupts_is_withdrawn_and_never_lands() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_commit_the_person_interrupts_is_withdrawn_and_never_lands",
        || {
            let name: String = an_address("interrupted");
            let (seen, serving) = a_service_that_withdraws(
                name.as_str(),
                "the commit waits for another program's index lock",
                ServiceMessage::Withdrawn {
                    id: String::from("interrupted"),
                },
            );
            let interrupting = std::thread::spawn(move || {
                seen.recv_timeout(Duration::from_secs(30))
                    .expect("the request reaches the service");
                crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_interrupted::stop_requested_for_test(
                    libc::SIGINT,
                    Some(std::process::id() as i32),
                );
            });
            let failure: ClientFailure = submit(
                &reach_settings(name.as_str()),
                &a_request("interrupted"),
                &mut std::io::sink(),
            )
            .expect_err("the service gave the request up");
            interrupting.join().expect("the interrupt is sent");
            drop(serving);
            let expected: ClientFailure = ClientFailure::Interrupted {
                signal: libc::SIGINT,
                sender: Some(std::process::id() as i32),
                blocker: Some(String::from(
                    "the commit waits for another program's index lock",
                )),
            };
            assert_eq!(
                failure, expected,
                "the person is told the commit was not made"
            );
            let words: String = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_messages::render(&failure);
            assert!(
                words.contains("interrupted") && words.contains("was not made"),
                "{words}"
            );
            assert!(
                words.contains(
                    crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::NOTHING_CHANGED
                ),
                "{words}"
            );
        },
    );
}

/// What:
///  A commit that landed before the signal came stays landed,
///  and the command says so.
/// Why:
///  The withdrawal is answered by the service between two landings,
/// and a request that landed first is answered as landed:
///  a commit that is on the branch is never reported as one that was not made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [seen] = aServiceThatWithdraws('landed', ServiceMessage.landed('interrupted', commit)); stopOnArrival(seen); expect(submit(...)).toEqual({ kind: 'landed', already: true });
/// ```
#[test]
fn a_commit_that_landed_before_the_signal_came_stays_landed() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_commit_that_landed_before_the_signal_came_stays_landed",
        || {
            let name: String = an_address("interrupted-after-landing");
            let commit: String = String::from("b".repeat(40));
            let (seen, serving) = a_service_that_withdraws(
                name.as_str(),
                "the commit waits for another program's index lock",
                ServiceMessage::Landed {
                    id: String::from("interrupted-after-landing"),
                    commit: commit.clone(),
                    already: false,
                    landing: None,
                },
            );
            let interrupting = std::thread::spawn(move || {
                seen.recv_timeout(Duration::from_secs(30))
                    .expect("the request reaches the service");
                crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_interrupted::stop_requested_for_test(
                    libc::SIGINT,
                    None,
                );
            });
            let submitted: Submitted = submit(
                &reach_settings(name.as_str()),
                &a_request("interrupted-after-landing"),
                &mut std::io::sink(),
            )
            .expect("the commit landed");
            interrupting.join().expect("the interrupt is sent");
            drop(serving);
            assert_eq!(
                submitted,
                Submitted::Landed {
                    commit,
                    already: true
                },
                "a commit on the branch is reported as landed"
            );
        },
    );
}

/// What:
///  A give-up on the write of a request after an earlier attempt had delivered it whole is "not known",
///  not "the service never took it".
/// Why:
///  The review of the bounded write found that the two ends disagreed:
/// a first attempt that put the whole line on the wire may be the service's already,
/// so a later attempt that gives up cannot say the commit was not made — that verdict removes the scratch tree a
///  landing still reads and invites the person to make the commit twice.
///  The control has the stand-in read the first request whole and answer nothing,
/// then take the second connection and read nothing at all,
/// so the client's second write fills the connection's buffers and ends at its silence bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failure = submit(config, aBigRequest); expect(failure.kind).toBe('may-not-have-landed')
/// ```
#[test]
fn a_give_up_after_a_whole_delivery_says_the_result_is_not_known() {
    let name: String = an_address("give-up-after-whole");
    let service: UnixListener = a_listener_on(name.as_str());
    let serving = std::thread::spawn(move || {
        // The first connection: the request arrives whole, and nothing is answered.
        let (first, _first_address) = service.accept().expect("the client connects");
        greet_and_read(&first);
        drop(first);
        // The second connection: greeted, and not one byte of the request read.
        let (second, _second_address) = service.accept().expect("the client sends again");
        (&second)
            .write_all(
                the_line(&ServiceMessage::Welcome {
                    version: PROTOCOL_VERSION,
                    release: Some(String::from(RELEASE)),
                })
                .as_slice(),
            )
            .expect("greet");
        std::thread::sleep(STAND_IN_PATIENCE);
        drop(second);
    });
    let request: CommitRequest = a_request_of_many_changes("give-up-after-whole");
    let failure: ClientFailure = submit(
        &reach_settings(name.as_str()),
        &request,
        &mut std::io::sink(),
    )
    .expect_err("a request whose second write stalls cannot be answered");
    drop(serving);
    assert_eq!(
        failure,
        ClientFailure::MayNotHaveLanded,
        "an earlier attempt delivered the whole line, so nothing may say the service never took it"
    );
    assert!(
        !crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::service_commit_tree_ownership::the_service_never_took(&Err(
            failure.clone()
        )),
        "and the scratch tree stays with the service's claim on it"
    );
}

/// A request whose line is larger than one connection's buffers,
/// so a service that reads nothing makes its write stall.
fn a_request_of_many_changes(id: &str) -> CommitRequest {
    let mut request: CommitRequest = a_request(id);
    for index in 0..A_CHANGE_SET_OF_MANY_PATHS {
        let mut path: String = format!("directory-{index}/");
        while path.len() < A_PATH_THIS_LONG {
            path.push('p');
        }
        request.changes.push(
            crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::Change {
                path: std::path::PathBuf::from(path),
                mode: 33_188,
                blob: Some(String::from("0123456789abcdef0123456789abcdef01234567")),
            },
        );
    }
    return request;
}

/// How many changes a control puts in a request so that its line cannot fit one connection's buffers.
/// Measured on this host:
/// both buffers of a local socket hold about 233,152 bytes,
/// and a change of `A_PATH_THIS_LONG` characters is about 200 bytes of line.
const A_CHANGE_SET_OF_MANY_PATHS: usize = 2_000;

/// The length of a changed path in that request,
/// near the 99th percentile of this repository's own (118 characters).
const A_PATH_THIS_LONG: usize = 150;
