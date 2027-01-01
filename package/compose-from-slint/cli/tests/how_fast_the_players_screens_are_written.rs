//! What:
//! Times the built `compose-from-slint` program writing the player's twenty screens
//! against a program that does nothing,
//! in turns of the processor time it and its waited-for children used.
//! Why:
//! The Android build runs the generator in every build,
//! so a person waits for it;
//! the ratio against `true` says how much processor time writing the screens costs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-the-players-screens-are-written.unit.test.ts
//! ```

// What: `#![cfg(target_os = "linux")]` keeps this file out of other systems' tests,
//       because it reads a program's processor time with Linux's `wait4`.
// Why: `wait4` and the `rusage` record are Linux's own.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') return;
// ```
#![cfg(target_os = "linux")]

/// Import the placeholder that makes every test binary start with an empty home.
/// What:
/// `monochromatic_empty_home` has no names to call:
/// importing it runs its start-up code,
/// which points HOME and the XDG folders at a disposable folder before main.
/// Why:
/// the test starts the built program with a home of its own,
/// and every test binary here starts the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import '@monochromatic-dev/empty-home';
/// ```
use monochromatic_empty_home as _;

/// Import the comparison of two programs that take turns.
/// What:
/// `compare_two_programs` holds one side against a control that runs twice each round
/// and judges their ratio,
/// `Rounds` gives the round counts,
/// `Side` names a side,
/// and `TimeASide` is the one method a turn answers.
/// Why:
/// a busy computer slows both sides,
/// so the ratio says what writing the player's screens costs.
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
/// `Bounds` holds the figure compared,
/// the most times allowed and the control's allowed spread,
/// and `Figure` picks the fastest or the middle turn.
/// Why:
/// the limits of this test are its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds, Figure } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

/// Import the file system calls.
/// What:
/// `fs` reads the generated files and makes the fixture's home folder.
/// Why:
/// a positive control reads one generated file for each player screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Import the owned path type.
/// What:
/// `PathBuf` owns the text of a path;
/// its sibling `Path` only borrows one.
/// Why:
/// the fixture keeps the player window's path for every turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a plain string.
/// ```
use std::path::PathBuf;

/// Import the program starter and the captured output.
/// What:
/// `Command` describes a program to start and its arguments,
/// `Output` holds what a completed program printed and its status,
/// and `Stdio::null` throws a stream away.
/// Why:
/// every turn starts either the built generator or `true`,
/// and the positive control reads the generator's error stream.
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
/// `Duration` is an amount of time with its unit in the type;
/// its sibling `Instant` is a moment on a clock.
/// Why:
/// the comparison asks a turn for a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// The program that does nothing,
/// which writing the player's screens is compared with.
/// Why:
/// a start that does no work is the baseline every turn is measured against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRUE_PROGRAM = '/usr/bin/true';
/// ```
const TRUE_PROGRAM: &str = "/usr/bin/true";

/// What:
/// The twenty player components `compile-test/app/build.gradle.kts` names in `playerScreens`.
/// Why:
/// the test times the same twenty screens the Android build generates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLAYER_SCREENS = ['AppWindow', 'CoverTopRow', ...];
/// ```
const PLAYER_SCREENS: [&str; 20] = [
    "AppWindow",
    "CoverTopRow",
    "DeckAsAButton",
    "FeedbackOverlay",
    "FileDetailsDialog",
    "FirstRunPane",
    "FolderPickerPane",
    "HeaderActions",
    "LicensesPage",
    "MemoryPage",
    "PermissionsPage",
    "SearchPage",
    "SettingsPage",
    "TemplateEditor",
    "TextSizePage",
    "TrackListPane",
    "TrackMenu",
    "TransportDeck",
    "UnfoldedFoldersHeader",
    "UnfoldedTrackHeader",
];

/// What:
/// The component the Android app draws itself,
/// passed as `--app-drawn`.
/// Why:
/// `compile-test/app/build.gradle.kts` passes this option with the same package name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APP_DRAWN_SCREEN = 'TrackListPane';
/// ```
const APP_DRAWN_SCREEN: &str = "TrackListPane";

/// What:
/// The Kotlin package name the compile test generates the player screens into.
/// Why:
/// the generated file names and support package match the screens the app compiles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KOTLIN_PACKAGE = 'dev.monochromatic.composeslints.player';
/// ```
const KOTLIN_PACKAGE: &str = "dev.monochromatic.composeslints.player";

/// What:
/// Counted rounds of each side thrown away first.
/// Why:
/// the first turn fills the file cache with the player's `.slint` files and the generator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;

/// What:
/// Counted rounds of each side before the first verdict.
/// Why:
/// five turns settle the fastest turn of a run that takes tens of milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TURNS = 5;
/// ```
const TURNS: usize = 5;

/// What:
/// Counted rounds of each side before a failing verdict.
/// Why:
/// one busy moment of the computer costs more turns and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TURNS_AT_MOST = 15;
/// ```
const TURNS_AT_MOST: usize = 15;

/// What:
/// How far the two arms of `true` may differ before the run says nothing.
/// Why:
/// a turn near the fastest is compared,
/// which a busy moment barely moves.
/// Measured on 2027-01-01 on a rented Beam machine,
/// 4 vCPUs and 8 GiB,
/// the two arms differed by less than a quarter over ten runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_SPREAD_OF_TRUE = 1.25;
/// ```
const MOST_SPREAD_OF_TRUE: f64 = 1.25;

/// What:
/// Most processor time writing the player's twenty screens may take,
/// as a multiple of what `true` takes.
/// Why:
/// One and a half times the highest ratio measured on unchanged code,
/// rounded up to a hundredth.
/// Measured 2027-01-01 on a rented Beam machine (4 vCPUs,
/// 8 GiB,
/// with nothing else to do):
/// ratios 283.13 to 309.40 over ten runs with the test profile,
/// and 217.01 to 233.51 over three runs with the release profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_DOING_NOTHING = 464.10;
/// ```
const MOST_TIMES_DOING_NOTHING: f64 = 464.10;

/// What:
/// One fixture of the test's own:
/// a disposable folder holding its home folder and the generated output.
/// Why:
/// every turn writes the player's screens into this test's own folder,
/// never into the checkout or a shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlayerWriting = { outputFolder: string; homeFolder: string };
/// ```
struct PlayerWriting {
    /// The disposable folder that removes the fixture when the test ends.
    folder: tempfile::TempDir,
}

/// Making the fixture and the command one turn starts.
impl PlayerWriting {
    /// What:
    /// Makes a disposable folder with a home folder and an output folder inside it.
    /// Why:
    /// the built program reads and writes only this test's own folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newFixture(): PlayerWriting
    /// ```
    fn new() -> PlayerWriting {
        // What:     `tempfile::tempdir_in` makes a disposable folder under Cargo's test scratch folder.
        // Why:      the fixture stays off `/tmp` and is removed when it goes out of use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = mkdtempSync(join(targetTmpDir, 'player-screens-'));
        // ```
        let folder: tempfile::TempDir =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("make the fixture folder");
        // What:     `folder.path().join("home")` is the home folder inside the fixture,
        //           and `fs::create_dir_all` makes it and every folder above it.
        // Why:      the started program gets this folder as HOME.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(join(folder, 'home'), { recursive: true });
        // ```
        fs::create_dir_all(folder.path().join("home")).expect("make the fixture's home folder");
        // `fs::create_dir_all` makes the output folder too.
        fs::create_dir_all(folder.path().join("output")).expect("make the fixture's output folder");
        // Return the fixture holding the disposable folder.
        return PlayerWriting {
            folder,
        };
    }

    /// What:
    /// The player's desktop window `.slint` file,
    /// in the checkout this test's package sits in.
    /// Why:
    /// the generator reads the same window the Android build generates its screens from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function playerWindow(): string { return join(__dirname, '../../music-player/desktop-app/ui/app_window.slint'); }
    /// ```
    fn player_window() -> PathBuf {
        // What:     `PathBuf::from(env!("CARGO_MANIFEST_DIR"))` is the package's folder, which owns its path text.
        // Why:      the player window is found from the checkout, not from the process's working folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const packageFolder = __dirname;
        // ```
        let package_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        // What:     `.join("..")` climbs one folder;
        //           two joins climb from the package to `package/`,
        //           where `music-player` sits.
        // Why:      the path is built from the checkout, not written as an absolute path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const repositoryPackage = join(packageFolder, '..', '..');
        // ```
        let repository_folder: PathBuf = package_folder.join("..").join("..");
        // Return the player's window path under the package folder.
        return repository_folder
            .join("music-player")
            .join("desktop-app")
            .join("ui")
            .join("app_window.slint");
    }

    /// What:
    /// The output folder the generator writes its Kotlin into.
    /// Why:
    /// every turn writes into the same folder this test owns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function outputFolder(): string { return join(folder, 'output'); }
    /// ```
    fn output_folder(&self) -> PathBuf {
        // `.path()` borrows the folder's path and `.join("output")` adds its name.
        return self.folder.path().join("output");
    }

    /// What:
    /// The command one turn of the subject starts:
    /// the built generator writing all twenty player screens in one run.
    /// Why:
    /// the Android build runs the generator in one run over all its screens.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function generatorCommand(): Command
    /// ```
    fn generator_command(&self) -> Command {
        // What:     `Command::new(env!("CARGO_BIN_EXE_compose-from-slint"))` names the program Cargo built for this test.
        // Why:      the test times the generator built from this checkout, not an installed copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = new Command(process.env.CARGO_BIN_EXE_compose_from_slint);
        // ```
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_compose-from-slint"));
        // What:     `env_clear` drops every inherited variable and `env` sets HOME to the fixture's home;
        //           `current_dir` sets the working folder to the fixture;
        //           `arg` adds one command-line word.
        // Why:      no setting of this account reaches the generator,
        //           and every file it writes lands in this test's own folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.env = { HOME: join(folder, 'home') }; command.cwd = folder;
        // command.args.push('--slint-file', playerWindow());
        // ```
        command
            .env_clear()
            .env("HOME", self.folder.path().join("home"))
            .current_dir(self.folder.path())
            .arg("--slint-file")
            .arg(Self::player_window());
        // What:     `for screen in PLAYER_SCREENS` walks the twenty component names;
        //           `--component` takes one name per occurrence.
        // Why:      one generator run writes all twenty screens the Android build asks for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const screen of PLAYER_SCREENS) command.args.push('--component', screen);
        // ```
        for screen in PLAYER_SCREENS {
            command.arg("--component").arg(screen);
        }
        // What:     `.arg("--app-drawn")` and `.arg(APP_DRAWN_SCREEN)` name the component the app draws itself;
        //           `.arg("--kotlin-package")` sets the generated package;
        //           `.arg("--output-folder")` sets where the files go.
        // Why:      these are the options the compile test runs the generator with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // command.args.push('--app-drawn', APP_DRAWN_SCREEN, '--kotlin-package', KOTLIN_PACKAGE,
        //   '--output-folder', this.outputFolder());
        // ```
        command
            .arg("--app-drawn")
            .arg(APP_DRAWN_SCREEN)
            .arg("--kotlin-package")
            .arg(KOTLIN_PACKAGE)
            .arg("--output-folder")
            .arg(self.output_folder());
        // Return the command this turn starts.
        return command;
    }

    /// What:
    /// Runs the generator once and gives back its streams and status.
    /// Why:
    /// a positive control must prove the generator writes its screens before any turn is timed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runOnce(): Output
    /// ```
    fn run_once(&self) -> Output {
        // `.output()` starts the command, waits for it and keeps both streams.
        return self
            .generator_command()
            .output()
            .expect("start the built compose-from-slint program");
    }
}

/// What:
/// Starts one program,
/// waits for it to end and answers the processor time it and its waited-for children used.
/// Why:
/// `wait4` reports microseconds and includes the children the program waited for;
/// a person waits for this work while the build runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processorTimeOfATurn(command: Command): number
/// ```
fn processor_time_of_a_turn(command: &mut Command) -> Duration {
    // What:     `.stdout(Stdio::null())` and `.stderr(Stdio::null())` throw both streams away,
    //           and `.spawn()` starts the program and answers its handle.
    // Why:      nothing a timed turn prints is read.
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
    // What:     `i32::try_from(child.id())` narrows the process number to the signed 32-bit C integer `wait4` takes;
    //           `i32` is signed, its siblings `u32` and `i64` are not what the C call takes.
    // Why:      a process number larger than `i32` cannot be passed to `wait4`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = child.pid;
    // ```
    let pid: i32 = i32::try_from(child.id()).expect("the process number fits a C integer");
    // What:     `status` receives the exit status and `usage` the resource usage record;
    //           `unsafe { std::mem::zeroed() }` fills the C record with zero bytes before the call.
    // Why:      `wait4` writes both through pointers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = new Int32Array(1); const usage = {};
    // ```
    let mut status: libc::c_int = 0;
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    // What:     `libc::wait4` waits for the process, reaps it and fills the resource usage record.
    // Why:      one call both waits and reports the processor time.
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
    // What:     `libc::WIFEXITED` asks whether the program ended normally,
    //           and `libc::WEXITSTATUS` reads its exit code.
    // Why:      a program that failed at once would look fast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!exitedWithZero(status)) throw new Error(`ended with ${status}`);
    // ```
    let succeeded: bool = libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0;
    // `assert!` ends the test when the program did not succeed.
    assert!(succeeded, "the program ended with status {status}");
    // What:     `child.wait()` tells the standard library the process was reaped;
    //           `wait4` already reaped it.
    // Why:      a spawned child dropped unwaited is the `zombie_processes` lint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.wait();
    // ```
    let _ = child.wait();
    // What:     `ru_utime` and `ru_stime` hold user and kernel processor time as seconds and microseconds;
    //           the casts read them as the unsigned 64-bit `u64` of `Duration`, its narrower sibling being `u32`.
    // Why:      the comparison takes a `Duration`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seconds = usage.ru_utime.tv_sec + usage.ru_stime.tv_sec;
    // ```
    let seconds: u64 = usage.ru_utime.tv_sec as u64 + usage.ru_stime.tv_sec as u64;
    // User and kernel microseconds added.
    let microseconds: i64 = usage.ru_utime.tv_usec + usage.ru_stime.tv_usec;
    // What:     `u32::try_from(microseconds * 1_000)` turns the sum into nanoseconds for `Duration`.
    // Why:      `Duration` counts small parts in nanoseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nanoseconds = microseconds * 1000;
    // ```
    let nanoseconds: u32 =
        u32::try_from(microseconds * 1_000).expect("microseconds fit in a u32 of nanoseconds");
    // Return the processor time of this turn.
    return Duration::new(seconds, nanoseconds);
}

/// What:
/// The two sides that take turns:
/// the generator writing the player's screens and `/usr/bin/true`.
/// Why:
/// both start as child programs,
/// so `wait4` measures each alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WritingAndTrue = { writing: PlayerWriting };
/// ```
struct WritingAndTrue {
    /// The fixture every turn uses.
    writing: PlayerWriting,
}

/// One turn of either side.
impl TimeASide for WritingAndTrue {
    /// What:
    /// Starts one generator run or the do-nothing program and answers its processor time.
    /// Why:
    /// the comparison asks for a turn until its verdict is made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// time(side: Side): Duration
    /// ```
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What:     `side == Side::Subject` asks whether this turn is the program under test.
        // Why:      the subject writes the screens and the control does nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (side === 'subject') { ... }
        // ```
        if side == Side::Subject {
            // `generator_command` builds the command the positive control ran.
            let mut command: Command = self.writing.generator_command();
            // Return the subject's processor time.
            return processor_time_of_a_turn(&mut command);
        }
        // The control is the do-nothing program, which takes no arguments.
        let mut command: Command = Command::new(TRUE_PROGRAM);
        // Return the control's processor time.
        return processor_time_of_a_turn(&mut command);
    }
}

/// What:
/// `#[test]` registers this function as a test;
/// it fails when writing the player's twenty screens takes more processor time than the bound allows beside `true`.
/// Why:
/// a slower generator is a slower Android build for whoever runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the player\'s twenty screens cost little beside a program that does nothing', () => {});
/// ```
#[test]
fn the_players_twenty_screens_cost_little_beside_a_program_that_does_nothing() {
    // The fixture makes the home and output folders of the test's own.
    let writing: PlayerWriting = PlayerWriting::new();
    // What:     `run_once` runs the generator once and keeps its output streams.
    // Why:      a test must prove the generator wrote its screens before timing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const once = writing.runOnce();
    // ```
    let once: Output = writing.run_once();
    // `assert!` ends the test unless the program ended with success;
    // `from_utf8_lossy` reads the error stream as text with a replacement mark for broken bytes.
    assert!(
        once.status.success(),
        "compose-from-slint refused the player: {}",
        String::from_utf8_lossy(&once.stderr)
    );
    // What:     `writing.output_folder()` names the folder the generator wrote into.
    // Why:      every player screen must have its Kotlin source there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outputFolder = writing.outputFolder();
    // ```
    let output_folder: PathBuf = writing.output_folder();
    // Walk each of the twenty screens to check its generated file exists and holds text.
    for screen in PLAYER_SCREENS {
        // What:     `output_folder.join(format!("{screen}.kt"))` builds the source path for this screen;
        //           `format!` puts the screen name into the file name.
        // Why:      a run that stopped early would miss some screens and look fast.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const source = join(outputFolder, `${screen}.kt`);
        // ```
        let source: PathBuf = output_folder.join(format!("{screen}.kt"));
        // `assert!` ends the test naming the screen when its file is missing.
        assert!(source.is_file(), "{screen}.kt was not written");
        // What:     `fs::read_to_string(&source)` reads the whole generated file as text.
        // Why:      an empty file would pass `is_file` but prove nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readFileSync(source, 'utf8');
        // ```
        let text: String = fs::read_to_string(&source).expect("read a generated player screen");
        // `assert!` ends the test naming the screen when its file is empty.
        assert!(!text.is_empty(), "{screen}.kt is empty");
    }
    // What:     `WritingAndTrue { writing }` fills the comparison's fixture record.
    // Why:      the comparison asks it for turns until the test ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programs = { writing };
    // ```
    let mut programs: WritingAndTrue = WritingAndTrue {
        writing,
    };
    // What:     `compare_two_programs` takes the turns and answers a judgement;
    //           `.expect_within` prints its numbers and stops the test unless within the bound.
    // Why:      every run leaves the ratio it was judged on in the log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compareTwoPrograms(programs, rounds, bounds).expectWithin("the player's twenty screens against true");
    // ```
    compare_two_programs(
        &mut programs,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: TURNS,
            at_most: TURNS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_DOING_NOTHING,
            most_control_spread: MOST_SPREAD_OF_TRUE,
        },
    )
    .expect_within("speed: the player's twenty screens against true, processor time");
}
