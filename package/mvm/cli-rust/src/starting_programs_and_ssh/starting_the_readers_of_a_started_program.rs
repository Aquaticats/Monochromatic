//! What:
//!     Starts the standard-input writer and the two pipe reader threads of one started child.
//! Why:
//!     The shared stream pump reads both output pipes on threads so a full pipe never blocks its wait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/spawn.ts
//! ```

/// Import the stream writer trait for standard input.
use std::io::Write;
/// Import the started child whose pipes are taken.
use std::process::Child;
/// Import the atomic activity counter and its ordering.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
/// Import the channel and shared references.
use std::sync::{
    Arc,
    mpsc,
};
/// Import the thread spawner for the readers and input writer.
use std::thread;

/// Import the event and choice types sent by the readers.
use super::started_program_streams::{
    StderrEvent,
    StderrSink,
    StdoutEvent,
};
/// Import the shared output reader,
/// types and byte helper.
use crate::starting_programs_and_ssh::streaming_a_programs_output::{
    READ_CHUNK_BYTES,
    ReaderProgress,
    StdoutStream,
    read_pipe_chunk,
    stream_stdout_for,
    write_stderr_bytes_for,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` owns the caller's output stream a forwarded child writes to.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     The standard-output reader thread forwards to the caller's output,
/// not this process's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// The receivers and shared records the pump polls.
pub(super) struct StartedReaders {
    /// Line chunks and the final standard-output answer.
    pub(super) stdout_receiver: mpsc::Receiver<StdoutEvent>,
    /// The final standard-error answer.
    pub(super) stderr_receiver: mpsc::Receiver<StderrEvent>,
    /// Whether a standard-output reader waits on its pipe.
    pub(super) stdout_progress: Arc<ReaderProgress>,
    /// Whether a standard-error reader waits on its pipe.
    pub(super) stderr_progress: Arc<ReaderProgress>,
    /// How many chunks both readers brought so far.
    pub(super) activity: Arc<AtomicU64>,
    /// Whether standard error is collected as text.
    pub(super) collected_stderr: bool,
}

/// Start the input writer and both output reader threads.
pub(super) fn start_readers(
    child: &mut Child,
    input: Option<&str>,
    line_mode: bool,
    forward_who: Option<WhoAsked>,
    stderr: StderrSink,
) -> StartedReaders {
    let stdout_progress: Arc<ReaderProgress> = Arc::new(ReaderProgress::default());
    let stderr_progress: Arc<ReaderProgress> = Arc::new(ReaderProgress::default());
    let activity: Arc<AtomicU64> = Arc::new(AtomicU64::new(0));
    let (stdout_sender, stdout_receiver) = mpsc::channel::<StdoutEvent>();
    let (stderr_sender, stderr_receiver) = mpsc::channel::<StderrEvent>();
    if let Some(text) = input
        && let Some(mut handle) = child.stdin.take()
    {
        let input_bytes: Vec<u8> = text.as_bytes().to_vec();
        let _writer = thread::spawn(move || {
            let _ = handle.write_all(input_bytes.as_slice());
            let _ = handle.flush();
        });
    }
    let stdout_pipe = child.stdout.take();
    if let Some(mut pipe) = stdout_pipe {
        let thread_progress: Arc<ReaderProgress> = Arc::clone(&stdout_progress);
        if line_mode {
            let thread_activity: Arc<AtomicU64> = Arc::clone(&activity);
            let _reader = thread::spawn(move || {
                let mut received: bool = false;
                let mut buffer = [0u8; READ_CHUNK_BYTES];
                loop {
                    let count: usize =
                        read_pipe_chunk(&mut pipe, buffer.as_mut_slice(), thread_progress.as_ref());
                    if count == 0 {
                        break;
                    }
                    received = true;
                    thread_activity.fetch_add(1, Ordering::SeqCst);
                    let piece: Vec<u8> = buffer[..count].to_vec();
                    if stdout_sender
                        .send(StdoutEvent::Chunk {
                            bytes: piece,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
                let _ = stdout_sender.send(StdoutEvent::LinesDone {
                    received,
                });
            });
        } else {
            let _reader = thread::spawn(move || {
                let stream = match forward_who {
                    // This command writes to the output of who asked.
                    Some(who) => stream_stdout_for(&who, pipe, thread_progress.as_ref()),
                    // A non-line sink always names who asked; no stream is forwarded otherwise.
                    None => StdoutStream::default(),
                };
                let _ = stdout_sender.send(StdoutEvent::Forwarded(stream));
            });
        }
    }
    let collected_stderr: bool = matches!(&stderr, StderrSink::Collected { .. });
    let stderr_pipe = child.stderr.take();
    if let Some(mut pipe) = stderr_pipe {
        match stderr {
            StderrSink::Parsed(read_stderr) => {
                let thread_progress: Arc<ReaderProgress> = Arc::clone(&stderr_progress);
                let _reader = thread::spawn(move || {
                    let _ = stderr_sender.send(StderrEvent::Streamed(read_stderr(
                        pipe,
                        thread_progress.as_ref(),
                    )));
                });
            }
            StderrSink::Collected {
                forward_to,
            } => {
                let thread_progress: Arc<ReaderProgress> = Arc::clone(&stderr_progress);
                let thread_activity: Arc<AtomicU64> = Arc::clone(&activity);
                let _reader = thread::spawn(move || {
                    let mut bytes: Vec<u8> = Vec::new();
                    let mut buffer = [0u8; READ_CHUNK_BYTES];
                    loop {
                        let count: usize = read_pipe_chunk(
                            &mut pipe,
                            buffer.as_mut_slice(),
                            thread_progress.as_ref(),
                        );
                        if count == 0 {
                            break;
                        }
                        thread_activity.fetch_add(1, Ordering::SeqCst);
                        let chunk: &[u8] = &buffer[..count];
                        bytes.extend_from_slice(chunk);
                        if let Some(who) = forward_to.as_ref() {
                            write_stderr_bytes_for(who, chunk);
                        }
                    }
                    let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
                    let _ = stderr_sender.send(StderrEvent::TextDone(text));
                });
            }
        }
    }
    return StartedReaders {
        stdout_receiver,
        stderr_receiver,
        stdout_progress,
        stderr_progress,
        activity,
        collected_stderr,
    };
}
