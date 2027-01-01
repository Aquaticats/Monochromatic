//! Compile regex replacements once per configuration,
//! then expand them once per match.
//! `capture_names` checks the shared naming rules.
//! This module resolves the limited JavaScript-style lookups to indexes.
//! No template text is evaluated as code.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Which names a capture group may have.
mod capture_names;

/// Tells a group's name from every other text between `${` and `}`.
use capture_names::is_identifier;
/// Lets a program refuse a bad name in a pattern that has no replacement.
pub use capture_names::validate_capture_names;
/// `Regex` is the pattern a template belongs to,
/// and `Captures` is one match of it.
use regex::{
    Captures,
    Regex,
};
/// Finds the position of a group by its name while a template is compiled.
use std::collections::HashMap;
/// Writes a length into the text without a string of its own.
use std::fmt::Write;

/// The result of resolving a replacement against its pattern.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Template {
    /// The pieces of the replacement,
    /// in the order they are written.
    parts: Vec<Part>,
}

/// Both kinds of capture access resolve to the same position before matching.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Part {
    /// Text that is written as it stands.
    Literal(
        /// The text,
        /// with each `$$` already turned into one dollar sign.
        String,
    ),
    /// What a group matched.
    Text(
        /// The group's position in the pattern,
        /// where zero is the whole match.
        usize,
    ),
    /// How many UTF-16 code units a group matched.
    Length(
        /// The group's position in the pattern,
        /// where zero is the whole match.
        usize,
    ),
}

/// Say which spellings a template knows,
/// beside the one that was refused.
fn unsupported(input: &str) -> String {
    return format!(
        "unsupported rewrite template {input:?}. Use ${{name}} for captured text, ${{match[0]}} for the whole match, ${{match[1]}} for the first group, ${{name.length}} or ${{match[1].length}} for UTF-16 length, and $$ for a literal dollar sign."
    );
}

/// Accept only decimal indexes.
/// Signs,
/// leading zeroes,
/// expressions and nested lookups would need different interpretations in JavaScript.
fn resolve(
    expression: &str,
    names: &HashMap<&str, usize>,
    group_count: usize,
) -> Result<Part, String> {
    let base = expression.strip_suffix(".length").unwrap_or(expression);
    let number = base
        .strip_prefix("match[")
        .and_then(|text| return text.strip_suffix(']'));
    let (position, key) = if let Some(digits) = number {
        if digits.is_empty()
            || (digits.starts_with('0') && digits != "0")
            || !digits.bytes().all(|byte| return byte.is_ascii_digit())
        {
            return Err(unsupported(expression));
        }
        (
            digits
                .parse::<usize>()
                .ok()
                .filter(|&value| return value < group_count),
            digits,
        )
    } else if is_identifier(base) {
        (names.get(base).copied(), base)
    } else {
        return Err(unsupported(expression));
    };
    let Some(index) = position else {
        return Err(format!(
            "capture group {key:?} does not exist in the replace pattern"
        ));
    };
    if base == expression {
        return Ok(Part::Text(index));
    }
    return Ok(Part::Length(index));
}

/// Compiling happens once for a configuration,
/// expanding once for each match.
impl Template {
    /// Check names and references before any shell line or prompt value is changed.
    /// The only special prefixes are `$$` and `${`.
    /// Refuse old unbraced references
    /// so they cannot silently turn into shell variables or positional parameters.
    pub fn compile(
        source: &str,
        regex: &Regex,
    ) -> Result<Self, String> {
        validate_capture_names(regex)?;
        let names: HashMap<_, _> = regex
            .capture_names()
            .enumerate()
            .filter_map(|(index, name)| return name.map(|key| return (key, index)))
            .collect();
        let mut parts = Vec::new();
        let mut literal = String::new();
        let mut rest = source;
        while let Some((prefix, after_dollar)) = rest.split_once('$') {
            literal.push_str(prefix);
            if let Some(remaining) = after_dollar.strip_prefix('$') {
                literal.push('$');
                rest = remaining;
                continue;
            }
            let Some(open) = after_dollar.strip_prefix('{') else {
                if after_dollar.starts_with(|c: char| return c.is_alphanumeric() || c == '_') {
                    return Err(unsupported(source));
                }
                literal.push('$');
                rest = after_dollar;
                continue;
            };
            let Some((expression, remaining)) = open.split_once('}') else {
                return Err(String::from("template has an unclosed ${"));
            };
            if expression.is_empty() {
                return Err(String::from("template has an empty ${}"));
            }
            if !literal.is_empty() {
                parts.push(Part::Literal(std::mem::take(&mut literal)));
            }
            parts.push(resolve(expression, &names, regex.captures_len())?);
            rest = remaining;
        }
        literal.push_str(rest);
        if !literal.is_empty() {
            parts.push(Part::Literal(literal));
        }
        return Ok(Self {
            parts,
        });
    }

    /// Expand a match from the pattern used to compile this template.
    /// An optional group that did not match contributes empty text or zero.
    /// Captured text is copied verbatim and never interpreted as another template.
    pub fn expand(
        &self,
        captures: &Captures<'_>,
    ) -> String {
        let mut output = String::new();
        for part in &self.parts {
            match part {
                Part::Literal(text) => output.push_str(text),
                Part::Text(index) => {
                    if let Some(group) = captures.get(*index) {
                        output.push_str(group.as_str());
                    }
                }
                Part::Length(index) => {
                    let length = captures
                        .get(*index)
                        .map_or(0, |group| return group.as_str().encode_utf16().count());
                    write!(output, "{length}").expect("writing to a String cannot fail");
                }
            }
        }
        return output;
    }
}
