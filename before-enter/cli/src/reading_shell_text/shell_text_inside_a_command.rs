//! What:
//! Finds the quoted text that a command hands to a shell,
//! as in `bash -c 'git push'` and `eval 'git push'`.
//! Why:
//! The commands in such a text run like typed ones,
//! so the rules have to see them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function shellTextsInside(shell: Shell, line: string): ShellTextInside[];
//! ```

/// What:
/// Finds the commands of a line.
/// Why:
/// Only a word of a command can hand text to a shell,
/// and the same words inside quotes cannot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandOccurrences } from './commands_in_a_line.ts';
/// ```
use crate::reading_shell_text::commands_in_a_line::command_occurrences;

/// What:
/// Takes the quotes off a word.
/// Why:
/// The rules look at the text as the other shell gets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeShellWord } from './reading_a_quoted_word.ts';
/// ```
use crate::reading_shell_text::reading_a_quoted_word::decode_shell_word;

/// What:
/// The shells this program knows.
/// Why:
/// The text belongs to the shell that is started and not to the one it is typed in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// Splits a command into words and keeps where each one stands.
/// Why:
/// The text is one word,
/// and a changed text is written back in its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tokenizeWords, type WordToken } from './words_in_a_line.ts';
/// ```
use crate::reading_shell_text::words_in_a_line::{
    WordToken,
    tokenize_words,
};

/// What:
/// A text that another shell will run,
/// and where it stands in the line.
/// Why:
/// The rules need the text without its quotes,
/// and the place to write a changed one.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ShellTextInside {
    /// The first byte of the quoted word in the line.
    pub start: usize,
    /// The byte after its last one.
    pub end: usize,
    /// The text without its quotes.
    pub text: String,
    /// The shell that runs the text.
    pub shell: Shell,
    /// Whether the word says exactly what the shell gets.
    /// In `"rm $x"` the outer shell fills something in first,
    /// and a word written anew would lose that.
    pub is_literal: bool,
}

/// What:
/// Finds every such text in the line,
/// in the order they stand there.
/// Why:
/// Each of them is checked as a line of its own.
/// PowerShell and fish quote in other ways and are not read here.
pub fn shell_texts_inside(
    shell: Shell,
    line: &str,
) -> Vec<ShellTextInside> {
    if !matches!(shell, Shell::Bash | Shell::Zsh) {
        return Vec::new();
    }
    let mut found: Vec<ShellTextInside> = Vec::new();
    for occurrence in command_occurrences(shell, line) {
        let command: &str = &line[occurrence.start..occurrence.end];
        let words: Vec<WordToken> = tokenize_words(shell, command);
        let Some((word, runs_in)) = text_for_a_shell(shell, &words) else {
            continue;
        };
        found.push(ShellTextInside {
            start: occurrence.start + word.start,
            end: occurrence.start + word.end,
            text: decode_shell_word(shell, &word.raw),
            shell: runs_in,
            is_literal: is_literal(&word.raw),
        });
    }
    // A command inside a substitution is found within its outer command too.
    found.sort_by_key(|inside| return (inside.start, inside.end));
    found.dedup();
    return found;
}

/// What:
/// Picks the word of a command that a shell will run,
/// and says which shell that is.
/// Why:
/// A program such as `timeout` or `systemd-run` can stand in front of the shell,
/// so the shell is looked for among all words.
/// `eval` counts only at the start and with one text,
/// because it joins several.
fn text_for_a_shell(
    shell: Shell,
    words: &[WordToken],
) -> Option<(WordToken, Shell)> {
    let plain: Vec<String> = words
        .iter()
        .map(|word| return decode_shell_word(shell, &word.raw))
        .collect();
    if plain.len() == 2 && plain[0] == "eval" {
        return Some((words[1].clone(), shell));
    }
    for (place, name) in plain.iter().enumerate() {
        let Some(started) = shell_of_a_program(name) else {
            continue;
        };
        for (offset, option) in plain[place + 1..].iter().enumerate() {
            let is_option: bool = option.starts_with('-') || option.starts_with('+');
            if option.starts_with('-') && !option.starts_with("--") && option.contains('c') {
                let text: usize = place + 1 + offset + 1;
                return words.get(text).map(|word| return (word.clone(), started));
            }
            // `pipefail` in `bash -o pipefail -c` belongs to the option before it.
            let belongs_to_option: bool = offset > 0
                && plain[place + offset].starts_with(['-', '+'])
                && plain[place + offset].ends_with(['o', 'O']);
            if !is_option && !belongs_to_option {
                break;
            }
        }
    }
    return None;
}

/// What:
/// Says which shell a program is,
/// by the last part of its path.
/// Why:
/// `sh` and `dash` read such a text closely enough like bash for finding commands.
fn shell_of_a_program(name: &str) -> Option<Shell> {
    return match name.rsplit('/').next() {
        Some("bash" | "sh" | "dash") => Some(Shell::Bash),
        Some("zsh") => Some(Shell::Zsh),
        Some("fish") => Some(Shell::Fish),
        _ => None,
    };
}

/// What:
/// Whether the shell fills nothing into the word.
/// Why:
/// Only then can the word be written anew without changing what it means.
fn is_literal(raw: &str) -> bool {
    let mut in_single_quotes: bool = false;
    let mut in_double_quotes: bool = false;
    let mut is_protected: bool = false;
    for character in raw.chars() {
        if is_protected {
            is_protected = false;
            continue;
        }
        match character {
            '\\' if !in_single_quotes => is_protected = true,
            '\'' if !in_double_quotes => in_single_quotes = !in_single_quotes,
            '"' if !in_single_quotes => in_double_quotes = !in_double_quotes,
            '$' | '`' if !in_single_quotes => return false,
            '*' | '?' | '[' | '{' | '~' if !in_single_quotes && !in_double_quotes => return false,
            _ => {}
        }
    }
    return true;
}
