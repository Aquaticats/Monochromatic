//! What:
//!     What fills the memory,
//!     how much swap space is in use and how fast pages go in and out of it,
//!     and what ZFS keeps in memory.
//! Why:
//!     The kernel counts ZFS's cache as memory in use,
//!     so a computer with ZFS looks full while most of it can be given back at any time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Memory { read({ folders, seconds, sheet }): void }
//! ```

/// The description of a line and the place of its first graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type FirstGraph, FirstPlace, type Line, Part, Shows, type Unit } from './a_line.ts';
/// ```
use crate::a_line::{
    FirstGraph,
    FirstPlace,
    Line,
    Part,
    Shows,
    Unit,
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
/// What ZFS says about its cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ZfsCache, zfsCache } from './zfs_cache.ts';
/// ```
use crate::zfs_cache::{
    ZfsCache,
    zfs_cache,
};
/// What:
///     `Meminfo` is `/proc/meminfo` and `VmStat` is `/proc/vmstat`.
///     `FromRead` is the interface their `from_file` belongs to.
/// Why:
///     The crate already turned the kernel's kilobytes into bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No such package on npm; you would split the lines of `/proc/meminfo` yourself.
/// ```
use procfs::{
    FromRead,
    Meminfo,
    VmStat,
};

/// The part of the memory that is not given back when another program asks.
const PROGRAMS: &str = "Programs";

/// What:
///     What adding up the parts of the memory gives.
/// Why:
///     Swap and the memory of graphics cards add up with it:
///     a language model can be split between the three.
pub const MEMORY_IN_USE: &str = "memory in use";

/// The name of swap among the devices of the memory.
const SWAP: &str = "swap";

/// What adding up what moves in and out of swap gives.
const SWAP_TRAFFIC: &str = "swap traffic";

/// What adding up answered reads gives.
const READS_THROUGH_ZFS: &str = "reads through ZFS";

/// What:
///     The counters of swap and of ZFS.
/// Why:
///     Both count since the start of the computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Memory { #counters = new Counters(); }
/// ```
#[derive(Debug, Default)]
pub struct Memory {
    /// The counters,
    /// by the key of their line.
    counters: Counters,
}

/// What:
///     A line of this file.
///     Most of what a line says is the same for all of them.
fn line(
    key: &str,
    name: &str,
    unit: Unit,
    adds_up_to: Option<&'static str>,
    first_graph: &FirstGraph,
) -> Line {
    return Line {
        key: key.to_string(),
        name: name.to_string(),
        about: String::new(),
        unit,
        adds_up_to,
        shares_of_the_whole: 1,
        is_used_space: false,
        is_headline: false,
        first_graph: first_graph.clone(),
    };
}

/// What:
///     A graph of this file.
fn graph(
    key: &str,
    title: &str,
    stacked: bool,
    place: FirstPlace,
) -> FirstGraph {
    return FirstGraph {
        key: key.to_string(),
        title: title.to_string(),
        stacked,
        place,
    };
}

/// What:
///     Writes the four parts of the memory and the swap space in use.
///     The file cache leaves out memory that programs share with each other,
///     which the kernel files under it though it cannot be given back.
/// Why:
///     The four parts add up to all memory that is not free.
fn put_memory(
    memory: &Meminfo,
    cache: Option<&ZfsCache>,
    sheet: &mut Sheet,
) {
    let total: f64 = memory.mem_total as f64;
    let shared: u64 = memory.shmem.unwrap_or(0);
    let given_back: u64 = memory.s_reclaimable.unwrap_or(0);
    let files: u64 = (memory.cached + given_back).saturating_sub(shared);
    // `match` is a `switch` that has to cover every case and can be a value.
    let zfs: u64 = match cache {
        Some(known) => known.size,
        None => 0,
    };
    let programs: u64 = memory
        .mem_total
        .saturating_sub(memory.mem_free + memory.buffers + files + zfs);
    let parts: FirstGraph = graph(
        "memory",
        "Memory",
        true,
        FirstPlace::of(Part::Memory, "", Shows::Amount),
    );
    for (key, name, value) in [
        ("memory/programs", PROGRAMS, Some(programs)),
        // `then_some` makes `Some` only when the condition holds: no ZFS, no line for it.
        (
            "memory/zfs-cache",
            "ZFS cache",
            cache.is_some().then_some(zfs),
        ),
        ("memory/file-cache", "File cache", Some(files)),
        ("memory/buffers", "Buffers", Some(memory.buffers)),
    ] {
        let Some(bytes) = value else {
            continue;
        };
        sheet.put(
            Line {
                is_headline: name == PROGRAMS,
                ..line(key, name, Unit::Bytes, Some(MEMORY_IN_USE), &parts)
            },
            Reading {
                value: bytes as f64,
                top: Some(total),
            },
        );
    }
    if memory.swap_total > 0 {
        sheet.put(
            line(
                "swap/used",
                "In use",
                Unit::Bytes,
                // `free --total` adds the two up as well: together they are what does not fit elsewhere.
                Some(MEMORY_IN_USE),
                &graph(
                    "swap",
                    "Swap",
                    false,
                    FirstPlace::of(Part::Memory, SWAP, Shows::Amount),
                ),
            ),
            Reading {
                value: memory.swap_total.saturating_sub(memory.swap_free) as f64,
                top: Some(memory.swap_total as f64),
            },
        );
    }
}

/// The methods of the reader.
impl Memory {
    /// What:
    ///     Reads the memory,
    ///     the swap and the ZFS cache.
    ///     `seconds` is the time since the last call.
    /// Why:
    ///     The memory's parts need the size of the ZFS cache of the same moment.
    pub fn read(
        &mut self,
        folders: &KernelFolders,
        seconds: f64,
        sheet: &mut Sheet,
    ) {
        let cache: Option<ZfsCache> = zfs_cache(folders);
        match Meminfo::from_file(folders.proc.join("meminfo")) {
            // `as_ref` lends what is inside the `Option` without taking it out.
            Ok(memory) => put_memory(&memory, cache.as_ref(), sheet),
            Err(error) => {
                tracing::debug!(%error, "the memory could not be read");
            }
        }
        self.read_swap_traffic(folders, seconds, sheet);
        if let Some(known) = cache {
            self.put_zfs_cache(&known, seconds, sheet);
        }
    }

    /// How much goes in and out of swap each second.
    fn read_swap_traffic(
        &mut self,
        folders: &KernelFolders,
        seconds: f64,
        sheet: &mut Sheet,
    ) {
        let counts: VmStat = match VmStat::from_file(folders.proc.join("vmstat")) {
            Ok(read) => read,
            Err(error) => {
                tracing::debug!(%error, "the swap traffic could not be read");
                return;
            }
        };
        let traffic: FirstGraph = graph(
            "swap-traffic",
            "Swap traffic",
            false,
            FirstPlace::of(Part::Memory, SWAP, Shows::Speed),
        );
        for (key, name, count) in [("swap/in", "In", "pswpin"), ("swap/out", "Out", "pswpout")] {
            // `counts.0` is the first field of a type whose fields have no names: here the map itself.
            let Some(number) = counts.0.get(count) else {
                continue;
            };
            // `u64::try_from` refuses a negative number.
            let Ok(pages) = u64::try_from(*number) else {
                continue;
            };
            let Some(speed) = self
                .counters
                .per_second(key, pages * procfs::page_size(), seconds)
            else {
                continue;
            };
            sheet.put(
                line(
                    key,
                    name,
                    Unit::BytesPerSecond,
                    Some(SWAP_TRAFFIC),
                    &traffic,
                ),
                Reading {
                    value: speed,
                    top: None,
                },
            );
        }
    }

    /// What:
    ///     The size of the ZFS cache with the size it aims for,
    ///     and the reads it answered or had to pass on to a disk.
    fn put_zfs_cache(
        &mut self,
        cache: &ZfsCache,
        seconds: f64,
        sheet: &mut Sheet,
    ) {
        let size: FirstGraph = graph(
            "zfs-cache-size",
            "ZFS cache",
            false,
            FirstPlace::of(Part::ZfsCache, "", Shows::Amount),
        );
        for (key, name, value) in [
            ("zfs-cache/size", "In use", cache.size),
            ("zfs-cache/target", "Size it aims for", cache.target),
        ] {
            sheet.put(
                Line {
                    is_headline: key == "zfs-cache/size",
                    ..line(key, name, Unit::Bytes, None, &size)
                },
                Reading {
                    value: value as f64,
                    top: Some(cache.limit as f64),
                },
            );
        }
        let reads: FirstGraph = graph(
            "zfs-cache-reads",
            "ZFS cache reads",
            true,
            FirstPlace::of(Part::ZfsCache, "", Shows::Operations),
        );
        for (key, name, count) in [
            ("zfs-cache/hits", "Answered from memory", cache.hits),
            ("zfs-cache/misses", "Read from a disk", cache.misses),
        ] {
            let Some(speed) = self.counters.per_second(key, count, seconds) else {
                continue;
            };
            sheet.put(
                line(
                    key,
                    name,
                    Unit::TimesPerSecond,
                    Some(READS_THROUGH_ZFS),
                    &reads,
                ),
                Reading {
                    value: speed,
                    top: None,
                },
            );
        }
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "memory_tests.rs"]
mod tests;
