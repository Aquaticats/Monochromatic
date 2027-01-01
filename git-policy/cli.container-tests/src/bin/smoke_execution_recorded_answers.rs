//! What:
//!  A native stand-in program for the release smoke execution fixtures.
//! Why:
//!  The fixture tests need a wrapper that answers three captured routes,
//!  a program that prints recorded streams or writes a bounded huge output,
//!  and a `pants` stand-in that records its arguments and selected environment.
//!  A native helper serves all three without a Node or shell fixture program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const response = JSON.parse(readFileSync(responsePath, 'utf8'));
//! ...
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  Imports the wrapper's ZED history event name and root group word.
///  The sibling literal strings would drift from the smoke checks;
///  the constants are the same ones the wrapper routes use.
/// Why:
///  The wrapper stand-in answers only under the exact selector words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { zedletStartName } from './native-release-smoke-checks.ts';
/// ```
use git_policy_cli_container_tests::release_smoke_checks::{
    ROOT_MODE_GROUP_WORD,
    ZEDLET_START_NAME,
};
/// What:
///  Imports the shared response and invocation records.
///  The sibling `serde_json::Value` lookups would spell each camelCase field again in this helper and in tests.
/// Why:
///  Both sides read the same typed fixture response schema.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedResponse = { ... };
/// ```
use git_policy_cli_container_tests::smoke_execution_fixture_response::{
    RecordedInvocation,
    RecordedResponse,
};
/// What:
///  Imports rustix's process helpers for ending this helper by a signal.
///  The sibling `libc::kill` would be an unsafe FFI call;
///  rustix wraps the same calls safely.
/// Why:
///  A signal-ended fixture run must look like a real SIGTERM to the runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, response.signal);
/// ```
use rustix::process::{
    Signal,
    getpid,
    kill_process,
};
/// What:
///  Imports filesystem reading and writing for the response and record files.
///  The sibling `std::io::File` would need more boilerplate for whole-file reads and writes.
/// Why:
///  Each invocation reads one JSON response and may write one invocation record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  Imports `Write` for sending bytes to standard output and standard error.
///  The sibling `print!` adds formatting and cannot write raw repeated bytes;
///  `Write::write_all` writes exact bytes to either stream.
/// Why:
///  The stand-in emits fixture text and multi-megabyte repeated bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeSync(1, program.stdout);
/// ```
use std::io::Write;
/// What:
///  Imports `Path` and `PathBuf` for the program name and response path.
///  The sibling `&str` loses non-UTF-8 path bytes;
///  `PathBuf` owns the resolved response file path.
/// Why:
///  The response file sits beside the invoked symlink unless an environment override names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname, join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Imports the process exit code,
///  process id and signal sender.
///  `ExitCode` returns a normal status;
///  `rustix` sends SIGTERM or SIGKILL to this disposable process only.
/// Why:
///  Fixture cases cover normal exits,
///  signal-ended runs and deadline stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(status); process.kill(process.pid, 'SIGTERM');
/// ```
use std::process::ExitCode;
/// What:
///  Imports `Duration` for the configured sleep.
///  Its sibling `u64` milliseconds would be a bare number;
///  `thread::sleep` takes a typed span.
/// Why:
///  Deadline fixture cases sleep past their deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, program.sleepMs);
/// ```
use std::time::Duration;

/// What:
///  `ENVIRONMENT_RESPONSE_VARIABLE` names the optional environment variable that
///  points at a response file when the executable is not beside it.
///  `&'static str` is the fixed variable name;
///  the sibling `String` would allocate for one constant.
/// Why:
///  A wrapper unpacked from an archive has its response file outside the extraction folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.SMOKE_EXECUTION_RESPONSE
/// ```
const ENVIRONMENT_RESPONSE_VARIABLE: &str = "SMOKE_EXECUTION_RESPONSE";

/// What:
///  `HUG_CHUNK_BYTES` is the largest buffer chunk written for huge output.
///  `usize` matches `Vec` and slice lengths;
///  the sibling `u32` would need a conversion at the slice boundary.
/// Why:
///  Chunking avoids allocating one multi-megabyte buffer while still writing the exact requested byte count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chunk = Buffer.alloc(65536, program.fill ?? 'x');
/// ```
const HUGE_CHUNK_BYTES: usize = 65_536;

/// What:
///  `response_path_of` resolves the response JSON path from the environment override or the invoked program's folder.
///  `&Path` borrows the invoked path because only its parent is read;
///  the sibling owned `PathBuf` would copy it for no gain.
/// Why:
///  The helper finds its behavior without a shell or Node process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.SMOKE_EXECUTION_RESPONSE ?? join(dirname(process.argv[1]), 'response.json')
/// ```
fn response_path_of(invoked_path: &Path) -> PathBuf {
    // `var_os` reads the optional override keeping exact path bytes.
    let override_path: Option<std::ffi::OsString> = std::env::var_os(ENVIRONMENT_RESPONSE_VARIABLE);
    if let Some(value) = override_path {
        // `PathBuf::from` owns the override path.
        return PathBuf::from(value);
    }
    // `parent` finds the folder holding the invoked symlink or file.
    let parent: Option<&Path> = invoked_path.parent();
    // `Path::new` supplies the current folder when the invoked path has none.
    let folder: &Path = match parent {
        Some(found) => found,
        None => Path::new("."),
    };
    // `join` names the response file beside the invoked program.
    return folder.join("response.json");
}

/// What:
///  `exit_code_of` maps a fixture status to a process exit code.
///  `i32` matches the response record's status field;
///  the sibling `u8` could not hold a negative recorded status.
/// Why:
///  Normal fixture runs exit zero or a small nonzero status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(response.status ?? 0);
/// ```
fn exit_code_of(status: i32) -> ExitCode {
    // `try_from` narrows the status; an out-of-range value becomes failure.
    let narrowed: u8 = u8::try_from(status).unwrap_or(1);
    // `ExitCode::from` returns the byte status to the caller.
    return ExitCode::from(narrowed);
}

/// What:
///  `write_bytes` writes one byte slice to standard output or standard error and ignores a closed parent pipe.
///  `to_stderr` chooses the stream because a helper parameter is simpler than a duplicate function;
///  the sibling returning `Result` would make callers handle a pipe error the
///  TypeScript also ignores when a child is killed.
/// Why:
///  A maxBuffer or deadline stop closes the pipe while the helper is writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { fs.writeSync(fd, bytes); } catch {}
/// ```
fn write_bytes(
    bytes: &[u8],
    to_stderr: bool,
) {
    if to_stderr {
        // `stderr()` borrows the standard error handle.
        let mut stream: std::io::Stderr = std::io::stderr();
        // A closed pipe ends the write without failing the fixture.
        let _ignored: std::io::Result<()> = stream.write_all(bytes);
    } else {
        // `stdout()` borrows the standard output handle.
        let mut stream: std::io::Stdout = std::io::stdout();
        // A closed pipe ends the write without failing the fixture.
        let _ignored: std::io::Result<()> = stream.write_all(bytes);
    }
}

/// What:
///  `flush_streams` flushes standard output and standard error before a normal
///  or signaled exit.
///  It returns nothing because a flush error at process end has no caller to handle it.
/// Why:
///  The captured lines must reach the pipe before the helper reports its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
fn flush_streams() {
    // `stdout()` borrows the buffer to flush it.
    let mut out: std::io::Stdout = std::io::stdout();
    let _out_flush: std::io::Result<()> = out.flush();
    // `stderr()` borrows the error buffer to flush it.
    let mut err: std::io::Stderr = std::io::stderr();
    let _err_flush: std::io::Result<()> = err.flush();
}

/// What:
///  `signal_of` maps a recorded signal name to rustix's typed signal.
///  `Option<Signal>` keeps an unknown signal from ending the helper silently;
///  the sibling default kill signal would invent behavior.
/// Why:
///  Only SIGTERM and SIGKILL are captured for the fixture runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, response.signal);
/// ```
fn signal_of(name: &str) -> Option<Signal> {
    // `match` maps the two captured names to typed signals.
    return match name {
        "SIGTERM" => Some(Signal::TERM),
        "SIGKILL" => Some(Signal::KILL),
        _ => None,
    };
}

/// What:
///  `write_invocation_record` writes the arguments and selected environment of
///  one invocation when the response names a record path.
///  `&RecordedResponse` borrows the response because the helper still needs its output fields after recording.
/// Why:
///  Host control fixture cases compare the arguments and nextest status levels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = { args: process.argv.slice(2), environment: {} };
/// writeFileSync(response.recordPath, JSON.stringify(record, null, 2) + '\n');
/// ```
fn write_invocation_record(
    response: &RecordedResponse,
    words: &[String],
) -> Result<(), std::io::Error> {
    // `as_deref` views the optional record path as a borrowed path text.
    let Some(record_path) = response.record_path.as_deref() else {
        // `Ok` means this case asks for no record file.
        return Ok(());
    };
    // `BTreeMap::new` collects selected environment entries in key order.
    let mut environment: std::collections::BTreeMap<String, Option<String>> =
        std::collections::BTreeMap::new();
    for name in &response.record_env {
        // `var_os` distinguishes an unset variable from an empty one.
        let value: Option<std::ffi::OsString> = std::env::var_os(name.as_str());
        // `map` converts a present value to lossy UTF-8 text and keeps absence.
        let text: Option<String> = value.map(|found| return found.to_string_lossy().into_owned());
        environment.insert(name.clone(), text);
    }
    // `RecordedInvocation` owns the words and selected environment.
    let record: RecordedInvocation = RecordedInvocation {
        args: words.to_vec(),
        environment,
    };
    // `to_string_pretty` formats the record as indented JSON.
    let mut text: String = serde_json::to_string_pretty(&record)
        .map_err(|error| return std::io::Error::other(error.to_string()))?;
    // `push` ends the file with a newline like the Node record.
    text.push('\n');
    // `write` stores the record at the configured path.
    return fs::write(record_path, text.as_bytes());
}

/// What:
///  `run_wrapper_mode` answers the three captured wrapper routes.
///  `&RecordedResponse` borrows the answers and `&[String]` borrows the route words;
///  the sibling owned values would move data the helper reads only.
/// Why:
///  The release smoke CLI and archive fixtures need a program with the
///  wrapper's selector behavior without building the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startName = basename(process.argv[1]);
/// ...
/// ```
fn run_wrapper_mode(
    response: &RecordedResponse,
    invoked_path: &Path,
    words: &[String],
) -> ExitCode {
    // `file_name` reads the name the program was started under.
    let start_name: String = match invoked_path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => String::new(),
    };
    // `to_stderr` selects the stream the answers are written on.
    let to_stderr: bool = response.line_stream == "stderr";
    if words.len() == 1 && words[0] == "--version" {
        if start_name != ZEDLET_START_NAME {
            // `write_bytes` prints the stand-in's wrong-name refusal.
            write_bytes(b"the stand-in was asked for --version under a name that is not the ZED history event\n", true);
            // `flush_streams` flushes the refusal before exit status two.
            flush_streams();
            return exit_code_of(2);
        }
        // `format!` builds the ZED route's version line with a newline.
        let line: String = format!("{}\n", response.zedlet_version_line);
        // `write_bytes` writes the line on the configured stream.
        write_bytes(line.as_bytes(), to_stderr);
        // `flush_streams` flushes the answer before exit status zero.
        flush_streams();
        return exit_code_of(0);
    }
    if words.last().map(String::as_str) == Some("--help") {
        // `format!` builds the help line with a newline.
        let line: String = format!("{}\n", response.help_line);
        // `write_bytes` writes the line on the configured stream.
        write_bytes(line.as_bytes(), to_stderr);
        // `flush_streams` flushes the answer before its configured status.
        flush_streams();
        return exit_code_of(response.help_status);
    }
    if words.len() == 3 && words[1] == ROOT_MODE_GROUP_WORD && words[2] == "--version" {
        // `format!` builds the root-mode version line with a newline.
        let line: String = format!("{}\n", response.root_mode_version_line);
        // `write_bytes` writes the line on the configured stream.
        write_bytes(line.as_bytes(), to_stderr);
        // `flush_streams` flushes the answer before exit status zero.
        flush_streams();
        return exit_code_of(0);
    }
    // `write_bytes` prints the stand-in's wrong-words refusal on standard error.
    write_bytes(
        b"the stand-in was asked for words it does not answer\n",
        true,
    );
    // `flush_streams` flushes the refusal before exit status two.
    flush_streams();
    return exit_code_of(2);
}

/// What:
///  `run_program_mode` writes the recorded streams and environment,
///  the huge output,
///  waits the configured sleep and ends by status or signal.
///  `&[String]` borrows the words recorded for the invocation;
///  the sibling owned vector would copy them.
/// Why:
///  The command runner and host control fixtures use this one generic behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (program.stdout) fs.writeSync(1, program.stdout);
/// ...
/// ```
fn run_program_mode(
    response: &RecordedResponse,
    words: &[String],
) -> ExitCode {
    // `write_invocation_record` saves arguments and selected env when asked.
    let recorded = write_invocation_record(response, words);
    if let Err(error) = recorded {
        // `eprintln!` reports a record write failure on standard error.
        eprintln!("{error}");
        return exit_code_of(2);
    }
    // `write_bytes` emits the configured standard output first.
    write_bytes(response.stdout.as_bytes(), false);
    // `write_bytes` emits the configured standard error first.
    write_bytes(response.stderr.as_bytes(), true);
    for name in &response.print_env {
        // `var` reads one environment variable as text.
        let value: String = match std::env::var(name.as_str()) {
            Ok(found) => found,
            Err(_missing) => String::from("absent"),
        };
        // `format!` builds the captured `NAME=value` line.
        let line: String = format!("{name}={value}\n");
        // `write_bytes` prints the environment line to standard output.
        write_bytes(line.as_bytes(), false);
    }
    if response.huge_bytes > 0 {
        // `fill` reads the configured fill text or the default `x`.
        let fill_text: &str = response.fill.as_deref().unwrap_or("x");
        // `as_bytes` reads the first fill character's byte.
        let fill_byte: u8 = fill_text.as_bytes().first().copied().unwrap_or(b'x');
        // `to_stderr` selects the stream for repeated bytes.
        let to_stderr: bool = response.huge_stream.as_deref() == Some("stderr");
        // `remaining` counts bytes not yet written.
        let mut remaining: usize = response.huge_bytes;
        while remaining > 0 {
            // `take` bounds this chunk by the configured chunk size.
            let chunk_length: usize = remaining.min(HUGE_CHUNK_BYTES);
            // `vec!` allocates one chunk filled with the chosen byte.
            let chunk: Vec<u8> = vec![fill_byte; chunk_length];
            // `write_bytes` writes this chunk to the selected stream.
            write_bytes(chunk.as_slice(), to_stderr);
            remaining -= chunk_length;
        }
    }
    if response.sleep_ms > 0 {
        // `sleep` waits the configured milliseconds before the ending.
        std::thread::sleep(Duration::from_millis(response.sleep_ms));
    }
    if let Some(signal_name) = response.signal.as_deref() {
        // `signal_of` maps the recorded name to a typed signal.
        let parsed: Option<Signal> = signal_of(signal_name);
        if let Some(signal) = parsed {
            // `flush_streams` flushes output before this process is signalled.
            flush_streams();
            // `kill_process` signals only this disposable helper process.
            let _signaled = kill_process(getpid(), signal);
            // A signal that did not end the helper falls back to failure status.
            return exit_code_of(1);
        }
    }
    // `flush_streams` flushes both streams before the configured exit status.
    flush_streams();
    return exit_code_of(response.status);
}

/// What:
///  `main` reads the response file and runs the selected mode.
/// Why:
///  This is the native stand-in binary the fixture tests invoke.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const response = JSON.parse(readFileSync(responsePath, 'utf8'));
/// if (response.mode === 'wrapper') process.exit(runWrapperMode(...));
/// process.exit(runProgramMode(...));
/// ```
fn main() -> ExitCode {
    // `args_os` yields the invoked path first and then the words.
    let mut arguments = std::env::args_os();
    // `invoked` is the path used to start this helper, keeping symlink names.
    let invoked: PathBuf = match arguments.next() {
        Some(value) => PathBuf::from(value),
        None => PathBuf::from("smoke-execution-recorded-answers"),
    };
    // `words` keeps each remaining argument as lossy text.
    let mut words: Vec<String> = Vec::new();
    for argument in arguments {
        // `push` stores one argument word.
        words.push(argument.to_string_lossy().into_owned());
    }
    // `response_path_of` resolves the response file from env or the program folder.
    let response_path: PathBuf = response_path_of(invoked.as_path());
    // `read` loads the response file bytes.
    let bytes: Vec<u8> = match fs::read(response_path.as_path()) {
        Ok(found) => found,
        Err(error) => {
            // `eprintln!` names the response file that could not be read.
            eprintln!("cannot read {}: {error}", response_path.display());
            return exit_code_of(2);
        }
    };
    // `from_slice` parses the typed response record.
    let response: RecordedResponse = match serde_json::from_slice(bytes.as_slice()) {
        Ok(parsed) => parsed,
        Err(error) => {
            // `eprintln!` names the invalid response JSON.
            eprintln!("invalid response {}: {error}", response_path.display());
            return exit_code_of(2);
        }
    };
    if response.mode.as_deref() == Some("wrapper") {
        // `run_wrapper_mode` answers the three captured wrapper routes.
        return run_wrapper_mode(&response, invoked.as_path(), words.as_slice());
    }
    // `run_program_mode` runs the generic recorded program behavior.
    return run_program_mode(&response, words.as_slice());
}
