//! What:
//!     The journal line of one try of a push that the retry plan made:
//!     which try it was,
//!     what comes next,
//!     where its time went and why it failed.
//! Why:
//!     A slow try that failed again explains itself from this line,
//!     as one that landed does.
//!     Every ending writes it here,
//!     so no two endings can write the fields differently.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! sayTheTry(due, times, { kind: 'failedAndFollows', seconds: 20 }, gitOutput);
//! ```

/// What:
///     The line of Git's output that gives a reason,
///     or a sentence saying there was none.
/// Why:
///     A whole output is many lines and the journal line is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { causeOrSilence } from './push_retry_cause_line';
/// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_cause_line::cause_or_silence;
/// What:
///     How many tries a refusal that can clear by itself is given.
/// Why:
///     The line of the last one says how many there were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROTECTED_BRANCH_TRIES } from './push_retry_failure';
/// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_failure::PROTECTED_BRANCH_TRIES;
/// What:
///     A push the retry plan found due,
///     with the number of its last try.
/// Why:
///     The line names its branch,
///     its repository and the try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Due } from './push_retry_waiting_branches';
/// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::Due;
/// What:
///     The closed clock of one try.
/// Why:
///     It writes the time fields of the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PushTimes } from './push_step_clock';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::PushTimes;
/// What:
///     Writes an information line to the journal.
/// Why:
///     A try that landed or had nothing to send asks nothing of anybody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { log } from './service_timing_log_entry';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
/// What:
///     Writes a warning line to the journal.
/// Why:
///     A try that did not land is found among the warnings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warn } from './service_timing_log_entry';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// What:
///     The words "in the repository at" followed by the path.
/// Why:
///     One journal covers every worktree of the machine,
///     and a branch name is the same in all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { inTheRepositoryAt } from './service_timing_life_lines';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at;
/// What:
///     `Duration` is a length of time,
///     not a point in time (`Instant`).
/// Why:
///     The pause before the next try is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// What:
///     What one try came to and what follows,
///     as one closed list.
///     A variant may carry a value,
///     which TS writes as a tagged union.
/// Why:
///     The words and the priority of the line follow from it alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CameOfATry = 'landed' | { followsIn: number } | 'needsYou' | /* ... */ 'nothingSentAndKept';
/// ```
#[derive(Clone, Copy)]
pub(super) enum CameOfATry {
    /// The remote took the push.
    Landed,
    /// It failed,
    /// and the next try follows after this pause.
    Follows(Duration),
    /// It failed in a way a person has to act on.
    NeedsYou,
    /// It failed,
    /// and it was the last try a protected branch is given.
    OutOfTries,
    /// It failed,
    /// and no further try is made.
    NotTriedAgain,
    /// It failed,
    /// its record could not be written,
    /// and the plan stays.
    Kept,
    /// There was nothing to send,
    /// and no further try is made.
    NothingSent,
    /// There was nothing to send,
    /// the record saying so could not be written,
    /// and the plan stays.
    NothingSentAndKept,
}

/// What:
///     Writes the line of the try that followed try `due.attempt`.
///     `Option<&str>` is TS's `string | undefined`,
///     and `match` picks a branch per variant.
/// Why:
///     The line is the only account in the journal of where a try's time went.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayTheTry(due: Due, times: PushTimes, came: CameOfATry, output?: string): void
/// ```
pub(super) fn say_the_try(
    due: &Due,
    times: &PushTimes,
    came: CameOfATry,
    output: Option<&str>,
) {
    // The try this line is about is one past the last one the plan recorded.
    let this: u32 = due.attempt + 1;
    let words: String = match came {
        CameOfATry::Landed => format!("landed on try {this}"),
        CameOfATry::Follows(pause) => format!(
            "failed on try {this}, try {} follows in {} seconds",
            this + 1,
            pause.as_secs()
        ),
        CameOfATry::NeedsYou => format!("failed on try {this} and needs you"),
        CameOfATry::OutOfTries => {
            format!("failed on try {this} of {PROTECTED_BRANCH_TRIES} and needs you")
        }
        CameOfATry::NotTriedAgain => format!("failed on try {this} and is not tried again"),
        CameOfATry::Kept => format!("failed on try {this}, and its plan stays for a later look"),
        CameOfATry::NothingSent => {
            format!("sent nothing on try {this} and is not tried again")
        }
        CameOfATry::NothingSentAndKept => {
            format!("sent nothing on try {this}, and its plan stays for a later look")
        }
    };
    // What:     `mut` lets the cause be appended to the text already built.
    // Why:      A line with no cause ends at its fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let line = `the push of ... ${words} ${times.fields()}`;
    // ```
    let mut line: String = format!(
        "the push of {:?} {} {words} {}",
        due.item.branch_ref,
        in_the_repository_at(due.item.repository.as_path()),
        times.fields()
    );
    // `if let Some(...)` runs the block only where there is an output to take a cause from.
    if let Some(said) = output {
        line.push_str(format!(": {}", cause_or_silence(said)).as_str());
    }
    // `matches!` asks whether a value is one of the named variants.
    if matches!(came, CameOfATry::Landed | CameOfATry::NothingSent) {
        log(line.as_str());
    } else {
        warn(line.as_str());
    }
}
