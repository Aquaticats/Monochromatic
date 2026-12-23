//! Controls of the one start of a worktree's service:
//! the starter marker,
//! its takeover when its owner is gone,
//! and the greeting that says a service is there.

use super::*;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path as pid_note;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_server_start_by_the_wrapper_the_marker::holder_is_alive;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_start_through_the_manager::SCOPE_START_EXTRA;
use std::process::Child;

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
///  The wait the two controls of the scope's path give the start,
///  shorter than the commit's own `START_WAIT`.
/// Why:
///  A control that gave `START_WAIT` would spend ten seconds proving that a scope which must not answer before the
///  ending does not answer,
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
///  A holder of this control's own,
///  in a process group and a session of its own,
///  which is what a process number the kernel has given to another command would name.
/// Why:
///  The ending a scope falls back to must reach the note's service and never a group whose number the scope happened to report,
///  so this control puts a stranger's group exactly where that reused number would be.
///  The child is started through `spawn_owned`,
///  so it leads a group of its own and dies with this control however it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stranger = spawnOwned(tailFollowingNothing());
/// ```
fn a_process_group_of_this_controls_own(name: &str) -> Child {
    // What: `tail --follow=name --retry /dev/null` waits for a name that never appears, so the child stays alive until this control ends it.
    // Why:  a stand-in that outlives its use is a group the control reads as untouched, and a `/bin/sleep` here would outlive this control under an enforced profile.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnCommand('/usr/bin/tail', ['--follow=name', '--retry', '/dev/null']);
    // ```
    let mut command: std::process::Command = std::process::Command::new("/usr/bin/tail");
    command
        .args(["--follow=name", "--retry", "/dev/null"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).unwrap_or_else(|error| {
        panic!("{name} could not be started: {error}");
    });
}

/// What:
///  Whether a child of this control is still running,
///  read by reaping it rather than by a signal.
/// Why:
///  A killed child that is not reaped yet is a zombie,
///  and a zombie still answers a signal,
///  so the answer this control trusts is the one `try_wait` gives for its own child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const running = child.tryWait() === undefined;
/// ```
fn is_running(child: &mut Child) -> bool {
    return matches!(child.try_wait(), Ok(None));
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
///  A scope that made nothing answer ends the service this worktree's own note proves,
///  and never a process named by the number the scope reported.
/// Why:
///  A number read earlier is a number the kernel may have given to another process group by then,
///  and ending that group is harm outside the repository.
///  The proof that exists is the note the service writes with its own birth identity,
///  so this control puts a stranger's group where the reused number would be.
///  This control reaches round A3's `end_the_service` with `only` nothing,
///  which is the proof-by-note item of that round;
///  `a_scope_that_reports_no_process_number_does_not_hold_the_base_start_back` reaches the converse:
///  a scope that reported nothing ends nothing.
#[test]
fn a_scope_that_made_nothing_answer_ends_its_own_service_and_no_other() {
    let root: PathBuf = folder("scope-ends-its-own");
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
    // What: the stranger: another group of this control's own, whose leader's number the seam reports as the scope's leader.
    // Why: a scope's ending that trusted that number would end this group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stranger = aProcessGroupOfThisControlsOwn('the stranger');
    // ```
    let mut stranger: Child = a_process_group_of_this_controls_own("the stranger");
    // What: the stranger's own number, which is the one the seam reports.
    // Why: the ending must not reach it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const strangerPid = stranger.pid;
    // ```
    let stranger_pid: i32 = i32::try_from(stranger.id()).expect("a process number");
    // What: what the scope reports: the stranger's number, which names no service of this worktree.
    // Why: the number is exactly the harm the review found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = () => Promise.resolve(strangerPid);
    // ```
    let mut asked: Box<dyn FnMut(&Path, &ServerToStart) -> std::io::Result<Option<i32>>> =
        Box::new(move |_program, _server| {
            return Ok(Some(stranger_pid));
        });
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
        address: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind::Path(socket.clone()),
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
    let attempt: StartAttempt = start_seamed(&server, A_CONTROLS_OWN_WAIT, asked.as_mut());
    let took: Duration = began.elapsed();
    assert_eq!(
        attempt,
        StartAttempt::Greeted,
        "the greeting the control started answers the wait: {attempt:?}"
    );
    let stranger_running: bool = is_running(&mut stranger);
    let service_ended: bool = matches!(service.try_wait(), Ok(Some(_status)));
    if stranger_running {
        let _killed: std::io::Result<()> = stranger.kill();
    }
    let _reaped: std::io::Result<std::process::ExitStatus> =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
            stranger,
            A_CHILD_ENDS_WITHIN,
        );
    if !service_ended {
        let _also_killed: std::io::Result<()> = service.kill();
        let _also_reaped: std::io::Result<std::process::ExitStatus> =
            monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
                service,
                A_CHILD_ENDS_WITHIN,
            );
    }
    std::mem::forget(greeter);
    assert!(
        stranger_running,
        "the process group whose number the scope reported is untouched, because a number is no proof of what it names by then: {took:?}"
    );
    assert!(
        service_ended,
        "and the service this worktree's note proves is the one that was ended, so the address could be bound by what greets: {took:?}"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A scope that reports no process number does not hold the base's start back,
///  and the server it starts later is greeted by the caller's own wait.
/// Why:
///  A shipped second with no measurement and no owner decision behind it is not a bound this round may keep,
///  so the wait goes:
///  a scope whose middle process reported no number may still start a server,
///  and the base's start is what makes the commit's service exist.
///  Waiting the second spends the command's own wait on a scope that has not answered,
///  and the server that arrives later finds the address taken.
///  This control reaches the ending of round A3 with nothing to end:
///  no number was reported,
///  so no scope of this command is proven.
#[test]
fn a_scope_that_reports_no_process_number_does_not_hold_the_base_start_back() {
    let root: PathBuf = folder("scope-without-a-number");
    let socket: PathBuf = root.join("3f9a.sock");
    let base_started: PathBuf = root.join("base-started.txt");
    // What: the base's start is a stand-in that records that it ran, lives two seconds and ends by itself, and binds nothing.
    // Why:  the control's claim is that the base started before the scope's server was up, and the base's own wait ends early when its program is gone.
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
    let server: ServerToStart = ServerToStart {
        address: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind::Path(socket.clone()),
        directory: root.clone(),
        runtime_dir: root.clone(),
        instance: String::from("3f9a"),
        git_dir: PathBuf::from("/repo/.git"),
        journal: root.join("journal"),
        git: PathBuf::from("/usr/bin/git"),
        program,
        manager: Some(PathBuf::from("/bin/true")),
    };
    // What: what the scope does: a server of its own greets the address a moment later, and no number came back for it.
    // Why:  that is the state a manager's scope leaves when its middle process reported nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = () => { thread(() => { sleep(300); listen(socket); }); return undefined; };
    // ```
    let late_socket: PathBuf = socket.clone();
    let mut asked: Box<dyn FnMut(&Path, &ServerToStart) -> std::io::Result<Option<i32>>> = Box::new(
        move |_program, _server| {
            let scope_socket: PathBuf = late_socket.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(300));
                let Ok(listener) = std::os::unix::net::UnixListener::bind(scope_socket.as_path())
                else {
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
                while began.elapsed() < Duration::from_secs(5) {
                    if let Ok((mut stream, _)) = listener.accept() {
                        use std::io::Write;
                        let _sent = stream.write_all(line.as_bytes());
                    }
                }
            });
            return Ok(None);
        },
    );
    let attempt: StartAttempt = start_seamed(&server, A_CONTROLS_OWN_WAIT, asked.as_mut());
    assert_eq!(
        attempt,
        StartAttempt::Greeted,
        "the scope's own server greets, and that is this command's answer"
    );
    assert!(
        base_started.exists(),
        "the base's start is not held back by a scope that reported no number: {}",
        std::fs::read_to_string(base_started.as_path()).unwrap_or_default()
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
