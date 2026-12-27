//! What:
//!     Writes the settings into the text of the settings file.
//! Why:
//!     A person can write remarks into the file,
//!     so a change goes into the text that is there and never makes a new one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const settingsText = ({ settings, old }: Args): string => ...;
//! ```

/// The names of all settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as keys from './keys_of_the_settings_file.ts';
/// ```
use crate::keys_of_the_settings_file as keys;
/// What is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSettings, type Settings } from './settings.ts';
/// ```
use crate::settings::{
    Settings,
    read_settings,
};
/// What was changed about one graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type GraphChanges } from './what_was_changed.ts';
/// ```
use crate::what_was_changed::GraphChanges;
/// What:
///     The library of this repository for JSON with remarks.
///     A remark belongs to a name or to a value,
///     so it goes and moves with that.
///     `emit_jsonc_value` writes everything with one value in each line.
/// Why:
///     Values can be taken out,
///     put in and moved here without looking after remarks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { emitJsoncValue, parseJsonc } from '@monochromatic-dev/jsonc-edit-core-ts';
/// ```
use monochromatic_jsonc_edit::{
    JsoncComment,
    JsoncCommentKind,
    JsoncEntry,
    JsoncKey,
    JsoncValue,
    emit_jsonc_value,
    parse_jsonc,
};
/// What:
///     `HashMap` finds a value by its key,
///     like a `Map`.
/// Why:
///     Each name of a list looks for the remark it had before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<string, JsoncValue>()`.
/// ```
use std::collections::HashMap;

/// What:
///     A new file before anything was changed.
/// Why:
///     The remarks stand in front of the `{`.
///     Inside,
///     they would belong to the first setting and go with it.
const NEW_FILE: &str = "\
// Settings of Monochromatic System Monitor.
// Change them here or in the window. The window follows as soon as this file is saved.
// Anything left out is as it was at the first start.
{}
";

/// The remark over a new `order`.
const ABOUT_THE_ORDER: &str = " These come first, all other graphs follow in their usual order.";

/// A whole number as a value.
fn number(value: u32) -> JsoncValue {
    // `expect` ends the program for an error, which the digits of a number never are.
    return JsoncValue::number_from_token(&value.to_string()).expect("digits are a number");
}

/// A text as a value.
fn text(value: &str) -> JsoncValue {
    // `encode_utf16` gives the units that JSON counts letters in.
    let units: Vec<u16> = value.encode_utf16().collect();
    return JsoncValue::text_from_units(&units);
}

/// What:
///     Names of graphs as they stand in the settings file,
///     one after the other:
///     `"space", "processor"`.
/// Why:
///     A person can put them into a list or in front of a `:` as they are,
///     also a name with quotes in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesForTheFile = (names: string[]): string => names.map((name) => JSON.stringify(name)).join(', ');
/// ```
pub fn names_for_the_file(names: &[String]) -> String {
    let mut written: Vec<String> = Vec::new();
    for name in names {
        written.push(emit_jsonc_value(&text(name)));
    }
    return written.join(", ");
}

/// The position of a name among these values.
fn position_of(
    entries: &[JsoncEntry],
    name: &str,
) -> Option<usize> {
    for (position, entry) in entries.iter().enumerate() {
        if entry.key.name.is(name) {
            return Some(position);
        }
    }
    return None;
}

/// What:
///     Gives a name another value,
///     or takes the name out for `None`.
///     Remarks beside the old value stay.
///     A new name goes where `all`,
///     the list of all names,
///     has it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const put = ({ entries, all, name, value }: Args): void => ...;
/// ```
fn put(
    entries: &mut Vec<JsoncEntry>,
    all: &[&str],
    name: &str,
    value: Option<JsoncValue>,
) {
    let old: Option<usize> = position_of(entries, name);
    let Some(mut new) = value else {
        if let Some(position) = old {
            entries.remove(position);
        }
        return;
    };
    if let Some(position) = old {
        new.comment = entries[position].value.comment.take();
        entries[position].value = new;
        return;
    }
    let mut key: JsoncKey = JsoncKey::from_text(name);
    if name == keys::ORDER {
        key.comment = Some(JsoncComment {
            kind: JsoncCommentKind::Line,
            text: ABOUT_THE_ORDER.to_string(),
        });
    }
    let mut place: usize = entries.len();
    let mut follows: bool = false;
    for one in all {
        if follows && let Some(position) = position_of(entries, one) {
            place = place.min(position);
        }
        follows |= *one == name;
    }
    entries.insert(
        place,
        JsoncEntry {
            key,
            value: new,
        },
    );
}

/// What:
///     A list of names,
///     or `None` for an empty one.
///     A name that was in the old list brings its remark along.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const list = ({ names, old }: Args): JsoncValue | undefined => ...;
/// ```
fn list(
    names: &[String],
    old: Option<&JsoncValue>,
) -> Option<JsoncValue> {
    if names.is_empty() {
        return None;
    }
    let mut before: HashMap<String, &JsoncValue> = HashMap::new();
    for element in old.and_then(JsoncValue::elements).unwrap_or_default() {
        if let Some(written) = element.text()
            && let Ok(name) = written.decoded()
        {
            before.insert(name.into_owned(), element);
        }
    }
    let mut elements: Vec<JsoncValue> = Vec::new();
    for name in names {
        elements.push(match before.get(name) {
            // The first `*` takes the borrowed value out of the map, and `clone` copies it.
            Some(element) => (*element).clone(),
            None => text(name),
        });
    }
    return Some(JsoncValue::array(elements));
}

/// The value of a name,
/// or `None` when it is not there.
fn value_of<'a>(
    entries: &'a [JsoncEntry],
    name: &str,
) -> Option<&'a JsoncValue> {
    return Some(&entries[position_of(entries, name)?].value);
}

/// What:
///     What is said about one graph,
///     written into what was said about it before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aboutGraph = ({ graph, old }: Args): JsoncValue => ...;
/// ```
fn about_graph(
    graph: &GraphChanges,
    old: &[JsoncEntry],
) -> JsoncValue {
    let mut entries: Vec<JsoncEntry> = old.to_vec();
    let made_of: Option<JsoncValue> = list(&graph.made_of, value_of(old, keys::MADE_OF));
    let split: Option<bool> = if graph.is_split { Some(true) } else { None };
    for (name, value) in [
        (keys::MADE_OF, made_of),
        (keys::SPLIT, split.map(JsoncValue::boolean)),
        (keys::WIDTH, graph.width.map(u32::from).map(number)),
        (keys::HEIGHT, graph.height.map(u32::from).map(number)),
        (keys::STACKED, graph.is_stacked.map(JsoncValue::boolean)),
        (keys::TOTAL, graph.is_total.map(JsoncValue::boolean)),
        (keys::SPAN, graph.span.map(number)),
    ] {
        put(&mut entries, keys::ALL_ABOUT_A_GRAPH, name, value);
    }
    return JsoncValue::record(entries);
}

/// What:
///     What is said about all graphs,
///     or `None` when that is nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aboutGraphs = ({ graphs, old }: Args): JsoncValue | undefined => ...;
/// ```
fn about_graphs(
    graphs: &[(String, GraphChanges)],
    old: &[JsoncEntry],
) -> Option<JsoncValue> {
    if graphs.is_empty() {
        return None;
    }
    let mut before: HashMap<String, &JsoncEntry> = HashMap::new();
    for entry in old {
        if let Ok(name) = entry.key.name.decoded() {
            before.insert(name.into_owned(), entry);
        }
    }
    let mut entries: Vec<JsoncEntry> = Vec::new();
    for (name, graph) in graphs {
        let mut entry: JsoncEntry = JsoncEntry {
            key: JsoncKey::from_text(name),
            value: about_graph(graph, &[]),
        };
        if let Some(written) = before.get(name) {
            entry.key = written.key.clone();
            entry.value = about_graph(graph, written.value.entries().unwrap_or_default());
            entry.value.comment = written.value.comment.clone();
        }
        entries.push(entry);
    }
    return Some(JsoncValue::record(entries));
}

/// What:
///     The text of the settings file,
///     made from the text it had before.
///     `old` is empty when there was no file.
///     A setting that is as at the first start is left out,
///     unless a person wrote exactly that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settingsText = ({ settings, old }: Args): string => ...;
/// ```
pub fn settings_text(
    settings: &Settings,
    old: &str,
) -> String {
    let start: &str = if old.trim().is_empty() { NEW_FILE } else { old };
    // Only a text that was read before comes here, so neither of these two ever loses one.
    let before: Settings = read_settings(start).unwrap_or_default();
    let Ok(mut file) = parse_jsonc(start) else {
        return old.to_string();
    };
    if before == *settings {
        return start.to_string();
    }
    let written: Vec<JsoncEntry> = file.entries().unwrap_or_default().to_vec();
    let mut entries: Vec<JsoncEntry> = written.clone();
    let at_first: Settings = Settings::default();
    if settings.span != before.span {
        let span: Option<JsoncValue> = if settings.span == at_first.span {
            None
        } else {
            Some(number(settings.span))
        };
        put(&mut entries, keys::ALL_SETTINGS, keys::SPAN, span);
    }
    if settings.is_space_in_percent != before.is_space_in_percent {
        let used_space: Option<JsoncValue> = if settings.is_space_in_percent {
            None
        } else {
            Some(text(keys::AMOUNT))
        };
        put(
            &mut entries,
            keys::ALL_SETTINGS,
            keys::USED_SPACE,
            used_space,
        );
    }
    for (name, names) in [
        (keys::ORDER, &settings.changes.order),
        (keys::HIDDEN, &settings.changes.hidden),
        (keys::SHOWN, &settings.changes.shown),
    ] {
        let value: Option<JsoncValue> = list(names, value_of(&written, name));
        put(&mut entries, keys::ALL_SETTINGS, name, value);
    }
    let graphs: Option<&JsoncValue> = value_of(&written, keys::GRAPHS);
    let about: Option<JsoncValue> = about_graphs(
        &settings.changes.graphs,
        graphs.and_then(JsoncValue::entries).unwrap_or_default(),
    );
    put(&mut entries, keys::ALL_SETTINGS, keys::GRAPHS, about);
    let remark: Option<JsoncComment> = file.comment.take();
    file = JsoncValue::record(entries);
    file.comment = remark;
    return format!("{}\n", emit_jsonc_value(&file));
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "settings_text_tests.rs"]
mod tests;
