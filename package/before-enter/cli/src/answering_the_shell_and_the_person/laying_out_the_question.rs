//! What:
//! Lays out the question about a held line as rows of text.
//! Why:
//! Everything here can be tested without a terminal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function questionRows(question: Question, marked: number, height: number): string[];
//! ```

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
/// Writes the question as rows for a terminal with `height` rows.
/// `marked` is the place of the choice that Enter runs.
/// Why:
/// The row with the prompt has to stay visible,
/// so there is one row less than the terminal has.
/// When that is not enough,
/// long lines are cut first and then the messages,
/// because a choice that cannot be seen is none.
pub fn question_rows(
    question: &Question,
    marked: usize,
    height: usize,
) -> Vec<String> {
    let messages: Vec<String> = question
        .messages
        .iter()
        .flat_map(|message| return message.split('\n'))
        .map(|row| return format!("  {}", visible(row)))
        .collect();
    let room: usize = height.saturating_sub(1);
    // The keys take the last row.
    let room_for_lines: usize = room.saturating_sub(messages.len() + 1);
    let rows_for_each: usize = (room_for_lines / question.choices.len().max(1)).max(1);
    let first_row: usize = first_row_that_differs(question);
    let mut rows: Vec<String> = messages;
    for (place, choice) in question.choices.iter().enumerate() {
        rows.extend(choice_rows(
            choice,
            place == marked,
            rows_for_each,
            first_row,
        ));
    }
    rows.push(dim(
        "  Enter or number run   Up/Down choose   Tab edit   Esc drop",
    ));
    let too_many: usize = rows.len().saturating_sub(room);
    return rows.split_off(too_many);
}

/// What:
/// The first row in which a changed line differs from the typed one,
/// counted from 0.
/// Why:
/// In a long pasted command the change can be far down,
/// and a piece that looks the same everywhere helps nobody to choose.
fn first_row_that_differs(question: &Question) -> usize {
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
    return changed
        .iter()
        .map(|choice| {
            return choice
                .line
                .split('\n')
                .zip(typed.line.split('\n'))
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
    limit: usize,
    first_row: usize,
) -> Vec<String> {
    let lines: Vec<&str> = choice.line.split('\n').collect();
    let fits: bool = lines.len() <= limit;
    let skipped: usize = if fits {
        0
    } else {
        first_row.min(lines.len() - 1)
    };
    let last: usize = lines.len().min(skipped + limit);
    let shown: &[&str] = &lines[skipped..last];
    let number: String = choice.number.map_or(String::from(" "), String::from);
    let mut note: String = choice.note.clone();
    if shown.len() < lines.len() {
        note.push_str(&format!(
            ", rows {} to {} of {}",
            skipped + 1,
            skipped + shown.len(),
            lines.len()
        ));
    }
    let mut rows: Vec<String> = Vec::new();
    for (place, line) in shown.iter().enumerate() {
        // Further rows of the same line stand below its first one.
        let front: String = match (place, is_marked) {
            (0, true) => format!("> {number}  "),
            (0, false) => format!("  {number}  "),
            _ => String::from("     "),
        };
        let plain: String = format!("{front}{}", visible(line));
        let text: String = if is_marked { bold(&plain) } else { plain };
        let behind: String = if place == 0 {
            format!("   {}", dim(&visible(&note)))
        } else {
            String::new()
        };
        rows.push(format!("{text}{behind}"));
    }
    return rows;
}

/// What:
/// Replaces characters that a terminal would obey or hide by a name for them,
/// such as `^[` for Escape.
/// Why:
/// A pasted line can hold codes that move the cursor or turn the direction of writing around,
/// and then the person would agree to something else than what they see.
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
            '\u{80}'..='\u{9f}'
            | '\u{61c}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'..='\u{2069}'
            | '\u{feff}' => out.push_str(&format!("<U+{code:04X}>")),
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
