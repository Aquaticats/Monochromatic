//! Places a standard tag in a section of the D188 list and gives its value as text.

/// Import the map from a normalized raw tag name to its table row.
///
/// What:
///     `HashMap` is a hash table from a borrowed string slice to a row reference.
///     Its sibling `BTreeMap` keeps keys sorted.
/// Why:
///     Tag files can hold hundreds of unknown names;
///     one hash lookup rejects an unknown name without walking every row's alias list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<string, TagRow>()`.
/// ```
use std::collections::HashMap;

/// Import the shared reference-counted text owner.
///
/// What:
///     `Arc<String>` is a reference-counted shared pointer to an owned string.
///     Its siblings are `Rc<String>` and plain `String`.
/// Why:
///     Parsed text values are cloned into records and rows without copying,
///     and the rows may cross threads where `Rc` cannot go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TypeScript strings are shared by reference already.
/// ```
use std::sync::Arc;

/// Import the once-only cell that holds the built raw-name index.
///
/// What:
///     `OnceLock<T>` stores one value on first access and hands out a shared reference afterwards.
///     Its sibling is `Mutex<T>`.
/// Why:
///     Building the raw-name hash table once per process avoids rebuilding it for
///     every file while keeping lookups lock-free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const cache: { value?: Map<string, TagRow> } = {};
/// ```
use std::sync::OnceLock;

/// Import the shared tag,
/// table-row and value types.
///
/// What:
///     `ContentAdvisory`,
///     `StandardTag`,
///     `TagRow`,
///     `TagValue` and `ValueKind` are the kinds and value-shape declarations the table uses.
///     `Part` and `Section` are re-exported below for tag gathering.
/// Why:
///     This file turns one parsed tag into the row File details shows;
///     the table file owns the row data,
///     so both read the same types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ContentAdvisory, Part, Section, StandardTag, TagValue, ValueKind } from './tag_values.ts';
/// ```
use crate::tag_values::{
    ContentAdvisory,
    StandardTag,
    TagRow,
    TagValue,
    ValueKind,
};

/// Import the one standard tag table.
///
/// What:
///     `TAG_ROWS` is the sorted array of every standard tag row.
/// Why:
///     Every lookup and every finished row read the same table,
///     so a kind cannot drift between its words,
///     its group and its value rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TAG_ROWS } from './standard_tag_table.ts';
/// ```
use crate::standard_tag_table::TAG_ROWS;

/// Re-export the part type for tag gathering and pair rows.
///
/// What:
///     `Part` says how a value joins its pair,
///     date,
///     or plain row.
/// Why:
///     Tag gathering and pair rows match on it,
///     so they need the same type the table rows carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { Part } from './tag_values.ts';
/// ```
pub(crate) use crate::tag_values::Part;
/// Re-export the section type for tag gathering.
///
/// What:
///     `Section` names the group where a row appears.
/// Why:
///     Tag gathering and pair rows import it from this module;
///     re-exporting keeps their paths stable while the type lives with the table types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { Section } from './tag_values.ts';
/// ```
pub(crate) use crate::tag_values::Section;

/// One standard tag placed in a section with its finished text.
#[derive(Clone, Debug)]
pub(crate) struct StandardEntry {
    /// Which group of the list holds it.
    pub(crate) section: Section,
    /// Its plain English label.
    pub(crate) label: &'static str,
    /// Its value as shown.
    pub(crate) value: String,
    /// Whether the text stands below its label over the whole width.
    pub(crate) stands_below: bool,
    /// How its value joins its row with other values of the same tag.
    pub(crate) part: Part,
}

/// Writes a parts-per-million rating as an app percentage.
pub(crate) fn rating_text(ppm: u32) -> String {
    let percent = f64::from(ppm) / 10_000.0;
    if percent.fract() == 0.0 {
        return format!("{percent:.0}%");
    }
    return format!("{percent:.1}%");
}

/// Writes a true or false value as Yes or No.
pub(crate) fn yes_no(value: bool) -> String {
    if value {
        return "Yes".to_string();
    }
    return "No".to_string();
}

/// Writes a content advisory in plain English.
pub(crate) fn content_advisory_text(advisory: &ContentAdvisory) -> String {
    return match advisory {
        ContentAdvisory::None => "None".to_string(),
        ContentAdvisory::Explicit => "Explicit".to_string(),
        ContentAdvisory::Censored => "Censored".to_string(),
    };
}

/// The one index from a normalized raw tag name to its table row.
static RAW_INDEX: OnceLock<HashMap<&'static str, &'static TagRow>> = OnceLock::new();

/// Builds the raw-name hash table from every row's alias list.
///
/// What:
///     `RAW_INDEX` starts empty;
///     this fills it from all rows once.
/// Why:
///     The table is the only place raw names live,
///     so the index needs no second hand-kept list to fall out of date.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildRawIndex(): Map<string, TagRow> {
///   const index = new Map<string, TagRow>();
///   for (const row of TAG_ROWS) for (const alias of row.aliases) index.set(alias, row);
///   return index;
/// }
/// ```
fn build_raw_index() -> HashMap<&'static str, &'static TagRow> {
    let mut index: HashMap<&'static str, &'static TagRow> = HashMap::new();
    let mut row_index: usize = 0;
    while row_index < TAG_ROWS.len() {
        let row = &TAG_ROWS[row_index];
        let mut alias_index: usize = 0;
        while alias_index < row.aliases.len() {
            index.insert(row.aliases[alias_index], row);
            alias_index += 1;
        }
        row_index += 1;
    }
    return index;
}

/// Looks up one row of the standard tag table by its fixed kind name.
///
/// What:
///     `row_named` binary-searches the sorted table for `name` and returns the row.
/// Why:
///     Readers and tests name kinds as text,
///     so one lookup finds words,
///     group,
///     pair role and value rule together.
/// Gotcha:
///     The table must stay sorted by `name`;
///     an unsorted row is unreachable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowNamed(name: string): TagRow {
///   const row = TAG_ROWS.find((candidate) => candidate.name === name);
///   if (!row) throw new Error(`unknown standard tag kind ${name}`);
///   return row;
/// }
/// ```
pub(crate) fn row_named(name: &str) -> &'static TagRow {
    let mut low: usize = 0;
    let mut high: usize = TAG_ROWS.len();
    while low < high {
        let middle = (low + high) / 2;
        let row = &TAG_ROWS[middle];
        match row.name.cmp(name) {
            std::cmp::Ordering::Less => low = middle + 1,
            std::cmp::Ordering::Greater => high = middle,
            std::cmp::Ordering::Equal => return row,
        }
    }
    panic!("unknown standard tag kind {name}");
}

/// Splits a paired tag value into its number and optional total.
///
/// What:
///     `split_pair` divides text at its first `/`,
///     trimming both halves.
/// Why:
///     Track and disc tags commonly say `4/12`,
///     and File details shows that as `4 of 12` from two typed values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitPair(value: string): [string, string | undefined] {
///   const at = value.indexOf('/');
///   if (at < 0) return [value.trim(), undefined];
///   return [value.slice(0, at).trim(), value.slice(at + 1).trim()];
/// }
/// ```
fn split_pair(value: &str) -> (&str, Option<&str>) {
    return match value.split_once('/') {
        Some((number, total)) => (number.trim(), Some(total.trim())),
        None => (value.trim(), None),
    };
}

/// Reads one raw text into the typed value its table row expects.
///
/// What:
///     `parse_value` applies the row's value rule:
///     text,
///     trimmed number of the row's width,
///     rating from whole percent scaled by ten thousand,
///     yes or no word,
///     or advisory number.
/// Why:
///     The table says how each kind's value is read,
///     so readers share one parser
///     and malformed values still fall to Other tags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseValue(kind: ValueKind, raw: string): TagValue | undefined {
///   const trimmed = raw.trim();
///   // switch on kind: parse number, flag, advisory or rating; return undefined on bad text
/// }
/// ```
fn parse_value(
    kind: ValueKind,
    raw: &str,
) -> Option<TagValue> {
    let trimmed = raw.trim();
    let value = match kind {
        ValueKind::Text | ValueKind::Prose => TagValue::Text(Arc::new(raw.to_owned())),
        ValueKind::Unsigned | ValueKind::Tempo => {
            let number = trimmed.parse::<u64>().ok()?;
            TagValue::Number(number)
        }
        ValueKind::Small => {
            let number = trimmed.parse::<u8>().ok()?;
            TagValue::Number(u64::from(number))
        }
        ValueKind::Year => {
            let number = trimmed.parse::<u16>().ok()?;
            TagValue::Number(u64::from(number))
        }
        ValueKind::Rating => {
            let percent = trimmed.parse::<u32>().ok()?;
            if percent > 100 {
                return None;
            }
            TagValue::Rating(percent * 10_000)
        }
        ValueKind::Flag => TagValue::YesNo(match trimmed {
            "true" | "yes" | "1" | "True" => true,
            "false" | "no" | "0" | "False" => false,
            _ => return None,
        }),
        ValueKind::Advisory => TagValue::Advisory(match trimmed {
            "0" => ContentAdvisory::None,
            "1" | "4" => ContentAdvisory::Explicit,
            "2" => ContentAdvisory::Censored,
            _ => return None,
        }),
    };
    return Some(value);
}

/// Builds the standard tags one normalized raw key and text mean.
///
/// What:
///     `standard_tags_for_key` finds the key's row,
///     splits track and disc pairs into number and total rows,
///     and parses the rest by the row's value rule.
/// Why:
///     Readers hand raw keys and text here,
///     so one function turns every spelling of a kind into the same typed tags the table describes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standardTagsForKey(key: string, value: string): StandardTag[] {
///   const row = rawIndex().get(key);
///   if (!row) return [];
///   // paired keys split into number and total; others parse one value
/// }
/// ```
pub(crate) fn standard_tags_for_key(
    key: &str,
    value: &str,
) -> Vec<StandardTag> {
    let Some(row) = RAW_INDEX.get_or_init(build_raw_index).get(key).copied() else {
        return Vec::new();
    };
    if row.part == Part::TrackNumber || row.part == Part::DiscNumber {
        let total_row = if row.part == Part::TrackNumber {
            row_named("TrackTotal")
        } else {
            row_named("DiscTotal")
        };
        let (number_text, total_text) = split_pair(value);
        let mut tags: Vec<StandardTag> = Vec::new();
        if let Ok(number) = number_text.parse::<u64>() {
            tags.push(StandardTag {
                row,
                value: TagValue::Number(number),
            });
        }
        if let Some(total_part) = total_text
            && let Ok(total) = total_part.parse::<u64>()
        {
            tags.push(StandardTag {
                row: total_row,
                value: TagValue::Number(total),
            });
        }
        return tags;
    }
    let Some(parsed_value) = parse_value(row.value_kind, value) else {
        return Vec::new();
    };
    return vec![StandardTag {
        row,
        value: parsed_value,
    }];
}

/// Builds one standard tag from its kind name and typed value for tests.
#[cfg(test)]
impl StandardTag {
    /// Builds a text tag of one kind.
    pub(crate) fn text(
        name: &str,
        text: &str,
    ) -> StandardTag {
        return StandardTag {
            row: row_named(name),
            value: TagValue::Text(Arc::new(text.to_owned())),
        };
    }

    /// Builds a whole-number tag of one kind.
    pub(crate) fn number(
        name: &str,
        number: u64,
    ) -> StandardTag {
        return StandardTag {
            row: row_named(name),
            value: TagValue::Number(number),
        };
    }

    /// Builds a rating tag of one kind from parts per million.
    pub(crate) fn rating(
        name: &str,
        ppm: u32,
    ) -> StandardTag {
        return StandardTag {
            row: row_named(name),
            value: TagValue::Rating(ppm),
        };
    }
}

/// Renders one standard tag's typed value by its table rule.
///
/// What:
///     `display_text` turns the typed value into the text File details shows.
/// Why:
///     Numbers,
///     ratings,
///     flags and advisories share the table's one formatting rule instead of each group table repeating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function displayText(tag: StandardTag): string {
///   switch (tag.value.kind) { case "text": return tag.value.text; ... }
/// }
/// ```
fn display_text(standard: &StandardTag) -> String {
    return match &standard.value {
        TagValue::Text(text) => text.to_string(),
        TagValue::Number(number) => {
            if standard.row.value_kind == ValueKind::Tempo {
                format!("{number} BPM")
            } else {
                number.to_string()
            }
        }
        TagValue::Rating(ppm) => rating_text(*ppm),
        TagValue::YesNo(value) => yes_no(*value),
        TagValue::Advisory(advisory) => content_advisory_text(advisory),
    };
}

/// Makes the finished row of one standard tag from the one table.
///
/// What:
///     `standard_tag_entry` pairs the tag's row with its rendered value.
/// Why:
///     Tag gathering calls this once per standard tag,
///     so a new kind needs no branch in any section lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standardTagEntry(tag: StandardTag): StandardEntry {
///   return {
///     section: tag.row.section,
///     label: tag.row.label,
///     value: displayText(tag),
///     standsBelow: tag.row.valueKind === ValueKind.Prose,
///     part: tag.row.part,
///   };
/// }
/// ```
pub(crate) fn standard_tag_entry(standard: &StandardTag) -> StandardEntry {
    let row = standard.row;
    return StandardEntry {
        section: row.section,
        label: row.label,
        value: display_text(standard),
        stands_below: row.value_kind == ValueKind::Prose,
        part: row.part,
    };
}
