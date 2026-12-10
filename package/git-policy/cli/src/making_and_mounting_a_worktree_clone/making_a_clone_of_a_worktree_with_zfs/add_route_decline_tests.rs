//! Controls for the line a declined add says:
//!  the check that declined it,
//!  what that check found,
//!  and the route the slot takes instead.
//! Why:
//!  A decline that said nothing left a person taking Git's own checkout,
//!  for a clone (issue 6680),
//!  so the line's three parts are pinned here,
//!  and the controls of `add_preflight_tests.rs` and `add_route_run_tests.rs`
//!  drive a decline the route really makes over a fixture.

use super::Answered;
use super::Decline;

/// The reason the producer builds for a nested repository of the source's own,
/// copied from its own `format!`,
/// at `add_source_the_restore_cannot_prove.rs:202`,
/// with `nested/` where its `shown(..)` prints the path Git listed.
const A_NESTED_REPOSITORY: &str = "nested/ holds a Git repository of its own, which `git clean --force -d` keeps, and no ignore rule covers the directory, so the restored worktree would still name it as untracked";

/// The reason the producer builds for a directory at a tracked path,
/// copied from its own `format!`,
/// at `add_source_the_restore_cannot_prove.rs:86`,
/// with `tracked.txt` where its `shown(..)` prints the path the index records.
const A_DIRECTORY_AT_A_FILE: &str = "tracked.txt is a directory where the index records a file, so the restored worktree could not equal Git's own checkout";

/// What:
///  A source the fill's own restore cannot prove declines the add in one line
///  that names the check,
///  the path it found,
///  and the route the slot takes.
/// Why:
///  This is the line the person reads instead of Git's own checkout being taken
///  for a clone,
///  and every part of it is what they act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lineOf(aSourceTheRestoreCannotProve([nestedRepository]))).toBe(
///   'managed add declined: the source the fill\'s own restore cannot prove: nested/ holds ...; this slot takes the reflink or ordinary Git route.\n');
/// ```
#[test]
fn a_source_the_restore_cannot_prove_says_the_check_the_reason_and_the_route() {
    // What: `Decline::a_source_the_restore_cannot_prove(vec![..])` builds the decline the preflight answers, ...
    let decline: Decline =
        Decline::a_source_the_restore_cannot_prove(vec![String::from(A_NESTED_REPOSITORY)]);
    // What: `.line()` gives the whole line a person reads, newline included, ...
    let line: String = decline.line();
    // What: `format!` builds the line this control expects, from the three parts a person acts on, ...
    let expected: String = format!(
        "managed add declined: the source the fill's own restore cannot prove: {A_NESTED_REPOSITORY}; this slot takes the reflink or ordinary Git route.\n"
    );
    assert_eq!(line, expected, "the decline's line names its three parts");
}

/// What:
///  A check that found more than one path names every one of them,
///  because a person who fixes one and runs the add again would meet the next.
/// Why:
///  The producer answers one reason per path,
///  and a line that dropped all but the first would hide work the same add owes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lineOf(aSourceTheRestoreCannotProve([nested, directoryAtAFile]))).toContain(`${nested}; ${directoryAtAFile}`);
/// ```
#[test]
fn every_reason_the_check_found_reaches_the_line() {
    // What: the two reasons the producer builds, in the order it builds them, ...
    let reasons: Vec<String> = vec![
        String::from(A_NESTED_REPOSITORY),
        String::from(A_DIRECTORY_AT_A_FILE),
    ];
    // What: the decline the preflight answers for a source holding both, ...
    let line: String = Decline::a_source_the_restore_cannot_prove(reasons).line();
    assert!(
        line.contains(&format!("{A_NESTED_REPOSITORY}; {A_DIRECTORY_AT_A_FILE}")),
        "both reasons stand in the line: {line}"
    );
}

/// What:
///  A source whose shapes the fill's proof could not read declines the add in
///  one line that names the check and the question it could not answer.
/// Why:
///  A question the proof could not answer proves nothing about the source,
///  and the person reads the reason it went unanswered,
///  rather than a summary of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lineOf(aSourceTheProofCouldNotRead(reason))).toBe(
///   'managed add declined: the source the fill\'s own restore must prove could not be read (<reason>); this slot takes the reflink or ordinary Git route.\n');
/// ```
#[test]
fn a_source_the_proof_could_not_read_says_the_check_and_the_question() {
    // What: the sentence the producer answers when its listing could not run, ...
    let reason: String = String::from("`git ls-files --others` ended with Some(128) (fatal)");
    // What: `Decline::a_source_the_proof_could_not_read(..)` builds the decline that sentence earns, ...
    let line: String = Decline::a_source_the_proof_could_not_read(reason.clone()).line();
    // What: `format!` builds the line this control expects, with the reason in brackets, ...
    let expected: String = format!(
        "managed add declined: the source the fill's own restore must prove could not be read ({reason}); this slot takes the reflink or ordinary Git route.\n"
    );
    assert_eq!(
        line, expected,
        "the decline's line names the check and the question"
    );
}

/// What:
///  A decline's line is one line,
///  so a reason that held a newline would not split the sentence,
///  which a program or a person reads as one.
/// Why:
///  The route's other lines are one line each,
///  and a reason is built from a path a person's own checkout chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lineOf(aSourceTheProofCouldNotRead('a\nb')).split('\n').length).toBe(2);
/// ```
#[test]
fn the_line_ends_with_its_own_newline_and_carries_no_other() {
    // What: a decline of a source the proof could not read, ...
    let line: String = Decline::a_source_the_proof_could_not_read(String::from("a reason")).line();
    // What: `.strip_suffix("\n")` proves the only newline is the one the line ends with, ...
    let without_the_end: &str = line
        .strip_suffix("\n")
        .expect("the line ends with a newline");
    assert!(
        !without_the_end.contains('\n'),
        "the line is one line: {line}"
    );
}

/// What:
///  A served answer and a declined one are told apart by their own variants.
/// Why:
///  That is what gives the runner a place to say the line,
///  and what keeps every add the route serves exactly as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(matches(served, 'served')).toBe(true); expect(matches(declined, 'served')).toBe(false);
/// ```
#[test]
fn a_served_answer_and_a_decline_are_told_apart() {
    // What: the served answer, holding the lines a served add printed, ...
    let served: Answered<Vec<String>> = Answered::Served(vec![String::from("a line")]);
    // What: `matches!(served, Answered::Served(_))` answers whether it is the served variant, ...
    assert!(
        matches!(served, Answered::Served(_)),
        "a served add keeps its own variant"
    );
    // What: the declined answer, holding the line a person reads, ...
    let declined: Answered<Vec<String>> = Answered::Declined(
        Decline::a_source_the_proof_could_not_read(String::from("a reason")),
    );
    assert!(
        matches!(declined, Answered::Declined(_)),
        "a declined add has its own variant"
    );
}
