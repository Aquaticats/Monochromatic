//! What:
//!     What is kept between two starts,
//!     and how it is read from the settings file.
//! Why:
//!     A person can edit the file by hand,
//!     so every mistake in it is answered with a sentence and its line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Settings = { span: number; isSpaceInPercent: boolean; changes: Changes };
//! export const readSettings = (text: string): Settings => ...;
//! ```

/// Finds names that contradict each other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkNames, type Mention, type Merged } from './checking_names_in_settings.ts';
/// ```
use crate::checking_names_in_settings::{
    Mention,
    Merged,
    check_names,
};
/// The widest and highest a graph can be.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WHOLE_PAGE } from './graph.ts';
/// ```
use crate::graph::WHOLE_PAGE;
/// The names of all settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as keys from './keys_of_the_settings_file.ts';
/// ```
use crate::keys_of_the_settings_file as keys;
/// How the names of copies and merged graphs are written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMerged, MERGED, originalAndNumber } from './names_of_graphs.ts';
/// ```
use crate::names_of_graphs::{
    MERGED,
    is_merged,
    original_and_number,
};
/// Reads single values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entriesOf, Lines, mistake, namesIn, nextName, textOf, wholeNumber, yesOrNo } from './reading_jsonc_values.ts';
/// ```
use crate::reading_jsonc_values::{
    Lines,
    entries_of,
    mistake,
    names_in,
    next_name,
    text_of,
    whole_number,
    yes_or_no,
};
/// The first span and the check of others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkSpan, FIRST_SPAN } from './time_span.ts';
/// ```
use crate::time_span::{
    FIRST_SPAN,
    check_span,
};
/// What a person changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Changes, type GraphChanges } from './what_was_changed.ts';
/// ```
use crate::what_was_changed::{
    Changes,
    GraphChanges,
};
/// What:
///     The library of this repository for JSON with remarks.
///     `parse_jsonc_with_spans` reads a text with the place of everything in it.
/// Why:
///     The places are what turns a mistake into a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type JsoncValue } from '@monochromatic-dev/jsonc-edit-core-ts';
/// ```
use monochromatic_jsonc_edit::{
    JsoncSpanned,
    JsoncValue,
    jsonc_position_at,
    parse_jsonc_with_spans,
};
/// What:
///     `HashSet` holds each value once,
///     like a `Set`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<string>()`.
/// ```
use std::collections::HashSet;

/// What:
///     Everything that is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Settings = { span: number; isSpaceInPercent: boolean; changes: Changes };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// How many seconds a graph shows that has no span of its own.
    pub span: u32,
    /// Whether used space is shown in percent.
    pub is_space_in_percent: bool,
    /// What was changed about graphs.
    pub changes: Changes,
}

/// The settings of the first start.
impl Default for Settings {
    /// Nothing is changed yet.
    fn default() -> Self {
        return Self {
            span: FIRST_SPAN,
            is_space_in_percent: true,
            changes: Changes::default(),
        };
    }
}

/// A time span.
fn span_in(
    value: &JsoncValue,
    lines: &mut Lines,
) -> Result<u32, String> {
    let (seconds, line) = whole_number(value, lines)?;
    // A number that does not fit is as wrong as 0, and gets the same answer.
    return match check_span(u32::try_from(seconds).unwrap_or(0)) {
        Ok(span) => Ok(span),
        Err(text) => Err(mistake(line, &text)),
    };
}

/// A width or a height.
fn twelfths_in(
    value: &JsoncValue,
    lines: &mut Lines,
) -> Result<u8, String> {
    let (twelfths, line) = whole_number(value, lines)?;
    let size: u8 = u8::try_from(twelfths).unwrap_or(0);
    if !(1..=WHOLE_PAGE).contains(&size) {
        return Err(mistake(
            line,
            &format!("A width or height is between 1 and {WHOLE_PAGE} twelfths of the window."),
        ));
    }
    return Ok(size);
}

/// Whether used space is shown in percent.
fn is_in_percent(
    value: &JsoncValue,
    lines: &mut Lines,
) -> Result<bool, String> {
    let (word, line) = text_of(value, lines)?;
    return match word.as_str() {
        keys::PERCENT => Ok(true),
        keys::AMOUNT => Ok(false),
        _ => Err(mistake(
            line,
            &format!(
                "Used space is shown as \"{}\" or \"{}\".",
                keys::PERCENT,
                keys::AMOUNT
            ),
        )),
    };
}

/// The names without their lines.
fn only_names(mentions: &[Mention]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for (name, _line) in mentions {
        names.push(name.clone());
    }
    return names;
}

/// What:
///     Whether what was written about a graph fits its name:
///     a merged graph is made of others and nothing else is,
///     and only an original can be split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkGraph = ({ name, line, graph }: Args): void => ...;
/// ```
fn check_graph(
    name: &str,
    line: usize,
    graph: &GraphChanges,
) -> Result<(), String> {
    let mut text: String = String::new();
    if is_merged(name) && graph.made_of.is_empty() {
        text = format!(
            "\"{name}\" has to say in \"{}\" which graphs it is made of.",
            keys::MADE_OF
        );
    }
    if !is_merged(name) && !graph.made_of.is_empty() {
        text = format!("The name of a merged graph begins with \"{MERGED}\".");
    }
    if graph.is_split {
        let only_split: GraphChanges = GraphChanges {
            is_split: true,
            ..GraphChanges::default()
        };
        if is_merged(name) || original_and_number(name).is_some() {
            text = "Only a graph that is neither merged nor a copy can be split.".to_string();
        } else if *graph != only_split {
            text = format!("\"{name}\" is split, so everything else is said about its lines.");
        }
    }
    if text.is_empty() {
        return Ok(());
    }
    return Err(mistake(line, &text));
}

/// What:
///     What was written about one graph,
///     and the names of the graphs in it with their lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const graphIn = ({ value, lines }: Args): [GraphChanges, Mention[]] => ...;
/// ```
fn graph_in(
    value: &JsoncValue,
    lines: &mut Lines,
) -> Result<(GraphChanges, Vec<Mention>), String> {
    let mut graph: GraphChanges = GraphChanges::default();
    let mut parts: Vec<Mention> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for entry in entries_of(value, lines)? {
        let (name, line) = next_name(entry, &mut seen, lines)?;
        match name.as_str() {
            keys::MADE_OF => parts = names_in(&entry.value, lines)?,
            keys::SPLIT => graph.is_split = yes_or_no(&entry.value, lines)?,
            keys::WIDTH => graph.width = Some(twelfths_in(&entry.value, lines)?),
            keys::HEIGHT => graph.height = Some(twelfths_in(&entry.value, lines)?),
            keys::STACKED => graph.is_stacked = Some(yes_or_no(&entry.value, lines)?),
            keys::TOTAL => graph.is_total = Some(yes_or_no(&entry.value, lines)?),
            keys::SPAN => graph.span = Some(span_in(&entry.value, lines)?),
            _ => {
                return Err(mistake(
                    line,
                    &format!("A graph has no setting \"{name}\"."),
                ));
            }
        }
    }
    graph.made_of = only_names(&parts);
    return Ok((graph, parts));
}

/// What:
///     Reads a settings file.
///     An empty file is as good as none.
///     The error is a sentence for the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readSettings = (text: string): Settings => ...;
/// ```
pub fn read_settings(text: &str) -> Result<Settings, String> {
    let mut settings: Settings = Settings::default();
    if text.trim().is_empty() {
        return Ok(settings);
    }
    let read: JsoncSpanned = match parse_jsonc_with_spans(text) {
        Ok(value) => value,
        Err(error) => {
            let line: usize = jsonc_position_at(text, error.offset).line;
            return Err(mistake(line, &error.message));
        }
    };
    let mut lines: Lines = Lines::of(&read.spans);
    let mut mentions: Vec<Mention> = Vec::new();
    let mut merged: Vec<Merged> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for setting in entries_of(&read.value, &mut lines)? {
        let (name, line) = next_name(setting, &mut seen, &mut lines)?;
        match name.as_str() {
            keys::SPAN => settings.span = span_in(&setting.value, &mut lines)?,
            keys::USED_SPACE => {
                settings.is_space_in_percent = is_in_percent(&setting.value, &mut lines)?;
            }
            keys::ORDER | keys::HIDDEN | keys::SHOWN => {
                let names: Vec<Mention> = names_in(&setting.value, &mut lines)?;
                let list: &mut Vec<String> = match name.as_str() {
                    keys::ORDER => &mut settings.changes.order,
                    keys::HIDDEN => &mut settings.changes.hidden,
                    _ => &mut settings.changes.shown,
                };
                *list = only_names(&names);
                mentions.extend(names);
            }
            keys::GRAPHS => {
                let mut graphs_seen: HashSet<String> = HashSet::new();
                for entry in entries_of(&setting.value, &mut lines)? {
                    let mention: Mention = next_name(entry, &mut graphs_seen, &mut lines)?;
                    let (graph, parts) = graph_in(&entry.value, &mut lines)?;
                    check_graph(&mention.0, mention.1, &graph)?;
                    settings.changes.graphs.push((mention.0.clone(), graph));
                    if !parts.is_empty() {
                        merged.push((mention, parts));
                    }
                }
            }
            _ => {
                return Err(mistake(line, &format!("There is no setting \"{name}\".")));
            }
        }
    }
    check_names(&mentions, &merged)?;
    for name in &settings.changes.shown {
        if settings.changes.hidden.contains(name) {
            return Err(format!("\"{name}\" is both hidden and shown."));
        }
    }
    return Ok(settings);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
