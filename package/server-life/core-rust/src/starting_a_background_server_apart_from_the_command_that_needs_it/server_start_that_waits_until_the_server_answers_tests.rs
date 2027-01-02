//! Controls of the one call that starts a server and waits until it answers:
//! one for each order the two starts can take,
//! with stand-in programs for the server and the manager,
//! and one for a caller whose server answers once a connection is accepted,
//! with a real server of this test's own.

use super::*;
/// What:
///  `ChildTest` describes a run of this test binary on one named test,
///  and `command_of` gives the program and the words of such a run.
/// Why:
///  The control needs a real server program,
///  and this test binary running one test is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandOf, type ChildTest } from './child_test_process.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    command_of,
};
/// What:
///  `fixture` makes one empty folder of this control's own,
///  removed with this thread's fixtures however the control ends.
/// Why:
///  Every control here writes its stand-ins and records in a folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './disposable_test_folders.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
/// What:
///  `executable` writes a file that can be run,
///  through a child of its own.
/// Why:
///  A file this process still holds open for writing can refuse to start in a threaded run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executable } from './fixture_executable.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
/// What:
///  `spawn_owned` starts a child that is ended with this test however the test ends.
/// Why:
///  One control needs a process of its own that nothing else may signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnOwned } from './test_process_owner.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
/// What:
///  `wait_until` asks a question again and again until it answers yes or the run's own patience is spent.
/// Why:
///  A server ends in its own time,
///  so a control waits for the fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitUntil } from './the_bounds_a_controls_wait_gives_up_under.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until;
/// What:
///  `wait_within` waits for a child of this process no longer than a ceiling,
///  and ends it past that.
/// Why:
///  The control that starts a process of its own reaps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from './child_waited_for_within_a_ceiling.js';
/// ```
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// What:
///  `Cell` is a box whose value can be changed through a shared reference,
///  which two closures of one test may both hold.
/// Why:
///  The closures a control hands in count what they were asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let count = 0; // closures share it
/// ```
use std::cell::Cell;
/// What:
///  `OsStr` is borrowed operating-system text,
///  and `PathBuf` an owned path.
/// Why:
///  A server's words and its program are handed over in these forms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsStr;
use std::path::PathBuf;

/// The longest a control waits for a server that is going to answer:
/// long enough that a busy computer cannot fail the control by its own lateness.
const LONG_ENOUGH_FOR_AN_ANSWER: Duration = Duration::from_secs(30);

/// The wait for a server that is never going to answer.
const A_SHORT_WAIT: Duration = Duration::from_millis(500);

/// What a stand-in server does after it recorded its start:
/// it stays up past the waits of these controls and then ends by itself.
const STAYS_UP: &str = "exec sleep 3";

/// What:
///  The caller of one control:
///  what its server answers and what its ending does,
///  each written where the control starts the server.
///  `&'a dyn Fn() -> bool` borrows a closure that answers yes or no,
///  and `'a` names how long both borrowed closures must live:
///  as long as this value does.
/// Why:
///  Each control states its caller in two lines,
///  and its closures read the control's own counters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Caller = { answers: () => boolean; ending: () => void };
/// ```
struct Caller<'a> {
    answers: &'a dyn Fn() -> bool,
    ending: &'a dyn Fn(),
}

/// What:
///  `impl Trait for Type` gives the type the trait's functions,
///  which TS writes as `class Caller implements ServerTheCallerKnows`.
///  `Caller<'_>` leaves the borrow's length for the compiler to work out.
/// Why:
///  The call takes any value with these two methods.
impl ServerTheCallerKnows for Caller<'_> {
    fn answers(&self) -> bool {
        return (self.answers)();
    }

    fn end_the_server_that_never_answered(&self) {
        (self.ending)();
    }
}

/// A folder of this control's own.
fn folder(name: &str) -> PathBuf {
    return fixture(&format!("start-and-wait-{name}"));
}

/// What:
///  A stand-in server program,
///  and the file it adds one line to each time it is started.
///  The script then runs `then`,
///  which may read that file as `"$starts"`.
///  A tuple `(A, B)` is two values returned together,
///  TS's `[A, B]`.
/// Why:
///  A control counts the starts and says what the server does after one.
///  It is a stand-in and says so:
///  no claim about a real server rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aServerProgram(root: string, then: string): [program: string, starts: string]
/// ```
fn a_server_program(
    root: &Path,
    then: &str,
) -> (PathBuf, PathBuf) {
    let starts: PathBuf = root.join("starts.txt");
    let program: PathBuf = root.join("server-program");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nstarts='{}'\nprintf 'started\\n' >> \"$starts\"\n{then}\n",
            starts.display()
        )
        .as_bytes(),
    );
    return (program, starts);
}

/// What:
///  How many times the stand-in of `starts` was started.
///  `map_or(0, ...)` answers zero when the file cannot be read,
///  which is a stand-in that never ran.
/// Why:
///  Most controls say "the server answers once it was started",
///  which is this count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startsMade = (starts: string) => existsSync(starts) ? readLines(starts).length : 0;
/// ```
fn starts_made(starts: &Path) -> usize {
    return std::fs::read_to_string(starts).map_or(0, |text| return text.lines().count());
}

/// What:
///  A stand-in for a manager's client program that records the words it was given
///  and then does what `then` says.
/// Why:
///  The probe and the start through the manager both run this program,
///  so no control asks a real manager.
///  It is a stand-in and says so:
///  no claim about real `systemd-run` rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aManagerProgram(root: string, then: string): [program: string, words: string]
/// ```
fn a_manager_program(
    root: &Path,
    then: &str,
) -> (PathBuf, PathBuf) {
    let words: PathBuf = root.join("manager-words.txt");
    let program: PathBuf = root.join("manager-program");
    executable(
        program.as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\n{then}\n",
            words.display()
        )
        .as_bytes(),
    );
    return (program, words);
}

/// What a start is handed in these controls:
/// the program with no words of its own,
/// its log in the control's folder,
/// and the manager the control names.
fn a_server(
    root: &Path,
    program: PathBuf,
    manager: Option<PathBuf>,
) -> BackgroundServer {
    return BackgroundServer {
        program,
        arguments: Vec::new(),
        log: root.join("server.log"),
        manager,
    };
}

/// What:
///  With no manager named,
///  the plain start is made once and the server is waited for.
/// Why:
///  A computer with no service manager is the base every other order rests on.
#[test]
fn with_no_manager_named_the_server_is_started_plainly_and_waited_for() {
    let root: PathBuf = folder("no-manager");
    let (program, starts) = a_server_program(root.as_path(), STAYS_UP);
    let server: BackgroundServer = a_server(root.as_path(), program, None);
    let endings: Cell<usize> = Cell::new(0);
    let came_to: HowTheWaitEnded = start_and_wait_until_it_answers(
        &server,
        LONG_ENOUGH_FOR_AN_ANSWER,
        &Caller {
            answers: &|| return starts_made(starts.as_path()) == 1,
            ending: &|| endings.set(endings.get() + 1),
        },
    )
    .expect("the start happens");
    assert_eq!(came_to, HowTheWaitEnded::Answered);
    assert_eq!(starts_made(starts.as_path()), 1, "one plain start");
    assert_eq!(endings.get(), 0, "a plain start's server is never ended");
}

/// What:
///  A manager that fails its probe is asked to start nothing.
/// Why:
///  A manager that does not answer in time or refuses is one this call does without,
///  with no message.
#[test]
fn a_manager_that_does_not_answer_its_probe_is_asked_to_start_nothing() {
    let root: PathBuf = folder("refusing-probe");
    let (manager, words) = a_manager_program(root.as_path(), "exit 1");
    let (program, starts) = a_server_program(root.as_path(), STAYS_UP);
    let server: BackgroundServer = a_server(root.as_path(), program, Some(manager));
    let came_to: HowTheWaitEnded = start_and_wait_until_it_answers(
        &server,
        LONG_ENOUGH_FOR_AN_ANSWER,
        &Caller {
            answers: &|| return starts_made(starts.as_path()) == 1,
            ending: &|| panic!("nothing was started through this manager, so nothing is ended"),
        },
    )
    .expect("the start happens");
    assert_eq!(came_to, HowTheWaitEnded::Answered);
    assert_eq!(
        std::fs::read_to_string(words.as_path()).unwrap_or_default(),
        "--user --scope --quiet -- /bin/true\n",
        "the manager was asked its probe and nothing else"
    );
}

/// What:
///  A start through the manager whose server answers ends the call there:
///  no plain start and no ending.
/// Why:
///  This is the order a computer with a manager takes on every start that works.
///  The stand-in runs the words after the manager's own four,
///  so the server is the one the manager was asked for.
#[test]
fn a_start_through_the_manager_that_answers_ends_the_call_there() {
    let root: PathBuf = folder("manager-answers");
    let (manager, words) = a_manager_program(root.as_path(), "shift 4\nexec \"$@\"");
    let (program, starts) = a_server_program(root.as_path(), STAYS_UP);
    let server: BackgroundServer = a_server(root.as_path(), program.clone(), Some(manager));
    let came_to: HowTheWaitEnded = start_and_wait_until_it_answers(
        &server,
        LONG_ENOUGH_FOR_AN_ANSWER,
        &Caller {
            answers: &|| return starts_made(starts.as_path()) >= 1,
            ending: &|| panic!("a server that answers is not ended"),
        },
    )
    .expect("the start happens");
    assert_eq!(came_to, HowTheWaitEnded::Answered);
    assert_eq!(
        starts_made(starts.as_path()),
        1,
        "one start, and it was the manager's"
    );
    assert_eq!(
        std::fs::read_to_string(words.as_path()).unwrap_or_default(),
        format!(
            "--user --scope --quiet -- /bin/true\n--user --scope --quiet -- {}\n",
            program.display()
        ),
        "the probe, then the start"
    );
}

/// What:
///  A start the manager took that made nothing answer is ended,
///  and only then is the plain start made.
///  The call waited the wait and the manager's extra second first.
/// Why:
///  Ending after the plain start could end the server the plain start made.
///  `/bin/true` as the manager answers its probe,
///  takes the start and starts nothing.
#[test]
fn a_start_through_the_manager_that_never_answers_is_ended_before_the_plain_start() {
    let root: PathBuf = folder("manager-silent");
    let (program, starts) = a_server_program(root.as_path(), STAYS_UP);
    let server: BackgroundServer =
        a_server(root.as_path(), program, Some(PathBuf::from("/bin/true")));
    let endings: Cell<usize> = Cell::new(0);
    let starts_at_the_ending: Cell<usize> = Cell::new(0);
    let began: Instant = Instant::now();
    let came_to: HowTheWaitEnded = start_and_wait_until_it_answers(
        &server,
        A_SHORT_WAIT,
        &Caller {
            answers: &|| return starts_made(starts.as_path()) >= 1,
            ending: &|| {
                endings.set(endings.get() + 1);
                starts_at_the_ending.set(starts_made(starts.as_path()));
            },
        },
    )
    .expect("the start happens");
    let took: Duration = began.elapsed();
    assert_eq!(came_to, HowTheWaitEnded::Answered);
    assert_eq!(endings.get(), 1, "the silent server is ended once");
    assert_eq!(starts_at_the_ending.get(), 0, "before the plain start");
    assert_eq!(starts_made(starts.as_path()), 1, "then the plain start");
    assert!(
        took >= A_SHORT_WAIT + SCOPE_START_EXTRA,
        "the manager's start was waited for, the wait and its extra second: {took:?}"
    );
}

/// What:
///  A start that reports no process number is not waited for:
///  the server it brings up late is answered during the plain start's wait.
/// Why:
///  A second spent on a start that may have made nothing is a second of the caller's own wait,
///  and the plain start is what makes the server exist.
///  The seam stands in for the manager's start,
///  because a stand-in program's start always reports a number.
#[test]
fn a_start_that_reports_no_process_number_does_not_hold_the_plain_start_back() {
    let root: PathBuf = folder("no-number");
    let (program, starts) = a_server_program(root.as_path(), STAYS_UP);
    let server: BackgroundServer =
        a_server(root.as_path(), program, Some(PathBuf::from("/bin/true")));
    let asked_at: Cell<Option<Instant>> = Cell::new(None);
    let endings: Cell<usize> = Cell::new(0);
    let began: Instant = Instant::now();
    let came_to: HowTheWaitEnded = start_and_wait_with_the_manager_start_given(
        &server,
        LONG_ENOUGH_FOR_AN_ANSWER,
        // The manager's server comes up a moment after the start was asked for.
        &Caller {
            answers: &|| {
                return asked_at
                    .get()
                    .is_some_and(|at| return at.elapsed() >= Duration::from_millis(300));
            },
            ending: &|| endings.set(endings.get() + 1),
        },
        |_program, _server| {
            asked_at.set(Some(Instant::now()));
            return Ok(None);
        },
    )
    .expect("the start happens");
    let took: Duration = began.elapsed();
    assert_eq!(came_to, HowTheWaitEnded::Answered);
    assert!(
        wait_until(&|| return starts_made(starts.as_path()) == 1),
        "the plain start was made"
    );
    assert_eq!(
        endings.get(),
        1,
        "nothing answered at the one look before the ending"
    );
    assert!(
        took < LONG_ENOUGH_FOR_AN_ANSWER,
        "the manager's start was not waited for: {took:?}"
    );
}

/// What:
///  A server that answers at the one look after the manager's start is neither ended nor started again.
/// Why:
///  A start that reported no number can still have made the server that answers.
#[test]
fn a_server_that_answers_at_once_behind_a_start_without_a_number_is_left_alone() {
    let root: PathBuf = folder("answers-without-a-number");
    let (program, starts) = a_server_program(root.as_path(), STAYS_UP);
    let server: BackgroundServer =
        a_server(root.as_path(), program, Some(PathBuf::from("/bin/true")));
    let came_to: HowTheWaitEnded = start_and_wait_with_the_manager_start_given(
        &server,
        A_SHORT_WAIT,
        &Caller {
            answers: &|| return true,
            ending: &|| panic!("a server that answers is not ended"),
        },
        |_program, _server| return Ok(None),
    )
    .expect("the start happens");
    assert_eq!(came_to, HowTheWaitEnded::Answered);
    assert_eq!(starts_made(starts.as_path()), 0, "no plain start");
}

/// What:
///  A server that answers only once the wait for the manager's start is over is not ended.
///  The first look takes longer than that whole wait and says no,
///  so the second look is the one made after the wait.
/// Why:
///  A server that answered late may have others waiting on it.
#[test]
fn a_server_that_answers_only_after_the_wait_for_the_manager_is_not_ended() {
    let root: PathBuf = folder("answers-late");
    let (program, starts) = a_server_program(root.as_path(), STAYS_UP);
    let server: BackgroundServer =
        a_server(root.as_path(), program, Some(PathBuf::from("/bin/true")));
    let looks: Cell<usize> = Cell::new(0);
    let came_to: HowTheWaitEnded = start_and_wait_with_the_manager_start_given(
        &server,
        Duration::ZERO,
        &Caller {
            answers: &|| {
                looks.set(looks.get() + 1);
                if looks.get() == 1 {
                    std::thread::sleep(SCOPE_START_EXTRA + ANSWER_POLL);
                    return false;
                }
                return true;
            },
            ending: &|| panic!("a server that answers is not ended"),
        },
        // A number no process can have: the wait for a manager's start watches no process anyway.
        |_program, _server| return Ok(Some(i32::MAX)),
    )
    .expect("the start happens");
    assert_eq!(came_to, HowTheWaitEnded::Answered);
    assert_eq!(looks.get(), 2, "one look of the wait and one after it");
    assert_eq!(starts_made(starts.as_path()), 0, "no plain start");
}

/// What:
///  A start through the manager that could not be made ends nothing
///  and goes on to the plain start.
/// Why:
///  A manager is an enhancement:
///  every way it can fail ends in the plain start,
///  once,
///  with no message.
#[test]
fn a_manager_start_that_is_refused_ends_nothing_and_goes_on_to_the_plain_start() {
    let root: PathBuf = folder("refused-start");
    let (program, starts) = a_server_program(root.as_path(), STAYS_UP);
    let server: BackgroundServer =
        a_server(root.as_path(), program, Some(PathBuf::from("/bin/true")));
    let asked: Cell<usize> = Cell::new(0);
    let came_to: HowTheWaitEnded = start_and_wait_with_the_manager_start_given(
        &server,
        LONG_ENOUGH_FOR_AN_ANSWER,
        &Caller {
            answers: &|| return starts_made(starts.as_path()) == 1,
            ending: &|| panic!("a start that was refused made nothing to end"),
        },
        |_program, _server| {
            asked.set(asked.get() + 1);
            return Err(std::io::Error::other("refused"));
        },
    )
    .expect("the plain start happens");
    assert_eq!(came_to, HowTheWaitEnded::Answered);
    assert_eq!(asked.get(), 1, "the manager's start was asked for once");
    assert_eq!(starts_made(starts.as_path()), 1, "one plain start");
}

/// What:
///  The process number the manager's start reports is never signalled:
///  a process group of this control's own stands where that number points,
///  and it is still running after the call ended the silent server.
/// Why:
///  The number names the manager's client at best,
///  and a number read earlier may name another process by then.
#[test]
fn the_number_a_start_through_the_manager_reports_is_never_signalled() {
    let root: PathBuf = folder("reported-number");
    let (program, starts) = a_server_program(root.as_path(), STAYS_UP);
    let server: BackgroundServer =
        a_server(root.as_path(), program, Some(PathBuf::from("/bin/true")));
    // What: `tail --follow=name --retry /dev/null` waits for ever, so the process stays until this control ends it.
    // Why:  the control reads afterwards whether anything signalled it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stranger = spawnOwned('/usr/bin/tail', ['--follow=name', '--retry', '/dev/null']);
    // ```
    let mut command: std::process::Command = std::process::Command::new("/usr/bin/tail");
    command
        .args(["--follow=name", "--retry", "/dev/null"])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    let mut stranger: std::process::Child = spawn_owned(&mut command).expect("the stranger");
    let stranger_number: i32 = i32::try_from(stranger.id()).expect("a process number");
    let endings: Cell<usize> = Cell::new(0);
    let came_to: HowTheWaitEnded = start_and_wait_with_the_manager_start_given(
        &server,
        A_SHORT_WAIT,
        &Caller {
            answers: &|| return starts_made(starts.as_path()) == 1,
            ending: &|| endings.set(endings.get() + 1),
        },
        |_program, _server| return Ok(Some(stranger_number)),
    )
    .expect("the start happens");
    let still_running: bool = matches!(stranger.try_wait(), Ok(None));
    let _killed: std::io::Result<()> = stranger.kill();
    let _reaped: std::io::Result<std::process::ExitStatus> =
        wait_within(stranger, LONG_ENOUGH_FOR_AN_ANSWER);
    assert_eq!(came_to, HowTheWaitEnded::Answered);
    assert_eq!(
        endings.get(),
        1,
        "the silent server is handed to the caller's ending"
    );
    assert!(still_running, "the reported number was never signalled");
}

/// What:
///  A server that ends before it answers is started once more,
///  and the second one is answered.
/// Why:
///  A server killed while it started is replaced by the same call.
#[test]
fn a_server_that_ends_before_it_answers_is_started_once_more() {
    let root: PathBuf = folder("ends-once");
    let (program, starts) = a_server_program(
        root.as_path(),
        "if [ \"$(wc -l < \"$starts\")\" -eq 1 ]; then exit 0; fi\nexec sleep 3",
    );
    let server: BackgroundServer = a_server(root.as_path(), program, None);
    let came_to: HowTheWaitEnded = start_and_wait_until_it_answers(
        &server,
        LONG_ENOUGH_FOR_AN_ANSWER,
        &Caller {
            answers: &|| return starts_made(starts.as_path()) == 2,
            ending: &|| panic!("a plain start's server is never ended"),
        },
    )
    .expect("the start happens");
    assert_eq!(came_to, HowTheWaitEnded::Answered);
    assert_eq!(starts_made(starts.as_path()), 2);
}

/// What:
///  A server that ends each time is started as often as `PLAIN_STARTS_PER_CALL` says,
///  and the call answers then,
///  without waiting the wait out.
/// Why:
///  A third start of a program that ended twice changes nothing,
///  and the wait would tell the caller nothing the two ends did not.
#[test]
fn a_server_that_ends_each_time_is_reported_without_waiting_the_wait_out() {
    let root: PathBuf = folder("ends-each-time");
    let (program, starts) = a_server_program(root.as_path(), "exit 0");
    let server: BackgroundServer = a_server(root.as_path(), program, None);
    let began: Instant = Instant::now();
    let came_to: HowTheWaitEnded = start_and_wait_until_it_answers(
        &server,
        LONG_ENOUGH_FOR_AN_ANSWER,
        &Caller {
            answers: &|| return false,
            ending: &|| panic!("a plain start's server is never ended"),
        },
    )
    .expect("the start happens");
    let took: Duration = began.elapsed();
    assert_eq!(came_to, HowTheWaitEnded::ServerEnded);
    assert_eq!(starts_made(starts.as_path()), PLAIN_STARTS_PER_CALL);
    assert!(
        took < LONG_ENOUGH_FOR_AN_ANSWER,
        "the call does not wait for a server that ended: {took:?}"
    );
}

/// What:
///  The second plain start is waited for inside the first one's wait,
///  never for a wait of its own.
///  The first server ends after three of the four seconds,
///  so a wait of its own for the second would end after seven.
/// Why:
///  The caller's bound is one bound,
///  however many starts it takes.
#[test]
fn the_plain_starts_share_one_wait() {
    let root: PathBuf = folder("one-wait");
    let first_life: Duration = Duration::from_secs(3);
    let wait: Duration = Duration::from_secs(4);
    let (program, starts) = a_server_program(
        root.as_path(),
        &format!(
            "if [ \"$(wc -l < \"$starts\")\" -eq 1 ]; then sleep {}; exit 0; fi\nexec sleep 10",
            first_life.as_secs()
        ),
    );
    let server: BackgroundServer = a_server(root.as_path(), program, None);
    let began: Instant = Instant::now();
    let came_to: HowTheWaitEnded = start_and_wait_until_it_answers(
        &server,
        wait,
        &Caller {
            answers: &|| return false,
            ending: &|| panic!("a plain start's server is never ended"),
        },
    )
    .expect("the start happens");
    let took: Duration = began.elapsed();
    assert_eq!(came_to, HowTheWaitEnded::TimeRanOut);
    assert_eq!(starts_made(starts.as_path()), 2);
    assert!(
        took >= wait && took < first_life + wait,
        "one wait of {wait:?} for both starts: {took:?}"
    );
}

/// What:
///  A server that never answers is waited for the whole wait,
///  is asked no more often than every `ANSWER_POLL`,
///  and is not ended.
/// Why:
///  A plain start's server may only be slow,
///  and a wait that spun would take a processor from it.
#[test]
fn a_server_that_never_answers_is_waited_for_the_whole_wait_and_is_not_ended() {
    let root: PathBuf = folder("never-answers");
    let (program, starts) = a_server_program(root.as_path(), STAYS_UP);
    let server: BackgroundServer = a_server(root.as_path(), program, None);
    let looks: Cell<u128> = Cell::new(0);
    let began: Instant = Instant::now();
    let came_to: HowTheWaitEnded = start_and_wait_until_it_answers(
        &server,
        A_SHORT_WAIT,
        &Caller {
            answers: &|| {
                looks.set(looks.get() + 1);
                return false;
            },
            ending: &|| panic!("a plain start's server is never ended"),
        },
    )
    .expect("the start happens");
    let took: Duration = began.elapsed();
    assert_eq!(came_to, HowTheWaitEnded::TimeRanOut);
    assert!(took >= A_SHORT_WAIT, "the whole wait: {took:?}");
    // One look at once, one after each whole pause the wait holds, and one that finds the wait over.
    assert!(
        looks.get() <= A_SHORT_WAIT.as_millis() / ANSWER_POLL.as_millis() + 2,
        "a pause stands between two looks: {} looks",
        looks.get()
    );
    assert!(
        wait_until(&|| return starts_made(starts.as_path()) == 1),
        "one plain start"
    );
}

/// What:
///  A plain start that cannot be made is the call's error,
///  also behind a manager that answers its probe.
///  The log is a folder here,
///  which no start writes into.
/// Why:
///  Nothing was started,
///  so there is nothing to wait for and nothing to end.
#[test]
fn a_plain_start_that_cannot_be_made_is_the_calls_error() {
    let root: PathBuf = folder("no-log");
    let server: BackgroundServer = BackgroundServer {
        program: PathBuf::from("/bin/true"),
        arguments: Vec::new(),
        log: root.clone(),
        manager: Some(PathBuf::from("/bin/true")),
    };
    let refused: std::io::Error = start_and_wait_until_it_answers(
        &server,
        A_SHORT_WAIT,
        &Caller {
            answers: &|| panic!("nothing was started, so nothing is asked"),
            ending: &|| panic!("nothing was started, so nothing is ended"),
        },
    )
    .expect_err("a folder is no log");
    assert!(
        refused.to_string().contains("is not a regular file"),
        "{refused}"
    );
}

//region The socket caller: a server that answers once a connection is accepted

/// The start of the name the control gives its server to listen at.
const SERVER_NAME_PREFIX: &str = "server-life-control-";

/// The word that tells the server of the control to end.
const THE_WORD_THAT_ENDS_THE_SERVER: &[u8] = b"stop";

/// When the server of the control ends by itself,
/// so a control that failed leaves nothing running.
const A_SERVER_ENDS_ITSELF_AFTER: Duration = Duration::from_secs(120);

/// What:
///  The address of a name in the kernel's own list of socket names,
///  which is no file.
/// Why:
///  A socket file's path holds about a hundred bytes,
///  which a fixture folder's path passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const address = '\0' + name; // Linux's abstract namespace
/// ```
#[cfg(target_os = "linux")]
fn the_address_of(name: &str) -> std::os::unix::net::SocketAddr {
    use std::os::linux::net::SocketAddrExt as _;
    return std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes())
        .expect("a name that fits an address");
}

/// What:
///  The server program of the control:
///  it listens at the name on its own command line,
///  accepts every connection
///  and ends when one of them says the word that ends it.
///  `#[ignore]` keeps it out of a plain run of this module:
///  only the control starts it.
/// Why:
///  A real server of this test's own,
///  which is what the called server is to its client.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "the server program of the control, which starts it"]
fn the_server_of_the_control() {
    use std::io::Read as _;
    let name: String = std::env::args()
        .find(|word| return word.starts_with(SERVER_NAME_PREFIX))
        .expect("the control names the address on the command line");
    let listener: std::os::unix::net::UnixListener =
        std::os::unix::net::UnixListener::bind_addr(&the_address_of(&name))
            .expect("the address is free");
    std::thread::spawn(|| {
        std::thread::sleep(A_SERVER_ENDS_ITSELF_AFTER);
        std::process::exit(1);
    });
    for connection in listener.incoming() {
        let mut said: Vec<u8> = Vec::new();
        let _read: usize = connection
            .expect("a connection")
            .read_to_end(&mut said)
            .expect("what the connection said");
        if said == THE_WORD_THAT_ENDS_THE_SERVER {
            return;
        }
    }
}

/// What:
///  The client of a server that answers once a connection is accepted,
///  with nothing to end:
///  this is all such a caller writes.
/// Why:
///  It is the plain caller the call has to serve,
///  and it asks exactly one question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SocketClient implements ServerTheCallerKnows {
///   answers() { return connects(this.address); }
///   endTheServerThatNeverAnswered() {}
/// }
/// ```
#[cfg(target_os = "linux")]
struct SocketClient {
    address: std::os::unix::net::SocketAddr,
}

#[cfg(target_os = "linux")]
impl ServerTheCallerKnows for SocketClient {
    fn answers(&self) -> bool {
        return std::os::unix::net::UnixStream::connect_addr(&self.address).is_ok();
    }

    /// Nothing to end:
    /// a server that does not answer is left to the plain start,
    /// whose second server cannot take the address.
    fn end_the_server_that_never_answered(&self) {}
}

/// What:
///  A caller with no manager,
///  no marker and no note:
///  its server answers once a connection is accepted,
///  and there is nothing to end.
/// Why:
///  It is a plain caller of the call,
///  which has to be enough for a server that answers once a connection is accepted.
#[cfg(target_os = "linux")]
#[test]
fn a_server_that_answers_once_a_connection_is_accepted_needs_that_one_question_and_no_ending() {
    use std::io::Write as _;
    use std::os::unix::net::UnixStream;
    let root: PathBuf = folder("socket");
    let name: String = format!("{SERVER_NAME_PREFIX}{}", std::process::id());
    let address: std::os::unix::net::SocketAddr = the_address_of(&name);
    // The server program is this test binary running the server's test, which libtest names without the crate's own
    // first segment.
    let module: &str = module_path!()
        .split_once("::")
        .map_or("", |(_crate_name, rest)| return rest);
    let exact_test: String = format!("{module}::the_server_of_the_control");
    let words: [&str; 1] = [name.as_str()];
    let command: std::process::Command = command_of(ChildTest {
        exact_test: exact_test.as_str(),
        ignored: true,
        arguments_before_the_test_name: &words,
        ..ChildTest::default()
    });
    let server: BackgroundServer = BackgroundServer {
        program: PathBuf::from(command.get_program()),
        arguments: command.get_args().map(OsStr::to_os_string).collect(),
        log: root.join("socket.log"),
        manager: None,
    };

    let client: SocketClient = SocketClient {
        address: the_address_of(&name),
    };

    let came_to: HowTheWaitEnded =
        start_and_wait_until_it_answers(&server, LONG_ENOUGH_FOR_AN_ANSWER, &client)
            .expect("the server is started");

    assert_eq!(
        came_to,
        HowTheWaitEnded::Answered,
        "the server's log: {}",
        std::fs::read_to_string(server.log.as_path()).unwrap_or_default()
    );
    UnixStream::connect_addr(&address)
        .expect("the server listens")
        .write_all(THE_WORD_THAT_ENDS_THE_SERVER)
        .expect("the word is said");
    assert!(
        wait_until(&|| return UnixStream::connect_addr(&address).is_err()),
        "the server ends when it is told to"
    );
}

//endregion The socket caller
