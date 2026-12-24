//! What:
//!  The inert native stand-in program for the btrfs host command fixture tests.
//! Why:
//!  The captured TypeScript cases used Node stand-ins;
//!  this helper replays the same ordered stream steps,
//!  exit code and signal without Node,
//!  a shell script,
//!  a real Btrfs operation or a host service.
//!  A scenario is read as JSON from the environment and the child's argument
//!  words are recorded when the test asks for a call file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const scenario = JSON.parse(readFileSync(process.env.BTRFS_HOST_COMMAND_STAND_IN_SCENARIO, 'utf8'));
//! for (const step of scenario.steps) fs.writeSync(step.stream === 'stderr' ? 2 : 1, step.text);
//! process.exitCode = scenario.exitCode ?? 0;
//! ```

/// Import rustix process calls for a fixture that ends by signal.
///
/// What:
///  `getpid` names this process and `kill_process` sends the scenario signal;
///  the sibling `libc::kill` is not in the crate's dependency list.
/// Why:
///  one captured case ends its child by SIGTERM.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, scenario.signal);
/// ```
use rustix::process::{
    Signal,
    getpid,
    kill_process,
};
/// Import serde's derive for the typed scenario record.
///
/// What:
///  `Deserialize` reads the JSON scenario fields;
///  the sibling raw `Value` would look up every field at each use.
/// Why:
///  the stand-in's scenario shape stays typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scenario = { steps: Step[]; exitCode?: number; signal?: string };
/// ```
use serde::Deserialize;
/// Import file reading,
/// appending and writing for calls and process ids.
///
/// What:
///  `read_to_string` loads the scenario,
///  `OpenOptions` appends call records,
///  `write` records a descendant process number;
///  the sibling `File::open` cannot create the call file.
/// Why:
///  each test case owns fresh files under its disposable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    read_to_string,
    write,
};
/// Import standard I/O traits for writing scenario chunks.
///
/// What:
///  `Write` writes raw bytes to stdout or stderr and flushes them;
///  the sibling `print!` would decode text and add no raw byte support.
/// Why:
///  a fixture can send arbitrary bytes and split chunks between delays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
use std::io::{
    self,
    Write,
};
/// Import path types for the scenario and call files.
///
/// What:
///  `PathBuf` owns the environment-provided file paths;
///  the sibling `&str` would borrow temporary strings.
/// Why:
///  files are named by absolute paths in the test environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scenarioPath = process.env.BTRFS_HOST_COMMAND_STAND_IN_SCENARIO;
/// ```
use std::path::PathBuf;
/// Import `ExitCode` for the stand-in status.
///
/// What:
///  returning `ExitCode` sets the process status without skipping destructors;
///  the sibling `process::exit` would skip flushing.
/// Why:
///  the wrapper reads this process's exit code or signal as its own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = scenario.exitCode ?? 0;
/// ```
use std::process::{
    Command,
    ExitCode,
};
/// Import the duration type for delayed stream steps.
///
/// What:
///  `Duration` gives the sleep step a typed span;
///  the sibling raw milliseconds would be an unnamed number.
/// Why:
///  a marker split across chunks needs a delay between writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, step.sleepMilliseconds));
/// ```
use std::time::Duration;

/// The scenario variable that names the JSON file for one case.
///
/// What:
///  `SCENARIO_VARIABLE` is the environment name the test sets;
///  the sibling hard-coded file path would collide between threaded tests.
/// Why:
///  each case passes its own disposable scenario path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCENARIO_VARIABLE = 'BTRFS_HOST_COMMAND_STAND_IN_SCENARIO';
/// ```
const SCENARIO_VARIABLE: &str = "BTRFS_HOST_COMMAND_STAND_IN_SCENARIO";

/// The optional variable that names the file receiving the descendant process number.
///
/// What:
///  `DESCENDANT_PID_VARIABLE` lets a cleanup test find the descendant it started;
///  the sibling printing the number to stdout would change the child stream.
/// Why:
///  the test needs the process number without changing expected output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESCENDANT_PID_VARIABLE = 'BTRFS_HOST_COMMAND_STAND_IN_DESCENDANT_PID';
/// ```
const DESCENDANT_PID_VARIABLE: &str = "BTRFS_HOST_COMMAND_STAND_IN_DESCENDANT_PID";

/// The optional variable that names the file receiving this process's number.
///
/// What:
///  `PID_VARIABLE` lets a cleanup test see the child it started;
///  the sibling printing the number would change the child stream.
/// Why:
///  the wrapper may end the child after a broken output pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PID_VARIABLE = 'BTRFS_HOST_COMMAND_STAND_IN_PID';
/// ```
const PID_VARIABLE: &str = "BTRFS_HOST_COMMAND_STAND_IN_PID";

/// Write this process's number to the optional pid file.
///
/// What:
///  returns `Result<(), String>` so a write failure ends the helper;
///  the sibling ignoring the error would let a cleanup test wait forever.
/// Why:
///  the test checks the wrapper ended the child after a stream failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.env.PID_VARIABLE) writeFileSync(process.env.PID_VARIABLE, String(process.pid));
/// ```
fn record_pid() -> Result<(), String> {
    // What: read the optional pid file path.
    // Why:  only cleanup tests ask for the number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pidPath = process.env.BTRFS_HOST_COMMAND_STAND_IN_PID;
    // ```
    let pid_path: String = match std::env::var(PID_VARIABLE) {
        Ok(text) => text,
        Err(_) => return Ok(()),
    };
    // What: write the decimal process number.
    // Why:  the test polls that number until the process is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(pidPath, String(process.pid));
    // ```
    if let Err(error) = write(pid_path, getpid().as_raw_pid().to_string()) {
        return Err(error.to_string());
    }
    return Ok(());
}

/// One repeated text rule in a scenario step.
///
/// What:
///  `text` is repeated `count` times;
///  the sibling storing eight million bytes in JSON would bloat the fixture.
/// Why:
///  the large output case exceeds the shared capture limit compactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { text: '0123456789abcdef', count: 524352 }
/// ```
#[derive(Debug, Deserialize)]
struct BtrfsHostCommandStandInRepeat {
    /// The text written once per repetition.
    text: String,
    /// How many times the text is written.
    count: usize,
}

/// One ordered stream step of a scenario.
///
/// What:
///  `stream` chooses standard output or error,
///  `text`,
///  `bytes` and `repeat` choose the bytes,
///  and `sleep_milliseconds` waits before the write;
///  the sibling one field per step kind would make every fixture carry all fields.
/// Why:
///  a case can split a marker across delayed chunks or write arbitrary bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { stream: 'stdout', text: '...', sleepMilliseconds: 80 }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BtrfsHostCommandStandInStep {
    /// The stream word,
    /// `stdout` when absent and `stderr` when named.
    stream: Option<String>,
    /// Text written to the stream as UTF-8.
    text: Option<String>,
    /// Raw bytes written to the stream.
    bytes: Option<Vec<u8>>,
    /// A repeated text rule written to the stream.
    repeat: Option<BtrfsHostCommandStandInRepeat>,
    /// Milliseconds to wait before writing this step.
    sleep_milliseconds: Option<u64>,
}

/// The whole recorded behavior of one stand-in invocation.
///
/// What:
///  `steps` are written in order,
///  `exit_code` is the status unless `signal` ends the process,
///  and `spawn_descendant_holding_output_milliseconds` starts a helper that
///  keeps inherited pipes open after this process exits;
///  the sibling separate scenarios would duplicate the runner.
/// Why:
///  the fixture corpus and cleanup tests share one native helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { steps: [], exitCode: 0, signal: null, spawnDescendantHoldingOutputMilliseconds: null }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BtrfsHostCommandStandInScenario {
    /// Ordered output steps.
    #[serde(default)]
    steps: Vec<BtrfsHostCommandStandInStep>,
    /// Exit status after all steps when no signal ends the process.
    #[serde(default)]
    exit_code: i32,
    /// Optional Node-style signal name that ends this process.
    signal: Option<String>,
    /// Optional span for a descendant that inherits this process's output.
    spawn_descendant_holding_output_milliseconds: Option<u64>,
}

/// Read the optional descendant sleep mode that keeps inherited output open.
///
/// What:
///  returns the milliseconds when this process was started as a descendant;
///  the sibling reading the scenario would fail because descendants have none.
/// Why:
///  the descendant only sleeps and exits after the wrapper stopped reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const descendantSleep = Number(process.env.BTRFS_HOST_COMMAND_STAND_IN_DESCENDANT_SLEEP_MS ?? NaN);
/// ```
fn descendant_sleep_milliseconds() -> Option<u64> {
    // What: read the descendant sleep variable as a number.
    // Why:  its presence marks the helper instance that holds the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = process.env.BTRFS_HOST_COMMAND_STAND_IN_DESCENDANT_SLEEP_MS;
    // ```
    let raw: String = match std::env::var("BTRFS_HOST_COMMAND_STAND_IN_DESCENDANT_SLEEP_MS") {
        Ok(text) => text,
        Err(_) => return None,
    };
    // What: parse the milliseconds as an unsigned number.
    // Why:  a malformed value would otherwise silently mean zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return raw === undefined ? undefined : Number(raw);
    // ```
    return match raw.parse::<u64>() {
        Ok(milliseconds) => Some(milliseconds),
        Err(_) => None,
    };
}

/// Map one Node-style signal name to a rustix signal.
///
/// What:
///  returns `Option<Signal>` because fixtures name only the common signals;
///  the sibling panicking on unknown names would change output.
/// Why:
///  a signal step ends the stand-in the way Node's `process.kill` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// os.constants.signals[name]
/// ```
fn signal_of_name(name: &str) -> Option<Signal> {
    // What: map the signal names fixtures use.
    // Why:  only these names appear in captured scenarios.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (name) { case 'SIGTERM': return SIGTERM; case 'SIGKILL': return SIGKILL; case 'SIGINT': return SIGINT; }
    // ```
    return match name {
        "SIGTERM" => Some(Signal::TERM),
        "SIGKILL" => Some(Signal::KILL),
        "SIGINT" => Some(Signal::INT),
        _ => None,
    };
}

/// Append one JSON array of the argument words when the call file is named.
///
/// What:
///  returns `Result<(), String>` so a failed record can end the helper;
///  the sibling ignoring the error would let a fixture pass without its call record.
/// Why:
///  the captured corpus checks the exact argument words the wrapper passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(callsPath, JSON.stringify(process.argv.slice(2)) + '\n');
/// ```
fn record_call() -> Result<(), String> {
    // What: read the optional call file path.
    // Why:  a test that does not compare calls leaves the variable unset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const callsPath = process.env.BTRFS_HOST_COMMAND_STAND_IN_CALLS;
    // ```
    let calls_path: String = match std::env::var("BTRFS_HOST_COMMAND_STAND_IN_CALLS") {
        Ok(text) => text,
        Err(_) => return Ok(()),
    };
    // What: collect every word after this program's own path.
    // Why:  Node's process.argv.slice(2) excludes the runtime and script names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let argument_words: Vec<String> = std::env::args().skip(1).collect();
    // What: serialize the array as one JSON line.
    // Why:  the test parses one call per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = JSON.stringify(args) + '\n';
    // ```
    let line: String = match serde_json::to_string(&argument_words) {
        Ok(text) => text,
        Err(error) => return Err(error.to_string()),
    };
    // What: open the call file for append, creating it when absent.
    // Why:  several stand-in runs can append to the same case record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // appendFileSync(callsPath, line);
    // ```
    let mut file = match OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path)
    {
        Ok(file) => file,
        Err(error) => return Err(error.to_string()),
    };
    // What: write the JSON line and its newline.
    // Why:  each line is one complete JSON document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // file.writeSync(line); file.writeSync('\n');
    // ```
    if let Err(error) = file
        .write_all(line.as_bytes())
        .and_then(|_| return file.write_all(b"\n"))
    {
        return Err(error.to_string());
    }
    return Ok(());
}

/// Write one scenario step to its chosen stream.
///
/// What:
///  returns `Result<(), String>` because a broken stream ends the helper;
///  the sibling ignoring errors could make a fixture see short output.
/// Why:
///  steps are written in scenario order and flushed before the next delay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeSync(fd, step.text);
/// ```
fn write_step(
    step: &BtrfsHostCommandStandInStep,
    standard_output: &mut dyn Write,
    standard_error: &mut dyn Write,
) -> Result<(), String> {
    // What: read the optional delay before this step's bytes.
    // Why:  a marker split across chunks needs distinct writes separated in time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (step.sleepMilliseconds) await sleep(step.sleepMilliseconds);
    // ```
    if let Some(milliseconds) = step.sleep_milliseconds {
        std::thread::sleep(Duration::from_millis(milliseconds));
    }
    // What: choose standard error when the step names it and standard output otherwise.
    // Why:  the paired branch keeps both streams separate while writing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fd = step.stream === 'stderr' ? 2 : 1;
    // ```
    let writer: &mut dyn Write = if step.stream.as_deref() == Some("stderr") {
        standard_error
    } else {
        standard_output
    };
    // What: write a repeated text rule when present.
    // Why:  the large output case repeats one block many times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < step.repeat.count; i++) write(step.repeat.text);
    // ```
    if let Some(repeat) = step.repeat.as_ref() {
        for _index in 0..repeat.count {
            if let Err(error) = writer.write_all(repeat.text.as_bytes()) {
                return Err(error.to_string());
            }
        }
    } else if let Some(bytes) = step.bytes.as_ref() {
        // What: write raw bytes when the step names them.
        // Why:  invalid UTF-8 output must cross the wrapper unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // write(Buffer.from(step.bytes));
        // ```
        if let Err(error) = writer.write_all(bytes.as_slice()) {
            return Err(error.to_string());
        }
    } else if let Some(text) = step.text.as_ref() {
        // What: write UTF-8 text when the step names text.
        // Why:  ordinary captured steps use text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // write(step.text);
        // ```
        if let Err(error) = writer.write_all(text.as_bytes()) {
            return Err(error.to_string());
        }
    }
    // What: flush the stream after every step.
    // Why:  the wrapper sees each chunk between delayed steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.fsyncSync(fd);
    // ```
    if let Err(error) = writer.flush() {
        return Err(error.to_string());
    }
    return Ok(());
}

/// Start one descendant that inherits this process's output streams.
///
/// What:
///  spawns this executable with the descendant sleep variable and records its
///  process number when the test names a pid file;
///  the sibling waiting for it would keep the child's own pipes open until it ends.
/// Why:
///  the cleanup control checks that a helper holding an output pipe does not hold
///  the wrapper past the shared drain bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const descendant = spawn(process.execPath, [__filename], { env: { ...process.env, DESCENDANT_SLEEP_MS: ms } });
/// ```
fn spawn_descendant(milliseconds: u64) -> Result<(), String> {
    // What: find this executable path to start another copy of the helper.
    // Why:  a standalone native helper needs no shell word or script path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = process.execPath;
    // ```
    let executable: PathBuf = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => return Err(error.to_string()),
    };
    // What: start the descendant with the sleep variable and inherited streams.
    // Why:  holding standard output and error open is the behavior under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(executable, [], { env: { ...process.env, DESCENDANT_SLEEP_MS: String(milliseconds) }, stdio: 'inherit' });
    // ```
    let child = match Command::new(executable)
        .env(
            "BTRFS_HOST_COMMAND_STAND_IN_DESCENDANT_SLEEP_MS",
            milliseconds.to_string(),
        )
        .spawn()
    {
        Ok(child) => child,
        Err(error) => return Err(error.to_string()),
    };
    // What: read the optional file where the test wants the descendant process number.
    // Why:  the test waits for the descendant to be gone without guessing its number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pidPath = process.env.BTRFS_HOST_COMMAND_STAND_IN_DESCENDANT_PID;
    // ```
    if let Ok(pid_path) = std::env::var(DESCENDANT_PID_VARIABLE) {
        // What: write the child's process number as decimal text.
        // Why:  the test polls that process number until it exits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFileSync(pidPath, String(descendant.pid));
        // ```
        if let Err(error) = write(pid_path, child.id().to_string()) {
            return Err(error.to_string());
        }
    }
    return Ok(());
}

/// Apply the scenario's final signal or exit status.
///
/// What:
///  returns `ExitCode` after either signalling this process or returning the scenario's numeric status;
///  the sibling `process::exit` would skip stream flushing.
/// Why:
///  a signal step must leave an exit status with no code for the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (scenario.signal) { process.kill(process.pid, scenario.signal); await sleep(1000); }
/// process.exitCode = scenario.exitCode ?? 0;
/// ```
fn finish_scenario(scenario: &BtrfsHostCommandStandInScenario) -> ExitCode {
    // What: end by signal when the scenario names one.
    // Why:  the wrapper answers one for a signal-ended child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (scenario.signal) process.kill(process.pid, scenario.signal);
    // ```
    if let Some(name) = scenario.signal.as_deref() {
        let Some(signal) = signal_of_name(name) else {
            return ExitCode::from(2);
        };
        let _sent: Result<(), rustix::io::Errno> = kill_process(getpid(), signal);
        // What: give the signal time to end this process when it is not blocked.
        // Why:  returning before delivery could let the wrapper read a normal exit instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await sleep(1000);
        // ```
        std::thread::sleep(Duration::from_secs(1));
        return ExitCode::from(1);
    }
    // What: narrow the numeric exit status to the byte `ExitCode::from` takes.
    // Why:  the fixtures use statuses zero through seven.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exitCode = scenario.exitCode ?? 0;
    // ```
    return ExitCode::from(u8::try_from(scenario.exit_code).unwrap_or(1));
}

/// Run the stand-in scenario from the environment.
///
/// What:
///  returns the process status and writes recorded calls and scenario steps;
///  the sibling ignoring a bad environment would make a fixture look like a different case instead of failing loudly.
/// Why:
///  this is the native executable the Rust fixture replay starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scenario = JSON.parse(readFileSync(process.env.BTRFS_HOST_COMMAND_STAND_IN_SCENARIO, 'utf8'));
/// ```
fn main() -> ExitCode {
    // What: a descendant instance only sleeps and exits after the drain bound.
    // Why:  its inherited streams keep the child's pipes open after the child exits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (descendantSleep !== undefined) { await sleep(descendantSleep); return 0; }
    // ```
    if let Some(milliseconds) = descendant_sleep_milliseconds() {
        std::thread::sleep(Duration::from_millis(milliseconds));
        return ExitCode::SUCCESS;
    }
    // What: write this process's number when a cleanup test asks for it.
    // Why:  the test needs the child number to check the wrapper ended it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.BTRFS_HOST_COMMAND_STAND_IN_PID) writeFileSync(..., String(process.pid));
    // ```
    if let Err(_message) = record_pid() {
        return ExitCode::from(2);
    }
    // What: read the scenario file named by the environment.
    // Why:  every fixture case writes its own scenario document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scenarioPath = process.env.SCENARIO_VARIABLE;
    // ```
    let scenario_path: PathBuf = match std::env::var(SCENARIO_VARIABLE) {
        Ok(text) => PathBuf::from(text),
        Err(_) => return ExitCode::from(2),
    };
    // What: load and parse the scenario document.
    // Why:  a malformed document means this invocation cannot replay its case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scenario = JSON.parse(readFileSync(scenarioPath, 'utf8'));
    // ```
    let text: String = match read_to_string(scenario_path) {
        Ok(text) => text,
        Err(_) => return ExitCode::from(2),
    };
    let scenario: BtrfsHostCommandStandInScenario = match serde_json::from_str(text.as_str()) {
        Ok(scenario) => scenario,
        Err(_) => return ExitCode::from(2),
    };
    // What: record the child's argument words when the test asks for them.
    // Why:  the reference cases compare the exact words the wrapper passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.BTRFS_HOST_COMMAND_STAND_IN_CALLS) appendFileSync(...);
    // ```
    if let Err(_message) = record_call() {
        return ExitCode::from(2);
    }
    // What: lock both standard streams once for the ordered steps.
    // Why:  steps write sequentially and flush between chunks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = process.stdout; const err = process.stderr;
    // ```
    let standard_output = io::stdout();
    let mut output_lock = standard_output.lock();
    let standard_error = io::stderr();
    let mut error_lock = standard_error.lock();
    // What: write every scenario step in order.
    // Why:  the step order decides stdout, stderr and split-chunk behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const step of scenario.steps) await writeStep(step);
    // ```
    for step in scenario.steps.as_slice() {
        if let Err(_message) = write_step(step, &mut output_lock, &mut error_lock) {
            return ExitCode::from(2);
        }
    }
    // What: start the inherited-stream descendant when the scenario asks.
    // Why:  the cleanup control checks the drain bound after the child exits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (scenario.spawnDescendantHoldingOutputMilliseconds) spawnDescendant(...);
    // ```
    if let Some(milliseconds) = scenario.spawn_descendant_holding_output_milliseconds
        && let Err(_message) = spawn_descendant(milliseconds)
    {
        return ExitCode::from(2);
    }
    return finish_scenario(&scenario);
}
