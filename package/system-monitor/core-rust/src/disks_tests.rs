//! What:
//!     The controls of `disks.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Disks', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './disks.ts';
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

/// One row of the kernel's disk counters.
fn row(
    name: &str,
    reads: u64,
    sectors_read: u64,
    writes: u64,
    sectors_written: u64,
) -> String {
    return format!(
        " 8 0 {name} {reads} 0 {sectors_read} 0 {writes} 0 {sectors_written} 0 0 0 0\n"
    );
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_disk_has_a_speed_and_operations_and_its_partitions_have_none() {
    let kernel: AKernel = AKernel::new();
    kernel.write("sys/block/sda/device/model", "Model of the disk \n");
    // A loop device has no hardware behind it.
    kernel.write("sys/block/loop0/size", "8");
    let mut disks: Disks = Disks::default();
    let mut sheet: Sheet = Sheet::default();
    let table = |count: u64| -> String {
        return row("sda", count, count * 8, count * 2, count * 4)
            + &row("sda1", count, count, count, count)
            + &row("loop0", count, count, count, count);
    };
    kernel.write("proc/diskstats", &table(100));
    disks.read(&kernel.folders, 0.0, &mut sheet);
    // The disk takes its place at once, and its speed needs a second look.
    assert_eq!(titles_of(&sheet), ["sda", "sda ops"]);
    assert!(sheet.readings().iter().all(Option::is_none));
    kernel.write("proc/diskstats", &table(300));
    disks.read(&kernel.folders, 2.0, &mut sheet);
    assert_eq!(value_of(&sheet, "disk/sda/reads"), Some(100.0));
    assert_eq!(value_of(&sheet, "disk/sda/read"), Some(100.0 * 8.0 * 512.0));
    assert_eq!(value_of(&sheet, "disk/sda/writes"), Some(200.0));
    assert_eq!(
        value_of(&sheet, "disk/sda/written"),
        Some(100.0 * 4.0 * 512.0)
    );
    assert_eq!(titles_of(&sheet), ["sda", "sda ops"]);
    assert_eq!(sheet.lines()[0].about, "Model of the disk");
}

#[test]
fn a_disk_without_a_model_is_still_a_disk() {
    let kernel: AKernel = AKernel::new();
    // The kernel writes the slash of such a name as an exclamation mark.
    kernel.write("sys/block/cciss!c0d0/device/type", "0");
    assert_eq!(model_of(&kernel.folders, "cciss/c0d0").as_deref(), Some(""));
    assert_eq!(model_of(&kernel.folders, "sda"), None);
}

#[test]
fn a_missing_file_leaves_the_sheet_empty() {
    let mut sheet: Sheet = Sheet::default();
    Disks::default().read(&AKernel::new().folders, 1.0, &mut sheet);
    assert!(sheet.lines().is_empty());
}
