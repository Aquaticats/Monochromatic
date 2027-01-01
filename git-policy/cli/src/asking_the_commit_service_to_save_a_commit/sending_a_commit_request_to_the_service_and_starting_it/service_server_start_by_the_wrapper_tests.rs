//! Controls of the one start of a worktree's service:
//! the starter marker,
//! its takeover when its owner is gone,
//! and the greeting that says a service is there.

use super::*;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path as pid_note;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper_the_marker::holder_is_alive;
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_server_start_greeting::GREETING_POLL;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use std::process::Child;
use std::time::Instant;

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
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::track_for_this_thread(directory.as_path());
    return directory;
}

/// What:
///  The wait the control of the manager's path gives the start,
///  shorter than the commit's own `START_WAIT`.
/// Why:
///  A control that gave `START_WAIT` would spend ten seconds proving that a manager's start which must not answer
///  before the ending does not answer,
///  and the greeting the control itself starts is what answers the wait;
///  the code's own bound is proved in the start's own controls,
///  which give it the whole of `START_WAIT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_CONTROLS_OWN_WAIT = 1_000;
/// ```
const A_CONTROLS_OWN_WAIT: Duration = Duration::from_secs(1);

/// What:
///  The longest a child of these controls is waited for once it has been asked to end.
/// Why:
///  Each child here is the control's own and has been killed,
///  so the bound only keeps a child the kernel holds from holding the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_CHILD_ENDS_WITHIN = 30_000;
/// ```
const A_CHILD_ENDS_WITHIN: Duration = Duration::from_secs(30);

/// What:
///  A process of this control's own,
///  in a process group and a session of its own,
///  which stands in for the service the worktree's note names.
/// Why:
///  The ending that follows a manager's start which made nothing answer signals the process the note proves,
///  so the control provides one to be signalled.
///  The child is started through `spawn_owned`,
///  so it leads a group of its own and dies with this control however it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = spawnOwned(blockingShellOnAPipe());
/// ```
fn a_process_group_of_this_controls_own(name: &str) -> Child {
    // What: `/bin/sh -c 'read _'` blocks on its standard input, whose write end this child's handle keeps open.
    // Why:  the child stays alive until this control ends it without calling `/bin/sleep` or `/usr/bin/tail`,
    //       and a copied multicall coreutils binary under another name would refuse its unknown program name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnCommand('/bin/sh', ['-c', 'read _']).stdin('piped');
    // ```
    let mut command: std::process::Command = std::process::Command::new("/bin/sh");
    command
        .args(["-c", "read _"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).unwrap_or_else(|error| {
        panic!("{name} could not be started: {error}");
    });
}

/// What:
///  Waits,
///  bounded by `bound`,
///  for the service at `address` to greet.
/// Why:
///  The start's own wait stands in the program library;
///  these controls of the greeting ask it the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitsForAGreeting(address, bound): boolean // a greeting before the bound
/// ```
fn waits_for_a_greeting(
    address: &Bind,
    bound: Duration,
) -> bool {
    let deadline: Instant = Instant::now() + bound;
    loop {
        if answered(address) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(GREETING_POLL);
    }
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
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service(
            &crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Welcome {
                version:
                    crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::PROTOCOL_VERSION,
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
        manager: None,
    };
}

/// What:
///  Whether the process of this number has ended,
///  also while its parent has not reaped it yet.
/// Why:
///  An ended child still answers a signal until it is reaped,
///  so only the state the kernel names tells the two apart.
fn has_ended(pid: i32) -> bool {
    let Ok(text) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
        return true;
    };
    // The program's name stands in parentheses and may hold any character, so the state is read after the last one.
    return match text.rsplit_once(')') {
        Some((_number_and_name, rest)) => rest.trim_start().starts_with('Z'),
        None => false,
    };
}

/// What:
///  A manager's start that made nothing answer ends the service this worktree's own note proves,
///  and the plain start then makes a service greet.
///  `/bin/true` stands in for the manager:
///  it answers the probe,
///  takes the start and starts nothing.
/// Why:
///  The proof of which process to end is the note the service writes with its own birth identity,
///  so the ending this command hands the program library reads that note and nothing else
///  (round A3's `end_the_service` with `only` nothing).
///  That the library never signals the process number a manager's start reports,
///  which may name another process by then,
///  is proved by its own control,
///  `the_number_a_start_through_the_manager_reports_is_never_signalled`.
#[test]
fn a_manager_s_start_that_made_nothing_answer_is_ended_through_the_worktree_s_note() {
    let root: PathBuf = folder("manager-ends-its-own");
    let socket: PathBuf = root.join("3f9a.sock");
    let journal: PathBuf = root.join("journal");
    std::fs::create_dir_all(journal.as_path()).expect("the journal folder");
    std::fs::create_dir_all(root.as_path()).expect("the instance folder");
    let base_started: PathBuf = root.join("base-started.txt");
    // What: the base's start is a stand-in that records that it ran, then lives two seconds and ends by itself.
    // Why:  the base's own wait ends early when the program it started is gone, so a stand-in that exited at once would hide the greeting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = writeStandIn(join(root, 'service-program'), `#!/bin/sh\nprintf 'started\\n' >> '${baseStarted}'\nexec sleep 2\n`);
    // ```
    let program: PathBuf = root.join("service-program");
    std::fs::write(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> '{}'\nexec sleep 2\n",
            base_started.display()
        ),
    )
    .expect("the stand-in is written");
    std::fs::set_permissions(
        program.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("the stand-in runs");
    // What: the service this worktree's note will name, as a process of this control's own.
    // Why: the ending reads the note and signals the process the note proves, so the control provides one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = aProcessGroupOfThisControlsOwn('the service');
    // ```
    let mut service: Child = a_process_group_of_this_controls_own("the service");
    // What: the service's own number.
    // Why: the note carries it, and the control reads its child's state by that child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const servicePid = service.pid;
    // ```
    let service_pid: i32 = i32::try_from(service.id()).expect("a process number");
    // What: the note the service writes when it binds, written by the note's own writer for that process's number.
    // Why: the writer spells the identity exactly as the door proves it (the birth, this boot, the PID namespace and the
    //      machine), so a control that typed the text here could drift from the spelling the door reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // write(pidNote(root, '3f9a'), servicePid);
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::write(
        pid_note(root.as_path(), "3f9a").as_path(),
        service_pid,
    )
    .expect("the service's own note");
    assert!(
        process_birth_identity(i64::from(service_pid))
            .expect("a readable identity")
            .is_some(),
        "the service the note names is a live process"
    );
    // What: the greeting: a server binds the address once the service the note names has ended.
    // Why:  the control's own wait is what its greeting answers, so no control here waits a service that did not come up.
    //       A fixed time before the greeting let a busy computer greet before the ending had run,
    //       and a service that is never ended is never greeted for, which the first assertion below reports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const greeter = thread(() => { while (!hasEnded(servicePid)) sleep(10); listen(socket); });
    // ```
    let greeted_socket: PathBuf = socket.clone();
    let greeter = std::thread::spawn(move || {
        let waiting_since: Instant = Instant::now();
        while !has_ended(service_pid) {
            if waiting_since.elapsed() > A_CHILD_ENDS_WITHIN {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let Ok(listener) = std::os::unix::net::UnixListener::bind(greeted_socket.as_path()) else {
            return;
        };
        let line: String = format!(
            "{}\n",
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service(
                &crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Welcome {
                    version: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::PROTOCOL_VERSION,
                    release: Some(String::from("test")),
                }
            )
        );
        let began: Instant = Instant::now();
        while began.elapsed() < Duration::from_secs(20) {
            if let Ok((mut stream, _)) = listener.accept() {
                use std::io::Write;
                let _sent = stream.write_all(line.as_bytes());
            }
        }
    });
    let server: ServerToStart = ServerToStart {
        address: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Path(socket.clone()),
        directory: root.clone(),
        runtime_dir: root.clone(),
        instance: String::from("3f9a"),
        git_dir: PathBuf::from("/repo/.git"),
        journal,
        git: PathBuf::from("/usr/bin/git"),
        program,
        manager: Some(PathBuf::from("/bin/true")),
    };
    let began: Instant = Instant::now();
    let attempt: StartAttempt = start_within(&server, A_CONTROLS_OWN_WAIT);
    let took: Duration = began.elapsed();
    assert_eq!(
        attempt,
        StartAttempt::Greeted,
        "the greeting the control started answers the wait: {attempt:?}"
    );
    let waited: std::io::Result<Option<std::process::ExitStatus>> = service.try_wait();
    let service_ended: bool = matches!(waited.as_ref(), Ok(Some(_status)));
    if !service_ended {
        let _killed: std::io::Result<()> = service.kill();
        let _reaped: std::io::Result<std::process::ExitStatus> =
            monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
                service,
                A_CHILD_ENDS_WITHIN,
            );
    }
    std::mem::forget(greeter);
    assert!(
        service_ended,
        "the service this worktree's note proves is the one that was ended, so the address could be bound by what greets (wait: {waited:?}): {took:?}"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A start whose wait runs out while something holds the address
///  answers that another command is starting the service,
///  so the caller keeps waiting.
/// Why:
///  A service that was leaving,
///  so that the server this command started could not bind,
///  is a service about to be free,
///  and reporting a start that did not greet would fail a commit for it.
#[test]
fn a_wait_that_runs_out_while_the_address_is_held_waits_for_that_service() {
    let root: PathBuf = folder("held-at-end");
    let socket: PathBuf = root.join("3f9a.sock");
    let base_started: PathBuf = root.join("base-started.txt");
    // What: the plain start's program is a stand-in that records that it ran, outlives the wait and binds nothing.
    // Why:  a program that ended during the wait would be started again rather than waited for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = writeStandIn(join(root, 'service-program'), `#!/bin/sh\nprintf 'started\\n' >> '${baseStarted}'\nexec sleep 6\n`);
    // ```
    let program: PathBuf = root.join("service-program");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf 'started\\n' >> '{}'\nexec sleep 6\n",
            base_started.display()
        )
        .as_bytes(),
    );
    // What: a thread takes the address once the server of this command runs, and greets nothing on it.
    // Why:  the two looks before the start must find the address free, and the looks of the wait must find it held.
    //       The listener is what the thread returns, so it stays open until the control reads that value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holder = thread(() => { while (!exists(baseStarted)) sleep(25); return listen(socket); });
    // ```
    let held_socket: PathBuf = socket.clone();
    let started_record: PathBuf = base_started.clone();
    let holder = std::thread::spawn(move || {
        let waiting_since: Instant = Instant::now();
        while !started_record.exists() {
            if waiting_since.elapsed() > A_CHILD_ENDS_WITHIN {
                return None;
            }
            std::thread::sleep(GREETING_POLL);
        }
        return std::os::unix::net::UnixListener::bind(held_socket.as_path()).ok();
    });
    let server: ServerToStart = ServerToStart {
        address: Bind::Path(socket.clone()),
        directory: root.clone(),
        runtime_dir: root.clone(),
        instance: String::from("3f9a"),
        git_dir: PathBuf::from("/repo/.git"),
        journal: root.join("journal"),
        git: PathBuf::from("/usr/bin/git"),
        program,
        manager: None,
    };
    let attempt: StartAttempt = start_within(&server, Duration::from_secs(3));
    let held = holder.join().expect("the holder thread");
    assert!(held.is_some(), "the control took the address");
    assert_eq!(
        attempt,
        StartAttempt::AnotherCommandStartsIt,
        "the address is held when the wait runs out"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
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
