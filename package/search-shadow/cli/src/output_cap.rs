//! What:
//! The cap on how much of the real tool's two streams the shadow passes on.
//! A run whose stream is not a terminal runs the real tool as a child with that stream on a pipe of its own,
//! the shadow copies those bytes on while that stream's count is under the cap,
//! and once either stream's count is past the cap the shadow closes both pipes,
//! writes one line to standard error naming the stream that passed,
//! and ends with `CAPPED_EXIT_CODE`.
//! A stream on a terminal is never capped:
//! there the tool keeps the caller's own descriptor for that stream,
//! and a run with a terminal on each stream still has the shim replace itself with the real tool.
//! Why:
//! An `rg` over a tree that is not a repository printed 13,328,044,032 bytes into a 16 GiB tmpfs and filled it
//! (issue 3474),
//! and the owner answered that issue's closing question "Cap its output" on 2026-11-10.
//! The refusal policies cannot cover that case:
//! they need a repository root or a widening flag,
//! and an ordinary pattern over an ordinary tree prints gigabytes with neither.
//! The owner then answered on 2026-12-01 that standard error gets a pipe and a bound of its own:
//! when either stream passes 8 MiB the shadow closes both pipes,
//! prints one line that says which stream,
//! gives the program five seconds,
//! kills it and ends with status 124
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "Four answers of the morning of 2026-12-01").
//! What the cap costs and what it does not change is in the crate's `README.md`,
//! section "The output cap".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // output-cap.ts
//! export function runCapped(name: string, real: string, args: Buffer[], capped: CappedStreams): number { ... }
//! ```
//!
//! The parts are one file each,
//! in the order they depend on one another:
//! the decision the cap turns on (`what_the_cap_applies_to.rs`),
//! the two streams and the names the lines give them (`the_two_streams_of_a_tool.rs`),
//! one stream's copy that stops at a byte count (`passing_the_output_on.rs`),
//! the loop that waits on both pipes and decides which stream a cut belongs to (`the_loop_that_waits_on_both_pipes.rs`),
//! the stop of a tool the cap caught (`stopping_the_tool.rs`),
//! what each tool itself offers to print less (`ways_to_read_less.rs`),
//! the lines a stopped or failed run prints (`what_a_stopped_or_failed_run_prints.rs`),
//! the end of a run a caller's signal stopped (`ending_by_the_callers_signal.rs`),
//! and this file,
//! which starts the tool and decides the exit code.

/// Imports the owned operating-system text type,
/// the shape of an argument that may not be valid UTF-8.
use std::ffi::OsString;

/// Imports `io` for the error type and its kinds,
/// which decide whether a reader left or the output could not be delivered,
/// and the two locked handles the copy writes the caller's streams through.
use std::io::{
    self,
    StderrLock,
    StdoutLock,
};

/// Imports `AsRawFd`,
/// the trait that gives a pipe the number the wait watches.
use std::os::unix::io::AsRawFd;

/// Imports the borrowed path type.
use std::path::Path;

/// What:
/// `use std::os::unix::process::ExitStatusExt;` imports a trait that adds `.signal()` to an exit status:
/// the signal the kernel says ended a child.
/// Why:
/// A tool a signal ended is a run a signal ended,
/// and the ending below needs the number to die of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `status.signal` is a plain field of the object Node's `wait` answers.
/// ```
use std::os::unix::process::ExitStatusExt;

/// Imports `Child` (the started real tool),
/// `ChildStderr` and `ChildStdout` (the pipes carrying its two streams),
/// `Command` (the builder that starts it) and `Stdio` (what its streams are attached to).
use std::process::{
    Child,
    ChildStderr,
    ChildStdout,
    Command,
    Stdio,
};

/// Imports the shell's exit code for a child that ended,
/// which is what a run under the cap reports for a tool that finished.
use crate::child_exit::shell_exit_code;

/// Imports the cap and the two exit codes a capped or undeliverable run ends with,
/// and the code of a tool that could not be started.
use crate::constants::{
    CAPPED_EXIT_CODE,
    EXEC_FAILED_EXIT_CODE,
    MAX_OUTPUT_BYTES,
    OUTPUT_FAILED_EXIT_CODE,
};

/// Imports the record of a start this crate could not make,
/// so a start the capped run cannot make reads the same here as on the plain path.
use crate::refused_start::{
    RefusedStart,
    StartFault,
};

/// Imports the check of the chosen program,
/// the arrival marker of its start,
/// and how a shadow starts the program it chose.
use crate::shadow_identity::{
    StartMode,
    Vetted,
    mark_start,
    vet,
};

/// The signals a caller sends to stop a search,
/// carried to the tool.
use self::carrying_a_stop_signal::{
    carry_to_the_tool,
    listen_for_stop_signals,
    take_carried_signal,
};
/// The end of a run a caller's signal stopped,
/// which is a death by that signal and not a status.
use self::ending_by_the_callers_signal::end_by_the_signal;
/// The stop of a tool the cap caught,
/// and the three states it can leave the tool in.
use self::stopping_the_tool::{
    HowTheToolEnded,
    stop,
};
/// The loop that copies both streams,
/// what one stream in flight is,
/// the copy's answer,
/// and the shipped wait on the two pipes.
use self::the_loop_that_waits_on_both_pipes::{
    Forwarding,
    InFlight,
    copy_until_a_cap_or_an_end,
    wait_on_pipes,
};
/// The two streams,
/// their names and the names of their caps,
/// re-exported because the shim's tests and the crate's line builder ask for them.
pub use self::the_two_streams_of_a_tool::{
    OUTPUT_CAP_TOKEN,
    STANDARD_ERROR_CAP_TOKEN,
    STREAMS,
    Stream,
};
/// The line a failed delivery prints.
use self::what_a_stopped_or_failed_run_prints::could_not_pass_on;
/// The line a run prints when the tool it killed did not go.
use self::what_a_stopped_or_failed_run_prints::did_not_go_line;
/// The line a stopped run prints.
use self::what_a_stopped_or_failed_run_prints::stopped_line;
/// The decision the cap turns on,
/// re-exported because the shim asks it.
pub use self::what_the_cap_applies_to::{
    CappedStreams,
    cap_applies,
    cap_never_applies_to,
    standard_error_is_terminal,
    standard_output_is_terminal,
    streams_to_cap,
};

/// The signals a caller sends to stop a search,
/// carried to the tool.
mod carrying_a_stop_signal;
/// The end of a run a caller's signal stopped.
mod ending_by_the_callers_signal;
/// One stream's copy that stops at a byte count.
mod passing_the_output_on;
/// How a tool the cap caught is ended.
mod stopping_the_tool;
/// The loop that waits on both pipes and counts each stream.
mod the_loop_that_waits_on_both_pipes;
/// The two streams a shadowed tool writes into,
/// and the names a line gives them.
mod the_two_streams_of_a_tool;
/// What each shadowed tool itself offers to print less of a search.
mod ways_to_read_less;
/// The lines a stopped or failed run prints.
mod what_a_stopped_or_failed_run_prints;
/// The one decision the cap turns on.
mod what_the_cap_applies_to;

/// What:
/// `pub fn run_capped(name, real, arguments, capped) -> i32` runs the real tool as a child with each stream the cap
/// decided on attached to a pipe of its own,
/// passes those streams on up to their caps,
/// and answers the exit code the run ends with.
/// Why:
/// The output of a run nothing is watching is the case that filled a tmpfs,
/// and passing it on through a process that stays is the only way to stop it at a byte count.
/// A stream the decision left alone keeps the caller's own descriptor,
/// so a tool whose standard output is a terminal still has that terminal.
/// `name` is the shadowed name the arrival marker and the stopped line quote,
/// `arguments` are the tool's own,
/// and `capped` says which of the two streams is piped and counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runCapped(name: string, real: string, args: Buffer[], capped: CappedStreams): number { ... }
/// ```
pub fn run_capped(
    name: &str,
    real: &Path,
    arguments: &[OsString],
    capped: CappedStreams,
) -> i32 {
    // What:     `listen_for_stop_signals()` makes this process record a stop signal rather than die of one, before
    // anything below can be reached by a signal.
    // Why:      A signal that kills the shadow leaves the tool running with nobody reading its streams, and the
    // recorded signal is what the loop below carries on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // listenForStopSignals();
    // ```
    listen_for_stop_signals();
    // What:     `vet(real, name)` opens the chosen program once and refuses it when it is a shadow or leads to one,
    // and `name` is the name the tool is started under;
    // `vetted.command()` then builds the command that starts the very file that was checked.
    // Why:      A path can be made to name a shadow between the lookup and the start (`shadow_identity.rs`), and the
    // capped run must not open that window just because it needs a pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let vetted: Vetted;
    // try { vetted = vet(real, name); } catch (refusal) { for (const part of parts({ tool: name, program: real, fault: refusal })) console.error(part); return EXEC_FAILED_EXIT_CODE; }
    // ```
    let vetted: Vetted = match vet(real, std::ffi::OsStr::new(name)) {
        Ok(checked) => checked,
        Err(refusal) => {
            // What:     `RefusedStart { ... }` puts the tool a person typed, the program the lookup chose and the reason
            // together, and `.parts()` is what both start paths print.
            // Why:      The capped run's failed start must read exactly as the same fault does on the plain path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(parts({ tool: name, program: real, fault: refusal }));
            // ```
            let refused: RefusedStart = RefusedStart {
                tool: name.to_string(),
                program: real.to_path_buf(),
                fault: StartFault::from(refusal),
            };
            // What:     `refused.say()` writes every part of the refused start to standard error, each on its own line.
            // Why:      The plain path prints those same parts for the same fault.
            refused.say();
            return EXEC_FAILED_EXIT_CODE;
        }
    };
    // What:     `vetted.command()` is a `Command` for the checked program; `args(arguments)` hands the tool its own
    // words and `mark_start(..., StartMode::Spawn, name)` writes the arrival marker that says a shadow started it as a
    // child, under this name.
    // Why:      A shadow the tool reaches (a script that runs one) decides on that marker, and the mode is `Spawn`
    // because this process is the tool's parent and stays alive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = vetted.command();
    // command.args(arguments);
    // markStart(command, 'spawn', name);
    // ```
    let mut command: Command = vetted.command();
    command.args(arguments);
    mark_start(&mut command, StartMode::Spawn, name, crate::own_identity());
    // What:     `streams_in_flight(capped)` gives each stream the decision capped a pipe of the shadow's own, and gives
    // the other stream the caller's descriptor unchanged.
    // Why:      A stream the cap does not count must reach the caller as the tool wrote it,
    // with no pipe, no copy and no second chance of a cut, and the tool keeps the terminal it was given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.stdout = capped.standardOutput ? 'pipe' : 'inherit';
    // command.stderr = capped.standardError ? 'pipe' : 'inherit';
    // ```
    command.stdout(if capped.standard_output {
        Stdio::piped()
    } else {
        Stdio::inherit()
    });
    command.stderr(if capped.standard_error {
        Stdio::piped()
    } else {
        Stdio::inherit()
    });
    // What:     `command.spawn()` starts the child without waiting, and `Child` is the handle that can wait for it,
    // kill it and take its pipes.
    // Why:      The copy below must read while the tool runs; waiting here would hold the whole answer in memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let child: Child;
    // try { child = command.spawn(); } catch (error) { for (const part of parts({ tool: name, program: real, fault: { kind: 'system', error } })) console.error(part); return EXEC_FAILED_EXIT_CODE; }
    // ```
    let mut child: Child = match command.spawn() {
        Ok(started) => started,
        Err(error) => {
            // What:     `StartFault::System { error }` is the system's own answer to the child start, and `RefusedStart`
            // prints it in the same parts as a failed replacement.
            // Why:      One fault, one reading, whichever of the two paths met it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(parts({ tool: name, program: real, fault: { kind: 'system', error } }));
            // ```
            let refused: RefusedStart = RefusedStart {
                tool: name.to_string(),
                program: real.to_path_buf(),
                fault: StartFault::System {
                    error,
                },
            };
            // What:     `refused.say()` writes every part of the refused start to standard error, each on its own line.
            // Why:      A capped run and a plain run must read the same for one fault.
            refused.say();
            return EXEC_FAILED_EXIT_CODE;
        }
    };
    // What:     `child.stdout.take()` and `child.stderr.take()` move the two pipes out of the child handle, so this
    // function owns the reading ends; `ChildStdout` and `ChildStderr` are those ends as something readable.
    // Why:      Dropping a reading end is what tells the tool its reader has gone, which is how a capped run ends the
    // tool without a signal, and both ends must be this process's to close when either stream passes its cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fromTool = capped.standardOutput ? child.stdout : undefined;
    // const messagesFromTool = capped.standardError ? child.stderr : undefined;
    // ```
    let mut from_tool: Option<ChildStdout> = child.stdout.take();
    let mut messages_from_tool: Option<ChildStderr> = child.stderr.take();
    // What:     `io::stdout().lock()` and `io::stderr().lock()` borrow the caller's two streams for the length of the
    // copy, so a write asks for the lock once instead of on every chunk.
    // Why:      The copy is the only writer of each of them under the cap, and a locked handle is what `write_all`
    // needs to be cheap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const toCaller = process.stdout; const toCallerMessages = process.stderr;
    // ```
    let mut to_caller: StdoutLock<'static> = io::stdout().lock();
    let mut to_caller_messages: StderrLock<'static> = io::stderr().lock();
    // What:     `the_copy_of_both_streams(...)` builds the two copies and runs them to one answer, and the loop around
    // it carries a caller's signal on and asks for more of both streams.
    // Why:      A signal arrives in the middle of the copy, and the answer has only to say that it did;
    // the count and the ends of both streams survive in the copies, which is why the answer alone is not enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let outcome: Forwarding;
    // while (true) { const found = copyUntilACapOrAnEnd(...); if (found.kind !== 'interrupted') { outcome = found; break; } carryToTheTool(child); }
    // ```
    let outcome: Forwarding = {
        let mut output_copy: Option<InFlight<'_>> = None;
        if let Some(pipe) = from_tool.as_mut() {
            // What:         `pipe.as_raw_fd()` is the pipe's own number, read before the borrow below because the wait
            // watches that descriptor and the copy reads through it.
            // Why:          The two uses are of one pipe, and the number has to be taken while only one of them borrows
            // it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const descriptor = pipe.fd;
            // ```
            let descriptor: std::os::unix::io::RawFd = pipe.as_raw_fd();
            output_copy = Some(InFlight::new(
                pipe,
                &mut to_caller,
                MAX_OUTPUT_BYTES,
                descriptor,
            ));
        }
        let mut message_copy: Option<InFlight<'_>> = None;
        if let Some(pipe) = messages_from_tool.as_mut() {
            // What:         The same number for the messages' pipe, taken before the copy borrows the pipe.
            // Why:          One wait watches the two pipes by these numbers and never holds the pipes themselves.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const descriptor = pipe.fd;
            // ```
            let descriptor: std::os::unix::io::RawFd = pipe.as_raw_fd();
            message_copy = Some(InFlight::new(
                pipe,
                &mut to_caller_messages,
                MAX_OUTPUT_BYTES,
                descriptor,
            ));
        }
        loop {
            let found: Forwarding = copy_until_a_cap_or_an_end(
                output_copy.as_mut(),
                message_copy.as_mut(),
                &wait_on_pipes,
            );
            if !matches!(found, Forwarding::Interrupted) {
                break found;
            }
            // What:         `carry_to_the_tool(&mut child)` sends the tool the signal the handler recorded, and sends
            // nothing when none is waiting.
            // Why:          `kill <pid>` and `timeout` must end the search as they did before the cap, and the copy
            // then asks for the rest of a stream that is about to end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // carryToTheTool(child);
            // ```
            carry_to_the_tool(&mut child);
        }
    };
    // What:     `drop(...)` closes the reading end of each pipe at once, so the tool's next write to either stream
    // fails with `EPIPE` instead of filling a pipe nobody reads; the second `drop` of `None` closes nothing.
    // Why:      That is what ends a tool the cap caught, and it needs no signal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fromTool?.destroy(); messagesFromTool?.destroy();
    // ```
    drop(from_tool);
    drop(messages_from_tool);
    // What:     This tail decides the exit code and, for a stopped or failed run, prints the line that says so.
    // Why:      Every path ends the run exactly once, and the code is the whole of what a script reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return endingCode(name, real, arguments, child, outcome);
    // ```
    return ending_code(name, real, arguments, &mut child, outcome);
}

/// What:
/// `fn stop_and_say(name: &str, real: &Path, child: &mut Child) -> HowTheToolEnded` stops the tool and,
/// when the system did not report the tool gone,
/// writes the one line that says so.
/// Why:
/// Every path that ends a tool has to say the same thing when the kernel is holding it,
/// and a path that stopped the tool without a word would leave it reading the disk with nobody watching its streams.
/// The line goes to standard error before the caller's own code is decided,
/// so it is there whatever status the run ends with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopAndSay(name: string, real: string, child: ChildProcess): HowTheToolEnded {
///   const ended = stop(child);
///   if (ended.kind === 'did-not-go') console.error(didNotGoLine(name, real, ended.process));
///   return ended;
/// }
/// ```
fn stop_and_say(
    name: &str,
    real: &Path,
    child: &mut Child,
) -> HowTheToolEnded {
    // What:     `stop(child)` is the one stop the crate makes, and its answer is one of the three states.
    // Why:      The line below depends on which state it is, and the caller depends on the same answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = stop(child);
    // ```
    let ended: HowTheToolEnded = stop(child);
    // What:     `if let HowTheToolEnded::DidNotGo { process } = &ended` matches the one state that needs a line, and
    // `&ended` borrows the answer because the caller still needs the whole of it.
    // Why:      A tool the kill ended says nothing extra: the cap's own line already named it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ended.kind === 'did-not-go') console.error(didNotGoLine(name, real, ended.process));
    // ```
    if let HowTheToolEnded::DidNotGo {
        process,
    } = &ended
    {
        eprintln!("{}", did_not_go_line(name, real, *process));
    }
    // What:     This tail hands the state back to the caller, which decides the status from it.
    // Why:      The status rules live in `ending_code` beside the four endings, and one place is enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ended;
    // ```
    return ended;
}

/// What:
/// `fn ending_code(name, real, arguments, child, outcome) -> i32` turns how the copy ended into the code the run ends
/// with,
/// printing one line where the caller has to be told something;
/// a run a caller's signal ended does not answer at all,
/// because it ends by that signal.
/// Why:
/// The four endings differ in more than a number:
/// a complete answer waits for the tool and keeps its status,
/// a capped one stops the tool and reports the cap and the stream that passed it,
/// a reader that left keeps the tool's own status,
/// and a failed delivery reports what the output failed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endingCode(name, real, args, child, outcome): number {
///   if (outcome.kind === 'complete') return endTheRunAsTheToolEnded(wait(child));
///   if (outcome.kind === 'capped') { console.error(stoppedLine(name, args, real, outcome.stream)); stop(child); return CAPPED_EXIT_CODE; }
///   if (outcome.kind === 'failed' && outcome.error.code === 'EPIPE') return shellExitCode(stop(child));
///   console.error(couldNotPassOn(real, outcome.error.message));
///   const toolCode = stop(child)?.code ?? 0;
///   return toolCode === 0 ? OUTPUT_FAILED_EXIT_CODE : toolCode;
/// }
/// ```
fn ending_code(
    name: &str,
    real: &Path,
    arguments: &[OsString],
    child: &mut Child,
    outcome: Forwarding,
) -> i32 {
    return match outcome {
        // What:     `Forwarding::Complete` is both streams ended under their caps; `child.wait()` collects the tool and
        // `shell_exit_code` turns how it ended into the code a shell would report.
        // Why:      Nothing was cut, so the run must be indistinguishable from the tool run alone, status included.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return endTheRunAsTheToolEnded(await wait(child));
        // ```
        Forwarding::Complete => match child.wait() {
            Ok(status) => {
                // What:         `status.signal()` is the signal the kernel says ended the tool, or the absent case for
                // a tool that exited by itself.
                // Why:          A direct run of a tool a signal ended is a process a parent reads as a death by that
                // signal, and a status would be an ending a direct run never produces.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const diedOf = status.signal;
                // ```
                let died_of: Option<libc::c_int> = status.signal();
                if let Some(ending) = died_of {
                    // What:     `end_by_the_signal(ending)` never returns: the kernel ends this process with that
                    // signal's default action, so the `i32` this match arm owes the caller is never produced.
                    // Why:      The tool has been collected by the `wait` above, so no tool is left behind when this
                    // run ends, and a parent reads a death by the signal the tool died of.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // endByTheSignal(ending);
                    // ```
                    end_by_the_signal(ending);
                }
                // What:         `take_carried_signal()` answers a signal the handler recorded that no carry took, which
                // is the caller's stop arriving as the search ended.
                // Why:          Such a stop never reached the tool, so the tool's own status says nothing about it, and
                // a direct run would have died of the signal.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const waiting = takeCarriedSignal();
                // if (waiting !== undefined) endByTheSignal(waiting);
                // ```
                if let Some(waiting) = take_carried_signal() {
                    end_by_the_signal(waiting);
                }
                return shell_exit_code(status);
            }
            Err(error) => {
                eprintln!("{}", could_not_pass_on(real, &error.to_string()));
                OUTPUT_FAILED_EXIT_CODE
            }
        },
        // What:     `Forwarding::Capped(stream)` is a stream past its cap: the line goes to standard error first, so it
        // is there even if the tool has to be killed, and `stop` ends the tool.
        // Why:      A caller that reads one stream gets the beginning of it and one line saying where it stops, which
        // stream passed, and how to read the rest.
        // The cap's own stop is the one end that is a status and not a signal: the shadow is what ended the tool, and
        // no signal of the caller's ended the run, so `CAPPED_EXIT_CODE` says which of the two happened.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(stoppedLine(name, args, real, stream)); stop(child); return CAPPED_EXIT_CODE;
        // ```
        Forwarding::Capped(stream) => {
            eprintln!("{}", stopped_line(name, arguments, real, stream));
            let _: HowTheToolEnded = stop_and_say(name, real, child);
            CAPPED_EXIT_CODE
        }
        // What:     `Forwarding::Failed(error) if error.kind() == io::ErrorKind::BrokenPipe` is a reader that stopped
        // listening, which is the ordinary close `rg PATTERN | head` gives the tool without a shadow.
        // Why:      It is not the cap and not a failure of the shadow: the run keeps the tool's own status, and a tool
        // that ends by itself inside the stop's grace adds no line at all. `stop_and_say` can still print one, for a
        // tool the system does not report gone inside the bound: that tool may still be running, so the line about it
        // is printed and the run ends `1`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (outcome.error.code === 'EPIPE') { const status = stop(child); return status === undefined ? OUTPUT_FAILED_EXIT_CODE : shellExitCode(status); }
        // ```
        Forwarding::Failed(error) if error.kind() == io::ErrorKind::BrokenPipe => {
            match stop_and_say(name, real, child) {
                HowTheToolEnded::ByItself(status) => shell_exit_code(status),
                HowTheToolEnded::Killed
                | HowTheToolEnded::DidNotGo {
                    ..
                } => OUTPUT_FAILED_EXIT_CODE,
            }
        }
        // What:     `Forwarding::Interrupted` cannot reach here, because the loop above carries every interruption and
        // asks the copy for more of both streams.
        // Why:      A silent answer would hide a defect in that loop, and the code below is the shortest honest one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return OUTPUT_FAILED_EXIT_CODE;
        // ```
        Forwarding::Interrupted => OUTPUT_FAILED_EXIT_CODE,
        // What:     Every other `Forwarding::Failed` is an output that did not arrive (a full disk, an input/output
        // error);
        // `could_not_pass_on` names it, and the tool is stopped.
        // Why:      The stream the caller read is short, so the run must not look like one that delivered it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(couldNotPassOn(real, error.message));
        // const toolCode = stop(child)?.code ?? 0;
        // return toolCode === 0 ? OUTPUT_FAILED_EXIT_CODE : toolCode;
        // ```
        Forwarding::Failed(error) => {
            eprintln!("{}", could_not_pass_on(real, &error.to_string()));
            // What:     The tool's own status is kept when it reported a failure, and a tool that reported success
            // gets `OUTPUT_FAILED_EXIT_CODE`; `tool_code` is 0 for a tool that had to be killed, which claimed no
            // success of its own.
            // Why:      A script may branch on how the search failed, and that reason survives a delivery failure;
            // but a tool that said it succeeded cannot pass for one whose output arrived.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ended = stopAndSay(name, real, child); const toolCode = ended.kind === 'by-itself' ? shellExitCode(ended.status) : 0;
            // ```
            let tool_code: i32 = match stop_and_say(name, real, child) {
                HowTheToolEnded::ByItself(status) => shell_exit_code(status),
                HowTheToolEnded::Killed
                | HowTheToolEnded::DidNotGo {
                    ..
                } => 0,
            };
            if tool_code == 0 {
                return OUTPUT_FAILED_EXIT_CODE;
            }
            return tool_code;
        }
    };
}
