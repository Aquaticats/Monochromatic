//! What:
//!     What is kept between two starts,
//!     and how it is read from the text of the settings file.
//! Why:
//!     A person can write the file too,
//!     so every mistake needs a sentence that says where it is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Settings = { span: number; isSpaceInPercent: boolean; graphs: Graph[] };
//! export const readSettings = (text: string): Settings => ...; // throws a sentence for the person
//! ```

/// One graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Graph, WHOLE_PAGE } from './arrangement.ts';
/// ```
use crate::arrangement::{
    Graph,
    WHOLE_PAGE,
};
/// Files that version 0.1.0 saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { withoutGraphsInPercent } from './graphs_in_percent.ts';
/// ```
use crate::graphs_in_percent::without_graphs_in_percent;
/// The spans a graph can have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkSpan, FIRST_SPAN } from './time_span.ts';
/// ```
use crate::time_span::{
    FIRST_SPAN,
    check_span,
};
/// What:
///     Writes the code that fills a struct from a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { z } from 'zod';
/// ```
use serde::Deserialize;
/// What:
///     `HashSet` holds each value once,
///     like a `Set`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<string>()`.
/// ```
use std::collections::HashSet;

/// What is kept between two starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    /// How many seconds a graph shows that has no span of its own.
    pub span: u32,
    /// Whether used space is shown in percent.
    pub is_space_in_percent: bool,
    /// The graphs in their order.
    /// None at all stand for the page of the first start.
    pub graphs: Vec<Graph>,
}

/// The settings of the first start.
impl Default for Settings {
    /// Five minutes,
    /// percent,
    /// and the graphs as they come.
    fn default() -> Self {
        return Self {
            span: FIRST_SPAN,
            is_space_in_percent: true,
            graphs: Vec::new(),
        };
    }
}

/// What:
///     A span in the file.
///     `try_from` reads a whole number first and then asks the function below whether it is allowed.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(try_from = "i64")]
struct Seconds(
    /// The seconds.
    u32,
);

/// Checks a span of the file.
impl TryFrom<i64> for Seconds {
    /// The sentence for the person.
    type Error = String;

    /// `unwrap_or(0)` turns a number that does not fit into one that is too short.
    fn try_from(seconds: i64) -> Result<Self, String> {
        return check_span(u32::try_from(seconds).unwrap_or(0)).map(Self);
    }
}

/// What:
///     A width or height in the file,
///     in twelfths of the page.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(try_from = "i64")]
struct Twelfths(
    /// The twelfths.
    u8,
);

/// Checks a size of the file.
impl TryFrom<i64> for Twelfths {
    /// The sentence for the person.
    type Error = String;

    /// `try_from` refuses a number that a `u8` cannot hold,
    /// and `unwrap_or(0)` turns that into one that is too small.
    fn try_from(twelfths: i64) -> Result<Self, String> {
        let size: u8 = u8::try_from(twelfths).unwrap_or(0);
        if !(1..=WHOLE_PAGE).contains(&size) {
            return Err(format!(
                "A width or height is between 1 and {WHOLE_PAGE} twelfths of the window."
            ));
        }
        return Ok(Self(size));
    }
}

/// How the file says what used space is shown in.
#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
enum UsedSpace {
    /// `"percent"`.
    #[default]
    Percent,
    /// `"amount"`.
    Amount,
}

/// A graph in the file.
/// An unknown name is a mistake,
/// because it is most often a misspelled one.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct WrittenGraph {
    /// The keys of its lines.
    #[serde(default)]
    lines: Vec<String>,
    /// The graphs it was made of,
    /// in place of lines of its own.
    #[serde(default)]
    merged: Vec<Self>,
    /// Whether one line with their sum stands for its lines.
    #[serde(default)]
    total: bool,
    /// The width.
    width_twelfths: Twelfths,
    /// The height.
    height_twelfths: Twelfths,
    /// Whether its lines stand on top of each other.
    #[serde(default)]
    stacked: bool,
    /// Whether it was put away.
    #[serde(default)]
    hidden: bool,
    /// Its own span.
    span_seconds: Option<Seconds>,
}

/// The whole file.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct WrittenSettings {
    /// The span of all graphs.
    span_seconds: Option<Seconds>,
    /// How used space is shown.
    used_space: UsedSpace,
    /// The graphs.
    graph: Vec<WrittenGraph>,
}

/// What:
///     Refuses graphs without lines,
///     and a line that is twice in the list of one graph.
///     The same line in several graphs is right,
///     because a person can duplicate a graph.
/// Why:
///     The window never writes such a list,
///     so it is a mistake of the hand.
fn check_lines(graphs: &[WrittenGraph]) -> Result<(), String> {
    for graph in graphs {
        match (graph.lines.is_empty(), graph.merged.is_empty()) {
            (true, true) => return Err("A [[graph]] has no lines.".to_string()),
            (false, false) => {
                return Err("A [[graph]] has either lines or merged graphs.".to_string());
            }
            _ => {}
        }
        let mut seen: HashSet<&str> = HashSet::new();
        for line in &graph.lines {
            // `insert` answers `false` for a value that is there already.
            if !seen.insert(line) {
                return Err(format!("A [[graph]] has the line \"{line}\" twice."));
            }
        }
        check_lines(&graph.merged)?;
    }
    return Ok(());
}

/// What:
///     The graphs as the page keeps them,
///     each with its number in the list as its name.
fn graphs_of(written: Vec<WrittenGraph>) -> Vec<Graph> {
    let mut graphs: Vec<Graph> = Vec::with_capacity(written.len());
    // `zip` with an endless count gives each graph a name of its own.
    for (id, graph) in (0..).zip(written) {
        let mut span: Option<u32> = None;
        if let Some(seconds) = graph.span_seconds {
            span = Some(seconds.0);
        }
        graphs.push(Graph {
            id,
            lines: graph.lines,
            merged: graphs_of(graph.merged),
            is_total: graph.total,
            is_stacked: graph.stacked,
            width: graph.width_twelfths.0,
            height: graph.height_twelfths.0,
            is_hidden: graph.hidden,
            span,
        });
    }
    return graphs;
}

/// What:
///     The mistake in the text as a sentence for a person,
///     with the number of its line when the library knows the place.
fn sentence_for(
    error: &toml_edit::de::Error,
    text: &str,
) -> String {
    // The library speaks to people who write programs.
    let message: String = error
        .message()
        .replace("expected i64", "expected a whole number")
        .replace("unknown variant", "unknown value")
        .replace("unknown field", "unknown name")
        .replace("missing field", "missing name");
    let Some(place) = error.span() else {
        return message;
    };
    let mut line: usize = 1;
    for letter in &text.as_bytes()[..place.start.min(text.len())] {
        if *letter == b'\n' {
            line += 1;
        }
    }
    return format!("Line {line}: {message}");
}

/// What:
///     Reads the text of the settings file.
///     The error is a sentence for the person,
///     with the number of the line where it is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readSettings = (text: string): Settings => ...; // throws a sentence for the person
/// ```
pub fn read_settings(text: &str) -> Result<Settings, String> {
    let without_old_graphs: Option<String> = without_graphs_in_percent(text);
    // `as_deref` lends the text inside, and `unwrap_or` takes the file as it is when it is no old one.
    let current: &str = without_old_graphs.as_deref().unwrap_or(text);
    let written: WrittenSettings = match toml_edit::de::from_str(current) {
        Ok(read) => read,
        Err(error) => return Err(sentence_for(&error, current)),
    };
    check_lines(&written.graph)?;
    return Ok(Settings {
        span: match written.span_seconds {
            Some(seconds) => seconds.0,
            None => FIRST_SPAN,
        },
        is_space_in_percent: matches!(written.used_space, UsedSpace::Percent),
        graphs: graphs_of(written.graph),
    });
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
