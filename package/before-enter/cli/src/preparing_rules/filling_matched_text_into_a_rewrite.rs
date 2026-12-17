//! What:
//! Parses and expands the `with` template of a rewrite:
//! `$1`,
//! `${name}`,
//! `${1}` and `$$`.
//! Why:
//! Naming a group the replace pattern does not hold is a mistake in the rule,
//! and `$$` must stay one plain dollar sign.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function validateTemplate(template: string, regex: RegExp): void;
//! function expandTemplate(template: string, regex: RegExp, captures: RegExpMatchArray): string;
//! ```

/// Import what one match caught.
/// What:
/// `Captures` holds the text of every group of a pattern for a single match,
/// by number and by name.
/// A group that took no part in the match is `None`.
/// Why:
/// The text of a group is looked up here and put where the rewrite names the group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const captures: RegExpExecArray | null = pattern.exec(text);
/// ```
use regex::Captures;

/// Import the pattern matching.
/// What:
/// `regex` is the usual pattern library for Rust,
/// kept by the Rust project itself.
/// It leaves out look-around and backreferences on purpose,
/// and in exchange no pattern can make it run away:
/// the time grows evenly with the length of the text.
/// `Regex` is one compiled pattern.
/// Why:
/// The pattern knows which groups it has,
/// so a wrong name is found before any line is typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const pattern = new RegExp('^npm', 'u');
/// ```
use regex::Regex;

/// What:
/// One piece of a rewrite template:
/// literal text or a reference to a capture group.
/// Why:
/// Validation and expansion walk the same token list,
/// so they cannot disagree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TemplatePart {
    /// Text to put in as it is.
    Literal(
        /// The literal text.
        String,
    ),
    /// A group of the pattern,
    /// by name or number,
    /// whose text goes here.
    Group(
        /// The capture group name or number.
        String,
    ),
}

/// What:
/// Splits a template into literal and group-reference pieces.
/// Why:
/// `$` before a letter,
/// digit or underscore reads the whole name;
/// `$$` is a literal dollar sign and `${...}` ends at the closing brace.
pub fn parse_template(template: &str) -> Result<Vec<TemplatePart>, String> {
    let bytes: &[u8] = template.as_bytes();
    let mut parts: Vec<TemplatePart> = Vec::new();
    let mut literal: String = String::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index] != b'$' {
            let character: char = template[index..].chars().next().unwrap_or('\u{fffd}');
            literal.push(character);
            index += character.len_utf8();
            continue;
        }
        if index + 1 >= bytes.len() {
            literal.push('$');
            index += 1;
            continue;
        }
        let next: u8 = bytes[index + 1];
        if next == b'$' {
            literal.push('$');
            index += 2;
            continue;
        }
        if next == b'{' {
            let Some(close_offset) = template[index + 2..].find('}') else {
                return Err(String::from("template has an unclosed ${"));
            };
            let close: usize = index + 2 + close_offset;
            let name: &str = &template[index + 2..close];
            if name.is_empty() {
                return Err(String::from("template has an empty ${}"));
            }
            flush_literal(&mut literal, &mut parts);
            parts.push(TemplatePart::Group(name.to_string()));
            index = close + 1;
            continue;
        }
        if next.is_ascii_alphanumeric() || next == b'_' {
            let start: usize = index + 1;
            let mut end: usize = start;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
                end += 1;
            }
            flush_literal(&mut literal, &mut parts);
            parts.push(TemplatePart::Group(template[start..end].to_string()));
            index = end;
            continue;
        }
        literal.push('$');
        index += 1;
    }
    flush_literal(&mut literal, &mut parts);
    return Ok(parts);
}

/// What:
/// Moves a pending literal into the part list when there is one.
/// Why:
/// Group references split the literals around them.
fn flush_literal(
    literal: &mut String,
    parts: &mut Vec<TemplatePart>,
) {
    if !literal.is_empty() {
        parts.push(TemplatePart::Literal(std::mem::take(literal)));
    }
}

/// What:
/// Resolves one group reference against a compiled pattern.
/// Why:
/// Both validation and expansion need the same numeric-or-named lookup.
fn resolve_group(
    name: &str,
    regex: &Regex,
) -> Option<usize> {
    if name.bytes().all(|byte| return byte.is_ascii_digit()) {
        let number: usize = name.parse().ok()?;
        if number < regex.captures_len() {
            return Some(number);
        }
        return None;
    }
    for (index, capture_name) in regex.capture_names().enumerate() {
        if capture_name == Some(name) {
            return Some(index);
        }
    }
    return None;
}

/// What:
/// Checks that every group a template names exists in the replace pattern.
/// Why:
/// The design calls naming a group that does not exist an error in the rule.
pub fn validate_template(
    template: &str,
    regex: &Regex,
) -> Result<(), String> {
    let parts: Vec<TemplatePart> = parse_template(template)?;
    for part in parts {
        let TemplatePart::Group(name) = part else {
            continue;
        };
        if resolve_group(&name, regex).is_none() {
            return Err(format!(
                "capture group \"{name}\" does not exist in the replace pattern"
            ));
        }
    }
    return Ok(());
}

/// What:
/// Appends one match's replacement text with its captured groups filled in.
/// Why:
/// An optional group that did not take part expands to the empty string,
/// as a shell expansion would.
pub fn expand_template(
    template: &str,
    regex: &Regex,
    captures: &Captures<'_>,
) -> Result<String, String> {
    let parts: Vec<TemplatePart> = parse_template(template)?;
    let mut out: String = String::new();
    for part in parts {
        match part {
            TemplatePart::Literal(text) => out.push_str(&text),
            TemplatePart::Group(name) => {
                let Some(index) = resolve_group(&name, regex) else {
                    return Err(format!(
                        "capture group \"{name}\" does not exist in the replace pattern"
                    ));
                };
                if let Some(matched) = captures.get(index) {
                    out.push_str(matched.as_str());
                }
            }
        }
    }
    return Ok(out);
}
