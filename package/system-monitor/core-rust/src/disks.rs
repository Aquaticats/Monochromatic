//! What:
//!     The speed of each disk and how many operations it does.
//! Why:
//!     The kernel lists partitions,
//!     loop devices and mapped devices beside the disks.
//!     Counting those too would show the same bytes two or three times.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Disks { read({ folders, seconds, sheet }): void }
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
/// and the reader of a small file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KernelFolders, textIn } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::{
    KernelFolders,
    text_in,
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
/// Counters into speeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Counters } from './speed_from_a_counter.ts';
/// ```
use crate::speed_from_a_counter::Counters;
/// What:
///     `DiskStats` is `/proc/diskstats`,
///     and `DiskStat` one of its lines.
///     `FromRead` is the interface `from_file` belongs to.
/// Why:
///     The file's columns have no names of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No such package on npm; you would split the lines of `/proc/diskstats` yourself.
/// ```
use procfs::{
    DiskStat,
    DiskStats,
    FromRead,
};
/// What:
///     `HashMap` is the standard library's `Map`.
/// Why:
///     The model of a disk is looked up by the disk's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<string, string>()`.
/// ```
use std::collections::HashMap;

/// The bytes of a sector in `/proc/diskstats`,
/// whatever the disk's own sectors are.
const SECTOR: u64 = 512;

/// What adding up disk speeds gives.
const BYTES_MOVED: &str = "bytes moved by disks";

/// What adding up disk operations gives.
const OPERATIONS: &str = "operations of disks";

/// What:
///     The counters of the disks and their models.
///     `Option<String>` as the value remembers "this is not a disk" too.
/// Why:
///     Whether a name is a disk and what model it is does not change,
///     so each is asked once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Disks { #counters = new Counters(); #models = new Map<string, string | undefined>(); }
/// ```
#[derive(Debug, Default)]
pub struct Disks {
    /// The counters,
    /// by the key of their line.
    counters: Counters,
    /// The model of each disk,
    /// or `None` for a name that is not a disk of its own.
    models: HashMap<String, Option<String>>,
}

/// What:
///     The model of a disk,
///     or `None` when the name is a partition or a device made of others.
/// Why:
///     Only a real disk,
///     or one a virtual machine takes for real,
///     has a `device` beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modelOf(folders: KernelFolders, name: string): string | undefined
/// ```
fn model_of(
    folders: &KernelFolders,
    name: &str,
) -> Option<String> {
    // The kernel writes `/` in a device's name as `!`.
    let folder: std::path::PathBuf = folders.sys.join("block").join(name.replace('/', "!"));
    if !folder.join("device").exists() {
        return None;
    }
    // `unwrap_or_default` gives empty text when there is no model to read.
    return Some(text_in(&folder.join("device/model")).unwrap_or_default());
}

/// The methods of the reader.
impl Disks {
    /// What:
    ///     Reads every disk.
    ///     `seconds` is the time since the last call.
    pub fn read(
        &mut self,
        folders: &KernelFolders,
        seconds: f64,
        sheet: &mut Sheet,
    ) {
        let disks: DiskStats = match DiskStats::from_file(folders.proc.join("diskstats")) {
            Ok(read) => read,
            Err(error) => {
                tracing::debug!(%error, "the disks could not be read");
                return;
            }
        };
        let mut position: u32 = 0;
        for disk in &disks.0 {
            let known: Option<String> = match self.models.get(&disk.name) {
                Some(answer) => answer.clone(),
                None => {
                    let answer: Option<String> = model_of(folders, &disk.name);
                    self.models.insert(disk.name.clone(), answer.clone());
                    answer
                }
            };
            let Some(model) = known else {
                continue;
            };
            self.put(disk, &model, position, seconds, sheet);
            position += 1;
        }
    }

    /// The four lines of one disk.
    fn put(
        &mut self,
        disk: &DiskStat,
        model: &str,
        position: u32,
        seconds: f64,
        sheet: &mut Sheet,
    ) {
        let name: &str = &disk.name;
        let speed = FirstGraph {
            key: format!("disk/{name}/speed"),
            title: name.to_string(),
            stacked: false,
            place: place::DISK_SPEED,
        };
        let operations = FirstGraph {
            key: format!("disk/{name}/operations"),
            title: format!("{name} ops"),
            stacked: false,
            place: place::DISK_OPERATIONS + position,
        };
        for (what, label, count, unit, sum, graph) in [
            (
                "read",
                "Read",
                disk.sectors_read * SECTOR,
                Unit::BytesPerSecond,
                BYTES_MOVED,
                &speed,
            ),
            (
                "written",
                "Write",
                disk.sectors_written * SECTOR,
                Unit::BytesPerSecond,
                BYTES_MOVED,
                &speed,
            ),
            (
                "reads",
                "Reads",
                disk.reads,
                Unit::TimesPerSecond,
                OPERATIONS,
                &operations,
            ),
            (
                "writes",
                "Writes",
                disk.writes,
                Unit::TimesPerSecond,
                OPERATIONS,
                &operations,
            ),
        ] {
            let key: String = format!("disk/{name}/{what}");
            let Some(value) = self.counters.per_second(&key, count, seconds) else {
                continue;
            };
            sheet.put(
                Line {
                    key,
                    name: label.to_string(),
                    about: model.to_string(),
                    unit,
                    adds_up_to: Some(sum),
                    shares_of_the_whole: 1,
                    is_used_space: false,
                    is_headline: false,
                    first_graph: graph.clone(),
                },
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
#[path = "disks_tests.rs"]
mod tests;
