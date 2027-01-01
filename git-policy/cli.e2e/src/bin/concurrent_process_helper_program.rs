//! What:
//!  The deterministic native child program used by the concurrent process runner tests.
//! Why:
//!  The runner must be proved with real child processes without depending on Node or shell scripts,
//!  and each mode reproduces one captured TypeScript behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const mode = process.argv[2];
//! if (mode === 'emit') { process.stdout.write('out-line\n'); process.stderr.write('err-line\n'); process.exit(7); }
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the command-line parser for the mode word and its arguments.
/// What:
///     `clap::Parser` builds the argument parser from the fields of one type.
/// Why:
///     The helper is a runnable program whose mode and trailing values come from its command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mode = process.argv[2];
/// const rest = process.argv.slice(3);
/// ```
use clap::Parser;

/// Import the filesystem helpers the marker and holder modes use.
/// What:
///     `Path` inspects marker files and `fs` reads and writes their bytes.
/// Why:
///     Holder and touch-after modes coordinate with the test through marker files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, writeFileSync } from 'node:fs';
/// ```
/// Import the filesystem module the helper reads and writes its state with.
///
/// What:
///     `std::fs` is Rust's filesystem module;
///     its sibling `std::io` holds streams rather than files.
/// Why:
///     the helper writes its marker and output files the tests check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the borrowed filesystem path type.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     its sibling a `&str` would keep the platform separator in the path text.
/// Why:
///     the helper opens the files its arguments name as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readonly paths
/// ```
use std::path::Path;

/// Import the standard input/output traits used by every emitting mode.
/// What:
///     `Read` reads standard input whole and `Write` writes exact bytes to standard output and error.
/// Why:
///     Binary output and injected input must pass through without text conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdin.on('data', chunk => chunks.push(chunk));
/// process.stdout.write(buffer);
/// ```
use std::io::{
    self,
    Read,
    Write,
};

/// Import the process number and signal call used by the self-terminating mode.
/// What:
///     `getpid` names this process and `kill_process` sends `SIGTERM` to it.
/// Why:
///     The captured signal outcome ends by a signal rather than an exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, 'SIGTERM');
/// ```
use rustix::process::{
    Pid,
    Signal,
    getpid,
    kill_process,
    test_kill_process,
};

/// Import the errno value that says a watched parent is gone.
/// What:
///     `Errno::SRCH` is `ESRCH` from `kill(pid, 0)`.
/// Why:
///     The holder descendant writes its leader-gone marker only after the parent is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (error.code === 'ESRCH') alive = false;
/// ```
use rustix::io::Errno;

/// Import the standard process exit status type.
/// What:
///     `ExitCode` sets the numeric status the runner captures.
/// Why:
///     Each emitting mode returns its captured exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(7);
/// ```
use std::process::ExitCode;

/// Import the duration and process builder used by the descendant modes.
/// What:
///     `Duration` bounds sleeps and `Command` starts the helper's own executable again.
/// Why:
///     The held-pipe test needs a real descendant in the same process group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;
/// Import the span of time the helper sleeps for its delayed mode.
///
/// What:
///     `Duration` is a span of time,
///     used with `std::thread::sleep`;
///     its sibling `Instant` is a point on the monotonic clock.
/// Why:
///     one mode holds for a measured stretch so the runner can stop a child mid-run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, milliseconds));
/// ```
use std::time::Duration;

/// What:
///  Bytes the binary mode writes to standard output.
/// Why:
///  Captured fixture case `run-bytes-keeps-exact-output-bytes` holds these exact values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from([0x00, 0x41, 0x80, 0xff, 0xe2, 0x82, 0xac, 0x0a, 0xf0, 0x9f, 0x92, 0xa9])
/// ```
const BINARY_STDOUT: [u8; 12] = [
    0x00, 0x41, 0x80, 0xff, 0xe2, 0x82, 0xac, 0x0a, 0xf0, 0x9f, 0x92, 0xa9,
];

/// What:
///  Bytes the binary mode writes to standard error.
/// Why:
///  Captured fixture case `run-process-binary-output-decoded-as-text` records their lossy decode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from([0x62, 0x61, 0x64, 0xff, 0x0a])
/// ```
const BINARY_STDERR: [u8; 5] = [0x62, 0x61, 0x64, 0xff, 0x0a];

/// What:
///  The parsed mode word and trailing argument values.
/// Why:
///  The helper shares one executable entry point for every captured child behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Arguments = { mode: string; rest: string[] };
/// ```
#[derive(Parser)]
struct Arguments {
    /// The behavior word that selects one mode.
    mode: String,
    /// The remaining values a mode reads.
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    rest: Vec<String>,
}

/// What:
///  Borrow one required trailing argument by index.
/// Why:
///  Marker and holder modes need one named path or delay from the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const marker = rest[0];
/// if (marker === undefined) throw new Error('missing marker');
/// ```
fn required_argument<'a>(
    rest: &'a [String],
    index: usize,
    mode: &str,
) -> Result<&'a str, String> {
    return match rest.get(index) {
        Some(found) => Ok(found.as_str()),
        None => Err(format!("{mode} requires argument {index}")),
    };
}

/// What:
///  Sleep for the fixed helper lifetime before an unkilled holder exits.
/// Why:
///  The test always kills the process group;
///  the fixed lifetime keeps a broken test from hanging forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setInterval(() => {}, 1000);
/// ```
fn sleep_fixed_lifetime() {
    std::thread::sleep(Duration::from_secs(60));
}

/// What:
///  Wait until a marker path exists,
///  with a bounded lifetime.
/// Why:
///  The leader waits for its descendant to write the marker before it prints and exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (!existsSync(marker)) await new Promise(resolve => setTimeout(resolve, 5));
/// ```
fn wait_for_marker_file(path: &Path) -> Result<(), String> {
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while !path.exists() {
        if std::time::Instant::now() >= deadline {
            return Err(format!("timed out waiting for marker {}", path.display()));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    return Ok(());
}

/// What:
///  Check whether a process number still names a process.
/// Why:
///  The holder descendant waits for its leader's process number to disappear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { process.kill(parentPid, 0); return true; } catch (error) { return error.code !== 'ESRCH'; }
/// ```
fn process_is_alive(number: i32) -> bool {
    let pid: Pid = match Pid::from_raw(number) {
        Some(found) => found,
        None => return false,
    };
    return match test_kill_process(pid) {
        Ok(()) => true,
        Err(Errno::SRCH) => false,
        Err(_other) => true,
    };
}

/// What:
///  Read one environment value,
///  using the literal `none` when it is absent.
/// Why:
///  The environment probe prints the same words as `process.env.NAME ?? 'none'`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.FIXED ?? 'none'
/// ```
fn environment_value_or_none(name: &str) -> String {
    return match std::env::var(name) {
        Ok(found) => found,
        Err(_absent) => String::from("none"),
    };
}

/// What:
///  Run one named helper mode.
/// Why:
///  The binary's main function and each mode stay small and readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (mode) { case 'emit': ...; case 'fail': ...; }
/// ```
fn run_mode(
    mode: &str,
    rest: &[String],
) -> Result<ExitCode, String> {
    match mode {
        "ok" => {
            io::stdout()
                .write_all(b"ok-line\n")
                .map_err(|error| return error.to_string())?;
            return Ok(ExitCode::SUCCESS);
        }
        "emit" => {
            io::stdout()
                .write_all(b"out-line\n")
                .map_err(|error| return error.to_string())?;
            io::stderr()
                .write_all(b"err-line\n")
                .map_err(|error| return error.to_string())?;
            return Ok(ExitCode::from(7));
        }
        "fail" => {
            io::stdout()
                .write_all(b"partial")
                .map_err(|error| return error.to_string())?;
            io::stderr()
                .write_all(b"bad\n")
                .map_err(|error| return error.to_string())?;
            return Ok(ExitCode::from(3));
        }
        "stdin-echo" => {
            let mut input_bytes: Vec<u8> = Vec::new();
            io::stdin()
                .read_to_end(&mut input_bytes)
                .map_err(|error| return error.to_string())?;
            io::stdout()
                .write_all(b"GOT:")
                .map_err(|error| return error.to_string())?;
            io::stdout()
                .write_all(input_bytes.as_slice())
                .map_err(|error| return error.to_string())?;
            io::stderr()
                .write_all(format!("ERR:{}", input_bytes.len()).as_bytes())
                .map_err(|error| return error.to_string())?;
            return Ok(ExitCode::SUCCESS);
        }
        "binary" => {
            io::stdout()
                .write_all(BINARY_STDOUT.as_slice())
                .map_err(|error| return error.to_string())?;
            io::stderr()
                .write_all(BINARY_STDERR.as_slice())
                .map_err(|error| return error.to_string())?;
            return Ok(ExitCode::SUCCESS);
        }
        "env-probe" => {
            let fixed: String = environment_value_or_none("FIXED");
            let path_text: String = environment_value_or_none("PATH");
            io::stdout()
                .write_all(format!("fixed={fixed};path={path_text}\n").as_bytes())
                .map_err(|error| return error.to_string())?;
            return Ok(ExitCode::SUCCESS);
        }
        "cwd-probe" => {
            let cwd = std::env::current_dir().map_err(|error| return error.to_string())?;
            io::stdout()
                .write_all(format!("{}\n", cwd.display()).as_bytes())
                .map_err(|error| return error.to_string())?;
            return Ok(ExitCode::SUCCESS);
        }
        "self-term" => {
            let _sent: Result<(), Errno> = kill_process(getpid(), Signal::TERM);
            sleep_fixed_lifetime();
            return Ok(ExitCode::SUCCESS);
        }
        "sleep" => {
            sleep_fixed_lifetime();
            return Ok(ExitCode::SUCCESS);
        }
        "spawn-holder" => {
            let descendant_marker: &str = required_argument(rest, 0, "spawn-holder")?;
            let exit_marker: &str = required_argument(rest, 1, "spawn-holder")?;
            let executable = std::env::current_exe().map_err(|error| return error.to_string())?;
            let parent_number: String = getpid().as_raw_nonzero().to_string();
            let mut descendant: Command = Command::new(executable);
            descendant
                .arg("holder")
                .arg(descendant_marker)
                .arg(exit_marker)
                .arg(parent_number.as_str());
            let _spawned: std::process::Child = descendant
                .spawn()
                .map_err(|error| return error.to_string())?;
            wait_for_marker_file(Path::new(descendant_marker))?;
            io::stdout()
                .write_all(b"leader-line\n")
                .map_err(|error| return error.to_string())?;
            io::stdout()
                .flush()
                .map_err(|error| return error.to_string())?;
            return Ok(ExitCode::SUCCESS);
        }
        "holder" => {
            let descendant_marker: &str = required_argument(rest, 0, "holder")?;
            let exit_marker: &str = required_argument(rest, 1, "holder")?;
            let parent_text: &str = required_argument(rest, 2, "holder")?;
            let parent_number: i32 = parent_text
                .parse::<i32>()
                .map_err(|error| return error.to_string())?;
            fs::write(descendant_marker, getpid().as_raw_nonzero().to_string())
                .map_err(|error| return error.to_string())?;
            while process_is_alive(parent_number) {
                std::thread::sleep(Duration::from_millis(5));
            }
            fs::write(exit_marker, "leader-gone").map_err(|error| return error.to_string())?;
            sleep_fixed_lifetime();
            return Ok(ExitCode::SUCCESS);
        }
        "touch-after" => {
            let marker_path: &str = required_argument(rest, 0, "touch-after")?;
            let delay_text: &str = required_argument(rest, 1, "touch-after")?;
            let delay_milliseconds: u64 = delay_text
                .parse::<u64>()
                .map_err(|error| return error.to_string())?;
            std::thread::sleep(Duration::from_millis(delay_milliseconds));
            fs::write(marker_path, "marked").map_err(|error| return error.to_string())?;
            sleep_fixed_lifetime();
            return Ok(ExitCode::SUCCESS);
        }
        _unknown => return Err(format!("unknown helper mode {mode}")),
    }
}

/// What:
///  Parse the mode word,
///  run it and report its exit code.
/// Why:
///  The test harness starts this executable as one real child program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mode = process.argv[2];
/// process.exitCode = runMode(mode, process.argv.slice(3));
/// ```
fn main() -> ExitCode {
    let parsed: Arguments = Arguments::parse();
    return match run_mode(parsed.mode.as_str(), parsed.rest.as_slice()) {
        Ok(code) => code,
        Err(error) => {
            let _ = writeln!(io::stderr(), "{error}");
            ExitCode::from(99)
        }
    };
}
