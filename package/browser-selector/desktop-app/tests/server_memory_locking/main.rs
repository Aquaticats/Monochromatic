//! Tests of the picker server's memory locking:
//! a used-up lock limit with a locked stack,
//! a page mapped again at a reused address,
//! helper programs refusing all ranges or one range of several,
//! and the keeper's log lines on a pass with nothing new and nothing lost.
//! Each test starts the test-only probe program of this folder in its own process.

/// The path of the test-only probe program Cargo built for this integration test.
/// What:
///     `env!("CARGO_BIN_EXE_...")` is written into the test at compile time;
///     the `!` marks a macro,
/// code that writes code.
/// Why:
///     The tests need a separate process for a segmentation fault,
/// a reused address and a hang.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROBE_PROGRAM = import.meta.env.CARGO_BIN_EXE;
/// ```
const PROBE_PROGRAM: &str =
    env!("CARGO_BIN_EXE_monochromatic-browser-selector-server-memory-probe");

/// The helper program's file name beside the server program.
/// What:
///     A fixed text copied from the shared crate's command-line names.
/// Why:
///     The tests copy the probe under that name so the keeper starts it as its helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELPER_NAME = 'monochromatic-browser-selector-file-pages-holder';
/// ```
const HELPER_NAME: &str = "monochromatic-browser-selector-file-pages-holder";

/// How long the main-thread and reused-address probes may run.
/// What:
///     A bound on a process that should finish in milliseconds.
/// Why:
///     A hung probe must fail the test instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROBE_DEADLINE = 20000;
/// ```
const PROBE_DEADLINE: Duration = Duration::from_secs(20);

/// How long a held-pages scenario may run before it is killed.
/// What:
///     A bound on the helper conversation that should finish in milliseconds.
/// Why:
///     The unfixed restart loop never returns,
/// so the test must kill it at its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD_PAGES_DEADLINE = 5000;
/// ```
const HELD_PAGES_DEADLINE: Duration = Duration::from_secs(5);

/// How long the keeper-log scenario may run.
/// What:
///     A bound on a scenario that runs several quick passes.
/// Why:
///     A hung keeper must fail the test instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEEPER_LOG_DEADLINE = 10000;
/// ```
const KEEPER_LOG_DEADLINE: Duration = Duration::from_secs(10);

/// The marker the held-pages scenario writes between its two passes.
/// What:
///     A fixed text copied from the probe program's own marker.
/// Why:
///     The test splits the captured standard error into each pass's lines at it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PASS_MARKER = 'probe-marker-between-passes';
/// ```
const PASS_MARKER: &str = "probe-marker-between-passes";

/// Import the process and stream pieces used to bound a child.
/// What:
///     `Command` describes the probe,
///     `Child` is its handle,
///     `Output` carries its streams and status,
///     `Stdio` chooses its streams;
///     `io::Read` gives `read_to_end`.
/// Why:
///     The tests start the probe,
/// wait for it with a deadline,
/// and keep its output for failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::io::Read;
/// Import the link maker for file modes.
/// What:
///     `PermissionsExt` adds Unix permission bits to file permissions.
/// Why:
///     The copied probe must stay executable as the stand-in helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import a borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The fixture folder is passed as a path and used for a child argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
/// Import a duration and an instant for deadlines.
/// What:
///     `Duration` is a span of time;
///     `Instant` is a moment on a clock that only goes forward.
/// Why:
///     The child wait uses both to stop at its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: milliseconds and `performance.now()`.
/// ```
use std::time::{
    Duration,
    Instant,
};
/// Import the temporary directory builder under the build directory.
/// What:
///     `tempfile::Builder::tempdir_in` makes a directory under a chosen parent and removes it on drop.
/// Why:
///     Each test's copied helper and mappings need a folder of their own,
/// kept out of `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::Builder;

/// What:
///     Runs the probe with `arguments`,
///     kills it after `deadline`,
///     and answers its output.
/// Why:
///     A failing or hanging probe must fail the test with its status and words,
///     not hang the suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProbeBeforeDeadline(args: string[], deadline: number): Output;
/// ```
fn run_probe_before_deadline(
    arguments: &[&str],
    deadline: Duration,
) -> Result<Output, String> {
    // What:     `Command::new(PROBE_PROGRAM).args(arguments)` builds the child's command line;
    //           `.stdin(Stdio::null())` gives it no input, and `.stdout`/`.stderr` pipes capture its output.
    // Why:      The tests read the probe's status, printed numbers and log lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(PROBE_PROGRAM, args, { stdio: ['ignore', 'pipe', 'pipe'] });
    // ```
    let mut child = Command::new(PROBE_PROGRAM)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| return format!("the probe could not be started: {error}"))?;
    // `let began = Instant::now();` starts the deadline's clock.
    let began = Instant::now();
    // `loop { ... }` checks for the child's end until the deadline.
    loop {
        // What:     `child.try_wait()` answers `Ok(Some(status))` when the child ended, `Ok(None)` while it runs.
        // Why:      The wait must not block past the deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = child.exitCode; if (status !== null) break;
        // ```
        let child_status = child
            .try_wait()
            .map_err(|error| return format!("the probe's status could not be read: {error}"))?;
        if let Some(ended_status) = child_status {
            return collect_output(child, ended_status);
        }
        // What:     `if began.elapsed() >= deadline` kills and reaps a child that outlived its bound.
        // Why:      No test waits forever, and no probe process stays behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (performance.now() - began >= deadline) { child.kill(); child.wait(); throw new Error('timed out'); }
        // ```
        if began.elapsed() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!(
                "the probe did not end within {deadline:?}: {arguments:?}"
            ));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
///     Reads the ended child's pipes into an `Output`.
///     `child` is the ended process and `status` its exit status.
/// Why:
///     The tests print the probe's words when an assertion fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectOutput(child: ChildProcess, status: ExitStatus): Output;
/// ```
fn collect_output(
    mut child: Child,
    status: std::process::ExitStatus,
) -> Result<Output, String> {
    // What:     `Vec::new()` is the buffer for each pipe; `child.stdout.take()` takes the pipe end from the child.
    // Why:      The child ended, and its output waits in the pipes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout = []; const stderr = [];
    // ```
    let mut stdout: Vec<u8> = Vec::new();
    let mut stderr: Vec<u8> = Vec::new();
    // What:     `if let Some(mut pipe) = child.stdout.take()` reads the standard output pipe to its end.
    // Why:      The probe's printed numbers are in that pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (child.stdout) stdout.push(...child.stdout.readAll());
    // ```
    if let Some(mut pipe) = child.stdout.take() {
        pipe.read_to_end(&mut stdout).map_err(|error| {
            return format!("the probe's standard output could not be read: {error}");
        })?;
    }
    // `if let Some(mut pipe) = child.stderr.take()` reads the standard error pipe to its end.
    if let Some(mut pipe) = child.stderr.take() {
        pipe.read_to_end(&mut stderr).map_err(|error| {
            return format!("the probe's standard error could not be read: {error}");
        })?;
    }
    return Ok(Output {
        status,
        stdout,
        stderr,
    });
}

/// What:
///     Makes a disposable folder under Cargo's test folder and copies the probe into it as the helper program.
/// Why:
///     The keeper starts its helper from the server program's folder under the fixed helper name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderWithStandInHelper(): TempDir;
/// ```
fn folder_with_stand_in_helper() -> tempfile::TempDir {
    // What:     `Path::new(env!("CARGO_TARGET_TMPDIR"))` is Cargo's test folder;
    //           `Builder::new().prefix(...).tempdir_in(...)` makes a fresh folder under it.
    // Why:      The helper copy and scenario files live under the build directory, not `/tmp`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mkdtempSync(path.join(targetTmpDir, 'server-memory-locking-'));
    // ```
    let folder = Builder::new()
        .prefix("server-memory-locking-")
        .tempdir_in(Path::new(env!("CARGO_TARGET_TMPDIR")))
        .expect("a test folder under the build directory");
    // `folder.path().join(HELPER_NAME)` is the name beside the server program the keeper looks for.
    let helper_path = folder.path().join(HELPER_NAME);
    // What:     `std::fs::copy(PROBE_PROGRAM, &helper_path)` copies the probe program there; `&helper_path` lends the path.
    // Why:      The keeper runs that file as its helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // copyFileSync(PROBE_PROGRAM, helperPath);
    // ```
    std::fs::copy(PROBE_PROGRAM, &helper_path).expect("copy the probe as the stand-in helper");
    // What:     `std::fs::set_permissions(&helper_path, Permissions::from_mode(0o755))` makes the copy executable.
    // Why:      A copied file must be executable before the keeper can start it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(helperPath, 0o755);
    // ```
    std::fs::set_permissions(&helper_path, std::fs::Permissions::from_mode(0o755))
        .expect("make the copied stand-in helper executable");
    return folder;
}

/// What:
///     Reads one `key=value` number from the line of `stdout` that begins with `line_prefix`.
/// Why:
///     The probe prints each pass's numbers as words the tests read without guessing positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printedNumber(stdout: string, linePrefix: string, key: string): number;
/// ```
fn printed_number(
    stdout: &str,
    line_prefix: &str,
    key: &str,
) -> u64 {
    // What:     `stdout.lines().find(|line| line.starts_with(line_prefix))` takes the wanted line.
    // Why:      The probe prints one line per pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = stdout.split('\n').find((line) => line.startsWith(linePrefix));
    // ```
    let Some(line) = stdout
        .lines()
        .find(|line| return line.starts_with(line_prefix))
    else {
        panic!("the probe printed no line starting {line_prefix:?}; stdout was:\n{stdout}");
    };
    // What:     `format!("{key}=")` is the prefix before the number.
    // Why:      The key names which number on the line to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = `${key}=`;
    // ```
    let marker = format!("{key}=");
    // What:     `line.split_whitespace().find_map(|word| word.strip_prefix(&marker))` finds the word with the key.
    // Why:      The probe writes `key=value` words separated by spaces.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const word = line.split(/\s+/).find((word) => word.startsWith(marker));
    // ```
    let Some(number_text) = line
        .split_whitespace()
        .find_map(|word| return word.strip_prefix(&marker))
    else {
        panic!("the probe's line {line:?} has no {key}= number");
    };
    // `number_text.parse::<u64>().expect(...)` reads the number or fails naming it.
    return number_text.parse::<u64>().unwrap_or_else(|error| {
        panic!("the probe's {key}= value {number_text:?} is not a number: {error}")
    });
}

/// What:
///     Checks that the private-page locking on the main thread lets a full lock limit grow the stack.
/// Why:
///     The kernel refuses to grow a locked stack past `RLIMIT_MEMLOCK`,
///     which ends the server with SIGSEGV.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a full limit with the stack locked keeps running', () => { });
/// ```
#[test]
fn private_pages_on_the_main_thread_survive_an_used_up_lock_limit() {
    // `let outcome = run_probe_before_deadline(...).expect(...)` runs the main-thread probe.
    let outcome = run_probe_before_deadline(&["--private-pages-on-main-thread"], PROBE_DEADLINE)
        .expect("the private-pages probe ended");
    // What:     `assert!(outcome.status.success(), ..., stderr)` requires the probe's normal end after using its stack.
    // Why:      Without the fix the probe dies by SIGSEGV while growing the locked stack.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(outcome.status, 0, outcome.stderr);
    // ```
    assert!(
        outcome.status.success(),
        "the main-thread probe ended with {}: {}",
        outcome.status,
        String::from_utf8_lossy(&outcome.stderr)
    );
}

/// What:
///     Checks that a page mapped again at a reused address is locked by the next pass.
/// Why:
///     Remembered addresses hide new pages at the same address from locking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a reused address is locked again', () => { });
/// ```
#[test]
fn a_page_mapped_again_at_a_reused_address_is_locked() {
    // `let outcome = run_probe_before_deadline(&["--reused-address-scenario"], PROBE_DEADLINE)` runs the scenario.
    let outcome = run_probe_before_deadline(&["--reused-address-scenario"], PROBE_DEADLINE)
        .expect("the reused-address probe ended");
    // What:     `assert!(outcome.status.success(), ...)` requires the probe's normal end.
    // Why:      A failed mapping or pass must be reported with its words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(outcome.status, 0, outcome.stderr);
    // ```
    assert!(
        outcome.status.success(),
        "the reused-address probe ended with {}: {}",
        outcome.status,
        String::from_utf8_lossy(&outcome.stderr)
    );
    // `let stdout = String::from_utf8_lossy(&outcome.stdout);` reads the probe's printed numbers.
    let stdout = String::from_utf8_lossy(&outcome.stdout);
    // What:     `printed_number(&stdout, "locked_kb=", "locked_kb")` reads the locked kilobytes from `smaps`.
    // Why:      With the old remembered address the new page's `Locked:` value is zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const locked = Number(stdout.match(/locked_kb=(\d+)/)[1]);
    // ```
    let locked_kilobytes = printed_number(&stdout, "locked_kb=", "locked_kb");
    // What:     `assert!(locked_kilobytes > 0, ...)` requires at least one locked kilobyte for the mapping.
    // Why:      A zero means the new page at the reused address was skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(locked > 0, `locked_kb=${locked}`);
    // ```
    assert!(
        locked_kilobytes > 0,
        "the page mapped again at the reused address reports Locked: {locked_kilobytes} kB"
    );
}

/// What:
///     Checks that a stand-in helper refusing every range does not loop and holds nothing.
/// Why:
///     The old restart loop asked a refusing helper again and again without a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a helper refusing every range returns and holds nothing', () => { });
/// ```
#[test]
fn a_helper_refusing_every_range_returns_and_holds_nothing() {
    // `let folder = folder_with_stand_in_helper();` makes the folder with the copied stand-in.
    let folder = folder_with_stand_in_helper();
    // What:     `folder.path().to_str().expect(...)` gives the folder as text for the probe's argument.
    // Why:      `Command` arguments are text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folderText = folder.path;
    // ```
    let folder_text = folder
        .path()
        .to_str()
        .expect("the test folder is valid text");
    // What:     `run_probe_before_deadline(&["--held-pages-scenario", folder_text, "refuse-all"], ...)` runs it.
    // Why:      The deadline turns the old endless restart into a failed test instead of a hang.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = runProbeBeforeDeadline(['--held-pages-scenario', folderText, 'refuse-all'], HELD_PAGES_DEADLINE);
    // ```
    let outcome = run_probe_before_deadline(
        &["--held-pages-scenario", folder_text, "refuse-all"],
        HELD_PAGES_DEADLINE,
    )
    .expect("the refusing-everything scenario ended within its deadline");
    // `assert!(outcome.status.success(), ...)` requires a normal end.
    assert!(
        outcome.status.success(),
        "the refusing-everything scenario ended with {}: {}",
        outcome.status,
        String::from_utf8_lossy(&outcome.stderr)
    );
    // `let stdout = String::from_utf8_lossy(&outcome.stdout);` reads the printed pass numbers.
    let stdout = String::from_utf8_lossy(&outcome.stdout);
    // What:     `printed_number(&stdout, "first ", "total")` and `printed_number(&stdout, "second ", "total")` read totals.
    // Why:      A helper refusing every range must leave no byte held in either pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(printedNumber(stdout, 'first ', 'total'), 0); assert.equal(printedNumber(stdout, 'second ', 'total'), 0);
    // ```
    assert_eq!(printed_number(&stdout, "first ", "total"), 0);
    assert_eq!(printed_number(&stdout, "second ", "total"), 0);
    // `let stderr = String::from_utf8_lossy(&outcome.stderr);` reads the log lines.
    let stderr = String::from_utf8_lossy(&outcome.stderr);
    // What:     `stderr.split(PASS_MARKER)` cuts the log at the marker between the passes.
    // Why:      The second pass must not name the left-out pages again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [beforeMarker, afterMarker] = stderr.split(PASS_MARKER);
    // ```
    let parts: Vec<&str> = stderr.split(PASS_MARKER).collect();
    // What:     `assert_eq!(parts.len(), 2, ...)` requires the marker once.
    // Why:      A missing marker means the scenario did not reach its second pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(parts.length, 2);
    // ```
    assert_eq!(
        parts.len(),
        2,
        "the scenario did not write its pass marker: {stderr}"
    );
    // What:     `parts[0].matches("are left out").count()` counts first-pass left-out lines;
    //           `parts[1].matches("are left out").count()` counts second-pass ones.
    // Why:      A refused range is named in the first pass and must not be named again in the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(parts[0].includes('are left out')); assert.equal(count(parts[1], 'are left out'), 0);
    // ```
    assert!(
        parts[0].contains("are left out"),
        "the refused ranges were not named in the first pass: {stderr}"
    );
    assert_eq!(
        parts[1].matches("are left out").count(),
        0,
        "the refused ranges were named again in the second pass: {stderr}"
    );
}

/// What:
///     Checks that a stand-in helper refusing one range of several keeps the other ranges held
///     and names the refused one once.
/// Why:
///     The old restart released the ranges already held and then looped on the one bad range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a helper refusing one range keeps the others', () => { });
/// ```
#[test]
fn a_helper_refusing_one_range_of_several_keeps_the_others_and_names_it_once() {
    // `let folder = folder_with_stand_in_helper();` makes the folder with the copied stand-in.
    let folder = folder_with_stand_in_helper();
    // `let folder_text = folder.path().to_str().expect(...);` gives the folder as text for the probe.
    let folder_text = folder
        .path()
        .to_str()
        .expect("the test folder is valid text");
    // What:     `run_probe_before_deadline` runs the refuse-one scenario with the deadline.
    // Why:      The old code loops forever on the bad range after dropping the held ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = runProbeBeforeDeadline(['--held-pages-scenario', folderText, 'refuse-one'], HELD_PAGES_DEADLINE);
    // ```
    let outcome = run_probe_before_deadline(
        &["--held-pages-scenario", folder_text, "refuse-one"],
        HELD_PAGES_DEADLINE,
    )
    .expect("the refusing-one scenario ended within its deadline");
    // `assert!(outcome.status.success(), ...)` requires a normal end.
    assert!(
        outcome.status.success(),
        "the refusing-one scenario ended with {}: {}",
        outcome.status,
        String::from_utf8_lossy(&outcome.stderr)
    );
    // `let stdout = String::from_utf8_lossy(&outcome.stdout);` reads the printed pass numbers.
    let stdout = String::from_utf8_lossy(&outcome.stdout);
    // What:     `printed_number(&stdout, "first ", "total")` is the bytes the other ranges held.
    // Why:      The other ranges must stay held when one range is refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstTotal = printedNumber(stdout, 'first ', 'total'); assert.ok(firstTotal > 0);
    // ```
    let first_total = printed_number(&stdout, "first ", "total");
    assert!(
        first_total > 0,
        "the ranges the helper accepted were not held: {stdout}\n{}",
        String::from_utf8_lossy(&outcome.stderr)
    );
    // `let second_total = printed_number(&stdout, "second ", "total");` is the bytes held after the second pass.
    let second_total = printed_number(&stdout, "second ", "total");
    // What:     `assert!(second_total >= first_total, ...)` requires the held ranges not to be let go.
    // Why:      A restart that dropped the helpers would lose the accepted ranges.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(secondTotal >= firstTotal);
    // ```
    assert!(
        second_total >= first_total,
        "the second pass let go of held ranges: first {first_total}, second {second_total}; {}",
        String::from_utf8_lossy(&outcome.stderr)
    );
    // `let stderr = String::from_utf8_lossy(&outcome.stderr);` reads the log lines.
    let stderr = String::from_utf8_lossy(&outcome.stderr);
    // What:     `stderr.split(PASS_MARKER).collect()` cuts the log at the marker between the passes.
    // Why:      The refused range must be named in the first pass and not again in the second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = stderr.split(PASS_MARKER);
    // ```
    let parts: Vec<&str> = stderr.split(PASS_MARKER).collect();
    // `assert_eq!(parts.len(), 2, ...)` requires the marker once.
    assert_eq!(
        parts.len(),
        2,
        "the scenario did not write its pass marker: {stderr}"
    );
    // What:     `assert_eq!(parts[0].matches("are left out").count(), 1, ...)` requires the refused range named once.
    // Why:      A refused range is named once, not once per retry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(count(parts[0], 'are left out'), 1);
    // ```
    assert_eq!(
        parts[0].matches("are left out").count(),
        1,
        "the refused range was not named exactly once in the first pass: {stderr}"
    );
    // `assert_eq!(parts[1].matches("are left out").count(), 0, ...)` requires no name in the second pass.
    assert_eq!(
        parts[1].matches("are left out").count(),
        0,
        "the refused range was named again in the second pass: {stderr}"
    );
}

/// What:
///     Checks that a keeper pass holding nothing new and losing nothing writes no summary line.
/// Why:
///     The log lives in memory,
///     so a browser file change with no window must not grow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a quiet pass writes no line', () => { });
/// ```
#[test]
fn a_pass_holding_nothing_new_and_losing_nothing_writes_no_line() {
    // `let folder = folder_with_stand_in_helper();` makes the folder with the copied accept-all helper.
    let folder = folder_with_stand_in_helper();
    // `let folder_text = folder.path().to_str().expect(...);` gives the folder as text for the probe.
    let folder_text = folder
        .path()
        .to_str()
        .expect("the test folder is valid text");
    // What:     `run_probe_before_deadline(&["--keeper-log-scenario", folder_text], ...)` runs the log scenario.
    // Why:      The scenario prints how many summary lines each keeper pass added.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = runProbeBeforeDeadline(['--keeper-log-scenario', folderText], KEEPER_LOG_DEADLINE);
    // ```
    let outcome =
        run_probe_before_deadline(&["--keeper-log-scenario", folder_text], KEEPER_LOG_DEADLINE)
            .expect("the keeper-log scenario ended within its deadline");
    // `assert!(outcome.status.success(), ...)` requires a normal end.
    assert!(
        outcome.status.success(),
        "the keeper-log scenario ended with {}: {}",
        outcome.status,
        String::from_utf8_lossy(&outcome.stderr)
    );
    // `let stdout = String::from_utf8_lossy(&outcome.stdout);` reads the printed per-pass counts.
    let stdout = String::from_utf8_lossy(&outcome.stdout);
    // What:     `stdout.lines().find(|line| line.starts_with("summary_counts="))` takes the counts line.
    // Why:      The probe prints one line with the counts of all passes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = stdout.split('\n').find((line) => line.startsWith('summary_counts='));
    // ```
    let Some(line) = stdout
        .lines()
        .find(|line| return line.starts_with("summary_counts="))
    else {
        panic!("the probe printed no summary_counts line; stdout was:\n{stdout}");
    };
    // What:     `line.strip_prefix("summary_counts=").expect(...)` takes the counts' text.
    // Why:      Each number is one pass's summary line count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counts = line.slice('summary_counts='.length).split(' ').map(Number);
    // ```
    let counts_text = line
        .strip_prefix("summary_counts=")
        .expect("the summary counts line has its key");
    let counts: Vec<usize> = counts_text
        .split_whitespace()
        .map(|word| return word.parse::<usize>().expect("a summary count is a number"))
        .collect();
    // What:     `assert!(!counts.is_empty() && counts[0] > 0, ...)` requires the first pass to write its line.
    // Why:      The first pass holds new pages, so it must still log one summary line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(counts.length > 0 && counts[0] > 0, `counts=${counts}`);
    // ```
    assert!(
        !counts.is_empty() && counts[0] > 0,
        "the first pass wrote no summary line: counts {counts:?}"
    );
    // What:     `assert!(counts.iter().skip(1).any(|count| *count == 0), ...)` requires a later quiet pass to write none.
    // Why:      Without the fix every pass writes one summary line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.ok(counts.slice(1).some((count) => count === 0), `counts=${counts}`);
    // ```
    assert!(
        counts.iter().skip(1).any(|count| return *count == 0),
        "every later pass wrote a summary line: counts {counts:?}"
    );
}
