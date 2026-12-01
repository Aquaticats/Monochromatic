//! What:
//! The mark a scope start leaves at the moment the command is about to start,
//! the reading of that mark once the start has ended,
//! and the script of the program that writes it.
//! Why:
//! A launcher and the command it starts share one standard error,
//! so a command that prints the launcher's own refusal of this call's deadline is,
//! in the text alone,
//! a launcher that was refused:
//! `bounded_run_deadline_refusal` reads words,
//! and words of that shape are not evidence about a process.
//! The mark is the evidence such a command cannot give:
//! one byte written on a pipe the command never holds,
//! by a program this tool puts between the launcher and the command.
//! Where the byte comes from:
//! `systemd-run --scope` moves its own process into the scope and then becomes the program (`execvpe`,
//! line 2727 of
//! `src/run/run.c` at v262),
//! so the program it was given runs as the scope's first process.
//! That program is now `/bin/sh` with one line:
//! it writes the byte,
//! closes the descriptor,
//! and replaces itself with the command,
//! so the command starts only after the byte was written and never holds the pipe.
//! The one case the reading cannot tell:
//! a channel whose write end some process kept open after the launcher ended.
//! That is answered `Unknown`,
//! and `Unknown` never runs the command again (`bounded_run_fallback`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scope-start-mark.ts: aChannel(cancel), theStartVerdict(mark), theMarkerScript(fd), theLineOfAStartNotRunAgain(...)
//! ```

/// What:
/// `use std::io;` imports the standard library's input/output module so this file can name it unqualified.
/// Why:
/// The channel is a pipe of the operating system,
/// and a read of it answers an `io::Error` when it fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an I/O failure is an ordinary thrown Error in TS
/// ```
use std::io;
/// What:
/// `use std::os::fd::OwnedFd;` imports the owned file descriptor.
/// Why:
/// The write end of the channel is handed to the launcher and must be closed when this process is done with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // node closes a descriptor with `filehandle.close()`
/// ```
use std::os::fd::OwnedFd;
/// What:
/// `use std::sync::Arc;` imports the reference-counted pointer type that is safe to share between threads.
/// Why:
/// The worker that reads the channel and the run that ends share one cancel flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an AbortSignal handed to two callers
/// ```
use std::sync::Arc;
/// What:
/// `use std::sync::atomic::AtomicBool;` imports the flag the worker looks at between reads.
/// Why:
/// A run that ends without reading the mark must not leave its worker reading a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the `aborted` flag of an AbortSignal
/// ```
use std::sync::atomic::AtomicBool;
/// What:
/// `use std::sync::mpsc::{Receiver, RecvTimeoutError};` imports the receiving end of a channel and the answer of a read that
/// waited too long.
/// Why:
/// The worker answers on its own thread,
/// and the reading waits for it with the same grace every other output worker gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a promise and `withTimeout(promise, grace)`
/// ```
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
};
/// What:
/// `use crate::bounded_io::collect;` imports the cancellable pipe reader the rest of a run uses.
/// Why:
/// The mark is read off a pipe like any other,
/// so it is read by the one worker this crate already has instead of a second one that would have to be cancelled the same
/// way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collect } from 'crate/bounded_io'
/// ```
use crate::bounded_io::collect;
/// What:
/// `use crate::bounded_run::READER_GRACE;` imports the span an output worker is given before its answer is taken as missing.
/// Why:
/// The mark's worker is one of those,
/// so a channel that is still open after the launcher ended is read as an answer that could not be taken and not as a
/// refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { READER_GRACE } from 'crate/bounded_run'
/// ```
use crate::bounded_run::READER_GRACE;

/// What:
/// `pub(crate) const THE_MARKERS_PROGRAM: &str = "/bin/sh";` is the program that writes the mark.
/// Why:
/// The mark must be written by code the command cannot write for,
/// in the one moment between the scope existing and the command's own image taking over,
/// and the shell of the host is the smallest program that can write a byte to a given descriptor,
/// close it,
/// and replace itself with another program.
/// It is the shell of the host and not a program of this crate:
/// this crate has one binary,
/// and a test build's binary is the test harness,
/// so the same shell runs in a control as in production (TAE).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMarkersProgram = '/bin/sh'
/// ```
pub(crate) const THE_MARKERS_PROGRAM: &str = "/bin/sh";

/// What:
/// `const THE_MARKERS_FIRST_DESCRIPTOR_NUMBER: i32 = 200;` is the lowest number the mark's descriptor is given.
/// Why:
/// The launcher holds descriptors of its own while it talks to the manager,
/// and the lowest one it may open for itself is small,
/// so the mark is moved above every number a program would reach on its own:
/// the descriptor of a pipe is the lowest unused number,
/// which the first three streams and a handful of opens reach.
/// Where 200 comes from,
/// and what it does not rest on:
/// it is a pick,
/// with this reason,
/// and no limit of the operating system or of another program decides it.
/// The mark must sit above every number a program reaches in its first moments,
/// and those numbers are few:
/// the first three streams,
/// and the files a launcher itself opens.
/// Measured through this crate's own start,
/// the largest number a command holds at its first moment there is 4
/// (0, 1 and 2, the pipe the run gave the command, and the folder a program has open while it lists itself),
/// and the control `the_numbers_a_command_holds_at_its_first_moment_are_below_the_markers_number` prints that listing.
/// What a process limit of open files below 201 does:
/// `F_DUPFD` then asks for a number above the limit,
/// which the kernel refuses with `EINVAL`
/// (`man 2const F_DUPFD`: "arg is negative or is greater than the maximum allowable value (see the discussion of RLIMIT_NOFILE in getrlimit(2))"),
/// so `a_channel` answers the start as one with no mark,
/// `the_verdict` answers `StartVerdict::Unknown`,
/// and the command still runs,
/// once:
/// a start that cannot be marked loses its evidence and not its command,
/// and `Unknown` is the one answer that never runs a command twice (`bounded_run_fallback`).
/// `i32` is the type the operating system names a descriptor with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMarkersFirstDescriptorNumber = 200
/// ```
const THE_MARKERS_FIRST_DESCRIPTOR_NUMBER: i32 = 200;

/// What:
/// `pub(crate) enum StartVerdict` is what the end of a start shows about the command:
/// it ran,
/// it did not run,
/// or neither can be told.
/// Why:
/// A second run may rest only on the first of these being false,
/// and a start that cannot be read leaves the question open rather than answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartVerdict = 'ran' | 'did-not-run' | 'unknown'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StartVerdict {
    /// The mark arrived:
    /// the program that writes it ran,
    /// and it writes only to start the command.
    Ran,
    /// The channel ended without a byte:
    /// every process that could have written the mark is gone,
    /// and none of them reached the line.
    DidNotRun,
    /// No channel was made,
    /// or one was still open after the launcher ended,
    /// or its worker failed.
    Unknown,
}

/// How a verdict reads in a sentence.
impl StartVerdict {
    /// What:
    /// `pub(crate) fn said(self) -> &'static str` is the verdict in words a person reads.
    /// Why:
    /// The one line a run prints about a start it did not repeat says which of the three it met.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// said(): string
    /// ```
    pub(crate) fn said(self) -> &'static str {
        return match self {
            StartVerdict::Ran => "the command is shown to have started",
            StartVerdict::DidNotRun => "the command is shown not to have started",
            StartVerdict::Unknown => "whether the command started cannot be told",
        };
    }
}

/// What:
/// `pub(crate) struct ScopeStartMark` is the reading end of a scope start's mark,
/// or the record that no channel could be made for this start.
/// Why:
/// The two ways a start can leave no mark are one thing to the run that reads it:
/// a start of a process group has no launcher to mark anything,
/// and a host whose pipe could not be made has no channel,
/// and both are `Unknown` to a caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ScopeStartMark { readonly channel?: Receiver<Buffer> }
/// ```
pub(crate) struct ScopeStartMark {
    /// The worker's answer,
    /// or `None` where this start had no channel.
    channel: Option<Receiver<io::Result<Vec<u8>>>>,
}

/// How a start's mark is made and read.
impl ScopeStartMark {
    /// What:
    /// `pub(crate) fn unwritten() -> ScopeStartMark` is the mark of a start that has no channel.
    /// Why:
    /// A process group has no launcher,
    /// and a host whose pipe or descriptor cannot be made still runs its command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static unwritten(): ScopeStartMark
    /// ```
    pub(crate) fn unwritten() -> ScopeStartMark {
        return ScopeStartMark {
            channel: None,
        };
    }

    /// What:
    /// `pub(crate) fn the_verdict(self) -> StartVerdict` reads the mark once the start has ended.
    /// Why:
    /// A byte means the program that writes it ran,
    /// and that program writes the byte and then replaces itself with the command,
    /// so the command started;
    /// a channel that ended without a byte means no process reached that line,
    /// so the command did not start.
    /// A channel still open after the launcher ended,
    /// a worker that failed,
    /// and a start that was never given a channel
    /// answer `Unknown`:
    /// the caller then reports the first start's own result instead of running the command again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theVerdict(): StartVerdict
    /// ```
    pub(crate) fn the_verdict(self) -> StartVerdict {
        let Some(receiver) = self.channel else {
            return StartVerdict::Unknown;
        };
        return match receiver.recv_timeout(READER_GRACE) {
            Ok(Ok(bytes)) if !bytes.is_empty() => StartVerdict::Ran,
            Ok(Ok(_)) => StartVerdict::DidNotRun,
            Ok(Err(_)) => StartVerdict::Unknown,
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => StartVerdict::Unknown,
        };
    }
}

/// What:
/// `pub(crate) fn a_channel(cancel) -> (ScopeStartMark, Option<OwnedFd>)` makes the pipe a scope start's mark is written on,
/// starts its worker,
/// and answers the reading end with the write end at a number the launcher cannot have opened for something of its own.
/// Why:
/// The write end is handed to the launcher and must reach the marker program,
/// so it is given one number above every descriptor a program opens in its first moments
/// (`THE_MARKERS_FIRST_DESCRIPTOR_NUMBER`);
/// the number is what the marker's line names,
/// so it is answered with the descriptor rather than guessed at by a caller.
/// A pipe or a descriptor that cannot be made costs this start its mark,
/// not its command:
/// the command runs and a question about it stays open,
/// which is the safe direction (`StartVerdict::Unknown`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aChannel(cancel: AbortSignal): [ScopeStartMark, OwnedFd | undefined]
/// ```
pub(crate) fn a_channel(cancel: Arc<AtomicBool>) -> (ScopeStartMark, Option<OwnedFd>) {
    let (reading, writing) = match rustix::pipe::pipe() {
        Ok(pair) => pair,
        Err(_) => return (ScopeStartMark::unwritten(), None),
    };
    // What:     `fcntl_dupfd_cloexec` answers the lowest unused number at or above the one asked for, still closing on exec,
    //           so the marker's number is known here and the launcher's own programs never take it.
    // Why:      The marker names the number in its line, so a number this process does not hold would write nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marked = fcntlDupFdCloexec(writing, theMarkersFirstDescriptorNumber)
    // ```
    let marked: OwnedFd =
        match rustix::io::fcntl_dupfd_cloexec(&writing, THE_MARKERS_FIRST_DESCRIPTOR_NUMBER) {
            Ok(descriptor) => descriptor,
            Err(_) => return (ScopeStartMark::unwritten(), None),
        };
    return (
        ScopeStartMark {
            channel: Some(collect(reading, cancel)),
        },
        Some(marked),
    );
}

/// What:
/// `pub(crate) fn the_marker_script(descriptor: i32) -> String` is the line the marker program runs before the command.
/// Why:
/// It writes one byte on the descriptor of the mark,
/// closes that descriptor so the command never holds it,
/// and replaces itself with the command,
/// whose arguments follow whole:
/// nothing of the command's own text is quoted into the line,
/// since the shell is given the command and its arguments as its own arguments after the program name.
/// The descriptor is a number in the line and not a variable:
/// a redirection from an expanded word is read differently by the shells,
/// and this line is the one moment the whole rule rests on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMarkerScript(descriptor: number): string
/// ```
pub(crate) fn the_marker_script(descriptor: i32) -> String {
    // What:     `printf x 1>&<n>` writes one byte where the descriptor points; `exec <n>&-` closes it; `exec "$@"` becomes the
    //           command with the arguments the launcher gave after the program name.
    // Why:      A failed write must fail the start rather than run a command whose start left no mark, so `|| exit 1` stands
    //           between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `printf x 1>&${descriptor} || exit 1; exec ${descriptor}>&-; exec "$@"`
    // ```
    return format!("printf x 1>&{descriptor} || exit 1; exec {descriptor}>&-; exec \"$@\"");
}

/// What:
/// `pub(crate) fn the_line_of_a_start_not_run_again(verdict, reason, rerun) -> String` is the one line a run prints when its
/// launcher's refusal words came back but the start is not shown to have failed to run the command.
/// Why:
/// The words alone once meant the command had not run and could be started again;
/// they no longer do,
/// so the run says what it saw,
/// what it did not do,
/// and what a person can do about it:
/// a start shown to have run its command gives that command's own result,
/// and a start that cannot be told gives the first start's result as well,
/// because running the command a second time might run it twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineOfAStartNotRunAgain(verdict: StartVerdict, reason: string, rerun: string): string
/// ```
pub(crate) fn the_line_of_a_start_not_run_again(
    verdict: StartVerdict,
    reason: &str,
    rerun: &str,
) -> String {
    // What:     `sentence` is the end of the line: the start's own verdict, and what a person can do about it.
    // Why:      The two answers need different advice: a command that is shown to have run needs none, and one that cannot be
    //           told needs the person to decide.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sentence = verdict === StartVerdict.Ran
    //   ? '... the command ran once and its own result stands'
    //   : `... run ${rerun} again if you cannot tell whether it already ran`
    // ```
    let sentence: String = match verdict {
        StartVerdict::Ran => {
            "so the command itself printed those words, it ran once, and its own result stands".to_string()
        }
        StartVerdict::DidNotRun | StartVerdict::Unknown => format!(
            "so this tool did not run your command again; run {rerun} again if you cannot tell whether it already ran"
        ),
    };
    return format!(
        "cargo-shadow: the words of a refused scope deadline came back from a start that is not shown to have failed ({reason}); {}; {sentence}",
        verdict.said()
    );
}

/// The controls of the mark and of the reading of it.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "scope_start_mark_tests.rs"]
mod scope_start_mark_tests;
