//! Runs a command with a cleared environment,
//! a fixed search path,
//! and a time limit.
//! The commands this program runs as root (`systemd-run`,
//! `systemctl`) must neither hang the start of a tunnel
//! nor look their program up in a search path the caller chose.

/// Arguments that need not be text.
use std::ffi::OsString;
/// Reading what the command printed and the error kind of a failed read.
use std::io::{
    self,
    Read,
};
/// Polling a pipe of the command.
use std::os::fd::{
    AsRawFd,
    RawFd,
};
/// Starting and draining the command.
use std::process::{
    Child,
    ChildStderr,
    ChildStdout,
    Command,
    Stdio,
};
/// The time limit.
use std::time::{
    Duration,
    Instant,
};

/// The search path the command gets,
/// and the one its program is looked up in.
pub(crate) const SECURE_PATH: &str = "/usr/bin:/bin";
/// Time between two checks whether the command ended.
const POLL_INTERVAL: Duration = Duration::from_millis(20);

/// What a command that ended in time printed and how it ended.
#[derive(Debug)]
pub struct BoundedOutput {
    /// Whether it exited with status zero.
    pub success: bool,
    /// How it ended,
    /// in words.
    pub status: String,
    /// What it wrote to standard output.
    pub stdout: String,
    /// What it wrote to standard error.
    pub stderr: String,
}

/// One pipe of a command that ended,
/// its descriptor and the bytes read from it so far.
struct PendingPipe {
    /// Descriptor polled before each read.
    descriptor: RawFd,
    /// Stream read into `bytes`.
    stream: Box<dyn Read>,
    /// Bytes read so far.
    bytes: Vec<u8>,
    /// Whether this is standard output rather than standard error.
    standard_output: bool,
}

/// Polls one pipe for readable output.
fn poll_entry(pipe: &PendingPipe) -> libc::pollfd {
    return libc::pollfd {
        fd: pipe.descriptor,
        events: libc::POLLIN,
        revents: 0,
    };
}

/// Drains the pipes of a command that ended,
/// and stops at `deadline` when a process the command left behind still holds a write end.
/// The command's own status is already known,
/// so the drain answers what it read by the deadline instead of waiting for the holder.
fn drain_pipes_within(
    stdout: Option<ChildStdout>,
    stderr: Option<ChildStderr>,
    deadline: Instant,
) -> (String, String) {
    let mut pipes: Vec<PendingPipe> = Vec::new();
    if let Some(stream) = stdout {
        let descriptor = stream.as_raw_fd();
        pipes.push(PendingPipe {
            descriptor,
            stream: Box::new(stream),
            bytes: Vec::new(),
            standard_output: true,
        });
    }
    if let Some(stream) = stderr {
        let descriptor = stream.as_raw_fd();
        pipes.push(PendingPipe {
            descriptor,
            stream: Box::new(stream),
            bytes: Vec::new(),
            standard_output: false,
        });
    }
    let mut stdout_bytes: Vec<u8> = Vec::new();
    let mut stderr_bytes: Vec<u8> = Vec::new();
    let mut buffer = [0_u8; 8192];
    while !pipes.is_empty() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let milliseconds = i32::try_from(left.as_millis().max(1)).unwrap_or(i32::MAX);
        let mut polled: Vec<libc::pollfd> = pipes.iter().map(poll_entry).collect();
        // SAFETY: `polled` holds one entry for each open descriptor in `pipes`.
        let ready = unsafe {
            libc::poll(
                polled.as_mut_ptr(),
                polled.len() as libc::nfds_t,
                milliseconds,
            )
        };
        if ready < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            break;
        }
        if ready == 0 {
            break;
        }
        let mut finished: Vec<usize> = Vec::new();
        for (index, polled_pipe) in polled.iter().enumerate() {
            if polled_pipe.revents == 0 {
                continue;
            }
            match pipes[index].stream.read(&mut buffer) {
                Ok(0) => finished.push(index),
                Ok(count) => pipes[index]
                    .bytes
                    .extend_from_slice(&buffer[..count]),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => finished.push(index),
            }
        }
        for index in finished.into_iter().rev() {
            let pipe = pipes.remove(index);
            if pipe.standard_output {
                stdout_bytes = pipe.bytes;
            } else {
                stderr_bytes = pipe.bytes;
            }
        }
    }
    for pipe in pipes {
        if pipe.standard_output {
            stdout_bytes = pipe.bytes;
        } else {
            stderr_bytes = pipe.bytes;
        }
    }
    return (
        String::from_utf8_lossy(&stdout_bytes).into_owned(),
        String::from_utf8_lossy(&stderr_bytes).into_owned(),
    );
}

/// The words of an input or output error.
fn io_message(error: std::io::Error) -> String {
    return error.to_string();
}

/// Ends a command that ran past its limit.
fn kill_and_reap(child: &mut Child) {
    let _killed = child.kill();
    let _reaped = child.wait();
}

/// Runs `program` with `arguments`,
/// with a cleared environment that holds only a fixed search path,
/// and ends it when it has not finished within `limit`.
pub fn run_bounded(
    program: &str,
    arguments: &[OsString],
    limit: Duration,
) -> Result<BoundedOutput, String> {
    let mut child = Command::new(program)
        .env_clear()
        .env("PATH", SECURE_PATH)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(io_message)?;
    let deadline = Instant::now() + limit;
    loop {
        match child.try_wait().map_err(io_message)? {
            Some(status) => {
                let (stdout, stderr) =
                    drain_pipes_within(child.stdout.take(), child.stderr.take(), deadline);
                return Ok(BoundedOutput {
                    success: status.success(),
                    status: status.to_string(),
                    stdout,
                    stderr,
                });
            }
            None => {
                if Instant::now() >= deadline {
                    kill_and_reap(&mut child);
                    return Err(format!(
                        "{program} did not finish within {limit:?} and was ended"
                    ));
                }
                std::thread::sleep(POLL_INTERVAL);
            }
        }
    }
}
