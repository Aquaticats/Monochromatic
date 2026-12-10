//! Controls for the notice stream that does not hold its writer:
//! a reader that takes every line,
//! a reader that stopped draining,
//! and the ceiling of the wait for the writer at the end.
//! The ban on the commit path submitting its notices itself reads the submission by its name;
//! it does not see a call a macro of another file expands to,
//! nor a name a glob import (`use super::*;`)
//! brings into scope,
//! so a reader checks each of those in a file that adds one.

use super::*;
/// The bound a control gives the stream's last line,
///  which the program's caller passes in.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WARNING_WRITE_CEILING;
use crate::checking_the_source_tree_against_the_rules::{
    HoldingLine,
    MayHold,
    anchors_the_scope_no_longer_holds,
    entries_that_match_nothing,
    lines_calling_one_of,
    lines_no_entry_excuses,
    module_name_of,
    modules_the_scope_no_longer_reads,
    release_sources_holding,
    release_sources_named,
};
use std::sync::{
    Arc,
    Mutex,
    mpsc,
};
use std::time::{
    Duration,
    Instant,
};

/// What:
///  How long a control waits for something a healthy run does in microseconds.
/// Why:
///   A loaded host adds scheduling time and never work,
/// so only a hang reaches it.
const PATIENCE: Duration = Duration::from_secs(10);

/// What:
///  `the_submission_file_text()` reads the one release file whose module is `service_commit_waiting_notices`,
///  the file the commit command hands its notices over in.
/// Why:
///  The control below pins the lines of that file,
///  and a module the split carries into another folder keeps its name where a path does not,
///  so the file is found by its module and never by the folder it stands in.
///  A reading that found none or two of it stops the control by name rather than passing as text of nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theSubmissionFileText = (): string => { const found = releaseSourcesNamed([theSubmissionModule()]); if (found.length !== 1) throw new Error(`${found.length} files answer for the module`); return found[0][1]; };
/// ```
fn the_submission_file_text() -> String {
    // What: every release file whose module name is the submission's, with its text.
    // Why:  the module's name is what a move leaves alone, so the file is found wherever it stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = releaseSourcesNamed([THE_SUBMISSION_MODULE]);
    // ```
    let mut found: Vec<(String, String)> =
        release_sources_named(&[THE_SUBMISSION_MODULE]).expect("the crate's release sources");
    assert_eq!(
        found.len(),
        1,
        "{} release file(s) answer for the module {THE_SUBMISSION_MODULE}, and this control reads the one file it is \
         about: {:?}",
        found.len(),
        found
            .iter()
            .map(|(relative, _text)| return relative.as_str())
            .collect::<Vec<&str>>()
    );
    // What: the one pair's text, taken out of the list so the file is dropped.
    // Why:  the control reads the text and not the file, so a move that keeps the text keeps this control green.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found[0][1];
    // ```
    return found.remove(0).1;
}

/// What:
///  `the_commit_path_sources()` is every release source that names the submission or the one call that hands a
///  commit's notices over,
///  except the client's own module,
///  which is the submission itself and no caller of it.
/// Why:
///  The ban below is about the commit path's callers,
///  and a file that writes its notices itself names the submission wherever it stands;
///  so the scope is the lane of files that name it rather than the folder the commit path happened to be in,
///  and a move that scatters that folder changes nothing this ban reads.
///  What it does not read is named where the ban is:
///  a call a macro of another file expands to,
///  one whose name and `(` a line break separates,
///  and the client's own module.
///  A lane that reached no file would pass every tree,
///  and the two modules below are what fails here instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theCommitPathSources = () => releaseSourcesHolding([THE_CALL_THAT_WRITES, THE_HAND_OVER]).filter(([file]) => moduleNameOf(file) !== THE_CLIENT_MODULE);
/// ```
fn the_commit_path_sources() -> Vec<(String, String)> {
    let lane: Vec<(String, String)> =
        release_sources_holding(THE_COMMIT_PATH).expect("the crate's release sources");
    let unread: Vec<String> = modules_the_scope_no_longer_reads(lane.as_slice(), THE_TREE_MODULES);
    assert!(
        unread.is_empty(),
        "these modules of the commit path answer to no release file, so the ban reaches less than it says:\n{}",
        unread.join("\n")
    );
    let kept: Vec<(String, String)> = lane
        .into_iter()
        .filter(|(relative, _text)| return module_name_of(relative.as_str()) != THE_CLIENT_MODULE)
        .collect();
    assert!(
        !kept.is_empty(),
        "the lane of {} names no release file but the client's own module, so this ban reads nothing",
        THE_COMMIT_PATH.join(", ")
    );
    return kept;
}

/// What:
///  A sink that keeps what it is given,
/// shared with the control that reads it.
/// Why:
///   The writer is a thread of its own,
/// so the control reads the lines through a lock rather than through a borrow the thread would need.
#[derive(Clone, Default)]
struct KeptLines(Arc<Mutex<Vec<u8>>>);

impl KeptLines {
    /// Everything written so far,
    /// as text.
    fn text(&self) -> String {
        let bytes: Vec<u8> = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        return String::from_utf8_lossy(bytes.as_slice()).into_owned();
    }
}

impl Write for KeptLines {
    /// Append the bytes.
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .extend_from_slice(bytes);
        return Ok(bytes.len());
    }

    /// Nothing is buffered.
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// What:
///  A sink that takes one line and then stops,
/// as a pipe whose reader is open and no longer draining does.
/// Why:
///   This is the reader the stream must not wait for;
/// it says when a line reached it and waits to be let go.
struct StoppedReader {
    /// Says that a line reached the sink and is held there.
    held: mpsc::Sender<()>,
    /// Where the sink waits until the control lets the line go.
    release: mpsc::Receiver<()>,
    /// What the sink took once it was let go.
    kept: KeptLines,
    /// How many lines it took.
    took: usize,
}

impl Write for StoppedReader {
    /// Announce the line,
    /// wait to be released,
    /// and keep it.
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        let _told = self.held.send(());
        let _let_go = self.release.recv();
        self.kept
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .extend_from_slice(bytes);
        self.took = self.took.saturating_add(1);
        return Ok(bytes.len());
    }

    /// Nothing is buffered.
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// The lines a reader that takes them receives,
/// in the order they were said.
#[test]
fn a_reader_that_takes_every_line_receives_them_in_order() {
    let kept: KeptLines = KeptLines::default();
    let mut stream =
        NoticeStreamThatDoesNotHoldItsWriter::start(Box::new(kept.clone()), WARNING_WRITE_CEILING);
    let _first = writeln!(stream, "This commit is next.");
    let _second = writeln!(stream, "Waiting for 2 earlier commits.");
    stream.finish();
    assert_eq!(
        kept.text(),
        "This commit is next.\nWaiting for 2 earlier commits.\n"
    );
    assert_eq!(
        stream.dropped_lines(),
        0,
        "nothing is dropped when the reader takes every line"
    );
}

/// A line a formatting call hands over in pieces reaches the reader as one line,
/// and the piece no newline ended is handed over by `flush`.
#[test]
fn a_line_handed_over_in_pieces_reaches_the_reader_whole() {
    let kept: KeptLines = KeptLines::default();
    let mut stream =
        NoticeStreamThatDoesNotHoldItsWriter::start(Box::new(kept.clone()), WARNING_WRITE_CEILING);
    let _head = write!(stream, "Waiting for ");
    let _tail = write!(stream, "3 earlier commits.");
    let _flushed = stream.flush();
    let _next = writeln!(stream, "\nThis commit is next.");
    stream.finish();
    assert_eq!(
        kept.text(),
        "Waiting for 3 earlier commits.\nThis commit is next.\n"
    );
}

/// What:
///  `finish` waits the bound its caller stated,
///  and a bound a control states is the one the end answers to.
/// Why:
///   The stream takes the bound as an argument since this round,
///  and a control that hands one shorter than the program's ceiling is what shows the field is read:
///  an end that held the program's 250 ms itself would fail here.
///  The reader holds a line,
///  so the end has to wait for it and is measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = start(heldReader, A_SHORT_CEILING); ended.write(line); const began = now(); ended.finish(); expect(now() - began).toBeLessThan(A_SHORT_CEILING * 4)
/// ```
#[test]
fn the_end_waits_the_bound_the_caller_stated() {
    let kept: KeptLines = KeptLines::default();
    let (held_sender, held) = mpsc::channel::<()>();
    let (release_sender, release) = mpsc::channel::<()>();
    let reader: StoppedReader = StoppedReader {
        held: held_sender,
        release,
        kept: kept.clone(),
        took: 0,
    };
    let mut stream = NoticeStreamThatDoesNotHoldItsWriter::start(Box::new(reader), A_SHORT_CEILING);
    let _line = writeln!(stream, "Waiting for the commit to land.");
    assert!(
        held.recv_timeout(PATIENCE).is_ok(),
        "a line reached the reader, which then held it"
    );
    let ending: Instant = Instant::now();
    stream.finish();
    let took: Duration = ending.elapsed();
    assert!(
        took < A_SHORT_CEILING * 4 && took < WARNING_WRITE_CEILING,
        "the end answers to the caller's bound and not to the program's ceiling: {took:?}"
    );
    drop(release_sender);
}

/// The bound this control states,
///  which is shorter than the program's ceiling so a stream that held the program's would fail above.
const A_SHORT_CEILING: Duration = Duration::from_millis(20);

/// What:
///  A reader that stopped taking lines holds neither the writer nor the end of the command,
/// and the lines it could not take are counted.
/// Why:
///   This is the whole bound:
/// a line of a wait is advisory,
/// and a reader that stopped draining waits in the kernel with no end.
#[test]
fn a_reader_that_stopped_taking_lines_holds_neither_the_writer_nor_the_end() {
    let kept: KeptLines = KeptLines::default();
    let (held_sender, held) = mpsc::channel::<()>();
    let (release_sender, release) = mpsc::channel::<()>();
    let reader: StoppedReader = StoppedReader {
        held: held_sender,
        release,
        kept: kept.clone(),
        took: 0,
    };
    let mut stream =
        NoticeStreamThatDoesNotHoldItsWriter::start(Box::new(reader), WARNING_WRITE_CEILING);
    // Far more lines than the stream may hold waiting for the writer, so a line is dropped.
    let saying: Instant = Instant::now();
    for number in 0..(LINES_WAITING_FOR_THE_WRITER * 4) {
        let _line = writeln!(stream, "Waiting for {number} earlier commits.");
    }
    assert!(
        saying.elapsed() < PATIENCE,
        "saying the lines does not wait for the reader: {:?}",
        saying.elapsed()
    );
    assert!(
        held.recv_timeout(PATIENCE).is_ok(),
        "a line reached the reader, which then held it"
    );
    let ending: Instant = Instant::now();
    stream.finish();
    let took: Duration = ending.elapsed();
    assert!(
        took < WARNING_WRITE_CEILING + PATIENCE,
        "the end waits no longer than the ceiling of an optional line: {took:?}"
    );
    assert!(
        stream.dropped_lines() > 0,
        "the lines the writer could not take are counted"
    );
    // The reader is let go, and what it took is what was said while it was reading.
    drop(release_sender);
    let began: Instant = Instant::now();
    while kept.text().is_empty() && began.elapsed() < PATIENCE {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        kept.text().starts_with("Waiting for 0 earlier commits."),
        "the first line said is the first written: {:?}",
        kept.text()
    );
}

/// What:
///  A stream whose writer the system refused drops its lines and counts them,
/// and the code that says them is not held.
/// Why:
///   A thread the system refuses is "no writer" and not "write it yourself":
/// the command's own thread must never be
///  the one a reader can hold.
#[test]
fn a_stream_with_no_writer_says_nothing_and_counts_every_line() {
    let mut stream: NoticeStreamThatDoesNotHoldItsWriter = NoticeStreamThatDoesNotHoldItsWriter {
        lines: None,
        buffered: Vec::new(),
        dropped: 0,
        finished: std::sync::mpsc::channel::<()>().1,
        finishes_at_most: WARNING_WRITE_CEILING,
    };
    let saying: Instant = Instant::now();
    for _line in 0..8 {
        let _said = writeln!(stream, "This commit is next.");
    }
    assert!(saying.elapsed() < PATIENCE, "{:?}", saying.elapsed());
    stream.finish();
    assert_eq!(
        stream.dropped_lines(),
        8,
        "every line a stream with no writer is given is dropped and counted"
    );
}

/// What:
///  The commit command hands its waiting notices to this stream,
/// and this stream writes them to the standard error descriptor rather than to the
/// standard library's shared handle.
/// Why:
///   The bound is only real where the stream is,
/// and this is the one place the commit path chooses it:
/// a later change that goes back to
///  writing those lines straight to standard error would hold the commit again,
/// and this control names that.
///  The sink matters as much as the stream:
/// `std::io::stderr()` hands out one handle behind one lock for the whole process,
///  so a notice line held inside a write would keep the command's own next note waiting
/// on that lock with no end (`standard_error_descriptor.rs`,
/// issue 6421),
/// while
///  the descriptor's write takes no lock another writer of this process needs.
#[test]
fn the_commit_command_hands_its_waiting_notices_to_this_stream() {
    // Each source and each needle is read without its blanks, and without the trailing comma rustfmt writes when it breaks
    //  a call over lines, so a layout change reads as the same code.
    let squeeze = |code: &str| -> String {
        return code
            .split_whitespace()
            .collect::<String>()
            .replace(",)", ")");
    };
    let submission: String = squeeze(&the_submission_file_text());
    assert!(
        submission.contains(&squeeze("NoticeStreamThatDoesNotHoldItsWriter::start(Box::new(crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::standard_error_descriptor::StandardErrorDescriptor), WARNING_WRITE_CEILING,)")),
        "the submission starts the stream of its waiting notices on this process's standard error descriptor"
    );
    assert!(
        !submission.contains(&squeeze("std::io::stderr()")),
        "no waiting notice goes to the shared standard error handle, whose one lock a held write would keep the command's own notes waiting on"
    );
    assert!(
        submission.contains(&squeeze(
            "submit_traced(&waiting_config, request, &mut notices, trace)"
        )),
        "the stream is what the client writes its notices to"
    );
    assert!(
        submission.contains(&squeeze("notices.finish()")),
        "the last line is given its ceiling before the command goes on"
    );
    let commit_path: Vec<(String, String)> = the_commit_path_sources();
    let abandoned: Vec<String> =
        anchors_the_scope_no_longer_holds(commit_path.as_slice(), SCOPE_ANCHORS);
    assert!(
        abandoned.is_empty(),
        "the scope reached no file holding what this ban is about:\n{}",
        abandoned.join("\n")
    );
    let held: Vec<HoldingLine> =
        lines_calling_one_of(commit_path.as_slice(), &[THE_CALL_THAT_WRITES]);
    let unexplained: Vec<String> = lines_no_entry_excuses(held.as_slice(), MAY_HOLD);
    assert!(
        unexplained.is_empty(),
        "no submission of the commit path writes its notices itself:\n{}",
        unexplained.join("\n")
    );
    let stale: Vec<String> = entries_that_match_nothing(held.as_slice(), MAY_HOLD);
    assert!(
        stale.is_empty(),
        "an entry names a line that no longer holds its text, so the list can only shrink:\n{}",
        stale.join("\n")
    );
}

/// What:
///  `THE_COMMIT_PATH` is the lane the ban below reads:
///  the submission that writes notices itself,
///  and the one call that hands them to this stream,
///  so a file that names either is a file of the commit path and a file that names neither is not read.
/// Why:
///  The ban below is about the commit path,
///  and the alpha.48 split moved `ServiceCommit` out of `service_commit.rs` into `service_landed_aftermath.rs`,
///  so a ban over the one file stopped reading the submission there (issue 6599).
///  The folder that path stood in scatters into other folders with the split's move,
///  and a module name is what a move leaves alone,
///  so the scope is the words a file of the path must write to do what the ban forbids.
///  A file of the commit path that wrote its notices through a name it was handed writes neither word and is not read;
///  a call a macro of another file expands to,
///  a name a glob import (`use super::*;`) brings into scope,
///  and a call whose name and `(` a line break separates are not read either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_COMMIT_PATH = ['submit_traced', 'submit_saying_where_it_stands'];
/// ```
const THE_COMMIT_PATH: &[&str] = &[THE_CALL_THAT_WRITES, THE_HAND_OVER];

/// What:
///  `THE_TREE_MODULES` is the two modules the lane must still reach:
///  the stream's own file and the caller that hands a commit's notices over.
/// Why:
///  A lane that matched nothing would pass every tree,
///  and these two are the code the ban is about:
///  a file that stops naming them is a move or a rename a reader owes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TREE_MODULES = ['service_commit_waiting_notices', 'service_commit'];
/// ```
const THE_TREE_MODULES: &[&str] = &["service_commit_waiting_notices", "service_commit"];

/// What:
///  `THE_SUBMISSION_MODULE` is the module whose file the control below pins line for line.
/// Why:
///  The file is found by this name and never by the folder it stands in,
///  so a move that carries it elsewhere keeps this control reading it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SUBMISSION_MODULE = 'service_commit_waiting_notices';
/// ```
const THE_SUBMISSION_MODULE: &str = "service_commit_waiting_notices";

/// What:
///  `THE_HAND_OVER` is the one call that hands a commit's waiting notices to this stream.
/// Why:
///  A file that names it is a file of the commit path,
///  and the ban's lane reads it whether or not it also names the submission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_HAND_OVER = 'submit_saying_where_it_stands';
/// ```
const THE_HAND_OVER: &str = "submit_saying_where_it_stands";

/// What:
///  `THE_CLIENT_MODULE` is the module that defines the submission and the default wrapper around it.
/// Why:
///  The ban is on the commit path's callers writing their notices themselves,
///  and the client's own module is the submission itself:
///  the call there is the definition the ban is written about and no caller that bypassed this stream.
///  The module's own name is what a move leaves alone,
///  so this exclusion stands wherever the file goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CLIENT_MODULE = 'service_client_send_and_wait';
/// ```
const THE_CLIENT_MODULE: &str = "service_client_send_and_wait";

/// What:
///  `THE_CALL_THAT_WRITES` is the submission that writes its notices itself.
/// Why:
///  A caller of it says its notices where it stands,
///  which is what the stream exists to stop,
///  and the call is read by its name wherever the line spells it:
///  as a call,
///  as a path's last segment,
///  or with its types written out,
///  so a name imported under a rename is a finding on the line that imports it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CALL_THAT_WRITES = 'submit_traced';
/// ```
const THE_CALL_THAT_WRITES: &str = "submit_traced";

/// What:
///  `MAY_HOLD` is the stream's own module,
///  naming the line of the one call that file holds and the reason it may.
/// Why:
///  `submit_saying_where_it_stands` is the one call that hands the notices over,
///  and it is written on top of `submit_traced` inside the stream's own file;
///  an entry whose line went fails here instead of excusing the file for ever,
///  and a second call in that file fails,
///  because the entry names one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAY_HOLD = [{ file: 'the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_commit_waiting_notices.rs', text: 'submit_traced', line: '...', why: '...' }];
/// ```
const MAY_HOLD: &[MayHold] = &[MayHold {
    file: "the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_commit_waiting_notices.rs",
    text: "submit_traced",
    line: "submit_traced(&waiting_config, request, &mut notices, trace);",
    why: "the one call that hands a commit's waiting notices over is written on top of this one, inside the \
          stream's own file; a caller never names it",
}];

/// What:
///  `SCOPE_ANCHORS` is the text that proves the scope still reaches the commit path this ban was written for.
/// Why:
///  A folder that reached nothing would pass every tree,
///  and the one call the commit path submits through is what the ban is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCOPE_ANCHORS = [['submit_saying_where_it_stands(', 'no file of the commit path submits through the stream any more']];
/// ```
const SCOPE_ANCHORS: &[(&str, &str)] = &[(
    "submit_saying_where_it_stands(",
    "no release file of the commit path submits through the notice stream any more, so this ban reaches nothing",
)];

/// What:
///  A second submission in the file the entry excuses is a finding,
///  and so is a submission through a name the call was imported under.
/// Why:
///  The entry names the one line that file's submission stands on,
///  and a rename's import is the line a renamed call leaves visible.
#[test]
fn the_entry_names_the_use_the_stream_s_file_holds() {
    let twice: Vec<(String, String)> = vec![(
        String::from(
            "the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_commit_waiting_notices.rs",
        ),
        String::from(
            "fn say() { submit_traced(&waiting, request, &mut notices, trace); }\nfn say_again() { submit_traced(&waiting, request, &mut notices, trace); }\n",
        ),
    )];
    let held: Vec<HoldingLine> = lines_calling_one_of(twice.as_slice(), &[THE_CALL_THAT_WRITES]);
    let excused: Vec<String> = lines_no_entry_excuses(held.as_slice(), MAY_HOLD);
    assert_eq!(
        excused.len(),
        2,
        "a second submission in the stream's own file fails, because the entry names one line: {excused:?}"
    );
    let renamed: Vec<(String, String)> = vec![(
        String::from("a_note.rs"),
        String::from(
            "use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_send_and_wait::submit_traced as send;\n",
        ),
    )];
    let imported: Vec<HoldingLine> =
        lines_calling_one_of(renamed.as_slice(), &[THE_CALL_THAT_WRITES]);
    assert_eq!(
        imported.len(),
        1,
        "a rename's import is the line the renamed call leaves visible"
    );
    let braced: Vec<(String, String)> = vec![(
        String::from("a_note.rs"),
        String::from(
            "use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_send_and_wait::{submit_traced as send};\n",
        ),
    )];
    assert_eq!(
        lines_calling_one_of(braced.as_slice(), &[THE_CALL_THAT_WRITES]).len(),
        1,
        "a rename written in braces with the path is a finding too"
    );
}
