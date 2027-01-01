//! What:
//!     The texts of a graph:
//!     its values and what lies under the pointer.
//! Why:
//!     All of them agree with the drawing,
//!     because both ask the same functions for a value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Methods of `Monitor`, in a file of their own:
//! newestText({ graph, line }: Args): string;
//! textUnder({ graph, line, share }: Args): string;
//! ```

/// Numbers as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOTHING, numberAlike, unitAlike, written } from './amounts.ts';
/// ```
use crate::amounts::{
    NOTHING,
    number_alike,
    unit_alike,
    written,
};
/// The state of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Monitor } from './monitor.ts';
/// ```
use crate::monitor::Monitor;
/// Where a value stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { down } from './scale.ts';
/// ```
use crate::scale::down;
/// The lines of a graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Shown } from './shown_line.ts';
/// ```
use crate::shown_line::Shown;
/// Seconds as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ageText, spanText } from './time_span.ts';
/// ```
use crate::time_span::{
    age_text,
    span_text,
};
/// The values of the lines at a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { momentUnder, sumAt, valueAt } from './values_of_a_graph.ts';
/// ```
use crate::values_of_a_graph::{
    moment_under,
    sum_at,
    value_at,
};

/// Whether a line stands on the ones before it.
fn is_stacked(
    lines: &Shown,
    line: usize,
) -> bool {
    return lines.is_stacked && lines.lines[line].is_counted;
}

/// What a graph says.
impl Monitor {
    /// The newest moment,
    /// or `None` before the first one.
    fn newest_moment(&self) -> Option<u64> {
        return self.read.history.moments().checked_sub(1);
    }

    /// The value of a line at a moment with its unit.
    fn text_at(
        &self,
        graph: i32,
        line: usize,
        moment: Option<u64>,
    ) -> String {
        return match (self.shown(graph), moment) {
            (Some(lines), Some(when)) if line < lines.lines.len() => {
                written(lines.unit, value_at(lines, &self.read.history, line, when))
            }
            _ => NOTHING.to_string(),
        };
    }

    /// The sum of all lines at a moment with its unit.
    fn sum_text_at(
        &self,
        graph: i32,
        moment: Option<u64>,
    ) -> String {
        return match (self.shown(graph), moment) {
            (Some(lines), Some(when)) => written(
                lines.unit,
                sum_at(lines, &self.read.history, lines.lines.len(), when),
            ),
            _ => NOTHING.to_string(),
        };
    }

    /// The newest value of a line with its unit.
    pub fn newest_text(
        &self,
        graph: i32,
        line: usize,
    ) -> String {
        return self.text_at(graph, line, self.newest_moment());
    }

    /// What:
    ///     The newest value a graph shows as its own:
    ///     that of its only line,
    ///     or the sum of a stack.
    pub fn newest_sum_text(
        &self,
        graph: i32,
    ) -> String {
        // The only line of a graph can be one that adds up to nothing, like a temperature.
        if matches!(self.shown(graph), Some(lines) if lines.lines.len() == 1) {
            return self.newest_text(graph, 0);
        }
        return self.sum_text_at(graph, self.newest_moment());
    }

    /// The newest values of all lines of a graph.
    fn newest_values(
        &self,
        graph: i32,
    ) -> Vec<f64> {
        let (Some(lines), Some(moment)) = (self.shown(graph), self.newest_moment()) else {
            return Vec::new();
        };
        let mut values: Vec<f64> = Vec::with_capacity(lines.lines.len());
        for line in 0..lines.lines.len() {
            values.push(value_at(lines, &self.read.history, line, moment));
        }
        return values;
    }

    /// The largest of some values,
    /// or 0 when none is a number.
    fn largest(values: &[f64]) -> f64 {
        let mut largest: f64 = 0.0;
        for value in values {
            // `f64::max` leaves out `NaN`.
            largest = largest.max(*value);
        }
        return largest;
    }

    /// The newest value of a line without its unit,
    /// written like the largest one of its graph.
    pub fn newest_number(
        &self,
        graph: i32,
        line: usize,
    ) -> String {
        let values: Vec<f64> = self.newest_values(graph);
        return match (self.shown(graph), values.get(line)) {
            (Some(lines), Some(value)) => number_alike(lines.unit, *value, Self::largest(&values)),
            _ => NOTHING.to_string(),
        };
    }

    /// The unit of those numbers.
    pub fn newest_unit(
        &self,
        graph: i32,
    ) -> String {
        return match self.shown(graph) {
            Some(lines) => unit_alike(lines.unit, Self::largest(&self.newest_values(graph))),
            None => String::new(),
        };
    }

    /// What:
    ///     The line with the largest newest value,
    ///     or the first one when none has a value.
    /// Why:
    ///     A small graph has room for one name with its value.
    ///     The fullest disk and the hottest sensor are the ones to watch.
    pub fn highest_line(
        &self,
        graph: i32,
    ) -> usize {
        let values: Vec<f64> = self.newest_values(graph);
        let largest: f64 = Self::largest(&values);
        for (line, value) in values.iter().enumerate() {
            if *value >= largest {
                return line;
            }
        }
        return 0;
    }

    /// The span all graphs share as text.
    pub fn common_span_text(&self) -> String {
        return span_text(self.common_span());
    }

    /// The span of a graph as text.
    pub fn span_text(
        &self,
        graph: i32,
    ) -> String {
        return span_text(self.span(graph));
    }

    /// What:
    ///     The moment under the pointer,
    ///     when any line of the graph has a reading from then.
    ///     The program may not have run yet,
    ///     or the computer slept.
    fn moment_with_readings(
        &self,
        graph: i32,
        share: f32,
    ) -> Option<u64> {
        let lines: &Shown = self.shown(graph)?;
        let moment: u64 = moment_under(&self.read.history, self.span(graph), share)?;
        for line in 0..lines.lines.len() {
            if !value_at(lines, &self.read.history, line, moment).is_nan() {
                return Some(moment);
            }
        }
        return None;
    }

    /// Whether there are readings from the moment under the pointer.
    pub fn has_readings_under(
        &self,
        graph: i32,
        share: f32,
    ) -> bool {
        return self.moment_with_readings(graph, share).is_some();
    }

    /// What:
    ///     How many whole seconds before the newest reading the moment under the pointer was.
    ///     `share` is 0 at the left edge and 1 at the right one.
    /// Why:
    ///     Graphs can show different lengths of time,
    ///     so only the time itself says which places belong together.
    pub fn seconds_under(
        &self,
        graph: i32,
        share: f32,
    ) -> i32 {
        // `clamp` keeps a pointer beside the graph inside it.
        return ((1.0 - share.clamp(0.0, 1.0)) * self.span(graph) as f32).round() as i32;
    }

    /// What:
    ///     Where a graph shows the moment so many seconds before the newest reading,
    ///     from 0 at the left edge to 1 at the right one,
    ///     or -1 when that is further back than it reaches or nothing was read then.
    pub fn share_at(
        &self,
        graph: i32,
        seconds_ago: i32,
    ) -> f32 {
        /// What stands for no place.
        const NOWHERE: f32 = -1.0;
        let share: f32 = 1.0 - seconds_ago as f32 / self.span(graph) as f32;
        if share < 0.0 || !self.has_readings_under(graph, share) {
            return NOWHERE;
        }
        return share;
    }

    /// How long ago the moment under the pointer was.
    /// `share` is 0 at the left edge and 1 at the right one.
    pub fn age_text_under(
        &self,
        graph: i32,
        share: f32,
    ) -> String {
        // The number is never negative, so `unsigned_abs` only changes its type.
        return age_text(
            self.seconds_under(graph, share).unsigned_abs(),
            self.is_frozen(),
        );
    }

    /// What:
    ///     The value of a line under the pointer with its unit,
    ///     or the newest one when nothing was read then.
    pub fn text_under(
        &self,
        graph: i32,
        line: usize,
        share: f32,
    ) -> String {
        // `or` takes the second one where the first is `None`.
        let moment: Option<u64> = self
            .moment_with_readings(graph, share)
            .or(self.newest_moment());
        return self.text_at(graph, line, moment);
    }

    /// The sum of all lines under the pointer with its unit,
    /// or the newest one when nothing was read then.
    pub fn sum_text_under(
        &self,
        graph: i32,
        share: f32,
    ) -> String {
        let moment: Option<u64> = self
            .moment_with_readings(graph, share)
            .or(self.newest_moment());
        return self.sum_text_at(graph, moment);
    }

    /// What:
    ///     How many dots from the top a line stands under the pointer,
    ///     or -1 where it has a gap.
    pub fn down_under(
        &mut self,
        graph: i32,
        line: usize,
        share: f32,
        width: f32,
        height: f32,
    ) -> f32 {
        /// What stands for a gap.
        const GAP: f32 = -1.0;
        let span: u32 = self.span(graph);
        let top: f64 = match self.drawing(graph, width, height) {
            Some(drawing) => drawing.top,
            None => return GAP,
        };
        let (Some(lines), Some(moment)) = (
            self.shown(graph),
            moment_under(&self.read.history, span, share),
        ) else {
            return GAP;
        };
        if line >= lines.lines.len() {
            return GAP;
        }
        let value: f64 = if is_stacked(lines, line) {
            sum_at(lines, &self.read.history, line + 1, moment)
        } else {
            value_at(lines, &self.read.history, line, moment)
        };
        if value.is_nan() {
            return GAP;
        }
        return down(value, top, height);
    }

    /// What:
    ///     The line the pointer is at,
    ///     or `None` where none has a reading.
    ///     `at` counts dots from the top.
    ///     In a stack it is the one whose band the pointer is in,
    ///     and otherwise the nearest one.
    /// Why:
    ///     Colours alone do not tell twenty lines apart,
    ///     and some people see fewer of them.
    ///     A person points at a line and reads its name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lineUnder({ graph, share, at, width, height }: Args): number | undefined
    /// ```
    pub fn line_under(
        &mut self,
        graph: i32,
        share: f32,
        at: f32,
        width: f32,
        height: f32,
    ) -> Option<usize> {
        /// How close the pointer has to be to a line that lies over a stack.
        const TOUCHING: f32 = 4.0;
        let lines: &Shown = self.shown(graph)?;
        let is_a_stack: bool = lines.is_stacked;
        let mut counted: Vec<bool> = Vec::with_capacity(lines.lines.len());
        for line in &lines.lines {
            counted.push(line.is_counted);
        }
        let mut nearest: Option<usize> = None;
        let mut least: f32 = f32::MAX;
        let mut band: Option<usize> = None;
        for (line, is_in_the_stack) in counted.iter().enumerate() {
            let down: f32 = self.down_under(graph, line, share, width, height);
            if down < 0.0 {
                continue;
            }
            let distance: f32 = (down - at).abs();
            if is_a_stack && !is_in_the_stack && distance <= TOUCHING {
                return Some(line);
            }
            // The lines of a stack come lowest first, so the first one above the pointer has the band around it.
            if is_a_stack && *is_in_the_stack && band.is_none() && down <= at {
                band = Some(line);
            }
            if distance < least {
                least = distance;
                nearest = Some(line);
            }
        }
        return band.or(nearest);
    }

    /// What a graph belongs to when its title does not say it,
    /// like the model of a disk.
    pub fn about(
        &self,
        graph: i32,
    ) -> String {
        let Some(lines) = self.shown(graph) else {
            return String::new();
        };
        let mut text: &str = "";
        for (position, line) in lines.lines.iter().enumerate() {
            // A merged graph has several, and no single one describes it.
            if position > 0 && line.about != text {
                return String::new();
            }
            text = &line.about;
        }
        return text.to_string();
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "what_a_graph_says_tests.rs"]
mod tests;
