//! What:
//!  Counts what one start of a server asks of the drive and what it starts,
//!  for the plain start and for the start through a stand-in service manager,
//!  and checks that waiting for a late server asks only once each poll interval.
//! Why:
//!  A server is started before the command that needs it can answer,
//!  and a fast drive hides a read of the log or a listing of the folder,
//!  so the work is counted and never timed.
//!  The log may hold many lines and the folder many files:
//!  a start that reads either would grow with what lies around it,
//!  so the same start is counted in a small and a large fixture and the counts are compared.
//!  The stand-in manager and the count program are the repository's own;
//!  no control starts the user manager of the computer that runs it.

// What:
//  `#![cfg(target_os = "linux")]` keeps this file out of every other system's tests.
// Why:
//  the counter runs `strace`, which is Linux's.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') return;
// ```
#![cfg(target_os = "linux")]

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the lookup of `node` on the test process's search path.
/// What:
///  `program_on_path` returns the executable `node` that the counter runs under.
/// Why:
///  the count program is TypeScript and reads the tests' fixtures from its arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programOnPath } from 'monochromatic-empty-home';
/// ```
use monochromatic_empty_home::program_on_path;

/// Import the fixture folder and the executable stand-in writer.
/// What:
///  `fixture` makes one disposable folder of this test's own,
///  and `executable` writes a program file that can be started.
/// Why:
///  each count writes its log and manager in a folder of its own,
///  and the manager stand-in must be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './disposable_test_folders.js';
/// import { executable } from './fixture_executable.js';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// Import the plain start and its argument helpers.
/// What:
///  `BackgroundServer` is the program,
/// words,
/// log and manager a start is handed,
///  `start_as_a_process_of_its_own` starts a program detached in a session of its own,
///  and `text_argument` makes one word of its argument list.
/// Why:
///  the plain route is the start without a manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BackgroundServer, startAsAProcessOfItsOwn, textArgument } from '../src/server-start-as-a-process-of-its-own.ts';
/// ```
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::{
    BackgroundServer,
    start_as_a_process_of_its_own,
    text_argument,
};

/// Import the call that starts a server and waits until it answers.
/// What:
///  `start_and_wait_until_it_answers` runs the plain start or the manager's,
///  `HowTheWaitEnded` says how the wait ended,
///  `ServerTheCallerKnows` is the caller's two questions,
///  and `ANSWER_POLL` is how often the wait asks.
/// Why:
///  the wait of a late server is what the wait control measures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAndWaitUntilItAnswers, HowTheWaitEnded, type ServerTheCallerKnows, ANSWER_POLL } from '../src/server-start-that-waits-until-the-server-answers.ts';
/// ```
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_that_waits_until_the_server_answers::{
    ANSWER_POLL,
    HowTheWaitEnded,
    ServerTheCallerKnows,
    start_and_wait_until_it_answers,
};

/// Import the manager probe and the start through the manager.
/// What:
///  `manager_that_answers` asks the named stand-in once with the probe,
///  and `start_through_the_manager` starts the server through it.
/// Why:
///  the manager route is these two calls in the order a caller makes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { managerThatAnswers, startThroughTheManager } from '../src/server-start-through-the-service-manager.ts';
/// ```
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_through_the_service_manager::{
    manager_that_answers,
    start_through_the_manager,
};

/// Import the question of whether a process number still names a live process.
/// What:
///  `signal_probe` sends signal zero and answers whether the kernel knows the number.
/// Why:
///  the counted start must have finished its started process before the helper exits,
///  and the probe asks that without touching the disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signalProbe } from 'monochromatic-starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::signal_probe;

/// Import the shared counter cell and the maps of counts.
/// What:
///  `Cell` changes through a shared reference,
///  and `BTreeMap` keeps each kind of counted work by name.
/// Why:
///  the late caller shares its look count with the test,
///  and the counts are compared kind by kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeMap } from 'std/collections';
/// ```
use std::cell::Cell;
use std::collections::BTreeMap;
/// Import the file system calls that build the fixtures.
/// What:
///  `std::fs` writes the log,
/// manager and crowded files,
///  and `canonicalize` resolves the fixture folder.
/// Why:
///  the counter names paths as the kernel does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// Import the borrowed and owned path types.
/// What:
///  `Path` borrows a file path and `PathBuf` owns one;
///  their sibling `String` cannot hold a path that is not UTF-8.
/// Why:
///  fixture paths are handed to the counter and the helper test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process builder and its captured output.
/// What:
///  `Command` configures the counter,
///  and `Output` holds its streams and status.
/// Why:
///  the test runs the counter as a child and reads its counts from standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// Import the clock readings and spans.
/// What:
///  `Duration` is a span of time,
///  `Instant` is a moment on a clock that only moves forward.
/// Why:
///  the late wait and the bounded wait for a started process use both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now(), performance.now(), and number of milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// The path of the repository's counter program.
/// What:
///  `COUNTER` is `count-disk-work-for-a-test-in-another-language.ts`,
///  built from this crate's folder with `concat!` and `env!`.
/// Why:
///  a Rust test cannot import the TypeScript counter,
///  so it runs it from its source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTER = `${thisCrate}/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts`;
/// ```
const COUNTER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
);

/// The test name of the helper that performs one counted start.
/// What:
///  `HELPER_TEST_NAME` is the ignored test function this file starts under the counter.
/// Why:
///  the counter needs a program that calls the library and exits,
///  and this test binary is that program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_TEST_NAME = 'the_start_of_the_control';
/// ```
const HELPER_TEST_NAME: &str = "the_start_of_the_control";

/// The environment variable that tells the helper which route to take.
/// What:
///  `SCENARIO_VARIABLE` names the variable with `plain` or `through the manager`.
/// Why:
///  the counter runs the helper once per route without a different binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCENARIO_VARIABLE = 'SERVER_LIFE_SPEED_SCENARIO';
/// ```
const SCENARIO_VARIABLE: &str = "SERVER_LIFE_SPEED_SCENARIO";

/// The environment variable that names the helper's log file.
/// What:
///  `LOG_VARIABLE` holds the path the server writes its output to.
/// Why:
///  the helper's log sits in the fixture folder the counter watches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOG_VARIABLE = 'SERVER_LIFE_SPEED_LOG';
/// ```
const LOG_VARIABLE: &str = "SERVER_LIFE_SPEED_LOG";

/// The environment variable that names the helper's stand-in manager.
/// What:
///  `MANAGER_VARIABLE` holds the stand-in manager's path.
/// Why:
///  the manager route starts the manager the fixture wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANAGER_VARIABLE = 'SERVER_LIFE_SPEED_MANAGER';
/// ```
const MANAGER_VARIABLE: &str = "SERVER_LIFE_SPEED_MANAGER";

/// The name of the plain route in the helper's environment.
/// What:
///  `SCENARIO_PLAIN` selects `start_as_a_process_of_its_own`.
/// Why:
///  one scenario string names one start a person or command waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCENARIO_PLAIN = 'plain';
/// ```
const SCENARIO_PLAIN: &str = "plain";

/// The name of the manager route in the helper's environment.
/// What:
///  `SCENARIO_THROUGH_MANAGER` selects the probe and the manager's start.
/// Why:
///  the manager route is the other way this package starts a server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCENARIO_THROUGH_MANAGER = 'through the manager';
/// ```
const SCENARIO_THROUGH_MANAGER: &str = "through the manager";

/// The program the helper starts as the server.
/// What:
///  `SERVER_PROGRAM` is the system's `true`,
/// which exits at once and needs no port.
/// Why:
///  the count measures the package's start,
/// and a server that exits keeps no process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_PROGRAM = '/bin/true';
/// ```
const SERVER_PROGRAM: &str = "/bin/true";

/// The basename the counter sees for the server program.
/// What:
///  `SERVER_PROGRAM_BASENAME` is the last part of `SERVER_PROGRAM`,
///  which the counter matches when `--starts` names it.
/// Why:
///  a program start is matched by its file name so a fixture folder's full path is not repeated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_PROGRAM_BASENAME = 'true';
/// ```
const SERVER_PROGRAM_BASENAME: &str = "true";

/// The one word the helper gives the server program.
/// What:
///  `SERVER_ARGUMENT` makes the actual manager start have one more word than the probe has.
/// Why:
///  the stand-in manager tells the probe from the real start by the number of its arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_ARGUMENT = 'a-word';
/// ```
const SERVER_ARGUMENT: &str = "a-word";

/// The file name of the stand-in manager in a fixture.
/// What:
///  `MANAGER_PROGRAM_FILE` is `manager`,
/// and the same name is what the counter expects.
/// Why:
///  the manager path is a folder entry and its basename is the program the counter lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANAGER_PROGRAM_FILE = 'manager';
/// ```
const MANAGER_PROGRAM_FILE: &str = "manager";

/// How many words the package puts before the server program in a manager start.
/// What:
///  `MANAGER_WORDS_BEFORE_THE_PROGRAM` is the count of `--user`,
/// `--scope`,
/// `--quiet` and `--`.
/// Why:
///  the stand-in manager shifts those words away before it runs the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANAGER_WORDS_BEFORE_THE_PROGRAM = 4;
/// ```
const MANAGER_WORDS_BEFORE_THE_PROGRAM: usize = 4;

/// How many words the probe gives the stand-in manager.
/// What:
///  `MANAGER_PROBE_ARGUMENTS` is the package's leading words plus the probe's `/bin/true`.
/// Why:
///  the stand-in exits successfully for the probe and passes a real start on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANAGER_PROBE_ARGUMENTS = MANAGER_WORDS_BEFORE_THE_PROGRAM + 1;
/// ```
const MANAGER_PROBE_ARGUMENTS: usize = MANAGER_WORDS_BEFORE_THE_PROGRAM + 1;

/// The programs and their order that one plain start must launch.
/// What:
///  `PLAIN_STARTS` is the server program once.
/// Why:
///  a start that launches any other program or starts it twice is over its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAIN_STARTS = [SERVER_PROGRAM_BASENAME];
/// ```
const PLAIN_STARTS: [&str; 1] = [SERVER_PROGRAM_BASENAME];

/// The programs and their order that one manager start must launch.
/// What:
///  `MANAGER_STARTS` is the stand-in manager for the probe,
///  the stand-in manager for the start,
///  and the server program the stand-in manager hands over to.
/// Why:
///  the probe and the scope start are two starts of the manager's client,
///  and the manager's own hand-over is the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANAGER_STARTS = [MANAGER_PROGRAM_FILE, MANAGER_PROGRAM_FILE, SERVER_PROGRAM_BASENAME];
/// ```
const MANAGER_STARTS: [&str; 3] = [
    MANAGER_PROGRAM_FILE,
    MANAGER_PROGRAM_FILE,
    SERVER_PROGRAM_BASENAME,
];

/// One line of the log the fixtures write.
/// What:
///  `LOG_LINE` is one text line a server might have written.
/// Why:
///  the large fixture repeats it many times so a whole read would carry many more bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOG_LINE = "a line of the server's log that a whole read would have to carry\n";
/// ```
const LOG_LINE: &str = "a line of the server's log that a whole read would have to carry\n";

/// How many lines the large fixture's log holds.
/// What:
///  `BIG_LOG_LINES` is the repeat count of `LOG_LINE`.
/// Why:
///  one whole read of the log would add a byte for every line,
///  so the large count would grow over the small one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BIG_LOG_LINES = 2_000;
/// ```
const BIG_LOG_LINES: usize = 2_000;

/// How many files the crowded fixture folder holds beside the log and manager.
/// What:
///  `FILES_BESIDE_A_START` is the number of files in the fixture's `crowd` folder.
/// Why:
///  a whole read or listing of the folder would touch each file,
///  and the names are long enough that a listing takes several calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILES_BESIDE_A_START = 512;
/// ```
const FILES_BESIDE_A_START: usize = 512;

/// The file name prefix and suffix of each file in the crowded folder.
/// What:
///  `CROWD_FILE_EDGE` adds the number between these two texts.
/// Why:
///  the long name makes a listing of many files need more than one record buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CROWD_FILE_EDGE = 'a-file-of-the-crowded-folder-with-a-long-enough-name-to-fill-a-listing-';
/// ```
const CROWD_FILE_EDGE: &str =
    "a-file-of-the-crowded-folder-with-a-long-enough-name-to-fill-a-listing-";

/// The longest the wait for a started process to leave the process table.
/// What:
///  `STARTED_PROCESS_ENDS_WITHIN` bounds the helper's wait for its server or manager.
/// Why:
///  a started process that never ends would otherwise hold the counted run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARTED_PROCESS_ENDS_WITHIN = 5_000;
/// ```
const STARTED_PROCESS_ENDS_WITHIN: Duration = Duration::from_secs(5);

/// How many polls pass before the late server answers in the wait control.
/// What:
///  `POLLS_BEFORE_READY` is the count of `ANSWER_POLL` intervals to wait.
/// Why:
///  the server answers only after more than a few poll intervals,
///  so a wait that returned at its first look would fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLLS_BEFORE_READY = 4;
/// ```
const POLLS_BEFORE_READY: u32 = 4;

/// The whole wait the late server's call is given.
/// What:
///  `A_WAIT_LONG_ENOUGH_FOR_A_LATE_SERVER` is far longer than the late answer.
/// Why:
///  a call that waits out its deadline instead of returning after the answer is told apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_WAIT_LONG_ENOUGH_FOR_A_LATE_SERVER = 10_000;
/// ```
const A_WAIT_LONG_ENOUGH_FOR_A_LATE_SERVER: Duration = Duration::from_secs(10);

/// How soon after the late server answers the wait must return.
/// What:
///  `SOON_AFTER_THE_ANSWER` is the generous bound on the time after the answer.
/// Why:
///  a loaded computer may delay one wake-up,
///  while a wait that slept until its ten-second deadline would take much longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOON_AFTER_THE_ANSWER = 1_000;
/// ```
const SOON_AFTER_THE_ANSWER: Duration = Duration::from_secs(1);

/// The long-lived program of the wait control.
/// What:
///  `SERVER_THAT_STAYS` is `sleep`,
/// which keeps the started server alive past the wait.
/// Why:
///  the wait sees a process that exists while the caller's answer arrives late.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_THAT_STAYS = '/bin/sleep';
/// ```
const SERVER_THAT_STAYS: &str = "/bin/sleep";

/// The seconds the wait control's server stays up.
/// What:
///  `SERVER_LIFE_SECONDS` is the one word given to `sleep`.
/// Why:
///  the server outlives the late answer and then ends on its own,
///  leaving nothing behind after the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_LIFE_SECONDS = '1';
/// ```
const SERVER_LIFE_SECONDS: &str = "1";

/// What:
///  The fixture folder of one counted shape:
///  its root,
///  the log file inside it,
///  and the stand-in manager program inside it.
/// Why:
///  the counter watches the root,
///  and the helper needs the two files' paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shape = { root: string; log: string; manager: string };
/// ```
struct Shape {
    /// The fixture folder the counter watches.
    root: PathBuf,
    /// The log file the server's output goes to.
    log: PathBuf,
    /// The executable stand-in manager program.
    manager: PathBuf,
}

/// What:
///  Writes the stand-in manager script.
/// Why:
///  the package's probe starts the manager with the probe's five words and the real start adds the server's own word,
///  so the stand-in exits successfully for the probe and execs the server for the real start.
///  It is a stand-in and says so:
///  no claim about a real manager rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const managerScript = () => `#!/bin/sh\nif [ "$#" -eq ${MANAGER_PROBE_ARGUMENTS} ]; then exit 0; fi\nshift ${MANAGER_WORDS_BEFORE_THE_PROGRAM}\nexec "$@"\n`;
/// ```
fn manager_script() -> String {
    return format!(
        "#!/bin/sh\nif [ \"$#\" -eq {MANAGER_PROBE_ARGUMENTS} ]; then exit 0; fi\nshift {MANAGER_WORDS_BEFORE_THE_PROGRAM}\nexec \"$@\"\n"
    );
}

/// What:
///  Builds one fixture shape under `parent` with a small or large log and folder.
/// Why:
///  the small and large shapes differ only in what lies around the start,
///  so equal counts prove the start reads none of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shapeOf(parent: string, name: string, big: boolean): Shape
/// ```
fn shape_of(
    parent: &Path,
    name: &str,
    big: bool,
) -> Shape {
    let root_path: PathBuf = parent.join(name);
    let crowd_path: PathBuf = root_path.join("crowd");
    fs::create_dir_all(crowd_path.as_path()).expect("the crowd folder is made");
    let log_path: PathBuf = root_path.join("server.log");
    let log_text: String = if big {
        LOG_LINE.repeat(BIG_LOG_LINES)
    } else {
        String::from(LOG_LINE)
    };
    fs::write(log_path.as_path(), log_text).expect("the log is written");
    let manager_path: PathBuf = root_path.join(MANAGER_PROGRAM_FILE);
    executable(manager_path.as_path(), manager_script().as_bytes());
    if big {
        for index in 0..FILES_BESIDE_A_START {
            let file_path: PathBuf = crowd_path.join(format!("{CROWD_FILE_EDGE}{index:04}"));
            fs::write(file_path.as_path(), "one file\n").expect("a crowded file is written");
        }
    }
    let canonical_root: PathBuf =
        fs::canonicalize(root_path.as_path()).expect("the fixture path resolves");
    return Shape {
        log: canonical_root.join("server.log"),
        manager: canonical_root.join(MANAGER_PROGRAM_FILE),
        root: canonical_root,
    };
}

/// What:
///  Quotes one text as a JSON string.
/// Why:
///  the counter reads its allowance as JSON and a fixture path must not break that object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const jsonQuoted = (text: string) => JSON.stringify(text);
/// ```
fn json_quoted(text: &str) -> String {
    let mut quoted: String = String::from("\"");
    for character in text.chars() {
        match character {
            '\\' => quoted.push_str("\\\\"),
            '"' => quoted.push_str("\\\""),
            other => quoted.push(other),
        }
    }
    quoted.push('"');
    return quoted;
}

/// What:
///  The allowance the counter needs for the stand-in manager run twice.
/// Why:
///  the probe and the scope start each open and read the manager script whole,
///  so its file is read once per manager start and no more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const managerAllowance = (manager: string) => JSON.stringify({ path: manager, opens: MANAGER_STARTS.length, bytesRead: managerScript().length * MANAGER_STARTS.length });
/// ```
fn manager_allowance(manager: &Path) -> String {
    let path_json: String = json_quoted(manager.to_string_lossy().as_ref());
    let starts: usize = MANAGER_STARTS.len();
    let bytes: usize = manager_script().len() * starts;
    return format!("{{\"path\":{path_json},\"opens\":{starts},\"bytesRead\":{bytes}}}");
}

/// What:
///  Reads the counted work by kind from the counter's standard error.
/// Why:
///  the counter prints one line per path and the kinds it saw on that path;
///  summing each kind lets the small and large shapes be compared even though their paths differ.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function totalsOf(stderr: string): Record<string, number>
/// ```
fn totals_of(stderr: &str) -> BTreeMap<String, i64> {
    let mut totals: BTreeMap<String, i64> = BTreeMap::new();
    for line in stderr.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.starts_with('/') {
            continue;
        }
        let Some((_path, listed)) = trimmed.split_once(": ") else {
            continue;
        };
        for pair in listed.split(", ") {
            let Some((kind, number)) = pair.split_once(' ') else {
                continue;
            };
            let Ok(value) = number.parse::<i64>() else {
                continue;
            };
            let total: &mut i64 = totals.entry(String::from(kind)).or_insert(0);
            *total += value;
        }
    }
    return totals;
}

/// What:
///  Runs the counter around one helper start and answers the counted work by kind.
/// Why:
///  the counter fails the test itself when the log is not opened,
///  when a program other than the expected ones starts,
///  or when a file is worked on more than reading it once needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countOneStart(shape: Shape, scenario: string): Record<string, number>
/// ```
fn count_one_start(
    shape: &Shape,
    scenario: &str,
) -> BTreeMap<String, i64> {
    let expected_starts: &[&str] = if scenario == SCENARIO_PLAIN {
        &PLAIN_STARTS
    } else {
        &MANAGER_STARTS
    };
    let mut command: Command = Command::new(program_on_path("node"));
    command
        .arg(COUNTER)
        .args(["--what", scenario, "--folder"])
        .arg(shape.root.as_path())
        .arg("--must-open")
        .arg(shape.log.as_path());
    for name in expected_starts {
        command.args(["--starts", name]);
    }
    if scenario == SCENARIO_THROUGH_MANAGER {
        command
            .arg("--allow")
            .arg(manager_allowance(shape.manager.as_path()));
    }
    command
        .arg("--")
        .arg(std::env::current_exe().expect("this test binary has a path"))
        .args(["--exact", HELPER_TEST_NAME, "--ignored", "--test-threads=1"])
        .env(SCENARIO_VARIABLE, scenario)
        .env(LOG_VARIABLE, shape.log.as_path())
        .env(MANAGER_VARIABLE, shape.manager.as_path());
    let output: Output = command.output().expect("the counter starts");
    let stderr = String::from_utf8_lossy(output.stderr.as_slice());
    assert!(
        output.status.success(),
        "the count for {scenario} failed:\n{stderr}"
    );
    return totals_of(stderr.as_ref());
}

/// What:
///  Waits,
///  bounded,
///  until the process number is no longer in the process table.
/// Why:
///  the counted manager's real start passes the word to the server through `exec`,
///  and the helper must let that happen before the counted command ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitUntilGone(pid: number) { while (isAlive(pid)) sleep(1); }
/// ```
// Gotcha: `unwrap_or(true)` treats a refused probe as "still there" and drops its error.
fn wait_until_gone(pid: i32) {
    let deadline: Instant = Instant::now() + STARTED_PROCESS_ENDS_WITHIN;
    while signal_probe(i64::from(pid)).unwrap_or(true) {
        assert!(
            Instant::now() < deadline,
            "the started process {pid} did not end within {STARTED_PROCESS_ENDS_WITHIN:?}"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// What:
///  The helper the counter starts:
///  it makes one start and waits for the started process to leave.
/// Why:
///  the counter needs a program that uses this package and exits,
///  and a test of this binary is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theStartOfTheControl() { const server = backgroundServerFromEnv(); if (plain) start(server) else managerStart(server); }
/// ```
#[test]
#[ignore = "the counted start, started by the count control"]
fn the_start_of_the_control() {
    let scenario: String =
        std::env::var(SCENARIO_VARIABLE).expect("the helper is given its scenario");
    let log_path: PathBuf =
        PathBuf::from(std::env::var_os(LOG_VARIABLE).expect("the helper is given its log"));
    let manager_path: PathBuf =
        PathBuf::from(std::env::var_os(MANAGER_VARIABLE).expect("the helper is given its manager"));
    let manager: Option<PathBuf> = if scenario == SCENARIO_THROUGH_MANAGER {
        Some(manager_path)
    } else {
        None
    };
    let server: BackgroundServer = BackgroundServer {
        program: PathBuf::from(SERVER_PROGRAM),
        arguments: vec![text_argument(SERVER_ARGUMENT)],
        log: log_path,
        manager,
    };
    let started: i32 = if scenario == SCENARIO_PLAIN {
        start_as_a_process_of_its_own(&server)
            .expect("the plain start happens")
            .expect("the plain start reports a process number")
    } else {
        let chosen_manager: &Path =
            manager_that_answers(&server).expect("the stand-in manager answers the probe");
        start_through_the_manager(chosen_manager, &server)
            .expect("the manager start happens")
            .expect("the manager start reports a process number")
    };
    wait_until_gone(started);
}

/// What:
///  One start of a server does the same counted work whether the log is large and the folder crowded or not.
/// Why:
///  a start that read the log or listed or read the folder would spend more time as those grow,
///  and the counter also refuses a start that opens a file twice or launches an unexpected program.
#[test]
fn one_start_does_the_same_work_however_large_the_log_and_folder_are() {
    let parent: PathBuf = fixture("server-life-speed");
    fs::create_dir_all(parent.as_path()).expect("the fixture parent exists");
    let small: Shape = shape_of(parent.as_path(), "small", false);
    let large: Shape = shape_of(parent.as_path(), "large", true);
    for scenario in [SCENARIO_PLAIN, SCENARIO_THROUGH_MANAGER] {
        let small_counts: BTreeMap<String, i64> = count_one_start(&small, scenario);
        let large_counts: BTreeMap<String, i64> = count_one_start(&large, scenario);
        assert_eq!(
            large_counts, small_counts,
            "the count for {scenario} grew with the log or the folder"
        );
    }
}

/// What:
///  The caller of the late-server wait control:
///  it answers yes only after a fixed time from its first look,
///  and counts its looks.
/// Why:
///  the wait control needs a server that is ready late and a count of how often it asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LateAnswers implements ServerTheCallerKnows { answers() { this.looks++; return now >= this.firstLook + this.late; } endTheServerThatNeverAnswered() {} }
/// ```
struct LateAnswers {
    /// How long after the first look the server becomes ready.
    late: Duration,
    /// The moment of the first look,
    /// recorded when it happens.
    first_look: Cell<Option<Instant>>,
    /// How many times the wait asked.
    looks: Cell<usize>,
}

impl ServerTheCallerKnows for LateAnswers {
    fn answers(&self) -> bool {
        let now: Instant = Instant::now();
        let looked: usize = self.looks.get() + 1;
        self.looks.set(looked);
        let first: Instant = match self.first_look.get() {
            Some(at) => at,
            None => {
                self.first_look.set(Some(now));
                now
            }
        };
        return now >= first + self.late;
    }

    fn end_the_server_that_never_answered(&self) {
        panic!("a plain start's server is never ended");
    }
}

/// What:
///  Waiting for a server that answers late returns soon after and asks no more often than each poll interval.
/// Why:
///  a wait that spun would take a processor from the server as it starts,
///  and one that slept until its whole deadline would make every command wait too long.
#[test]
fn a_late_server_is_answered_soon_after_and_not_asked_again_and_again() {
    let root: PathBuf = fixture("server-life-late-answer");
    let server: BackgroundServer = BackgroundServer {
        program: PathBuf::from(SERVER_THAT_STAYS),
        arguments: vec![text_argument(SERVER_LIFE_SECONDS)],
        log: root.join("server.log"),
        manager: None,
    };
    let late: Duration = ANSWER_POLL * POLLS_BEFORE_READY;
    let caller: LateAnswers = LateAnswers {
        late,
        first_look: Cell::new(None),
        looks: Cell::new(0),
    };
    let ended: HowTheWaitEnded =
        start_and_wait_until_it_answers(&server, A_WAIT_LONG_ENOUGH_FOR_A_LATE_SERVER, &caller)
            .expect("the plain start happens");
    let first: Instant = caller
        .first_look
        .get()
        .expect("the wait asked at least once");
    let after_ready: Duration = (first + late).elapsed();
    assert_eq!(ended, HowTheWaitEnded::Answered);
    assert!(
        after_ready < SOON_AFTER_THE_ANSWER,
        "the wait returned {after_ready:?} after the server answered"
    );
    let looked: usize = caller.looks.get();
    let waited: Duration = late + after_ready;
    let most_looks: u128 = waited.as_millis() / ANSWER_POLL.as_millis() + 2;
    assert!(
        u128::try_from(looked).expect("a look count") <= most_looks,
        "the wait asked {looked} times in {waited:?}, more often than each {ANSWER_POLL:?}"
    );
}
