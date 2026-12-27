//! What:
//!     The controls of `processor.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Processor', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './processor.ts';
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
/// What:
///     Times work at two sizes of its input,
///     and fails the test when the time grew much faster than the input.
/// Why:
///     A limit in seconds cannot tell a slow program from a busy computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;

/// The kernel's times of two threads,
/// where each number stands for user,
/// nice,
/// system,
/// idle,
/// waiting for a disk and four more.
fn times(
    first: &str,
    second: &str,
) -> String {
    return format!(
        "cpu  {first}\ncpu0 {first}\ncpu1 {second}\nctxt 1\nbtime 1\nprocesses 1\nprocs_running 1\nprocs_blocked 0\n"
    );
}

/// The sheet after two looks at these times.
fn after(
    before: &str,
    now: &str,
) -> Sheet {
    let kernel: AKernel = AKernel::new();
    let mut processor: Processor = Processor::default();
    let mut sheet: Sheet = Sheet::default();
    kernel.write("proc/stat", before);
    processor.read_use(&kernel.folders, &mut sheet);
    assert!(!sheet.lines().is_empty(), "every line takes its place");
    assert!(
        sheet.readings().iter().all(Option::is_none),
        "one look tells no use"
    );
    kernel.write("proc/stat", now);
    processor.read_use(&kernel.folders, &mut sheet);
    return sheet;
}

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn the_time_between_two_looks_is_split_into_shares() {
    let sheet: Sheet = after(
        &times("0 0 0 0 0 0 0 0 0 0", "0 0 0 0 0 0 0 0 0 0"),
        // 30 for programs, 10 of it nice; 20 for the kernel, 12 of it interrupts; 5 waiting; 45 idle, 5 of it stolen.
        &times("20 10 8 40 5 7 5 5 0 0", "0 0 0 100 0 0 0 0 0 0"),
    );
    assert_eq!(value_of(&sheet, "processor/user"), Some(30.0));
    assert_eq!(value_of(&sheet, "processor/system"), Some(20.0));
    assert_eq!(value_of(&sheet, "thread/0/user"), Some(30.0));
    assert_eq!(value_of(&sheet, "thread/1/user"), Some(0.0));
    assert_eq!(titles_of(&sheet), ["Processor", "Thread 0", "Thread 1"]);
}

/// Waiting is shown and never counted as use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('time spent waiting is no use', () => ...);
/// ```
#[test]
fn time_spent_waiting_is_no_use() {
    let sheet: Sheet = after(
        &times("0 0 0 0 0 0 0 0 0 0", "0 0 0 0 0 0 0 0 0 0"),
        &times("20 10 20 45 5 0 0 0 0 0", "0 0 0 0 100 0 0 0 0 0"),
    );
    assert_eq!(value_of(&sheet, "processor/disk-wait"), Some(5.0));
    assert_eq!(value_of(&sheet, "processor/user"), Some(30.0));
    // A thread that only waited was not busy at all.
    assert_eq!(value_of(&sheet, "thread/1/user"), Some(0.0));
    for line in sheet.lines() {
        assert_eq!(
            line.adds_up_to.is_none(),
            line.name == "Disk wait",
            "{}",
            line.key
        );
    }
}

#[test]
fn a_thread_knows_how_many_make_the_processor() {
    let sheet: Sheet = after(
        &times("0 0 0 0 0 0 0 0 0 0", "0 0 0 0 0 0 0 0 0 0"),
        &times("1 0 0 1 0 0 0 0 0 0", "1 0 0 1 0 0 0 0 0 0"),
    );
    for line in sheet.lines() {
        let share: u32 = if line.key.starts_with("thread/") {
            2
        } else {
            1
        };
        assert_eq!(line.shares_of_the_whole, share, "{}", line.key);
    }
}

#[test]
fn a_waiting_time_that_goes_back_counts_as_none() {
    // The kernel says itself that this number can shrink.
    let sheet: Sheet = after(
        &times("0 0 0 0 50 0 0 0 0 0", "0 0 0 0 0 0 0 0 0 0"),
        &times("10 0 0 10 40 0 0 0 0 0", "0 0 0 0 0 0 0 0 0 0"),
    );
    assert_eq!(value_of(&sheet, "processor/disk-wait"), Some(0.0));
    assert_eq!(value_of(&sheet, "processor/user"), Some(50.0));
    // The second thread did not count at all between the looks.
    assert_eq!(value_of(&sheet, "thread/1/user"), None);
}

#[test]
fn a_missing_file_leaves_the_sheet_empty() {
    let mut sheet: Sheet = Sheet::default();
    Processor::default().read_use(&AKernel::new().folders, &mut sheet);
    assert!(sheet.lines().is_empty());
}

#[test]
fn clock_speeds_of_this_computer_are_one_line_for_each_thread() {
    let mut sheet: Sheet = Sheet::default();
    Processor::default().read_clocks(&KernelFolders::default(), &mut sheet);
    // A virtual computer may tell none.
    for (number, line) in sheet.lines().iter().enumerate() {
        assert_eq!(line.key, format!("thread/{number}/clock"));
        assert!(value_of(&sheet, &line.key).is_some_and(|speed| return speed > 0.0));
    }
}

/// A clock speed ends at the highest one the processor has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the highest clock speed is told in megahertz', () => ...);
/// ```
#[test]
fn the_highest_clock_speed_is_told_in_megahertz() {
    let kernel: AKernel = AKernel::new();
    kernel.write(
        "sys/devices/system/cpu/cpu3/cpufreq/cpuinfo_max_freq",
        "5883197\n",
    );
    assert_eq!(fastest_clock(&kernel.folders, 3), Some(5_883.197));
    // A virtual computer often has no such file.
    assert_eq!(fastest_clock(&kernel.folders, 4), None);
}

/// A server can have hundreds of threads,
/// and each of them is read once a second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reading the use of threads grows with their number', () => ...);
/// ```
#[test]
fn reading_the_use_of_threads_grows_with_their_number() {
    assert_time_grows_linearly(
        "the times of many threads",
        256,
        |threads: usize| {
            let mut text: String = "cpu  9 0 9 9 0 0 0 0 0 0\n".to_string();
            for number in 0..threads {
                text.push_str(&format!("cpu{number} 9 0 9 9 0 0 0 0 0 0\n"));
            }
            text.push_str("ctxt 1\nbtime 1\nprocesses 1\nprocs_running 1\nprocs_blocked 0\n");
            let kernel: AKernel = AKernel::new();
            kernel.write("proc/stat", &text);
            return (kernel, Processor::default(), Sheet::default());
        },
        |(kernel, processor, sheet): &mut (AKernel, Processor, Sheet)| {
            processor.read_use(&kernel.folders, sheet);
        },
    );
}
