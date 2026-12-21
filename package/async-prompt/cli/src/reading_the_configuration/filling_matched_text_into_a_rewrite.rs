//! What:
//! Parses and expands the `with` template of a rewrite:
//! `$1`,
//! `${name}`,
//! `${1}`,
//! `${len:name}`,
//! `${len:1}` and `$$`.
//! Why:
//! Naming a group the replace pattern does not hold is a mistake in the configuration,
//! and `$$` must stay one plain dollar sign.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type TemplatePart =
//!   | { literal: string }
//!   | { group: string }
//!   | { lengthOfGroup: string };
//! type ResolvedTemplatePart =
//!   | { literal: string }
//!   | { group: number }
//!   | { lengthOfGroup: number };
//! function parseTemplate(template: string): TemplatePart[];
//! function resolveTemplateParts(template: string, regex: RegExp): ResolvedTemplatePart[];
//! function expandResolvedTemplate(parts: ResolvedTemplatePart[], captures: RegExpExecArray): string;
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
/// so a wrong name is found before the prompt is drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const pattern = new RegExp('^npm', 'u');
/// ```
use regex::Regex;

/// What:
/// One piece of a rewrite template:
/// literal text or a reference to a capture group by name or number.
/// Why:
/// Parsing and validation walk the same token list,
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
    /// What:
    /// A group of the pattern whose matched character count goes here.
    /// Why:
    /// The account mask shows how many characters the middle group hid.
    /// The token is written as `${len:name}` or `${len:1}`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { lengthOfGroup: string }
    /// ```
    GroupLength(
        /// The capture group name or number whose length is written.
        String,
    ),
}

/// What:
/// One piece of a template after every group name has become its number.
/// Why:
/// Expanding a match then never fails,
/// so a rewrite that was accepted always runs.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolvedTemplatePart {
    /// Text to put in as it is.
    Literal(
        /// The literal text.
        String,
    ),
    /// A group of the pattern,
    /// by the number the compiled pattern gives it.
    Group(
        /// The capture group's number.
        usize,
    ),
    /// What:
    /// A group of the pattern whose matched character count is written,
    /// named by the number the compiled pattern gives it.
    /// Why:
    /// Resolving every group reference before matching lets expansion never fail.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { lengthOfGroup: number }
    /// ```
    GroupLength(
        /// The capture group's number.
        usize,
    ),
}

/// What:
/// Splits a template into literal and group-reference pieces.
/// Why:
/// `$` before a letter,
/// digit or underscore reads the whole name;
/// `$$` is a literal dollar sign and `${...}` ends at the closing brace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTemplate(template: string): TemplatePart[]
/// ```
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
    // What:
    // `Vec::new()` makes an empty growable list of template pieces.
    // Its siblings are the borrowed slice `&[TemplatePart]` and the fixed array `[TemplatePart; N]`.
    // Why:
    // The number of pieces is known only while scanning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts: TemplatePart[] = [];
    // ```
    let mut parts: Vec<TemplatePart> = Vec::new();
    // Plain text is collected here until a group or the end comes.
    let mut literal: String = String::new();
    let mut index: usize = 0;
    // What:
    // `while` repeats while the byte at `index` is still inside the text.
    // Why:
    // Every piece is found by moving `index` from left to right once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (index < bytes.length) { /* ... */ }
    // ```
    while index < bytes.len() {
        // Everything but `$` stands for itself,
        // and one character can be longer than a byte.
        if bytes[index] != b'$' {
            // What:
            // `chars().next()` reads the next whole character,
            // and `unwrap_or('\u{fffd}')` substitutes a replacement character if the text ended.
            // Why:
            // Slicing by bytes could cut a character in half,
            // and the replacement character keeps the loop safe.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const character = template[index] ?? '\ufffd';
            // ```
            let character: char = template[index..].chars().next().unwrap_or('\u{fffd}');
            // What:
            // `.push(character)` adds one character to the owned text.
            // Why:
            // The literal piece grows by this character.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // literal += character;
            // ```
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
            // Guessing where the name was meant to end could put the wrong text into the prompt.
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
            // What:
            // `strip_prefix("len:")` takes the reserved prefix off the braced token,
            // or gives `None` when the token names a group directly.
            // Why:
            // `${len:name}` asks for a count while every other braced text names a group's text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const lengthGroup = name.startsWith('len:') ? name.slice(4) : undefined;
            // ```
            if let Some(length_name) = name.strip_prefix("len:") {
                if length_name.is_empty() {
                    return Err(String::from("template has an empty group name in ${len:}"));
                }
                // The text in front of the group has to come before it in the list.
                flush_literal(&mut literal, &mut parts);
                // What:
                // `.to_string()` copies the borrowed group name into an owned `String`.
                // Why:
                // The template can be dropped while the part stays in the list.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // parts.push({ lengthOfGroup: lengthName });
                // ```
                parts.push(TemplatePart::GroupLength(length_name.to_string()));
                index = close + 1;
                continue;
            }
            // The text in front of the group has to come before it in the list.
            flush_literal(&mut literal, &mut parts);
            // What:
            // `.to_string()` allocates a fresh owned `String` copied from the borrowed slice.
            // Why:
            // The template can be dropped while the part stays in the list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // parts.push({ group: name });
            // ```
            parts.push(TemplatePart::Group(name.to_string()));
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flushLiteral(literal: string, parts: TemplatePart[]): void
/// ```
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveGroup(name: string, regex: RegExp): number | undefined
/// ```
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
/// Parses a template and turns every group name into its number in the pattern.
/// Why:
/// A name the pattern does not hold is reported here,
/// and expanding each match afterwards cannot fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveTemplateParts(template: string, regex: RegExp): ResolvedTemplatePart[]
/// ```
pub fn resolve_template_parts(
    template: &str,
    regex: &Regex,
) -> Result<Vec<ResolvedTemplatePart>, String> {
    // What:
    // `?` passes a parse failure on to the caller.
    // Why:
    // An unclosed `${` is a mistake in the configuration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = parseTemplate(template);
    // ```
    let parts: Vec<TemplatePart> = parse_template(template)?;
    // What:
    // `Vec::new()` makes an empty growable list of resolved pieces.
    // Why:
    // Each parsed piece becomes one resolved piece.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved: ResolvedTemplatePart[] = [];
    // ```
    let mut resolved: Vec<ResolvedTemplatePart> = Vec::new();
    for part in parts {
        // What:
        // `match` picks the literal or group case of the piece.
        // Why:
        // Only a group needs looking up in the pattern.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof part === 'string') resolved.push({ literal: part });
        // else resolved.push({ group: resolveGroup(part.group, regex) });
        // ```
        match part {
            TemplatePart::Literal(text) => resolved.push(ResolvedTemplatePart::Literal(text)),
            TemplatePart::Group(name) => {
                // What:
                // `let ... else` returns early when the group is not in the pattern.
                // Why:
                // The mistake names the missing group and the template it is in.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const index = resolveGroup(name, regex);
                // if (index === undefined) throw new Error(`capture group "${name}" does not exist in the replace pattern`);
                // ```
                let Some(index) = resolve_group(&name, regex) else {
                    return Err(format!(
                        "capture group \"{name}\" does not exist in the replace pattern"
                    ));
                };
                resolved.push(ResolvedTemplatePart::Group(index));
            }
            TemplatePart::GroupLength(name) => {
                // What:
                // `let ... else` returns early when the pattern has no such group.
                // Why:
                // A length token naming a missing group is refused like any other missing group.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const index = resolveGroup(name, regex);
                // if (index === undefined) throw new Error(`capture group "${name}" does not exist in the replace pattern`);
                // ```
                let Some(index) = resolve_group(&name, regex) else {
                    return Err(format!(
                        "capture group \"{name}\" does not exist in the replace pattern"
                    ));
                };
                // What:
                // `GroupLength(index)` keeps the resolved group number for the length token.
                // Why:
                // Expansion reads the matched text by number without looking up names again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // resolved.push({ lengthOfGroup: index });
                // ```
                resolved.push(ResolvedTemplatePart::GroupLength(index));
            }
        }
    }
    return Ok(resolved);
}

/// What:
/// Fills one match's captured text into the resolved template.
/// Why:
/// An optional group that did not take part expands to the empty string,
/// as a shell expansion would,
/// and its length token writes `0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expandResolvedTemplate(parts: ResolvedTemplatePart[], captures: RegExpExecArray): string
/// ```
pub fn expand_resolved_template(
    parts: &[ResolvedTemplatePart],
    captures: &Captures<'_>,
) -> String {
    // What:
    // `String::new()` makes an empty growable text for the result.
    // Its sibling `&str` cannot grow as pieces are appended.
    // Why:
    // Every piece is appended to this one text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let out = '';
    // ```
    let mut out: String = String::new();
    for part in parts {
        // What:
        // `match` picks the literal or group case.
        // Why:
        // A literal is appended as it is and a group comes from the match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof part === 'string') out += part;
        // else out += captures[part.group] ?? '';
        // ```
        match part {
            ResolvedTemplatePart::Literal(text) => out.push_str(text),
            ResolvedTemplatePart::Group(index) => {
                // What:
                // `if let ... &&` appends only when this group took part in the match.
                // Why:
                // An optional group that did not match adds nothing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (captures[part.group] !== undefined) out += captures[part.group];
                // ```
                if let Some(matched) = captures.get(*index) {
                    out.push_str(matched.as_str());
                }
            }
            ResolvedTemplatePart::GroupLength(index) => {
                // What:
                // `captures.get(*index)` looks up the group by its resolved number.
                // Why:
                // A group that did not take part has no match to count.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const matched = captures[part.lengthOfGroup];
                // ```
                if let Some(matched) = captures.get(*index) {
                    // What:
                    // `.chars().count()` counts Unicode scalar values,
                    // the same units the pattern's `.` matches.
                    // Why:
                    // A multi-byte character must count as one character, not several bytes.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const length = [...matched].length;
                    // ```
                    let length: usize = matched.as_str().chars().count();
                    // What:
                    // `.to_string()` turns the number into decimal digits.
                    // Why:
                    // The template writes the count as text into the prompt.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // out += String(length);
                    // ```
                    let length_text: String = length.to_string();
                    out.push_str(&length_text);
                } else {
                    // What:
                    // `push('0')` writes the digit zero for a group that did not take part.
                    // Why:
                    // The token always writes a decimal count, and an absent group matched nothing.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // out += '0';
                    // ```
                    out.push('0');
                }
            }
        }
    }
    return out;
}
