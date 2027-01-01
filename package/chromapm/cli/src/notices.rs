//! What:
//! The one place this program writes its own words:
//! the report a command prints about what it did on standard output,
//! and the lines it says about its own work on standard error
//! (the wait a long answer takes,
//! the warning about a lock older than the tool that runs,
//! the lines naming what a run left in a folder,
//! the cleanup summary,
//! and the sentence that ends a command that failed).
//! Why:
//! A person reading a terminal or a log needs those words,
//! and a stream that refuses the bytes must not decide what the command did or what it answers:
//! a report is written between two of a command's own steps
//! (`install <tool>` prints what it added to the plan and then runs the sync),
//! and a failure's sentence is the command's own account of a status it has already decided,
//! so a refused write must leave both alone.
//! `println!` and `eprintln!` do not answer that need:
//! they panic on every write error but a closed descriptor,
//! and this crate's release build sets `panic = "abort"`,
//! so a full disk or a pipe whose reader has gone turns one line into `SIGABRT`
//! (`0.2.7-alpha.20` did exactly that for the wait line,
//! and `0.2.7-alpha.21` still did it for every report;
//! `doc/second-pass-reads-of-the-alpha-releases-what-each-confirmed.md` holds the findings).
//! Every word this crate says therefore leaves through this module,
//! and `every_word_this_crate_says_leaves_through_this_module` is the control of that.
//!
//! A report that did not reach standard output whole is the one loss this module can still name:
//! when standard error works,
//! one line there says which report did not arrive and what the stream answered,
//! so a caller is not left with an empty file and no word at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A stderr write and a stdout write that ignore a broken stream.
//! export function say(line: string): void {
//!   try { process.stderr.write(`${line}\n`); } catch { /* courtesy line */ }
//! }
//! export function reportLine(line: string): void {
//!   try { process.stdout.write(`${line}\n`); } catch { /* the work is done either way */ }
//! }
//! ```

/// Imports what this module uses from `std::io`:
/// `Write`,
/// the trait that gives a stream its `write` method,
/// `ErrorKind`,
/// the enum that says why a write was refused,
/// and `IsTerminal`,
/// the trait that says whether a stream belongs to a terminal a person reads.
/// Why:
/// The writer below is one loop over `Write::write`,
/// so a stream that answers "not now" can be told from one that refuses for good,
/// and the one question about standard output being a terminal stays here rather than naming the stream elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: `process.stderr.write` is a method on the global object.
/// ```
use std::io::{
    ErrorKind,
    IsTerminal,
    Write,
};
/// Imports `AtomicBool` and `Ordering` from `std::sync::atomic`,
/// the flag that lets one stream remember that it ran out the wait for room.
/// Why:
/// The two real streams are the process's own,
/// written from every module that says a line,
/// so the memory of one write's expiry has to live beside the stream rather than inside one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: one module-level `let` per stream does the same job.
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Imports `Duration` and `Instant` from `std::time`,
/// the two types that bound how long a refused write is retried.
/// Why:
/// A non-blocking stream that is full answers `EAGAIN` ("not now"),
/// which is a refusal a wait cures,
/// so the writer has to know how long it may wait before it gives up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() arithmetic; TS has no retry loop in the standard library.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Imports the rule a printed line's characters obey,
/// which keeps a path from ending the line or repainting the terminal.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;
/// Imports `Path` from `std::path`,
/// the borrowed path type that rule takes,
/// because a line of prose and a path are shown by the same rule.
use std::path::Path;

/// What:
/// The longest this writer waits for a non-blocking stream to take the bytes it refused.
/// Why:
/// A stream left non-blocking by another process answers `EAGAIN` while it is full,
/// and that answer means "not now",
/// not "never":
/// dropping the notice there loses a warning a retry would have delivered
/// (`0.2.7-alpha.21` did that,
/// and the second-pass read of it named the loss).
/// The wait is bounded because the reader may be a process that stopped reading:
/// an unbounded wait would hold a command that had finished its work.
/// 1 s is far above the time a reader needs to make room for the bytes of one line and far below
/// the wait a blocking stream already imposes,
/// measured on 2026-11-28T08:32:28-05:00 in twenty interleaved rounds of two arms,
/// one write of a 400-byte line each,
/// on this machine:
/// a pipe filled to its capacity,
/// whose writer waits for a reader that drains whole pages,
/// took 0.029 ms at the median and 0.082 ms at its slowest,
/// and the control arm,
/// the same write with the room already there,
/// took 0.024 ms at the median and 0.037 ms at its slowest,
/// so this bound is about twelve thousand times the slowest wait measured (1 s over 0.082 ms),
/// about forty-two thousand times the control arm's median (1 s over 0.024 ms),
/// and about seventy-seven thousand times the 0.013 ms between that arm's median and its slowest sample
/// (1 s over 0.013 ms),
/// every figure recomputed from the two arms above.
/// A reader that stops altogether costs the command this 1 s once for that stream and no more:
/// the first write that runs out the bound remembers it on that stream,
/// and every later write to the same stream makes one attempt and drops
/// (`a_stream_that_ran_out_the_bound_once_costs_the_bound_and_no_more` holds the second,
/// `a_write_a_full_non_blocking_stream_refuses_is_made_when_the_reader_drains` holds the wait,
/// and `a_write_no_reader_takes_gives_up_within_the_bound` holds its end).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_WAIT_FOR_A_STREAM_TO_TAKE_THE_BYTES = 1000;
/// ```
pub(crate) const A_WAIT_FOR_A_STREAM_TO_TAKE_THE_BYTES: Duration = Duration::from_millis(1000);

/// What:
/// The longest pause between two attempts of that wait.
/// Why:
/// The pause doubles from 1 ms so a stream that frees a byte at a time costs few system calls,
/// and the cap keeps the last attempt from being most of the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_LONGEST_PAUSE_BETWEEN_TWO_ATTEMPTS = 20;
/// ```
const THE_LONGEST_PAUSE_BETWEEN_TWO_ATTEMPTS: Duration = Duration::from_millis(20);

/// What:
/// Whether a stream has already run out the wait for room during this command.
/// Why:
/// The bound exists so a reader that stopped reading cannot hold a command that has finished its work,
/// and a bound counted afresh by every write costs a command one wait for every line it says:
/// twelve report lines against a stream nobody reads cost twelve waits,
/// not the one the constant promises.
/// One stream keeps one answer:
/// the write that runs out the bound remembers it,
/// and every later write to that stream makes one attempt and drops.
/// A flag rather than a field on each call because the two real streams belong to the process,
/// and every module that says a line reaches them through the free functions below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheBoundAStreamRanOut { ran_out = false; }
/// ```
pub(crate) struct TheBoundAStreamRanOut {
    /// What:
    /// whether a write to this stream has already run out the bound.
    /// Why:
    /// It is the whole memory:
    /// one flag for one stream for the whole command.
    ran_out: AtomicBool,
}

/// What:
/// The two things a writer may do with this stream's memory:
/// ask it,
/// and set it.
/// Why:
/// Both actions are trivial halves of one fact,
/// and keeping them together is what lets the memory be shared by callers that hold no reference to each other.
impl TheBoundAStreamRanOut {
    /// What:
    /// A stream no write has yet run out the bound on.
    /// Why:
    /// The two real streams start here,
    /// and a control's own stream starts here too.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ranOut = new TheBoundAStreamRanOut();
    /// ```
    pub(crate) const fn not_yet() -> TheBoundAStreamRanOut {
        return TheBoundAStreamRanOut {
            ran_out: AtomicBool::new(false),
        };
    }

    /// What:
    /// Whether a write to this stream has already run out the bound.
    /// Why:
    /// A writer that asks this before it waits is what turns a second wait into one attempt.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasRunOut(): boolean { return this.ranOut; }
    /// ```
    fn has_run_out(&self) -> bool {
        return self.ran_out.load(Ordering::Relaxed);
    }

    /// What:
    /// Remembers that a write to this stream ran out the bound.
    /// Why:
    /// The memory is the whole difference between one wait per command and one per line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remember(): void { this.ranOut = true; }
    /// ```
    fn remember(&self) {
        self.ran_out.store(true, Ordering::Relaxed);
    }

    /// What:
    /// Forgets that this stream ran out the bound,
    /// because it has taken bytes again.
    /// Why:
    /// The bound exists so a reader that stopped reading cannot hold a command that has finished its work;
    /// a reader that takes bytes again is not that reader,
    /// and a flag that never cleared dropped every line after the first stall in the same command,
    /// including a final report written after the reader had drained twice
    /// (the second-pass read of `0.2.7-alpha.23`,
    /// L4:
    /// the report promises that a reader which drains a full pipe delivers every line whole and in order).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tookWords(): void { this.ranOut = false; }
    /// ```
    fn took_words(&self) {
        self.ran_out.store(false, Ordering::Relaxed);
    }
}

/// What:
/// The wait standard error's writes share,
/// for the whole command.
/// Why:
/// A notice is dropped when this stream stops taking bytes,
/// and the lines it carries are the ones a caller most needs on a terminal that stopped reading,
/// so the second notice must not wait out the bound a second time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standardErrorRanOut = new TheBoundAStreamRanOut();
/// ```
static STANDARD_ERROR_RAN_OUT: TheBoundAStreamRanOut = TheBoundAStreamRanOut::not_yet();

/// What:
/// The wait standard output's writes share,
/// for the whole command.
/// Why:
/// A report is the product of a command and a command may print many lines,
/// so a stream nobody reads has to cost one wait rather than one per line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standardOutputRanOut = new TheBoundAStreamRanOut();
/// ```
static STANDARD_OUTPUT_RAN_OUT: TheBoundAStreamRanOut = TheBoundAStreamRanOut::not_yet();

/// What:
/// Why a stream took no more of the words one write carried.
/// Why:
/// The line standard error says about a report that did not arrive names this,
/// and a caller reading either stream needs the difference between a stream that refused the bytes
/// and one that kept saying "not now".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheReasonAStreamTookNoMoreWords = { kind: 'refused', error: Error } | { kind: 'ran-out-the-bound' } | { kind: 'took-nothing' };
/// ```
pub(crate) enum TheReasonAStreamTookNoMoreWords {
    /// The stream answered an error no wait cures,
    /// such as a full disk,
    /// a departed reader,
    /// or a closed descriptor.
    Refused {
        /// What:
        /// the error the stream answered.
        /// Why:
        /// the line standard error says for a lost report names it.
        error: std::io::Error,
    },
    /// The stream took what it took and then answered "not now" for the whole bound.
    RanOutTheBound,
    /// A write earlier in this command ran out the bound on this stream,
    /// so this one made one attempt and left what it could not write.
    RanOutTheBoundEarlier,
    /// The stream took none of the words and answered nothing at all.
    TookNothing,
}

/// What:
/// The words of one write that a stream did not take,
/// and why it stopped taking them.
/// Why:
/// A line about the loss says how much arrived and what the stream answered,
/// which is the whole of what a caller can be told about a report it did not receive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheWordsAStreamLeftBehind { taken: number; of: number; why: TheReasonAStreamTookNoMoreWords }
/// ```
pub(crate) struct TheWordsAStreamLeftBehind {
    /// What:
    /// how many of the words the stream took.
    /// Why:
    /// A reader of the loss line has to know whether nothing arrived or only the end is missing.
    pub(crate) taken: usize,
    /// What:
    /// how many words the write carried.
    /// Why:
    /// The count above means something only against the whole.
    pub(crate) of: usize,
    /// What:
    /// why the stream took no more of them.
    /// Why:
    /// The loss line names this,
    /// and a caller has one more place to look when it says "refused".
    pub(crate) why: TheReasonAStreamTookNoMoreWords,
}

/// What:
/// Whether the words of a report reached standard output whole.
/// Why:
/// A verb whose only product is the text it prints has to end non-zero when that text did not arrive,
/// the way a file tool ends on a write error;
/// the verbs that did work beyond printing keep the status their work gave them instead,
/// so this answer is what tells the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheReportReachedTheStream = 'whole' | 'not-whole';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TheReportReachedTheStream {
    /// Every word went.
    Whole,
    /// The stream refused the words,
    /// or took some and then took no more.
    NotWhole,
}

/// What:
/// What a verb does with the answer the report gave.
/// Why:
/// One rule covers every verb,
/// so no verb decides the question twice:
/// a verb whose whole result is the text it prints ends on the report's fate,
/// and a verb that changed something keeps the status its work gave it.
impl TheReportReachedTheStream {
    /// What:
    /// `fn the_status_when_the_report_is_the_only_product(&self, status_of_the_work: i32) -> i32`
    /// answers `status_of_the_work` when the report arrived whole and the lost-report status otherwise.
    /// Why:
    /// `bin`,
    /// `bin --json`,
    /// `list`,
    /// `outdated` and a `store prune` dry run print the whole of their result,
    /// so a caller that received none of it has nothing and must not read a 0;
    /// a verb that changed a plan,
    /// a lock or a folder has a result of its own and keeps that status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theStatusWhenTheReportIsTheOnlyProduct(statusOfTheWork: number): number
    /// ```
    pub fn the_status_when_the_report_is_the_only_product(
        &self,
        status_of_the_work: i32,
    ) -> i32 {
        return match self {
            TheReportReachedTheStream::Whole => status_of_the_work,
            TheReportReachedTheStream::NotWhole => crate::constants::THE_REPORT_WAS_LOST_EXIT_CODE,
        };
    }

    /// What:
    /// The answer for a report of which this answer is one part and `next` is the part written after it.
    /// Why:
    /// A report of several lines is whole only when every line arrived,
    /// so a verb that prints one line per path must not let its last line decide for the ones before it:
    /// a print whose first of two lines was lost ended 0 while it said so on standard error
    /// (the second-pass read of `0.2.7-alpha.23`,
    /// M1).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// andTheLineAfter(next: TheReportReachedTheStream): TheReportReachedTheStream {
    ///   return next === 'not-whole' ? 'not-whole' : this;
    /// }
    /// ```
    pub fn and_the_line_after(
        self,
        next: TheReportReachedTheStream,
    ) -> TheReportReachedTheStream {
        if next == TheReportReachedTheStream::NotWhole {
            return TheReportReachedTheStream::NotWhole;
        }
        return self;
    }
}

/// What:
/// `fn the_line_and_its_end(line: &str) -> String` returns one line of this program's own words
/// with the sentence rule applied to the whole of it,
/// and one line end after it.
/// Why:
/// A line and its line end go out in one write,
/// which is what keeps a stream from taking the line and refusing its end
/// (`a_notice_line_is_never_written_without_its_line_end` holds it),
/// and the sentence rule is what keeps a character inside the line which a reader cannot see,
/// whether a path's or the operating system's own words,
/// from ending it or repainting the terminal.
/// The shared quoting package's pwsh sentence is added here when the line holds a fallback word,
/// so a person at pwsh reads what to type instead.
/// All three writers below are this one text,
/// so the rule is one expression rather than three that could drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLineAndItsEnd = (line: string): string => `${shownInASentence(line)}\n`;
/// ```
fn the_line_and_its_end(line: &str) -> String {
    // What: the line with the pwsh sentence when it holds a fallback word, or the line as it came.
    // Why: a fallback spelling is not for pwsh, and the sentence says what to type there;
    //  a line with no fallback word is left as it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noted = pwshNoteForLine(line) === undefined ? line : `${line} ${pwshNoteForLine(line)}`;
    // ```
    let noted: String = match monochromatic_quoting_a_word_for_every_shell::what_pwsh_reads_differently_and_the_note_about_it::pwsh_note_for_line(line) {
        Some(note) => format!("{line} {note}"),
        None => String::from(line),
    };
    // What: the line shown by the sentence rule, which takes a path, and a line end after it.
    // Why: the writer adds the end to the line in this one text, so a stream cannot take one without the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${shownInASentence(noted)}\n`;
    // ```
    return format!("{}\n", shown_in_a_sentence(Path::new(noted.as_str())));
}

/// What:
/// `pub fn say(line: &str)` writes `line` and one newline to standard error
/// and drops whatever that write answered.
/// Why:
/// Every notice this program says about its own work goes through this function,
/// so the rule "a stream that refuses the line does not change the command" is stated once,
/// and a caller cannot accidentally say a notice with a write that aborts the process.
/// The answer is dropped rather than reported because there is nowhere left to report it:
/// the only channel it would go to is the one that just refused the bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function say(line: string): void
/// ```
pub fn say(line: &str) {
    // What: `std::io::stderr()` borrows the process's standard error stream
    //  (the sibling `std::io::stdout()` is the other one).
    // Why: the notices belong on standard error, beside a command's failures,
    //  while the command's report stays on standard output for whatever parses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standardError = process.stderr;
    // ```
    let mut standard_error = std::io::stderr();
    // What: hands the line to the function below, which is where the text and the write live.
    // Why: a control gives that function a stream of its own, so a plant in the text or the write is held
    //  by a control and not only by reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sayOn(standardError, line, standardErrorRanOut);
    // ```
    say_on(&mut standard_error, line, &STANDARD_ERROR_RAN_OUT);
}

/// What:
/// `pub(crate) fn say_on(stream: &mut dyn Write, line: &str, ran_out: &TheBoundAStreamRanOut)` writes
/// `line` and one newline into `stream`
/// and drops whatever that write answered.
/// Why:
/// This is where a notice's text and its one write live,
/// so a control can hand it a pipe another process filled or a stand-in that answers a chosen error,
/// which the process's own standard error cannot be made to do;
/// the memory is the caller's so a control can watch one stream run out its bound once.
/// A notice's loss is dropped and not reported:
/// the only channel it would go to is the one that just refused the words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayOn(stream: { write(b: Uint8Array): number }, line: string, ranOut: TheBoundAStreamRanOut): void
/// ```
pub(crate) fn say_on(
    stream: &mut dyn Write,
    line: &str,
    ran_out: &TheBoundAStreamRanOut,
) {
    // What: the line and its line end as one text, so one write carries both.
    // Why: two writes let a stream take the line and refuse the newline, which joins the next output
    //  to this line; one write cannot be split that way on a stream that answers atomically.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = theLineAndItsEnd(line);
    // ```
    let words: String = the_line_and_its_end(line);
    // What: hands both to the one writer, which drops a refusal; the notice path ignores what the write
    //  answers, because there is nowhere left to say it.
    // Why: the wait for a non-blocking stream and the handling of every error kind live in that one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeTheWords(stream, words, ranOut);
    // ```
    write_the_words(stream, words.as_bytes(), ran_out);
}

/// What:
/// `pub fn say_lines(lines: &[String])` writes each of `lines` to standard error,
/// each as a line of its own,
/// and drops whatever those writes answered.
/// Why:
/// Several of this program's refusals are built as parts that are meant to be read apart:
/// the cause,
/// the commands a lookup read,
/// the ways past a count,
/// and the exit status.
/// A notice is handed over as one text per line rather than as one text with line breaks in it,
/// because only the caller knows which line ends are the notice's own:
/// a line break inside one line is a character of a path or of the operating system's words,
/// and the sentence rule shows that one instead of ending a line with it (issue 6882).
/// The answer is dropped for the reason `say` drops it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function sayLines(lines: string[]): void
/// ```
pub fn say_lines(lines: &[String]) {
    // What: the process's standard error stream, borrowed for the call below.
    // Why: a notice belongs on standard error, and a control hands that function a stream of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standardError = process.stderr;
    // ```
    let mut standard_error = std::io::stderr();
    // What: the writer below, which builds the text of every line and drops a refusal.
    // Why: the wait for a non-blocking stream and the handling of every error kind live in one place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sayLinesOn(standardError, lines, standardErrorRanOut);
    // ```
    say_lines_on(&mut standard_error, lines, &STANDARD_ERROR_RAN_OUT);
}

/// What:
/// `pub(crate) fn say_lines_on(stream: &mut dyn Write, lines: &[String], ran_out: &TheBoundAStreamRanOut)`
/// writes each of `lines` into `stream` as a line of its own
/// and drops whatever that write answered.
/// Why:
/// This is where a notice of several lines becomes bytes,
/// so a control can hand it a stream of its own and read what a person would;
/// each line is written as one text with its line end,
/// which is the same one write per line a notice of one line makes,
/// so a stream that takes a prefix of a line leaves a line without its end,
/// rather than a line joined to the next one.
/// Each line goes through the sentence rule on its own,
/// which is the whole difference from writing one joined text:
/// the ends between the lines are the notice's,
/// and a line break inside a line is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayLinesOn(stream: { write(b: Uint8Array): number }, lines: string[], ranOut: TheBoundAStreamRanOut): void
/// ```
pub(crate) fn say_lines_on(
    stream: &mut dyn Write,
    lines: &[String],
    ran_out: &TheBoundAStreamRanOut,
) {
    // What: one line of the notice at a time.
    // Why: each line is shown by the sentence rule on its own,
    //  so the ends between lines stay line ends while a break inside one line is shown as `\` and `n`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of lines) writeTheWords(stream, theLineAndItsEnd(line), ranOut);
    // ```
    for line in lines {
        // What: the line and its line end as one text, the way a notice of one line makes it.
        // Why: a stream that took a line and refused its end would join that line to the next one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = theLineAndItsEnd(line);
        // ```
        let words: String = the_line_and_its_end(line);
        write_the_words(stream, words.as_bytes(), ran_out);
    }
}

/// What:
/// Answers whether standard output is a terminal a person reads.
/// Why:
/// `init SHELL` prints the hook text to a pipe a start file reads,
/// and explains the line only to a person who typed the command at a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdout.isTTY === true`.
/// ```
pub fn standard_output_is_a_terminal() -> bool {
    // What: asks the process's standard output whether a terminal stands behind it.
    // Why: the caller chooses between the hook text and the explanation of its line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.stdout.isTTY === true;
    // ```
    return std::io::stdout().is_terminal();
}

/// What:
/// `pub fn report(text: &str) -> TheReportReachedTheStream` writes `text` to standard output exactly
/// as given
/// (its own line ends included),
/// answers whether every byte went,
/// and says one line on standard error when the stream did not take them all.
/// Why:
/// A command's report is the toolchain lock's text,
/// the lock check's own words or the IDE launcher's JSON document,
/// all of which already carry their line ends,
/// and each line about a path is shown where the path is interpolated
/// (`crate::a_path_in_a_printed_line::shown_in_a_sentence`),
/// because a report's own line ends and a character a path carries are the same byte by the time
/// either reaches this writer;
/// writing the text as it is keeps one line's bytes in one write
/// (`say` is for a single line),
/// and a stream that refuses it must not end the command,
/// which for `install <tool>` would stop it between the plan write and the sync.
/// A verb whose only product is this text ends non-zero on the answer,
/// and the line on standard error is what a verb that did other work has instead:
/// without it a caller gets an empty file and no word at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function report(text: string): TheReportReachedTheStream
/// ```
pub fn report(text: &str) -> TheReportReachedTheStream {
    // What: `std::io::stdout()` borrows the process's standard output stream.
    // Why: a report is the command's result and belongs where a caller reads pipes and files from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standardOutput = process.stdout;
    // ```
    let mut standard_output = std::io::stdout();
    // What: the same one writer standard error uses, with the same dropping rule.
    // Why: no report's write may end a command between two of its own steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return writeAReport(standardOutput, text, 'the report', standardOutputRanOut);
    // ```
    return write_a_report(
        &mut standard_output,
        text.as_bytes(),
        "the report",
        &STANDARD_OUTPUT_RAN_OUT,
    );
}

/// What:
/// `pub fn report_bytes(bytes: &[u8]) -> TheReportReachedTheStream` writes `bytes` to standard output
/// exactly as given,
/// answers whether every byte went,
/// and says one line on standard error when the stream did not take them all.
/// Why:
/// `leaves-out` answers NUL-terminated paths,
/// whose bytes need not be UTF-8 and carry no final line end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function reportBytes(bytes: Buffer): TheReportReachedTheStream
/// ```
pub fn report_bytes(bytes: &[u8]) -> TheReportReachedTheStream {
    let mut standard_output = std::io::stdout();
    return write_a_report(
        &mut standard_output,
        bytes,
        "the report",
        &STANDARD_OUTPUT_RAN_OUT,
    );
}

/// What:
/// `pub fn report_line(line: &str) -> TheReportReachedTheStream` writes `line` and one newline to standard output,
/// answers whether every byte went,
/// and says one line on standard error when the stream did not take them all.
/// Why:
/// A command that prints one sentence of its result has one line to say,
/// and the line end belongs with the line in one write for the reason `say` gives;
/// the refusal is reported for the reason `report` gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function reportLine(line: string): TheReportReachedTheStream
/// ```
pub fn report_line(line: &str) -> TheReportReachedTheStream {
    // What: `std::io::stdout()` borrows the process's standard output stream.
    // Why: one sentence of a command's result goes where its other lines go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standardOutput = process.stdout;
    // ```
    let mut standard_output = std::io::stdout();
    // What: hands the line to the function below, which is where the text and the write live.
    // Why: a control gives that function a stream of its own, as it does for a notice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return reportLineOn(standardOutput, line, standardOutputRanOut);
    // ```
    return report_line_on(&mut standard_output, line, &STANDARD_OUTPUT_RAN_OUT);
}

/// What:
/// `pub(crate) fn report_line_on(stream: &mut dyn Write, line: &str, ran_out: &TheBoundAStreamRanOut)`
/// writes `line` and one newline into `stream`,
/// answers whether every byte went,
/// and says one line on standard error when the stream did not take them all.
/// Why:
/// This is where the line end is added to the line in one text,
/// which is what keeps a stream from taking the line and refusing its end under a control,
/// and where a control watches one stream run out its bound once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportLineOn(stream: { write(b: Uint8Array): number }, line: string, ranOut: TheBoundAStreamRanOut): TheReportReachedTheStream
/// ```
pub(crate) fn report_line_on(
    stream: &mut dyn Write,
    line: &str,
    ran_out: &TheBoundAStreamRanOut,
) -> TheReportReachedTheStream {
    // What: the line and its line end as one text.
    // Why: `report` writes text as given, so the newline is added here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = theLineAndItsEnd(line);
    // ```
    let words: String = the_line_and_its_end(line);
    // What: the one writer, with the same reporting rule.
    // Why: the stream cannot change what the command did, and the one line about the loss is what a
    //  caller reads instead of the report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return writeAReport(stream, words, 'the report line', ranOut);
    // ```
    return write_a_report(stream, words.as_bytes(), "the report line", ran_out);
}

/// What:
/// `fn write_a_report(stream, text, what, ran_out) -> TheReportReachedTheStream` writes `text` into `stream`,
/// says one line on standard error when the stream did not take it all,
/// and answers whether it did.
/// Why:
/// The report paths differ only in which text they carry and which stream they reach,
/// so the rule "a lost report is named on the other stream" lives once,
/// where both `report` and `report_line_on` reach it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAReport(stream, text, what, ranOut): TheReportReachedTheStream {
///   const left = writeTheWords(stream, text, ranOut);
///   if (!left) return 'whole';
///   say(theLineAboutAReportTheStreamDidNotTake(what, left));
///   return 'not-whole';
/// }
/// ```
fn write_a_report(
    stream: &mut dyn Write,
    bytes: &[u8],
    what: &str,
    ran_out: &TheBoundAStreamRanOut,
) -> TheReportReachedTheStream {
    // What: the one writer, and what it left behind when it left anything.
    // Why: a stream that took every byte leaves nothing, and that is the whole success case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = writeTheWords(stream, text, ranOut);
    // ```
    let left_behind = write_the_words(stream, bytes, ran_out);
    let Some(left) = left_behind else {
        return TheReportReachedTheStream::Whole;
    };
    // What: one line on standard error naming the report and what the stream answered.
    // Why: a caller with an empty file and no word cannot tell a refused write from an empty result,
    //  and standard error is the channel the rest of this program's own words use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // say(theLineAboutAReportTheStreamDidNotTake(what, left));
    // ```
    say(&the_line_about_a_report_the_stream_did_not_take(
        what, &left,
    ));
    return TheReportReachedTheStream::NotWhole;
}

/// What:
/// `fn the_line_about_a_report_the_stream_did_not_take(what: &str, left_behind: &TheWordsAStreamLeftBehind)
/// -> String` builds the one line standard error carries for a report that did not arrive whole.
/// Why:
/// The line has to say which report was lost,
/// how much of it arrived and what the stream answered,
/// because those are the three things a caller cannot otherwise learn about the write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLineAboutAReportTheStreamDidNotTake(what, left): string
/// ```
fn the_line_about_a_report_the_stream_did_not_take(
    what: &str,
    left_behind: &TheWordsAStreamLeftBehind,
) -> String {
    // What: what the stream said, in the words of the answer it gave.
    // Why: a refusal names the error a person can look up, and the end of the bound has no error to
    //  name, so it names the wait instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = left.why.kind === 'refused' ? `the stream answered ${left.why.error}` : ...;
    // ```
    let why: String = match &left_behind.why {
        TheReasonAStreamTookNoMoreWords::Refused {
            error,
        } => format!("the stream answered {error}"),
        TheReasonAStreamTookNoMoreWords::RanOutTheBound => format!(
            "the stream took nothing more for {} s",
            A_WAIT_FOR_A_STREAM_TO_TAKE_THE_BYTES.as_secs()
        ),
        // What: a stream that spent its wait earlier in the command, so this write did not wait.
        // Why: a line that said the stream "took nothing more for 1 s" about a write that made one attempt
        //  named a wait that did not happen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // RanOutTheBoundEarlier: `a write earlier in this command ran out the ${secs} s wait for room on this stream, so this one made one attempt and left what it could not write`
        // ```
        TheReasonAStreamTookNoMoreWords::RanOutTheBoundEarlier => format!(
            "a write earlier in this command ran out the {} s wait for room on this stream, so this one made one attempt and left what it could not write",
            A_WAIT_FOR_A_STREAM_TO_TAKE_THE_BYTES.as_secs()
        ),
        TheReasonAStreamTookNoMoreWords::TookNothing => {
            "the stream took nothing and answered nothing".to_string()
        }
    };
    return format!(
        "chromapm: {what} on standard output did not reach it whole ({} of {} bytes): {why}; what it had to say is lost",
        left_behind.taken, left_behind.of
    );
}

/// What:
/// `pub(crate) fn write_the_words(stream: &mut dyn Write, words: &[u8], ran_out: &TheBoundAStreamRanOut)
/// -> Option<TheWordsAStreamLeftBehind>` writes every byte of `words` into `stream`
/// and answers what it left behind when the stream took no more,
/// waiting out a stream that answers "not now" only while that stream has not already run out the bound.
/// Why:
/// One loop covers the three answers a stream gives:
/// a short write (take the rest next time),
/// `EINTR` (the write was not made,
/// so make it again),
/// and `EAGAIN` on a stream another process left non-blocking (wait for room),
/// while every other error is a stream that refuses for good,
/// which is dropped.
/// The memory turns the bound into one wait per stream rather than one per write:
/// a stream that ran out the bound once takes one attempt per later write and no more,
/// which is what keeps a command with many lines from paying a second for each of them.
/// `&mut dyn Write` rather than a concrete stream because the controls pass a stand-in that answers a chosen error,
/// and the two real streams are `Stderr` and `Stdout`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheWords(stream: { write(b: Uint8Array): number }, words: Uint8Array, ranOut: TheBoundAStreamRanOut): TheWordsAStreamLeftBehind | undefined
/// ```
pub(crate) fn write_the_words(
    stream: &mut dyn Write,
    words: &[u8],
    ran_out: &TheBoundAStreamRanOut,
) -> Option<TheWordsAStreamLeftBehind> {
    // What: how many of the bytes the stream has taken so far.
    // Why: a short write takes a prefix, and the next attempt carries the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let written = 0;
    // ```
    let mut written: usize = 0;
    // What: when the first "not now" came, or nothing while the stream has not refused that way.
    // Why: the bound is counted from the first refusal, so a stream that takes bytes slowly but never
    //  refuses them is never cut off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let refusedAt: number | undefined = undefined;
    // ```
    let mut refused_at: Option<Instant> = None;
    // What: how long the next attempt waits.
    // Why: it doubles after each refusal so a stream that stays full costs few system calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pause = 1;
    // ```
    let mut pause: Duration = Duration::from_millis(1);
    while written < words.len() {
        // What: one attempt, which takes a prefix of the bytes left and answers how many.
        // Why: the same call serves every stream, and its answer is what the arms below read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = stream.write(words.subarray(written));
        // ```
        let attempt = stream.write(&words[written..]);
        match attempt {
            // What: the stream took the rest, so the words are all out.
            // Why: this is the one arm that finishes the loop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answer === words.length - written) return;
            // ```
            Ok(count) if count > 0 => {
                // What: the stream took bytes, so it is not the reader that stopped.
                // Why: the one wait this stream has already spent must not decide for the rest of the command,
                //  or a reader that drains and then stalls again loses every later line.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // ranOut.tookWords();
                // ```
                ran_out.took_words();
                written += count;
            }
            // What: a stream that took nothing and answered nothing more to try.
            // Why: no error came with it, so there is nothing to classify; the bytes are left to the
            //  caller rather than retried for ever.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (answer === 0) return { taken: written, of: words.length, why: 'took-nothing' };
            // ```
            Ok(_) => {
                return Some(TheWordsAStreamLeftBehind {
                    taken: written,
                    of: words.len(),
                    why: TheReasonAStreamTookNoMoreWords::TookNothing,
                });
            }
            // What: the write was not made because a signal arrived first.
            // Why: the stream said nothing about the bytes, so the attempt is made again as it is.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isInterrupted) continue;
            // ```
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            // What: a non-blocking stream with no room, which the next attempt may find room in.
            // Why: this is the one refusal a wait cures, so it is waited out until the bound passes,
            //  and a stream that ran out the bound once does not wait again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isWouldBlock) { if (ranOut.hasRunOut()) return left(...); if (ranOutUsed) {...} sleep(pause); ... continue; }
            // ```
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                // What: whether this stream has already spent its one wait for room earlier in the command.
                // Why: the bound is one wait per stream, so the line after a stream stopped taking bytes is
                //  dropped from one attempt rather than paying the bound again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (ranOut.hasRunOut()) return { taken: written, of: words.length, why: 'ran-out-the-bound' };
                // ```
                if ran_out.has_run_out() {
                    return Some(TheWordsAStreamLeftBehind {
                        taken: written,
                        of: words.len(),
                        why: TheReasonAStreamTookNoMoreWords::RanOutTheBoundEarlier,
                    });
                }
                // What: the instant of this stream's first refusal within this write, kept from the first
                //  time this arm runs.
                // Why: the bound is one wait per write, however many refusals it takes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // refusedAt ??= Date.now();
                // ```
                let started: Instant = *refused_at.get_or_insert_with(Instant::now);
                // What: whether this write has used its bound.
                // Why: a reader that never reads must not hold a command that has finished its work.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (Date.now() - started >= BOUND) { ranOut.remember(); return left(...); }
                // ```
                if started.elapsed() >= A_WAIT_FOR_A_STREAM_TO_TAKE_THE_BYTES {
                    ran_out.remember();
                    return Some(TheWordsAStreamLeftBehind {
                        taken: written,
                        of: words.len(),
                        why: TheReasonAStreamTookNoMoreWords::RanOutTheBound,
                    });
                }
                // What: one sleep before the next attempt.
                // Why: an immediate retry of a full pipe only burns system calls.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // sleep(pause);
                // ```
                std::thread::sleep(pause);
                // What: the doubled pause, up to the cap.
                // Why: the first refusals of a reader that drains soon are still answered within a
                //  couple of milliseconds.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pause = Math.min(pause * 2, THE_LONGEST_PAUSE);
                // ```
                pause = (pause * 2).min(THE_LONGEST_PAUSE_BETWEEN_TWO_ATTEMPTS);
            }
            // What: any other refusal, such as a full disk or a reader that is gone.
            // Why: the stream refuses for good, and there is nowhere else to send the bytes, so the
            //  command goes on without them and the caller is told what was left behind.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { taken: written, of: words.length, why: { kind: 'refused', error } };
            // ```
            Err(error) => {
                return Some(TheWordsAStreamLeftBehind {
                    taken: written,
                    of: words.len(),
                    why: TheReasonAStreamTookNoMoreWords::Refused {
                        error,
                    },
                });
            }
        }
    }
    // What: every word went, so there is nothing to say about a loss.
    // Why: this is the one answer a report needs nothing else for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// The unit tests of the writer and of the rule that every word leaves through it.
#[cfg(test)]
#[path = "notices_tests.rs"]
mod tests;
