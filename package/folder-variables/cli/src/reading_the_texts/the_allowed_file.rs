//! What:
//! Reads the person's allowed file into entries of whole-text patterns.
//! Why:
//! Every entry is three lists of regexes,
//! and a single text or an empty list is a mistake that stops every setting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type AllowedEntry = { index: number; names: Pattern[]; values: Pattern[]; folders: Pattern[] };
//! ```

/// Import the whole-text pattern and its kinds.
/// What:
/// `Pattern::read_permissive` reads a regex and keeps what a check warns about;
/// `Kind` says whether capital letters count and whether `~` stands for home.
/// Why:
/// Names and values are case-sensitive fields,
/// and folder patterns expand `~`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kind, Pattern } from '@monochromatic-dev/pattern-for-the-whole-text-core-rust';
/// ```
use monochromatic_pattern_for_the_whole_text::patterns_for_the_whole_text::{
    Kind,
    Pattern,
};

/// Import the placed tree and its kinds.
/// What:
/// `PlacedValue`,
/// `PlacedKind` and `PlacedEntry` are the parsed JSONC with lines.
/// Why:
/// Every mistake and warning names its line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type PlacedEntry, type PlacedKind, type PlacedValue } from './placed_jsonc';
/// ```
use crate::reading_the_texts::placed_jsonc::{
    PlacedKind,
    PlacedValue,
};

/// What:
/// One allowed entry after its patterns are read.
/// Why:
/// Matching checks one name,
/// one value and one folder of the same entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowedEntry = { index: number; names: Pattern[]; values: Pattern[]; folders: Pattern[] };
/// ```
#[derive(Clone, Debug)]
pub struct AllowedEntry {
    /// The entry's number in the file,
    /// counted from 1.
    pub index: usize,
    /// The name patterns of the entry.
    pub names: Vec<Pattern>,
    /// The value patterns of the entry.
    pub values: Vec<Pattern>,
    /// The folder patterns of the entry.
    pub folders: Vec<Pattern>,
}

/// What:
/// Everything reading the allowed file found.
/// Why:
/// Mistakes stop every setting,
/// while warnings only tell the person what a pattern allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckedAllowed = { entries: AllowedEntry[]; warnings: string[]; mistakes: string[] };
/// ```
#[derive(Clone, Debug, Default)]
pub struct CheckedAllowed {
    /// The entries when there is no mistake.
    pub entries: Vec<AllowedEntry>,
    /// Patterns that allow more than they seem.
    pub warnings: Vec<String>,
    /// Places where the file is not what it must be.
    pub mistakes: Vec<String>,
}

/// What:
/// One text item of a list field and the line it stands on.
/// Why:
/// The mistakes and warnings of a pattern name the item's line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FieldItem = { text: string; line: number };
/// ```
struct FieldItem {
    /// The text of the item.
    text: String,
    /// The line the item stands on.
    line: usize,
}

/// The form shown whenever a field is not a list of regexes.
const RIGHT_FORM: &str =
    "write an entry as { \"name\": [\"...\"], \"value\": [\"...\"], \"in\": [\"...\"] }";

/// What:
/// Reads the allowed tree into entries or mistakes.
/// Why:
/// Both the hook and doctor use the same check of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAllowed(tree: PlacedValue, home: string): CheckedAllowed
/// ```
pub fn read_allowed(
    tree: &PlacedValue,
    home: &str,
) -> CheckedAllowed {
    let mut checked: CheckedAllowed = CheckedAllowed::default();
    let PlacedKind::Record {
        entries: top_entries,
    } = &tree.kind
    else {
        checked.mistakes.push(format!(
            "line {}: the allowed file must be an object with \"allowed\": {RIGHT_FORM}",
            tree.line
        ));
        return checked;
    };
    let mut allowed_value: Option<&PlacedValue> = None;
    for entry in top_entries {
        if entry.key == "allowed" {
            if allowed_value.is_some() {
                checked.mistakes.push(format!(
                    "line {}: \"allowed\" is written more than once",
                    entry.key_line
                ));
            }
            allowed_value = Some(&entry.value);
        } else {
            checked.mistakes.push(format!(
                "line {}: unknown field \"{}\"",
                entry.key_line, entry.key
            ));
        }
    }
    let Some(found_allowed) = allowed_value else {
        checked.mistakes.push(format!(
            "line {}: the allowed file has no \"allowed\" list",
            tree.line
        ));
        return checked;
    };
    let PlacedKind::Array {
        elements: items,
    } = &found_allowed.kind
    else {
        checked.mistakes.push(format!(
            "line {}: \"allowed\" must be a list of entries: {RIGHT_FORM}",
            found_allowed.line
        ));
        return checked;
    };
    for (position, item) in items.iter().enumerate() {
        let index: usize = position + 1;
        let Some(entry) = read_entry(item, index, home, &mut checked) else {
            continue;
        };
        checked.entries.push(entry);
    }
    if !checked.mistakes.is_empty() {
        checked.entries.clear();
    }
    return checked;
}

/// What:
/// Reads one entry of the allowed list.
/// Why:
/// One wrong entry adds its mistakes and no entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readEntry(item: PlacedValue, index: number, home: string, checked: CheckedAllowed): AllowedEntry | undefined
/// ```
fn read_entry(
    item: &PlacedValue,
    index: usize,
    home: &str,
    checked: &mut CheckedAllowed,
) -> Option<AllowedEntry> {
    let PlacedKind::Record {
        entries: fields,
    } = &item.kind
    else {
        checked.mistakes.push(format!(
            "entry {index} line {}: each entry must be an object: {RIGHT_FORM}",
            item.line
        ));
        return None;
    };
    let mut names: Option<&PlacedValue> = None;
    let mut values: Option<&PlacedValue> = None;
    let mut folders: Option<&PlacedValue> = None;
    for field in fields {
        let slot: &mut Option<&PlacedValue> = match field.key.as_str() {
            "name" => &mut names,
            "value" => &mut values,
            "in" => &mut folders,
            _ => {
                checked.mistakes.push(format!(
                    "entry {index} line {}: unknown field \"{}\"; {RIGHT_FORM}",
                    field.key_line, field.key
                ));
                continue;
            }
        };
        if slot.is_some() {
            checked.mistakes.push(format!(
                "entry {index} line {}: \"{}\" is written more than once",
                field.key_line, field.key
            ));
            continue;
        }
        *slot = Some(&field.value);
    }
    let name_items = read_field(names, "name", index, item.line, checked)?;
    let value_items = read_field(values, "value", index, item.line, checked)?;
    let folder_items = read_field(folders, "in", index, item.line, checked)?;
    let name_patterns = read_patterns(
        &name_items,
        "name",
        index,
        home,
        Kind::Field,
        checked,
        false,
    );
    let value_patterns = read_patterns(
        &value_items,
        "value",
        index,
        home,
        Kind::Field,
        checked,
        true,
    );
    let folder_patterns = read_patterns(
        &folder_items,
        "in",
        index,
        home,
        Kind::Folder,
        checked,
        false,
    );
    if name_patterns.len() != name_items.len()
        || value_patterns.len() != value_items.len()
        || folder_patterns.len() != folder_items.len()
    {
        return None;
    }
    return Some(AllowedEntry {
        index,
        names: name_patterns,
        values: value_patterns,
        folders: folder_patterns,
    });
}

/// What:
/// Checks that a field is present and is a list of text.
/// Why:
/// A single text and an empty list both get a message that shows the right form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readField(value: PlacedValue | undefined, field: string, index: number, entryLine: number, checked: CheckedAllowed): FieldItem[] | undefined
/// ```
fn read_field(
    found_value: Option<&PlacedValue>,
    field: &str,
    index: usize,
    entry_line: usize,
    checked: &mut CheckedAllowed,
) -> Option<Vec<FieldItem>> {
    let Some(some_value) = found_value else {
        checked.mistakes.push(format!(
            "entry {index} line {entry_line}: it has no \"{field}\"; {RIGHT_FORM}"
        ));
        return None;
    };
    let PlacedKind::Array {
        elements: items,
    } = &some_value.kind
    else {
        checked.mistakes.push(format!(
            "entry {index} line {}: \"{field}\" must be a list of regexes, not one text; {RIGHT_FORM}",
            some_value.line
        ));
        return None;
    };
    if items.is_empty() {
        checked.mistakes.push(format!(
            "entry {index} line {}: \"{field}\" is an empty list; {RIGHT_FORM}",
            some_value.line
        ));
        return None;
    }
    let mut fields: Vec<FieldItem> = Vec::new();
    for (position, item) in items.iter().enumerate() {
        let PlacedKind::Text {
            text,
        } = &item.kind
        else {
            checked.mistakes.push(format!(
                "entry {index} line {}: item {} of \"{field}\" must be text; {RIGHT_FORM}",
                item.line,
                position + 1
            ));
            return None;
        };
        fields.push(FieldItem {
            text: text.clone(),
            line: item.line,
        });
    }
    return Some(fields);
}

/// What:
/// Turns the text items of one field into patterns.
/// Why:
/// An invalid regex and a broad pattern both name their line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPatterns(items: FieldItem[], field: string, index: number, home: string, kind: Kind, checked: CheckedAllowed, warnBroad: boolean): Pattern[]
/// ```
fn read_patterns(
    items: &[FieldItem],
    field: &str,
    index: usize,
    home: &str,
    kind: Kind,
    checked: &mut CheckedAllowed,
    warn_broad: bool,
) -> Vec<Pattern> {
    let mut patterns: Vec<Pattern> = Vec::new();
    for item in items {
        let text: &str = &item.text;
        let line: usize = item.line;
        let pattern: Pattern = match Pattern::read_permissive(text, kind, home) {
            Ok(pattern) => pattern,
            Err(problem) => {
                checked.mistakes.push(format!(
                    "allowed entry {index} line {line}: \"{field}\" pattern \"{text}\" is not a regex: {problem}"
                ));
                continue;
            }
        };
        if warn_broad && pattern.allows_any_text() {
            checked.warnings.push(format!(
                "allowed entry {index} line {line}: value pattern \"{text}\" fits every text"
            ));
        }
        if field != "in" && pattern.has_a_bare_dot() {
            checked.warnings.push(format!(
                "allowed entry {index} line {line}: {field} pattern \"{text}\" has a dot that matches any character; write [.] for a dot"
            ));
        }
        patterns.push(pattern);
    }
    return patterns;
}
