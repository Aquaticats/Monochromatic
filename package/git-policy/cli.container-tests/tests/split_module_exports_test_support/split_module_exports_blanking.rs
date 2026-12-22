//! What:
//!  A line-preserving blanking adapter over the existing character,
//!  comment and literal readers.
//! Why:
//!  The assigned TypeScript suite checks the blanked code text that the inline
//!  module reader expects,
//!  while the readers that find comments and literals already live in the
//!  crate-loop modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // textOutsideItsCommentsAndLiterals({ text });
//! ```

/// Import the comment end readers.
use git_policy_cli_container_tests::crate_loop_source_characters::{
    after_block_comment,
    after_line_comment,
};
/// Import the literal end reader.
use git_policy_cli_container_tests::crate_loop_source_literals::after_literal;

// The character a line feed keeps in the blanked text.
const LINE_FEED: char = '\n';
// The character that opens a comment of either kind.
const SOLIDUS: char = '/';
// The character that continues a line comment.
const LINE_COMMENT_SOLIDUS: char = '/';
// The character that opens or closes a block comment.
const ASTERISK: char = '*';

// Replace every character of one non-code piece,
// keeping line feeds and one blank per UTF-16 code unit.
fn blank_piece(
    piece: &[char],
    output: &mut Vec<char>,
) {
    for character in piece {
        let width: usize = character.len_utf16();
        for _ in 0..width {
            if *character == LINE_FEED {
                output.push(LINE_FEED);
            } else {
                output.push(' ');
            }
        }
    }
}

/// Blank every literal and comment piece while keeping each line feed and line.
pub fn blank_non_code_preserving_lines(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut blanked: Vec<char> = Vec::new();
    let mut at: usize = 0;
    while at < chars.len() {
        let opens_line_comment: bool =
            chars[at] == SOLIDUS && chars.get(at + 1) == Some(&LINE_COMMENT_SOLIDUS);
        if opens_line_comment {
            let mut line_end: usize = at;
            while line_end < chars.len() && chars[line_end] != LINE_FEED {
                line_end += 1;
            }
            blank_piece(&chars[at..line_end], &mut blanked);
            at = after_line_comment(text, at);
            continue;
        }
        let opens_block_comment: bool =
            chars[at] == SOLIDUS && chars.get(at + 1) == Some(&ASTERISK);
        if opens_block_comment {
            let after_comment: usize = after_block_comment(text, at);
            blank_piece(&chars[at..after_comment], &mut blanked);
            at = after_comment;
            continue;
        }
        if let Some(after_literal_at) = after_literal(text, at) {
            blank_piece(&chars[at..after_literal_at], &mut blanked);
            at = after_literal_at;
            continue;
        }
        blanked.push(chars[at]);
        at += 1;
    }
    return blanked.into_iter().collect();
}
