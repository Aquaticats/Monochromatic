//! What:
//!  The note a connection's beat sends about what the landing thread is stuck in:
//!  the words of a write that is never ended,
//!  said again only when they change,
//!  read from the journal by one job of the blocking pool.
//! Why:
//!  A client queued behind a write that never returns is told why it waits,
//!  and the words become the blocker its error names;
//!  a read of the journal can wait on storage,
//!  so it is a job of the blocking pool,
//!  and the beat holds that one read until it answers rather than starting a second one behind it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class StuckNotice { board; request; last; async note() { ... } }
//! ```

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::run_blocking_job;
use crate::the_background_commit_helper::landing_commits::service_busy::LandingBoard;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_reply::NoteSource;
use std::sync::Arc;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// What:
///  The point at which a beat's note of `request` reads the journal,
///  for a control that holds that read (`service_fault_hooks_test_support.rs`).
/// Why:
///   The point names the connection's own request,
///  so two controls of one process hold the note read of their own connection and neither answers the other
///  (issue 6497).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noteReadPoint = (request?: string) => `the-note-read-of-${request ?? ''}`;
/// ```
#[cfg(test)]
pub(crate) fn note_read_point(request: Option<&str>) -> String {
    return format!("the-note-read-of-{}", request.unwrap_or_default());
}
/// What:
///  The note for a connection's beat:
/// what the landing thread is stuck in when it is inside a write that is never ended,
/// said again only when the words change (they name whole minutes).
/// Why:
///   A client queued behind a write that never returns is told why it waits,
/// and the words become the blocker its error names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// () => { const words = board.describe(); return words !== last ? (last = words, { type: 'waiting', text: words }) : undefined; }
/// ```
pub(crate) fn stuck_notice(
    board: Arc<LandingBoard>,
    request: Option<String>,
) -> StuckNotice {
    return StuckNotice {
        board,
        request,
        last: None,
        asked: false,
    };
}
/// What marks the key of words about a write a request was told it is inside.
const INSIDE_KEY: &str = "inside:";

/// What:
///  The answer of one read of the journal for a beat's note:
/// what the connection has to say,
/// and the key of the words said last.
/// Why:
///  A read can fail to get a thread of the blocking pool,
/// and a beat that read fails for still beats,
///  so the failure is a value the beat reads rather than a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NoteFromTheBoard = { message?: ServiceMessage; saidLast?: string } | BlockingJobError;
/// ```
type NoteFromTheBoard = Result<
    (Option<ServiceMessage>, Option<String>),
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError,
>;

/// What:
///  The note source of a connection's beat:
/// what the landing thread is stuck in,
/// said again only when the words change,
///  and the key of the words said last.
/// Why:
///   The note is read from the journal on every beat,
/// and its read is the one job a beat starts,
///  so its words cost a beat a read and never the beat itself
/// (`write_the_interval` in `service_reply.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StuckNotice { board; request; last; async note() { ... } }
/// ```
pub(crate) struct StuckNotice {
    /// What the landing thread reports about itself.
    board: Arc<LandingBoard>,
    /// The identity of the request the connection serves,
    /// when it serves one.
    request: Option<String>,
    /// The key of the words said last.
    last: Option<String>,
    /// What:
    ///  whether this connection has been asked for a note yet.
    /// Why:
    ///   The first ask comes as the connection's wait opens,
    ///  before the landing has had a beat to show which write this person waits on,
    ///  so it asks only for the words of a write that has already gone on past the board's threshold:
    ///  one read of the board's step file,
    ///  and exactly the news a client queued behind another's write needs.
    ///  Every later ask,
    ///  at a beat,
    ///  asks the whole question.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// asked: boolean; // whether this connection has been asked for a note yet
    /// ```
    asked: bool,
}

/// The note the board has for a connection and the key of the words said last after it,
/// given the key said before.
/// The board is files of the journal,
/// which can wait on storage,
/// so the reads run on the blocking pool.
fn note_from_the_board(
    board: &LandingBoard,
    request: Option<&str>,
    last: Option<String>,
    only_a_write_that_does_not_end: bool,
) -> (Option<ServiceMessage>, Option<String>) {
    // What: The moment the pool thread this read runs on began it, and the moment it ended it.
    // Why:  The notice of a write that never ends reaches a waiting client only through this read,
    //        so a control that found the notice late reads here whether the pool handed it a thread and when.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // step(board.directory, `service/note-read-began ${request ?? ''}`); ... step(..., 'service/note-read-ended');
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step_of(
        board.directory.as_path(),
        "service/note-read-began",
        request.unwrap_or_default(),
    );
    // A control holds this read on whichever thread runs it, which is a pool thread and not the thread that set the hold.
    #[cfg(test)]
    {
        let held_point: String = note_read_point(request);
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::run_on_any_thread(held_point.as_str());
    }
    // A client whose own request is in the group being landed is told so when the write starts, because its commit may be on
    // the branch already; the key changes when the longer words of a minute's stuck write replace the first ones.
    // What: the words that say this commit is inside a write, and nothing for the connection's first ask.
    // Why:  that ask comes before the landing has had a beat to show which write the person waits on,
    //       and the words of a write that has gone on for minutes are what a client queued behind it needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inside = onlyAWriteThatDoesNotEnd ? undefined : (request ? board.insideNotice(request) : undefined);
    // ```
    let inside: Option<(String, String)> = match request {
        Some(id) if !only_a_write_that_does_not_end => board.inside_notice(id),
        _ => None,
    };
    // A key that begins with this marks words about a write the request was told it is inside, which a client keeps and
    //  says later; they have to be taken back once no write runs.
    let told_inside: bool = match last.as_deref() {
        Some(said) => said.starts_with(INSIDE_KEY),
        None => false,
    };
    if let Some((found, words)) = inside {
        let key: String = format!("{INSIDE_KEY}{found}");
        if last.as_deref() == Some(key.as_str()) {
            return (None, last);
        }
        // What: The read ended with the words that this request is inside a write that is not ending.
        // Why:  These are the words a waiting client is told, and the moment they exist is the moment the notice could go.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // step(board.directory, 'service/note-read-ended-inside-the-write');
        // ```
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
            board.directory.as_path(),
            "service/note-read-ended-inside-the-write",
        );
        return (
            Some(ServiceMessage::InsideWrite {
                text: words,
            }),
            Some(key),
        );
    }
    let Some(words) = board.describe() else {
        // The write the request was told about is over: empty words take the earlier ones back, so a client does not say
        //  it is inside a command that ended. Nothing is taken back on the first ask, which reads no such write.
        if told_inside && !only_a_write_that_does_not_end {
            return (
                Some(ServiceMessage::InsideWrite {
                    text: String::new(),
                }),
                None,
            );
        }
        // What: The read ended with nothing to say.
        // Why:  A control tells a read that found no words from one that never ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // step(board.directory, 'service/note-read-ended-with-nothing');
        // ```
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
            board.directory.as_path(),
            "service/note-read-ended-with-nothing",
        );
        return (None, last);
    };
    if last.as_deref() == Some(words.as_str()) {
        // What: The read ended and its words were said already on an earlier beat.
        // Why:  A control reads how long the read took even when it had nothing new to say.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // step(board.directory, 'service/note-read-ended-said-before');
        // ```
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
            board.directory.as_path(),
            "service/note-read-ended-said-before",
        );
        return (None, last);
    }
    // What: The read ended with words a client has not been told yet.
    // Why:  This is the message a waiting client's beat writes next, so a control measures the notice from here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // step(board.directory, 'service/note-read-ended-with-words');
    // ```
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step(
        board.directory.as_path(),
        "service/note-read-ended-with-words",
    );
    return (
        Some(ServiceMessage::Waiting {
            text: words.clone(),
        }),
        Some(words),
    );
}

impl NoteSource for StuckNotice {
    async fn note(&mut self) -> Option<ServiceMessage> {
        // What: the board this read asks, the request whose words it looks for, and the key of the words said last.
        // Why:  the read runs on a thread of the blocking pool, so it owns what it reads and borrows nothing of the
        //       connection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const board = this.board, request = this.request, last = this.last;
        // ```
        // What: whether this is the connection's first ask, which asks only for a write that does not end.
        // Why:  that ask opens the wait, before the landing has had a beat to show which write the person waits on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = !this.asked; this.asked = true;
        // ```
        let only_a_write_that_does_not_end: bool = !self.asked;
        self.asked = true;
        let board: Arc<LandingBoard> = Arc::clone(&self.board);
        let request: Option<String> = self.request.clone();
        // Cloned rather than taken: the words said last stay the words that were said until this read answers with the
        //  next ones.
        let last: Option<String> = self.last.clone();
        // What: The beat that asked for this connection's note.
        // Why:  A control reads whether the beat ran at all while a client waited, and when.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stepOf(self.board.directory, 'service/note-asked', self.request ?? '');
        // ```
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_step_instants::step_of(
            self.board.directory.as_path(),
            "service/note-asked",
            self.request.as_deref().unwrap_or_default(),
        );
        // The one read this beat started, whose answer comes back to this beat and to no other: the writer holds this
        //  future until it answers, so a second read is never queued behind a storage that is already late.
        let answer: NoteFromTheBoard = run_blocking_job(move || {
            return note_from_the_board(
                &board,
                request.as_deref(),
                last,
                only_a_write_that_does_not_end,
            );
        })
        .await;
        return match answer {
            Ok((message, last_said)) => {
                self.last = last_said;
                message
            }
            Err(error) => {
                // No note this beat: the beat itself is the proof of life and is still written.
                warn(format!(
                    "the note of what the landing is inside could not be read for a waiting client: {error}"
                ).as_str());
                None
            }
        };
    }
}
