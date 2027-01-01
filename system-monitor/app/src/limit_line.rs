//! What:
//!     How close the newest readings of a graph are to a limit,
//!     and where that limit is.
//! Why:
//!     A line on the graph turns red and lights up when a reading comes close to its limit.
//!     One rule holds for every graph:
//!     it knows shares and nothing about memory,
//!     temperatures or clocks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type LimitLine = { turned: number; limit: number };
//! export const limitLine = ({ shown, history }: Args): LimitLine | undefined => ...;
//! ```

/// The past readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type History } from './history.ts';
/// ```
use crate::history::History;
/// The lines of a graph with what they share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Shown } from './shown_line.ts';
/// ```
use crate::shown_line::Shown;
/// The values of a graph at a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sumAt, valueAt } from './values_of_a_graph.ts';
/// ```
use crate::values_of_a_graph::{
    sum_at,
    value_at,
};

/// The share of its limit at which a reading starts to turn the line,
/// decided by the owner on 2026-12-26.
const STARTS_AT: f64 = 0.9;

/// The line of a graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LimitLine = { turned: number; limit: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LimitLine {
    /// How far it has turned red:
    /// 0 up to `STARTS_AT`,
    /// and 1 at the limit and above it.
    pub turned: f32,
    /// The limit,
    /// in the unit of the graph.
    pub limit: f64,
}

/// How far a reading at this share of its limit turns the line.
fn turned_at(share: f64) -> f32 {
    return ((share - STARTS_AT) / (1.0 - STARTS_AT)).clamp(0.0, 1.0) as f32;
}

/// What:
///     The line for the newest reading that is closest to its limit,
///     or `None` for a graph without a limit or without a newest reading.
///     Lines on top of each other fill one limit together.
///     A missing reading is close to nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limitLine = ({ shown, history }: Args): LimitLine | undefined => ...;
/// ```
pub fn limit_line(
    shown: &Shown,
    history: &History,
) -> Option<LimitLine> {
    let newest: u64 = history.moments().checked_sub(1)?;
    // Each pair is a value and its limit.
    let mut readings: Vec<(f64, f64)> = Vec::new();
    if shown.is_stacked
        && let Some(limit) = shown.top
    {
        readings.push((sum_at(shown, history, shown.lines.len(), newest), limit));
    }
    for (line, one) in shown.lines.iter().enumerate() {
        if shown.is_stacked && one.is_counted {
            continue;
        }
        if let Some(limit) = one.limit {
            readings.push((value_at(shown, history, line, newest), limit));
        }
    }
    let mut closest: Option<(f64, f64)> = None;
    for (value, limit) in readings {
        if value.is_nan() || limit <= 0.0 {
            continue;
        }
        let share: f64 = value / limit;
        let is_closer: bool = match closest {
            Some((most, _limit)) => share > most,
            None => true,
        };
        if is_closer {
            closest = Some((share, limit));
        }
    }
    let (share, limit) = closest?;
    return Some(LimitLine {
        turned: turned_at(share),
        limit,
    });
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "limit_line_tests.rs"]
mod tests;
