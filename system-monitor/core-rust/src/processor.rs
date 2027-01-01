//! What:
//!     The use and the clock speed of the processor and of each of its threads.
//! Why:
//!     The kernel counts how long each thread spent on what since the start.
//!     The share of the time between two looks is the use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Processor { read({ folders, sheet }): void }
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
/// Where the kernel's files are,
/// and the reader of a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type KernelFolders, numberIn } from './folders_of_the_kernel.ts';
/// ```
use crate::folders_of_the_kernel::{
    KernelFolders,
    number_in,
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
///     `procfs` reads the files of `/proc` into typed records.
///     `KernelStats` is `/proc/stat`,
///     `CpuTime` one of its lines.
///     `FromReadSI` is a trait,
///     which is an interface,
///     and has to be imported before its function `from_file` can be called.
///     `LocalSystemInfo` says how many ticks this kernel counts in a second.
/// Why:
///     The columns of `/proc/stat` grew over the years,
///     and the crate knows which kernel has which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No such package on npm; you would split the lines of `/proc/stat` yourself.
/// ```
use procfs::{
    CpuTime,
    FromReadSI,
    KernelStats,
    current_system_info,
};
/// What:
///     `sysinfo` reads facts about a computer on every system.
///     `System` holds what it read,
///     `CpuRefreshKind` says which facts about the processor to read again.
/// Why:
///     The clock speed is in a different file for each processor driver,
///     and the crate knows them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import si from 'systeminformation';
/// ```
use sysinfo::{
    CpuRefreshKind,
    System,
};

/// The largest percentage.
const WHOLE: f64 = 100.0;

/// What adding up the parts of the whole processor gives.
const USE_OF_THE_PROCESSOR: &str = "use of the processor";

/// What adding up threads gives.
/// It differs from the whole processor's own name,
/// because a thread on top of the whole would be counted twice.
const USE_OF_THREADS: &str = "use of threads";

/// What:
///     What one thread did between two looks,
///     each as a share in percent.
/// Why:
///     The first two are drawn on top of each other,
///     and together they are how busy the processor is.
///     Waiting is no part of that:
///     a processor that waits for a disk has nothing to do,
///     and KDE's System Monitor leaves it out of its total too
///     (`plugins/cpu/usagecomputer.cpp` of ksystemstats,
///     read on 2026-12-25).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shares = { user: number; system: number; waiting: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shares {
    /// Programs.
    user: f64,
    /// The kernel,
    /// with the interrupts it answers.
    system: f64,
    /// Idle while a disk still had to answer.
    waiting: f64,
}

/// What:
///     The last look at `/proc/stat` and the reader of clock speeds.
///     `Option<KernelStats>` is `KernelStats | undefined`.
/// Why:
///     A share needs the look before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Processor { #before?: KernelStats; #system = new System(); }
/// ```
#[derive(Default)]
pub struct Processor {
    /// The look before this one.
    before: Option<KernelStats>,
    /// The reader of clock speeds.
    clocks: Option<System>,
    /// The highest clock speed of each thread,
    /// or `None` for one whose driver does not tell it.
    /// Each is read once.
    fastest: Vec<Option<f64>>,
}

/// Ticks a kernel may not count,
/// as a number.
fn counted(ticks: Option<u64>) -> u64 {
    return ticks.unwrap_or(0);
}

/// What:
///     The shares between two looks at one thread,
///     or `None` when no time passed.
///     `saturating_sub` stops at zero.
/// Why:
///     The kernel's count of waiting can go back a little,
///     which would be a share below zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sharesBetween(before: CpuTime, now: CpuTime): Shares | undefined
/// ```
fn shares_between(
    before: &CpuTime,
    now: &CpuTime,
) -> Option<Shares> {
    let user: u64 = (now.user + now.nice).saturating_sub(before.user + before.nice);
    let system: u64 = (now.system + counted(now.irq) + counted(now.softirq))
        .saturating_sub(before.system + counted(before.irq) + counted(before.softirq));
    let waiting: u64 = counted(now.iowait).saturating_sub(counted(before.iowait));
    let idle: u64 =
        (now.idle + counted(now.steal)).saturating_sub(before.idle + counted(before.steal));
    let all: u64 = user + system + waiting + idle;
    if all == 0 {
        return None;
    }
    let percent: f64 = WHOLE / all as f64;
    return Some(Shares {
        user: user as f64 * percent,
        system: system as f64 * percent,
        waiting: waiting as f64 * percent,
    });
}

/// What:
///     One line in percent.
fn line(
    graph: &FirstGraph,
    name: &str,
    adds_up_to: Option<&'static str>,
    threads: u32,
) -> Line {
    return Line {
        // `format!` builds text from pieces, like a template literal.
        key: format!("{}/{}", graph.key, name.to_lowercase().replace(' ', "-")),
        name: name.to_string(),
        about: String::new(),
        unit: Unit::Percent,
        adds_up_to,
        shares_of_the_whole: threads,
        is_used_space: false,
        is_headline: false,
        first_graph: graph.clone(),
    };
}

/// A share of the time as a reading.
fn percent(value: f64) -> Reading {
    return Reading {
        value,
        top: Some(WHOLE),
    };
}

/// What:
///     Writes how busy one thread or the whole processor was,
///     in two parts.
/// Why:
///     Both are drawn the same way and differ only in their names.
fn put_use(
    sheet: &mut Sheet,
    graph: &FirstGraph,
    sum: &'static str,
    threads: u32,
    shares: Option<Shares>,
) {
    // Without a look before this one the lines take their places and have no number yet.
    let (user, system) = match shares {
        Some(known) => (Some(percent(known.user)), Some(percent(known.system))),
        None => (None, None),
    };
    // An array of pairs; `for (a, b) in [...]` takes each pair apart, like `for (const [a, b] of [...])`.
    for (name, reading) in [("User", user), ("System", system)] {
        sheet.put_when_known(line(graph, name, Some(sum), threads), reading);
    }
}

/// What:
///     The highest clock speed of a thread in megahertz.
///     The kernel writes it in kilohertz.
/// Why:
///     Without it every graph would have a scale of its own,
///     and two threads could not be compared.
fn fastest_clock(
    folders: &KernelFolders,
    thread: usize,
) -> Option<f64> {
    /// How many kilohertz a megahertz has.
    const KILOHERTZ: f64 = 1_000.0;
    let file: String = format!("devices/system/cpu/cpu{thread}/cpufreq/cpuinfo_max_freq");
    return Some(number_in(&folders.sys.join(file))? / KILOHERTZ);
}

/// The methods of the reader.
impl Processor {
    /// What:
    ///     Reads the use of every thread and their clock speeds.
    /// Why:
    ///     The two come from different files,
    ///     and one that is missing must not cost the other.
    pub fn read(
        &mut self,
        folders: &KernelFolders,
        sheet: &mut Sheet,
    ) {
        self.read_use(folders, sheet);
        self.read_clocks(folders, sheet);
    }

    /// The use of the whole and of each thread.
    fn read_use(
        &mut self,
        folders: &KernelFolders,
        sheet: &mut Sheet,
    ) {
        // `match` takes the success value or runs the other arm, like `try` and `catch`.
        let now: KernelStats =
            match KernelStats::from_file(folders.proc.join("stat"), current_system_info()) {
                Ok(stats) => stats,
                Err(error) => {
                    // `%error` writes the error as text into the log record.
                    tracing::debug!(%error, "the processor's times could not be read");
                    return;
                }
            };
        // `take` moves the last look out and leaves `None`; the new one is put in at the end.
        let before: Option<KernelStats> = self.before.take();
        let mut whole: Option<Shares> = None;
        if let Some(earlier) = &before {
            whole = shares_between(&earlier.total, &now.total);
        }
        let graph = FirstGraph {
            key: "processor".to_string(),
            title: "Processor".to_string(),
            stacked: true,
            starts_hidden: false,
            place: FirstPlace::of(Part::Processor, "", Shows::Use),
        };
        put_use(sheet, &graph, USE_OF_THE_PROCESSOR, 1, whole);
        let mut waiting: Option<Reading> = None;
        if let Some(shares) = whole {
            waiting = Some(percent(shares.waiting));
        }
        // The kernel's own documentation calls this number unreliable, and most of all that of a single thread:
        // a program that waits runs on none of them. So only the whole processor has it.
        sheet.put_when_known(line(&graph, "Disk wait", None, 1), waiting);
        let threads: u32 = now.cpu_time.len() as u32;
        // `enumerate` adds the position.
        for (number, later) in now.cpu_time.iter().enumerate() {
            let mut shares: Option<Shares> = None;
            if let Some(earlier) = &before
                && let Some(same_thread) = earlier.cpu_time.get(number)
            {
                shares = shares_between(same_thread, later);
            }
            let graph_of_the_thread = FirstGraph {
                key: format!("thread/{number}"),
                title: format!("Thread {number}"),
                stacked: true,
                starts_hidden: false,
                place: FirstPlace::of_thread(number, Shows::Use),
            };
            put_use(sheet, &graph_of_the_thread, USE_OF_THREADS, threads, shares);
        }
        self.before = Some(now);
    }

    /// The clock speed of each thread.
    fn read_clocks(
        &mut self,
        folders: &KernelFolders,
        sheet: &mut Sheet,
    ) {
        let what: CpuRefreshKind = CpuRefreshKind::nothing().with_frequency();
        if self.clocks.is_none() {
            // `.ok()` turns an error into `None`, so a system the crate cannot read is tried again.
            self.clocks = System::new().ok();
        }
        // `as_mut` lends what is inside the `Option` for changing.
        let Some(system) = self.clocks.as_mut() else {
            return;
        };
        system.refresh_cpu_specifics(what);
        for (number, thread) in system.cpus().iter().enumerate() {
            let speed: u64 = thread.frequency();
            if number == self.fastest.len() {
                self.fastest.push(fastest_clock(folders, number));
            }
            // A virtual machine often has no clock speed to tell, and says 0.
            if speed == 0 {
                continue;
            }
            sheet.put(
                Line {
                    key: format!("thread/{number}/clock"),
                    name: "Clock speed".to_string(),
                    about: String::new(),
                    unit: Unit::Megahertz,
                    adds_up_to: None,
                    shares_of_the_whole: 1,
                    is_used_space: false,
                    is_headline: false,
                    first_graph: FirstGraph {
                        key: format!("thread-clock/{number}"),
                        title: format!("Thread {number} clock"),
                        stacked: false,
                        starts_hidden: false,
                        place: FirstPlace::of_thread(number, Shows::Clock),
                    },
                },
                Reading {
                    value: speed as f64,
                    top: self.fastest[number],
                },
            );
        }
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "processor_tests.rs"]
mod tests;
