//! What:
//!     The highest number a sensor of a chip may reach,
//!     where the computer tells one.
//! Why:
//!     A temperature only says something beside the one at which the device slows down or switches off.
//!     Nothing is guessed:
//!     a sensor nobody gives a limit for has none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const limitOf = (sensor: AskedSensor): number | undefined => ...;
//! ```

/// The readers of small files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { namesIn, numberIn, textIn } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::{
    names_in,
    number_in,
    text_in,
};
/// What:
///     `Path` is a borrowed path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The folder of a chip is only looked into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// What the kernel calls the temperature that fans follow.
const FOR_FANS: &str = "Tctl";

/// What the kernel calls the real temperature of a processor
/// when the one for fans is another.
const REAL: &str = "Tdie";

/// What:
///     One sensor and where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AskedSensor = { folder: string; prefix: string; number: string; label?: string; divide: number; ofTheProcessor?: number };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct AskedSensor<'a> {
    /// The folder of its chip.
    pub folder: &'a Path,
    /// The start of its files' names,
    /// like `temp`.
    pub prefix: &'a str,
    /// Its number on the chip.
    pub number: &'a str,
    /// What the kernel calls it.
    pub label: Option<&'a str>,
    /// How many of the kernel's units make one of ours.
    pub divide: f64,
    /// The highest temperature of the processor when the chip is on it.
    pub of_the_processor: Option<f64>,
}

/// Whether a sign is something else than one of the ten digits.
fn is_no_digit(sign: char) -> bool {
    return !sign.is_ascii_digit();
}

/// What:
///     The fastest of the clock speeds a graphics card can choose from,
///     in megahertz.
///     The kernel lists them from slow to fast,
///     one in a row like `2: 2356Mhz *`.
fn fastest_in(levels: &str) -> Option<f64> {
    let last: &str = levels.lines().last()?;
    let (_number, speed) = last.split_once(':')?;
    // What stands before the unit is the number.
    let digits: &str = speed.trim().split(is_no_digit).next()?;
    return digits.parse::<f64>().ok();
}

/// Whether a chip tells the real temperature of the processor beside the one for fans.
fn tells_the_real_one(folder: &Path) -> bool {
    for name in names_in(folder) {
        if name.ends_with("_label") && text_in(&folder.join(&name)).as_deref() == Some(REAL) {
            return true;
        }
    }
    return false;
}

/// The number in one of the sensor's own files,
/// in the unit of its line.
fn told_in(
    sensor: &AskedSensor,
    ending: &str,
) -> Option<f64> {
    let file: String = format!("{}{}_{ending}", sensor.prefix, sensor.number);
    return Some(number_in(&sensor.folder.join(file))? / sensor.divide);
}

/// The fastest clock speed of the part of a graphics card the sensor is on.
fn fastest_of(sensor: &AskedSensor) -> Option<f64> {
    let file: String = format!("device/pp_dpm_{}", sensor.label?);
    return fastest_in(&text_in(&sensor.folder.join(file))?);
}

/// What:
///     The limit of a temperature:
///     where the device switches off or slows down.
/// Why:
///     On some processors the temperature for fans is higher than the real one by a fixed number,
///     and the processor's limit counts for the real one.
fn hottest(sensor: &AskedSensor) -> Option<f64> {
    if let Some(told) = told_in(sensor, "crit") {
        return Some(told);
    }
    if sensor.label == Some(FOR_FANS) && tells_the_real_one(sensor.folder) {
        return None;
    }
    return sensor.of_the_processor;
}

/// What:
///     The limit of a sensor in the unit of its line,
///     or `None` when nobody tells one.
///     Some devices answer with 0 for a limit they do not have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limitOf = (sensor: AskedSensor): number | undefined => ...;
/// ```
pub fn limit_of(sensor: &AskedSensor) -> Option<f64> {
    let told: Option<f64> = match sensor.prefix {
        "temp" => hottest(sensor),
        "fan" => told_in(sensor, "max"),
        "power" => told_in(sensor, "cap"),
        _ => fastest_of(sensor),
    };
    return match told {
        Some(limit) if limit > 0.0 => Some(limit),
        _ => None,
    };
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "limit_of_a_sensor_tests.rs"]
mod tests;
