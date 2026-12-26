//! What:
//!     The temperatures,
//!     fans,
//!     power and clock speeds that sensor chips report.
//! Why:
//!     `sysinfo` reads temperatures too,
//!     but keeps one of two sensors with the same name,
//!     so a second graphics card or memory module would be missing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Sensors { read({ folders, names, sheet }): void }
//! ```

/// The description of a line and the places of the groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FirstGraph, type Line, type Unit, place } from './a_line.ts';
/// ```
use crate::a_line::{
    FirstGraph,
    Line,
    Unit,
    place,
};
/// Where the kernel's files are,
/// and the readers of small files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KernelFolders, namesIn, numberIn, textIn } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::{
    KernelFolders,
    names_in,
    number_in,
    text_in,
};
/// The names of graphics cards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CardNames } from './graphics_cards.ts';
/// ```
use crate::graphics_cards::CardNames;
/// What a chip is called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Chip, type ChipKind, chipsIn } from './sensor_chip.ts';
/// ```
use crate::sensor_chip::{
    Chip,
    ChipKind,
    chips_in,
};
/// The sheet the readings go to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Reading, type Sheet } from './sheet_of_readings.ts';
/// ```
use crate::sheet_of_readings::{
    Reading,
    Sheet,
};
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///     Each sensor is a file that is read again every second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     Temperatures outside this range are not measured:
///     chips answer with such numbers for a sensor nobody connected.
///     `RangeInclusive` is a pair of a lowest and a highest value.
const MEASURABLE: std::ops::RangeInclusive<f64> = -40.0..=150.0;

/// What adding up the power of graphics cards gives.
const POWER: &str = "power of graphics cards";

/// What:
///     A kind of number a chip has,
///     as the kernel spells it.
/// Why:
///     The kernel names files `temp1_input`,
///     `fan2_input` and so on,
///     each kind in a small unit of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kind = { prefix: string; endings: string[]; unit: Unit; divide: number };
/// ```
struct Kind {
    /// The start of the file's name.
    prefix: &'static str,
    /// The ends the value's file can have;
    /// the first that exists is taken.
    endings: [&'static str; 2],
    /// What the number counts.
    unit: Unit,
    /// How many of the kernel's units make one of ours.
    divide: f64,
}

/// The kinds that are read.
const KINDS: [Kind; 4] = [
    Kind {
        prefix: "temp",
        endings: ["_input", "_input"],
        unit: Unit::Celsius,
        divide: 1_000.0,
    },
    Kind {
        prefix: "fan",
        endings: ["_input", "_input"],
        unit: Unit::TurnsPerMinute,
        divide: 1.0,
    },
    Kind {
        prefix: "power",
        endings: ["_average", "_input"],
        unit: Unit::Watts,
        divide: 1_000_000.0,
    },
    Kind {
        prefix: "freq",
        endings: ["_input", "_input"],
        unit: Unit::Megahertz,
        divide: 1_000_000.0,
    },
];

/// One sensor:
/// the file with its number and the line it belongs to.
#[derive(Debug)]
struct Sensor {
    /// The file.
    file: PathBuf,
    /// How many of the file's units make one of the line's.
    divide: f64,
    /// The line.
    line: Line,
    /// Whether the line may be shown while the number is 0.
    shown_at_zero: bool,
}

/// What:
///     The sensors found and the chips they were found on.
/// Why:
///     Looking through every folder each second would cost ten times as much as reading the numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Sensors { #chips: string[] = []; #sensors: Sensor[] = []; }
/// ```
#[derive(Debug, Default)]
pub struct Sensors {
    /// The chips' folders at the last look.
    chips: Vec<String>,
    /// Their sensors.
    sensors: Vec<Sensor>,
}

/// What:
///     The graph a kind of sensor starts in.
fn first_graph(
    chip: &Chip,
    unit: Unit,
) -> FirstGraph {
    let (what, title, group) = match unit {
        // Most graphs are too small for the whole word.
        Unit::Celsius => ("temperature", "temp", place::TEMPERATURE),
        Unit::TurnsPerMinute => ("fan", "fans", place::FAN),
        Unit::Watts => ("power", "power", place::GRAPHICS_POWER),
        _ => ("clock", "clock", place::GRAPHICS_CLOCK),
    };
    return FirstGraph {
        key: format!("{what}/{}", chip.key),
        title: format!("{} {title}", chip.title),
        stacked: false,
        // The processor comes first, then the graphics cards, then everything else.
        place: group
            + match chip.kind {
                ChipKind::Processor => 0,
                ChipKind::Graphics => 1,
                ChipKind::Other => 2,
            },
    };
}

/// What:
///     A sensor's own name as a person reads it.
/// Why:
///     Graphics cards call their clocks `sclk` and `mclk`,
///     and many chips give their sensors no name at all.
fn sensor_name(
    label: Option<String>,
    prefix: &str,
    number: &str,
) -> String {
    let Some(text) = label else {
        return match prefix {
            "fan" => format!("Fan {number}"),
            "power" => "Power".to_string(),
            _ => format!("Sensor {number}"),
        };
    };
    return match text.as_str() {
        "sclk" => "Core".to_string(),
        "mclk" => "Memory".to_string(),
        "mem" => "Memory".to_string(),
        "edge" => "Edge".to_string(),
        "junction" => "Hottest spot".to_string(),
        "PPT" => "Power".to_string(),
        _ => text,
    };
}

/// Every sensor of one chip.
fn sensors_of(
    folder: &Path,
    chip: &Chip,
) -> Vec<Sensor> {
    let mut found: Vec<Sensor> = Vec::new();
    let files: Vec<String> = names_in(folder);
    for kind in &KINDS {
        // Power and clock speeds of other chips are those of the processor's own counters or of a charger.
        if matches!(kind.unit, Unit::Watts | Unit::Megahertz) && chip.kind != ChipKind::Graphics {
            continue;
        }
        let mut numbers: Vec<&str> = Vec::new();
        for file in &files {
            // `strip_prefix` gives the rest after the prefix, or `None`; `split_once` cuts at the first `_`.
            let Some(rest) = file.strip_prefix(kind.prefix) else {
                continue;
            };
            let Some((number, ending)) = rest.split_once('_') else {
                continue;
            };
            if kind.endings.contains(&format!("_{ending}").as_str()) && !numbers.contains(&number) {
                numbers.push(number);
            }
        }
        for number in numbers {
            let mut file: PathBuf = PathBuf::new();
            for ending in kind.endings {
                file = folder.join(format!("{}{number}{ending}", kind.prefix));
                if file.exists() {
                    break;
                }
            }
            let label: Option<String> =
                text_in(&folder.join(format!("{}{number}_label", kind.prefix)));
            found.push(Sensor {
                file,
                divide: kind.divide,
                shown_at_zero: chip.kind == ChipKind::Graphics,
                line: Line {
                    key: format!("sensor/{}/{}{number}", chip.key, kind.prefix),
                    name: sensor_name(label, kind.prefix, number),
                    about: chip.about.clone(),
                    unit: kind.unit,
                    adds_up_to: (kind.unit == Unit::Watts).then_some(POWER),
                    shares_of_the_whole: 1,
                    is_used_space: false,
                    is_headline: false,
                    first_graph: first_graph(chip, kind.unit),
                },
            });
        }
    }
    return found;
}

/// The methods of the reader.
impl Sensors {
    /// What:
    ///     Reads every sensor,
    ///     and looks for new ones when the chips changed.
    ///     `cards` holds the names of graphics cards by the address of their slot.
    pub fn read(
        &mut self,
        folders: &KernelFolders,
        cards: &CardNames,
        sheet: &mut Sheet,
    ) {
        let all: PathBuf = folders.sys.join("class/hwmon");
        let chips: Vec<String> = names_in(&all);
        if chips != self.chips {
            self.sensors.clear();
            for (folder, chip) in chips_in(&all, &chips, cards) {
                // `extend` appends every element of another list.
                self.sensors.extend(sensors_of(&folder, &chip));
            }
            self.chips = chips;
        }
        for sensor in &self.sensors {
            let Some(number) = number_in(&sensor.file) else {
                continue;
            };
            let value: f64 = number / sensor.divide;
            if sensor.line.unit == Unit::Celsius && !MEASURABLE.contains(&value) {
                continue;
            }
            // A connector without a fan reads 0 for ever; a fan that spun once keeps its line.
            if value == 0.0 && !sensor.shown_at_zero && !sheet.knows(&sensor.line.key) {
                continue;
            }
            sheet.put(
                sensor.line.clone(),
                Reading {
                    value,
                    top: None,
                },
            );
        }
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "sensors_tests.rs"]
mod tests;
