//! What:
//! The unit tests of the parts a toolchain refusal is carried as:
//! one part per line,
//! a one-line refusal as a list of one part,
//! the program's name in front of the first part alone,
//! and a path's own line break staying inside the part it belongs to.
//! Why:
//! A refusal built of parts reached the terminal as one line holding the two characters `\` and `n` until the parts
//! were carried through the error and handed to the notice writer,
//! and only the builder of a refusal knows which of its line breaks are the refusal's own
//! (issue 6882,
//! and L1 of the second-pass read of `0.2.7-alpha.37`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // error_tests.ts
//! expect(new ToolchainError('drift', ['a', 'b']).lines).toEqual(['a', 'b']);
//! ```

/// Imports the error kind a control checks beside the parts it reads.
use super::ErrorKind;
/// Imports the refusal type and the function that makes the lines a person reads of it.
use super::{
    ToolchainError,
    the_lines_a_reader_reads,
};

#[test]
fn a_refusal_built_of_parts_keeps_one_part_per_line() {
    // What: a refusal of three parts, built by the constructor a builder of parts calls.
    // Why: the terminal's lines are these parts, so their count and their order are the whole of what it holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusal = new ToolchainError('failure', [opening, part, remedy]);
    // expect(refusal.lines.length).toBe(3);
    // ```
    let refusal: ToolchainError = ToolchainError::failure_lines(vec![
        String::from("the opening sentence"),
        String::from("  a part of its own"),
        String::from("the remedy"),
    ]);
    assert_eq!(refusal.kind, ErrorKind::Failure);
    assert_eq!(refusal.lines.len(), 3);
    assert_eq!(
        refusal.text(),
        "the opening sentence\n  a part of its own\nthe remedy"
    );
}

#[test]
fn a_one_line_constructor_makes_a_refusal_of_one_part() {
    // What: a refusal built from one text, which is what most call sites of this crate make.
    // Why: the field is a list, so the constructors that take one sentence must make the list of one part.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(new ToolchainError('drift', ['a']).lines).toEqual(['a']);
    // ```
    let refusal: ToolchainError = ToolchainError::drift("the toolchain plan and lock disagree");
    assert_eq!(refusal.kind, ErrorKind::Drift);
    assert_eq!(
        refusal.lines,
        vec![String::from("the toolchain plan and lock disagree")]
    );
}

#[test]
fn the_program_name_stands_in_front_of_the_first_part_alone() {
    // What: the parts a person reads, which is what the notice writer is handed.
    // Why: the later parts are indented under the opening,
    //  so a name in front of each would read as three sentences of three speakers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theLinesAReaderReads(refusal)).toEqual(['mpm-shadow: opening', '  part', 'remedy']);
    // ```
    let refusal: ToolchainError = ToolchainError::drift_lines(vec![
        String::from("the toolchain plan and lock disagree:"),
        String::from("  npm:left-pad is in the plan but not in the lock"),
        String::from("run `mpm-shadow update npm:left-pad`"),
    ]);
    let said: Vec<String> = the_lines_a_reader_reads(&refusal);
    assert_eq!(said.len(), refusal.lines.len());
    assert_eq!(
        said[0],
        String::from("mpm-shadow: the toolchain plan and lock disagree:")
    );
    assert_eq!(said[1], refusal.lines[1]);
    assert_eq!(said[2], refusal.lines[2]);
}

#[test]
fn a_line_break_inside_one_part_stays_in_that_part() {
    // What: a part that spells a path whose name holds a line break and a terminal escape.
    // Why: the notice writer shows those characters as `\` and `n` and `\u{1b}` instead of letting them end or repaint
    //  the line (`notices::tests::a_line_break_inside_one_line_of_a_notice_is_still_shown`),
    //  and that is only possible while the break stays inside one part of the refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theLinesAReaderReads(refusal).length).toBe(2);
    // ```
    let path_with_a_break: String = String::from("/tmp/one\ntwo\u{1b}");
    let refusal: ToolchainError = ToolchainError::failure_lines(vec![
        format!("cannot put the finished install in place of the copy at {path_with_a_break}"),
        String::from("the remedy"),
    ]);
    assert_eq!(refusal.lines.len(), 2);
    assert!(refusal.lines[0].contains('\n'));
    assert!(!refusal.lines[1].contains('\n'));
    assert_eq!(the_lines_a_reader_reads(&refusal).len(), 2);
}
