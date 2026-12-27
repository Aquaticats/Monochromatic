//! Splits a long below-label text into rows without cutting normal paragraphs.
//!
//! What:
//! `split_below_text` cuts first at line breaks and blank lines,
//! then at the last space before the limit,
//! and inside a word only when a line has no space to cut at.
//! Why:
//! a description or lyric keeps its words,
//! and a blank line between verses stays visible as an empty row.

/// The longest text kept in one row;
/// 2,000 characters lay out in no time and a normal paragraph stays whole.
pub(super) const BELOW_TEXT_LIMIT_CHARS: usize = 2_000;

/// Returns the byte index to cut `line` at,
/// preferring the last space before the character limit.
fn cut_point(
    line: &str,
    limit: usize,
) -> usize {
    let mut end = line.len();
    for (chars, (index, _)) in line.char_indices().enumerate() {
        if chars == limit {
            end = index;
            break;
        }
    }
    return match line[..end].rfind(' ') {
        Some(space) if space > 0 => space + 1,
        _ => end,
    };
}

/// Splits a long text into rows of at most `BELOW_TEXT_LIMIT_CHARS` characters.
pub(super) fn split_below_text(text: &str) -> Vec<String> {
    if text.chars().count() <= BELOW_TEXT_LIMIT_CHARS {
        return vec![text.to_string()];
    }
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut current_chars: usize = 0;
    for line in text.split('\n') {
        if line.is_empty() {
            if !current.is_empty() {
                parts.push(std::mem::take(&mut current));
                current_chars = 0;
            }
            parts.push(String::new());
            continue;
        }
        let line_chars = line.chars().count();
        if line_chars > BELOW_TEXT_LIMIT_CHARS {
            if !current.is_empty() {
                parts.push(std::mem::take(&mut current));
            }
            let mut rest = line;
            while rest.chars().count() > BELOW_TEXT_LIMIT_CHARS {
                let cut = cut_point(rest, BELOW_TEXT_LIMIT_CHARS);
                let (head, tail) = rest.split_at(cut);
                parts.push(head.to_string());
                rest = tail;
            }
            current.push_str(rest);
            current_chars = rest.chars().count();
            continue;
        }
        let added = if current.is_empty() {
            line_chars
        } else {
            line_chars + 1
        };
        if current_chars + added > BELOW_TEXT_LIMIT_CHARS {
            parts.push(std::mem::take(&mut current));
            current_chars = 0;
        }
        if !current.is_empty() {
            current.push('\n');
            current_chars += 1;
        }
        current.push_str(line);
        current_chars += line_chars;
    }
    if !current.is_empty() || parts.is_empty() {
        parts.push(current);
    }
    return parts;
}
