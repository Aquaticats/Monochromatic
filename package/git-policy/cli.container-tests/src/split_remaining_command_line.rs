//! What:
//!  The printed line of one round reading and the summary of a run.
//! Why:
//!  The command prints one line per round and one count line,
//!  and a reading of nothing is never printed as done.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-read-from-the-tree.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // printLine(lineOf({ reading }));
//! ```

/// Import the shared round reading record.
use crate::split_placement_inputs::RoundReading;
/// Import the round count constant.
use crate::split_remaining_command_reading::ROUNDS_IN_THE_ORDER;

/// What:
///  The one line one round's reading prints.
/// Why:
///  A reading that counted nothing is printed as not done whatever the
///  predicate said,
///  because a predicate that reached no file proved nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineOf({ reading }) {
///   const done = reading.done && reading.read.count > 0;
///   const read = `read ${reading.read.count} ${reading.read.noun}`;
///   const reason = reading.read.count === 0
///     ? `nothing was read, so nothing is proved; ${reading.reason}`
///     : reading.reason;
///   const failed = reading.toolFailure === undefined ? '' : `; its tool failed: ${reading.toolFailure}`;
///   return `round ${reading.number} ${reading.round}: ${done ? 'done' : 'not done'} (${[read, reason].join('; ')}${failed})`;
/// }
/// ```
pub fn line_of(reading: &RoundReading) -> String {
    // Whether this line may read done, with a reading behind it.
    let done: bool = reading.done && reading.read.count > 0;
    // What the predicate read.
    let read: String = format!("read {} {}", reading.read.count, reading.read.noun);
    // Why the line reads as it does.
    let reason: String = if reading.read.count == 0 {
        format!("nothing was read, so nothing is proved; {}", reading.reason)
    } else {
        reading.reason.clone()
    };
    // The tool refusal kept apart from the finding.
    let failed: String = match &reading.tool_failure {
        Some(text) => format!("; its tool failed: {text}"),
        None => String::new(),
    };
    return format!(
        "round {} {}: {} ({read}; {reason}{failed})",
        reading.number,
        reading.round,
        if done {
            "done"
        } else {
            "not done"
        }
    );
}

/// What:
///  How many readings read done with a count behind each.
/// Why:
///  The summary counts only rounds whose predicate read at least one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readings.filter((reading) => reading.done && reading.read.count > 0).length
/// ```
pub fn rounds_done(readings: &[RoundReading]) -> usize {
    return readings
        .iter()
        .filter(|reading| return reading.done && reading.read.count > 0)
        .count();
}

/// What:
///  The summary line the command prints after the thirteen round lines.
/// Why:
///  It states the done count and the remaining count against the plan's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `thirteen rounds: ${done} read done, ${ROUNDS_IN_THE_ORDER - done} not done`
/// ```
pub fn summary_line(done: usize) -> String {
    return format!(
        "thirteen rounds: {done} read done, {} not done",
        ROUNDS_IN_THE_ORDER.saturating_sub(done)
    );
}
