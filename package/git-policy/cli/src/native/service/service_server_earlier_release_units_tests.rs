//! Controls of the earlier release's files and socket units:
//! which of them a command removes,
//! which of them it leaves,
//! what it asks the manager,
//! and when it asks nothing at all.

use super::*;
use crate::service_client_listen_and_ask_to_retire::START_WAIT;
use crate::service_files_of_a_stopped_instance_note_beside_socket::{
    NOTE_ENDING,
    NOTES_FOLDER,
};
use crate::service_server_start_what_a_start_needs::StartAttempt;
use std::io::Write;
use std::os::unix::net::UnixListener;
use std::time::{
    Duration,
    Instant,
};

/// What:
///  A folder of this control's own,
///  short enough for a socket path,
///  removed however the control ends.
/// Why:
///  A socket path holds about a hundred bytes,
///  which a fixture root the person points the tests at would not leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = join(home, 'temp/agent', `er-${process.pid}-${name}`);
/// ```
fn folder(name: &str) -> PathBuf {
    let home: PathBuf =
        PathBuf::from(std::env::var_os("HOME").expect("a home directory for the short folder"));
    let directory: PathBuf = home
        .join("temp/agent")
        .join(format!("er-{}-{name}", std::process::id()));
    let _stale: std::io::Result<()> = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("a folder short enough for a socket path");
    crate::test_support::track_for_this_thread(directory.as_path());
    return directory;
}

/// What:
///  An instance name of a worktree these controls know nothing about,
///  written as the 32 hexadecimal digits this program uses.
/// Why:
///  A control that removes another worktree's files by accident is a control that must fail,
///  so the neighbour instance is a name no file of the control is keyed by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_NEIGHBOURS_INSTANCE = 'a1b2c3d4e5f60718293a4b5c6d7e8f90';
/// ```
const A_NEIGHBOURS_INSTANCE: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f90";

/// What:
///  The text an earlier release wrote on the first line of every unit file it wrote,
///  which is how this program knows a file of its own names is its own to remove.
/// Why:
///  It is the marker the existing controls of provisioning use,
/// copied from that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MARKED = '# Written by the git wrapper for its commit service (cli-git-unit)\n[Unit]\n';
/// ```
const MARKED: &str = "# Written by the git wrapper for its commit service (cli-git-unit)\n[Unit]\n";

/// What:
///  The unit folder an earlier release wrote into,
///  made when it is not there.
/// Why:
///  Every control here writes the files an earlier release left under the runtime directory's own unit folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(root, 'systemd/user'), { recursive: true });
/// ```
fn unit_directory(root: &Path) -> PathBuf {
    let directory: PathBuf = runtime_unit_dir(root);
    std::fs::create_dir_all(&directory).expect("the unit folder");
    return directory;
}

/// What:
///  One file an earlier release wrote,
///  with the marker its units carried.
/// Why:
///  A control needs the earlier release's file to be one this program wrote,
/// and a file without a marker is the arm that
///  proves nothing else is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, MARKED);
/// ```
fn a_unit_file_of_the_earlier_release(path: &Path) {
    std::fs::write(path, MARKED).expect("an earlier release's unit file");
}

/// What:
///  One file of an earlier unit's name that this program did not write.
/// Why:
///  It is the control's proof that a name alone removes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, 'a person keeps this here\n');
/// ```
fn somebody_elses_file(path: &Path) {
    std::fs::write(path, "a person keeps this here\n").expect("a file of somebody else's");
}

/// What:
///  A stale socket file,
///  as a unit that stopped leaves behind.
/// Why:
///  The file is what the retirement removes beside the unit files,
///  and a file that is a plain file says the same thing to this code as a socket does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, '');
/// ```
fn a_socket_file_left_behind(path: &Path) {
    std::fs::create_dir_all(path.parent().expect("a socket file's folder")).expect("socket folder");
    std::fs::write(path, "").expect("a stale socket file");
}

/// What:
///  A note whose text names a worktree,
///  written as this program writes it.
/// Why:
///  The note's text is the second half of its proof,
/// so a control needs one that passes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(notePath(root, instance), `gitdirHex=${hex}\n`);
/// ```
fn a_note_of_this_program(path: &Path) {
    std::fs::create_dir_all(path.parent().expect("the notes folder")).expect("notes folder");
    std::fs::write(path, "gitdirHex=2f7265706f2f2e676974\n").expect("a note of this program");
}

/// What:
///  A stand-in for the manager's own client,
///  which records the words it was given in `record` and then runs `body`.
/// Why:
///   The words are what the control reads,
///  and the body is how a control plays what the manager would do about them.
///  It sits in the runtime folder of the control and is started as the program the release code found there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// executable(join(root, 'systemctl'), `#!/bin/sh\nprintf '%s\\n' "$*" > '${record}'\n${body}`);
/// ```
fn a_stand_in_client(
    root: &Path,
    record: &Path,
    body: &str,
) -> PathBuf {
    let program: PathBuf = root.join("systemctl");
    let text: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" > '{}'\n{body}",
        record.display()
    );
    crate::test_support::executable(program.as_path(), text.as_bytes());
    return program;
}

/// What:
///  The earlier release's pair of files,
/// its links,
/// its socket files and its note,
///  all written for one instance,
///  so a control reads what goes and what stays in one place.
/// Why:
///   The retirement removes what this program wrote of the earlier release and nothing else,
///  and every kind of file it may remove has to be in one control's state for the assertion to mean that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const units = unitDirectory(root);
/// aUnitFile(units/'cli-git@' + instance + '.socket'); ...anEarlierReleaseLeft(root, instance)
/// ```
fn an_earlier_release_left(
    root: &Path,
    instance: &str,
) {
    let units: PathBuf = unit_directory(root);
    a_unit_file_of_the_earlier_release(
        units.join(earlier_socket_unit_instance(instance)).as_path(),
    );
    a_unit_file_of_the_earlier_release(
        units
            .join(earlier_service_unit_instance(instance))
            .as_path(),
    );
    a_unit_file_of_the_earlier_release(units.join("cli-git.socket").as_path());
    a_unit_file_of_the_earlier_release(units.join("cli-git.service").as_path());
    let wants: PathBuf = units.join("sockets.target.wants");
    std::fs::create_dir_all(wants.as_path()).expect("the links' folder");
    std::os::unix::fs::symlink("../cli-git.socket", wants.join("cli-git.socket"))
        .expect("the enabling link");
    a_socket_file_left_behind(earlier_socket_path(root, instance).as_path());
    a_socket_file_left_behind(root.join(LEGACY_SOCKET_RELATIVE).as_path());
    a_note_of_this_program(note_path(root, instance).as_path());
}

/// The earlier release's files go,
/// and every file this program did not write stays.
#[test]
fn the_earlier_releases_files_go_and_nothing_else_does() {
    let root: PathBuf = folder("files-go");
    let instance: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f0";
    an_earlier_release_left(root.as_path(), instance);
    let units: PathBuf = runtime_unit_dir(root.as_path());
    // A neighbour worktree's earlier units and one file of a name this program uses that a person wrote.
    a_unit_file_of_the_earlier_release(
        units
            .join(earlier_socket_unit_instance(A_NEIGHBOURS_INSTANCE))
            .as_path(),
    );
    somebody_elses_file(units.join("cli-git@.service").as_path());
    let removed: Vec<PathBuf> = retire_earlier_units(root.as_path(), instance, None);
    for gone in [
        units.join(earlier_socket_unit_instance(instance)),
        units.join(earlier_service_unit_instance(instance)),
        units.join("cli-git.socket"),
        units.join("cli-git.service"),
        units.join("sockets.target.wants").join("cli-git.socket"),
        earlier_socket_path(root.as_path(), instance),
        root.join(LEGACY_SOCKET_RELATIVE),
        note_path(root.as_path(), instance),
    ] {
        assert!(!gone.exists(), "{} is gone", gone.display());
        assert!(
            removed.contains(&gone),
            "{} is named as removed",
            gone.display()
        );
    }
    for kept in [
        units.join(earlier_socket_unit_instance(A_NEIGHBOURS_INSTANCE)),
        units.join("cli-git@.service"),
    ] {
        assert!(kept.exists(), "{} is left where it is", kept.display());
        assert!(
            !removed.contains(&kept),
            "{} is not named as removed",
            kept.display()
        );
    }
}

/// The notes folder of the earlier release keeps every entry this program did not write.
#[test]
fn the_notes_folder_keeps_what_this_program_did_not_write() {
    let root: PathBuf = folder("notes-kept");
    let instance: &str = "0f1e2d3c4b5a69788796a4b3c2d1e0f9";
    an_earlier_release_left(root.as_path(), instance);
    let notes: PathBuf = runtime_unit_dir(root.as_path()).join(NOTES_FOLDER);
    // A neighbour worktree's note, a person's file of a note's name and their own text, and a file of their own name.
    a_note_of_this_program(
        notes
            .join(format!("{A_NEIGHBOURS_INSTANCE}{NOTE_ENDING}"))
            .as_path(),
    );
    somebody_elses_file(
        notes
            .join(format!("00ff00ff00ff00ff00ff00ff00ff00ff{NOTE_ENDING}"))
            .as_path(),
    );
    std::fs::write(notes.join("read-me"), "kept\n").expect("a person's file");
    let removed: Vec<PathBuf> = retire_earlier_units(root.as_path(), instance, None);
    assert!(
        !note_path(root.as_path(), instance).exists(),
        "this instance's note is the earlier release's and goes"
    );
    for kept in [
        notes.join(format!("{A_NEIGHBOURS_INSTANCE}{NOTE_ENDING}")),
        notes.join(format!("00ff00ff00ff00ff00ff00ff00ff00ff{NOTE_ENDING}")),
        notes.join("read-me"),
    ] {
        assert!(kept.exists(), "{} is left where it is", kept.display());
        assert!(
            !removed.contains(&kept),
            "{} is not named as removed",
            kept.display()
        );
    }
    assert!(notes.is_dir(), "the folder itself stays");
}

/// The socket units are stopped in the manager's own words,
/// through the manager's own client.
#[test]
fn the_socket_units_are_stopped_in_the_managers_own_words() {
    let root: PathBuf = folder("stop-words");
    let instance: &str = "0f1e2d3c4b5a69788796a4b3c2d1e0f9";
    an_earlier_release_left(root.as_path(), instance);
    let record: PathBuf = root.join("words.txt");
    let client: PathBuf = a_stand_in_client(root.as_path(), record.as_path(), "exit 0\n");
    let asked: bool = stop_units_with(
        client.as_path(),
        instance,
        Box::new(end_and_reap_off_the_path),
    );
    assert!(asked, "the client answered that it stopped the units");
    let said: String =
        std::fs::read_to_string(record.as_path()).expect("the words the client was given");
    assert_eq!(
        said.trim_end(),
        stop_arguments(instance).join(" "),
        "the client is given the manager's own words for this worktree's socket units"
    );
}

/// The stop is asked only when the manager the start was handed is this session's own.
#[test]
fn the_stop_is_asked_only_for_this_sessions_own_bus() {
    let root: PathBuf = folder("own-bus");
    let elsewhere: PathBuf = root.join("another-runtime");
    let our_bus: String = format!("unix:path={}", root.join("bus").display());
    let another_bus: String = format!("unix:path={}", elsewhere.join("bus").display());
    // A manager of this session: the runtime directory the environment named is the one the start uses, and the bus is in it.
    let ours: Option<PathBuf> =
        crate::service_server_start_through_the_manager::manager_of_this_session(
            Some(root.as_path()),
            root.as_path(),
            Some(our_bus.as_str()),
        );
    assert!(
        ours.is_some(),
        "a start whose runtime directory the environment named and whose bus is inside it is handed a manager"
    );
    assert!(
        stop_client_of_this_session(ours.as_deref()).is_some(),
        "that manager's own client is found, so the units are stopped"
    );
    for refused in [
        // The bus names another session's runtime directory.
        crate::service_server_start_through_the_manager::manager_of_this_session(
            Some(root.as_path()),
            root.as_path(),
            Some(another_bus.as_str()),
        ),
        // The folder is one this program fell back to, which is no session at all.
        crate::service_server_start_through_the_manager::manager_of_this_session(
            None,
            root.as_path(),
            Some(our_bus.as_str()),
        ),
        // The environment named another runtime directory than the one the start uses.
        crate::service_server_start_through_the_manager::manager_of_this_session(
            Some(elsewhere.as_path()),
            root.as_path(),
            Some(our_bus.as_str()),
        ),
    ] {
        assert!(refused.is_none(), "no manager of this session may be asked");
        assert!(
            stop_client_of_this_session(refused.as_deref()).is_none(),
            "nothing is asked of a manager that is not this session's"
        );
    }
    assert!(
        stop_client_of_this_session(None).is_none(),
        "nothing is asked when the start was handed no manager"
    );
}

/// A runtime directory without an earlier release does nothing at all.
#[test]
fn a_runtime_directory_without_an_earlier_release_does_nothing() {
    let root: PathBuf = folder("nothing-there");
    let instance: &str = "0f1e2d3c4b5a69788796a4b3c2d1e0f9";
    let record: PathBuf = root.join("words.txt");
    let client: PathBuf = a_stand_in_client(root.as_path(), record.as_path(), "exit 0\n");
    let removed: Vec<PathBuf> =
        retire_earlier_units(root.as_path(), instance, Some(client.as_path()));
    assert!(removed.is_empty(), "nothing was removed");
    assert!(
        !record.exists(),
        "the client was never started, because no earlier release is there"
    );
    let left: Vec<PathBuf> = std::fs::read_dir(root.as_path())
        .expect("the runtime folder")
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .collect();
    assert_eq!(
        left,
        vec![client],
        "the runtime folder holds what the control put there and nothing else"
    );
}

/// A stop whose client cannot be reaped answers within its bound,
/// and the child is ended and reaped off this path.
#[test]
fn a_stop_ask_whose_client_cannot_be_reaped_answers_within_its_bound() {
    let root: PathBuf = folder("endless-client");
    let instance: &str = "0f1e2d3c4b5a69788796a4b3c2d1e0f9";
    // A client that would answer in five seconds: the code's own bound is what must end the ask.
    let client: PathBuf = a_stand_in_client(
        root.as_path(),
        root.join("words.txt").as_path(),
        "exec /usr/bin/sleep 5\n",
    );
    // What: The ending and reaping the control hands in lags behind the ask, as a child inside an uninterruptible call does.
    // Why:  An ask that waited for that work would take the lag and not its bound, which is the state this control refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const A_LAG_BEHIND_THE_ASK = PROBE_WAIT + 500;
    // ```
    let a_lag_behind_the_ask: Duration = PROBE_WAIT + Duration::from_millis(500);
    let (ended, the_ending) = std::sync::mpsc::channel::<()>();
    let began: Instant = Instant::now();
    let asked: bool = stop_units_with(
        client.as_path(),
        instance,
        Box::new(move |child: Child| {
            std::thread::sleep(a_lag_behind_the_ask);
            end_and_reap_off_the_path(child);
            let _stated: Result<(), _> = ended.send(());
        }),
    );
    let took: Duration = began.elapsed();
    assert!(
        root.join("words.txt").exists(),
        "the client was started, so the ask is what the bound ended"
    );
    assert!(
        !asked,
        "a client that answered nothing is not a stop that happened"
    );
    assert!(
        took < PROBE_WAIT * 2,
        "the ask answered within its own bound and took {took:?}"
    );
    // The child the control's own hand ended is waited for, so the control ends no child it did not end.
    let _finished: Result<(), _> = the_ending.recv_timeout(START_WAIT);
}

/// A command served by its own release removes no earlier release's unit file.
#[test]
fn a_command_served_by_its_own_release_removes_no_earlier_releases_unit_file() {
    let root: PathBuf = folder("served-by-ours");
    let instance: &str = "0f1e2d3c4b5a69788796a4b3c2d1e0f9";
    an_earlier_release_left(root.as_path(), instance);
    let units: PathBuf = runtime_unit_dir(root.as_path());
    let socket: PathBuf = crate::service_instance::socket_path(root.as_path(), instance);
    std::fs::create_dir_all(socket.parent().expect("the socket's folder")).expect("socket folder");
    let listener: UnixListener = UnixListener::bind(socket.as_path()).expect("the address");
    let greeting: String = format!(
        "{}\n",
        crate::service_protocol::encode_service(&ServiceMessage::Welcome {
            version: crate::service_protocol::PROTOCOL_VERSION,
            release: Some(String::from(RELEASE)),
        })
    );
    // What: The stand-in service greets twice: once for the retirement's question about who answers, and once for the start's own look at the address.
    // Why:  The start asks the address twice, and a service that served one connection would let the second look find nothing and start a program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const serving = thread(() => { for (let i = 0; i < 2; i += 1) accept().write(greeting); });
    // ```
    let serving: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        // What: The listener is asked without waiting, so the thread ends at its own bound however many connections come.
        // Why:  A blocking accept on a connection that never comes is a control that hangs at its join.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // listener.setBlocking(false); while (served < 2 && elapsed() < START_WAIT) { accept().write(greeting); }
        // ```
        listener
            .set_nonblocking(true)
            .expect("a listener asked without waiting");
        let began: Instant = Instant::now();
        let mut served: usize = 0;
        while served < 2 && began.elapsed() < START_WAIT {
            match listener.accept() {
                Ok((mut stream, _peer)) => {
                    served += 1;
                    let _said: std::io::Result<()> = stream.write_all(greeting.as_bytes());
                }
                Err(_nothing_yet) => std::thread::sleep(Duration::from_millis(10)),
            }
        }
    });
    let record: PathBuf = root.join("words.txt");
    let client: PathBuf = a_stand_in_client(root.as_path(), record.as_path(), "exit 0\n");
    let server: ServerToStart = ServerToStart {
        address: Bind::Path(socket),
        directory: root.join(crate::service_instance::SOCKET_DIRECTORY),
        runtime_dir: root.clone(),
        instance: String::from(instance),
        git_dir: root.join("repo").join(".git"),
        journal: root.join("journal"),
        git: PathBuf::from("/usr/bin/git"),
        program: PathBuf::from("/bin/true"),
        manager: Some(client),
    };
    // What: The scope the start would ask for is never asked, because nothing of this address is missing.
    // Why:  A manager's start here would be a second program on an address the stand-in service already holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = () => undefined;
    // ```
    let mut asked: Box<dyn FnMut(&Path, &ServerToStart) -> std::io::Result<Option<i32>>> =
        Box::new(|_program, _server| {
            return Ok(None);
        });
    let attempt: StartAttempt = crate::service_server_start_by_the_wrapper::start_seamed(
        &server,
        Duration::from_millis(500),
        asked.as_mut(),
    );
    assert_eq!(
        attempt,
        StartAttempt::AnotherCommandStartsIt,
        "the address is held by a service of this build's own release"
    );
    let _joined: () = serving
        .join()
        .expect("the stand-in service ends at its bound");
    assert!(
        units.join(earlier_socket_unit_instance(instance)).exists(),
        "the earlier release's unit file stays, because this release's service serves the command"
    );
    assert!(
        note_path(root.as_path(), instance).exists(),
        "the note of this worktree stays where it is"
    );
    assert!(!record.exists(), "no stop was asked");
}
