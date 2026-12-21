//! What:
//! Parses and expands the `with` template of a rewrite:
//! `$1`,
//! `${name}`,
//! `${1}`,
//! `${len:name}` and `$$`.
//! Why:
//! Naming a group the replace pattern does not hold is a mistake in the rule,
//! `$$` must stay one plain dollar sign,
//! and `${len:name}` writes how many characters the group matched.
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
    /// A group of the pattern,
    /// by name or number,
    /// whose matched length in characters goes here as decimal digits.
    GroupLength(
        /// The capture group name or number whose length goes here.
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
    // What:
    // `as_bytes` shows the same text as bytes.
    // Why:
    // `$` and the brackets are single bytes,
    // so they can be found by looking at one byte at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new TextEncoder().encode(template);
    // ```
    let bytes: &[u8] = template.as_bytes();
    let mut parts: Vec<TemplatePart> = Vec::new();
    // Plain text is collected here until a group or the end comes.
    let mut literal: String = String::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        // Everything but `$` stands for itself,
        // and one character can be longer than a byte.
        if bytes[index] != b'$' {
            let character: char = template[index..].chars().next().unwrap_or('\u{fffd}');
            literal.push(character);
            index += character.len_utf8();
            continue;
        }
        // A `$` at the very end names nothing,
        // so it is kept as it is.
        if index + 1 >= bytes.len() {
            literal.push('$');
            index += 1;
            continue;
        }
        let next: u8 = bytes[index + 1];
        // `$$` is how a plain `$` is written in front of something that looks like a group.
        if next == b'$' {
            literal.push('$');
            index += 2;
            continue;
        }
        // `${name}` says where the name ends,
        // which is needed when a letter follows.
        if next == b'{' {
            // What:
            // `let ... else` takes the position out when there is one,
            // and runs the block when there is none.
            // Why:
            // Guessing where the name was meant to end could put the wrong text into a command.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const closeOffset = template.indexOf('}', index + 2);
            // if (closeOffset === -1) throw new Error('template has an unclosed ${');
            // ```
            let Some(close_offset) = template[index + 2..].find('}') else {
                return Err(String::from("template has an unclosed ${"));
            };
            let close: usize = index + 2 + close_offset;
            let name: &str = &template[index + 2..close];
            if name.is_empty() {
                return Err(String::from("template has an empty ${}"));
            }
            // The text in front of the group has to come before it in the list.
            flush_literal(&mut literal, &mut parts);
            // What:
            // `strip_prefix` gives the rest of the text without its first part,
            // or `None` when it does not start with that part.
            // Why:
            // `len:` at the start of a braced name asks for a group's length,
            // while every other braced name asks for the group's matched text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const lengthGroup = name.startsWith('len:') ? name.slice(4) : undefined;
            // ```
            if let Some(length_group) = name.strip_prefix("len:") {
                // What:
                // `.to_string()` allocates an owned `String` copied from the borrowed slice.
                // Its sibling `&str` is the borrowed slice itself.
                // Why:
                // The part outlives the template text it was read from.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // parts.push({ groupLength: lengthGroup });
                // ```
                parts.push(TemplatePart::GroupLength(length_group.to_string()));
            } else {
                // `.to_string()` copies this borrowed name for the same reason as above.
                parts.push(TemplatePart::Group(name.to_string()));
            }
            index = close + 1;
            continue;
        }
        // Without brackets the name goes on as long as letters,
        // digits and `_` follow.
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
        // What:
        // `std::mem::take` takes the text out and leaves an empty one in its place.
        // Why:
        // The collecting goes on with the same variable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts.push({ literal });
        // literal = '';
        // ```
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
    // A name of only digits is the number of a group.
    if name.bytes().all(|byte| return byte.is_ascii_digit()) {
        // What:
        // `parse` reads the number,
        // `ok` turns a failure into `None`,
        // and the `?` ends the function with it.
        // Why:
        // A number can be too long to be one,
        // as in `$99999999999999999999`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const number = Number(name);
        // ```
        let number: usize = name.parse().ok()?;
        // Group `0` is the whole match,
        // so the count is one more than the brackets in the pattern.
        if number < regex.captures_len() {
            return Some(number);
        }
        return None;
    }
    // Most groups have no name,
    // and the library lists those as `None`.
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
        // What:
        // `match` picks the literal, group, or length piece and gives its group name if it has one.
        // Why:
        // Plain text cannot be wrong,
        // while both group forms must name a group the pattern holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = part.literal !== undefined ? undefined : part.group ?? part.groupLength;
        // if (name === undefined) continue;
        // ```
        let name: &str = match &part {
            TemplatePart::Literal(_) => continue,
            TemplatePart::Group(group_name) => group_name,
            TemplatePart::GroupLength(group_name) => group_name,
        };
        if resolve_group(name, regex).is_none() {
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
/// as a shell expansion would,
/// while its length expands to `0`.
pub fn expand_template(
    template: &str,
    regex: &Regex,
    captures: &Captures<'_>,
) -> Result<String, String> {
    let parts: Vec<TemplatePart> = parse_template(template)?;
    let mut out: String = String::new();
    for part in parts {
        // The parts are put together in the order they were written.
        match part {
            TemplatePart::Literal(text) => out.push_str(&text),
            TemplatePart::Group(name) => {
                let Some(index) = resolve_group(&name, regex) else {
                    return Err(format!(
                        "capture group \"{name}\" does not exist in the replace pattern"
                    ));
                };
                // A group that took no part in this match adds nothing,
                // as in `(a)|(b)`.
                if let Some(matched) = captures.get(index) {
                    out.push_str(matched.as_str());
                }
            }
            TemplatePart::GroupLength(name) => {
                let Some(index) = resolve_group(&name, regex) else {
                    return Err(format!(
                        "capture group \"{name}\" does not exist in the replace pattern"
                    ));
                };
                // What:
                // `captures.get(index)` is the matched text or `None` when the group took no part,
                // and `chars().count()` counts whole Unicode characters rather than bytes.
                // Why:
                // `${len:name}` writes how many characters the pattern's `.` counted,
                // and a group that took no part writes `0`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const length = captures[index] === undefined ? 0 : [...captures[index]].length;
                // ```
                let length: usize = match captures.get(index) {
                    Some(matched) => matched.as_str().chars().count(),
                    // What:
                    // `None` is the other case of the `match` from `Some(...)` above.
                    // Why:
                    // An optional group that did not match still writes a decimal count,
                    // which is `0`.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // 0
                    // ```
                    None => 0,
                };
                // `.to_string()` turns the count into decimal digits for the output text.
                let digits: String = length.to_string();
                out.push_str(&digits);
            }
        }
    }
    return Ok(out);
}
