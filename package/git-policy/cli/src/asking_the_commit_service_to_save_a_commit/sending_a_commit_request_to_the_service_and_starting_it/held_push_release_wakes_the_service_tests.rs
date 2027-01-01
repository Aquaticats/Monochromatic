//! What:
//!  Controls of the wake a released held push gives the service:
//!  who is asked,
//!  and that a caller with no service asks nobody.
//! Why:
//!  The step reaches a socket and a manager in production,
//! so the seam is what a control can check:
//! the line of a held record must read the same whether or not a service answers,
//! and nothing may reach a real service from a control.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const woken: string[] = []; heldPushNotices(gitDir, record, { wake: (dir) => woken.push(dir) });
//! ```

use super::{
    NothingWoken,
    WakeAnswer,
    WakeTheService,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use std::cell::RefCell;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The wake a caller with no service gives asks nothing,
/// which is what a command with no reachable service leaves undone.
/// Why:
///   A released record stays in `pending` in that case,
/// and the next service to look makes it,
/// so the silence loses nothing.
#[test]
fn a_caller_with_no_service_asks_nobody() {
    let woken: RefCell<Vec<PathBuf>> = RefCell::new(Vec::new());
    struct Recorder<'a>(&'a RefCell<Vec<PathBuf>>);
    impl WakeTheService for Recorder<'_> {
        fn wake(
            &self,
            git_dir: &Path,
        ) -> WakeAnswer {
            self.0.borrow_mut().push(git_dir.to_path_buf());
            return WakeAnswer::Read;
        }

        fn forget_programs(
            &self,
            _git_dir: &Path,
            _records: &[String],
        ) {
            panic!("this control has no record that can no longer run");
        }
    }
    NothingWoken.wake(Path::new("/repository/.git"));
    assert!(
        woken.borrow().is_empty(),
        "nothing was recorded, because nothing was asked"
    );
    Recorder(&woken).wake(Path::new("/repository/.git"));
    assert_eq!(woken.borrow().len(), 1, "the seam asks whatever it holds");
}

/// What:
///  A caller that gives up a push record's values asks the service to forget them by that record's id,
///  and a caller with no service asks nobody.
/// Why:
///   The values live in the service's memory alone,
/// and a record a command removes here leaves nothing it could learn the ids from
///  (`push_record_waiting_for_its_programs`).
#[test]
fn a_caller_tells_the_service_which_records_can_no_longer_run() {
    let forgotten: RefCell<Vec<(PathBuf, Vec<String>)>> = RefCell::new(Vec::new());
    struct Recorder<'a>(&'a RefCell<Vec<(PathBuf, Vec<String>)>>);
    impl WakeTheService for Recorder<'_> {
        fn wake(
            &self,
            _git_dir: &Path,
        ) -> WakeAnswer {
            return WakeAnswer::Read;
        }

        fn forget_programs(
            &self,
            git_dir: &Path,
            records: &[String],
        ) {
            self.0
                .borrow_mut()
                .push((git_dir.to_path_buf(), records.to_vec()));
        }
    }
    let records: Vec<String> = vec![String::from(
        "push-0123456789abcdef0123456789abcdef01234567-0123456789abcdef",
    )];
    NothingWoken.forget_programs(Path::new("/repository/.git"), records.as_slice());
    assert!(
        forgotten.borrow().is_empty(),
        "nothing was recorded, because nothing was asked"
    );
    Recorder(&forgotten).forget_programs(Path::new("/repository/.git"), records.as_slice());
    assert_eq!(
        forgotten.borrow().len(),
        1,
        "the seam asks whatever it holds"
    );
    assert_eq!(
        forgotten.borrow()[0].1,
        records,
        "the record that can no longer run is the one named"
    );
}

/// What:
///  A command that gives up the values of a settled record starts no service and writes nothing under the runtime
///  directory when nothing listens at this worktree's address.
/// Why:
///   The message is told only to a service that already runs,
///   so a command that only settles a record must not start one,
///   and must not write any file of a worktree's service:
///  that wrote the unit links of a worktree a command only wanted to tell nothing
///  (the low a Claude Sonnet review of this branch left).
///  No control constructed `AskTheService` before
///  `a_settled_records_values_reach_the_service_of_their_worktree` beside this one,
///  so putting a start back into the seam leaves every other control green.
///  The two controls settle different lines:
///  this one reads that the seam starts nothing and writes nothing,
///  and the other reads that a record the seam is given reaches the service and that nothing to forget reaches none.
///  This control's route is handed in for that reason:
///  the seam reads the process environment otherwise,
///  and this control proves the order with no session bus and no manager.
///  The assertion can fail:
///  the start's own log file and its address sit in the folder this control compares,
///  so a seam that started a server writes one of them there.
#[test]
fn a_forget_for_a_service_that_is_not_running_starts_nothing() {
    use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::Route;
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of;
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::longest_runtime_directory;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
        remove,

    };
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::{
        runtime_directory_parent,
        runtime_directory_under,
    };
    let root: PathBuf = fixture("forget-no-service");
    let instance: String = String::from("0123456789abcdef0123456789abcdef");
    let longest: usize = longest_runtime_directory(instance.as_str());
    // The runtime directory stays inside the longest one a socket path carries, so a start would refuse nothing about it.
    let tag: &str = "fg";
    let parent: PathBuf = runtime_directory_parent("gf", longest.saturating_sub(1 + tag.len()));
    let runtime: PathBuf = runtime_directory_under(
        parent.as_path(),
        parent.as_os_str().len() + 1 + tag.len(),
        tag,
    );
    let git_dir: PathBuf = root.join("repository/.git/worktrees/topic");
    std::fs::create_dir_all(git_dir.as_path()).expect("the worktree's Git directory");
    let program: PathBuf = root.join("programs/monochromatic-git-policy-cli");
    std::fs::create_dir_all(program.parent().expect("the program's folder"))
        .expect("the program's folder");
    std::fs::write(program.as_path(), b"program").expect("the wrapper's own executable");
    let host: ServiceHost = ServiceHost {
        runtime_dir: runtime.clone(),
        state_dir: root.join("state"),
        service_binary: program,
        git: PathBuf::from("/usr/bin/git"),
        instance: instance.clone(),
        git_dir: git_dir.clone(),
        named_runtime_dir: Some(runtime.clone()),
        bus_address: None,
    };
    let route: Route = Route {
        address: socket_address_of(runtime.as_path(), instance.as_str()),
        host: Some(host),
    };
    let records: Vec<String> = vec![String::from(
        "push-0123456789abcdef0123456789abcdef01234567-0123456789abcdef",
    )];
    super::forget_programs_through(&route, git_dir.as_path(), records.as_slice());
    assert_eq!(
        std::fs::read_dir(runtime.as_path())
            .expect("the runtime directory")
            .count(),
        0,
        "nothing listens at this worktree's address, so no server was started and no file of a service was written"
    );
    remove(root.as_path());
}

/// What:
///  A command that settles a push record tells the service of that record's worktree the records it settled,
///  and a command with nothing to forget reaches no service at all.
/// Why:
///   The values a settled record was given live in the service's process alone
///   (`push_record_waiting_for_its_programs`),
///   so the message is the only way they go,
///   and a command that reaches the service it does not hold a record for asks another worktree's memory to give
///   up what it never had.
///   `AskTheService` is the seam a real command uses,
///   and no control constructed it before this one:
///   the order control beside this one hands the route to `forget_programs_through` itself.
///   The stand-in service is a socket at the address this worktree's own route names,
///   so the proof is the connection the seam makes and the line it writes,
///   and never a claim about it.
///   The stand-in's address is the one this worktree's own route names,
///   so a route that reached another worktree's socket would leave this control's stand-in silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('aSettledRecordsValuesReachTheServiceOfTheirWorktree', () => {
///   const runtime = aRuntimeDirectoryOfItsOwn(); const gitDir = fixture('repository/.git/worktrees/topic');
///   const address = socketAddressOf(runtime, instanceOf(gitDir)); const service = bind(address);
///   runTheBodyWithAnEnvironmentOfItsOwn(modulePath(), 'a_settled_records_values_reach_the_service_of_their_worktree', [[RUNTIME_DIRECTORY_SWITCH, runtime]], [BUS_ADDRESS_SWITCH], () => {
///     const ask = new AskTheService(gitContext());
///     ask.forgetPrograms(gitDir, ['push-0123...-0123456789abcdef']);
///     expect(decodeClient(capturedLine)).toEqual({ type: 'forget-programs', gitDir, records: ['push-0123...-0123456789abcdef'] });
///     ask.forgetPrograms(gitDir, []);
///     expect(service.accept()).toBe(WOULD_BLOCK); // no record, no connection
///   });
/// });
/// ```
#[test]
fn a_settled_records_values_reach_the_service_of_their_worktree() {
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::{
        BUS_ADDRESS_SWITCH,
        RUNTIME_DIRECTORY_SWITCH,
    };
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of;
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::longest_runtime_directory;
    use crate::the_commit_command::reading_the_line_a_client_sent_as_a_message::service_protocol_decode_lines_to_messages::decode_client;
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service;
    use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
        ClientMessage,
        PROTOCOL_VERSION,
        RELEASE,
        ServiceMessage,
    };
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::bind;
    use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::try_instance_of;
    use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
        remove,

    };
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::{
        runtime_directory_parent,
        runtime_directory_under,
    };
    use std::ffi::OsStr;
    use std::io::{
        BufRead,
        Write,
    };
    use std::os::unix::net::UnixListener;
    use std::time::Duration;

    // What:     how long the stand-in service may take to take the line, and the empty call's proof may take to answer.
    // Why:      a stand-in that never answers must fail the control rather than hold the run,
    //           and the bound is the control's own wait rather than a ceiling the code owes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const PATIENCE = 30_000;
    // ```
    const PATIENCE: Duration = Duration::from_secs(30);

    // What:     the worktree's own Git directory, which names the instance every address and unit of that worktree.
    // Why:      the route the seam reads is chosen from this directory, so the stand-in must listen at the address this
    //           very directory names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = fixture('forget-through-the-seam'); const gitDir = join(root, 'repository/.git/worktrees/topic');
    // ```
    let root: PathBuf = fixture("forget-through-the-seam");
    let git_dir: PathBuf = root.join("repository/.git/worktrees/topic");
    std::fs::create_dir_all(git_dir.as_path()).expect("the worktree's Git directory");
    let instance: String =
        try_instance_of(git_dir.as_path()).expect("a Git directory that resolves");
    // What:     the longest runtime directory whose socket path still fits one socket address.
    // Why:      a longer one would move the address to an abstract name, and the stand-in would listen where the
    //           caller does not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const longest = longestRuntimeDirectory(instance);
    // ```
    let longest: usize = longest_runtime_directory(instance.as_str());
    let tag: &str = "fs";
    let parent: PathBuf = runtime_directory_parent("gf", longest.saturating_sub(1 + tag.len()));
    let runtime: PathBuf = runtime_directory_under(
        parent.as_path(),
        parent.as_os_str().len() + 1 + tag.len(),
        tag,
    );
    // What:     the records the command settled, in the shape a held push record's id has.
    // Why:      the assertion below names them, so a seam that sent another list or none would fail on these.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = ['push-0123456789abcdef0123456789abcdef01234567-0123456789abcdef'];
    // ```
    let records: Vec<String> = vec![String::from(
        "push-0123456789abcdef0123456789abcdef01234567-0123456789abcdef",
    )];
    // What:     the runtime directory the child is given, and the bus address it is told nothing of.
    // Why:      the route reads a session's places from the process, and a test build reads them only from what a
    //           control handed in, so the body runs in a child whose own places are the fixture's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = [[RUNTIME_DIRECTORY_SWITCH, runtime]]; const cleared = [BUS_ADDRESS_SWITCH];
    // ```
    let named: [(&str, &OsStr); 1] = [(RUNTIME_DIRECTORY_SWITCH, runtime.as_os_str())];
    let cleared: [&str; 1] = [BUS_ADDRESS_SWITCH];
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_settled_records_values_reach_the_service_of_their_worktree",
        named.as_slice(),
        cleared.as_slice(),
        || {
            // What:     the runtime directory this body was given, which is the one the seam's own route reads.
            // Why:      the child of this control is a second run of this test, so the directory it made for itself is not
            //           the one the parent handed in; binding at the given one is what makes the route and the stand-in
            //           the same address.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const given = runtimeDirectory()!; // the switch the parent set
            // ```
            let given: PathBuf =
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::runtime_directory()
                    .expect("the runtime directory this body was handed");
            // What:     the address this worktree's own service listens at, and the folder that address's file stands in.
            // Why:      a service's socket lives in a folder a start makes, and this stand-in is the first thing to
            //           write there, so the folder is made before the bind rather than by the seam.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const address = socketAddressOf(given, instance); mkdirSync(dirname(address.path), { recursive: true }); const service = bind(address);
            // ```
            let address: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind =
                socket_address_of(given.as_path(), instance.as_str());
            if let crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Path(socket) = &address {
                std::fs::create_dir_all(socket.parent().expect("a socket file inside a folder"))
                    .expect("the folder the socket stands in");
            }
            let service: UnixListener =
                bind(&address).expect("the stand-in service binds the address of this worktree");
            let served: UnixListener = service
                .try_clone()
                .expect("a second handle on the stand-in");
            // What:     the one line the stand-in reads, sent to the body that asserts on it.
            // Why:      the connection is made on another thread, so the assertion has to wait for the line to arrive
            //           rather than read a socket the serving thread holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [sender, receiver] = channel<string>();
            // ```
            let (sender, receiver) = std::sync::mpsc::channel::<String>();
            // What:     the stand-in's own thread: greet, read the one line, hand it over, and close.
            // Why:      the client waits for that close as the confirmation that the line was taken,
            //           so a thread that kept the stream open would make the call wait out its bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // spawn(() => { const [stream] = accept(served); write(stream, encodeService({ type: 'welcome', version, release }) + '\n'); const line = readLine(stream); sender.send(line); stream.destroy(); });
            // ```
            let serving = std::thread::spawn(move || {
                let (stream, _address) =
                    served.accept().expect("the seam connects to this service");
                let mut greeting: String = encode_service(&ServiceMessage::Welcome {
                    version: PROTOCOL_VERSION,
                    release: Some(String::from(RELEASE)),
                });
                greeting.push('\n');
                (&stream)
                    .write_all(greeting.as_bytes())
                    .expect("the greeting a service says first");
                let mut line: String = String::new();
                std::io::BufReader::new(&stream)
                    .read_line(&mut line)
                    .expect("the message the seam writes");
                sender.send(line).expect("the line the service read");
                drop(stream);
            });
            // What:     the seam a real command uses, with the fixture's own Git context.
            // Why:      the route is read from the process's places by this very function, so the child's environment
            //           is what makes this worktree's address the one it reaches.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const context = gitContext(); const ask = new AskTheService(context);
            // ```
            let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
                crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
            let ask: super::AskTheService<'_> = super::AskTheService {
                context: &context,
            };
            ask.forget_programs(git_dir.as_path(), records.as_slice());
            let line: String = receiver
                .recv_timeout(PATIENCE)
                .expect("the service the command's worktree names is told the records");
            // What:     the message the service reads, decoded the way the service decodes a client's line.
            // Why:      the values a settled record was given are given up by these ids,
            //           so a line naming another list or another worktree would leave them in the service's memory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(decodeClient(line)).toEqual({ type: 'forget-programs', gitDir, records });
            // ```
            assert_eq!(
                decode_client(line.as_str()),
                Ok(ClientMessage::ForgetPrograms {
                    git_dir: git_dir.clone(),
                    records: records.clone(),
                }),
                "the service is told the records this command settled, in this worktree"
            );
            let _joined = serving.join();
            // What:     the same seam asked to forget nothing, which must reach no service.
            // Why:      most commands that look at a repository settle no record at all,
            //           and a connection for them would start no work and ask a service to give up what it never held.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ask.forgetPrograms(gitDir, []);
            // ```
            ask.forget_programs(git_dir.as_path(), &[]);
            // What:     the next connection the stand-in would take, asked for without waiting.
            // Why:      a connection the empty call made is already queued by the time that call returns,
            //           so a refusal to take one at once is the proof that it made none.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // service.setNonblocking(true); expect(service.accept()).toBe(WOULD_BLOCK);
            // ```
            service
                .set_nonblocking(true)
                .expect("the stand-in asks for no connection without waiting");
            let after_the_empty_call = service.accept();
            assert!(
                matches!(after_the_empty_call, Err(ref error) if error.kind() == std::io::ErrorKind::WouldBlock),
                "a command with nothing to forget reached the service, which is the one act the message is not for"
            );
        },
    );
    remove(root.as_path());
}

/// What:
///  What a queued push line says of a service that could not be reached never speaks of a commit that was not made.
/// Why:
///   The sentences of a commit's failure do,
/// and the commit a queued push is of was made.
#[test]
fn a_failure_to_reach_a_service_says_nothing_about_an_unmade_commit() {
    let silent: String = super::why_no_service(
        &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure::NothingAnswered {
            address: String::from("somewhere"),
            waited: std::time::Duration::from_secs(1),
        },
    );
    assert_eq!(silent, "nothing answered at the service's address");
    let other: String = super::why_no_service(
        &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure::OtherRelease,
    );
    assert_eq!(other, "the attempt ended as `other-release`");
}
