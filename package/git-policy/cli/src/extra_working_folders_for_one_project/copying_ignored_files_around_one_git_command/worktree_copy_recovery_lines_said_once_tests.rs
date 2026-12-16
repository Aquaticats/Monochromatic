//! The lines one recovery pass says,
//! each said once,
//! in the order they were built.

use super::*;

/// What:
///  Lines that repeat are answered once each,
///  in the order they were built.
/// Why:
///  One worktree named by two records of one copy builds the same line twice,
///  and a person reads one line about a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(saidOnce(['second', 'first', 'second'])).toEqual(['second', 'first']);
/// ```
#[test]
fn a_repeated_line_is_said_once_in_the_order_it_was_built() {
    // What: three lines, of which the first and the third are the same whole line.
    // Why: that is the shape two records of one worktree leave, with another line between them.
    let notices: Vec<String> = vec![
        String::from("second"),
        String::from("first"),
        String::from("second"),
    ];
    // What: the lines the recovery would write.
    // Why: the repeat is left out and the other two keep the order they came in.
    assert_eq!(
        said_once(notices),
        vec![String::from("second"), String::from("first")]
    );
}

/// What:
///  Lines that differ at all are both answered,
///  even where one is nearly the other.
/// Why:
///  Two worktrees whose names differ in one character are two folders,
///  and a person must be told about each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(saidOnce(['a/topic', 'a/topic2'])).toEqual(['a/topic', 'a/topic2']);
/// ```
#[test]
fn a_line_that_differs_is_still_said() {
    // What: two lines whose destination paths differ in their last character.
    // Why: they name two folders the wrapper was told to fill, so neither may be dropped.
    let notices: Vec<String> = vec![String::from("a/topic"), String::from("a/topic2")];
    // What: both lines, in the order they were built.
    // Why: the repeat rule compares whole lines, so a difference of one character is a different line.
    assert_eq!(
        said_once(notices),
        vec![String::from("a/topic"), String::from("a/topic2")]
    );
}
