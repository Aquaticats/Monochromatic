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
/// `use std::os::fd::{AsRawFd, OwnedFd};` imports two things from the standard library's file-descriptor module:
/// `OwnedFd`,
/// a file descriptor this process owns and closes when it is dropped,
/// and `AsRawFd`,
/// the trait whose `as_raw_fd` method reads an owned descriptor's number.
/// Why:
/// The write end of the channel is handed to the launcher,
/// so this process must close its own copy when the start is over,
/// which is what `OwnedFd` does and what a bare number cannot (the sibling `RawFd` is the same value named as a number alone).
/// The marker's line names the number as text,
/// so the number is read off that owned descriptor with `as_raw_fd`,
/// and never from a number typed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // node closes a FileHandle on close(), and filehandle.fd is its number
/// ```
use std::os::fd::{
    AsRawFd,
    OwnedFd,
};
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
/// `const THE_MARKERS_FIRST_DESCRIPTOR_NUMBER: i32 = 9;` is the number the mark's descriptor is given.
/// Why:
/// The marker's line names that number in a redirection,
/// so it must be one a shell's grammar accepts,
/// and a POSIX shell accepts a redirection only up to 9.
/// dash,
/// which is `/bin/sh` on Debian and Ubuntu,
/// refuses `1>&200` with `Syntax error: Bad fd number` and exits 2 before the byte is written,
/// while bash accepts it,
/// so a mark on 200 was written on hosts whose `/bin/sh` is bash and on no other (issue 6849).
/// Measured 2026-12-01 and 2026-12-02 on rented machines with the crate's own binary:
/// on Ubuntu 26.04 (systemd 259,
/// kernel 7.0.0-28,
/// `/bin/sh` a dash) every bounded call failed with status 2 and the shell's `Bad fd number`,
/// and on Fedora 44 (systemd 259,
/// `/bin/sh` a bash) the same calls ran.
/// 9 is the largest number a shell's redirection may name,
/// and it still sits above every number a program reaches in its first moments:
/// measured through this crate's own start,
/// the largest number a command holds at its first moment is 4 on this workstation and 5 on the Ubuntu 26.04 machine
/// (0,
/// 1 and 2,
/// the pipe the run gave the command,
/// and the folder a program has open while it lists itself),
/// and the control `the_numbers_a_command_holds_at_its_first_moment_are_below_the_markers_number` prints that listing and fails
/// when a number reaches this one.
/// The manager passes it through as well:
/// a real `systemd-run --user --scope` measured on systemd 239,
/// 255 and 259 closed no inherited descriptor,
/// and the marker's program held the number the calling shell had opened
/// (`doc/what-enodev-on-a-control-group-file-says-and-whether-descriptor-200-survives-a-scope-start-2026-12-01.md`).
/// What the low number costs:
/// 200 was a number nothing else would have taken,
/// and 9 is one this process may already hold,
/// so `a_channel` answers the start as one with no mark when the descriptor it gets is not the number the line names.
/// That answer is the one a channel that cannot be made gets:
/// `the_verdict` says `StartVerdict::Unknown`,
/// and the command still runs,
/// once.
/// What a process limit of open files below 10 does:
/// `F_DUPFD` then asks for a number above the limit,
/// which the kernel refuses with `EINVAL`
/// (`man 2 fcntl`:
/// "arg is negative or is greater than the maximum allowable value (see the discussion of RLIMIT_NOFILE in getrlimit(2))"),
/// and that limit was 201 before this change and is 10 now,
/// so `a_channel` answers the start as one with no mark,
/// `the_verdict` answers `StartVerdict::Unknown`,
/// and the command still runs,
/// once.
/// A start that cannot be marked loses its evidence and not its command,
/// and `Unknown` is the one answer that never runs a command twice (`bounded_run_fallback`).
/// `i32` is the type the operating system names a descriptor with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMarkersFirstDescriptorNumber = 9
/// ```
pub(crate) const THE_MARKERS_FIRST_DESCRIPTOR_NUMBER: i32 = 9;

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
/// and answers the reading end with the write end at the number the marker's line names.
/// Why:
/// The write end is handed to the launcher and must reach the marker program,
/// and the marker names its number in the line it runs,
/// so the descriptor is answered at exactly `THE_MARKERS_FIRST_DESCRIPTOR_NUMBER` or the start gets no mark at all.
/// That number is one a shell's redirection may name,
/// and a descriptor that lands above it would make the line dash refuses
/// (issue 6849).
/// A pipe or a descriptor that cannot be made at that number costs this start its mark,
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
    // so the marker's number is known here and no other child of this process takes it.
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
    // What:     `number` is the number the kernel gave the write end, which is the number the marker's line will name.
    // Why:      `F_DUPFD` answers a number above the one asked for when this process already holds that one, and a high number is
    // exactly what dash refuses:
    // a start with no mark is better than a start whose launcher never runs the command.
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = marked.fd
    // ```
    let number: i32 = <OwnedFd as AsRawFd>::as_raw_fd(&marked);
    if number != THE_MARKERS_FIRST_DESCRIPTOR_NUMBER {
        // What:     `unwritten()` is the start without a channel, which the reading answers as `Unknown`.
        // Why:      The command must still run, once: a mark that cannot be written loses the evidence and not the command.
        // In TS you'd write (pseudocode):
        // ```ts
        // return [ScopeStartMark.unwritten(), undefined]
        // ```
        return (ScopeStartMark::unwritten(), None);
    }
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
