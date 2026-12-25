//! What:
//!  Times one whole answer from the C library,
//!  from `fs_id_start` to the text `fs_id_take` gives,
//!  against a program that does nothing,
//!  in turns of the processor time of this process and its waited-for children.
//! Why:
//!  A program in another language waits for that answer,
//!  which starts a thread and one program of the operating system;
//!  the ratio against `true` says how much processor time one answer costs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // speed.unit.test.ts
//! ```

// What:     `#![cfg(target_os = "linux")]` keeps this file out of other systems' tests,
//           because it reads `/proc/self/stat` and uses a stand-in `findmnt`.
// Why:      The measured answer and the stand-in are Linux's.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') return;
// ```
#![cfg(target_os = "linux")]

/// Import the shared answer helper from the ordinary controls.
/// What:
///     `answer_for` starts the work on one path and asks until the answer comes.
/// Why:
///     The speed test times the same C calls the ordinary controls use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerFor } from './lib_tests.ts';
/// ```
use super::tests::answer_for;
/// Import the comparison of two programs that take turns.
/// What:
///     `compare_two_programs` holds one side against a control that runs twice each round
///     and judges their ratio,
///     `Rounds` gives the round counts,
///     `Side` names the side a turn is for,
///     and `TimeASide` is the one method a turn answers.
/// Why:
///     A busy computer slows both sides,
/// so the ratio says what the answer costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};
/// Import what the subject is held to.
/// What:
///     `Bounds` holds the figure compared,
/// the most times allowed and the control's allowed spread,
///     and `Figure` picks the fastest or the middle turn.
/// Why:
///     The limits of this test are its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds, Figure } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};
/// Import the text type the C library takes.
/// What:
///     `CString` owns bytes ending in a zero byte for C,
///     and `OsString` owns an operating-system variable value that may not be Unicode.
/// Why:
///     The fixture path goes to `fs_id_start`,
/// and the old environment values are put back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings are plain values.
/// ```
use std::ffi::{
    CString,
    OsString,
};
/// Import the file system calls and permissions.
/// What:
///     `fs` makes the fixture's folders and files,
///     and `PermissionsExt` sets the stand-in `findmnt` executable.
/// Why:
///     The stand-in must be runnable by the operating system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed and owned path types.
/// What:
///     `Path` views a path someone else owns and `PathBuf` owns its text.
/// Why:
///     The fixture owns its folder paths for the whole test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: paths are strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the program starter and the null standard streams.
/// What:
///     `Command` starts the control program and `Stdio::null` throws its streams away.
/// Why:
///     The control is `/usr/bin/true`,
/// which does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Stdio,
};
/// Import a length of time.
/// What:
///     `Duration` is an amount of time with its unit in the type.
/// Why:
///     The comparison asks a turn for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     The program that does nothing,
///     which the answer is compared with.
/// Why:
///     A start that does no work is the baseline every turn is measured against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRUE_PROGRAM = '/usr/bin/true';
/// ```
const TRUE_PROGRAM: &str = "/usr/bin/true";
/// What:
///     The body of the stand-in `findmnt`:
///     a shell script that ends with status 1 and prints nothing.
/// Why:
///     The fixture's answer then takes its runtime-number path on every machine,
///     independent of the computer's real mounts;
///     this is a stand-in,
///     not a capture of any program's output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAND_IN_FINDMNT = '#!/bin/sh\nexit 1\n';
/// ```
const STAND_IN_FINDMNT: &str = "#!/bin/sh\nexit 1\n";
/// What:
///     Counted rounds of each side before the first verdict.
///     `usize` is the whole number type for counts (its siblings are `u32` and `u64`).
/// Why:
///     Thirty turns settle the fastest turn of a small answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TURNS = 30;
/// ```
const TURNS: usize = 30;
/// What:
///     Counted rounds of each side before a failing verdict.
/// Why:
///     One busy moment costs more turns and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TURNS_AT_MOST = 90;
/// ```
const TURNS_AT_MOST: usize = 90;
/// What:
///     How far the two arms of `true` may differ before the run says nothing.
/// Why:
///     This placeholder is replaced after five measured runs on unchanged code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SPREAD_OF_TRUE = 10.0;
/// ```
const MOST_SPREAD_OF_TRUE: f64 = 10.0;
/// What:
///     Most processor time one answer may take,
///     as a multiple of what `true` takes.
/// Why:
///     This placeholder is replaced after five measured runs on unchanged code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_DOING_NOTHING = 100000.0;
/// ```
const MOST_TIMES_DOING_NOTHING: f64 = 100_000.0;
/// What:
///     The clock ticks Linux counts in one second for the per-process counters in `/proc/self/stat`.
/// Why:
///     Those counters are whole clock ticks;
///     this converts them to a `Duration`
///     and is the usual 100 ticks per second Linux keeps on these processors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLIS_PER_CLOCK_TICK = 10;
/// ```
const MILLIS_PER_CLOCK_TICK: u64 = 10;
/// What:
///     A counter that gives each fixture folder in this process a name of its own.
/// Why:
///     A killed earlier run could have left a folder behind,
///     and no fixture may share one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextFixture = 0;
/// ```
static NEXT_FIXTURE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// What:
///     A fixture of the test's own:
///     its folder,
///     the asked path and the environment it replaced.
/// Why:
///     The answer reads a made-up file,
///     runs a stand-in `findmnt` from its own search path,
///     and gives the environment back when the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { folder: string; path: CString; previousPath?: string; previousHome?: string }
/// ```
struct Fixture {
    /// The folder everything of this test lies in.
    folder: PathBuf,
    /// The path asked about,
    /// as C text.
    path: CString,
    /// The search path this process had before the test.
    previous_path: Option<OsString>,
    /// The home this process had before the test.
    previous_home: Option<OsString>,
}

/// Making and restoring the fixture.
impl Fixture {
    /// What:
    ///     Makes a folder under Cargo's test scratch folder with a file to ask about,
    ///     a stand-in `findmnt` first on this process's search path and a throwaway home,
    ///     and keeps the old values to put back.
    /// Why:
    ///     The answer touches no real home or installed program of this account.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newFixture(): Fixture
    /// ```
    fn new() -> Fixture {
        // `NEXT_FIXTURE.fetch_add(1, ..)` takes a new number in this process.
        let number: usize = NEXT_FIXTURE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        // `format!` builds the unique folder name from this process's number and the counter.
        let name: String = format!("fs-id-c-library-speed-{}-{number}", std::process::id());
        // The parent of the new fixture folder lies under this package's build folder, never under `/tmp`.
        let test_folders: PathBuf =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-folders");
        // `fs::create_dir_all` makes that parent and any missing part of it.
        fs::create_dir_all(test_folders.as_path()).expect("make the test folders root");
        // The new fixture folder lies under that parent.
        let folder: PathBuf = test_folders.join(name);
        // `fs::create_dir_all` makes the new fixture folder.
        fs::create_dir_all(folder.as_path()).expect("make the fixture folder");
        // The folder that holds the stand-in `findmnt`.
        let bin: PathBuf = folder.join("bin");
        // The home folder this test hands the process.
        let home: PathBuf = folder.join("home");
        // The folder holding the made-up file asked about.
        let work: PathBuf = folder.join("work");
        for directory in [&bin, &home, &work] {
            fs::create_dir_all(directory.as_path()).expect("make a fixture folder");
        }
        // The made-up file the answer is asked about.
        let asked: PathBuf = work.join("asked");
        // `fs::write` creates the file with fixed contents.
        fs::write(asked.as_path(), b"asked\n").expect("write the asked file");
        // The stand-in program's path.
        let findmnt: PathBuf = bin.join("findmnt");
        // `fs::write` writes the shell script the operating system will run.
        fs::write(findmnt.as_path(), STAND_IN_FINDMNT.as_bytes()).expect("write the stand-in");
        // `fs::metadata` reads the file's permissions.
        let mut permissions: fs::Permissions = fs::metadata(findmnt.as_path())
            .expect("read the stand-in's permissions")
            .permissions();
        // `set_mode(0o755)` makes the stand-in runnable by its owner and others.
        permissions.set_mode(0o755);
        // `fs::set_permissions` writes the mode back.
        fs::set_permissions(findmnt.as_path(), permissions).expect("make the stand-in runnable");
        // The old search path is saved so the test can put it back.
        let previous_path: Option<OsString> = std::env::var_os("PATH");
        // The old home is saved too.
        let previous_home: Option<OsString> = std::env::var_os("HOME");
        // The searched folders start with the fixture's stand-in folder.
        let mut folders: Vec<PathBuf> = vec![bin];
        // The inherited folders stay behind it so shells and other tools are still found.
        folders.extend(std::env::split_paths(
            previous_path.clone().unwrap_or_default().as_os_str(),
        ));
        // `join_paths` writes the list as one search path.
        let search_path: OsString = std::env::join_paths(folders).expect("join the search path");
        // SAFETY: nextest runs this test in a process of its own, so no other test reads these variables.
        unsafe {
            std::env::set_var("PATH", search_path);
            std::env::set_var("HOME", home.as_os_str());
        }
        // The asked path as text, then as C text ending in a zero byte.
        let path_text: &str = asked.to_str().expect("the fixture path is UTF-8");
        let path: CString = super::c_text(path_text);
        return Fixture {
            folder,
            path,
            previous_path,
            previous_home,
        };
    }
}

/// Restoring the process environment and removing the fixture.
impl Drop for Fixture {
    /// What:
    ///     Puts the old search path and home back and removes the fixture folder.
    /// Why:
    ///     No later code in this process may see the fixture's stand-in or its home.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dispose(): void
    /// ```
    fn drop(&mut self) {
        // SAFETY: nextest runs this test in a process of its own, so no other test reads these variables.
        unsafe {
            match self.previous_path.as_ref() {
                Some(value) => std::env::set_var("PATH", value),
                None => std::env::remove_var("PATH"),
            }
            match self.previous_home.as_ref() {
                Some(value) => std::env::set_var("HOME", value),
                None => std::env::remove_var("HOME"),
            }
        }
        // `remove_dir_all` deletes the fixture folder and everything under it.
        let _ = fs::remove_dir_all(self.folder.as_path());
    }
}

/// What:
///     Reads the processor ticks this process and its waited-for children have used.
///     `u64` is a wide unsigned whole number;
///     its siblings `u32` and `usize` may be narrower.
/// Why:
///     The same counter covers the answer's thread and the `findmnt` it waited for,
///     and a spawned `true` for the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTicks(): number
/// ```
fn processor_ticks() -> u64 {
    // `format!` builds this process's statistics path.
    let path: String = format!("/proc/{}/stat", std::process::id());
    // `fs::read_to_string` reads the one line of process statistics.
    let text: String = fs::read_to_string(path.as_str()).expect("read /proc/self/stat");
    // What:     `rsplit_once(')')` cuts after the program's parenthesized name,
    //           which itself may hold spaces or parentheses, and keeps the remaining fields.
    // Why:      Splitting from the right avoids being misled by a name with spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = text.slice(text.lastIndexOf(')') + 1).trim();
    // ```
    let (_, rest): (&str, &str) = text.rsplit_once(')').expect("the statistics hold a name");
    // `split_whitespace().collect()` lists the remaining fields as borrowed words.
    let fields: Vec<&str> = rest.split_whitespace().collect();
    // The user time is field 14, the eleventh after the closing parenthesis.
    let user: u64 = fields[11].parse().expect("user ticks are a number");
    // The system time is field 15.
    let system: u64 = fields[12].parse().expect("system ticks are a number");
    // The waited-for children's user time is field 16.
    let children_user: u64 = fields[13]
        .parse()
        .expect("children's user ticks are a number");
    // The waited-for children's system time is field 17.
    let children_system: u64 = fields[14]
        .parse()
        .expect("children's system ticks are a number");
    return user + system + children_user + children_system;
}

/// What:
///     Turns a tick count difference into a `Duration` so the comparison can take it.
/// Why:
///     The comparison stores times as `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ticksToDuration(ticks: number): number
/// ```
fn ticks_to_duration(ticks: u64) -> Duration {
    return Duration::from_millis(ticks.saturating_mul(MILLIS_PER_CLOCK_TICK));
}

/// What:
///     The two sides that take turns:
///     one whole answer on a fixture path and `/usr/bin/true`.
/// Why:
///     Both are timed by the same process-and-children counter,
///     so their ratio says what the answer costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnAnswerAndTrue = { fixture: Fixture };
/// ```
struct AnAnswerAndTrue {
    /// The fixture whose path is asked about and whose stand-in runs.
    fixture: Fixture,
}

/// One turn of either side.
impl TimeASide for AnAnswerAndTrue {
    /// What:
    ///     Runs one answer or the do-nothing program and answers the ticks used,
    ///     as a `Duration`.
    /// Why:
    ///     The comparison asks for a turn until its verdict is made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side: Side): Duration
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // The counter before the work.
        let before: u64 = processor_ticks();
        if side == Side::Subject {
            // `answer_for` runs `fs_id_start` and asks `fs_id_take` until the text arrives.
            let answer: String = answer_for(self.fixture.path.as_c_str());
            // The stand-in makes the answer take its runtime-number path with its reason.
            assert!(
                answer.starts_with("runtime\n"),
                "the fixture answer was not a runtime identity: {answer}"
            );
        } else {
            // What:     `Command::new` starts the do-nothing program with its streams discarded.
            // Why:      It pays a process start and no work.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // spawnSync('/usr/bin/true', [], { stdio: 'ignore' });
            // ```
            let status: std::process::ExitStatus = Command::new(TRUE_PROGRAM)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .expect("start /usr/bin/true");
            // `assert!` stops the test if the control failed.
            assert!(status.success(), "true ended with {status}");
        }
        // The counter after the work; their difference is this turn's work.
        let after: u64 = processor_ticks();
        return ticks_to_duration(after.saturating_sub(before));
    }
}

/// What:
///     `#[test]` registers this function as a test;
///     it fails when one answer takes more processor time than the bound allows beside `true`.
/// Why:
///     A slower answer is a slower file operation for the program that called the C library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one answer costs little beside a program that does nothing', () => {});
/// ```
#[test]
fn one_answer_costs_little_beside_a_program_that_does_nothing() {
    // The fixture makes the path, stand-in and throwaway home.
    let fixture: Fixture = Fixture::new();
    // One ordinary answer proves the C calls do their work before timing.
    let once: String = answer_for(fixture.path.as_c_str());
    // `assert!` fails unless the fixture took its runtime path.
    assert!(
        once.starts_with("runtime\n"),
        "the fixture answer was not a runtime identity: {once}"
    );
    // The comparison's value owns the fixture for every turn.
    let mut programs: AnAnswerAndTrue = AnAnswerAndTrue {
        fixture,
    };
    // `compare_two_programs` takes turns and `.expect_within` prints the numbers and stops on failure.
    compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: 1,
            at_least: TURNS,
            at_most: TURNS_AT_MOST,
        },
        Bounds {
            figure: Figure::Fastest,
            most_times: MOST_TIMES_DOING_NOTHING,
            most_control_spread: MOST_SPREAD_OF_TRUE,
        },
    )
    .expect_within(
        "speed: one fs-id C answer against true, processor time of this process and its children",
    );
}
