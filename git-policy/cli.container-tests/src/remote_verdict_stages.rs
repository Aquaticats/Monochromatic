//! The stages of the rented gate that run while the gate program does something else:
//! each runs on a thread of its own,
//! keeps everything it wrote,
//! and is printed in one piece by the program's one thread when it ends,
//! in the order the stages end.

/// Import the catcher of a panic and the wrapper that lets a closure through it.
///
/// What:
///     `catch_unwind` runs a closure and answers `Err` when it panics instead of letting the panic end the thread;
///     `AssertUnwindSafe` states that nothing half changed is read afterwards.
/// Why:
///     A stage that panics still has to answer,
///     or the program would wait for it for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { run(); } catch { }
/// ```
use std::panic::{
    AssertUnwindSafe,
    catch_unwind,
};
/// Import the two ends of a queue between threads.
///
/// What:
///     `Sender` puts values in and `Receiver` takes them out in the order they were put;
///     `channel` makes a pair of them.
/// Why:
///     Each stage's thread sends its answer and the program's thread takes them as they arrive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Promise.race` over the promises still pending.
/// ```
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
/// Import the clock that only moves forward.
///
/// What:
///     `Instant` is a moment used to measure a length of time;
///     its sibling `SystemTime` is a date that can be set back.
/// Why:
///     A stage measures its own length on its own thread,
///     so a program busy elsewhere does not lengthen it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use std::time::Instant;

/// Import the console the ended stages are printed through.
use crate::remote_verdict_console::RemoteGateConsole;
/// Import the report of a stage with a status and the line made of it.
use crate::remote_verdict_step::{
    StepReport,
    seconds_rounded,
    stage_line_of,
};

/// The name the process controls' stage line carries.
pub const CONTROLS_STAGE: &str = "pid-namespace controls";
/// The name the derived base image's stage line carries,
/// printed by the image layer itself.
pub const BASE_IMAGE_STAGE: &str = "base image";
/// The name the image build's stage line carries,
/// printed by the image layer itself.
pub const COMPILE_STAGE: &str = "compile";
/// The name the suite's stage line carries.
pub const SUITE_STAGE: &str = "suite";
/// The name Clippy's stage line carries.
pub const CLIPPY_STAGE: &str = "clippy";

/// How one stage ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StageEnd {
    /// The stage ran to its end and this is its exit status.
    Status(
        /// The exit status.
        i32,
    ),
    /// The stage was never started,
    /// for the reason carried.
    NeverBegan(
        /// Why it was never started.
        String,
    ),
    /// The stage was started and gave no exit status,
    /// for the reason carried.
    NoStatus(
        /// Why it gave no status.
        String,
    ),
}

/// Everything one stage leaves behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StageAnswer {
    /// How it ended.
    pub end: StageEnd,
    /// What it wrote to standard output,
    /// whole.
    pub stdout: Vec<u8>,
    /// What it wrote to standard error,
    /// whole.
    pub stderr: Vec<u8>,
    /// How long it took.
    pub milliseconds: i64,
}

/// One stage that can be handed to a thread of its own.
///
/// What:
///     `Box<dyn FnOnce() -> StageAnswer + Send>` is a closure of any shape that is called at most once
///     and may be moved to another thread.
/// Why:
///     The production stages and a test's stand-ins are different closures behind one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StageJob = () => Promise<StageAnswer>;
/// ```
pub type StageJob = Box<dyn FnOnce() -> StageAnswer + Send>;

/// Run one stage's body and measure it.
pub fn answer_of<Run>(run: Run) -> StageAnswer
where
    Run: FnOnce() -> (StageEnd, Vec<u8>, Vec<u8>),
{
    let started: Instant = Instant::now();
    // The body's three parts, taken apart into three names.
    let (end, stdout, stderr) = run();
    return StageAnswer {
        end,
        stdout,
        stderr,
        milliseconds: i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX),
    };
}

/// One stage that ended,
/// with its name.
#[derive(Debug)]
pub struct EndedStage {
    /// The name its stage line carries.
    pub name: &'static str,
    /// What it left behind.
    pub answer: StageAnswer,
}

/// The stages that were started and not yet taken back.
#[derive(Debug)]
pub struct RunningStages {
    /// Cloned into each stage's thread.
    sender: Sender<EndedStage>,
    /// Where the program's thread takes the answers.
    receiver: Receiver<EndedStage>,
    /// How many answers are still owed.
    running: usize,
}

/// The answer of a stage that gave none of its own.
fn answer_without_output(end: StageEnd) -> StageAnswer {
    return StageAnswer {
        end,
        stdout: Vec::new(),
        stderr: Vec::new(),
        milliseconds: 0,
    };
}

/// Starting stages and taking their answers back.
impl RunningStages {
    /// No stage started yet.
    pub fn new() -> Self {
        // Both ends of one queue.
        let (sender, receiver) = channel::<EndedStage>();
        return Self {
            sender,
            receiver,
            running: 0,
        };
    }

    /// Start one stage on a thread of its own.
    pub fn start(
        &mut self,
        name: &'static str,
        job: StageJob,
    ) {
        self.running += 1;
        // A second handle on the queue for the thread to own.
        let sender: Sender<EndedStage> = self.sender.clone();
        // What: `Builder::spawn` starts a thread and answers `Err` when the machine gives none,
        //       where `thread::spawn` would panic. `move` hands the closure the job and the sender.
        // Why:  a machine without a thread to give still has to get a red line for this stage.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // void job().then((answer) => queue.push({ name, answer }));
        // ```
        let spawned = std::thread::Builder::new()
            .name(String::from(name))
            .spawn(move || {
                let answer: StageAnswer = match catch_unwind(AssertUnwindSafe(job)) {
                    Ok(ended) => ended,
                    Err(_panic) => answer_without_output(StageEnd::NoStatus(String::from(
                        "its thread panicked, and the panic's own message stands on standard error",
                    ))),
                };
                // The receiver lives as long as the program waits, so a refused send has nobody to tell.
                let _sent = sender.send(EndedStage {
                    name,
                    answer,
                });
            });
        if let Err(error) = spawned {
            let _sent = self.sender.send(EndedStage {
                name,
                answer: answer_without_output(StageEnd::NeverBegan(format!(
                    "the machine gave no thread to run it on: {error}"
                ))),
            });
        }
    }

    /// Wait for the next stage to end;
    /// `None` once every started stage was taken back.
    pub fn next_ended(&mut self) -> Option<EndedStage> {
        if self.running == 0 {
            return None;
        }
        // `recv` waits; it fails only when no sender is left, and this value holds one itself.
        let ended: EndedStage = self.receiver.recv().ok()?;
        self.running -= 1;
        return Some(ended);
    }
}

/// No stage started yet,
/// as `new` makes it.
impl Default for RunningStages {
    /// The same as `new`.
    fn default() -> Self {
        return Self::new();
    }
}

/// The line of a stage that was never started.
pub fn never_began_line_of(
    name: &str,
    reason: &str,
) -> String {
    return format!("stage {name}: never began, so this gate is not green: {reason}");
}

/// Print one ended stage in one piece,
/// its output and then its stage line,
/// and answer whether it passed.
pub fn print_ended_stage(
    ended: &EndedStage,
    console: &mut dyn RemoteGateConsole,
) -> bool {
    console.stage_output(
        ended.answer.stdout.as_slice(),
        ended.answer.stderr.as_slice(),
    );
    let seconds: f64 = seconds_rounded(ended.answer.milliseconds as f64);
    let line: String = match &ended.answer.end {
        StageEnd::Status(status) => stage_line_of(&StepReport {
            name: String::from(ended.name),
            seconds,
            status: *status,
        }),
        StageEnd::NeverBegan(reason) => never_began_line_of(ended.name, reason.as_str()),
        StageEnd::NoStatus(reason) => format!(
            "stage {}: {seconds} s, no status, so this gate is not green: {reason}",
            ended.name
        ),
    };
    console.stdout_line(line.as_str());
    if ended.answer.end != StageEnd::Status(0) && ended.name == CONTROLS_STAGE {
        console.stdout_line(
            "the four PID-namespace controls did not all pass, so this gate is not green",
        );
    }
    return ended.answer.end == StageEnd::Status(0);
}
