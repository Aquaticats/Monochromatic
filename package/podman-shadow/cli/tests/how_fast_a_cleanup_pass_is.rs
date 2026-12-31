//! What:
//!  Times one dry-run pass of the built `podman-shadow` program's `lean` subcommand against a program that does nothing,
//!  in turns of the processor time it and its waited-for children used.
//!  The pass reads a fixture repository,
//!  a home and state folder of its own,
//!  and a stand-in `podman` first on the test's search path.
//! Why:
//!  A person and the hourly timer wait for that pass;
//!  the ratio against `true` says how much processor time one pass costs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-a-cleanup-pass-is.unit.test.ts
//! ```

// What:     `#![cfg(target_os = "linux")]` keeps this file out of other systems' tests,
//           because it reads a program's processor time with Linux's `wait4`.
// Why:      The built program is a Linux program and its waiting helper is Linux's.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') return;
// ```
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

/// Import the comparison of two programs that take turns.
/// What:
///     `compare_two_programs` holds one side against a control that runs twice each round
///     and judges their ratio,
///     `Rounds` gives the round counts,
///     `Side` names a side,
///     and `TimeASide` is the one method a turn answers.
/// Why:
///     A busy computer slows both sides,
/// so the ratio says what the pass costs.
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
/// Import the owned environment text and path types.
/// What:
///     `OsString` owns an operating-system variable value that may not be Unicode,
///     and `PathBuf` owns a path.
/// Why:
///     The fixture keeps the inherited search path and its own folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: paths and strings are plain values.
/// ```
use std::ffi::OsString;
/// Import the file system calls and executable permissions.
/// What:
///     `fs` makes the fixture's folders and writes its stand-in program,
///     and `PermissionsExt` marks the stand-in runnable.
/// Why:
///     The stand-in must be executable,
/// and every fixture file lies under Cargo's test scratch folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
/// Import the program starter and the null standard streams.
/// What:
///     `Command` describes a program to start and `Stdio::null` throws a stream away.
/// Why:
///     Every turn starts either the built pass or `true` with its streams discarded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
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
///     which the pass is compared with.
/// Why:
///     A start that does no work is the baseline every turn is measured against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRUE_PROGRAM = '/usr/bin/true';
/// ```
const TRUE_PROGRAM: &str = "/usr/bin/true";
/// What:
///     The program that gives another one a list of processes of its own.
/// Why:
///     A pass looks at every process it can see,
///     so on a computer with many of them the test measured the computer:
///     310 ms with 1522 processes and 15 ms with three,
///     on the same computer in the same minute (2026-12-27).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_UNSHARE = '/usr/bin/unshare';
/// ```
const PRIVATE_UNSHARE: &str = "/usr/bin/unshare";
/// What:
///     The stand-in `podman` shell script:
///     it answers an empty store,
///     an empty container list and empty volume lists with status 0,
///     and refuses to answer any call it does not know with status 99.
/// Why:
///     This is a stand-in written for the test,
///     not a capture of real Podman output;
///     it keeps the pass off this computer's storage and containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAND_IN_PODMAN = '#!/bin/sh\ncase "$*" in\n info*) echo /nowhere ;;\n images*) echo \'[]\' ;;\n ps*) echo \'[]\' ;;\n \'volume ls\'*) echo \'[]\' ;;\n *) exit 99 ;;\nesac\n';
/// ```
const STAND_IN_PODMAN: &str = r#"#!/bin/sh
case "$*" in
  info*) echo /nowhere ;;
  images*) echo '[]' ;;
  ps*) echo '[]' ;;
  'volume ls'*) echo '[]' ;;
  *) exit 99 ;;
esac
"#;
/// What:
///     Counted rounds of each side before the first verdict.
///     `usize` is the whole number type for counts (its siblings are `u32` and `u64`).
/// Why:
///     Thirty turns settle the fastest turn of one pass.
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
///     A turn near the fastest is compared,
///     which a busy moment barely moves.
///     Measured 2026-12-25 on a rented Google Cloud machine (4 vCPUs,
///     c3-standard-4,
///     16 GiB,
///     Intel Xeon Platinum 8481C CPU @ 2.70 GHz,
///     with nothing else to do):
///     the two arms differed by 0.6 to 4.1 percent over five runs.
///     A quarter is about six times the most of those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SPREAD_OF_TRUE = 1.25;
/// ```
const MOST_SPREAD_OF_TRUE: f64 = 1.25;
/// What:
///     Most processor time one pass may take as a multiple of what `true` takes.
/// Why:
///     One and a half times the highest ratio measured on unchanged code,
///     rounded up to a hundredth.
///     Measured 2026-12-25 on a rented Google Cloud machine (4 vCPUs,
///     c3-standard-4,
///     16 GiB,
///     Intel Xeon Platinum 8481C CPU @ 2.70 GHz,
///     with nothing else to do):
///     ratios 31.409 to 32.383 over five runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_DOING_NOTHING = 48.58;
/// ```
const MOST_TIMES_DOING_NOTHING: f64 = 48.58;

/// What:
///     One fixture of the test's own:
///     its folder,
///     its home,
///     state and repository,
///     and the inherited path.
/// Why:
///     Every turn reads a repository and a home of the test's own and finds the stand-in first on its search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Fixture = { folder: string; inheritedPath: string };
/// ```
struct Fixture {
    /// The disposable folder holding all of it.
    folder: tempfile::TempDir,
    /// The search path this test inherited,
    /// kept behind the stand-in's folder.
    inherited_path: OsString,
}

/// Making the fixture and the command one turn starts.
impl Fixture {
    /// What:
    ///     Makes a fixture folder with a git repository,
    ///     a stand-in `podman` in `bin`,
    ///     an empty home and an empty state folder.
    /// Why:
    ///     The pass needs a repository to scan and its store must be empty of this computer's data.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newFixture(): Fixture
    /// ```
    fn new() -> Fixture {
        // `tempfile::tempdir_in` makes a disposable folder under Cargo's test scratch folder.
        let folder: tempfile::TempDir =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make the fixture folder");
        // The root path of the folder.
        let root: PathBuf = folder.path().to_path_buf();
        for directory in ["bin", "home", "state", "repository"] {
            // `fs::create_dir_all` makes each part of the fixture.
            fs::create_dir_all(root.join(directory)).expect("make a fixture folder");
        }
        // What:     `Command::new("git")` runs `git init` to make the repository folder a checkout.
        // Why:      The pass finds its main checkout through Git.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // spawnSync('git', ['init', '--quiet', repository]);
        // ```
        let made: std::process::ExitStatus = Command::new("git")
            .args(["init", "--quiet"])
            .arg(root.join("repository"))
            .status()
            .expect("start git init");
        // `assert!` fails the test if the fixture repository was not made.
        assert!(made.success(), "git init failed: {made}");
        // The stand-in program's path.
        let podman: PathBuf = root.join("bin").join("podman");
        // `fs::write` writes the stand-in shell script.
        fs::write(podman.as_path(), STAND_IN_PODMAN.as_bytes()).expect("write the stand-in podman");
        // `fs::metadata` reads its permissions.
        let mut permissions: fs::Permissions = fs::metadata(podman.as_path())
            .expect("read the stand-in's permissions")
            .permissions();
        // `set_mode(0o755)` marks it runnable.
        permissions.set_mode(0o755);
        // `fs::set_permissions` writes the mode back.
        fs::set_permissions(podman.as_path(), permissions).expect("make the stand-in runnable");
        // The inherited search path is used for `git` and shells behind the stand-in.
        let inherited_path: OsString = std::env::var_os("PATH").unwrap_or_default();
        return Fixture {
            folder,
            inherited_path,
        };
    }

    /// What:
    ///     The command one dry-run pass starts:
    ///     the built program with `--dry-run`,
    ///     a one-minute deadline and this fixture's repository,
    ///     in a list of processes of its own,
    ///     on a search path whose first folder holds the stand-in `podman`,
    ///     with the fixture's home and state folders and no inherited variables.
    /// Why:
    ///     No turn reads this account's home,
    ///     state,
    ///     Podman storage or containers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function commandOf(fixture: Fixture): Command
    /// ```
    fn command_of_a_pass(&self) -> Command {
        // The folders on the search path start with the fixture's stand-in folder.
        let mut folders: Vec<PathBuf> = vec![self.folder.path().join("bin")];
        // The inherited folders follow it so `git` and the shell are still found.
        folders.extend(std::env::split_paths(self.inherited_path.as_os_str()));
        // `join_paths` makes the list one search path variable.
        let search_path: OsString = std::env::join_paths(folders).expect("join the search path");
        // What:     `Command::new` names `unshare`, and the built program is its first argument.
        // Why:      The test starts what Cargo built for this run, and the pass sees no process but its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command(PRIVATE_UNSHARE, ['--user', '--pid', ..., builtProgram]);
        // ```
        let mut command: Command = Command::new(PRIVATE_UNSHARE);
        command.args([
            "--user",
            "--map-current-user",
            "--pid",
            "--fork",
            "--kill-child",
            "--mount-proc",
            "--",
            env!("CARGO_BIN_EXE_podman-shadow"),
        ]);
        // What:     `env_clear` drops inherited variables and the `env` calls set the fixture's.
        // Why:      No real home, state folder or runtime folder of this account reaches the pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.env = { PATH: searchPath, HOME: join(root, 'home'), XDG_STATE_HOME: join(root, 'state') }; command.cwd = repository;
        // ```
        command
            .env_clear()
            .env("PATH", search_path)
            .env("HOME", self.folder.path().join("home"))
            .env("XDG_STATE_HOME", self.folder.path().join("state"))
            .current_dir(self.folder.path().join("repository"))
            .arg("lean")
            .arg("--dry-run")
            .arg("--deadline-minutes")
            .arg("1")
            .arg("--repository")
            .arg(self.folder.path().join("repository"))
            .stdin(Stdio::null());
        return command;
    }

    /// What:
    ///     Runs one dry-run pass and gives back its streams and status.
    /// Why:
    ///     A positive control must prove the pass does its work before any turn is timed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runOnce(fixture: Fixture): Output
    /// ```
    fn run_once(&self) -> Output {
        return self
            .command_of_a_pass()
            .output()
            .expect("start the built podman-shadow lean program");
    }
}

/// What:
///     Starts one program,
///     waits for it to end and answers the processor time it and its waited-for children used.
/// Why:
///     `wait4` reports microseconds and includes the children the pass waited for,
///     such as the stand-in `podman` and `git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTimeOfATurn(command: Command): Duration
/// ```
fn processor_time_of_a_turn(command: &mut Command) -> Duration {
    // What:     `.stdout(Stdio::null())` and `.stderr(Stdio::null())` keep streams discarded,
    //           and `.spawn()` starts the program and answers its handle.
    // Why:      Nothing a timed turn prints is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = command.spawn();
    // ```
    let mut child = command
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start a program");
    // What:     `i32::try_from(child.id())` narrows the process number to the signed C integer `wait4` takes.
    // Why:      `i32` is signed; its siblings `u32` and `i64` are not what the C call takes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = child.pid;
    // ```
    let pid: i32 = i32::try_from(child.id()).expect("the process number fits a C integer");
    // What:     `status` receives the exit status and `usage` the resource usage record.
    // Why:      `wait4` writes both through pointers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = new Int32Array(1); const usage = {};
    // ```
    let mut status: libc::c_int = 0;
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    // What:     `libc::wait4` waits for the process, reaps it and fills the usage record.
    // Why:      One call both waits and reports processor time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = wait4(pid, status, 0, usage);
    // ```
    let waited = unsafe { libc::wait4(pid, &mut status, 0, &mut usage) };
    // `assert_eq!` stops the test unless `wait4` answered the same process number.
    assert_eq!(
        waited,
        pid,
        "wait4 failed: {}",
        std::io::Error::last_os_error()
    );
    // What:     `WIFEXITED` asks whether it ended normally and `WEXITSTATUS` reads its exit code.
    // Why:      A program that failed at once would look fast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!exitedWithZero(status)) throw new Error(`ended with ${status}`);
    // ```
    let succeeded: bool = libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0;
    // `assert!` ends the test when the program failed.
    assert!(succeeded, "the program ended with status {status}");
    // What:     `child.wait()` tells the standard library the program was reaped.
    // Why:      A spawned child dropped unwaited is the `zombie_processes` lint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.wait();
    // ```
    let _ = child.wait();
    // User and kernel seconds of the program and its children.
    let seconds: u64 = usage.ru_utime.tv_sec as u64 + usage.ru_stime.tv_sec as u64;
    // Microseconds of both halves added.
    let microseconds: i64 = usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
    // `u32::try_from` turns the microseconds into nanoseconds for `Duration`.
    let nanoseconds: u32 =
        u32::try_from(microseconds * 1_000).expect("microseconds fit in a u32 of nanoseconds");
    return Duration::new(seconds, nanoseconds);
}

/// What:
///     The two sides that take turns:
///     one dry-run pass and `/usr/bin/true`.
/// Why:
///     Both start as child programs,
///     so `wait4` measures each alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type APassAndTrue = { fixture: Fixture };
/// ```
struct APassAndTrue {
    /// The fixture every turn uses.
    fixture: Fixture,
}

/// One turn of either side.
impl TimeASide for APassAndTrue {
    /// What:
    ///     Starts one dry-run pass or the do-nothing program and answers its processor time.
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
        if side == Side::Subject {
            // `command_of_a_pass` builds the fixture command the positive control ran.
            let mut command: Command = self.fixture.command_of_a_pass();
            return processor_time_of_a_turn(&mut command);
        }
        // The control is the do-nothing program, which takes no arguments.
        let mut command: Command = Command::new(TRUE_PROGRAM);
        return processor_time_of_a_turn(&mut command);
    }
}

/// What:
///     `#[test]` registers this function as a test;
///     it fails when one pass takes more processor time than the bound allows beside `true`.
/// Why:
///     A slower pass is a slower cleanup command and hourly timer run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('one cleanup pass costs little beside a program that does nothing', () => {});
/// ```
#[test]
fn one_cleanup_pass_costs_little_beside_a_program_that_does_nothing() {
    // The fixture makes the repository, home, state folder and stand-in.
    let fixture: Fixture = Fixture::new();
    // `run_once` runs one pass and keeps what it printed.
    let once: Output = fixture.run_once();
    // The status must be success, with the summary printed for a positive control.
    assert_eq!(
        once.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&once.stderr)
    );
    // `from_utf8_lossy` reads the summary text.
    let summary: String = String::from_utf8_lossy(&once.stdout).into_owned();
    // The summary proves the stand-in answered and the pass judged nothing.
    assert!(
        summary.contains("would remove 0 images"),
        "the pass did not finish its summary: {summary}"
    );
    // The comparison's value owns the fixture for every turn.
    let mut programs: APassAndTrue = APassAndTrue {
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
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_DOING_NOTHING,
            most_control_spread: MOST_SPREAD_OF_TRUE,
        },
    )
    .expect_within("speed: one podman-shadow lean cleanup pass against true, processor time");
}
