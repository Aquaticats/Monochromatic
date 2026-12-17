//! What:
//! Lays out the question about a held line as rows of text.
//! Why:
//! Everything here can be tested without a terminal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function questionAbout(messages: string[], changed: [string, string[]][], typed: string): Question;
//! function questionRows(question: Question, marked: number, size: ScreenSize): string[];
//! ```

/// Import the width of characters.
/// Import the width of texts.
/// What:
/// `UnicodeWidthStr` adds the same to whole texts.
/// Why:
/// A note stands beside its line only when both fit into one row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import stringWidth from 'string-width';
/// ```
use unicode_width::UnicodeWidthStr;

/// What:
/// Cuts a text into pieces that fit into a row.
/// Why:
/// A command is shown whole,
/// also when it is wider than the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cut_into_rows } from './fitting_text_into_rows.ts';
/// ```
use crate::answering_the_shell_and_the_person::fitting_text_into_rows::cut_into_rows;

/// What:
/// Puts whole words or other pieces into rows that fit.
/// Why:
/// Messages are wrapped between words and the last row between two keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rows_of_pieces } from './fitting_text_into_rows.ts';
/// ```
use crate::answering_the_shell_and_the_person::fitting_text_into_rows::rows_of_pieces;

/// What:
/// Replaces characters that cannot be seen or that a terminal obeys by a name.
/// Why:
/// The person has to see what will really run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from './fitting_text_into_rows.ts';
/// ```
use crate::answering_the_shell_and_the_person::fitting_text_into_rows::visible;

/// What:
/// How many columns stand in front of each line:
/// the mark,
/// the number and the blanks around them.
/// Why:
/// Further rows of the same line begin below its first one.
const FRONT: usize = 5;

/// What:
/// The blanks between a line and its note,
/// and between two keys in the last row.
/// Why:
/// A single blank would look like a part of the command.
const GAP: &str = "   ";

/// What:
/// One line a person can choose.
/// Why:
/// The note says where the line comes from,
/// because two long commands are hard to tell apart.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Choice {
    /// The key that runs it.
    /// `None` when there are more lines than digits,
    /// and then only the arrows reach it.
    pub number: Option<char>,
    /// The line,
    /// which can hold line ends.
    pub line: String,
    /// Where it comes from.
    pub note: String,
}

/// What:
/// Everything the question shows.
/// Why:
/// The last choice is the line as it was typed,
/// and the others are compared with it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Question {
    /// What the rules have to say.
    pub messages: Vec<String>,
    /// The lines to choose from.
    pub choices: Vec<Choice>,
}

/// What:
/// How much a terminal can show.
/// Why:
/// The question is laid out again for every size.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ScreenSize {
    /// How many rows it has.
    pub rows: usize,
    /// How many columns it has.
    pub columns: usize,
}

/// What:
/// Makes the question from the changed lines and the typed one.
/// Each changed line comes with the names of its rules.
/// Why:
/// The typed line is always 0,
/// so its key stays the same however many others there are.
pub fn question_about(
    messages: Vec<String>,
    changed: Vec<(String, Vec<String>)>,
    typed: &str,
) -> Question {
    let mut choices: Vec<Choice> = Vec::new();
    for (place, (line, rules)) in changed.into_iter().enumerate() {
        choices.push(Choice {
            // What:
            // `from_digit` gives the character for a number,
            // or `None` when one digit is not enough for it.
            // Why:
            // Two keys for one line would make a person wait after the first.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const number = place + 1 < 10 ? String(place + 1) : undefined;
            // ```
            number: char::from_digit(place as u32 + 1, 10),
            line,
            note: rules.join(", "),
        });
    }
    choices.push(Choice {
        number: Some('0'),
        line: typed.to_string(),
        note: String::from("as you typed it"),
    });
    return Question {
        messages,
        choices,
    };
}

/// What:
/// Writes the question as rows for a terminal.
/// `marked` is the place of the choice that Enter runs.
/// Why:
/// The row with the prompt has to stay visible,
/// so there is one row less than the terminal has.
pub fn question_rows(
    question: &Question,
    marked: usize,
    size: ScreenSize,
) -> Vec<String> {
    let room: usize = size.rows.saturating_sub(1).max(1);
    let messages: Vec<String> = question
        .messages
        .iter()
        .flat_map(|message| return message.split('\n'))
        .flat_map(|row| {
            let words: Vec<String> = visible(row).split(' ').map(String::from).collect();
            return rows_of_pieces(&words, " ", size.columns.saturating_sub(2));
        })
        .map(|row| return format!("  {row}"))
        .collect();
    let keys: Vec<String> = key_rows(size.columns, 0);
    let mut rows: Vec<String> = messages.clone();
    for (place, choice) in question.choices.iter().enumerate() {
        // `usize::MAX` is the largest number there is,
        // which is no limit.
        rows.extend(choice_rows(
            choice,
            place == marked,
            size.columns,
            usize::MAX,
            0,
        ));
    }
    rows.extend(keys.clone());
    if rows.len() <= room {
        return rows;
    }
    return rows_for_little_room(question, marked, size.columns, room, &messages, &keys);
}

/// What:
/// Writes the question when not all of it fits.
/// Why:
/// A choice that cannot be seen is none,
/// so the marked line comes first,
/// then the keys,
/// then the messages and the other lines.
fn rows_for_little_room(
    question: &Question,
    marked: usize,
    columns: usize,
    room: usize,
    messages: &[String],
    keys: &[String],
) -> Vec<String> {
    let count: usize = question.choices.len();
    // Two rows are the least that says something about a line:
    // the line and its note.
    let has_keys: bool = room >= keys.len() + 2;
    let without_keys: usize = if has_keys { room - keys.len() } else { room };
    // The messages get half of what is not needed for that.
    let for_messages: usize = messages.len().min(without_keys.saturating_sub(2) / 2);
    let for_lines: usize = without_keys - for_messages;
    let limit: usize = (for_lines / count).max(2).min(for_lines);
    let first_row: usize = first_row_that_differs(question, columns);
    let choices: Vec<Vec<String>> = question
        .choices
        .iter()
        .enumerate()
        .map(|(place, choice)| {
            return choice_rows(choice, place == marked, columns, limit, first_row);
        })
        .collect();
    // The lines around the marked one are added as long as there is room,
    // first those below it.
    let mut first: usize = marked;
    let mut behind: usize = marked + 1;
    let mut used: usize = choices[marked].len();
    loop {
        if behind < count && used + choices[behind].len() <= for_lines {
            used += choices[behind].len();
            behind += 1;
        } else if first > 0 && used + choices[first - 1].len() <= for_lines {
            first -= 1;
            used += choices[first].len();
        } else {
            break;
        }
    }
    let mut rows: Vec<String> = messages[..for_messages].to_vec();
    if for_messages < messages.len()
        && let Some(last) = rows.last_mut()
    {
        *last = String::from("  ...");
    }
    rows.extend(choices[first..behind].concat());
    if has_keys {
        let hidden: usize = count - (behind - first);
        rows.extend(key_rows(columns, hidden).into_iter().take(keys.len()));
    }
    return rows;
}

/// What:
/// Writes the keys a person can press.
/// `hidden` is how many lines are not shown.
/// Why:
/// Nobody looks for a line they do not know of.
fn key_rows(
    columns: usize,
    hidden: usize,
) -> Vec<String> {
    let arrows: String = if hidden == 0 {
        String::from("Up/Down choose")
    } else {
        format!("Up/Down {hidden} more")
    };
    let keys: [String; 4] = [
        String::from("Enter or number run"),
        arrows,
        String::from("Tab edit"),
        String::from("Esc/Ctrl+C drop"),
    ];
    return rows_of_pieces(&keys, GAP, columns.saturating_sub(2))
        .iter()
        .map(|row| return dim(&format!("  {row}")))
        .collect();
}

/// What:
/// The first row in which a changed line differs from the typed one,
/// counted from 0.
/// Why:
/// In a long command the change can be far behind its start,
/// and a piece that looks the same everywhere helps nobody to choose.
fn first_row_that_differs(
    question: &Question,
    columns: usize,
) -> usize {
    // What:
    // `split_last` gives the last entry and a loan of the others.
    // Why:
    // The last choice is the typed line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const typed = choices.at(-1);
    // const changed = choices.slice(0, -1);
    // ```
    let Some((typed, changed)) = question.choices.split_last() else {
        return 0;
    };
    let typed_rows: Vec<String> = rows_of_command(&typed.line, columns);
    return changed
        .iter()
        .map(|choice| {
            return rows_of_command(&choice.line, columns)
                .iter()
                .zip(&typed_rows)
                .take_while(|(one, other)| return one == other)
                .count();
        })
        .min()
        .unwrap_or(0);
}

/// What:
/// Writes one choice as at most `limit` rows.
/// Why:
/// The marked one is bold and has an arrow in front,
/// so it can be told from the others without colors.
fn choice_rows(
    choice: &Choice,
    is_marked: bool,
    columns: usize,
    limit: usize,
    first_row: usize,
) -> Vec<String> {
    let all: Vec<String> = rows_of_command(&choice.line, columns);
    let note: String = visible(&choice.note);
    let (mut first, mut behind): (usize, usize) = part_that_fits(all.len(), first_row, limit);
    let note_beside: String = with_place(&note, first, behind, all.len());
    let is_beside: bool = FRONT + all[first].width() + GAP.len() + note_beside.width() <= columns;
    let is_below: bool = !is_beside && limit > 1;
    if is_below {
        (first, behind) = part_that_fits(all.len(), first_row, limit - 1);
    }
    let number: String = choice.number.map_or(String::from(" "), String::from);
    let mut rows: Vec<String> = Vec::new();
    for (place, row) in all[first..behind].iter().enumerate() {
        let front: String = match (place, is_marked) {
            (0, true) => format!("> {number}  "),
            (0, false) => format!("  {number}  "),
            _ => " ".repeat(FRONT),
        };
        let plain: String = format!("{front}{row}");
        rows.push(if is_marked { bold(&plain) } else { plain });
    }
    if is_beside {
        rows[0].push_str(GAP);
        rows[0].push_str(&dim(&note_beside));
    }
    if is_below {
        // Further in than the command,
        // so that nobody takes it for a part of it.
        let front: String = format!("{}{GAP}", " ".repeat(FRONT));
        let width: usize = columns.saturating_sub(front.len()).max(1);
        let text: String = with_place(&note, first, behind, all.len());
        rows.push(format!("{front}{}", dim(&shortened(&text, width))));
    }
    return rows;
}

/// What:
/// Cuts a text to a single row and ends it with dots when something is missing.
/// Why:
/// A note only says where a line comes from,
/// so one row is enough for it.
fn shortened(
    text: &str,
    width: usize,
) -> String {
    let mark: &str = "...";
    if text.width() <= width || width <= mark.len() {
        return cut_into_rows(text, width).swap_remove(0);
    }
    return cut_into_rows(text, width - mark.len()).swap_remove(0) + mark;
}

/// What:
/// Chooses which rows of a command are shown when there is room for `limit`.
/// It gives the first of them and the one behind the last.
/// Why:
/// The rows should begin with the difference,
/// but no room stays empty when that is near the end.
fn part_that_fits(
    count: usize,
    first_row: usize,
    limit: usize,
) -> (usize, usize) {
    let first: usize = first_row.min(count.saturating_sub(limit));
    return (first, count.min(first.saturating_add(limit)));
}

/// What:
/// Adds to a note which rows of the command are shown,
/// unless all of them are.
/// Why:
/// A person must not take a part for the whole command.
fn with_place(
    note: &str,
    first: usize,
    behind: usize,
    count: usize,
) -> String {
    if behind - first == count {
        return note.to_string();
    }
    return format!("{note}, rows {} to {behind} of {count}", first + 1);
}

/// What:
/// Writes a command as rows that fit beside the number.
/// Why:
/// Everything that will run has to be readable,
/// also what is further right than the terminal is wide.
fn rows_of_command(
    line: &str,
    columns: usize,
) -> Vec<String> {
    let width: usize = columns.saturating_sub(FRONT).max(1);
    return line
        .split('\n')
        .flat_map(|row| return cut_into_rows(&visible(row), width))
        .collect();
}

/// Makes a text bold.
fn bold(text: &str) -> String {
    return format!("\x1b[1m{text}\x1b[0m");
}

/// Makes a text paler than the rest.
fn dim(text: &str) -> String {
    return format!("\x1b[2m{text}\x1b[0m");
}
