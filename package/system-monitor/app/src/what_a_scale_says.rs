//! What:
//!     The numbers beside a graph,
//!     and how much room they need.
//! Why:
//!     The lines start right behind the numbers,
//!     and must not move each time a number gets longer or shorter.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Methods of `Monitor`, in a file of their own:
//! scaleText({ graph, share, width, height }: Args): string;
//! roomForTheScale(graph: number): string;
//! ```

/// Numbers as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOTHING, canOutgrowItsRoom, roomOnAScale, written } from './amounts.ts';
/// ```
use crate::amounts::{
    NOTHING,
    can_outgrow_its_room,
    room_on_a_scale,
    written,
};
/// The state of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Monitor } from './monitor.ts';
/// ```
use crate::monitor::Monitor;
/// The number at the top of a graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { topOfTheScale } from './values_of_a_graph.ts';
/// ```
use crate::values_of_a_graph::top_of_the_scale;
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// The number in the middle of a scale is this share of the one at its top.
const HALF: f64 = 0.5;

/// What a scale says.
impl Monitor {
    /// A share of the number at the top of a graph,
    /// with its unit.
    /// The bottom is 0 in every unit.
    pub fn scale_text(
        &mut self,
        graph: i32,
        share: f32,
        width: f32,
        height: f32,
    ) -> String {
        let unit: Unit = match self.shown(graph) {
            Some(lines) => lines.unit,
            None => return NOTHING.to_string(),
        };
        if share <= 0.0 {
            return "0".to_string();
        }
        return match self.drawing(graph, width, height) {
            Some(drawing) => written(unit, drawing.top * f64::from(share)),
            None => String::new(),
        };
    }

    /// What:
    ///     A text as long as the longest number beside a graph,
    ///     which is the usual length unless a number has outgrown it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// roomForTheScale(graph: number): string
    /// ```
    pub fn room_for_the_scale(
        &self,
        graph: i32,
    ) -> String {
        let Some(lines) = self.shown(graph) else {
            return String::new();
        };
        let mut longest: String = room_on_a_scale(lines.unit).to_string();
        if !can_outgrow_its_room(lines.unit) {
            return longest;
        }
        let top: f64 = top_of_the_scale(lines, &self.read.history, self.span(graph));
        for number in [top, top * HALF] {
            let text: String = written(lines.unit, number);
            if text.chars().count() > longest.chars().count() {
                longest = text;
            }
        }
        return longest;
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "what_a_scale_says_tests.rs"]
mod tests;
