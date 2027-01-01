//! What:
//!     How the lines of one graph turn into numbers on one scale.
//! Why:
//!     A person can choose percent for used space,
//!     and threads on top of each other count as parts of the whole processor.
//!     The drawing,
//!     the newest value and the value under the pointer have to agree on that.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const shown = ({ graph, known, tops, isSpaceInPercent }: Args): Shown | undefined => ...;
//! ```

/// One graph of the page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Graph } from './arrangement.ts';
/// ```
use crate::arrangement::Graph;
/// The lines a graph draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addUp, type Drawn, drawnLines } from './drawn_lines.ts';
/// ```
use crate::drawn_lines::{
    Drawn,
    add_up,
    drawn_lines,
};
/// What a graph and its lines are called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nameOf, titleOf } from './graph_names.ts';
/// ```
use crate::graph_names::{
    name_of,
    title_of,
};
/// All lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KnownLines } from './known_lines.ts';
/// ```
use crate::known_lines::KnownLines;
/// The description of a line and what a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Line, type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::{
    Line,
    Unit,
};
/// What:
///     `HashMap` finds a value by its key,
///     like a `Map`.
/// Why:
///     Each thing that lines fill counts once for the end of a scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<string, number>()`.
/// ```
use std::collections::HashMap;

/// All hundredths of a whole.
const WHOLE: f64 = 100.0;

/// What:
///     A reading times `factor`,
///     as a part of a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Part = { position: number; factor: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// Its position in the history.
    pub position: usize,
    /// What a reading is multiplied by.
    pub factor: f64,
}

/// What:
///     One line as it is drawn:
///     its only part,
///     or several added up when a person asked for a total.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShownLine = { parts: Part[]; name: string; about: string; isCounted: boolean; limit?: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ShownLine {
    /// What it is made of.
    pub parts: Vec<Part>,
    /// Its name in this graph.
    pub name: String,
    /// What it belongs to when its name does not say it,
    /// or what is in a total.
    pub about: String,
    /// What:
    ///     Whether it is a part of the graph's sum.
    /// Why:
    ///     The time the processor waits is worth a line beside its use,
    ///     but adding it would make an idle computer look busy.
    ///     Such a line is drawn from zero,
    ///     also when the others are on top of each other.
    pub is_counted: bool,
    /// The highest value it can have as this graph shows it,
    /// or `None` when nobody tells one.
    pub limit: Option<f64>,
}

/// What:
///     The lines of a graph with what they share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shown = { title: string; lines: ShownLine[]; unit: Unit; isStacked: boolean; top?: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// What a person reads over the graph.
    pub title: String,
    /// The lines,
    /// lowest first when they are stacked,
    /// and then those that are no part of the stack.
    pub lines: Vec<ShownLine>,
    /// The position in `lines` of the line whose value a small graph shows,
    /// or `None` when that is the sum or the highest one.
    pub headline: Option<usize>,
    /// What the shown numbers count.
    pub unit: Unit,
    /// Whether the lines are on top of each other.
    pub is_stacked: bool,
    /// The natural end of the scale,
    /// or `None` when the highest reading decides.
    pub top: Option<f64>,
}

/// What:
///     A line with its natural end,
///     both as this graph shows them.
struct Ended<'a> {
    /// The line.
    line: &'a Line,
    /// The end.
    end: f64,
}

/// What:
///     The end of the scale when lines are added up:
///     the ends of the things they fill,
///     added up.
///     Lines of the same first graph fill the same thing,
///     like the parts of the memory;
///     each pool or disk is a thing of its own.
///     Some threads of a processor still belong to a whole one,
///     so their scale never ends below that.
///     A line that is no part of the sum still has to fit.
fn end_of_a_sum(lines: &[Ended]) -> f64 {
    let mut things: HashMap<&str, f64> = HashMap::new();
    let mut highest_alone: f64 = 0.0;
    for one in lines {
        if one.line.adds_up_to.is_none() {
            highest_alone = highest_alone.max(one.end);
            continue;
        }
        let thing: &str = if one.line.is_used_space {
            &one.line.key
        } else {
            &one.line.first_graph.key
        };
        // `entry` finds the place of a key, new or not; `or_insert` fills a new one.
        let known: &mut f64 = things.entry(thing).or_insert(0.0);
        *known = known.max(one.end);
    }
    let sum: f64 = things.values().sum::<f64>().max(highest_alone);
    for one in lines {
        if one.line.shares_of_the_whole > 1 {
            return sum.max(WHOLE);
        }
    }
    return sum;
}

/// Whether these lines come from several first graphs.
fn come_from_several(lines: &[&Line]) -> bool {
    for line in lines {
        if line.first_graph.key != lines[0].first_graph.key {
            return true;
        }
    }
    return false;
}

/// What:
///     What a line belongs to when its name does not say it.
///     For a total it is the names of what was added up,
///     and for several threads what the number is a share of,
///     because the same thread alone shows a much larger one.
fn about(
    drawn: &Drawn,
    is_in_a_stack_of_shares: bool,
) -> String {
    let are_several: bool = come_from_several(&drawn.lines);
    if (is_in_a_stack_of_shares || are_several) && drawn.first().shares_of_the_whole > 1 {
        return "As a share of the whole processor".to_string();
    }
    if !drawn.is_total {
        return drawn.first().about.clone();
    }
    if are_several {
        return String::new();
    }
    let mut names: Vec<&str> = Vec::new();
    for line in &drawn.lines {
        names.push(&line.name);
    }
    return format!("{} added up", names.join(" + "));
}

/// What a line is multiplied by depends on its whole graph,
/// and this holds what counts for it.
struct Factors<'a> {
    /// All lines.
    known: &'a KnownLines,
    /// The newest natural end of each line's scale,
    /// by position.
    tops: &'a [Option<f64>],
    /// Whether the graph shows how full something is.
    is_percent_full: bool,
    /// Whether its lines are shares of one whole,
    /// on top of each other.
    is_a_stack_of_shares: bool,
}

/// The factors and the ends that follow from them.
impl Factors<'_> {
    /// The newest natural end of a line's scale.
    fn top_of(
        &self,
        line: &Line,
    ) -> Option<f64> {
        return self.tops[self.known.position(&line.key)?];
    }

    /// What one part of a drawn line is multiplied by.
    fn of(
        &self,
        line: &Line,
        drawn: &Drawn,
    ) -> f64 {
        if self.is_percent_full {
            // Several pools together are as full as all of their space is.
            let mut room: f64 = 0.0;
            for one in &drawn.lines {
                room += self.top_of(one).unwrap_or(0.0);
            }
            return if room > 0.0 { WHOLE / room } else { f64::NAN };
        }
        if self.is_a_stack_of_shares || come_from_several(&drawn.lines) {
            return 1.0 / f64::from(line.shares_of_the_whole);
        }
        return 1.0;
    }

    /// The parts of a drawn line.
    fn parts_of(
        &self,
        drawn: &Drawn,
    ) -> Vec<Part> {
        let mut parts: Vec<Part> = Vec::new();
        for line in &drawn.lines {
            if let Some(position) = self.known.position(&line.key) {
                parts.push(Part {
                    position,
                    factor: self.of(line, drawn),
                });
            }
        }
        return parts;
    }

    /// The ends of the parts of a drawn line,
    /// or `None` as soon as one of them has none.
    fn ends_of<'b>(
        &self,
        drawn: &Drawn<'b>,
    ) -> Option<Vec<Ended<'b>>> {
        let mut ends: Vec<Ended> = Vec::new();
        for line in &drawn.lines {
            ends.push(Ended {
                line,
                end: self.top_of(line)? * self.of(line, drawn),
            });
        }
        return Some(ends);
    }

    /// The highest value of a drawn line,
    /// or `None` when one of its parts has no end.
    fn end_of_a_line(
        &self,
        drawn: &Drawn,
    ) -> Option<f64> {
        let ends: Vec<Ended> = self.ends_of(drawn)?;
        return Some(match &ends[..] {
            [only] => only.end,
            _ => end_of_a_sum(&ends),
        });
    }

    /// The natural end of the scale of a whole graph.
    fn end_of(
        &self,
        drawn: &[Drawn],
        is_stacked: bool,
    ) -> Option<f64> {
        let mut all: Vec<Ended> = Vec::new();
        let mut highest: f64 = 0.0;
        for one in drawn {
            highest = highest.max(self.end_of_a_line(one)?);
            all.extend(self.ends_of(one)?);
        }
        return Some(if is_stacked {
            end_of_a_sum(&all)
        } else {
            highest
        });
    }
}

/// The same lines with those behind the others that are no part of their sum.
fn counted_first(drawn: Vec<Drawn>) -> Vec<Drawn> {
    let mut counted: Vec<Drawn> = Vec::new();
    let mut beside: Vec<Drawn> = Vec::new();
    for one in drawn {
        if one.first().adds_up_to.is_some() {
            counted.push(one);
        } else {
            beside.push(one);
        }
    }
    counted.extend(beside);
    return counted;
}

/// Whether all of these lines say how full something is.
fn are_used_space(drawn: &[Drawn]) -> bool {
    for one in drawn {
        if !one.first().is_used_space {
            return false;
        }
    }
    return true;
}

/// What:
///     The line whose value a small graph shows.
///     A merged graph can have several such lines,
///     and then none of them stands for all.
fn headline_of(drawn: &[Drawn]) -> Option<usize> {
    let mut found: Option<usize> = None;
    for (position, one) in drawn.iter().enumerate() {
        if one.is_total || !one.first().is_headline {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(position);
    }
    // The only line of a graph needs no choice.
    return if drawn.len() > 1 { found } else { None };
}

/// What:
///     How a graph shows its lines,
///     or `None` when none of them was ever read.
///     `tops` holds the newest natural end of each line's scale,
///     by position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shown = ({ graph, known, tops, isSpaceInPercent }: Args): Shown | undefined => ...;
/// ```
pub fn shown(
    graph: &Graph,
    known: &KnownLines,
    tops: &[Option<f64>],
    is_space_in_percent: bool,
) -> Option<Shown> {
    let mut drawn: Vec<Drawn> = drawn_lines(graph, known);
    // A settings file can ask for a stack of temperatures, and one of two lines can be missing.
    let is_stacked: bool = graph.is_stacked && add_up(&drawn);
    if is_stacked {
        drawn = counted_first(drawn);
    }
    let unit: Unit = drawn.first()?.first().unit;
    let mut all: Vec<&Line> = Vec::new();
    for one in &drawn {
        all.extend(&one.lines);
    }
    let factors: Factors = Factors {
        known,
        tops,
        is_percent_full: is_space_in_percent && !is_stacked && are_used_space(&drawn),
        is_a_stack_of_shares: is_stacked && come_from_several(&all),
    };
    let mut lines: Vec<ShownLine> = Vec::with_capacity(drawn.len());
    for one in &drawn {
        lines.push(ShownLine {
            parts: factors.parts_of(one),
            name: name_of(one, &drawn, known),
            about: about(one, factors.is_a_stack_of_shares),
            is_counted: one.first().adds_up_to.is_some(),
            limit: factors.end_of_a_line(one),
        });
    }
    return Some(Shown {
        title: title_of(&drawn, known),
        headline: headline_of(&drawn),
        lines,
        unit: if factors.is_percent_full {
            Unit::Percent
        } else {
            unit
        },
        is_stacked,
        top: factors.end_of(&drawn, is_stacked),
    });
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "shown_line_tests.rs"]
mod tests;
