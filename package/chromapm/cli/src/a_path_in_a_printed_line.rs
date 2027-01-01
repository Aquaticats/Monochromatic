//! What:
//! The rule that decides how a path is shown in a sentence this tool prints:
//! every character nobody can see escaped (`shown_in_a_sentence`).
//! A path inside a command a person pastes is quoted by
//! `monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote_on_one_line`.
//! Why:
//! Every path here comes from the account:
//! the home folder,
//! the data folder,
//! a worktree,
//! a lock.
//! A folder's name may hold a line break or a terminal escape,
//! and printed bare it turned one sentence into five lines,
//! the second of which read as a line of the tool's own words
//! (measured 2026-12-01 in a throwaway account,
//! `doc/paths-in-the-lines-this-tool-prints-2026-12-01.md`).
//! The escaping of a sentence is the rule `shadow_identity`'s stop line already shows a path by
//! (`path_text`,
//! which is `{:?}` over the path),
//! without the pair of quote characters that delimits a path there,
//! and with no escaping of a backtick,
//! because the backticks of a printed sentence are the delimiters of the commands in it.
//! It is applied to the whole line rather than to a path at the place the path was interpolated,
//! because the place every word of this crate leaves is one function
//! (`notices::say_on` and its two siblings),
//! and a rule that gathered its paths at a hundred interpolations would be a hundred chances to miss one:
//! a path is not the only text that can end a line,
//! and `{error}` carries the operating system's own words as well.
//! So the sentence rule is stated once and applied where a line becomes bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-path-in-a-printed-line.ts
//! export function shownInASentence(text: string): string   // the text, with every character nobody can see escaped
//! ```

/// Imports `OsStrExt` from `std::os::unix::ffi`,
/// which lends a path's own bytes,
/// so a path holding no valid text is shown by the same rule as any other.
use std::os::unix::ffi::OsStrExt;
/// Imports the borrowed path type the rule takes.
use std::path::Path;

/// What:
/// Whether one byte is a character a reader cannot see or cannot trust:
/// a C0 control,
/// DEL,
/// a C1 control,
/// or a byte that is no text at all.
/// Why:
/// Those are exactly the bytes that end a line,
/// move the cursor,
/// repaint the line,
/// or read as part of the next sentence,
/// so they are the ones the escaped form is for.
/// A line separator and a paragraph separator are added because a reader's program may break the display at
/// them even though a terminal does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const needsAnEscape = (character: string): boolean => /[\u0000-\u001f\u007f-\u009f\u2028\u2029]/.test(character);
/// ```
fn needs_an_escape(character: char) -> bool {
    return character.is_control() || character == '\u{2028}' || character == '\u{2029}';
}

/// What:
/// One character as a sentence spells it:
/// a line break,
/// a carriage return and a tab named,
/// every other character nobody can see as `\u{..}`,
/// and everything else as itself.
/// Why:
/// A sentence keeps the text readable as the text it is,
/// so only the characters that would end the line or drive the terminal are changed.
/// What is left as it is,
/// and why:
/// a backslash,
/// because a printed line carries commands whose own spelling is the shell's business,
/// and one of those spellings (`"$(printf '...')"`) is made of backslashes that belong to the shell's grammar
/// and not to the sentence around it;
/// a backtick,
/// because the backticks of a printed sentence delimit the commands in it.
/// So a sentence's shown form is not one a reader can read back byte for byte:
/// a path holding a backslash and an `n` reads like one holding a line break,
/// and a path holding a backtick still ends the span it stands in.
/// Neither is what this rule is for,
/// which is that no character nobody can see reaches the terminal or ends the line,
/// and the report of this round records both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shownCharacter = (character: string): string => character === '\n' ? '\\n' : character === '\r' ? '\\r' : character === '\t' ? '\\t' : needsAnEscape(character) ? `\\u{${character.codePointAt(0)!.toString(16)}}` : character;
/// ```
fn shown_character(character: char) -> String {
    return match character {
        '\n' => String::from("\\n"),
        '\r' => String::from("\\r"),
        '\t' => String::from("\\t"),
        other if needs_an_escape(other) => format!("\\u{{{:x}}}", u32::from(other)),
        other => other.to_string(),
    };
}

/// What:
/// A path as a sentence shows it:
/// every character a reader cannot see escaped,
/// a byte that is no text as `\xHH`,
/// and every other character as it is.
/// Why:
/// A sentence is prose a person reads,
/// so the path has to stay readable as the path it is while no character of it may end the line,
/// move the cursor or repaint what stands beside it.
/// The rule is the one `shadow_identity`'s stop line shows a path by,
/// without the quotes that line keeps around the path,
/// and it is the crate's one rule for a printed sentence:
/// the notice writer shows the line it was handed,
/// and every sentence about a path goes through that writer,
/// so a path and the words beside it cannot be shown two different ways.
/// A line of prose is shown by passing it as a path,
/// which is what `notices` does and why this takes a path rather than a text:
/// the two would otherwise be two rules that could drift apart.
/// What it leaves as it is,
/// and why:
/// a backslash,
/// a backtick,
/// and a character no terminal acts on but a reader cannot see either,
/// such as a soft hyphen,
/// are shown as they are.
/// A printed line carries commands whose own spelling is the shell's business,
/// so a rule that escaped every backslash of a line would change the commands in it;
/// and the backticks of a line are what delimit the commands in it,
/// so escaping them would end those spans itself.
/// The cost is that the shown form is not one a reader can read back byte for byte,
/// and that a path holding a backtick still ends the backticked span it stands in:
/// the report of this round records both,
/// and neither is a character a terminal acts on or a byte that ends a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function shownInASentence(path: string): string {
///   let shown = '';
///   for (const character of path) shown += shownCharacter(character);
///   return shown;
/// }
/// ```
pub fn shown_in_a_sentence(path: &Path) -> String {
    let bytes: &[u8] = path.as_os_str().as_bytes();
    let mut shown: String = String::new();
    // What: the path's bytes read in chunks of text and chunks that are no text.
    // Why: a character is escaped as one character, and a byte that is no text at all has no character to escape.
    for chunk in bytes.utf8_chunks() {
        for character in chunk.valid().chars() {
            shown.push_str(shown_character(character).as_str());
        }
        for byte in chunk.invalid() {
            // What: one byte that is no text, as the two characters a backslash and an `x` and two digits.
            // Why: a lossy copy would name a different file, and the byte still has to be shown.
            shown.push_str(format!("\\x{byte:02x}").as_str());
        }
    }
    return shown;
}

/// The controls of the sentence rule and of the path quoting it leaves alone.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "a_path_in_a_printed_line_tests.rs"]
mod a_path_in_a_printed_line_tests;
