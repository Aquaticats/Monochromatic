//! What:
//!     The controls of `load_and_pressure.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('LoadAndPressure', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './load_and_pressure.ts';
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

/// A pressure file with these two counters of microseconds.
fn pressure(
    some: u64,
    full: u64,
) -> String {
    return format!(
        "some avg10=0.00 avg60=0.00 avg300=0.00 total={some}\nfull avg10=0.00 avg60=0.00 avg300=0.00 total={full}\n"
    );
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn the_load_is_the_average_of_one_minute() {
    let kernel: AKernel = AKernel::new();
    kernel.write("proc/loadavg", "1.50 2.25 3.00 2/300 999\n");
    let mut sheet: Sheet = Sheet::default();
    LoadAndPressure::default().read(&kernel.folders, 0.0, &mut sheet);
    assert_eq!(value_of(&sheet, "load/1"), Some(1.5));
    // The longer averages are the past of this one, which the graph shows itself.
    assert_eq!(sheet.lines().len(), 1);
    // A kernel without pressure files has only that.
    assert_eq!(titles_of(&sheet), ["Load"]);
}

#[test]
fn waiting_is_the_share_of_the_time_between_two_looks() {
    let kernel: AKernel = AKernel::new();
    let mut reader: LoadAndPressure = LoadAndPressure::default();
    let mut sheet: Sheet = Sheet::default();
    kernel.write("proc/pressure/io", &pressure(1_000_000, 0));
    reader.read(&kernel.folders, 0.0, &mut sheet);
    assert_eq!(value_of(&sheet, "pressure/io/some"), None);
    // Half a second of the two that passed, and more than all of it.
    kernel.write("proc/pressure/io", &pressure(2_000_000, 9_000_000));
    reader.read(&kernel.folders, 2.0, &mut sheet);
    assert_eq!(value_of(&sheet, "pressure/io/some"), Some(50.0));
    assert_eq!(value_of(&sheet, "pressure/io/full"), Some(100.0));
    assert_eq!(titles_of(&sheet), ["Disk pressure"]);
}
