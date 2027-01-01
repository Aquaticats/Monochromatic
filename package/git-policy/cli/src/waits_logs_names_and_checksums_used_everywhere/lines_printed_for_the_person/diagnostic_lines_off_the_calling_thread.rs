//! What:
//!  The wrapper's diagnostic lines on standard error,
//!  written by a thread of their own,
//!  and never a wait for the caller that says them.
//! Why:
//!  A write to a pipe whose reader has stopped draining waits in the kernel until it resumes,
//!  and a diagnostic is said at whatever moment the code reaches it:
//!  inside a landing that holds the index lock,
//!  inside a push that holds its claim,
//!  inside a block that holds a place in the blocking pool.
//!  A caller that waited there would hold that thing for as long as the reader does not read,
//!  and every command waiting for the thing would wait with it
//!  (`doc/planning/cli-git-no-unbounded-waits.md`,
//!  "Writes to the caller's own streams").
//!  So the line is handed to a queue of bounded length and written on a thread that may wait as long as it likes;
//!  a line that finds no room is dropped and counted,
//!  and the next line that gets through says how many were dropped before it,
//!  so a gap in the diagnostics is a gap the diagnostics state.
//!  The caller waits for its own line only while the reader is still taking lines,
//!  and only up to the ceiling this file states for one line,
//!  which keeps the order of the diagnostics among the lines written by hand beside them;
//!  a reader that was not taking a line by then is not taking any,
//!  so from the first such bound on the caller never waits again,
//!  and the lines wait in the queue for a reader that comes back or for the end of the process.
//!  The stream's own descriptor is written rather than the shared handle,
//!  because `std::io::stderr()` is one lock for the whole process:
//!  a thread blocked in a write through it would hold every other writer of this process
//!  (`standard_error_descriptor.rs`).
//!  The queue and its thread are `waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/lines_written_by_a_thread.rs`,
//!  which the service's own log lines share;
//!  this file is the policy that makes that mechanism the diagnostics' queue.
//!  A process about to end waits,
//!  once and bounded,
//!  for the lines it handed over,
//!  because `std::process::exit` ends the thread where it stands
//!  and the last lines of a refusal are the whole of what a person gets.
//!  A process whose process limit refuses that thread writes every line where it is said instead,
//!  and says once which limit refused it:
//! a commit at its process limit failed on 2026-11-25 saying nothing at all,
//!  because its refusal waited in a queue that no thread would ever write (issue 6476).
//!  That answer is the queue's own (`lines_written_by_a_thread.rs`),
//!  because the service's log lines meet the same refusal from the same limit;
//!  this file asks for it,
//!  and names what its lines are for.
//!  One line of the queue's is said here rather than by its caller:
//!  when a caller's wait gives the reader up at its bound,
//!  the queue says once,
//!  on that caller's thread,
//!  that the reader of this queue's stream took no line within it.
//!  The wait is this file's (`wait_until_written` is called from `write_bytes` alone),
//!  so the notice is said where every diagnostic line is said,
//!  through this file's own `write`,
//!  and a caller that hands a line in by any path says it the same way.
//!  Its words are `the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote.rs`,
//!  which the door over them shares.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! hand(`[warn] ...\n`); // waits for the line to reach the stream, at most the bound the program stated
//! ```

/// The current time in `toISOString` form,
/// which the notice about a stopped reader is stamped with.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// The bounded queue,
/// its thread,
/// the reader's own state,
/// and its control hooks,
/// which this file gives the diagnostics' words and rules.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::lines_written_by_a_thread::{
    HandedOver,
    hand,
    wait_until_written,
    write_until_the_stream_has_it as queue_write_until_the_stream_has_it,
    write_what_waits as queue_write_what_waits,
};
/// The stream that is this process's standard error without the shared lock.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_descriptor::StandardErrorDescriptor;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_queue_and_its_thread::{
    QueuePolicy,
    SharedQueue,
    start_the_queue,
};
/// The queue's control hooks,
/// and the one reader of its state,
/// which only a control reads.
#[cfg(test)]
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_queue_and_its_thread::{
    dropped_so_far as queue_dropped_so_far,
    give_the_thread as queue_give_the_thread,
    queued as queue_queued,
    the_reader_stopped as queue_the_reader_stopped,
};
/// The record of the lines this thread wrote,
/// which every line said here is remembered in.
#[cfg(test)]
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::remember_the_line;
/// The words of a diagnostic line,
/// the switch a debug record answers to,
/// and the notice the queue says when its reader stopped,
/// which are written below this file.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::{
    diagnostic_line,
    the_reader_stopped_sentence,
    verbose_enabled,
};
/// Writing one line into the stream,
/// which a control of the queue gives the thread.
use std::io::Write;
/// The one-time start of the queue.
use std::sync::OnceLock;

/// The tag of this module's own lines.
const TAG: &str = "diagnosticLines";

/// The most lines that wait for the stream.
///
/// Measured on 2026-11-15 over this repository's commit timing log and the runs of the package's own gates:
/// a wrapper command writes no diagnostic line at all,
///  a verbose command writes a handful,
///  and the busiest `git worktree add` of the measurement wrote thirteen,
/// so a queue of this length holds every line a command says while a reader that never drains costs it no wait.
/// The figures are in `doc/planning/cli-git-no-unbounded-waits.md`,
/// "Writes to the caller's own streams".
pub const QUEUED_LINES: usize = 256;

/// What a line says before the next line when lines were dropped.
/// It names what happened and no program,
/// because a library that wrote a program's name could not stand beside another program.
const DROPPED_NOTICE: &str =
    "diagnostic lines were dropped because the reader of standard error was not taking them: ";

/// What it says after the count.
const DROPPED_NOTICE_TAIL: &str = "\n";

/// What:
///  The words and the bound this program's diagnostics are said under:
///  the prefix every rendered line begins with and the longest one caller waits for its own line.
/// Why:
///  Both are the program's figures,
///  and a library that stated either itself would name a program that does not exist beside it,
///  so the program states them once,
///  at the start of its process,
///  and this file only uses what it was given.
///  A process that states nothing says its lines with no program field and waits for no reader,
///  which is a control's own process and no command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DiagnosticWords = { messagePrefix: string; longestWaitMs: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct DiagnosticWords {
    /// What every rendered diagnostic line begins its program field with.
    pub message_prefix: &'static str,
    /// The longest one caller waits for its own line to reach the stream.
    pub longest_wait: std::time::Duration,
}

/// The words in force in this process,
/// or nothing before the program has stated them.
static THE_WORDS: OnceLock<DiagnosticWords> = OnceLock::new();

/// What:
///  States the words and the bound this process's diagnostics are said under,
///  once,
///  before any line is said.
/// Why:
///  The program says its own prefix and its own ceiling at its start,
///  and a queue that started before that would hold a library's guess,
///  so the call stands in `main` before anything else of the command runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateTheWords(words: DiagnosticWords): void
/// ```
pub fn state_the_words(words: DiagnosticWords) {
    // What: `set` keeps the first words only, and the value it answers is dropped.
    // Why:  A second statement would be a second program in one process, which no command is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // THE_WORDS.value ??= words;
    // ```
    let _ = THE_WORDS.set(words);
}

/// The words this process's diagnostics are said under,
/// or nothing when the program stated none.
pub(crate) fn the_words() -> Option<DiagnosticWords> {
    return THE_WORDS.get().copied();
}

/// What a gap in the diagnostics says,
/// built from the count and from the words the program stated.
/// Why:
///  A gap in what a command says is a gap the command states,
///  and the sentence begins with the program's own prefix,
///  which arrives as a value and is never spelled here.
///  A process that stated no words says the sentence alone,
///  because a program that has not said who it is has no name to put in front of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const droppedNotice = (dropped) => new TextEncoder().encode(`${theWords()?.messagePrefix ? `${theWords().messagePrefix}: ` : ''}${DROPPED_NOTICE}${dropped}${DROPPED_NOTICE_TAIL}`);
/// ```
fn dropped_notice(dropped: u64) -> Vec<u8> {
    // What: `format!` builds the sentence with the program's prefix and the count inside it, and `into_bytes()` takes the
    //       UTF-8 bytes the queue keeps.
    // Why:  The queue writes bytes, and the person reads which program's lines are missing and how many.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return encoder.encode(`${theWords()?.messagePrefix ? `${theWords().messagePrefix}: ` : ''}${DROPPED_NOTICE}${dropped}${DROPPED_NOTICE_TAIL}`);
    // ```
    let prefix: String = match the_words() {
        Some(words) => format!("{}: ", words.message_prefix),
        None => String::new(),
    };
    return format!("{prefix}{DROPPED_NOTICE}{dropped}{DROPPED_NOTICE_TAIL}").into_bytes();
}

/// The stream the lines go to when no control gave one:
/// this process's standard error written through its own descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultStream = () => new StandardErrorDescriptor();
/// ```
fn default_stream() -> Box<dyn Write + Send> {
    // What:     `Box::new(StandardErrorDescriptor)` puts the descriptor writer behind the one shape the queue writes
    //           through: an owning writer that may travel to the thread.
    // Why:      The thread writes the lines, so the stream must be its own and must not be the process's shared handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new StandardErrorDescriptor();
    // ```
    return Box::new(StandardErrorDescriptor);
}

/// The diagnostics' queue:
///  its caller waits for its own line,
///  its thread retries a refused write on a tick,
///  and a stream that is gone ends the thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_POLICY = { threadName: 'diagnostic-lines', droppedNotice, defaultStream, callersWaitForTheirLine: true, retriesOnATick: true, endsWhenTheStreamIsGone: true, threadRefused: undefined, tag: TAG };
/// ```
static THE_POLICY: QueuePolicy = QueuePolicy {
    thread_name: "diagnostic-lines",
    dropped_notice,
    default_stream,
    callers_wait_for_their_line: true,
    retries_on_a_tick: true,
    ends_when_the_stream_is_gone: true,
    // The refusal is said on this command's own standard error, which is the stream the refused thread would have written to:
    //  a commit at its process limit failed on 2026-11-25 saying nothing at all (issue 6476), so the answer a refusal needs
    //  is the lines themselves rather than a line about them.
    refused_thread_purpose: Some("write this command's own lines"),
    tag: TAG,
    // Said by this file, at the moment the queue's wait gives the reader up, so a gap in what a command says is a gap
    //  the command states.
    reader_stopped_notice: Some(say_the_reader_stopped),
};

/// The one queue of this process,
/// made on the first line.
static QUEUE: OnceLock<SharedQueue> = OnceLock::new();

/// The queue,
/// started on the first line.
fn queue() -> SharedQueue {
    // What:     `get_or_init` makes the queue on the first line and answers the one the process keeps afterwards.
    // Why:      A second start would give the process two threads writing two queues, so the queue is made once,
    //           with the prefix the program stated, which the sentence a refused thread leaves begins with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return QUEUE.value ??= startTheQueue(THE_POLICY, theWords()?.messagePrefix ?? '');
    // ```
    return QUEUE.get_or_init(start_the_queue_for_the_current_words);
}

/// What:
///  Make the diagnostics queue with the prefix the program's current words carry.
/// Why:
///  `OnceLock::get_or_init` asks a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheQueueForTheCurrentWords(): SharedQueue {
///   return startTheQueue(THE_POLICY, theWords()?.messagePrefix ?? '');
/// }
/// ```
fn start_the_queue_for_the_current_words() -> SharedQueue {
    let prefix: &'static str = match the_words() {
        Some(words) => words.message_prefix,
        None => "",
    };
    return start_the_queue(&THE_POLICY, prefix);
}

/// What:
///  Hands one rendered diagnostic line to the thread that writes it,
///  and waits for it to reach the stream only while the reader is still taking lines.
/// Why:
///   The caller must not wait for a reader that has stopped draining,
/// and the lines must keep their order among the ones written by hand beside them,
///  so the wait lasts while the reader keeps up (`DiagnosticWords::longest_wait`)
/// and ends for good at the first line that reader did not take.
///  A line the reader has not taken is still the thread's,
/// so it reaches the person when the reader comes back,
///  and the lines after it wait behind it in order.
///  The answer is what a caller that must know whether its words reached the person reads;
///  every other caller says its line and goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const write = (line) => writeBytes(new TextEncoder().encode(line))
/// ```
pub fn write(line: &str) {
    let _answered: HandedOver = write_bytes(line.as_bytes());
}

/// What:
///  Write one complete rendered line through the one write a diagnostic takes,
///  ignoring a closed stream,
///  and never waiting for a reader that has stopped draining,
///  and remember it for the control of a command's words where this build carries one.
/// Why:
///   A diagnostic must never turn into a failure of the command it describes,
///  and it must never hold what the command holds:
///  a line is said at whatever moment the code reaches it,
///  inside a landing that holds the index lock or a push that holds its claim included,
///  so the wait for the person's reader is the writer thread's and not the caller's
///  (`lines_written_by_a_thread.rs`).
///  Both the door over the words and the notice about a stopped reader say their line here,
///  so the words a person reads and the words a control reads are one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(line);
/// ```
pub(crate) fn write_line(line: &str) {
    #[cfg(test)]
    remember_the_line(line);
    // The line is handed over and the caller goes on: a reader that stopped taking lines must not be able to hold
    //  whatever this command holds at this moment.
    write(line);
}

/// What:
///  Says that this queue's reader took no line within the bound,
///  as a debug record,
///  through the same write every diagnostic line takes.
/// Why:
///   One reader that was not taking a line by the bound is a reader that is not taking lines,
///  so the person is told how long it was given and that nothing waits for it any more.
///  It is said by the caller whose wait gave the reader up,
///  at that moment,
///  and not by the queue's thread,
///  because a reader that stopped is the one thing that thread cannot reach:
///  a line said to that stream would wait there for as long as the reader does not read.
///  The queue hands this file the tag and the bound and asks for no line of its own,
///  which is how the words stay here while the moment stays the queue's.
///  The switch is the debug record's own,
///  so a command that says no debug line says no notice either.
///  It is said once for one reader that stopped,
///  because the queue's wait comes here only from the caller that first found its bound passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sayTheReaderStopped = (tag, within) => { if (!DEBUG_ON) return; writeLine(diagnosticLine('debug', nowIso(), tag, readerStoppedSentence(within))) }
/// ```
fn say_the_reader_stopped(
    tag: &'static str,
    within: std::time::Duration,
) {
    if !verbose_enabled() {
        return;
    }
    let line: String = diagnostic_line(
        "debug",
        now_iso().as_str(),
        match the_words() {
            Some(words) => words.message_prefix,
            None => "",
        },
        tag,
        the_reader_stopped_sentence(within).as_str(),
    );
    write_line(line.as_str());
}

/// What:
///  Hands one rendered line's bytes to the thread that writes it,
///  waits for it to reach the stream only while the reader is still taking lines,
///  and answers what the stream holds now.
/// Why:
///   A line is not always text a `&str` can hold:
///  a Git a commit asked for its own refusal prints bytes a path or a message of the person's may put outside UTF-8,
///  and decoding them would change what they read,
///  so the queue keeps bytes and this face takes them as they came.
///  `Written` says every byte of the line is in the stream,
///  which is only known after the wait the queue gives a reader that keeps up;
///  `Unwritten` says the line was refused,
///  that the reader stopped taking lines,
///  or that the queue had no room for it,
///  and a caller that must not lose what the line says keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeBytes = (line: Uint8Array) => { const ticket = hand(line); return ticket === undefined ? 'Unwritten' : waitUntilWritten(ticket, theWords()?.longestWaitMs ?? 0) }
/// ```
pub fn write_bytes(line: &[u8]) -> HandedOver {
    // What: the line's bytes with the pwsh sentence added when the line holds a fallback word.
    // Why:  a person at pwsh reads which shell the printed command is not for and what to type instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = withPwshNote(line);
    // ```
    let line_bytes: Vec<u8> = with_pwsh_note(line);
    let queue: SharedQueue = queue();
    // What:     `hand(...)` queues the line's own bytes and answers its number, or nothing when the queue had no room.
    // Why:      A line the queue could not take is counted there, and the next line states the gap;
    //           a line that never entered the queue is one the stream will never hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ticket = hand(queue, line.slice(), QUEUED_LINES);
    // ```
    let Some(ticket) = hand(queue, line_bytes, QUEUED_LINES) else {
        return HandedOver::Unwritten;
    };
    // What:     `wait_until_written(...)` waits, bounded, for exactly this line and answers whether it is in the stream;
    //           the notice a stopped reader is owed is said from inside that wait, by this file's own function.
    // Why:      A later line's write must not be taken for this one, and the caller waits for its own line alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return waitUntilWritten(queue, ticket, theWords()?.longestWaitMs ?? 0);
    // ```
    // What: the bound the program stated, or no wait at all in a process that stated none.
    // Why:  a control's own process waits for nobody, and a command waits at most the figure its program gave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return waitUntilWritten(queue, ticket, theWords()?.longestWaitMs ?? 0);
    // ```
    let within: std::time::Duration = match the_words() {
        Some(words) => words.longest_wait,
        None => std::time::Duration::ZERO,
    };
    return wait_until_written(queue, ticket, within);
}

/// What:
///  A line's bytes with the one short sentence appended when a word of the line has no spelling all five shells read.
/// Why:
///  The printed command is for bash,
///  zsh,
///  ksh and fish;
///  the sentence says it is not for pwsh and names the word to type there.
///  A line that is not UTF-8 or holds no such word is left as it came.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withPwshNote = (line: Uint8Array): Uint8Array => {
///   const text = decodeUtf8(line); if (text === undefined) return line;
///   const note = pwshNoteForLine(text); if (note === undefined) return line;
///   return new TextEncoder().encode(text.endsWith('\n') ? `${text.slice(0, -1)} ${note}\n` : `${text} ${note}`);
/// };
/// ```
fn with_pwsh_note(line: &[u8]) -> Vec<u8> {
    // What: the line as UTF-8 text, or its own bytes when it is not UTF-8.
    // Why:  a line a shell cannot print as text is another program's bytes, and this file changes only text it prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string; try { text = new TextDecoder('utf-8', { fatal: true }).decode(line); } catch { return line; }
    // ```
    let text: &str = match std::str::from_utf8(line) {
        Ok(decoded) => decoded,
        Err(_) => return line.to_vec(),
    };
    // What: the sentence a fallback word in the line asks for, or nothing when the line holds none.
    // Why:  a line with only common spellings reads the same in pwsh and needs no sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const note = pwshNoteForLine(text); if (note === undefined) return line;
    // ```
    let note: String = match monochromatic_quoting_a_word_for_every_shell::what_pwsh_reads_differently_and_the_note_about_it::pwsh_note_for_line(text) {
        Some(note) => note,
        None => return line.to_vec(),
    };
    // What: the line without its final newline, so the sentence stands on the same line before it.
    // Why:  a diagnostic sentence keeps the newline that ends it and does not split into two lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = text.endsWith('\n') ? text.slice(0, -1) : text;
    // ```
    let body: &str = match text.strip_suffix('\n') {
        Some(body) => body,
        None => text,
    };
    if text.ends_with('\n') {
        return format!("{body} {note}\n").into_bytes();
    }
    return format!("{body} {note}").into_bytes();
}

/// What:
///  Waits,
///  bounded,
///  for every byte of every line handed over to reach the stream,
///  and says whether it did.
/// Why:
///   A process that ends at once after its last line loses that line otherwise:
/// the line is in a thread of its own,
///  and `std::process::exit` ends every thread where it stands.
///  A process that never handed over a line starts no thread and waits for nothing,
/// which is every ordinary wrapper command.
/// The wait belongs only at the end of the process,
/// and never to a caller that says a line and goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeWhatWaits = (within) => (queueEmpty && !writing) || waitedAsLongAs(within)
/// ```
pub fn write_what_waits(within: std::time::Duration) -> bool {
    // No line was ever handed over, so no thread exists to wait for, and starting one here would be the cost this
    //  function exists to avoid.
    let Some(queue) = QUEUE.get() else {
        return true;
    };
    return queue_write_what_waits(queue, within);
}

/// What:
///  Waits until every line handed over is in the stream,
///  or the stream is gone,
///  with no deadline of its own.
/// Why:
///   A process that ends by a signal raises the signal instead of returning through `main`,
///  so the wait `main` makes for its diagnostic lines would never run;
///  waiting here before the signal is raised puts the person's line in the stream first,
///  and a second signal ends the process at once through the handler that asks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeWhatASignalEndWaitsFor = () => queue === undefined ? true : waitUntilEveryLineIsWritten(queue);
/// ```
pub fn write_what_a_signal_end_waits_for() -> bool {
    // No queue exists before the first line, so there is nothing a signal end must wait for.
    let Some(queue) = QUEUE.get() else {
        return true;
    };
    // Wait for the line's own event, or for the stream to be gone.
    return queue_write_until_the_stream_has_it(queue);
}

/// How many lines are waiting for the stream,
/// which a control reads to show the queue is bounded.
#[cfg(test)]
pub fn queued() -> usize {
    return queue_queued(queue());
}

/// How many lines have been dropped since the last one that got through,
/// which a control reads.
#[cfg(test)]
pub fn dropped_so_far() -> u64 {
    return queue_dropped_so_far(queue());
}

/// What:
///  Gives the thread a stream of the control's own,
///  and puts back the wait a caller gives a reader that keeps up.
/// Why:
///   A control holds the read end of a pipe and never drains it,
/// so the thread waits there and the queue's bound is what the control reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// giveTheThread(testWriter)
/// ```
#[cfg(test)]
pub fn give_the_thread(writer: Box<dyn Write + Send>) {
    queue_give_the_thread(queue(), writer);
}

/// Whether a caller of this process stopped waiting for the reader,
/// which a control reads and which says whether the notice is owed.
#[cfg(test)]
pub fn the_reader_stopped() -> bool {
    return queue_the_reader_stopped(queue());
}

/// The queue's own behaviour is a control in the test module.
#[cfg(test)]
#[path = "diagnostic_lines_off_the_calling_thread_tests.rs"]
mod tests;
