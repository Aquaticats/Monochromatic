//! What:
//! Times the two calls of chromapm a person waits for most against controls that take turns with them:
//! a program started through a launcher against the same program started directly,
//! and `install --frozen-lockfile` with nothing missing against the same binary printing its version.
//! Why:
//! Every `git`,
//! `gh` and `node` of an agent starts through a launcher,
//! and every new worktree runs `install --frozen-lockfile` with nothing missing.
//! A ratio to a control in the same run says whether either call does more work than it did,
//! even when the machine is busy.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how-fast-the-launcher-and-an-install-are.test.ts
//! // compare the launcher with the direct program, then the install with `--version`, in turns.
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the record a launcher reads beside its program,
/// the record's path and its renderer,
/// so the fixture writes the same record a real install does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderLaunchRecord, launchRecordPath } from './toolchain/launcher.ts';
/// ```
use chromapm::toolchain::launcher::{
    LaunchRecord,
    record_path,
    render_record,
};

/// Import the completion marker and the record of programs an archive install writes,
/// so the fixture plants finished copies the same way an install does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeCompleteMarker } from './toolchain/archive-staging.ts';
/// import { PROGRAMS_RECORD } from './toolchain/the-programs-a-finished-install-recorded.ts';
/// ```
use chromapm::toolchain::archive_staging::write_complete_marker;
use chromapm::toolchain::the_programs_a_finished_install_recorded::PROGRAMS_RECORD;

/// Import the lock reader and renderer,
/// so the fixture writes a lock with the digest `install --frozen-lockfile` checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseLock, renderLock } from './toolchain/lock.ts';
/// ```
use chromapm::toolchain::lock::{
    parse_lock,
    render_lock,
};

/// Import the scope kind and the file names a worktree's plan and lock use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScopeKind, PLAN_FILE_NAME, LOCK_FILE_NAME } from './toolchain/scope.ts';
/// ```
use chromapm::toolchain::scope::{
    LOCK_FILE_NAME,
    PLAN_FILE_NAME,
    ScopeKind,
};

/// Import `fs`,
/// which creates the fixture's directories and writes its files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// Import `PermissionsExt`,
/// which marks a planted program executable without opening it for writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;

/// Import `symlink`,
/// which points the launcher's `current` link at the installed version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;

/// Import the borrowed and owned path types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: paths are plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the command builder and output record that start one timed program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// Import the clock types that time one turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now().
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Import the comparison of two programs that take turns,
/// from `package/speed-comparison-in-turns/core-rust`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTwoPrograms, Rounds, Side, TimeASide } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::comparing_two_programs::{
    Rounds,
    Side,
    TimeASide,
    compare_two_programs,
};

/// Import what the subject is held to:
/// the figure compared,
/// the most times allowed and how far the control may differ from itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Bounds, Figure } from '@monochromatic-dev/speed-comparison-in-turns';
/// ```
use monochromatic_speed_comparison_in_turns::judging_the_turns::{
    Bounds,
    Figure,
};

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// Import `copy_program`,
/// which copies a program through a child process so no thread of this test holds a write descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyProgram } from './written_programs/through-a-child-process.ts';
/// ```
use through_a_child_process::copy_program;

/// The compiled program a launcher starts and the control runs directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMPILED_PROGRAM = '/usr/bin/true';
/// ```
const COMPILED_PROGRAM: &str = "/usr/bin/true";

/// The tool id the launcher fixture's record names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOL_ID = 'cargo:monochromatic-demo-tool';
/// ```
const TOOL_ID: &str = "cargo:monochromatic-demo-tool";

/// The version the launcher fixture's lock pins and its installed copy carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOCKED_VERSION = '0.4.4';
/// ```
const LOCKED_VERSION: &str = "0.4.4";

/// How many tool rows the install fixture's lock holds.
/// What:
/// The repository's own `chromapm.lock.json` held 73 rows when this test was written.
/// Why:
/// A checkout's new worktree runs `install` over every row its lock holds,
/// and one row would hide work that grows with the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLS_IN_A_LARGE_LOCK = 73;
/// ```
const TOOLS_IN_A_LARGE_LOCK: usize = 73;

/// Rounds of each side thrown away first,
/// while the file cache warms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARM_UP_ROUNDS = 1;
/// ```
const WARM_UP_ROUNDS: usize = 1;

/// Counted rounds of each side before the first verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS = 20;
/// ```
const COUNTED_ROUNDS: usize = 20;

/// Counted rounds of each side before a failing verdict.
/// Why:
/// One busy moment of the computer costs more turns and not a false failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COUNTED_ROUNDS_AT_MOST = 30;
/// ```
const COUNTED_ROUNDS_AT_MOST: usize = 30;

/// Most the two control arms may differ before the run says nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_CONTROL_SPREAD = 2.0;
/// ```
const MOST_CONTROL_SPREAD: f64 = 2.0;

/// Most times a launch through the launcher may take what the program started directly takes.
/// Why:
/// Measured on rented 4-processor machines on 2026-12-31:
/// 3.011 with a one-row lock (0.48 ms against 0.16 ms)
/// and 3.310 with a lock as large as a checkout's (0.58 ms against 0.18 ms),
/// with the control against itself at most 1.033.
/// A machine of GitHub's gave 2.931 that day (1.48 ms against 0.51 ms).
/// 6.0 lies well above them and still fails when the launcher sleeps 50 ms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_THROUGH_A_LAUNCHER = 6.0;
/// ```
const MOST_TIMES_THROUGH_A_LAUNCHER: f64 = 6.0;

/// Most times an install with nothing missing may take what printing the version takes.
/// Why:
/// Measured on rented 8-processor Beam machines on 2027-01-01 over 73 in-sync rows:
/// before the HTTP client was built at its first use,
/// 52.316 (21.11 ms against 0.40 ms);
/// after,
/// 10.730 (6.13 ms against 0.57 ms) and 15.187 (6.72 ms against 0.44 ms),
/// with the control against itself at most 1.021.
/// The earlier rented 4-processor machines measured 52.782 and 46.409 on 2026-12-31,
/// and a machine of GitHub's gave 15.089 that day (13.09 ms against 0.87 ms).
/// 30.0 lies about twice above the largest measured after the change and below every measurement before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_TIMES_INSTALLING_NOTHING = 30.0;
/// ```
const MOST_TIMES_INSTALLING_NOTHING: f64 = 30.0;

/// What:
/// The text of a plan or a lock that holds the given tool rows.
/// Why:
/// Both files have the same frame,
/// and `json!` calls `unwrap`,
/// which this crate allows in no test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileOfTools = (tools: string[]): string => `{"schemaVersion": 1, "tools": {${tools.join(', ')}}}`;
/// ```
fn file_of_tools(tools: &[String]) -> String {
    return format!(
        r#"{{"schemaVersion": 1, "tools": {{{}}}}}"#,
        tools.join(", ")
    );
}

/// What:
/// A disposable launcher tree:
/// a lock whose version matches the installed copy,
/// the compiled program in that copy,
/// and the launcher binary with its record beside it.
/// Why:
/// Both sides of the comparison start one program,
/// so the subject pays only the launcher's own work over the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LauncherFixture = { directory: TempDir; home: Path; launcher: Path; real: Path };
/// ```
struct LauncherFixture {
    /// The temporary directory that keeps the fixture alive.
    directory: tempfile::TempDir,
    /// The empty home handed to each start.
    home: PathBuf,
    /// The launcher copy of the built chromapm binary.
    launcher: PathBuf,
    /// The compiled program the launcher starts and the control runs directly.
    real: PathBuf,
}

/// The methods of `LauncherFixture`.
impl LauncherFixture {
    /// Builds the launcher tree.
    /// Why:
    /// The fixture writes the same lock,
    /// record and `current` link a real install leaves.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newLauncherFixture(): LauncherFixture { ... }
    /// ```
    fn new() -> LauncherFixture {
        // What: the temporary root, inside Cargo's test temporary folder.
        // Why: nothing of the account's home or toolchain folders is touched.
        let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))
            .expect("make a launcher fixture root");
        // What: the empty home each start receives.
        // Why: the launcher reads no folder of the person's own.
        let home: PathBuf = directory.path().join("home");
        fs::create_dir_all(&home).expect("make the fixture home");
        // What: the crate directory under the fixture's toolchain root.
        // Why: the record and `current` link point inside it.
        let crate_dir: PathBuf = directory
            .path()
            .join("root")
            .join("cargo")
            .join("monochromatic-demo-tool");
        // What: where the compiled program is copied inside the installed version.
        // Why: the launcher starts this file and the control runs the same file directly.
        let installed: PathBuf = crate_dir.join(LOCKED_VERSION).join("bin").join("tool");
        // The copy runs through a child process so no thread holds a write descriptor.
        copy_program(Path::new(COMPILED_PROGRAM), &installed);
        // What: the `current` link naming the installed version.
        // Why: the record's real path goes through it, as a real install's does.
        symlink(LOCKED_VERSION, crate_dir.join("current")).expect("link current");
        // What: the lock file pinning the installed version.
        // Why: a launcher prints a warning on stderr when the lock and install disagree,
        // and a launch reads and parses the whole lock, so its size stands for a checkout's.
        let lock_file: PathBuf = directory.path().join("chromapm.lock.json");
        // What: the fixture lock's tool rows by id.
        // Why: the launcher parses every row to find the one pin it compares.
        let mut tools: Vec<String> = Vec::new();
        for number in 0..TOOLS_IN_A_LARGE_LOCK {
            // What: this row's tool id.
            // Why: the record's tool is one of the rows and the others stand for a checkout's rest.
            let id: String = if number == 0 {
                TOOL_ID.to_string()
            } else {
                format!("fixture-tool-{number}")
            };
            tools.push(format!(
                r#""{id}": {{"version": "{LOCKED_VERSION}", "route": "cargo-binstall"}}"#
            ));
        }
        let lock_text: String = file_of_tools(tools.as_slice());
        fs::write(&lock_file, lock_text).expect("write the launcher fixture lock");
        // What: where the launcher program sits.
        // Why: its own directory holds the record the launcher finds beside itself.
        let launcher: PathBuf = directory.path().join("launchers").join("tool");
        // The copy runs through a child process because this test starts it.
        copy_program(Path::new(env!("CARGO_BIN_EXE_chromapm")), &launcher);
        // What: the record naming the tool, its lock and the real program.
        // Why: without it the copied binary would not act as a launcher.
        let record: LaunchRecord = LaunchRecord {
            tool_id: TOOL_ID.to_string(),
            lock_file,
            real: crate_dir.join("current").join("bin").join("tool"),
            scope: ScopeKind::Repo,
            source: None,
            placed: None,
        };
        fs::write(record_path(&launcher), render_record(&record)).expect("write the launch record");
        return LauncherFixture {
            directory,
            home,
            launcher,
            real: installed,
        };
    }
}

/// What:
/// `impl TimeASide for LauncherFixture` hands the shared comparison one turn of either side.
/// Why:
/// The subject starts the launcher and the control starts the same program directly,
/// so the two are two programs the comparison calls in turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LauncherFixture implements TimeASide { time(side) { ... } }
/// ```
impl TimeASide for LauncherFixture {
    /// Runs one start of `side` and answers its clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What: the program this side starts.
        // Why: the two sides are the launcher and the direct program.
        let program: &Path = if side == Side::Subject {
            &self.launcher
        } else {
            &self.real
        };
        // What: a command with a cleared environment and the fixture's home.
        // Why: neither side reads the account's environment or folders.
        let mut command: Command = Command::new(program);
        command
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", "/usr/bin:/bin")
            .current_dir(self.directory.path());
        // What: the clock before the start.
        // Why: a turn lasts until the program ends and its streams close.
        let started: Instant = Instant::now();
        // What: the program's status and its two streams.
        // Why: a fast failure or a launcher warning must not pass as a fast start.
        let output: Output = command.output().expect("start the timed program");
        // What: the span from starting to finishing.
        // Why: it is the turn's answer.
        let elapsed: Duration = started.elapsed();
        // What: whether the program ended with status zero.
        // Why: a program that failed at once would look fast.
        assert!(
            output.status.success(),
            "the timed program failed: {}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        // What: whether the program printed nothing to either stream.
        // Why: the matching lock prints no warning, and `/usr/bin/true` prints nothing.
        assert!(
            output.stdout.is_empty() && output.stderr.is_empty(),
            "the timed program printed something: {}{}",
            String::from_utf8_lossy(output.stdout.as_slice()),
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        return elapsed;
    }
}

/// What:
/// A disposable worktree whose lock holds many archive tools,
/// each already installed and complete in the fixture home.
/// Why:
/// `install --frozen-lockfile` then does all its reading and checking with nothing to download or build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallFixture = { directory: TempDir; home: Path; work: Path; table: Path };
/// ```
struct InstallFixture {
    /// The temporary directory that keeps the fixture alive.
    directory: tempfile::TempDir,
    /// The empty home handed to each install.
    home: PathBuf,
    /// The checkout holding the plan and lock.
    work: PathBuf,
    /// The empty process table the test build reads.
    table: PathBuf,
}

/// The methods of `InstallFixture`.
impl InstallFixture {
    /// Builds the worktree,
    /// its signed lock and the installed copies.
    /// Why:
    /// Every row is planted complete so the measured call is the in-sync install every new worktree runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newInstallFixture(): InstallFixture { ... }
    /// ```
    fn new() -> InstallFixture {
        // What: the temporary root, inside Cargo's test temporary folder.
        // Why: nothing of the account's home or toolchain folders is touched.
        let directory = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR"))
            .expect("make an install fixture root");
        // What: the empty home handed to each install.
        // Why: the toolchain root, records and allowed lists all live inside it.
        let home: PathBuf = directory.path().join("home");
        fs::create_dir_all(&home).expect("make the fixture home");
        // What: the checkout holding the plan and lock.
        // Why: the built binary reads both from its working folder's root.
        let work: PathBuf = directory.path().join("work");
        fs::create_dir_all(&work).expect("make the fixture worktree");
        // What: the empty process table the test build reads.
        // Why: the old-copy cleanup then sees no process of the account's own.
        let table: PathBuf = directory.path().join("process-table");
        fs::create_dir_all(&table).expect("make the fixture process table");
        // What: the plan's tools by id.
        // Why: the plan and lock must list the same rows in the same order.
        let mut plan_tools: Vec<String> = Vec::new();
        // What: the lock's tools by id.
        // Why: signing the lock renders these rows with their digest.
        let mut lock_tools: Vec<String> = Vec::new();
        // What: the toolchain root inside the fixture home.
        // Why: each planted version directory sits under its tool's id there.
        let toolchain_root: PathBuf = home
            .join(".local")
            .join("share")
            .join("monochromatic-dev")
            .join("toolchain");
        for number in 0..TOOLS_IN_A_LARGE_LOCK {
            // What: this row's tool id.
            // Why: it names the plan row, the lock row and the installed program.
            let id: String = format!("fixture-tool-{number}");
            // What: this row's plan declaration.
            // Why: a pinned archive row with one declared program.
            plan_tools.push(format!(
                r#""{id}": {{"request": "github:example/{id}@{LOCKED_VERSION}", "route": "archive", "bins": ["{id}"]}}"#
            ));
            // What: this row's lock entry.
            // Why: the lock pins the version and records no artifact because nothing is downloaded.
            lock_tools.push(format!(
                r#""{id}": {{"request": "github:example/{id}@{LOCKED_VERSION}", "version": "{LOCKED_VERSION}", "route": "archive", "bins": ["{id}"], "env": {{}}, "options": {{}}, "artifacts": {{}}}}"#
            ));
            // What: the installed version directory of this tool.
            // Why: the observer reads the declared program and the completion marker here.
            let version_dir: PathBuf = toolchain_root.join(&id).join(LOCKED_VERSION);
            // What: the folder holding the declared program.
            // Why: a finished archive copy holds each declared program.
            let bin_dir: PathBuf = version_dir.join("bin");
            fs::create_dir_all(&bin_dir).expect("make the installed bin folder");
            // What: the declared program file.
            // Why: the observer checks it is executable; this test never starts it.
            let program: PathBuf = bin_dir.join(&id);
            fs::write(&program, "#!/bin/sh\nexit 0\n").expect("write the installed program");
            fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
                .expect("mark the installed program executable");
            // What: the record of programs this install placed.
            // Why: a copy missing a recorded program counts as drift.
            fs::write(version_dir.join(PROGRAMS_RECORD), format!("{id}\n"))
                .expect("write the programs record");
            // What: the completion marker naming the tool, version and a stand-in digest.
            // Why: a finished archive copy carries the marker; no lock vouches for the stand-in digest.
            write_complete_marker(&version_dir, &id, LOCKED_VERSION, &"0".repeat(64))
                .expect("write the completion marker");
        }
        // What: the plan file's text.
        // Why: the built binary parses it as JSONC; plain JSON is valid JSONC.
        let plan_text: String = file_of_tools(plan_tools.as_slice());
        fs::write(work.join(PLAN_FILE_NAME), plan_text).expect("write the fixture plan");
        // What: the unsigned lock file's text.
        // Why: the lock reader takes it and the renderer adds the digest the validator checks.
        let unsigned_lock: String = file_of_tools(lock_tools.as_slice());
        // What: the parsed lock.
        // Why: rendering it adds the digest over its contents.
        let parsed = parse_lock(ScopeKind::Repo, unsigned_lock.as_str(), "fixture lock")
            .expect("the fixture lock parses");
        fs::write(work.join(LOCK_FILE_NAME), render_lock(&parsed.lock))
            .expect("write the fixture lock");
        return InstallFixture {
            directory,
            home,
            work,
            table,
        };
    }
}

/// What:
/// `impl TimeASide for InstallFixture` hands the shared comparison one turn of either side.
/// Why:
/// The install and the version command take turns in the same run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InstallFixture implements TimeASide { time(side) { ... } }
/// ```
impl TimeASide for InstallFixture {
    /// Runs one turn of `side` and answers its clock span.
    fn time(
        &mut self,
        side: Side,
    ) -> Duration {
        // What: a command for the built chromapm binary.
        // Why: both sides measure the same shipped program.
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_chromapm"));
        if side == Side::Subject {
            // What: the install command the task measures.
            // Why: frozen means no lock resolution and no network lookups.
            command.args(["install", "--frozen-lockfile"]);
        } else {
            // What: the control asks the program to print its version.
            // Why: it pays the binary's start and argument parsing and reads no checkout.
            command.arg("--version");
        }
        command
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", "/usr/bin:/bin")
            .env("CHROMAPM_TEST_PROCESS_TABLE", &self.table)
            .current_dir(&self.work);
        // What: the clock before the start.
        // Why: a turn lasts until the program ends and its streams close.
        let started: Instant = Instant::now();
        // What: the program's status and its two streams.
        // Why: a failed install or an empty version line must not pass as fast work.
        let output: Output = command.output().expect("start the timed program");
        // What: the span from starting to finishing.
        // Why: it is the turn's answer.
        let elapsed: Duration = started.elapsed();
        // What: the output read as text.
        // Why: the assertions look for the install's summary and the version line.
        let printed: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        assert!(
            output.status.success(),
            "the timed program failed: {printed}{}",
            String::from_utf8_lossy(output.stderr.as_slice())
        );
        if side == Side::Subject {
            // What: the summary the in-sync install prints.
            // Why: it proves every row was unchanged and none failed.
            let summary: String = format!(
                "0 installed, {TOOLS_IN_A_LARGE_LOCK} unchanged, 0 failed, 0 stayed behind"
            );
            assert!(
                printed.contains(summary.as_str()),
                "the install did not report the in-sync summary {summary:?}: {printed}"
            );
        } else {
            assert!(
                printed.starts_with("chromapm "),
                "the version command printed no version: {printed}"
            );
        }
        return elapsed;
    }
}

/// What:
/// Starts through a launcher cost little more than starting the same program directly.
/// Why:
/// Every `git`,
/// `gh` and `node` of an agent pays this cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a launch costs little beside the program started directly', () => { ... });
/// ```
#[test]
fn a_launch_costs_little_beside_the_program_started_directly() {
    // What: the fixture whose record and installed copy both sides use.
    // Why: the launcher and direct starts run the same bytes.
    let mut fixture: LauncherFixture = LauncherFixture::new();
    // What: the comparison's answer and whether the subject is within its bound.
    // Why: a failing run prints every turn's numbers.
    compare_two_programs(
        &mut fixture,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_THROUGH_A_LAUNCHER,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    )
    .expect_within("chromapm: a launch against the program started directly, clock time");
}

/// What:
/// `install --frozen-lockfile` with nothing missing costs little beside printing the same binary's version.
/// Why:
/// Every new worktree runs this install over its whole lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an install with nothing missing costs little beside printing the version', () => { ... });
/// ```
#[test]
fn an_install_with_nothing_missing_costs_little_beside_printing_the_version() {
    // What: the fixture whose planted rows are all in sync.
    // Why: the install has no download, manager or build to run.
    let mut fixture: InstallFixture = InstallFixture::new();
    // What: a borrow of the fixture's temporary directory.
    // Why: dropping it would remove the worktree before the comparison runs.
    let _keep: &tempfile::TempDir = &fixture.directory;
    // What: the comparison's answer and whether the subject is within its bound.
    // Why: a failing run prints every turn's numbers.
    compare_two_programs(
        &mut fixture,
        Rounds {
            warm_up: WARM_UP_ROUNDS,
            at_least: COUNTED_ROUNDS,
            at_most: COUNTED_ROUNDS_AT_MOST,
        },
        Bounds {
            figure: Figure::NearFastest,
            most_times: MOST_TIMES_INSTALLING_NOTHING,
            most_control_spread: MOST_CONTROL_SPREAD,
        },
    )
    .expect_within("chromapm: an in-sync install against printing the version, clock time");
}
