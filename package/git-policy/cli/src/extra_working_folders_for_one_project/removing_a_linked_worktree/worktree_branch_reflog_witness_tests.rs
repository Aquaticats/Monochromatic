//! What:
//!  Controls for what a witness's reflog says about the time before a branch's own move.
//! Why:
//!  A witness that is younger than the move held nothing before it,
//!  whatever its later lines moved from.

use super::{
    WitnessBefore,
    WitnessReflog,
    witness_before_in_text,
};

/// The commit whose maker is asked,
/// as Git writes it.
const TIP: &str = "1111111111111111111111111111111111111111";

/// A commit made after the tip,
/// as Git writes it.
const LATER: &str = "2222222222222222222222222222222222222222";

/// The name a reference has before it exists,
/// as Git writes it.
const NO_COMMIT: &str = "0000000000000000000000000000000000000000";

/// The second the candidate branch moved onto the tip.
const MOVED_AT: i64 = 1_794_436_000;

/// One reflog line from `old` to `next`,
/// written `seconds` after the candidate's own move.
fn line_after_the_move(
    old: &str,
    next: &str,
    seconds: i64,
) -> String {
    let at: i64 = MOVED_AT + seconds;
    return format!("{old} {next} A Person <a@example.com> {at} -0500\tupdate by push\n");
}

/// What:
///  A remote-tracking branch first made by a push after the commit proves nothing about the time before it.
/// Why:
///  Its second line starts at the pushed commit,
///  and reading that start as an older state called the maker a taker,
///  so its finished worktree stayed for ever without a word.
#[test]
fn a_witness_made_after_the_move_held_nothing_before_it() {
    let text: String = [
        line_after_the_move(NO_COMMIT, TIP, 5),
        line_after_the_move(TIP, LATER, 9),
    ]
    .concat();
    let read: WitnessReflog = witness_before_in_text(text.as_bytes(), MOVED_AT, true, None);
    assert!(
        matches!(read.before, WitnessBefore::NoBefore),
        "a witness made after the move held a commit before it"
    );
}

/// What:
///  A witness whose oldest line moves away from a commit held that commit before the line.
/// Why:
///  A clone writes no line for the state it fetched,
///  so the first line after it is the only place that names it.
#[test]
fn a_witness_whose_oldest_line_leaves_the_tip_held_it_before() {
    let text: String = line_after_the_move(TIP, LATER, 5);
    let read: WitnessReflog = witness_before_in_text(text.as_bytes(), MOVED_AT, true, None);
    assert!(
        matches!(read.before, WitnessBefore::Value(value) if value == TIP),
        "the start of the oldest line was not read"
    );
}
