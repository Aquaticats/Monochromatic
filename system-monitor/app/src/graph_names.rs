//! What:
//!     The title of a graph and the names of the lines in it.
//! Why:
//!     A line called `Down` is clear in the graph of one network card,
//!     and means nothing once two cards share a graph.
//!     Titles follow from the lines,
//!     so nothing has to be renamed when graphs are merged and taken apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const titleOf = ({ lines, known }: Args): string => ...;
//! export const nameOf = ({ line, lines, known }: Args): string => ...;
//! ```

/// The lines a graph draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Drawn } from './drawn_lines.ts';
/// ```
use crate::drawn_lines::Drawn;
/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// The description of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Line } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Line;

/// How many titles a merged graph lists before it only counts the rest.
const TITLES_LISTED: usize = 3;

/// The titles of the first graphs of these lines,
/// each once.
fn first_titles<'a>(lines: impl IntoIterator<Item = &'a Line>) -> Vec<&'a str> {
    let mut keys: Vec<&str> = Vec::new();
    let mut titles: Vec<&str> = Vec::new();
    for line in lines {
        if !keys.contains(&line.first_graph.key.as_str()) {
            keys.push(&line.first_graph.key);
            titles.push(&line.first_graph.title);
        }
    }
    return titles;
}

/// The titles of all lines of a graph.
fn titles_of<'a>(lines: &[Drawn<'a>]) -> Vec<&'a str> {
    let mut all: Vec<&Line> = Vec::new();
    for drawn in lines {
        all.extend(&drawn.lines);
    }
    return first_titles(all);
}

/// What:
///     What titles have in common when a single word tells them apart:
///     the text before that word,
///     the words themselves,
///     and the text after it.
/// Why:
///     A list that says "Thread" once leaves room for a value beside it,
///     and one that says it three times does not.
fn told_apart_by_a_word<'a>(titles: &[&'a str]) -> Option<(String, Vec<&'a str>, String)> {
    let mut words: Vec<Vec<&str>> = Vec::new();
    for title in titles {
        words.push(title.split(' ').collect());
    }
    let first: &Vec<&str> = words.first()?;
    if first.len() < 2 {
        return None;
    }
    let mut place: Option<usize> = None;
    for one in &words {
        if one.len() != first.len() {
            return None;
        }
        for (position, word) in one.iter().enumerate() {
            if *word == first[position] {
                continue;
            }
            // A second place where some title has another word than the first one.
            if place.unwrap_or(position) != position {
                return None;
            }
            place = Some(position);
        }
    }
    let differs_at: usize = place?;
    let mut names: Vec<&str> = Vec::new();
    for one in &words {
        names.push(one[differs_at]);
    }
    return Some((
        first[..differs_at].join(" "),
        names,
        first[differs_at + 1..].join(" "),
    ));
}

/// Some titles as one text,
/// which counts the rest when there are many.
fn listed(titles: &[&str]) -> String {
    // "Thread 0, 1 and 30 more clock" is no sentence, so a word that follows needs a full list.
    let (before, names, after): (String, Vec<&str>, String) = match told_apart_by_a_word(titles) {
        Some(parts) if parts.2.is_empty() || parts.1.len() <= TITLES_LISTED => parts,
        _ => (String::new(), titles.to_vec(), String::new()),
    };
    // One less than the limit, so the text gets no longer than a full list.
    let count: usize = if names.len() <= TITLES_LISTED {
        names.len()
    } else {
        TITLES_LISTED - 1
    };
    let mut text: String = names[..count].join(", ");
    if !before.is_empty() {
        text = format!("{before} {text}");
    }
    if names.len() > count {
        text = format!("{text} and {} more", names.len() - count);
    }
    if !after.is_empty() {
        text = format!("{text} {after}");
    }
    return text;
}

/// What:
///     A line's name outside of its first graph.
///     A line that is all its graph has goes by the graph's title,
///     and a total says that it is one.
fn full_name(
    drawn: &Drawn,
    known: &KnownLines,
) -> String {
    if drawn.is_total {
        let titles: Vec<&str> = first_titles(drawn.lines.iter().copied());
        // `[only]` matches a list with exactly one element.
        if let [only] = titles[..] {
            return format!("{only} total");
        }
        // The end of a long name is cut off, so the important word comes first.
        return format!("Total of {}", listed(&titles));
    }
    let line: &Line = drawn.first();
    if known.count_in(&line.first_graph.key) == 1 {
        return line.first_graph.title.clone();
    }
    return format!("{}: {}", line.first_graph.title, line.name);
}

/// What:
///     The title of a graph with these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const titleOf = ({ lines, known }: Args): string => ...;
/// ```
pub fn title_of(
    lines: &[Drawn],
    known: &KnownLines,
) -> String {
    if let [only] = lines {
        return full_name(only, known);
    }
    return listed(&titles_of(lines));
}

/// What:
///     The name of a line in a graph with these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nameOf = ({ line, lines, known }: Args): string => ...;
/// ```
pub fn name_of(
    line: &Drawn,
    lines: &[Drawn],
    known: &KnownLines,
) -> String {
    // The title above it already says what the only line of a graph is the total of.
    if line.is_total && lines.len() == 1 {
        return "Total".to_string();
    }
    if line.is_total || titles_of(lines).len() > 1 {
        return full_name(line, known);
    }
    return line.first().name.clone();
}

/// What:
///     The names without the first words that all of them share with the title:
///     `1: User` and `12: User` under "Thread 1,
///     12".
///     A name never loses its last word,
///     and names stay whole where the title says something else.
/// Why:
///     A small graph has no room for the whole name,
///     and a value without any name belongs to nobody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortNames = ({ names, title }: Args): string[] => ...;
/// ```
pub fn short_names(
    names: &[String],
    title: &str,
) -> Vec<String> {
    let mut short: Vec<String> = names.to_vec();
    for shared in title.split(' ') {
        let mut shorter: Vec<String> = Vec::new();
        for name in &short {
            // `split_once` cuts at the first space; the last word has none behind it.
            match name.split_once(' ') {
                Some((word, rest)) if word == shared => shorter.push(rest.to_string()),
                _ => return short,
            }
        }
        short = shorter;
    }
    return short;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "graph_names_tests.rs"]
mod tests;
