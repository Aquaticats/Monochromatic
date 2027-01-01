//! What:
//!     Reads single values of a JSONC text,
//!     and says in which line a mistake is.
//! Why:
//!     A person who edits the settings by hand needs to know where to look.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Lines { ofTheNextKey(): number; ofTheNextValue(): number }
//! export const wholeNumber = ({ value, lines }: Args): number => ...;
//! ```

/// What:
///     The library of this repository for JSON with remarks:
///     `JsoncEntry` is a name with its value,
///     `JsoncKind` says what a value is,
///     and `JsoncSpans` has the place of every name and value.
/// Why:
///     It keeps the remarks a person wrote,
///     and the same program of the repository reads its other settings with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type JsoncEntry, type JsoncSpans, type JsoncValue } from '@monochromatic-dev/jsonc-edit-core-ts';
/// ```
use monochromatic_jsonc_edit::{
    JsoncEntry,
    JsoncKind,
    JsoncSpans,
    JsoncText,
    JsoncValue,
};
/// What:
///     `HashSet` holds each value once,
///     like a `Set`.
/// Why:
///     No name may be in a list twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<string>()`.
/// ```
use std::collections::HashSet;

/// A sentence about a mistake with the line it is in.
pub fn mistake(
    line: usize,
    text: &str,
) -> String {
    return format!("Line {line}: {text}");
}

/// What:
///     The lines of all names and values,
///     handed out one after the other.
/// Why:
///     The library lists them in the order of the text.
///     Whoever reads the text from its start to its end and asks for each one once gets the right line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Lines { #spans: JsoncSpans; #keys = 0; #values = 0 }
/// ```
pub struct Lines<'a> {
    /// The places.
    spans: &'a JsoncSpans,
    /// How many names were asked for.
    keys: usize,
    /// How many values were asked for.
    values: usize,
}

/// The methods of the lines.
impl<'a> Lines<'a> {
    /// Starts at the beginning of the text.
    pub fn of(spans: &'a JsoncSpans) -> Self {
        return Self {
            spans,
            keys: 0,
            values: 0,
        };
    }

    /// The line of the next name.
    pub fn of_the_next_key(&mut self) -> usize {
        self.keys += 1;
        return self.spans.keys[self.keys - 1].start.line;
    }

    /// The line of the next value.
    pub fn of_the_next_value(&mut self) -> usize {
        self.values += 1;
        return self.spans.values[self.values - 1].start.line;
    }
}

/// The letters of a text.
/// JSON can write half of a letter,
/// which is a mistake here.
pub fn letters(
    text: &JsoncText,
    line: usize,
) -> Result<String, String> {
    return match text.decoded() {
        Ok(decoded) => Ok(decoded.into_owned()),
        Err(_error) => Err(mistake(line, "This text has a letter that is not whole.")),
    };
}

/// The names and values inside of `{ }`.
pub fn entries_of<'a>(
    value: &'a JsoncValue,
    lines: &mut Lines,
) -> Result<&'a [JsoncEntry], String> {
    let line: usize = lines.of_the_next_value();
    return match value.entries() {
        Some(entries) => Ok(entries),
        None => Err(mistake(line, "This has to be in { }.")),
    };
}

/// What:
///     The next name inside of `{ }` with its line.
///     A name that was there before is a mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nextName = ({ entry, seen, lines }: Args): [string, number] => ...;
/// ```
pub fn next_name(
    entry: &JsoncEntry,
    seen: &mut HashSet<String>,
    lines: &mut Lines,
) -> Result<(String, usize), String> {
    let line: usize = lines.of_the_next_key();
    let name: String = letters(&entry.key.name, line)?;
    if !seen.insert(name.clone()) {
        return Err(mistake(line, &format!("\"{name}\" is there twice.")));
    }
    return Ok((name, line));
}

/// A whole number with its line.
pub fn whole_number(
    value: &JsoncValue,
    lines: &mut Lines,
) -> Result<(i64, usize), String> {
    let line: usize = lines.of_the_next_value();
    if let Some(number) = value.number()
        && let Ok(whole) = number.spelling().parse()
    {
        return Ok((whole, line));
    }
    return Err(mistake(line, "This has to be a whole number."));
}

/// `true` or `false`.
pub fn yes_or_no(
    value: &JsoncValue,
    lines: &mut Lines,
) -> Result<bool, String> {
    let line: usize = lines.of_the_next_value();
    if let JsoncKind::Boolean {
        value: is_so,
    } = &value.kind
    {
        return Ok(*is_so);
    }
    return Err(mistake(line, "This has to be true or false."));
}

/// A text with its line.
pub fn text_of(
    value: &JsoncValue,
    lines: &mut Lines,
) -> Result<(String, usize), String> {
    let line: usize = lines.of_the_next_value();
    return match value.text() {
        Some(text) => Ok((letters(text, line)?, line)),
        None => Err(mistake(line, "This has to be a text in \"\".")),
    };
}

/// What:
///     A list of names,
///     each with its line and each only once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesIn = ({ value, lines }: Args): [string, number][] => ...;
/// ```
pub fn names_in(
    value: &JsoncValue,
    lines: &mut Lines,
) -> Result<Vec<(String, usize)>, String> {
    let line_of_the_list: usize = lines.of_the_next_value();
    let Some(elements) = value.elements() else {
        return Err(mistake(line_of_the_list, "This has to be a list in [ ]."));
    };
    let mut seen: HashSet<String> = HashSet::new();
    let mut names: Vec<(String, usize)> = Vec::new();
    for element in elements {
        let (name, line) = text_of(element, lines)?;
        if !seen.insert(name.clone()) {
            return Err(mistake(line, &format!("\"{name}\" is in this list twice.")));
        }
        names.push((name, line));
    }
    return Ok(names);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "reading_jsonc_values_tests.rs"]
mod tests;
