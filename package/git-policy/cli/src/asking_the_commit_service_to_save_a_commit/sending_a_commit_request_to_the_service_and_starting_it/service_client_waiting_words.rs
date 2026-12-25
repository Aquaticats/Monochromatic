//! What:
//!  The words a waiting command is told about its own wait:
//! the place the service named,
//! or that it named none,
//! and that the command's own request is inside a write the service never ends.
//! Why:
//!  Which words are worth saying,
//! and when,
//! is one decision per wait,
//! and the client's send loop
//!  (`service_client.rs`) is the only reader of the clock that decides it.
//! Keeping the words apart lets the loop stay about the request:
//! its sends,
//! its answer,
//! and what it does when the service goes away.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! sayWhereItStands(stderr, config, parked, place, told); sayTheWriteItIsInside(stderr, config, parked, words, told);
//! ```

/// What:
///  The two wordings of a waiting commit's place.
/// Why:
///   The words belong beside the wait that decides they are due.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { positionNotice, unplacedNotice } from './service-messages.ts';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_of_a_wait_for_the_service::{
    position_notice,
    still_waiting_notice,
    unplaced_notice,
};
/// What:
///  `ClientConfig` is what a client run waits for and how long.
/// Why:
///   Both functions read the same wait
///   (`waiting_notice_after`) and neither reads anything else of the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ClientConfig } from './service-client-settings-and-watches.ts';
/// ```
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_client_settings_and_watches::ClientConfig;
use std::io::Write;
use std::time::Instant;

/// What:
///  The number of the place the service named,
/// which is the part of it the person is told.
/// Why:
///   A place says which commit it is (`number`) and how many the batch holds (`of`),
/// and every wording of it derives from the number alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placeNumber([3, 7]) // 3
/// ```
pub(crate) fn place_number(place: (usize, usize)) -> usize {
    let (number, _of) = place;
    return number;
}

/// What:
///  Says where a waiting commit stands once it has waited long enough to matter:
/// how many commits the service put before it,
/// or that the service has not said where it stands.
/// Why:
///   Two commits waited 62 and 32 seconds and said nothing about themselves,
/// and a person cannot tell a commit the service has not reached from one it has lost.
/// The telling costs one clock read of the loop the client already runs and one line;
/// it waits for nothing,
///  takes no lock and writes no file.
///   The caller says them only when its read is about to wait and nothing the service sent is already here,
/// since a place is news of a wait that is still on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sayWhereItStands(notices, config, parked, place, told)
/// ```
pub(crate) fn say_where_it_stands(
    notices: &mut dyn Write,
    config: &ClientConfig,
    parked: Option<Instant>,
    place: Option<(usize, usize)>,
    told: &mut Option<Option<usize>>,
) {
    let Some(since) = parked else {
        return;
    };
    if since.elapsed() < config.waiting_notice_after {
        return;
    }
    // What the person was last told: the place the service named, or nothing when it named none.
    let named: Option<usize> = place.map(place_number);
    if *told == Some(named) {
        return;
    }
    *told = Some(named);
    let words: String = match place {
        Some((number, of)) => position_notice(number, of),
        // What the client knows and no more: the service named no place, and how long the commit has waited.
        None => unplaced_notice(since.elapsed()),
    };
    let _written = writeln!(notices, "{words}");
}

/// What:
///  Says that the command's own request is inside a write of the service,
/// once the wait has mattered or the service's words about that write have changed.
/// Why:
///   The service says it the moment the write begins,
/// because a client whose ceiling falls inside the write would otherwise miss it (sol-1);
/// a write that takes what writes take is over in milliseconds,
/// so a line said then reaches the person of a command that lands at once and says nothing else.
/// The words therefore wait for the wait the place of a waiting commit waits for
///  (`waiting_notice_after`),
/// and every change of them past that wait is said,
/// so a write that has stayed stuck a new minute is told in its new words.
///   The caller says them only when its read is about to wait and nothing the service sent is already here:
/// the words can only say a write is under way to a person whose wait is still on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sayTheWriteItIsInside(notices, config, parked, words, told)
/// ```
pub(crate) fn say_the_write_it_is_inside(
    notices: &mut dyn Write,
    config: &ClientConfig,
    parked: Option<Instant>,
    words: Option<&str>,
    told: &mut Option<String>,
) {
    let Some(text) = words else {
        return;
    };
    if told.as_deref() == Some(text) {
        return;
    }
    let Some(since) = parked else {
        return;
    };
    if since.elapsed() < config.waiting_notice_after {
        return;
    }
    *told = Some(text.to_string());
    // Terminal output error: a notice is advisory; a failed write must not stop the commit.
    let _written = write!(notices, "{text}");
}

/// What:
///  Writes,
///  once the wait has lasted twice the notice wait and then once in each notice wait,
///  and never more often than once in
///  each silence bound,
///  that the commit is still
///  waited for.
///  `&mut dyn Write` lends any writer,
///  and `&mut Option<Instant>` lends the time of the last such line so it can be moved on.
/// Why:
///  The place and the write are each said once,
///  so a long wait went quiet after them,
///  and a quiet command cannot be told from a hung one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const every = Math.max(after, silence);
/// if (parked && since(parked) >= 2 * every && (saidAt === undefined || since(saidAt) >= every)) { saidAt = now(); say(...) }
/// ```
pub(crate) fn say_still_waiting(
    notices: &mut dyn Write,
    config: &ClientConfig,
    parked: Option<Instant>,
    said_at: &mut Option<Instant>,
) {
    // What: `let Some(since) = parked else` takes the time out of the `Option` or ends the call.
    // Why:  A request that was not written yet is not waited for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parked === undefined) return;
    // ```
    let Some(since) = parked else {
        return;
    };
    // What: `max` answers the longer of the two lengths, and `saturating_mul(2)` doubles it and stops at the longest instead
    //       of overflowing.
    // Why:  The first notice wait ends with the line that names the place. A notice wait set to nothing would otherwise
    //       repeat this line with every message, after the place the person was just told.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const every = Math.max(after, silence); if (since(parked) < 2 * every) return;
    // ```
    let every: std::time::Duration = config.waiting_notice_after.max(config.heartbeat_silence);
    if since.elapsed() < every.saturating_mul(2) {
        return;
    }
    // What: `is_some_and` is true when there is a value and the closure `|at| ...` answers true of it.
    // Why:  One line in each notice wait, not one for each message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (saidAt !== undefined && since(saidAt) < every) return;
    // ```
    if said_at.is_some_and(|at| return at.elapsed() < every) {
        return;
    }
    *said_at = Some(Instant::now());
    let _written = writeln!(notices, "{}", still_waiting_notice(since.elapsed()));
}
