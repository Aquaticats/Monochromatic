//! What:
//!     The controls of `memory.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Memory', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './memory.ts';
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
    titles_of,
    value_of,
};

/// A memory of 1,000 kB in the kernel's words.
const MEMORY_FILE: &str = "MemTotal: 1000 kB\nMemFree: 200 kB\nMemAvailable: 500 kB\nBuffers: 50 kB\n\
    Cached: 300 kB\nSwapCached: 0 kB\nActive: 0 kB\nInactive: 0 kB\nSwapTotal: 100 kB\nSwapFree: 60 kB\n\
    Dirty: 0 kB\nWriteback: 0 kB\nMapped: 0 kB\nShmem: 40 kB\nSlab: 0 kB\nSReclaimable: 10 kB\n\
    Committed_AS: 0 kB\nVmallocTotal: 0 kB\nVmallocUsed: 0 kB\nVmallocChunk: 0 kB\n";

/// The bytes of a kilobyte as the kernel means it.
const KILOBYTE: f64 = 1_024.0;

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn the_parts_of_the_memory_add_up_to_what_is_not_free() {
    let kernel: AKernel = AKernel::new();
    kernel.write("proc/meminfo", MEMORY_FILE);
    let mut sheet: Sheet = Sheet::default();
    Memory::default().read(&kernel.folders, 0.0, &mut sheet);
    // Files: 300 cached and 10 that can be given back, without the 40 that programs share.
    assert_eq!(
        value_of(&sheet, "memory/file-cache"),
        Some(270.0 * KILOBYTE)
    );
    assert_eq!(value_of(&sheet, "memory/buffers"), Some(50.0 * KILOBYTE));
    assert_eq!(value_of(&sheet, "memory/programs"), Some(480.0 * KILOBYTE));
    // No ZFS, no line for it.
    assert!(!sheet.knows("memory/zfs-cache"));
    assert_eq!(value_of(&sheet, "swap/used"), Some(40.0 * KILOBYTE));
    assert_eq!(titles_of(&sheet), ["Memory", "Swap"]);
    // Swap adds up with the parts of the memory, as in `free --total`.
    let sums: Vec<Option<&str>> = sheet
        .lines()
        .iter()
        .map(|line| return line.adds_up_to)
        .collect();
    assert_eq!(sums, [Some(MEMORY_IN_USE); 4]);
    // Every part ends at the whole memory.
    assert_eq!(
        sheet.readings()[0].and_then(|reading| return reading.top),
        Some(1_000.0 * KILOBYTE)
    );
}

#[test]
fn the_cache_of_zfs_is_taken_out_of_the_programs() {
    let kernel: AKernel = AKernel::new();
    kernel.write("proc/meminfo", MEMORY_FILE);
    kernel.write(
        "proc/spl/kstat/zfs/arcstats",
        "hits 4 100\nmisses 4 10\nsize 4 102400\nc 4 204800\nc_max 4 409600\n",
    );
    let mut memory: Memory = Memory::default();
    let mut sheet: Sheet = Sheet::default();
    memory.read(&kernel.folders, 0.0, &mut sheet);
    assert_eq!(value_of(&sheet, "memory/zfs-cache"), Some(100.0 * KILOBYTE));
    assert_eq!(value_of(&sheet, "memory/programs"), Some(380.0 * KILOBYTE));
    assert_eq!(value_of(&sheet, "zfs-cache/target"), Some(200.0 * KILOBYTE));
    kernel.write(
        "proc/spl/kstat/zfs/arcstats",
        "hits 4 300\nmisses 4 30\nsize 4 102400\nc 4 204800\nc_max 4 409600\n",
    );
    memory.read(&kernel.folders, 2.0, &mut sheet);
    assert_eq!(value_of(&sheet, "zfs-cache/hits"), Some(100.0));
    assert_eq!(value_of(&sheet, "zfs-cache/misses"), Some(10.0));
}

#[test]
fn a_computer_without_swap_has_no_swap_graph() {
    let kernel: AKernel = AKernel::new();
    kernel.write(
        "proc/meminfo",
        &MEMORY_FILE.replace("SwapTotal: 100", "SwapTotal: 0"),
    );
    let mut sheet: Sheet = Sheet::default();
    Memory::default().read(&kernel.folders, 0.0, &mut sheet);
    assert_eq!(titles_of(&sheet), ["Memory"]);
}

#[test]
fn swap_traffic_is_counted_in_pages() {
    let kernel: AKernel = AKernel::new();
    let mut memory: Memory = Memory::default();
    let mut sheet: Sheet = Sheet::default();
    kernel.write("proc/vmstat", "pswpin 10\npswpout 5\n");
    memory.read(&kernel.folders, 0.0, &mut sheet);
    kernel.write("proc/vmstat", "pswpin 30\npswpout 5\n");
    memory.read(&kernel.folders, 2.0, &mut sheet);
    let page: f64 = procfs::page_size() as f64;
    assert_eq!(value_of(&sheet, "swap/in"), Some(10.0 * page));
    assert_eq!(value_of(&sheet, "swap/out"), Some(0.0));
}
