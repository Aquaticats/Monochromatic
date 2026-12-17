//! What:
//! How the question about a held line looks.
//! Why:
//! The person decides by what they see,
//! so a row that is missing or misleading is as bad as a wrong answer.

/// What:
/// Everything the question shows:
/// the messages and the lines to choose from.
/// Why:
/// Each test makes one and looks at its rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Question } from '@monochromatic-dev/before-enter/answering_the_shell_and_the_person/laying_out_the_question.ts';
/// ```
use before_enter::answering_the_shell_and_the_person::laying_out_the_question::Question;

/// What:
/// How many rows and columns a terminal has.
/// Why:
/// The rows depend on how much a terminal can show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenSize } from '@monochromatic-dev/before-enter/answering_the_shell_and_the_person/laying_out_the_question.ts';
/// ```
use before_enter::answering_the_shell_and_the_person::laying_out_the_question::ScreenSize;

/// What:
/// The typed text and how many of its characters are in front of the cursor.
/// Why:
/// Where the question begins depends on the text behind the cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CursorInText } from '@monochromatic-dev/before-enter/answering_the_shell_and_the_person/laying_out_the_question.ts';
/// ```
use before_enter::answering_the_shell_and_the_person::laying_out_the_question::CursorInText;

/// What:
/// How many rows of the typed text are below the cursor.
/// Why:
/// fish leaves the cursor where it is,
/// and these rows must stay visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rowsBehindCursor } from '@monochromatic-dev/before-enter/answering_the_shell_and_the_person/laying_out_the_question.ts';
/// ```
use before_enter::answering_the_shell_and_the_person::laying_out_the_question::rows_behind_cursor;

/// What:
/// Makes the question from the changed lines and the typed one.
/// Why:
/// The numbers and the order of the lines are made there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { questionAbout } from '@monochromatic-dev/before-enter/answering_the_shell_and_the_person/laying_out_the_question.ts';
/// ```
use before_enter::answering_the_shell_and_the_person::laying_out_the_question::question_about;

/// What:
/// The question as rows of text.
/// Why:
/// The rows are what is compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { questionRows } from '@monochromatic-dev/before-enter/answering_the_shell_and_the_person/laying_out_the_question.ts';
/// ```
use before_enter::answering_the_shell_and_the_person::laying_out_the_question::question_rows;

/// What:
/// A question about one typed line and some changed ones,
/// each changed by a rule called `rule`.
/// Why:
/// Most tests differ only in the lines.
fn about(
    changed: &[&str],
    typed: &str,
) -> Question {
    let with_rules: Vec<(String, Vec<String>)> = changed
        .iter()
        .map(|line| return (String::from(*line), vec![String::from("rule")]))
        .collect();
    return question_about(vec![String::from("be careful")], with_rules, typed);
}

/// What:
/// The rows without the codes for bold and pale text.
/// Why:
/// They are tested once and would only be in the way everywhere else.
fn plain(
    question: &Question,
    marked: usize,
    rows: usize,
    columns: usize,
) -> Vec<String> {
    return question_rows(question, marked, ScreenSize { rows, columns })
        .iter()
        .map(|row| {
            return row
                .replace("\x1b[0m", "")
                .replace("\x1b[1m", "")
                .replace("\x1b[2m", "");
        })
        .collect();
}

/// The changed line comes first and has the mark,
/// and 0 is always what was typed.
#[test]
fn both_lines_stand_below_the_message() {
    assert_eq!(
        plain(&about(&["claude --long"], "claude --yolo"), 0, 24, 80),
        [
            "  be careful",
            "> 1  claude --long   rule",
            "  0  claude --yolo   as you typed it",
            "  Enter or number run   Up/Down choose   Tab edit   Esc drop",
        ]
    );
}

/// The mark is an arrow and bold text,
/// so it can be seen without colors and by people who do not notice one of them.
#[test]
fn the_marked_line_is_shown_in_two_ways() {
    let rows: Vec<String> = question_rows(&about(&["b"], "a"), 1, ScreenSize { rows: 24, columns: 80 });
    assert!(rows[1].starts_with("  1  b"), "{rows:?}");
    assert!(rows[2].starts_with("\x1b[1m> 0  a\x1b[0m"), "{rows:?}");
}

/// One key has to be enough,
/// so a line without a digit is reached with the arrows.
#[test]
fn only_nine_changed_lines_have_a_number() {
    let lines: [&str; 10] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"];
    let rows: Vec<String> = plain(&about(&lines, "typed"), 0, 24, 80);
    assert_eq!(rows[9], "  9  i   rule");
    assert_eq!(rows[10], "     j   rule");
    assert_eq!(rows[11], "  0  typed   as you typed it");
}

/// A terminal obeys such characters,
/// and a pasted line could show something else than it is.
#[test]
fn characters_that_a_terminal_obeys_are_named() {
    let rows: Vec<String> = plain(&about(&["a\x1b[2Jb\tc"], "x\u{202e}y\u{9b}z\x7f"), 0, 24, 80);
    assert_eq!(rows[1], "> 1  a^[[2Jb^Ic   rule");
    assert_eq!(rows[2], "  0  x<U+202E>y<U+009B>z^?   as you typed it");
}

/// All of a command counts,
/// so all of its lines are shown when there is room.
#[test]
fn a_command_of_several_lines_is_shown_whole() {
    assert_eq!(
        plain(&about(&["one\ntwo"], "one\n2"), 0, 24, 80),
        [
            "  be careful",
            "> 1  one   rule",
            "     two",
            "  0  one   as you typed it",
            "     2",
            "  Enter or number run   Up/Down choose   Tab edit   Esc drop",
        ]
    );
}

/// On a small screen the rows with the difference are the ones that help,
/// and they say which part of the command they are.
#[test]
fn a_long_command_shows_the_rows_that_differ() {
    let typed: String = format!("{}old\nend", "same\n".repeat(30));
    let changed: String = typed.replace("old", "new");
    let rows: Vec<String> = plain(&about(&[&changed], &typed), 0, 7, 80);
    assert_eq!(
        rows,
        [
            "  be careful",
            "> 1  new   rule, rows 31 to 32 of 32",
            "     end",
            "  0  old   as you typed it, rows 31 to 32 of 32",
            "     end",
            "  Enter or number run   Up/Down choose   Tab edit   Esc drop",
        ]
    );
}

/// The lines to choose from matter more than the messages,
/// and the row with the prompt must not leave the screen.
#[test]
fn a_tiny_screen_keeps_the_lines_and_drops_messages() {
    assert_eq!(
        plain(&about(&["b"], "a"), 0, 4, 80),
        [
            "> 1  b   rule",
            "  0  a   as you typed it",
            "  Enter or number run   Up/Down choose   Tab edit   Esc drop",
        ]
    );
}
