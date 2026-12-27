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

/// The description of a line and what its graph shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FirstGraph, type Line, Shows, type Unit } from './a_line.ts';
/// ```
use crate::a_line::{
    FirstGraph,
    Line,
    Shows,
    Unit,
};
/// A chip that is asked on a thread of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Numbers, Question } from './asking_a_slow_device.ts';
/// ```
use crate::asking_a_slow_device::{
    Numbers,
    Question,
};
/// Where the kernel's files are,
/// and the readers of small files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KernelFolders, namesIn, textIn } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::{
    KernelFolders,
    names_in,
    text_in,
};
/// The names of graphics cards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CardNames } from './graphics_cards.ts';
/// ```
use crate::graphics_cards::CardNames;
/// How hot a processor may get.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { highestTemperature } from './highest_temperature_of_a_processor.ts';
/// ```
use crate::highest_temperature_of_a_processor::highest_temperature;
/// The highest number of a sensor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type AskedSensor, limitOf } from './limit_of_a_sensor.ts';
/// ```
use crate::limit_of_a_sensor::{
    AskedSensor,
    limit_of,
};
/// What a chip is called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Chip, chipsIn, type Owner } from './sensor_chip.ts';
/// ```
use crate::sensor_chip::{
    Chip,
    Owner,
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
///     `Duration` is a span of time and `Instant` a moment on a clock that never goes back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     How long one look waits for all chips together.
/// Why:
///     On 2026-12-26 ten chips of a desktop answered in 6 ms one after the other,
///     the slowest of them in 2 ms,
///     and a whole look may take 100 ms (`everything_tests.rs`).
///     This leaves a busy computer time to answer
///     and the look half of its time.
const LONGEST_WAIT: Duration = Duration::from_millis(50);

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
    /// What:
    ///     The highest number it may reach,
    ///     or `None` when nobody tells one.
    /// Why:
    ///     It is read once,
    ///     when the chip is found:
    ///     a second file for each sensor would double the time of a look.
    limit: Option<f64>,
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
/// class Sensors { #folders: string[] = []; #chips: AskedChip[] = []; #longestWait = 50; }
/// ```
#[derive(Debug)]
pub struct Sensors {
    /// The chips' folders at the last look.
    folders: Vec<String>,
    /// The chips themselves.
    chips: Vec<AskedChip>,
    /// How long a look waits for all of them together.
    longest_wait: Duration,
}

/// `Sensors::default()` makes a reader that has not looked yet.
impl Default for Sensors {
    /// No chips,
    /// and the usual wait.
    fn default() -> Self {
        return Self {
            folders: Vec::new(),
            chips: Vec::new(),
            longest_wait: LONGEST_WAIT,
        };
    }
}

/// What:
///     The sensors of one chip,
///     and the question that reads all of them.
/// Why:
///     A chip answers one read after the other,
///     so it is the chip that can be slow and not a single sensor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AskedChip = { sensors: Sensor[]; question: Question };
/// ```
#[derive(Debug)]
struct AskedChip {
    /// Its sensors.
    sensors: Vec<Sensor>,
    /// Reads their files,
    /// in the same order.
    question: Question,
}

/// Puts one number of a chip on the sheet,
/// unless it is no measurement.
fn put(
    sensor: &Sensor,
    number: f64,
    sheet: &mut Sheet,
) {
    let value: f64 = number / sensor.divide;
    if sensor.line.unit == Unit::Celsius && !MEASURABLE.contains(&value) {
        return;
    }
    // A connector without a fan reads 0 for ever; a fan that spun once keeps its line.
    if value == 0.0 && !sensor.shown_at_zero && !sheet.knows(&sensor.line.key) {
        return;
    }
    sheet.put(
        sensor.line.clone(),
        Reading {
            value,
            top: sensor.limit,
        },
    );
}

/// What the kernel calls the clock speed of a graphics card's memory.
const MEMORY_CLOCK: &str = "mclk";

/// What:
///     The graph a kind of sensor starts in.
/// Why:
///     The memory of a graphics card stays at its highest clock speed for hours,
///     and a graph shows only the limit that is closest.
///     In one graph with the core it would hide how close the core is to its own.
///     It says which of a few steps the driver has chosen and not how busy the memory is,
///     so its graph starts hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstGraph = ({ chip, unit, label }: { chip: Chip; unit: Unit; label?: string }): FirstGraph => ...;
/// ```
fn first_graph(
    chip: &Chip,
    unit: Unit,
    label: Option<&str>,
) -> FirstGraph {
    let (what, title, shows) = match unit {
        // Most graphs are too small for the whole word.
        Unit::Celsius => ("temperature", "temp", Shows::Temperature),
        Unit::TurnsPerMinute => ("fan", "fans", Shows::Fan),
        Unit::Watts => ("power", "power", Shows::Power),
        _ if label == Some(MEMORY_CLOCK) => ("memory-clock", "mem clock", Shows::MemoryClock),
        _ => ("clock", "clock", Shows::Clock),
    };
    return FirstGraph {
        key: format!("{what}/{}", chip.key),
        title: format!("{} {title}", chip.title),
        stacked: false,
        starts_hidden: shows == Shows::MemoryClock,
        place: chip.place(shows),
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
        MEMORY_CLOCK => "Memory".to_string(),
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
    of_the_processor: Option<f64>,
) -> Vec<Sensor> {
    let mut found: Vec<Sensor> = Vec::new();
    // `matches!` tells whether a value is of one kind, whatever it carries.
    let is_graphics: bool = matches!(chip.owner, Owner::GraphicsCard(_));
    let files: Vec<String> = names_in(folder);
    for kind in &KINDS {
        // Power and clock speeds of other chips are those of the processor's own counters or of a charger.
        if matches!(kind.unit, Unit::Watts | Unit::Megahertz) && !is_graphics {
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
            let graph: FirstGraph = first_graph(chip, kind.unit, label.as_deref());
            found.push(Sensor {
                file,
                divide: kind.divide,
                shown_at_zero: is_graphics,
                limit: limit_of(&AskedSensor {
                    folder,
                    prefix: kind.prefix,
                    number,
                    label: label.as_deref(),
                    divide: kind.divide,
                    // The limit of the processor counts only for the chip on it.
                    of_the_processor: if chip.owner == Owner::Processor {
                        of_the_processor
                    } else {
                        None
                    },
                }),
                line: Line {
                    key: format!("sensor/{}/{}{number}", chip.key, kind.prefix),
                    name: sensor_name(label, kind.prefix, number),
                    about: chip.about.clone(),
                    unit: kind.unit,
                    adds_up_to: (kind.unit == Unit::Watts).then_some(POWER),
                    shares_of_the_whole: 1,
                    is_used_space: false,
                    is_headline: false,
                    first_graph: graph,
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
    ///     A chip that does not answer in time leaves a gap,
    ///     and its answer counts at the next look.
    pub fn read(
        &mut self,
        folders: &KernelFolders,
        cards: &CardNames,
        sheet: &mut Sheet,
    ) {
        let all: PathBuf = folders.sys.join("class/hwmon");
        let chips: Vec<String> = names_in(&all);
        if chips != self.folders {
            self.chips.clear();
            // The text is empty when it cannot be read, and an empty text names no processor.
            let cpuinfo: String =
                std::fs::read_to_string(folders.proc.join("cpuinfo")).unwrap_or_default();
            let of_the_processor: Option<f64> = highest_temperature(&cpuinfo);
            for (folder, chip) in chips_in(&all, &chips, cards) {
                let sensors: Vec<Sensor> = sensors_of(&folder, &chip, of_the_processor);
                if sensors.is_empty() {
                    continue;
                }
                let mut files: Vec<PathBuf> = Vec::with_capacity(sensors.len());
                for sensor in &sensors {
                    files.push(sensor.file.clone());
                }
                self.chips.push(AskedChip {
                    sensors,
                    question: Question::about(files),
                });
            }
            self.folders = chips;
        }
        // All chips are asked before the first answer is waited for, so they work at the same time.
        let mut late: Vec<Option<Numbers>> = Vec::with_capacity(self.chips.len());
        for chip in &mut self.chips {
            late.push(chip.question.take_late());
            chip.question.ask();
        }
        let until: Instant = Instant::now() + self.longest_wait;
        for (chip, earlier) in self.chips.iter_mut().zip(late) {
            // `or` takes the late answer only when there is no fresh one.
            let Some(numbers) = chip.question.answer_by(until).or(earlier) else {
                tracing::debug!(chip = ?chip.question, "a sensor chip did not answer in time");
                continue;
            };
            for (sensor, number) in chip.sensors.iter().zip(numbers) {
                if let Some(known) = number {
                    put(sensor, known, sheet);
                }
            }
        }
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "sensors_tests.rs"]
mod tests;
