//! What:
//!     Why some graphs cannot be merged and some lines cannot be added up.
//! Why:
//!     One graph has one scale,
//!     and a sum of temperatures means nothing.
//!     A person who finds a greyed-out command has to read why.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const whyNotMerge = (lines: Line[][]): string | undefined => ...;
//! export const whyNotAddUp = (lines: Drawn[]): string | undefined => ...;
//! ```

/// The lines a graph draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addUp, type Drawn, haveALineTwice } from './drawn_lines.ts';
/// ```
use crate::drawn_lines::{
    Drawn,
    add_up,
    have_a_line_twice,
};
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

/// What a person calls the lines of a unit.
fn plural(unit: Unit) -> &'static str {
    return match unit {
        Unit::Percent => "percentages",
        Unit::Bytes => "amounts",
        Unit::BytesPerSecond => "speeds",
        Unit::TimesPerSecond => "counts per second",
        Unit::Celsius => "temperatures",
        Unit::Megahertz => "clock speeds",
        Unit::Watts => "power",
        Unit::TurnsPerMinute => "fan speeds",
        Unit::Tasks => "load",
    };
}

/// What:
///     Why these graphs cannot become one,
///     or `None` when they can.
///     `&[Vec<&Line>]` is a list with the lines of each graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyNotMerge = (graphs: Line[][]): string | undefined => ...;
/// ```
pub fn why_not_merge(graphs: &[Vec<&Line>]) -> Option<String> {
    if graphs.len() < 2 {
        return Some("select two or more".to_string());
    }
    let mut first: Option<Unit> = None;
    // `flatten` joins the lists of all graphs into one.
    for line in graphs.iter().flatten() {
        // `get_or_insert` fills an empty place and hands out what is there.
        let expected: Unit = *first.get_or_insert(line.unit);
        if line.unit != expected {
            return Some(format!(
                "{} and {} don't mix",
                plural(expected),
                plural(line.unit)
            ));
        }
    }
    return None;
}

/// What:
///     Why the lines of a graph cannot be added up,
///     or `None` when they can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyNotAddUp = (lines: Drawn[]): string | undefined => ...;
/// ```
pub fn why_not_add_up(lines: &[Drawn]) -> Option<String> {
    if add_up(lines) {
        return None;
    }
    if have_a_line_twice(lines) {
        return Some("has the same line twice".to_string());
    }
    let [first, _second, ..] = lines else {
        return Some("only one line".to_string());
    };
    let mut with_a_sum: usize = 0;
    for line in lines {
        if line.first().adds_up_to.is_some() {
            with_a_sum += 1;
        }
    }
    // Lines with a sum each, but not the same one.
    if with_a_sum > 1 {
        return Some("these have no sum together".to_string());
    }
    return Some(format!("{} don't add up", plural(first.first().unit)));
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "what_fits_together_tests.rs"]
mod tests;
