//! What:
//! Runs one program requested by a quirk,
//! keeps its standard output and standard error,
//! and ends it when its deadline passes.
//! Why:
//! The agent refusal asks the real podman which containers run,
//! and nothing may wait forever on a program that stopped answering.
//! The two streams are read by threads while the child runs,
//! so a large answer cannot fill a pipe and stop the child.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function outputOf(program: string, words: string[], limit: Duration): RunAnswer
//! ```

/// Import the borrowed operating-system text type.
use std::ffi::OsStr;
/// Import the input/output reader and error type.
use std::io::Read;
/// Import the borrowed path type.
use std::path::Path;
/// Import the child-process builder and the standard stream selector.
use std::process::{
    Command,
    Stdio,
};
/// Import the thread spawner that reads the two pipes while the child runs.
use std::thread;
/// Import the span of time and the monotonic clock.
use std::time::{
    Duration,
    Instant,
};

/// The pause between two looks at a child that has not ended yet.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// What one bounded run answered:
/// its exit status number,
/// when it ended normally,
/// and its two streams.
#[derive(Debug)]
pub struct RunAnswer {
    /// The exit status number,
    /// or `None` when a signal ended the child.
    pub status: Option<i32>,
    /// What the child wrote to standard output.
    pub stdout: Vec<u8>,
    /// What the child wrote to standard error.
    pub stderr: Vec<u8>,
}

/// What:
/// `fn read_stream(...)` collects one pipe's bytes in a thread of its own.
/// Why:
/// A pipe holds only a small amount,
/// so the parent must keep reading while the child runs and waits.
fn read_stream(
    mut stream: impl Read + Send + 'static
) -> thread::JoinHandle<std::io::Result<Vec<u8>>> {
    return thread::spawn(move || {
        let mut bytes: Vec<u8> = Vec::new();
        stream.read_to_end(&mut bytes)?;
        return Ok(bytes);
    });
}

/// What:
/// `pub fn output_of(program: &Path, arguments: &[&OsStr], limit: Duration) -> Result<RunAnswer, String>` starts the
/// program with a null input and two pipes,
/// waits no longer than `limit`,
/// and answers its status and streams.
/// Why:
/// The quirk that asks which containers run needs podman's exact answer;
/// a child that outlives its deadline is killed and its partial answer is not used.
pub fn output_of(
    program: &Path,
    arguments: &[&OsStr],
    limit: Duration,
) -> Result<RunAnswer, String> {
    let mut command: Command = Command::new(program);
    command.args(arguments);
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|error| return format!("could not start {}: {error}", program.display()))?;
    let stdout = match child.stdout.take() {
        Some(stream) => stream,
        None => return Err(String::from("the child's standard output pipe is missing")),
    };
    let stderr = match child.stderr.take() {
        Some(stream) => stream,
        None => return Err(String::from("the child's standard error pipe is missing")),
    };
    let stdout_reader = read_stream(stdout);
    let stderr_reader = read_stream(stderr);
    let deadline: Instant = Instant::now() + limit;
    let status = loop {
        match child.try_wait() {
            Ok(Some(finished)) => break finished,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!(
                        "{} did not answer within {} seconds",
                        program.display(),
                        limit.as_secs()
                    ));
                }
                thread::sleep(POLL_INTERVAL);
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("could not wait for {}: {error}", program.display()));
            }
        }
    };
    let stdout_bytes = match stdout_reader.join() {
        Ok(Ok(bytes)) => bytes,
        Ok(Err(error)) => return Err(format!("could not read standard output: {error}")),
        Err(_) => {
            return Err(String::from(
                "the standard output reader ended unexpectedly",
            ));
        }
    };
    let stderr_bytes = match stderr_reader.join() {
        Ok(Ok(bytes)) => bytes,
        Ok(Err(error)) => return Err(format!("could not read standard error: {error}")),
        Err(_) => return Err(String::from("the standard error reader ended unexpectedly")),
    };
    return Ok(RunAnswer {
        status: status.code(),
        stdout: stdout_bytes,
        stderr: stderr_bytes,
    });
}
