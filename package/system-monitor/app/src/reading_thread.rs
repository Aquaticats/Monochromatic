//! What:
//!     Reads every number once a second,
//!     beside the thread that draws.
//! Why:
//!     A disk that is slow to answer must not make the window stand still.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const startReading = (deliver: (moment: Moment) => void): Worker => ...;
//! ```

/// The readings of one second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Moment } from './what_was_read.ts';
/// ```
use crate::what_was_read::Moment;
/// The reader of everything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Everything } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Everything;
/// What:
///     `clock_gettime` asks one of the kernel's clocks,
///     and `ClockId::Boottime` is the one that keeps running while the computer sleeps.
/// Why:
///     The standard library's clocks stand still then,
///     or jump when someone sets the time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Not in Node: it reads the same stopped clock as `performance.now()`.
/// ```
use rustix::time::{
    ClockId,
    clock_gettime,
};
/// What:
///     A span of time.
/// Why:
///     The thread sleeps for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// The time between two readings.
const SECOND: Duration = Duration::from_secs(1);

/// What:
///     The time between the first two looks.
/// Why:
///     A speed needs two looks,
///     and nobody should wait a whole second for the first one.
///     The kernel counts a processor's time in hundredths of a second,
///     so in much less time a share would be a guess.
const FIRST_WAIT: Duration = Duration::from_millis(200);

/// The time since the computer started,
/// with the time it slept.
fn now() -> Duration {
    let time = clock_gettime(ClockId::Boottime);
    // Neither number is negative on this clock; `unsigned_abs` only changes the type.
    return Duration::new(time.tv_sec.unsigned_abs(), time.tv_nsec as u32);
}

/// What:
///     Reads once and tells what is new.
///     `lines_told` is how many lines were told before.
fn look(
    everything: &mut Everything,
    lines_told: &mut usize,
    skipped: u64,
    is_the_last_once_more: bool,
) -> Moment {
    let sheet = everything.read();
    let new_lines = sheet.lines()[*lines_told..].to_vec();
    *lines_told = sheet.lines().len();
    let readings = sheet.readings().to_vec();
    return Moment {
        new_lines,
        readings,
        missing: everything.take_missing(),
        skipped,
        is_the_last_once_more,
    };
}

/// What:
///     Reads everything once a second,
///     for as long as someone asks for the next reading.
/// Why:
///     Asking waits until the second is over,
///     so this belongs on a thread of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function* eachSecond(): AsyncGenerator<Moment> {
///   while (true) { yield look(); await sleep(untilNextSecond()); }
/// }
/// ```
#[derive(Default)]
pub struct EachSecond {
    /// Everything that can be read.
    everything: Everything,
    /// How many lines were told already.
    lines_told: usize,
    /// When the last reading was due,
    /// or `None` before the second look.
    due: Option<Duration>,
    /// Whether the first look is over.
    has_looked: bool,
}

/// What:
///     `Iterator` is what `for` asks for the next value,
///     like `[Symbol.iterator]`.
impl Iterator for EachSecond {
    /// What it hands out.
    type Item = Moment;

    /// Waits for the next second and reads.
    /// It never ends by itself.
    fn next(&mut self) -> Option<Moment> {
        if !self.has_looked {
            // Whatever has a number already is shown at once, and everything else takes its place.
            self.has_looked = true;
            return Some(look(&mut self.everything, &mut self.lines_told, 0, false));
        }
        let is_the_second_look: bool = self.due.is_none();
        let mut skipped: u64 = 0;
        let mut due: Duration;
        match self.due {
            None => {
                std::thread::sleep(FIRST_WAIT);
                due = now();
            }
            Some(last) => {
                due = last + SECOND;
                // `saturating_sub` gives zero when the time is already past.
                std::thread::sleep(due.saturating_sub(now()));
                // Whole seconds that went by without a reading: the computer slept, or was too busy.
                skipped = now().saturating_sub(due).as_secs();
                due += SECOND * u32::try_from(skipped).unwrap_or(u32::MAX);
            }
        }
        self.due = Some(due);
        return Some(look(
            &mut self.everything,
            &mut self.lines_told,
            skipped,
            is_the_second_look,
        ));
    }
}
