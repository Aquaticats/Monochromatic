//! What:
//! Masks fish here-document bodies before the fish grammar parses a line.
//! Why:
//! The fish grammar reports errors for here-documents and parses their body lines as commands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function maskFishHeredocs(text: string): string;
//! ```

/// What:
/// Replaces the body and delimiter lines of fish here-documents with spaces,
/// keeping newlines.
/// Why:
/// The fish grammar reports errors for here-documents and parses their body lines as commands;
/// masking keeps byte offsets for command text outside the document while removing those false commands.
pub(crate) fn mask_fish_heredocs(text: &str) -> String {
    let bytes: &[u8] = text.as_bytes();
    let mut masked: Vec<u8> = bytes.to_vec();
    let mut cursor: usize = 0;
    while cursor < bytes.len() {
        let line_end: usize = text[cursor..]
            .find('\n')
            .map(|offset| return cursor + offset)
            .unwrap_or(bytes.len());
        let line: &str = &text[cursor..line_end];
        if let Some(delimiter) = fish_heredoc_delimiter(line) {
            let mut body_cursor: usize = if line_end < bytes.len() {
                line_end + 1
            } else {
                line_end
            };
            while body_cursor < bytes.len() {
                let body_end: usize = text[body_cursor..]
                    .find('\n')
                    .map(|offset| return body_cursor + offset)
                    .unwrap_or(bytes.len());
                let body_line: &str = &text[body_cursor..body_end];
                let is_end: bool = body_line.trim_start_matches('\t') == delimiter;
                for byte in &mut masked[body_cursor..body_end] {
                    if *byte != b'\r' {
                        *byte = b' ';
                    }
                }
                body_cursor = if body_end < bytes.len() {
                    body_end + 1
                } else {
                    body_end
                };
                if is_end {
                    break;
                }
            }
            cursor = body_cursor;
            continue;
        }
        cursor = if line_end < bytes.len() {
            line_end + 1
        } else {
            bytes.len()
        };
    }
    return String::from_utf8(masked).unwrap_or_else(|_| return text.to_string());
}

/// What:
/// Reads the delimiter of a fish here-document start on one line.
/// Why:
/// Only unquoted `<<` starts a document;
/// the delimiter may be quoted or unquoted.
fn fish_heredoc_delimiter(line: &str) -> Option<String> {
    let bytes: &[u8] = line.as_bytes();
    let mut index: usize = 0;
    let mut quote: Option<u8> = None;
    while index < bytes.len() {
        let byte: u8 = bytes[index];
        if let Some(active) = quote {
            if byte == b'\\' && active == b'"' {
                index += 2;
                continue;
            }
            if byte == active {
                quote = None;
            }
            index += 1;
            continue;
        }
        if byte == b'\'' || byte == b'"' {
            quote = Some(byte);
            index += 1;
            continue;
        }
        if byte == b'#' {
            return None;
        }
        if byte == b'<' && index + 1 < bytes.len() && bytes[index + 1] == b'<' {
            if index + 2 < bytes.len() && bytes[index + 2] == b'<' {
                index += 3;
                continue;
            }
            let mut start: usize = index + 2;
            while start < bytes.len() && (bytes[start] == b' ' || bytes[start] == b'\t') {
                start += 1;
            }
            if start >= bytes.len() {
                return None;
            }
            let mut end: usize = start;
            let mut delimiter_quote: Option<u8> = None;
            let mut first: bool = true;
            while end < bytes.len() {
                let current: u8 = bytes[end];
                if first && (current == b'\'' || current == b'"') {
                    delimiter_quote = Some(current);
                    first = false;
                    end += 1;
                    continue;
                }
                if let Some(active) = delimiter_quote {
                    if current == active {
                        end += 1;
                        break;
                    }
                    end += 1;
                    continue;
                }
                if current == b' '
                    || current == b'\t'
                    || current == b';'
                    || current == b'|'
                    || current == b'&'
                {
                    break;
                }
                end += 1;
            }
            let raw: &str = &line[start..end];
            let unquoted: String = raw
                .trim_matches(|character| return character == '"' || character == '\'')
                .to_string();
            if !unquoted.is_empty() {
                return Some(unquoted);
            }
            return None;
        }
        index += 1;
    }
    return None;
}
