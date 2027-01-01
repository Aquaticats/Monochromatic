//! What:
//!  Controls of `service stop`:
//!  a service that answers is asked to leave and the command says so;
//!  an address nothing answers on is nothing to stop;
//!  a Git directory that cannot be resolved,
//!  and an account with nowhere to listen,
//!  stop nothing;
//!  a service that does not answer,
//!  and one that greets and does not leave,
//!  are ended through the note that names them;
//!  and a note that names no process never reaches a signal.
//! Why:
//!  Each control is one answer the command gives,
//!  and the two ending controls are the state every failure of this program sends a person here for.

use super::*;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    PROTOCOL_VERSION,
    ServiceMessage,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
    spawn_owned_quiet,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::io::{
    Read,
    Write,
};
use std::os::fd::FromRawFd;
use std::os::unix::io::AsRawFd;
use std::os::unix::net::UnixListener;
use std::process::Child;
use std::time::Duration;

/// What:
///  How long a control waits for the helper process it started to end:
///  a `Duration`,
///  whose siblings a reader might expect are `Instant` and a count of milliseconds.
/// Why:
///   A process the door has signalled ends at once,
///  so this is far past that moment,
///  and only a program the kernel never ended reaches it and is left to the reaper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_CHILD_ENDS_WITHIN = 30_000;
/// ```
const A_CHILD_ENDS_WITHIN: Duration = Duration::from_secs(30);

/// What:
///  How long a control looks between two asks whether its helper still runs:
///  a poll of the control's own,
///  never the code's promise.
/// Why:
///   The claim "the signal did not reach it" is read from the process table,
///  and one look is one answer of the kernel's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_LOOK = 10; // milliseconds
/// ```
const A_LOOK: Duration = Duration::from_millis(10);

/// What:
///  A folder of this control's own,
///  short enough for a socket path,
///  named for the control that made it.
/// Why:
///  A socket path holds 107 bytes,
///  which a fixture root the person points the tests at would not leave,
///  so the folder stands in a place this account offers for short names.
///  `runtime_directory_parent` picks that place,
///  names the folder with a random token and makes it exclusively,
///  and hands it to the thread's fixtures,
///  which remove it however this control ends,
///  a panic included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = runtimeDirectoryParent(`ss-${name}`, LONGEST_SOCKET_PATH - (1 + 's.sock'.length));
/// ```
fn folder(name: &str) -> PathBuf {
    // What: the most bytes the folder may take, so a socket's own name and the separator before it still fit.
    // Why: a longer folder leaves the socket's name nowhere to end, and the kernel refuses that path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const longest = LONGEST_SOCKET_PATH - (1 + '.sock'.length);
    // ```
    let longest: usize =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::LONGEST_SOCKET_PATH - (1 + ".sock".len());
    // `runtime_directory_parent` is the shared chooser of a short folder a thread owns.
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::runtime_directory_parent(
        format!("ss-{name}").as_str(),
        longest,
    );
}

/// What:
///  A socket path of this control's own,
///  inside `folder(name)`.
/// Why:
///  Every control binds or looks at one address,
///  and the folder's name says which control left it behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const address = (name) => join(folder(name), 'service.sock');
/// ```
fn address(name: &str) -> PathBuf {
    return folder(name).join("service.sock");
}

/// What:
///  A line of this protocol as the service writes it:
///  the encoded message and the line feed that ends it.
/// Why:
///   A greeting is read as one line,
///  so a control that plays the service writes exactly what the service writes (`encode_service`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = (message) => encodeService(message) + '\n';
/// ```
fn line(message: &ServiceMessage) -> Vec<u8> {
    // `encode_service` builds the protocol's own text for one message.
    let mut bytes: Vec<u8> = encode_service(message).into_bytes();
    bytes.push(b'\n');
    return bytes;
}

/// What:
///  The standard-error text of a plan that carries one.
/// Why:
///   A control reads the sentence the person would read,
///  and a plan that carries none says nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stderrOf = (action) => action.stderr ?? '';
/// ```
fn stderr_of(action: &Action) -> &str {
    return match action {
        Action::Exit {
            stderr,
            ..
        } => stderr.as_str(),
        _ => "",
    };
}

/// What:
///  The standard-output text of a plan that carries one.
/// Why:
///   A control reads the sentence the person would read,
///  and a plan that carries none says nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stdoutOf = (action) => action.stdout ?? '';
/// ```
fn stdout_of(action: &Action) -> &str {
    return match action {
        Action::Exit {
            stdout,
            ..
        } => stdout.as_str(),
        _ => "",
    };
}

/// What:
///  The exit status of a plan.
/// Why:
///   Every control says whether the command treated its state as a failure,
///  and the status is that answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const codeOf = (action) => action.code ?? -1;
/// ```
fn code_of(action: &Action) -> i32 {
    return match action {
        Action::Exit {
            code,
            ..
        } => *code,
        _ => -1,
    };
}

/// What:
///  The note the service writes for `pid`,
///  beside `directory`,
///  as that process's own identity and the boot it was read in.
/// Why:
///   The control writes the note the service would write,
///  so the door is asked exactly what a command finds beside a service's address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noteFor = (directory, instance, pid) => writeFileSync(pidNote(directory, instance), `${pid} ${identityOfBirth(birthOf(pid))}\n`);
/// ```
fn note_for(
    directory: &Path,
    instance: &str,
    pid: i32,
) -> PathBuf {
    // `pid_note` is the note's own name in that folder, which every reader of the service asks for.
    let note: PathBuf = pid_note(directory, instance);
    // What: `process_birth_identity` is the kernel's start tick for `pid`, or nothing when no process has the number.
    // Why:  A note whose identity is not the process's own would name nothing, and the control would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identity = processBirthIdentity(pid) ?? '';
    // ```
    let identity: String = monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(i64::from(pid))
        .expect("a readable process record")
        .expect("the process this control started is alive");
    // What: `identity_of_birth` spells that birth the way a lock's record and the note both spell it:
    //       the birth, then this boot, the PID namespace and the machine.
    // Why:  the note's reader proves that boot before any signal, so a note of the birth alone would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = identityOfBirth(identity); // `linux:8423337#<boot>#<scope>#<machine>`
    // ```
    let written: String = crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::identity_of_birth(identity.as_str());
    // `expect` ends the control when the note cannot be written, and `format!` builds the text the service writes.
    std::fs::write(note.as_path(), format!("{pid} {written}\n"))
        .expect("the note the service would write");
    return note;
}

/// What:
///  A helper process no signal has reached yet,
///  owned by this test thread so it dies with the control.
/// Why:
///   The ending needs a live process the note can name,
///  and `/bin/sleep` is a program this crate's other ending controls use for exactly that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const a_process_to_end = () => spawnOwnedQuiet(new Command('/bin/sleep').arg('120'));
/// ```
fn a_process_to_end() -> Child {
    return spawn_owned_quiet(std::process::Command::new("/bin/sleep").arg("120"))
        .expect("a process to end");
}

/// What:
///  Whether `process` still runs after `window`.
/// Why:
///   A signal the door did not send is proven by a process that is still there,
///  and the window is long enough for a wrongly sent signal to land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stillRunningAfter = (child, window) => { const until = Date.now() + window; while (Date.now() < until) { if (child.exitCode !== null) return false; sleep(A_LOOK); } return child.exitCode === null; };
/// ```
fn still_running_after(
    process: &mut Child,
    window: Duration,
) -> bool {
    // `Instant::now() + window` is the end of the window the control watches.
    let until: Instant = Instant::now() + window;
    loop {
        // What: `try_wait` asks the kernel whether the child has ended, without waiting for it.
        // Why:  A child the kernel ended is not still running, and the answer is read without blocking.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (child.tryWait() !== undefined) return false;
        // ```
        if matches!(process.try_wait(), Ok(Some(_ended))) {
            return false;
        }
        // `Instant::now() >= until` ends the watch at its window, which is the control's own harness.
        if Instant::now() >= until {
            return true;
        }
        // One cadence of the control's own between two looks.
        std::thread::sleep(A_LOOK);
    }
}

/// What:
///  A listener that greets every connection and holds it,
///  as a service inside a landing that never ends does,
///  on a thread of this control's own.
/// Why:
///   `answered` reads a greeting and `ask_to_retire` sends its ask to a service that greets,
///  so a control of "greeted and did not leave" needs a service that greets and then stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aGreeterThatHolds = (listener) => spawn(() => { while (true) { const [stream] = listener.accept(); stream.write(greeting); held.push(stream); } });
/// ```
fn a_greeter_that_holds(listener: UnixListener) {
    // What: `encode_service` makes the same greeting the service sends, so the command reads a service this program
    //      wrote.
    // Why:  A greeting of another shape would be silence to `answered`, and the control would test nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const greeting = encodeService({ kind: 'welcome', version: PROTOCOL_VERSION, release: 'control' });
    // ```
    let greeting: String = encode_service(&ServiceMessage::Welcome {
        version: PROTOCOL_VERSION,
        release: Some(String::from("control")),
    });
    // What: `std::thread::spawn` starts the stand-in service beside the control, and `mem::forget` keeps the control
    //      from waiting on a thread that accepts for ever.
    // Why:  The thread holds the listener, so a control that joined it would wait on the socket it still holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const greeter = spawn(() => { const held = []; while (true) { const [stream] = listener.accept(); stream.write(`${greeting}\n`); held.push(stream); if (held.length > 64) held.shift(); } });
    // ```
    let greeter = std::thread::spawn(move || {
        // What: `Vec::new()` is an empty owned list of the connections this stand-in keeps open.
        // Why:  A connection the stand-in closes would be a service that left, which is the state this control
        //      must not reach.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = [];
        // ```
        let mut held: Vec<std::os::unix::net::UnixStream> = Vec::new();
        loop {
            // `accept` takes the next connection, and a refusal is the listener being closed, which ends the thread.
            match listener.accept() {
                Ok((mut stream, _peer)) => {
                    // What: `write_all` sends the greeting and its line feed on this connection.
                    // Why:  `answered` reads one line, so a greeting with no terminator would be silence.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // stream.write(`${greeting}\n`);
                    // ```
                    let _sent = stream.write_all(format!("{greeting}\n").as_bytes());
                    held.push(stream);
                    if held.len() > 64 {
                        // What: `remove(0)` drops the oldest connection, whose handle closes with it.
                        // Why:  A stand-in that kept every connection would end when this machine ran out of descriptors.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // held.shift();
                        // ```
                        let _oldest: std::os::unix::net::UnixStream = held.remove(0);
                    }
                }
                Err(_closed) => return,
            }
        }
    });
    std::mem::forget(greeter);
}

/// What:
///  A listener whose bound socket only a child process holds,
///  so ending that child frees the address.
/// Why:
///   The ending's success sentence is a claim that the address is free,
///  and only a control whose listener dies with the process the note names can read that sentence.
///   A `Stdio` on a copy of the listener's descriptor hands the socket to `/bin/sleep`,
///  which holds every descriptor it is given until it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aSilentServiceInAChild = (socket) => { const listener = bind(socket); const copy = dup(listener.fd); const child = spawnOwnedQuiet(new Command('/bin/sleep').arg('120').stdin(copy)); drop(listener); return child; };
/// ```
fn a_silent_service_in_a_child(socket: &Path) -> Child {
    // What: `UnixListener::bind` makes the socket file and the listening socket at this path.
    // Why:  The address must be one a connection reaches, and a bound socket is the only thing that answers one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listener = createServer().listen(socket);
    // ```
    let listener: UnixListener = UnixListener::bind(socket).expect("the service's address");
    // What: `libc::dup` copies the listening descriptor, so the child can own one while the control closes its own.
    // Why:  `Stdio::from_raw_fd` takes ownership of the number it is given, so the child must be handed a copy and
    //      never the descriptor this control still holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copy = duplicateDescriptor(listener.fd);
    // ```
    // SAFETY: `dup` reads one live descriptor of this process and returns a new number, or -1; it touches no memory.
    let copy: std::os::fd::RawFd = unsafe { libc::dup(listener.as_raw_fd()) };
    assert!(copy >= 0, "a copy of the listening descriptor");
    // What: `Stdio::from_raw_fd` is the child's standard input holding that descriptor.
    // Why:  `/bin/sleep` reads no input, so the descriptor is never closed by it, and the socket stays bound while the
    //      child lives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handed = stdioFromDescriptor(copy);
    // ```
    // SAFETY: `copy` is the descriptor `dup` just made for this child and no other owner holds it.
    let handed: std::process::Stdio = unsafe { std::process::Stdio::from_raw_fd(copy) };
    let mut command: std::process::Command = std::process::Command::new("/bin/sleep");
    // What: `arg("120")` makes the child outlive every bound of this control, and the three streams are set here because
    //      `spawn_owned_quiet` would replace the standard input that carries the socket.
    // Why:  The child must hold the address and nothing else of this control's, and a stream left inheriting this test's
    //      output would hold the run's pipe open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(['120']).stdin(handed).stdout(null).stderr(null);
    // ```
    command
        .arg("120")
        .stdin(handed)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // What: `spawn_owned` starts the child as a process of its own, in a group and with the parent-death signal, so the
    //      test's owner ends it however this control ends.
    // Why:  It leaves the streams this call set, where `spawn_owned_quiet` would set them itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = spawnOwned(command);
    // ```
    let process: Child = spawn_owned(&mut command).expect("the process that holds the address");
    // What: `drop(listener)` closes this control's own copy of the descriptor.
    // Why:  The child must be the only holder, so that ending it frees the address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // listener.close();
    // ```
    drop(listener);
    return process;
}

/// What:
///  A service that answers is asked to leave,
///  and the command says it has.
/// Why:
///  This is the whole of the command:
///  the retire message a replacement sends,
///  over the worktree's own address,
///  with no manager anywhere in it.
#[test]
fn a_service_that_answers_is_asked_to_leave_and_the_command_says_so() {
    // `address` is this control's own socket path, and `folder` the directory the note would sit in.
    let socket: PathBuf = address("asked");
    let directory: PathBuf = socket.parent().expect("the socket's folder").to_path_buf();
    // What: `UnixListener::bind` makes the service's address, and `accept` in the thread is the service taking the ask.
    // Why:  The command asks before it waits, so the stand-in must take the connection and read it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = createServer().listen(socket);
    // ```
    let service: UnixListener = UnixListener::bind(socket.as_path()).expect("the service listens");
    // What: `channel` hands the thread's answer back to the control, and `spawn` runs the stand-in.
    // Why:  The control must know the ask arrived, and only the thread that read it knows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const told = new Channel();
    // ```
    let (told, heard) = std::sync::mpsc::channel::<bool>();
    let serving = std::thread::spawn(move || {
        // `accept` takes the connection the command's ask arrives on, and a refusal ends the stand-in.
        while let Ok((mut stream, _peer)) = service.accept() {
            // `write_all` sends the greeting the command reads before it asks.
            let _sent = stream.write_all(
                line(&ServiceMessage::Welcome {
                    version: PROTOCOL_VERSION,
                    release: Some(String::from("control")),
                })
                .as_slice(),
            );
            // What: `[0; 256]` is a fixed buffer of bytes, and `read` fills as much of it as one read gives.
            // Why:  The ask is one short line, and a buffer of the protocol's own size reads it whole.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const heard = Buffer.alloc(256);
            // ```
            let mut asked: [u8; 256] = [0; 256];
            if let Ok(read) = stream.read(&mut asked) {
                // What: `from_utf8_lossy` reads the bytes as text, and `into_owned` keeps the text past the buffer.
                // Why:  The protocol's words are text, and the control asks whether the ask is among them.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const text = heard.subarray(0, read).toString();
                // ```
                let text: String = String::from_utf8_lossy(&asked[..read]).into_owned();
                if text.contains("retire") {
                    // `send(true)` reports the ask, and the stand-in returns, so the address stops answering.
                    let _said = told.send(true);
                    return;
                }
            }
        }
    });
    // `stop_at_the_address` is the command, asked at the stand-in's own address and folder.
    let stopped: Action =
        stop_at_the_address(&Bind::Path(socket.clone()), directory.as_path(), "3f9a");
    // What: `recv_timeout` waits for the thread's report within a window of the control's own.
    // Why:  A stand-in that never read the ask would leave the command waiting for its bound, and the control says so
    //      instead of passing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await heard.receiveWithin(A_CHILD_ENDS_WITHIN)).toBe(true);
    // ```
    let asked_at_all: bool = heard
        .recv_timeout(A_CHILD_ENDS_WITHIN)
        .expect("the service was asked to leave");
    assert!(asked_at_all, "the ask arrived");
    assert_eq!(
        stdout_of(&stopped),
        "The commit service of this worktree (instance 3f9a) was asked to leave and has left.\n"
    );
    assert_eq!(stderr_of(&stopped), "", "nothing is asked of the person");
    assert_eq!(code_of(&stopped), 0, "a service that left is not a failure");
    // What: `mem::forget` keeps the control from waiting on the thread that accepted its last connection.
    // Why:  The stand-in has returned already on the ask, and a join would still be a wait with no need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // forget(serving);
    // ```
    std::mem::forget(serving);
}

/// What:
///  An address nothing answers on is nothing to stop,
///  and that is said without a failure.
/// Why:
///  A worktree whose service has exited is the ordinary state between commands.
#[test]
fn an_address_nothing_answers_on_is_nothing_to_stop() {
    let socket: PathBuf = address("none");
    // `parent` is the folder the command would look in for the note, which is the socket's own.
    let directory: PathBuf = socket.parent().expect("the socket's folder").to_path_buf();
    let stopped: Action = stop_at_the_address(&Bind::Path(socket), directory.as_path(), "3f9a");
    assert_eq!(
        stdout_of(&stopped),
        "No commit service answers for this worktree (instance 3f9a), so there was nothing to stop.\n"
    );
    assert_eq!(stderr_of(&stopped), "");
    assert_eq!(code_of(&stopped), 0, "nothing to stop is not a failure");
}

/// What:
///  A Git directory that cannot be resolved stops nothing and names the cause.
/// Why:
///  The instance name is a hash of that directory,
///  so a directory that cannot be resolved names no service to stop.
#[test]
fn an_unresolvable_git_directory_stops_nothing() {
    let root: PathBuf = fixture("stop-unresolvable");
    // `join` spells a `.git` directory that is not there, which is the state a link to an unmounted drive leaves.
    let git_dir: PathBuf = root.join("absent/.git");
    let action: Action = stop_the_worktrees_service(Vec::new().as_slice(), git_dir.as_path());
    assert!(
        stderr_of(&action).contains("cannot be resolved"),
        "{}",
        stderr_of(&action)
    );
    assert!(
        stderr_of(&action).contains("nothing was stopped"),
        "{}",
        stderr_of(&action)
    );
    assert_eq!(code_of(&action), 1);
    remove(root.as_path());
}

/// What:
///  An account with neither a runtime directory nor a home is told so,
///  and nothing is stopped.
/// Why:
///  A socket lives in one of those two places;
///  with neither there is nothing this command could have stopped.
///  A build made for tests answers this session's runtime directory only from what a control handed in (issue 6586),
///  so this control hands none,
///  and its environment names no home,
///  which is the state of an account with no session and no home at all.
#[test]
fn an_account_with_nowhere_to_listen_stops_nothing() {
    let root: PathBuf = fixture("stop-no-home");
    // `join` spells the Git directory of a repository this control makes, so the instance resolves.
    let git_dir: PathBuf = root.join("repo/.git");
    std::fs::create_dir_all(git_dir.as_path()).expect("git directory");
    // What: `Vec::new().as_slice()` is an empty environment, which names no home.
    // Why:  A build made for tests answers the runtime directory from its own switch alone, which this control leaves
    //      unset, so the home is the only place left and the empty environment names none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stopTheWorktreesService([], gitDir);
    // ```
    let action: Action = stop_the_worktrees_service(Vec::new().as_slice(), git_dir.as_path());
    assert!(
        stderr_of(&action).contains("no runtime directory and no home"),
        "{}",
        stderr_of(&action)
    );
    assert_eq!(code_of(&action), 1);
    remove(root.as_path());
}

/// What:
///  An invocation whose worktree cannot be named stops nothing and says that it is not known.
/// Why:
///  A `-C` directory the in-process reader cannot place is put to the real Git,
///  and with no real Git to ask there is no answer at all:
///  guessing would stop another worktree's service.
#[test]
fn an_invocation_whose_worktree_is_not_known_stops_nothing() {
    // What: `OsString::from` makes the two words of a `-C` that names a directory no reader can place.
    // Why:  The selection is read from the words a person types, so the control types them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = [OsString(' -C'), OsString('/nonexistent-worktree')];
    // ```
    let words: Vec<OsString> = vec![
        OsString::from("-C"),
        OsString::from("/nonexistent-worktree-for-a-service-stop-control"),
    ];
    let action: Action = plan_service_stop(words.as_slice(), Vec::new().as_slice(), None);
    assert!(
        stderr_of(&action).contains("it is not known which worktree this invocation selects"),
        "{}",
        stderr_of(&action)
    );
    assert!(
        stderr_of(&action).contains("nothing was stopped"),
        "{}",
        stderr_of(&action)
    );
    assert_eq!(code_of(&action), 1);
}

/// What:
///  A service that is there and does not answer is ended by the note that names it,
///  and the command says so.
/// Why:
///  This command is the remedy every failure text names for that state;
///  before the round it answered "there was nothing to stop" and exited 0 while the process kept the address.
#[test]
fn a_service_that_is_there_and_does_not_answer_is_ended_by_the_note_that_names_it() {
    let socket: PathBuf = address("silent");
    // `parent` is the folder the note and the address sit in, which is the runtime directory's own subfolder.
    let directory: PathBuf = socket.parent().expect("the socket's folder").to_path_buf();
    // What: the child holds the listening socket and greets nothing, so the state is one service that is there and
    //      silent, and ending the child frees the address.
    // Why:  The success sentence claims the address is free, and only a listener in the note's own process makes that
    //      claim true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = aSilentServiceInAChild(socket);
    // ```
    let process: Child = a_silent_service_in_a_child(socket.as_path());
    // What: `id()` is the number the note names, and `try_from` keeps it in the width a process number is written in.
    // Why:  The note holds exactly that number, so the door and this control mean one process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = process.id;
    // ```
    let pid: i32 = i32::try_from(process.id()).expect("a process number");
    let note: PathBuf = note_for(directory.as_path(), "3f9a", pid);
    let stopped: Action =
        stop_at_the_address(&Bind::Path(socket.clone()), directory.as_path(), "3f9a");
    // What: `wait_within` collects the child's end inside a bound the control states.
    // Why:  The door signalled this process, so it ends at once, and a wait with no bound would hang on a defect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = await waitWithin(process, A_CHILD_ENDS_WITHIN);
    // ```
    // What: `wait_within` collects the child's end inside the ceiling the control states.
    // Why:  The door signalled this process, so it ends at once, and a wait with no ceiling would hang on a defect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = waitWithin(process, A_CHILD_ENDS_WITHIN);
    // ```
    let ended: std::io::Result<std::process::ExitStatus> =
        wait_within(process, A_CHILD_ENDS_WITHIN);
    assert!(
        ended.is_ok(),
        "the process the note named is gone: stdout [{}] stderr [{}]",
        stdout_of(&stopped),
        stderr_of(&stopped)
    );
    assert_eq!(
        stdout_of(&stopped),
        format!(
            "The commit service of this worktree (instance 3f9a) was there and answered nothing, so it was ended (pid {pid}) through the note that names it, and its address is free.\n"
        ),
        "the command says what it did"
    );
    assert_eq!(stderr_of(&stopped), "");
    assert_eq!(code_of(&stopped), 0);
    // `remove` takes the note and the socket file this control made, so nothing of it outlives the test.
    let _removed: std::io::Result<()> = std::fs::remove_file(note.as_path());
    let _gone: std::io::Result<()> = std::fs::remove_file(socket.as_path());
}

/// What:
///  A service that greets,
///  is asked to leave,
///  and does not leave is ended by the process its own note proves.
/// Why:
///  `service stop` is the command every failure names for a service that does not answer,
///  and a service held inside a landing that never ends answers "it finishes the batch it holds first;
///  run this command again" for ever.
#[test]
fn a_service_that_greets_and_does_not_leave_is_ended_by_the_note_that_names_it() {
    let socket: PathBuf = address("stuck");
    // `parent` is the folder the note and the address sit in.
    let directory: PathBuf = socket.parent().expect("the socket's folder").to_path_buf();
    // What: `UnixListener::bind` makes the address the stand-in service holds, and `a_greeter_that_holds` serves it.
    // Why:  The command asks a service that greets, and this stand-in greets every connection and never leaves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listener = bind(socket); aGreeterThatHolds(listener);
    // ```
    let listener: UnixListener = UnixListener::bind(socket.as_path()).expect("the service listens");
    a_greeter_that_holds(listener);
    // `a_process_to_end` is the process the note names, which the stand-in service is not.
    let process: Child = a_process_to_end();
    // `id()` is that process's number, and `try_from` keeps it in a note's width.
    let pid: i32 = i32::try_from(process.id()).expect("a process number");
    let note: PathBuf = note_for(directory.as_path(), "3f9a", pid);
    let stopped: Action =
        stop_at_the_address(&Bind::Path(socket.clone()), directory.as_path(), "3f9a");
    // What: `wait_within` collects the child's end inside the ceiling the control states.
    // Why:  The door signalled this process, so it ends at once, and a wait with no ceiling would hang on a defect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = waitWithin(process, A_CHILD_ENDS_WITHIN);
    // ```
    let ended: std::io::Result<std::process::ExitStatus> =
        wait_within(process, A_CHILD_ENDS_WITHIN);
    // What: the sentence this state ends with, built of the command's own words.
    // Why:  The listener of this control is not the process the note names, so the address stays taken and the command
    //      names that: the ask, the wait and the ending are what the control reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = `${stdoutOf(stopped)}${stderrOf(stopped)}`;
    // ```
    let said: String = format!("{}{}", stdout_of(&stopped), stderr_of(&stopped));
    assert!(
        ended.is_ok(),
        "the process the note named is ended when the service does not leave: stdout [{}] stderr [{}]",
        stdout_of(&stopped),
        stderr_of(&stopped)
    );
    assert!(
        said.contains("was asked to leave and did not within")
            && said.contains("it was ended")
            && said.contains("still takes connections"),
        "the command says what it did: {said}"
    );
    // `remove` takes the note and the socket file this control made.
    let _removed: std::io::Result<()> = std::fs::remove_file(note.as_path());
    let _gone: std::io::Result<()> = std::fs::remove_file(socket.as_path());
}

/// What:
///  A note that names no process,
///  or a number no process has,
///  ends nothing and reaches no signal.
/// Why:
///  A killed service leaves its note,
///  and a note can hold a number no process has,
///  a number that is no process at all (zero and the negatives),
///  or text that is no number.
///  None of them may reach a signal,
///  and the bystander below is a live process whose number two of these notes hold,
///  so a signal by number is the strongest form of the claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const text of [`${live} ${identityOfBirth('linux:000000')}\n`, `0 ${identityOfBirth('linux:000001')}\n`, `-1 ${identityOfBirth('linux:000001')}\n`, 'no-number linux:000001\n']) {
///   writeFileSync(note, text);
///   expect(['gone', 'unproven']).toContain(endTheService(root, '3f9a', undefined));
///   expect(stillRunningAfter(bystander, WINDOW)).toBe(true);
/// }
/// ```
#[test]
fn a_note_that_names_no_process_reaches_no_signal() {
    let root: PathBuf = fixture("stop-a-note-of-no-process");
    let note: PathBuf = pid_note(root.as_path(), "3f9a");
    // `a_process_to_end` is a live process this control keeps, so a signal sent to a number a made-up note holds
    // would be proven by that process ending.
    let mut bystander: Child = a_process_to_end();
    // What: the number the bystander holds, written into notes that name no living process in one way or another.
    // Why:  A signal by number is exactly what this control asks about, so a note that holds a live number is the
    //      strongest form of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const live = bystander.pid;
    // ```
    let live: i32 = i32::try_from(bystander.id()).expect("a process number");
    // What: four spellings of a note that names no process, the first holding the bystander's own live number.
    // Why:  `linux:000000` is a birth no living process has (the kernel's start ticks count from boot, and zero is no
    //      tick), which is the state a killed service leaves behind, and the other three name no process at all.
    //      `identity_of_birth` writes this boot, the PID namespace and the machine after each birth, so the boot is
    //      proved and the birth is the fact that refuses each note.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notes = [`${live} ${identityOfBirth('linux:000000')}\n`, `0 ${identityOfBirth('linux:000001')}\n`, `-1 ${identityOfBirth('linux:000001')}\n`, 'no-number linux:000001\n'];
    // ```
    let notes: [String; 4] = [
        format!(
            "{live} {}\n",
            crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::identity_of_birth("linux:000000")
        ),
        format!(
            "0 {}\n",
            crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::identity_of_birth("linux:000001")
        ),
        format!(
            "-1 {}\n",
            crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::identity_of_birth("linux:000001")
        ),
        String::from("no-number linux:000001\n"),
    ];
    for text in notes {
        // `write` puts each note where the door reads it, and `expect` ends the control when the file cannot be made.
        std::fs::write(note.as_path(), text.as_str()).expect("the note this control writes");
        // What: `end_the_service` is round A3's door, which proves the note's process through the kernel before any
        //      signal travels.
        // Why:  The claim is that no signal reaches a process for one of these notes, and only the door can make it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ended = endTheService(root, '3f9a', undefined);
        // ```
        let ended: Ended = end_the_service(root.as_path(), "3f9a", None);
        assert!(
            matches!(ended, Ended::Gone | Ended::Unproven { .. }),
            "a note that names no living process answers gone or unproven, not {ended:?}"
        );
        assert!(
            still_running_after(&mut bystander, A_LOOK * 20),
            "the process that holds that number is not signalled for the note {text:?}"
        );
    }
    // What: `kill` asks the kernel to end the bystander, which this control started.
    // Why:  The child must not outlive the control, and the owner would end it later with no report here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bystander.kill();
    // ```
    let _killed = bystander.kill();
    let _ended: std::io::Result<std::process::ExitStatus> =
        wait_within(bystander, A_CHILD_ENDS_WITHIN);
    let _removed: std::io::Result<()> = std::fs::remove_file(note.as_path());
    remove(root.as_path());
}

/// What:
///  A boot identifier this machine is not in:
///  thirty-two lowercase hexadecimal digits,
///  which is the spelling a boot ID is written in,
///  and a value no boot of any host has chosen here.
/// Why:
///  A note outlives a reboot where the runtime directory is the account's home fallback,
///  and the process number and start tick of the boot that has ended can be a live process of this boot's,
///  so the boot part is the one fact that tells the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANOTHER_BOOT = '00000000000000000000000000000001';
/// ```
const ANOTHER_BOOT: &str = "00000000000000000000000000000001";

/// What:
///  The birth identity the kernel reports for `pid` now.
/// Why:
///  A note's text begins with the birth identity of the process it names,
///  and a control that writes one takes that fact from the kernel rather than from a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const birthOf = (pid) => processBirthIdentity(pid); // 'linux:8423337'
/// ```
fn birth_of(pid: i32) -> String {
    // `expect` twice: the record of the control's own child is readable, and the child is there.
    return monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(i64::from(pid))
        .expect("a readable process record")
        .expect("the process this control started is alive");
}

/// What:
///  The text of a note that names `pid` in the boot `boot`,
///  with no PID namespace and no machine part after it,
///  which is what a writer that cannot read those two leaves.
/// Why:
///  The boot part is what this control varies,
///  and a note of another boot must end the same nothing an unproven note does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noteTextInTheBoot = (pid, boot) => `${pid} ${birthOf(pid)}#${boot}\n`;
/// ```
fn note_text_in_the_boot(
    pid: i32,
    boot: &str,
) -> String {
    // `format!` builds the note's two parts: the process number, then its identity and the boot's.
    return format!("{pid} {}#{boot}\n", birth_of(pid));
}

/// What:
///  The text of a note written before this release:
///  the process number and the birth identity alone,
///  with no boot part at all.
/// Why:
///  A note of that shape outlives an upgrade,
///  and this release must read it as a note it cannot prove rather than as this boot's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noteTextWithNoBoot = (pid) => `${pid} ${birthOf(pid)}\n`;
/// ```
fn note_text_with_no_boot(pid: i32) -> String {
    // `format!` builds the two parts an earlier release wrote.
    return format!("{pid} {}\n", birth_of(pid));
}

/// What:
///  A service that holds the instance's address and greets nothing,
///  whose note names its own live process in a boot this machine is not in,
///  is ended by nothing and the command says which boot the note names.
/// Why:
///  This is the defect the boot part closes:
///  the note's process number and start tick name a live process of this boot,
///  so a reading that compares the birth alone would send `SIGKILL` to it,
///  and the only fact that refuses that is the boot the note names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = aSilentServiceInAChild(socket); writeFileSync(note, noteTextInTheBoot(service.pid, ANOTHER_BOOT)); const stopped = stopAtTheAddress(address, folder, '3f9a'); expect(codeOf(stopped)).toBe(1); expect(stderrOf(stopped)).toContain('another boot'); expect(stillRunningAfter(service, WINDOW)).toBe(true);
/// ```
#[test]
fn a_note_of_another_boot_ends_nothing_and_says_so() {
    let socket: PathBuf = address("another-boot");
    // `parent` is the folder the note and the address sit in.
    let directory: PathBuf = socket.parent().expect("the socket's folder").to_path_buf();
    // What: the child holds the listening socket and greets nothing, so the command reaches the ending.
    // Why:  a command that found nothing accepting at the address would stop before it read any note.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = aSilentServiceInAChild(socket);
    // ```
    let mut service: Child = a_silent_service_in_a_child(socket.as_path());
    // `id()` is the number the note names, and `try_from` keeps it in the width a note is written in.
    let pid: i32 = i32::try_from(service.id()).expect("a process number");
    // What: the note that names that live process in the boot `ANOTHER_BOOT`.
    // Why:  the birth identity is the process's own, so only the boot part says the note is not this boot's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const note = pidNote(directory, '3f9a'); writeFileSync(note, noteTextInTheBoot(pid, ANOTHER_BOOT));
    // ```
    let note: PathBuf = pid_note(directory.as_path(), "3f9a");
    std::fs::write(note.as_path(), note_text_in_the_boot(pid, ANOTHER_BOOT))
        .expect("the note of another boot");
    let stopped: Action =
        stop_at_the_address(&Bind::Path(socket.clone()), directory.as_path(), "3f9a");
    assert_eq!(
        code_of(&stopped),
        1,
        "a note of another boot is no service this command may end: stdout [{}] stderr [{}]",
        stdout_of(&stopped),
        stderr_of(&stopped)
    );
    assert!(
        stderr_of(&stopped).contains("another boot"),
        "the command says which boot the note names: {}",
        stderr_of(&stopped)
    );
    assert!(
        still_running_after(&mut service, A_LOOK * 20),
        "the process the note names is of this boot, and no signal reaches it for a note of another"
    );
    // `kill` and `wait_within` end the child this control started, and the two removals take its files.
    let _killed = service.kill();
    let _ended: std::io::Result<std::process::ExitStatus> =
        wait_within(service, A_CHILD_ENDS_WITHIN);
    let _removed: std::io::Result<()> = std::fs::remove_file(note.as_path());
    let _gone: std::io::Result<()> = std::fs::remove_file(socket.as_path());
}

/// What:
///  A note whose identity is the birth alone,
///  as every release before this one wrote it,
///  is not taken for this boot's:
///  no process is ended,
///  and the command says the note carries no boot identity this host can match.
/// Why:
///  The note carries no boot,
///  so the birth identity it holds is the same one a process of this boot has,
///  and a reading that trusted it would end a process the note never named.
///  The clause used to say only that the note was one "this command could not prove",
///  which leaves a person guessing whether the file is corrupt or simply older than this release
///  (the second-pass read of `0.6.1-alpha.63`'s finding L8).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = aSilentServiceInAChild(socket); writeFileSync(note, noteTextWithNoBoot(service.pid)); const stopped = stopAtTheAddress(address, folder, '3f9a'); expect(codeOf(stopped)).toBe(1); expect(stderrOf(stopped)).toContain('what a note an earlier release wrote'); expect(stillRunningAfter(service, WINDOW)).toBe(true);
/// ```
#[test]
fn a_note_with_no_boot_part_ends_nothing_and_names_the_boot_identity_it_lacks() {
    let socket: PathBuf = address("no-boot-part");
    // `parent` is the folder the note and the address sit in.
    let directory: PathBuf = socket.parent().expect("the socket's folder").to_path_buf();
    // `a_silent_service_in_a_child` holds the address, greets nothing, and is the process the note names.
    let mut service: Child = a_silent_service_in_a_child(socket.as_path());
    // `id()` is the number the note names.
    let pid: i32 = i32::try_from(service.id()).expect("a process number");
    // What: the note an earlier release wrote about that same live process.
    // Why:  its identity is the process's own birth and no boot,
    //       which is exactly what a reader cannot tell from a note of a boot that has ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const note = pidNote(directory, '3f9a'); writeFileSync(note, noteTextWithNoBoot(pid));
    // ```
    let note: PathBuf = pid_note(directory.as_path(), "3f9a");
    std::fs::write(note.as_path(), note_text_with_no_boot(pid))
        .expect("the note an earlier release wrote");
    let stopped: Action =
        stop_at_the_address(&Bind::Path(socket.clone()), directory.as_path(), "3f9a");
    assert_eq!(
        code_of(&stopped),
        1,
        "a note with no boot part is no service this command may end: stdout [{}] stderr [{}]",
        stdout_of(&stopped),
        stderr_of(&stopped)
    );
    assert!(
        stderr_of(&stopped).contains("could not prove"),
        "the command says the note could not be proven: {}",
        stderr_of(&stopped)
    );
    assert!(
        stderr_of(&stopped).contains("carries no boot identity this host can match"),
        "the command names the fact the note lacks: {}",
        stderr_of(&stopped)
    );
    assert!(
        stderr_of(&stopped).contains("what a note an earlier release wrote"),
        "the command names the state that writes such a note: {}",
        stderr_of(&stopped)
    );
    assert!(
        still_running_after(&mut service, A_LOOK * 20),
        "the process the note names is of this boot, and no signal reaches it for a note with no boot part"
    );
    // `kill` and `wait_within` end the child this control started, and the two removals take its files.
    let _killed = service.kill();
    let _ended: std::io::Result<std::process::ExitStatus> =
        wait_within(service, A_CHILD_ENDS_WITHIN);
    let _removed: std::io::Result<()> = std::fs::remove_file(note.as_path());
    let _gone: std::io::Result<()> = std::fs::remove_file(socket.as_path());
}

/// What:
///  A listener bound at `address` whose descriptor only a child process holds,
///  for an address with a path and for an address at an abstract name.
/// Why:
///  A service at an abstract name is the state this control is about,
///  and `a_silent_service_in_a_child` binds a path alone.
///  The child holds the socket so that ending it frees the address,
///  and the control that started it ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aSilentServiceAt = (address) => { const listener = bind(address); const copy = dup(listener.fd); return spawnOwnedQuiet(new Command('/bin/sleep').arg('120').stdin(copy)); };
/// ```
fn a_silent_service_at(address: &Bind) -> Child {
    // What: the listening socket at the address, which is a path or a name of this control's own.
    // Why:  a bound socket is the only thing that answers a connection, and the stop's first question is whether one does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listener = bind(address);
    // ```
    let listener: UnixListener = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::bind(address)
        .expect("the service's address");
    // What: a copy of the listening descriptor, so the child owns one and this control closes its own.
    // Why:  `Stdio::from_raw_fd` takes ownership of the number it is given, so the child must be handed a copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copy = duplicateDescriptor(listener.fd);
    // ```
    // SAFETY: `dup` reads one live descriptor of this process and returns a new number, or -1; it touches no memory.
    let copy: std::os::fd::RawFd = unsafe { libc::dup(listener.as_raw_fd()) };
    assert!(copy >= 0, "a copy of the listening descriptor");
    // What: the descriptor as the child's standard input.
    // Why:  `/bin/sleep` reads no input and holds the descriptor until it ends, so the address stays taken.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handed = stdioFromDescriptor(copy);
    // ```
    // SAFETY: `copy` is the descriptor `dup` just made for this child and no other owner holds it.
    let handed: std::process::Stdio = unsafe { std::process::Stdio::from_raw_fd(copy) };
    let mut command: std::process::Command = std::process::Command::new("/bin/sleep");
    command
        .arg("120")
        .stdin(handed)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    // `spawn_owned` starts the child as a process of its own, in a group and with the parent-death signal.
    let process: Child = spawn_owned(&mut command).expect("the process that holds the address");
    // `drop(listener)` closes this control's own copy, so the child is the only holder.
    drop(listener);
    return process;
}

/// What:
///  A service at an abstract name is a state this command cannot end,
///  and the sentence says why:
///  no note stands beside an abstract name,
///  rather than that a note names no process.
/// Why:
///  An abstract name has no folder a note can sit in,
///  so the service writes none (`service_server_pid_note_of_an_instance.rs`),
///  and the command's cause clause said the note "names no process that is still running",
///  which is a sentence about a note the person cannot find
///  (the second-pass read of `0.6.1-alpha.63`'s finding L8).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = stopAtTheAddress({ abstract: name }, directory, '3f9a'); expect(stderrOf(stopped)).toContain('a service at an abstract name writes no note at all');
/// ```
#[test]
#[cfg(target_os = "linux")]
fn a_service_at_an_abstract_name_is_told_that_no_note_names_it() {
    let directory: PathBuf = folder("stop-abstract-no-note");
    // What: a name of this control's own, so two controls of one test process never share an address.
    // Why:  an abstract name is process-global, and the state needs one nothing else holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = `cli-git-test-stop-abstract-${process.pid}`;
    // ```
    let name: String = format!("cli-git-test-stop-abstract-{}", std::process::id());
    let mut service: Child = a_silent_service_at(&Bind::Abstract(name.clone()));
    let stopped: Action =
        stop_at_the_address(&Bind::Abstract(name.clone()), directory.as_path(), "3f9a");
    let said: &str = stderr_of(&stopped);
    assert_eq!(
        code_of(&stopped),
        1,
        "a service at an abstract name is one this command cannot end: stdout [{}] stderr [{said}]",
        stdout_of(&stopped)
    );
    assert!(
        said.contains("a service at an abstract name writes no note at all"),
        "the command names the state that left no note: {said}"
    );
    assert!(
        !said.contains("names no process that is still running"),
        "the command does not claim a note names no process on an address that holds no note: {said}"
    );
    assert!(
        said.contains("end that process yourself"),
        "the command names the way on: {said}"
    );
    assert!(
        still_running_after(&mut service, A_LOOK * 20),
        "nothing was sent to the process that holds the address"
    );
    // `kill` and `wait_within` end the child this control started.
    let _killed = service.kill();
    let _ended: std::io::Result<std::process::ExitStatus> =
        wait_within(service, A_CHILD_ENDS_WITHIN);
}

/// What:
///  A note of this host's own boot,
///  whose process the kernel refuses a descriptor for,
///  is told the cause it met:
///  the handle,
///  and never the boot the note does carry.
/// Why:
///  Every note the ending could not prove used to print one clause:
///  "because it carries no boot identity this host can match",
///  and that is false for a note whose boot part is this host's and whose descriptor the kernel refused
///  (`service_ended_through_a_pinned_handle.rs`,
///  `process_could_not_be_held`).
///  The kernel's refusal is injected,
///  as the door's own control does:
///  a sandbox that denies `pidfd_open` and permits the `/proc` reads cannot be built on demand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const service = aSilentServiceInAChild(socket);
/// writeFileSync(note, noteTextOfThisBoot(service.pid));
/// refuseTheNextDescriptors(1);
/// const stopped = stopAtTheAddress(address, folder, '3f9a');
/// expect(stderrOf(stopped)).toContain('the kernel refused a handle for it');
/// expect(stderrOf(stopped)).not.toContain('carries no boot identity');
/// ```
#[test]
#[cfg(target_os = "linux")]
fn a_note_of_this_boot_whose_handle_the_kernel_refused_names_the_handle() {
    let socket: PathBuf = address("unproven-handle");
    // `parent` is the folder the note and the address sit in.
    let directory: PathBuf = socket.parent().expect("the socket's folder").to_path_buf();
    // What: the child holds the listening socket and greets nothing, so the command reaches the ending.
    // Why:  a command that found nothing accepting at the address would stop before it read any note.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const service = aSilentServiceInAChild(socket);
    // ```
    let mut service: Child = a_silent_service_in_a_child(socket.as_path());
    // `id()` is the number the note names.
    let pid: i32 = i32::try_from(service.id()).expect("a process number");
    // What: the note this release writes for that process, with the boot part this host's.
    // Why:  the cause this control is about is the one after the boot was proved here, so the note must carry it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const note = pidNote(directory, '3f9a'); writeFileSync(note, textOf(pid).value);
    // ```
    let note: PathBuf = pid_note(directory.as_path(), "3f9a");
    let written: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::text(pid)
        .expect("this host reads the process's own identity");
    std::fs::write(note.as_path(), written).expect("the note of this host's boot");
    // What: the next descriptor the kernel would make is refused instead, which is the state a descriptor limit leaves.
    // Why:  the ending makes a handle for the note's process first, so this is the refusal it meets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // refuseTheNextDescriptors(1);
    // ```
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::refuse_the_next_descriptors(1);
    let stopped: Action =
        stop_at_the_address(&Bind::Path(socket.clone()), directory.as_path(), "3f9a");
    let said: &str = stderr_of(&stopped);
    assert_eq!(
        code_of(&stopped),
        1,
        "a service whose handle the kernel refused is one this command cannot end: stdout [{}] stderr [{said}]",
        stdout_of(&stopped)
    );
    assert!(
        said.contains("could not prove"),
        "the command keeps the general claim first: {said}"
    );
    assert!(
        said.contains("the kernel refused a handle for it"),
        "the command names the cause this ending met: {said}"
    );
    assert!(
        !said.contains("carries no boot identity"),
        "the command does not name a boot cause for a note of this boot: {said}"
    );
    assert!(
        still_running_after(&mut service, A_LOOK * 20),
        "nothing was sent to the process the note names"
    );
    // `kill` and `wait_within` end the child this control started, and the two removals take its files.
    let _killed = service.kill();
    let _ended: std::io::Result<std::process::ExitStatus> =
        wait_within(service, A_CHILD_ENDS_WITHIN);
    let _removed: std::io::Result<()> = std::fs::remove_file(note.as_path());
    let _gone: std::io::Result<()> = std::fs::remove_file(socket.as_path());
}
