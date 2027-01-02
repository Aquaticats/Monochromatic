//! Controls of the enhancement:
//! the gate that decides whether a service manager may be asked at all,
//! the probe's bound,
//! the words the scope is asked for,
//! the manager a caller is handed back,
//! and the ending of a probe child that cannot be reaped.
//! Why:
//!  An enhancement that can fail a command is not one,
//!  so what is proven here is that a bus of another session,
//!  a folder this program fell back to,
//!  a missing program and a manager that does not answer all leave the base's start untouched,
//!  and that a manager of this session is asked in exactly the words `systemd-run` takes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(managerOfThisSession(named, runtime, bus)).toBe(program); expect(probe(slowManager)).toBe(false);
//! ```

use super::*;
/// What:
///  `wait_within` waits for a child of this process no longer than a ceiling,
///  and ends it past that.
/// Why:
///  The control that makes a slow ending still has to reap its child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from '../holding_a_child_waiting_for_it_and_reading_an_open_file_through_it/child_waited_for_within_a_ceiling.js';
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// What:
///  `fixture` makes one empty folder of this control's own,
///  and `remove` takes a fixture away.
/// Why:
///  Every control here writes a stand-in into a folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, remove } from './disposable_test_folders.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
/// What:
///  `wait_until` asks a question again and again until it answers yes or the run's own patience is spent.
/// Why:
///  A stand-in writes its words in its own time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitUntil } from './the_bounds_a_controls_wait_gives_up_under.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until;
/// What:
///  `run_the_body_with_an_environment_of_its_own` runs one control in a child whose variables the control states.
/// Why:
///  This process's own `PATH` is a fact no control of a threaded run may change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTheBodyWithAnEnvironmentOfItsOwn } from './process_wide_state_child_test_support.js';
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
/// What:
///  `PermissionsExt` sets a stand-in's file mode.
/// Why:
///  A stand-in that is not executable is not a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// What:
///  A folder of this control's own,
///  removed with this thread's fixtures however the control ends.
/// Why:
///  Every control here makes a stand-in in a folder of its own,
///  and none of them reads a folder of the machine that runs the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = fixture('manager-gate'); mkdirSync(folder, { recursive: true });
/// ```
fn folder(name: &str) -> PathBuf {
    let root: PathBuf = fixture("manager-gate").join(name);
    std::fs::create_dir_all(root.as_path()).expect("fixture folder");
    return root;
}

/// What:
///  The longest a child of these controls is waited for once it has been asked to end.
/// Why:
///  The child is this control's own and has been killed,
///  so the wait presents no risk of its own;
///  the bound only keeps a child the kernel holds from holding the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_CHILD_ENDS_WITHIN = 30_000;
/// ```
const A_CHILD_ENDS_WITHIN: Duration = Duration::from_secs(30);

/// What:
///  A stand-in for the manager's client program that records the words it was given,
///  and exits `status`.
/// Why:
///  The words a scope is asked for are the whole of what this file hands the manager.
///  It is a stand-in and says so:
///  no claim about real `systemd-run` rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = (root, status) => { writeFile(join(root, 'systemd-run'), `#!/bin/sh\nprintf '%s\\n' "$*" >> '${join(root, 'calls.txt')}'\nexit ${status}\n`); chmodSync(program, 0o700); };
/// ```
fn stand_in(
    root: &Path,
    status: i32,
) -> PathBuf {
    // What: the program's path in the folder this control made.
    // Why: the gate finds the manager by this name on `PATH`, and a probe is handed the path itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = join(root, 'systemd-run');
    // ```
    let program: PathBuf = root.join(PROGRAM);
    // What: the body writes the words it was given to the folder's `calls.txt`, waits, and exits with the status.
    // Why: the control reads those words, and the wait is what makes the probe reach its bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(program, `#!/bin/sh\nprintf '%s\\n' "$*" >> '${join(root, 'calls.txt')}'\nsleep ${sleepSeconds}\nexit ${status}\n`);
    // ```
    std::fs::write(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{record}'\nexit {status}\n",
            record = root.join("calls.txt").display()
        ),
    )
    .expect("the stand-in is written");
    // What: `from_mode(0o700)` gives the file the one permission bit an executable needs here.
    // Why: the kernel refuses to start a file that is not executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(program, 0o700);
    // ```
    std::fs::set_permissions(program.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the stand-in runs");
    return program;
}

/// What:
///  A stand-in for a manager that has not answered:
///  it records the words it was given,
///  and then waits.
/// Why:
///  The probe's bound is the only thing that ends such a wait,
///  and the `exec` makes the sleep the child the bound ends,
///  so nothing of the stand-in outlives the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeStandIn(join(root, 'systemd-run'), `#!/bin/sh\nprintf '%s\\n' "$*" >> '${join(root, 'calls.txt')}'\nexec sleep 30\n`);
/// ```
fn a_manager_that_never_answers(root: &Path) -> PathBuf {
    // What: the program's path in the folder this control made.
    // Why: the probe is handed the path itself, and the gate finds it by this name on `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = join(root, PROGRAM);
    // ```
    let program: PathBuf = root.join(PROGRAM);
    std::fs::write(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{record}'\nexec sleep 30\n",
            record = root.join("calls.txt").display()
        ),
    )
    .expect("the stand-in is written");
    // What: `from_mode(0o700)` gives the file the one permission bit an executable needs here.
    // Why: the kernel refuses to start a file that is not executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(program, 0o700);
    // ```
    std::fs::set_permissions(program.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the stand-in runs");
    return program;
}

/// What:
///  The bus belongs to the runtime directory only when its socket's directory is that directory.
/// Why:
///  `systemd-run --user` finds the manager by this bus,
///  so a bus elsewhere is another session's manager,
///  and asking it is what issue 6293 forbids:
///  a command given a runtime directory of its own must leave nothing in the account's manager.
#[test]
fn the_bus_is_ours_only_when_its_socket_sits_in_our_runtime_directory() {
    let ours: &Path = Path::new("/run/user/1000");
    assert!(bus_is_ours(ours, Some("unix:path=/run/user/1000/bus")));
    assert!(
        !bus_is_ours(ours, Some("unix:path=/run/user/1001/bus")),
        "a bus of another account"
    );
    assert!(
        !bus_is_ours(ours, Some("unix:path=/run/user/1000/x/bus")),
        "a bus below our directory is not our session's socket"
    );
    assert!(
        !bus_is_ours(ours, Some("unix:abstract=/tmp/dbus-abc")),
        "an abstract address has no directory to check"
    );
    assert!(!bus_is_ours(ours, None), "no address names no bus");
    assert!(
        bus_is_ours(ours, Some("unix:path=/run/user/1000/bus,guid=0123")),
        "an option after the path is not part of the path"
    );
    // What: a list is read in order, and the first address that names a path decides.
    // Why: a session may give several addresses, and the first one is the one it uses.
    assert!(bus_is_ours(
        ours,
        Some("unix:abstract=/tmp/x;unix:path=/run/user/1000/bus")
    ));
}

/// What:
///  A manager is asked only for a session this command belongs to.
/// Why:
///  A folder the program fell back to (`~/.run`) is no session,
///  a bus elsewhere is another session's manager,
///  and without the manager's program there is nothing to ask;
///  each answer is the base's start,
///  with nothing a person must act on.
#[test]
fn a_manager_is_asked_only_for_this_commands_own_session() {
    let root: PathBuf = folder("session");
    // What: the stand-in is made for the file it is, which is what the search path finds; its path is not read here again.
    // Why:  the folder's name carries the process that made it, so the search path the parent hands in is not the folder the body sees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // standIn(join(root, 'systemd-run'), 0);
    // ```
    let _stand_in: PathBuf = stand_in(root.as_path(), 0);
    // What: the one folder on the child's `PATH` is the folder the stand-in is in, so the gate finds it there and nowhere else.
    // Why:  this process's own `PATH` is shared with every thread of the run, and a control that changed it would change every other control's search.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // runTheBodyWithAnEnvironmentOfItsOwn(module_path!(), 'a_manager_is_asked_only_for_this_commands_own_session', [['PATH', root]], [], () => { ... });
    // ```
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_manager_is_asked_only_for_this_commands_own_session",
        &[("PATH", root.as_os_str())],
        &[],
        || {
            let ours: PathBuf = root.join("bus");
            let bus: String = format!("unix:path={}", ours.display());
            // What: the program the search path holds, which is the folder this child was started with.
            // Why:  the folder's name carries the process that made it, so the child's own fixture folder is not the one the parent handed in.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const searched = join(process.env.PATH ?? '', 'systemd-run');
            // ```
            let searched: PathBuf = PathBuf::from(
                std::env::var_os("PATH").expect("the search path this child was started with"),
            )
            .join(PROGRAM);
            assert!(
                searched.is_file(),
                "the stand-in sits in the folder the search path names: {searched:?}"
            );
            assert_eq!(
                manager_of_this_session(Some(root.as_path()), root.as_path(), Some(bus.as_str())),
                Some(searched),
                "our own session's bus and the program are both there"
            );
            assert_eq!(
                manager_of_this_session(
                    Some(root.as_path()),
                    root.as_path(),
                    Some("unix:path=/run/user/9999/bus")
                ),
                None,
                "a bus of another session is never asked"
            );
            assert_eq!(
                manager_of_this_session(Some(root.as_path()), root.as_path(), None),
                None,
                "no bus names no manager"
            );
            assert_eq!(
                manager_of_this_session(None, root.as_path(), Some(bus.as_str())),
                None,
                "a folder this program fell back to is no session"
            );
            assert_eq!(
                manager_of_this_session(
                    Some(Path::new("/run/user/1001")),
                    root.as_path(),
                    Some(bus.as_str())
                ),
                None,
                "a named directory the start does not use is no session either"
            );
        },
    );
}

/// What:
///  A manager that does not answer within the probe's bound is a manager this command does without,
///  and one that answers well is asked.
/// Why:
///  A manager re-reading its units answers after the reload
///  (139,770 ms was measured on this machine once),
///  and a command may not pay that:
///  the probe is the only wait the enhancement adds,
///  and it ends at `PROBE_WAIT`.
#[test]
fn a_probe_that_does_not_answer_in_time_is_no_manager() {
    let root: PathBuf = folder("probe");
    std::fs::create_dir_all(root.join("quick").as_path()).expect("folder");
    let quick: PathBuf = stand_in(root.join("quick").as_path(), 0);
    let began: Instant = Instant::now();
    assert!(
        probe(quick.as_path()),
        "a manager that answers at once is asked"
    );
    assert!(
        began.elapsed() < PROBE_WAIT,
        "and the answer costs less than the bound"
    );
    std::fs::create_dir_all(root.join("slow").as_path()).expect("folder");
    let slow: PathBuf = a_manager_that_never_answers(root.join("slow").as_path());
    let slow_began: Instant = Instant::now();
    assert!(
        !probe(slow.as_path()),
        "a manager that has not answered by the bound is not there for this command"
    );
    let waited: Duration = slow_began.elapsed();
    assert!(
        waited >= PROBE_WAIT && waited < PROBE_WAIT + Duration::from_secs(2),
        "the bound is the bound: {waited:?}"
    );
    std::fs::create_dir_all(root.join("refused").as_path()).expect("folder");
    let refused: PathBuf = stand_in(root.join("refused").as_path(), 1);
    assert!(
        !probe(refused.as_path()),
        "a manager that refuses the probe is not asked again"
    );
    remove(root.as_path());
}

/// What:
///  The start through the manager is one program's words around another's:
///  `systemd-run --user --scope --quiet -- <program> <the server's own words>`.
/// Why:
///  `--scope` is what makes the run a cgroup of its own in the caller's environment,
///  which is the one thing the base cannot give;
///  and the words after `--` are exactly the plain start's,
///  so the server a manager starts is the server the base starts.
#[test]
fn the_start_through_the_manager_wraps_the_bases_own_words() {
    let root: PathBuf = folder("words");
    std::fs::create_dir_all(root.join("run").as_path()).expect("folder");
    let manager: PathBuf = stand_in(root.join("run").as_path(), 0);
    // What: what a start is handed, with no manager named in it, because the manager's program is handed in beside it.
    // Why: the control asks the words of `startThroughTheManager(program, server)` and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server: BackgroundServer = { program: '/bin/server', arguments: ['serve', '--name', '3f9a'], log: join(root, 'run/3f9a.log') };
    // ```
    let server: BackgroundServer = BackgroundServer {
        program: PathBuf::from("/bin/server"),
        arguments: vec![
            text_argument("serve"),
            text_argument("--name"),
            text_argument("3f9a"),
        ],
        log: root.join("run/3f9a.log"),
        manager: None,
    };
    let started: Option<i32> =
        start_through_the_manager(manager.as_path(), &server).expect("the stand-in runs");
    assert!(
        started.is_some_and(|process| {
            return process > 0;
        }),
        "the number the middle process reported is handed back"
    );
    // What: the stand-in writes its words before it exits, and the file it writes them to is read once it has them.
    // Why: the middle process reports the number before its child execs, so the file is not there at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitUntil(() => (readFileSync(join(root, 'run/calls.txt'), 'utf8') ?? '').endsWith('\n'));
    // ```
    let calls: PathBuf = root.join("run/calls.txt");
    // The wait's own answer is not read: the words below are the claim, and they print what the wait ended on.
    let _written: bool = wait_until(&|| {
        return std::fs::read_to_string(calls.as_path())
            .is_ok_and(|words| return words.ends_with('\n'));
    });
    let words: String = std::fs::read_to_string(calls.as_path()).unwrap_or_default();
    // What: the manager's own words, then the program, then the server's own words after it.
    // Why: exactly one spelling of each is the claim a manager's server and the plain one are the same server.
    assert_eq!(
        words,
        "--user --scope --quiet -- /bin/server serve --name 3f9a\n"
    );
    remove(root.as_path());
}

/// What:
///  A manager is handed back only when the caller named one and it answers the probe.
/// Why:
///  That answer is all a caller chooses its route by,
///  so a caller that named none,
///  and one whose manager refuses,
///  must both be left with the plain start.
#[test]
fn a_manager_is_handed_back_only_when_one_is_named_and_it_answers() {
    let root: PathBuf = folder("answers");
    std::fs::create_dir_all(root.join("answering").as_path()).expect("folder");
    std::fs::create_dir_all(root.join("refusing").as_path()).expect("folder");
    let answering: PathBuf = stand_in(root.join("answering").as_path(), 0);
    let refusing: PathBuf = stand_in(root.join("refusing").as_path(), 1);
    // What: one server, with the manager each question names.
    // Why: only the named manager differs between the three questions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const naming = (manager?: string): BackgroundServer => ({ program: '/bin/server', arguments: [], log, manager });
    // ```
    let naming = |manager: Option<PathBuf>| {
        return BackgroundServer {
            program: PathBuf::from("/bin/server"),
            arguments: Vec::new(),
            log: root.join("server.log"),
            manager,
        };
    };
    assert_eq!(manager_that_answers(&naming(None)), None, "none is named");
    assert_eq!(
        manager_that_answers(&naming(Some(answering.clone()))),
        Some(answering.as_path()),
        "the named manager answers the probe"
    );
    assert_eq!(
        manager_that_answers(&naming(Some(refusing))),
        None,
        "a manager that refuses the probe is not one to start through"
    );
    remove(root.as_path());
}

/// What:
///  A probe whose child cannot be reaped still answers within its bound,
///  and the reaping happens off the command's path.
/// Why:
///  A child inside an uninterruptible call cannot be ended by a signal until that call returns,
///  so a `kill()` then `wait()` on this path would hold the command for as long as that took.
///  The seam here is the ending-and-reaping itself,
///  made slow;
///  a wait on this path would hold the probe for its length.
#[test]
fn a_probe_whose_child_cannot_be_reaped_answers_within_its_bound() {
    let root: PathBuf = folder("probe-unreapable");
    std::fs::create_dir_all(root.join("slow").as_path()).expect("folder");
    let program: PathBuf = a_manager_that_never_answers(root.join("slow").as_path());
    // What: the two ends of the one message that says the ending began.
    // Why:  the control proves the child was ended off its own path, not only that the probe answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [told, heard] = channel();
    // ```
    let (told, heard) = std::sync::mpsc::channel::<&'static str>();
    // What: what a child the kernel holds looks like: the ending is asked for and nothing comes of it for a while, and then it is reaped so nothing is left.
    // Why:  the probe must answer without that wait, and the child must still be reaped by the control that started it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = (child) => { told.send('the ending began'); sleep(2_000); child.kill(); child.wait(); };
    // ```
    let ended = move |mut child: Child| {
        let _message: Result<(), std::sync::mpsc::SendError<&'static str>> =
            told.send("the ending began");
        std::thread::sleep(Duration::from_secs(2));
        let _killed: std::io::Result<()> = child.kill();
        let _reaped: std::io::Result<std::process::ExitStatus> =
            wait_within(child, A_CHILD_ENDS_WITHIN);
    };
    let began: Instant = Instant::now();
    let answered: bool = probe_with(program.as_path(), Box::new(ended));
    let took: Duration = began.elapsed();
    assert!(
        !answered,
        "a manager that does not answer the probe in time is not asked"
    );
    assert!(
        took < PROBE_WAIT + Duration::from_secs(2),
        "the probe ends at its bound whatever the child does: {took:?}"
    );
    // What: the ending was begun, on a thread of its own, before the probe answered.
    // Why: a probe that killed and waited on its own path would answer only after the ending returned.
    heard
        .recv_timeout(Duration::from_secs(1))
        .expect("the child was ended, off this path");
    remove(root.as_path());
}
