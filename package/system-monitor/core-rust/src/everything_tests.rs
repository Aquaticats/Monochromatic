//! What:
//!     The controls of `everything.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Everything', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './everything.ts';
/// ```
use super::*;
/// A stand-in for the kernel's files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AKernel } from './a_kernel_for_tests.ts';
/// ```
use crate::a_kernel_for_tests::{
    AKernel,
    value_of,
};

/// What:
///     A span of time.
/// Why:
///     The speed test has a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; // milliseconds
/// ```
use std::time::Duration;

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn this_computer_tells_its_load_and_its_memory() {
    let mut everything: Everything = Everything::default();
    everything.read();
    let sheet: &Sheet = everything.read();
    for key in ["load/1", "memory/programs", "processor/user"] {
        // Two looks right after each other can fall into one tick of the processor's clock.
        assert!(sheet.knows(key) || key == "processor/user", "{key}");
    }
    // Every line is there once.
    let mut keys: Vec<&str> = sheet
        .lines()
        .iter()
        .map(|line| return line.key.as_str())
        .collect();
    let count: usize = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), count);
    // The settings file calls graphs and lines by these names, so a graph with several lines needs one of its own.
    for line in sheet.lines() {
        let mut lines_of_its_graph: usize = 0;
        for other in sheet.lines() {
            if other.first_graph.key == line.key {
                lines_of_its_graph += 1;
            }
        }
        assert!(lines_of_its_graph < 2, "{}", line.key);
    }
}

/// Every graph can take its place at the first look,
/// although speeds only have a number at the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the first look knows every line', () => ...);
/// ```
#[test]
fn the_first_look_knows_every_line() {
    let kernel: AKernel = AKernel::new();
    kernel.write("proc/loadavg", "1.00 1.00 1.00 1/1 1\n");
    kernel.write("proc/vmstat", "pswpin 1\npswpout 1\n");
    kernel.write(
        "proc/diskstats",
        "8 0 sda 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1 1\n",
    );
    kernel.write("sys/block/sda/device/model", "A disk");
    let mut everything: Everything = Everything {
        folders: kernel.folders.clone(),
        ..Everything::default()
    };
    let first: usize = everything.read().lines().len();
    assert!(everything.sheet.knows("disk/sda/read"));
    assert!(everything.sheet.knows("swap/in"));
    assert_eq!(everything.read().lines().len(), first);
}

#[test]
fn what_is_gone_leaves_a_gap() {
    let kernel: AKernel = AKernel::new();
    kernel.write("proc/loadavg", "1.00 1.00 1.00 1/1 1\n");
    let mut everything: Everything = Everything {
        folders: kernel.folders.clone(),
        ..Everything::default()
    };
    assert_eq!(value_of(everything.read(), "load/1"), Some(1.0));
    kernel.remove("proc/loadavg");
    let sheet: &Sheet = everything.read();
    assert!(sheet.knows("load/1"));
    assert_eq!(value_of(sheet, "load/1"), None);
}

/// What:
///     How long one look at everything may take for each thread of the processor.
/// Why:
///     It happens once a second for as long as the window is open,
///     and most of its figures come once for each thread.
///     Measured with optimization on 2027-01-01,
///     the quickest of several looks:
///     0.09 ms a thread on GitHub's x64 machine and 0.22 ms on its arm64 machine with 4 threads each,
///     0.15 to 0.19 ms a thread on a desktop with 32 threads at a load of 20.
///     Only the speed task runs this test,
///     always with optimization,
///     so the limit is a little over twice the slowest of them.
const MOST_TIME_A_THREAD: Duration = Duration::from_micros(500);

/// What:
///     How many threads the processor has.
/// Why:
///     `available_parallelism` of the standard library counts what this process may use,
///     and a look reads every thread the kernel lists.
fn threads_the_kernel_lists() -> u32 {
    let text: String =
        std::fs::read_to_string("/proc/cpuinfo").expect("the kernel lists its processors");
    let mut count: u32 = 0;
    for line in text.lines() {
        if line.starts_with("processor") {
            count += 1;
        }
    }
    return count;
}

/// What:
///     How many looks the quickest is taken of.
/// Why:
///     Another program that takes the processor for a moment makes one look slow and not all of them,
///     and a change that makes looking slower makes every look slow.
const LOOKS: usize = 20;

#[test]
fn a_look_at_everything_is_quick() {
    let mut everything: Everything = Everything::default();
    // The first look opens what later ones only read again.
    everything.read();
    let mut quickest: Duration = Duration::MAX;
    for _ in 0..LOOKS {
        let start: Instant = Instant::now();
        everything.read();
        quickest = quickest.min(start.elapsed());
    }
    let most: Duration = MOST_TIME_A_THREAD * threads_the_kernel_lists();
    println!("the quickest of {LOOKS} looks took {quickest:?}, at most {most:?} allowed");
    assert!(quickest < most, "{quickest:?} against {most:?}");
}
