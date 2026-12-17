//! What:
//!  Line reading for the workflow walker:
//!  indentation,
//!  dashes,
//!  keys and values.
//! Why:
//!  The walker needs a key's column and its value's bytes,
//!  and nothing else of YAML;
//!  a form this reader cannot place is reported,
//! not guessed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Line = { start: number; end: number; indent: number; text: string };
//! function parseEntry(line: Line): Entry;
//! ```

/// Import the physical line splitter.
use crate::processors_lines::physical_lines;
/// Import the refusal record.
use crate::workflow_model::WalkError;

/// One physical line with its indentation removed.
#[derive(Debug)]
pub(crate) struct Line<'a> {
    /// First byte of the line.
    pub start: usize,
    /// One past the newline,
    ///  or the end of the text.
    pub end: usize,
    /// Leading spaces.
    pub indent: usize,
    /// The text after the indentation,
    ///  without the newline.
    pub text: &'a str,
}

/// Line-level questions the walker asks.
impl Line<'_> {
    /// Whether the line has no content.
    pub fn is_blank(&self) -> bool {
        return self.text.trim().is_empty();
    }

    /// Whether the line is blank or only a comment.
    pub fn is_skippable(&self) -> bool {
        return self.is_blank() || self.text.starts_with('#');
    }

    /// First byte of the text after the indentation.
    pub fn text_start(&self) -> usize {
        return self.start + self.indent;
    }
}

/// What:
///  Split the workflow into lines and refuse tab indentation.
/// Why:
///  YAML forbids tabs in indentation,
///  so a tab means the structure cannot be read reliably.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLines(text: string): Line[];
/// ```
pub(crate) fn read_lines(text: &str) -> Result<Vec<Line<'_>>, WalkError> {
    let mut lines: Vec<Line<'_>> = Vec::new();
    for physical in physical_lines(text) {
        let raw: &str = &text[physical.start..physical.content_end];
        let stripped: &str = raw.trim_start_matches(' ');
        if stripped.starts_with('\t') {
            return Err(WalkError {
                offset: physical.start + (raw.len() - stripped.len()),
                message: String::from(
                    "tab indentation; YAML indents with spaces, so the structure cannot be read",
                ),
            });
        }
        lines.push(Line {
            start: physical.start,
            end: physical.end,
            indent: raw.len() - stripped.len(),
            text: stripped,
        });
    }
    return Ok(lines);
}

/// What one line says after its dashes.
pub(crate) enum Content<'a> {
    /// Nothing follows the dashes:
    ///  the item's mapping starts on later lines.
    Nothing,
    /// A plain `key: value` pair.
    Key {
        /// The key text.
        name: &'a str,
        /// Column of the key.
        column: usize,
        /// The value text with surrounding space removed,
        ///  still carrying any trailing comment.
        value: &'a str,
        /// Offset of the value text from the start of the line's text.
        value_offset: usize,
    },
    /// A key written in a form the walker does not read:
    ///  quoted,
    ///  an anchor before a key,
    ///  a tag,
    ///  an alias key or a complex key.
    OddKey {
        /// Column of the key.
        column: usize,
    },
    /// A merge key GitHub Actions does not support.
    MergeKey {
        /// Column of the key.
        column: usize,
        /// Offset of the key from the start of the line's text.
        offset: usize,
    },
    /// An alias standing for an earlier anchored node.
    Alias {
        /// The anchor name the alias references.
        name: &'a str,
        /// Offset of the alias from the start of the line's text.
        offset: usize,
    },
    /// A scalar,
    ///  a flow collection or other text with no key.
    Scalar,
}

/// One line split into dashes and content.
pub(crate) struct Entry<'a> {
    /// Columns of the sequence dashes at the start of the line.
    pub dashes: Vec<usize>,
    /// The anchor written after the dashes,
    /// when one is.
    pub anchor: Option<&'a str>,
    /// What follows the dashes.
    pub content: Content<'a>,
}

/// Characters that start a key form the walker does not read.
const ODD_KEY_START: &[u8] = b"\"'?*&!%@[{|>`";

/// What:
///  Find the colon that ends a plain key,
///  if the text is a `key: value` pair.
/// Why:
///  A colon only ends a key when a space or the end of the line follows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keyColon(text: string): number | undefined;
/// ```
fn key_colon(text: &str) -> Option<usize> {
    let bytes: &[u8] = text.as_bytes();
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b':' && (index + 1 == bytes.len() || bytes[index + 1] == b' ') {
            return Some(index);
        }
    }
    return None;
}

/// What:
///  Split a line into its dashes and its key or scalar.
/// Why:
///  `- run: x` is a dash and a key whose column is after the dash,
///  and the column decides which mapping the key belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseEntry(line: Line): Entry;
/// ```
pub(crate) fn parse_entry<'a>(line: &Line<'a>) -> Entry<'a> {
    let mut dashes: Vec<usize> = Vec::new();
    let mut column: usize = line.indent;
    let mut rest: &'a str = line.text;
    // Bytes from the start of the line's text to the start of `rest`.
    let mut consumed: usize = 0;
    while rest == "-" || rest.starts_with("- ") {
        dashes.push(column);
        let after: &str = &rest[1..];
        let trimmed: &'a str = after.trim_start_matches(' ');
        let step: usize = 1 + (after.len() - trimmed.len());
        column += step;
        consumed += step;
        rest = trimmed;
    }
    let mut anchor: Option<&'a str> = None;
    if !dashes.is_empty()
        && let Some((name, remainder, taken)) = anchor_property(rest)
    {
        anchor = Some(name);
        column += taken;
        consumed += taken;
        rest = remainder;
    }
    if rest.is_empty() || rest.starts_with('#') {
        return Entry {
            dashes,
            anchor,
            content: Content::Nothing,
        };
    }
    let Some(colon) = key_colon(rest) else {
        let visible: &str = without_comment(rest);
        if let Some(name) = alias_token(visible) {
            return Entry {
                dashes,
                anchor,
                content: Content::Alias {
                    name,
                    offset: consumed,
                },
            };
        }
        return Entry {
            dashes,
            anchor,
            content: Content::Scalar,
        };
    };
    let name: &str = rest[..colon].trim_end();
    let first: u8 = name.as_bytes().first().copied().unwrap_or(b' ');
    if name == "<<" {
        return Entry {
            dashes,
            anchor,
            content: Content::MergeKey {
                column,
                offset: consumed,
            },
        };
    }
    if ODD_KEY_START.contains(&first) {
        return Entry {
            dashes,
            anchor,
            content: Content::OddKey {
                column,
            },
        };
    }
    let after: &str = &rest[colon + 1..];
    let value: &'a str = after.trim_start_matches(' ');
    let value_offset: usize = consumed + colon + 1 + (after.len() - value.len());
    return Entry {
        dashes,
        anchor,
        content: Content::Key {
            name,
            column,
            value: value.trim_end(),
            value_offset,
        },
    };
}

/// What:
///  Read a leading `&name` node property and the value after it.
/// Why:
///  An anchor after a key or list item labels the node that follows,
///  and the walker needs the value text and its host offset without that token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anchorProperty(value: string): [name: string, rest: string, consumed: number] | undefined;
/// ```
pub(crate) fn anchor_property(value: &str) -> Option<(&str, &str, usize)> {
    let bytes: &[u8] = value.as_bytes();
    if bytes.first().copied() != Some(b'&') {
        return None;
    }
    let mut end: usize = 1;
    while end < bytes.len() && !bytes[end].is_ascii_whitespace() {
        end += 1;
    }
    if end == 1 {
        return None;
    }
    let name: &str = &value[1..end];
    let rest: &str = value[end..].trim_start_matches(' ');
    let consumed: usize = value.len() - rest.len();
    return Some((name, rest, consumed));
}

/// What:
///  Read a value that is only an alias `*name`.
/// Why:
///  A partial or quoted star is not an alias,
///  and every alias is resolved by the walker against the anchors it has seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aliasToken(visible: string): string | undefined;
/// ```
pub(crate) fn alias_token(visible: &str) -> Option<&str> {
    let name: &str = visible.strip_prefix('*')?;
    if name.is_empty() {
        return None;
    }
    for byte in name.bytes() {
        if byte.is_ascii_whitespace() {
            return None;
        }
    }
    return Some(name);
}

/// What:
///  Remove a trailing ` # comment` from a value,
///  leaving quoted text alone.
/// Why:
///  A `#` starts a comment only after whitespace and outside quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutComment(value: string): string;
/// ```
pub(crate) fn without_comment(value: &str) -> &str {
    let bytes: &[u8] = value.as_bytes();
    let mut quote: u8 = 0;
    for (index, byte) in bytes.iter().enumerate() {
        if quote != 0 {
            if *byte == quote {
                quote = 0;
            }
        } else if *byte == b'"' || *byte == b'\'' {
            quote = *byte;
        } else if *byte == b'#' && (index == 0 || bytes[index - 1] == b' ') {
            return value[..index].trim_end();
        }
    }
    return value.trim_end();
}

/// Line reading controls stay outside release artifacts.
#[cfg(test)]
#[path = "workflow_lines_tests.rs"]
mod tests;
