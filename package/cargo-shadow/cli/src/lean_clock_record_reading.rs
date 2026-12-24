//! What:
//! What this tool's record of the two clocks answers a pass,
//! told apart from a name nothing is at,
//! and the line a person reads when the answer is that the record could not be read.
//! Why:
//! The rule that weighs ages against an earlier clock lives in `src/lean_clock.rs`,
//! and it needs the three answers this module gives:
//! the record the last pass left,
//! nothing at the name,
//! and something at the name that this pass could not read.
//! The third answer is not one state:
//! a record cut short and a file of another kind cannot be read by any later pass,
//! and nothing but a person's repair changes them,
//! while an open that failed because the process was out of descriptors is a state the next pass reads again,
//! and a file system's input error,
//! a stale network file handle or a socket at the name is a state this tool knows neither way.
//! A line that told a person to remove a good record for the second kind
//! would forget a counted step the next pass would have read (L-4 of the second-pass read of `0.1.5-alpha.30`),
//! and a line that promised the next pass reads a file which stays unreadable for good would send a person back to a
//! pass that says the same thing every time (L-2 of the second-pass read of `0.1.5-alpha.31`),
//! so the three kinds are told apart here,
//! and the line each leaves is written here once.
//! It is a module of its own because `src/lean_clock.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lean-clock-record-reading.ts: readRecord, whetherALaterPassCanReadIt, theLineAPassPrints
//! ```

/// What:
/// `use std::path::Path;` imports the borrowed path type.
/// Why:
/// The state directory is lent to the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a string
/// ```
use std::path::Path;

/// What:
/// `pub use monochromatic_old_leftover_removal::clock_record::{ClockReading, WhetherALaterPassCanReadIt, whether_a_later_pass_can_read_it};` names the answers a record name gives and the question whether a later pass can read the file.
/// Why:
/// They live with the shared clock rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ClockReading, WhetherALaterPassCanReadIt, whetherALaterPassCanReadIt } from 'old-leftover-removal';
/// ```
pub use monochromatic_old_leftover_removal::clock_record::{
    ClockReading,
    WhetherALaterPassCanReadIt,
    whether_a_later_pass_can_read_it,
};

/// What:
/// `use monochromatic_old_leftover_removal::clock_record;` imports the shared readers under their module name.
/// Why:
/// The two functions here hand them the names of this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as clockRecord from 'old-leftover-removal/clock-record';
/// ```
use monochromatic_old_leftover_removal::clock_record;

/// What:
///     `read_record` is what this program's record name answers.
/// Why:
///     The shared rule takes the names of a program's record,
///     and this crate has one set of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readRecord = (directory) => clockRecord.readRecord(directory, NAMES);
/// ```
pub fn read_record(directory: &Path) -> ClockReading {
    return clock_record::read_record(directory, &crate::lean_clock::NAMES);
}

/// What:
///     `the_line_a_pass_prints` is the line for a record that could not be read,
///     naming this program's file;
///     only the controls ask for it alone.
/// Why:
///     The shared rule takes the names of a program's record,
///     and this crate has one set of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLine = (state, why, whether) => clockRecord.theLineAPassPrints(state, why, whether, NAMES);
/// ```
#[cfg(test)]
fn the_line_a_pass_prints(
    state: Option<&Path>,
    why: &str,
    whether: WhetherALaterPassCanReadIt,
) -> String {
    return clock_record::the_line_a_pass_prints(state, why, whether, &crate::lean_clock::NAMES);
}

/// The controls of this module's reading and of the three lines.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_clock_record_reading_tests.rs"]
mod lean_clock_record_reading_tests;
