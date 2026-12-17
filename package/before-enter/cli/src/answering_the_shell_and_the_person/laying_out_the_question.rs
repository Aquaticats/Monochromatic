//! What:
//! Lays out the question about a held line as rows of text.
//! Why:
//! Everything here can be tested without a terminal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function questionAbout(messages: string[], changed: [string, string[]][], typed: string): Question;
//! function questionRows(question: Question, marked: number, size: ScreenSize): string[];
//! function rowsBehindCursor(text: CursorInText, column: number | undefined, columns: number): number;
//! ```

/// Import the width of characters.
/// What:
/// `unicode-width` is the library that terminal programs in Rust use for this.
/// It follows the tables of the Unicode standard:
/// a letter takes one column,
/// a Chinese character two,
/// and an accent that sits on the letter before it none.
/// `UnicodeWidthChar` adds that to single characters.
/// Why:
/// Long lines are cut into rows here,
/// because the terminal would hide what goes over its edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import stringWidth from 'string-width';
/// ```
use unicode_width::UnicodeWidthChar;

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
/// The typed text and how many of its characters are in front of the cursor.
/// Why:
/// What is behind the cursor can take further rows on the screen,
/// and the question must not cover them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CursorInText {
    /// The typed text.
    pub text: String,
    /// The characters in front of the cursor.
    pub cursor: usize,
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
        rows.extend(choice_rows(choice, place == marked, size.columns, usize::MAX, 0));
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
        String::from("Esc drop"),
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
    let is_beside: bool =
        FRONT + all[first].width() + GAP.len() + note_beside.width() <= columns;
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
        let first_piece: String = cut_into_rows(&text, width).swap_remove(0);
        rows.push(format!("{front}{}", dim(&first_piece)));
    }
    return rows;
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

/// What:
/// Cuts a text into pieces of at most `width` columns.
/// An empty text gives one empty piece.
/// Why:
/// A command is cut wherever the row ends,
/// because a cut at a blank would hide how many blanks there are.
fn cut_into_rows(
    text: &str,
    width: usize,
) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    let mut row: String = String::new();
    let mut used: usize = 0;
    for character in text.chars() {
        // An accent of its own has no width and stays with its letter.
        let columns: usize = character.width().unwrap_or(0);
        if used + columns > width && used > 0 {
            // What:
            // `std::mem::take` hands out the text and leaves an empty one in its place.
            // Why:
            // The next row starts from nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rows.push(row); row = '';
            // ```
            rows.push(std::mem::take(&mut row));
            used = 0;
        }
        row.push(character);
        used += columns;
    }
    rows.push(row);
    return rows;
}

/// What:
/// Puts pieces into rows of at most `width` columns,
/// with `gap` between two pieces in the same row.
/// Why:
/// A sentence is easier to read when its words stay whole.
fn rows_of_pieces(
    pieces: &[String],
    gap: &str,
    width: usize,
) -> Vec<String> {
    let at_least_one: usize = width.max(1);
    let mut rows: Vec<String> = Vec::new();
    for piece in pieces {
        if let Some(last) = rows.last_mut()
            && last.width() + gap.width() + piece.width() <= at_least_one
        {
            last.push_str(gap);
            last.push_str(piece);
            continue;
        }
        // A path can be longer than a row and is cut then.
        rows.extend(cut_into_rows(piece, at_least_one));
    }
    return rows;
}

/// What:
/// How many rows of the typed text are below the cursor.
/// `column` is where the cursor stands, counted from 0,
/// or `None` when the terminal did not say.
/// Why:
/// fish draws the text itself and puts blanks under its prompt in front of every further line.
/// How wide these are follows from where the cursor stands.
pub fn rows_behind_cursor(
    typed: &CursorInText,
    column: Option<usize>,
    columns: usize,
) -> usize {
    let before: String = typed.text.chars().take(typed.cursor).collect();
    let behind: String = typed.text.chars().skip(typed.cursor).collect();
    let lines: Vec<&str> = behind.split('\n').collect();
    let Some(place) = column.filter(|_| return columns > 0) else {
        return lines.len() - 1;
    };
    let start_of_line: &str = before.rsplit('\n').next().unwrap_or("");
    // What:
    // `%` gives what is left after dividing.
    // Adding a multiple of `columns` first keeps the difference above 0.
    // Why:
    // The text in front of the cursor can have taken several rows already,
    // and only the rest says how far the prompt reaches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const indent = (((column - width(startOfLine)) % columns) + columns) % columns;
    // ```
    let indent: usize = (place + columns - start_of_line.width() % columns) % columns;
    let mut rows: usize = (place + lines[0].width()) / columns;
    for line in &lines[1..] {
        rows += 1 + (indent + line.width()) / columns;
    }
    return rows;
}

/// What:
/// Replaces characters that a terminal would obey,
/// hide or draw like another one by a name for them,
/// such as `^[` for Escape.
/// Why:
/// A pasted line can hold codes that move the cursor or turn the direction of writing around,
/// and a blank that is none makes the shell look for another command.
/// The person would agree to something else than what they see.
fn visible(text: &str) -> String {
    let mut out: String = String::with_capacity(text.len());
    for character in text.chars() {
        let code: u32 = character as u32;
        match character {
            // What:
            // `'\u{0}'..='\u{1f}'` is every character from the first to the last one.
            // `char::from_u32` gives the character with a number.
            // Why:
            // The name of such a key is the letter 64 places further on:
            // Escape is 27,
            // and `[` is 91.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (code < 32) out += `^${String.fromCharCode(code + 64)}`;
            // ```
            '\u{0}'..='\u{1f}' => {
                out.push('^');
                out.extend(char::from_u32(code + 64));
            }
            '\u{7f}' => out.push_str("^?"),
            '\u{80}'..='\u{a0}'
            | '\u{ad}'
            | '\u{34f}'
            | '\u{61c}'
            | '\u{115f}'..='\u{1160}'
            | '\u{2000}'..='\u{200f}'
            | '\u{2028}'..='\u{202f}'
            | '\u{205f}'..='\u{206f}'
            | '\u{2800}'
            | '\u{3000}'
            | '\u{3164}'
            | '\u{feff}'
            | '\u{ffa0}'
            | '\u{e0000}'..='\u{e007f}' => out.push_str(&format!("<U+{code:04X}>")),
            _ => out.push(character),
        }
    }
    return out;
}

/// Makes a text bold.
fn bold(text: &str) -> String {
    return format!("\x1b[1m{text}\x1b[0m");
}

/// Makes a text paler than the rest.
fn dim(text: &str) -> String {
    return format!("\x1b[2m{text}\x1b[0m");
}
