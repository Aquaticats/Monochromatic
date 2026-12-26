//! What:
//!     How many programs want to run,
//!     and how much of each second they waited for the processor,
//!     memory or a disk.
//! Why:
//!     A processor at 100 percent can be busy or hopelessly behind;
//!     these two numbers tell the difference.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class LoadAndPressure { read({ folders, seconds, sheet }): void }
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
/// Where the kernel's files are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KernelFolders } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::KernelFolders;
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
/// Counters into speeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Counters } from './speed_from_a_counter.ts';
/// ```
use crate::speed_from_a_counter::Counters;
/// What:
///     `procfs` reads the files of `/proc`.
///     `LoadAverage` is `/proc/loadavg`;
///     `MemoryPressure` is a file of `/proc/pressure` with a line for `some` and one for `full`.
///     `FromRead` is the interface their `from_file` belongs to.
/// Why:
///     The processor's pressure file has the same two lines as the memory's,
///     so the type for memory reads all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No such package on npm; `readFileSync('/proc/loadavg', 'utf8').split(' ')`.
/// ```
use procfs::{
    FromRead,
    LoadAverage,
    MemoryPressure,
};

/// The microseconds of one second;
/// the kernel counts waiting in them.
const MICROSECONDS: f64 = 1_000_000.0;

/// The largest percentage.
const WHOLE: f64 = 100.0;

/// What:
///     The counters of the time spent waiting.
/// Why:
///     The kernel also offers averages over 10 seconds and longer.
///     The counter gives the exact share of each second,
///     so a short stall is as tall as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LoadAndPressure { #waited = new Counters(); }
/// ```
#[derive(Debug, Default)]
pub struct LoadAndPressure {
    /// The time waited,
    /// by file and line.
    waited: Counters,
}

/// Writes the three averages of the load.
fn read_load(
    folders: &KernelFolders,
    sheet: &mut Sheet,
) {
    let load: LoadAverage = match LoadAverage::from_file(folders.proc.join("loadavg")) {
        Ok(read) => read,
        Err(error) => {
            tracing::debug!(%error, "the load could not be read");
            return;
        }
    };
    for (key, name, value) in [
        ("load/1", "1 minute", load.one),
        ("load/5", "5 minutes", load.five),
        ("load/15", "15 minutes", load.fifteen),
    ] {
        sheet.put(
            Line {
                key: key.to_string(),
                name: name.to_string(),
                about: "Programs that run or wait to run, averaged".to_string(),
                unit: Unit::Tasks,
                adds_up_to: None,
                shares_of_the_whole: 1,
                is_used_space: false,
                // The other two are the past of this one.
                is_headline: key == "load/1",
                first_graph: FirstGraph {
                    key: "load".to_string(),
                    title: "Load".to_string(),
                    stacked: false,
                    place: place::LOAD,
                },
            },
            Reading {
                // `f64::from` widens the smaller number type without losing anything.
                value: f64::from(value),
                top: None,
            },
        );
    }
}

/// The methods of the reader.
impl LoadAndPressure {
    /// What:
    ///     Reads the load and the three pressures.
    ///     `seconds` is the time since the last call.
    /// Why:
    ///     A kernel can be built without pressure files,
    ///     and still has a load.
    pub fn read(
        &mut self,
        folders: &KernelFolders,
        seconds: f64,
        sheet: &mut Sheet,
    ) {
        read_load(folders, sheet);
        for (position, (file, title)) in [
            ("cpu", "Processor pressure"),
            ("memory", "Memory pressure"),
            ("io", "Disk pressure"),
        ]
        .into_iter()
        .enumerate()
        {
            self.read_pressure(folders, seconds, sheet, file, title, position as u32);
        }
    }

    /// One file of `/proc/pressure`.
    fn read_pressure(
        &mut self,
        folders: &KernelFolders,
        seconds: f64,
        sheet: &mut Sheet,
        file: &str,
        title: &str,
        position: u32,
    ) {
        let path: std::path::PathBuf = folders.proc.join("pressure").join(file);
        let pressure: MemoryPressure = match MemoryPressure::from_file(path) {
            Ok(read) => read,
            Err(error) => {
                tracing::debug!(%error, file, "a pressure file could not be read");
                return;
            }
        };
        for (kind, name, total) in [
            ("some", "Some waited", pressure.some.total),
            ("full", "All waited", pressure.full.total),
        ] {
            let key: String = format!("pressure/{file}/{kind}");
            let Some(waited) = self.waited.per_second(&key, total, seconds) else {
                continue;
            };
            sheet.put(
                Line {
                    key,
                    name: name.to_string(),
                    about: "The share of each second in which programs could not go on".to_string(),
                    unit: Unit::Percent,
                    adds_up_to: None,
                    shares_of_the_whole: 1,
                    is_used_space: false,
                    // Whenever all waited, some did too.
                    is_headline: kind == "some",
                    first_graph: FirstGraph {
                        key: format!("pressure/{file}"),
                        title: title.to_string(),
                        stacked: false,
                        place: place::PRESSURE + position,
                    },
                },
                Reading {
                    // The counter and the clock are read a moment apart, so a full second can come out a little above 100.
                    value: (waited / MICROSECONDS * WHOLE).min(WHOLE),
                    top: Some(WHOLE),
                },
            );
        }
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "load_and_pressure_tests.rs"]
mod tests;
