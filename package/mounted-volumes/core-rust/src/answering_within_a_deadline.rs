//! What:
//!     Puts questions that may never be answered,
//!     all at once and each on its own thread,
//!     and stops waiting at one deadline.
//!     A "thread" is a second line of execution in the same program,
//!     like a worker.
//! Why:
//!     A silent network drive blocks the call that asks it,
//!     with no way to cancel it.
//!     It must not hold the answers of the others.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await Promise.all(questions.map((question) => Promise.race([question(), sleep(deadline)])));
//! ```

/// What:
///     `io` holds the file errors:
///     `io::Error` and `io::Result<T>`,
///     a `T` or that error.
///     `Read` is the trait that gives pipes their `read_to_end`.
/// Why:
///     A program can fail to start and its pipes are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `NodeJS.ErrnoException` and streams.
/// ```
use std::io::{
    self,
    Read,
};
/// What:
///     `Command` describes a program to start,
///     `Child` is the started one,
///     `Stdio` says where its pipes go,
///     and `ExitStatus` how it ended.
/// Why:
///     A program that hangs has to be stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};
/// What:
///     A "channel" is a queue between threads:
///     `Sender` puts in and `Receiver` takes out.
/// Why:
///     Waiting on a channel can have a time limit;
///     waiting for a thread cannot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `postMessage` and `onmessage`.
/// ```
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
/// What:
///     `Duration` is a length of time and `Instant` a point in time.
/// Why:
///     One end point is shared by all questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Numbers of milliseconds, and `performance.now()`.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     One question:
///     a function without arguments that runs once and may run on another thread.
///     `Box<dyn ...>` owns a value whose exact type is only known while running;
///     `Rc` and `Arc` would share it,
///     which nobody needs.
///     `FnOnce` may use up what it captured,
///     `Send + 'static` may move to a thread that lives longer.
/// Why:
///     A list holds questions of different origin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Question<T> = () => T;
/// ```
pub type Question<T> = Box<dyn FnOnce() -> T + Send + 'static>;

/// What:
///     Answers every question,
///     in the order asked,
///     with `None` for one that was not answered in time.
/// Why:
///     The whole call takes at most about `deadline`,
///     however many stay silent.
/// Gotcha:
///     A silent question keeps its thread until the system call returns.
///     A program that asks again and again gathers one such thread each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answersWithin<T>(questions: Question<T>[], deadline: number): (T | undefined)[]
/// ```
pub fn answers_within<T: Send + 'static>(
    questions: Vec<Question<T>>,
    deadline: Duration,
) -> Vec<Option<T>> {
    let started: Instant = Instant::now();
    // The two ends of one channel; each message carries the question's position.
    let (sender, receiver): (Sender<(usize, T)>, Receiver<(usize, T)>) = channel();
    // `let mut` allows changing the list afterwards. `None` stands for "not answered yet".
    let mut answers: Vec<Option<T>> = Vec::new();
    // `into_iter().enumerate()` hands out each question with its position, like `entries()`.
    for (position, question) in questions.into_iter().enumerate() {
        answers.push(None);
        // `clone` makes a second handle on the same queue for the new thread.
        let own_sender: Sender<(usize, T)> = sender.clone();
        // `move || ...` is a closure (an arrow function) that takes ownership of what it uses.
        // `let _` drops the send error, which only means nobody waits any more.
        std::thread::spawn(move || {
            let _ = own_sender.send((position, question()));
        });
    }
    // Once our own handle is gone, the queue reports the end when every thread has answered.
    drop(sender);
    loop {
        // `saturating_sub` stops at zero where plain subtraction would fail.
        let left: Duration = deadline.saturating_sub(started.elapsed());
        // `match` picks by the shape of the result: a message, or time out / queue closed.
        match receiver.recv_timeout(left) {
            Ok((position, answer)) => answers[position] = Some(answer),
            Err(_) => return answers,
        }
    }
}

/// What a program printed and how it ended.
#[derive(Debug)]
pub struct ProgramOutput {
    /// How it ended.
    pub status: ExitStatus,
    /// What it printed as its result,
    /// byte for byte.
    pub stdout: Vec<u8>,
    /// What it printed as complaints.
    pub stderr: Vec<u8>,
}

/// What:
///     Reads one pipe to its end on a thread of its own.
///     `impl Read + Send + 'static` accepts anything readable that may move to a thread.
///     `Receiver<Vec<u8>>` is where the bytes arrive.
/// Why:
///     A program blocks when nobody empties its pipes,
///     and a read cannot be cancelled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const collected = new Promise<Buffer>((resolve) => stream.pipe(concat(resolve)));
/// ```
fn read_on_a_thread(mut pipe: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (sender, receiver): (Sender<Vec<u8>>, Receiver<Vec<u8>>) = channel();
    std::thread::spawn(move || {
        let mut bytes: Vec<u8> = Vec::new();
        // `&mut` lends the list for changing. A failed read sends nothing,
        // which the waiting side reports instead of taking part of an answer for all of it.
        if pipe.read_to_end(&mut bytes).is_ok() {
            let _ = sender.send(bytes);
        }
    });
    return receiver;
}

/// What:
///     Stops a program that missed its deadline and returns the error to give back.
/// Why:
///     Waiting for a killed program can block for as long as the drive is silent,
///     so another thread does it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.kill('SIGKILL');
/// return new Error('did not finish in time');
/// ```
fn stopped(
    mut child: Child,
    program: &str,
    deadline: Duration,
) -> io::Error {
    std::thread::spawn(move || {
        // Both failures mean the program has ended already.
        let _ = child.kill();
        let _ = child.wait();
    });
    // `io::Error::new` builds an error of a chosen kind; `format!` is a template string,
    // and `{deadline:?}` prints the duration with its unit.
    return io::Error::new(
        io::ErrorKind::TimedOut,
        format!("{program} did not finish within {deadline:?}"),
    );
}

/// What:
///     `std::process::Command::output` with a deadline.
///     `&mut Command` lends the description for changing.
/// Why:
///     A program that asks a silent drive never ends.
///
/// # Errors
///
/// When the program does not start,
/// or does not finish within `deadline`
/// (the kind is then `TimedOut`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(program, args, { timeout: deadline }) // but never waiting for a child that cannot die
/// ```
pub fn output_within(
    command: &mut Command,
    deadline: Duration,
) -> io::Result<ProgramOutput> {
    let started: Instant = Instant::now();
    // `to_string_lossy` turns the program's name into printable text for messages.
    let program: String = command.get_program().to_string_lossy().into_owned();
    // `?` hands an error straight back to the caller; on success it gives the value.
    let mut child: Child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error: io::Error| {
            return io::Error::new(error.kind(), format!("{program} did not start: {error}"));
        })?;
    // `take` moves the pipe out of the record and leaves `None`;
    // `let ... else` leaves the function when there is none.
    let (Some(stdout_pipe), Some(stderr_pipe)) = (child.stdout.take(), child.stderr.take()) else {
        return Err(io::Error::other(format!("{program} started without pipes")));
    };
    let stdout: Receiver<Vec<u8>> = read_on_a_thread(stdout_pipe);
    let stderr: Receiver<Vec<u8>> = read_on_a_thread(stderr_pipe);
    let Ok(printed) = stdout.recv_timeout(deadline.saturating_sub(started.elapsed())) else {
        return Err(stopped(child, &program, deadline));
    };
    let Ok(complained) = stderr.recv_timeout(deadline.saturating_sub(started.elapsed())) else {
        return Err(stopped(child, &program, deadline));
    };
    // The pipes are closed, so the program is ending; `try_wait` asks without blocking.
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(ProgramOutput {
                status,
                stdout: printed,
                stderr: complained,
            });
        }
        if started.elapsed() >= deadline {
            return Err(stopped(child, &program, deadline));
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "answering_within_a_deadline_tests.rs"]
mod tests;
