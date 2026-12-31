//! What:
//! The value the seam takes and the value it gives:
//! `RunRequest` (the program,
//! its arguments,
//! an optional environment,
//! an optional working directory,
//! and an optional deadline),
//! `RunOutcome` (the two streams and the exit code),
//! `TheEndOfAProgram` (how the program ended or did not start),
//! and `TheProgramsAnswer`,
//! the answer the wait builds before the outcome is decoded from it.
//! Why:
//! A request is a plain value so a fake can record it and a test can compare it,
//! every field of a start is written down rather than passed as an argument list,
//! and a caller tells "the program answered" from "this command ended it" by reading one field
//! instead of two optional durations that could hold the impossible pair.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-request-and-what-a-program-answers.ts
//! export type RunRequest = { command: string; args: string[]; env?: Record<string, string>; cwd?: string; deadlineMs?: number };
//! export type TheEndOfAProgram = { kind: 'ended-on-its-own' } | { kind: 'stopped-at-the-deadline'; waitedMs: number } | { kind: 'still-running-after-the-stop'; waitedMs: number; stoppedForMs: number };
//! export type RunOutcome = { stdout: string; stderr: string; code: number; end: TheEndOfAProgram };
//! export type TheProgramsAnswer = { output: { status: ExitStatus; stdout: Uint8Array; stderr: Uint8Array }; end: TheEndOfAProgram };
//! ```

/// Imports `BTreeMap` from `std::collections`,
/// the sorted map the child environment is carried in.
use std::collections::BTreeMap;
/// Imports `PathBuf` from `std::path`,
/// an owned path,
/// its sibling `Path` being a borrowed one.
use std::path::PathBuf;
/// Imports `Output` from `std::process`,
/// the exit status and the two streams a finished program left.
use std::process::Output;
/// Imports `Duration` from `std::time`,
/// the length of a wait.
use std::time::Duration;

/// The arguments as owned texts.
fn texts(arguments: &[&str]) -> Vec<String> {
    let mut owned: Vec<String> = Vec::new();
    for argument in arguments {
        owned.push((*argument).to_string());
    }
    return owned;
}

/// What:
/// One program start:
/// the program (a name looked up on `PATH`,
/// or a path),
/// its arguments,
/// an optional full environment and an optional working directory.
/// Why:
/// A plain value,
/// so a fake can record it and a test can compare it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunRequest = { command: string; args: string[]; env?: Record<string, string>; cwd?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunRequest {
    /// The program name or path.
    pub command: String,
    /// The arguments,
    /// one per element,
    /// never split by a shell.
    pub args: Vec<String>,
    /// The complete environment of the child;
    /// `None` means it inherits this process's.
    pub env: Option<BTreeMap<String, String>>,
    /// The working directory;
    /// `None` means this process's.
    pub cwd: Option<PathBuf>,
    /// What:
    /// How long the program may take before this command ends it,
    /// or `None` for a wait that no deadline ends.
    /// Why:
    /// Most programs this command starts are waited for however long they need,
    /// so a slow download or a compile is read and not cut off;
    /// the two read-only `rustup` questions are the ones an owner's decision gives a deadline,
    /// because a hang on them stops an unattended run for ever and costs no state to end.
    pub deadline: Option<Duration>,
}

/// The methods of `RunRequest`.
impl RunRequest {
    /// A request with the process's own environment and working directory.
    pub fn new(
        command: &str,
        args: &[&str],
    ) -> RunRequest {
        return RunRequest {
            command: command.to_string(),
            args: texts(args),
            env: None,
            cwd: None,
            deadline: None,
        };
    }

    /// A copy with the child environment set.
    pub fn with_env(
        mut self,
        env: BTreeMap<String, String>,
    ) -> RunRequest {
        self.env = Some(env);
        return self;
    }

    /// A copy with the working directory set.
    pub fn with_cwd(
        mut self,
        cwd: PathBuf,
    ) -> RunRequest {
        self.cwd = Some(cwd);
        return self;
    }

    /// What:
    /// A copy that ends the program when `deadline` passes.
    /// Why:
    /// Only the two read-only `rustup` questions are given one,
    /// so a caller that sets it is saying it can read the question as unreadable rather than wait.
    pub fn with_deadline(
        mut self,
        deadline: Duration,
    ) -> RunRequest {
        self.deadline = Some(deadline);
        return self;
    }

    /// The request as one line (`cargo binstall --no-confirm ...`),
    /// for logs and test assertions.
    pub fn line(&self) -> String {
        let mut line: String = self.command.clone();
        for argument in &self.args {
            line.push(' ');
            line.push_str(argument);
        }
        return line;
    }
}

/// What a finished program printed and how it ended;
/// a program that could not start has code 1 and the reason in `stderr`,
/// so callers handle one shape.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunOutcome {
    /// Standard output as text (invalid UTF-8 replaced).
    pub stdout: String,
    /// Standard error as text.
    pub stderr: String,
    /// The exit code;
    /// 1 when the program could not start or was killed by a signal,
    /// and 1 as well when this command ended it at its deadline.
    pub code: i32,
    /// What:
    /// How the program ended,
    /// which is three states and not one:
    /// it ended of its own accord,
    /// this command stopped it and it ended,
    /// or this command stopped it and it was still there after the stop's own bound.
    /// Why:
    /// A question this command ended is not an answer:
    /// a caller that reads an empty standard output as "the toolchain holds nothing" would record a state the program never gave,
    /// so the fact is a field of its own and both streams are empty when it is set.
    /// The third state is the one a `kill` cannot reach:
    /// a program the kernel is holding does not act on a signal,
    /// and the sentence a person reads has to say so instead of promising an end that did not come.
    pub end: TheEndOfAProgram,
}

/// What:
/// How a program this command started ended,
/// as the callers have to tell the states apart:
/// `EndedOnItsOwn`,
/// `CouldNotStart`,
/// `StoppedAtTheDeadline(Duration)`,
/// and `StillRunningAfterTheStop { at_the_deadline_after, stopped_for }`.
/// Why:
/// Two `Option<Duration>` fields could hold the impossible pair "no deadline ended it,
/// but a stop it did not answer",
/// a program the system refused to start is not a program that exited nonzero,
/// and the sentence for a stopped question differs by whether the stop took:
/// an enumerated state makes the impossible pair unrepresentable,
/// and every reader of the outcome asks its question of that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheEndOfAProgram =
///   | { kind: 'ended-on-its-own' }
///   | { kind: 'could-not-start' }
///   | { kind: 'stopped-at-the-deadline'; waited: number }
///   | { kind: 'still-running-after-the-stop'; waited: number; stoppedFor: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TheEndOfAProgram {
    /// The program ended by itself,
    /// and its status is the one the answer carries.
    EndedOnItsOwn,
    /// The system refused to start the program at all,
    /// and no status of the program exists.
    CouldNotStart,
    /// The deadline passed,
    /// this command sent a stop,
    /// and the program was gone inside the bound.
    StoppedAtTheDeadline(
        /// How long this command waited,
        /// from starting the program to the status it read.
        Duration,
    ),
    /// What:
    /// The deadline passed,
    /// this command sent a stop,
    /// and the program was still there when the bound ran out.
    /// Why:
    /// Nothing this command can do ends such a program:
    /// one in an uninterruptible wait inside the kernel acts on no signal until that call returns.
    StillRunningAfterTheStop {
        /// How long this command waited,
        /// from starting the program to giving up on the stop.
        at_the_deadline_after: Duration,
        /// How long the program was asked to stop before this command gave up on it.
        stopped_for: Duration,
    },
}

/// The methods of `TheEndOfAProgram`.
impl TheEndOfAProgram {
    /// What:
    /// `fn the_deadline_ended_it(&self) -> bool` says whether this command's own deadline is what ended the wait.
    /// Why:
    /// The callers that must not read an ended question as an answer ask this one question,
    /// and the two stopped states answer it the same way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function theDeadlineEndedIt(end: TheEndOfAProgram): boolean { return end.kind !== 'ended-on-its-own'; }
    /// ```
    pub fn the_deadline_ended_it(&self) -> bool {
        return match self {
            Self::EndedOnItsOwn | Self::CouldNotStart => false,
            Self::StoppedAtTheDeadline(_)
            | Self::StillRunningAfterTheStop {
                ..
            } => true,
        };
    }

    /// What:
    /// `fn waited(&self) -> Option<Duration>` is how long this command waited before its deadline ended the wait,
    /// or `None` when the program ended by itself.
    /// Why:
    /// The sentence a person reads gives the figure,
    /// and a question nobody ended has none to give.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waited(end: TheEndOfAProgram): number | undefined { return end.kind === 'ended-on-its-own' ? undefined : end.waited; }
    /// ```
    pub fn waited(&self) -> Option<Duration> {
        return match self {
            Self::EndedOnItsOwn | Self::CouldNotStart => None,
            Self::StoppedAtTheDeadline(waited) => Some(*waited),
            Self::StillRunningAfterTheStop {
                at_the_deadline_after,
                ..
            } => Some(*at_the_deadline_after),
        };
    }

    /// What:
    /// `fn still_running_after_the_stop(&self) -> bool` says whether the stop did not end the program.
    /// Why:
    /// The failure sentence adds its clause about a program that may still be running on exactly this state,
    /// and no caller has to match the states itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function stillRunningAfterTheStop(end: TheEndOfAProgram): boolean { return end.kind === 'still-running-after-the-stop'; }
    /// ```
    pub fn still_running_after_the_stop(&self) -> bool {
        return matches!(self, Self::StillRunningAfterTheStop { .. });
    }
}

/// The methods of `RunOutcome`.
impl RunOutcome {
    /// Whether the program exited with code 0.
    pub fn succeeded(&self) -> bool {
        return self.code == 0;
    }

    /// Whether the system refused to start the program at all,
    /// which is a fact about the start and not a status the program returned.
    pub fn could_not_start(&self) -> bool {
        return self.end == TheEndOfAProgram::CouldNotStart;
    }

    /// Standard error if it printed any,
    /// otherwise standard output:
    /// the text to show when a command failed.
    pub fn failure_text(&self) -> String {
        if self.stderr.trim().is_empty() {
            return self.stdout.trim().to_string();
        }
        return self.stderr.trim().to_string();
    }
}

/// What:
/// What waiting for a program answered:
/// the exit status,
/// the two streams it printed,
/// and how the program ended.
/// Why:
/// The caller builds its outcome from this,
/// and the deadline has to travel beside the answer so a question this command ended is never read as one the program gave;
/// a plain `Output` has no room for that fact,
/// and a program the stop did not end has no status to give.
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheProgramsAnswer = { output: Output; end: TheEndOfAProgram };
/// ```
pub(crate) struct TheProgramsAnswer {
    /// The exit status and the two streams.
    pub output: Output,
    /// How the program ended.
    pub end: TheEndOfAProgram,
}
