//! What:
//!     Writes settings into the text of the settings file.
//! Why:
//!     A person's own remarks and their way of writing stay in the file when the window saves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const settingsText = ({ settings, old }: Args): string => ...;
//! ```

/// One graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Graph } from './arrangement.ts';
/// ```
use crate::arrangement::Graph;
/// Files that version 0.1.0 saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { withoutGraphsInPercent } from './graphs_in_percent.ts';
/// ```
use crate::graphs_in_percent::without_graphs_in_percent;
/// What is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Settings } from './settings.ts';
/// ```
use crate::settings::Settings;
/// What:
///     A TOML file that remembers its spaces and remarks:
///     `DocumentMut` is the whole file,
///     `Table` a part of it with names,
///     `ArrayOfTables` all parts under the same `[[name]]`,
///     and `Item` and `Value` what stands behind a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Document } from 'a-toml-library-that-keeps-remarks';
/// ```
use toml_edit::{
    ArrayOfTables,
    DocumentMut,
    Item,
    Table,
    Value,
};

/// What a new settings file starts with.
const NEW_FILE: &str = r#"# Settings of Monochromatic System Monitor.
# Change them here or in the window. The window follows as soon as this file is saved.
#
# Each [[graph]] is one graph, in the order of the page.
# Without any, the page is arranged as it was at the first start.
# "stacked", "total", "hidden" and a graph's own "span_seconds" can be left out.
# Sizes are twelfths of the window.
# A merged graph has the graphs it was made of as [[graph.merged]] in place of "lines".

# How many seconds of the past the graphs show.
span_seconds = 300

# How used space is shown: "percent" or "amount".
used_space = "percent"
"#;

/// What:
///     Puts a value behind a name,
///     and leaves the remarks around it alone.
///     `impl Into<Value>` is anything that can become a value of the file.
fn put(
    table: &mut Table,
    name: &str,
    value: impl Into<Value>,
) {
    let mut new: Value = value.into();
    match table.get_mut(name) {
        Some(item) => {
            if let Some(old) = item.as_value() {
                *new.decor_mut() = old.decor().clone();
            }
            *item = Item::Value(new);
        }
        None => {
            table.insert(name, Item::Value(new));
        }
    }
}

/// Puts a yes behind a name.
/// A no is only written where a person wrote the name before.
fn put_yes(
    table: &mut Table,
    name: &str,
    is_so: bool,
) {
    if is_so || table.contains_key(name) {
        put(table, name, is_so);
    }
}

/// What:
///     The graphs behind a name,
///     taken out of the file.
///     They can also be written as `graph = [{ ... }]`,
///     and `into_array_of_tables` reads both.
fn take_graphs(
    table: &mut Table,
    name: &str,
) -> Vec<Table> {
    return match table.remove(name) {
        // `unwrap_or_default` gives an empty list for anything that is no list of graphs.
        Some(item) => item
            .into_array_of_tables()
            .unwrap_or_default()
            .into_iter()
            .collect(),
        None => Vec::new(),
    };
}

/// The lines of a graph as the file has them.
fn written_lines(table: &Table) -> Vec<&str> {
    return table
        .get("lines")
        .and_then(Item::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
}

/// The keys of all lines in a part of the file,
/// also of the graphs merged there.
fn keys_in(table: &Table) -> Vec<String> {
    let own = written_lines(table).into_iter().map(String::from);
    let merged = table
        .get("merged")
        .and_then(Item::as_array_of_tables)
        .into_iter()
        .flatten()
        .flat_map(keys_in);
    return own.chain(merged).collect();
}

/// A number in a part of the file.
fn number_in(
    table: &Table,
    name: &str,
) -> Option<i64> {
    return table.get(name).and_then(Item::as_integer);
}

/// Whether a part of the file says yes to something.
/// What is left out is a no.
fn is_so_in(
    table: &Table,
    name: &str,
) -> bool {
    return table.get(name).and_then(Item::as_bool).unwrap_or_default();
}

/// What:
///     Whether a part of the file has everything a person set for a graph,
///     apart from its lines.
/// Why:
///     A graph and its copy differ in nothing else,
///     and a remark belongs to one of the two.
fn says_the_same(
    table: &Table,
    graph: &Graph,
) -> bool {
    return number_in(table, "width_twelfths") == Some(i64::from(graph.width))
        && number_in(table, "height_twelfths") == Some(i64::from(graph.height))
        && number_in(table, "span_seconds") == graph.span.map(i64::from)
        && is_so_in(table, "stacked") == graph.is_stacked
        && is_so_in(table, "total") == graph.is_total
        && is_so_in(table, "hidden") == graph.is_hidden;
}

/// What:
///     Writes one graph,
///     into the part of the file that had its lines before when there is one.
fn table_of(
    graph: &Graph,
    old: &mut Vec<Table>,
) -> Table {
    let mut place: Option<usize> = None;
    for (position, part) in old.iter().enumerate() {
        // `eq` compares two rows of values one by one.
        if !keys_in(part).iter().eq(graph.keys()) {
            continue;
        }
        // A copy has the same lines, so the part that also says the rest is the better one.
        if says_the_same(part, graph) {
            place = Some(position);
            break;
        }
        // `or` keeps the first one that was found.
        place = place.or(Some(position));
    }
    let mut table: Table = match place {
        Some(position) => old.remove(position),
        None => Table::new(),
    };
    // Without a place of its own, a part stands where the list of graphs says and not where it stood before.
    table.set_position(None);
    let mut before: Vec<Table> = take_graphs(&mut table, "merged");
    if graph.merged.is_empty() {
        // The same lines stay as a person wrote them, also over several rows.
        if written_lines(&table) != graph.lines {
            // `collect` makes the list of the file from the keys.
            put(&mut table, "lines", graph.lines.iter().collect::<Value>());
        }
    } else {
        table.remove("lines");
    }
    put(&mut table, "width_twelfths", i64::from(graph.width));
    put(&mut table, "height_twelfths", i64::from(graph.height));
    put_yes(&mut table, "stacked", graph.is_stacked);
    put_yes(&mut table, "total", graph.is_total);
    put_yes(&mut table, "hidden", graph.is_hidden);
    match graph.span {
        Some(seconds) => put(&mut table, "span_seconds", i64::from(seconds)),
        None => {
            table.remove("span_seconds");
        }
    }
    put_graphs(&mut table, "merged", &graph.merged, &mut before);
    return table;
}

/// Writes graphs behind a name,
/// each into the part of the file it had before.
fn put_graphs(
    table: &mut Table,
    name: &str,
    graphs: &[Graph],
    before: &mut Vec<Table>,
) {
    if graphs.is_empty() {
        return;
    }
    let mut written: ArrayOfTables = ArrayOfTables::new();
    for graph in graphs {
        written.push(table_of(graph, before));
    }
    table.insert(name, Item::ArrayOfTables(written));
}

/// What:
///     The text of the settings file,
///     made from the text it had before.
///     `old` is empty when there was no file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settingsText = ({ settings, old }: Args): string => ...;
/// ```
pub fn settings_text(
    settings: &Settings,
    old: &str,
) -> String {
    let without_old_graphs: Option<String> = without_graphs_in_percent(old);
    let current: &str = without_old_graphs.as_deref().unwrap_or(old);
    let start: &str = if current.trim().is_empty() {
        NEW_FILE
    } else {
        current
    };
    // `parse` reads the text. Only a text that was read before comes here, so `unwrap_or_default` never loses one.
    let mut file: DocumentMut = start.parse().unwrap_or_default();
    put(&mut file, "span_seconds", i64::from(settings.span));
    put(
        &mut file,
        "used_space",
        if settings.is_space_in_percent {
            "percent"
        } else {
            "amount"
        },
    );
    let mut before: Vec<Table> = take_graphs(&mut file, "graph");
    put_graphs(&mut file, "graph", &settings.graphs, &mut before);
    return file.to_string();
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "settings_text_tests.rs"]
mod tests;
