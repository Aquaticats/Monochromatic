//! What:
//!     The readings of one second as they come,
//!     and all readings that are kept.
//! Why:
//!     A frozen view shows one set of readings while another goes on behind it,
//!     and both are written down in the same way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Moment = { newLines: Line[]; readings: (Reading | undefined)[]; missing?: string; skipped: number };
//! export class WhatWasRead { writeDown(moment: Moment): boolean; }
//! ```

/// The past readings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { History } from './history.ts';
/// ```
use crate::history::History;
/// The description of a line and a reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Line, type Reading } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::{
    Line,
    Reading,
};

/// What:
///     The readings of one second,
///     as they come from the thread that reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Moment = { newLines: Line[]; readings: (Reading | undefined)[]; missing?: string; skipped: number };
/// ```
#[derive(Clone, Debug, Default)]
pub struct Moment {
    /// Lines that were not there before,
    /// in the order of their positions.
    pub new_lines: Vec<Line>,
    /// The readings of all lines,
    /// by position.
    pub readings: Vec<Option<Reading>>,
    /// Why something this computer has cannot be shown,
    /// told once.
    pub missing: Option<String>,
    /// How many seconds passed without a reading before this one.
    pub skipped: u64,
    /// What:
    ///     Whether this is the last moment once more,
    ///     with numbers that were missing in it.
    /// Why:
    ///     The very first look knows no speeds.
    ///     The second one follows long before the first second is over,
    ///     and is no second of its own.
    pub is_the_last_once_more: bool,
}

/// What:
///     The readings that are kept.
///     `Clone` allows to make a copy with `.clone()`,
///     which is what a frozen view needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatWasRead = { history: History; tops: (number | undefined)[] };
/// ```
#[derive(Clone, Debug)]
pub struct WhatWasRead {
    /// The values.
    pub history: History,
    /// The newest natural end of each line's scale,
    /// by position.
    pub tops: Vec<Option<f64>>,
}

/// The methods of the readings.
impl WhatWasRead {
    /// Nothing yet,
    /// with room for this many seconds.
    pub fn new(seconds: usize) -> Self {
        return Self {
            history: History::new(seconds),
            tops: Vec::new(),
        };
    }

    /// What:
    ///     Writes the readings of one second down.
    ///     The answer says whether a natural end changed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeDown(moment: Moment): boolean
    /// ```
    pub fn write_down(
        &mut self,
        moment: &Moment,
    ) -> bool {
        self.history.skip(moment.skipped);
        let mut values: Vec<Option<f64>> = Vec::with_capacity(moment.readings.len());
        for reading in &moment.readings {
            let mut value: Option<f64> = None;
            if let Some(known) = reading {
                value = Some(known.value);
            }
            values.push(value);
        }
        if moment.is_the_last_once_more {
            self.history.replace_the_newest(values);
        } else {
            self.history.push(values);
        }
        // `resize` makes the list as long as the readings and fills new places with `None`.
        self.tops
            .resize(self.tops.len().max(moment.readings.len()), None);
        let mut has_new_tops: bool = false;
        for (known, reading) in self.tops.iter_mut().zip(&moment.readings) {
            // A line without a reading keeps the end it had.
            if let Some(newest) = reading
                && newest.top != *known
            {
                *known = newest.top;
                has_new_tops = true;
            }
        }
        return has_new_tops;
    }
}
