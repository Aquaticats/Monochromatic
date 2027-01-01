//! What:
//!  Times reading a worktree's launcher directory,
//!  whose number of launcher records the copy and its tools choose,
//!  at two listing sizes,
//!  and fails when the time grows much faster than the listing.
//! Why:
//!  Every add of a new worktree runs the toolchain repair over the copied launcher records;
//!  a reader that read the worktree's lock again for each record would pass every correctness test
//!  and only slow down in a worktree with many installed tools.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-with-launcher-records.unit.test.ts
//! ```

// What:     `#![cfg(target_os = "linux")]` keeps this file out of other systems' tests,
//           because the crate's toolchain repair is compiled for Linux only.
// Why:      The function under test stands behind that same condition.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'linux') return;
// ```
#![cfg(target_os = "linux")]

use monochromatic_empty_home as _;

/// Import the repository's growth measurement.
/// What:
///     `assert_time_grows_linearly` times one function at two input sizes,
///     four times apart,
///     in turns on the thread's processor clock,
///     and fails the test when the larger size takes more than eight times the smaller.
/// Why:
///     The number of records in the launcher folder is the input size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the hide-from-optimiser function.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume the value is used.
/// Why:
///     The list of stale records must not be skipped as unread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;
/// Import the file system calls and borrowed path type the fixture writes with.
/// What:
///     `fs` makes the directories and writes the records,
///     and `Path` is a borrowed path.
/// Why:
///     Each sized input is a folder of its own with one record per tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// import type { Path } from 'node:path';
/// ```
use std::fs;
/// Import the disposable fixture folder maker.
/// What:
///     `fixture` makes a uniquely named folder under the test build folder that is removed when the run ends.
/// Why:
///     Each sized input needs a folder of its own under the build folder,
/// never under `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from '@monochromatic-dev/disposable-test-folders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
/// Import the launcher-directory reader under test.
/// What:
///     `stale_launch_records` reads every `.launch` record in a worktree's launcher directory
///     and returns the paths whose named lock is another checkout's.
/// Why:
///     It is the one reading the toolchain repair decides from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { staleLaunchRecords } from '../src/repairing_installed_packages/package_repair_toolchain/launcher_records.ts';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::launcher_records::stale_launch_records;

/// What:
///     Where one worktree's copied launcher records stand.
/// Why:
///     The launcher directory is relative to a worktree root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAUNCHER_DIRECTORY = '.cache/chromapm-launchers';
/// ```
const LAUNCHER_DIRECTORY: &str = ".cache/chromapm-launchers";
/// What:
///     The file extension one launcher record carries.
/// Why:
///     The reader skips every other file in the launcher directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORD_EXTENSION = 'launch';
/// ```
const RECORD_EXTENSION: &str = "launch";
/// What:
///     The first number of launcher records the measurement starts from.
///     `usize` is the whole number type for counts (its siblings are `u32` and `u64`).
/// Why:
///     The helper doubles it until the quickest run takes long enough to time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_RECORD_COUNT = 40;
/// ```
const FIRST_RECORD_COUNT: usize = 40;

/// What:
///     One sized input:
///     the worktree folder holding the records and the count of them.
/// Why:
///     The timed closure reads the folder and checks how many records came back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LauncherFolder = { destination: string; count: number };
/// ```
struct LauncherFolder {
    /// The worktree root that holds `.cache/chromapm-launchers`.
    destination: std::path::PathBuf,
    /// How many record files the folder holds.
    count: usize,
}

/// What:
///     Makes a worktree folder holding `count` launcher records that each name another checkout's lock.
/// Why:
///     A worktree copied from another checkout carries one record per installed tool,
///     and the count is the listing size the caller does not choose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launcherFolder(count: number): LauncherFolder
/// ```
fn launcher_folder(count: usize) -> LauncherFolder {
    // What:     `fixture` makes one empty folder of the test's own under the build folder.
    // Why:      No two sized inputs or repeats share a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const destination: string = fixture('launcher-records-speed');
    // ```
    let destination: std::path::PathBuf = fixture("launcher-records-speed");
    // The launcher directory inside that worktree root.
    let launchers: std::path::PathBuf = destination.join(LAUNCHER_DIRECTORY);
    // `create_dir_all` makes the cache folders above it too.
    fs::create_dir_all(launchers.as_path()).expect("make the launcher directory");
    for index in 0..count {
        // `format!` builds a distinct file name for this record.
        let name: String = format!("tool-{index:05}.{RECORD_EXTENSION}");
        // The JSON record that names another checkout's lock.
        let record: &str =
            r#"{"lockFile":"/other/checkout/chromapm.lock.json","real":"/other/checkout/tool"}"#;
        // `fs::write` writes the record file into the launcher directory.
        fs::write(launchers.join(name.as_str()).as_path(), record.as_bytes())
            .expect("write one launcher record");
    }
    return LauncherFolder {
        destination,
        count,
    };
}

/// What:
///     Times `stale_launch_records` over launcher folders of one size and four times that size.
/// Why:
///     A reader that read the worktree's lock once per record would grow with the square of the listing.
///     On 2026-12-25,
///     five runs on a rented Google Cloud machine (4 vCPUs,
///     c3-standard-4,
///     16 GiB,
///     Intel Xeon Platinum 8481C CPU @ 2.70 GHz) measured growth of 4.00 to 4.05 times for four times the records;
///     the helper's shared limit is eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reading the launcher listing grows with the records it holds', () => { ... });
/// ```
#[test]
fn reading_the_launcher_listing_grows_with_the_records_it_holds() {
    assert_time_grows_linearly(
        "many launcher records that name another checkout's lock",
        FIRST_RECORD_COUNT,
        launcher_folder,
        |folder: &mut LauncherFolder| {
            // What:     `stale_launch_records` reads the listing and every record in the worktree given.
            // Why:      That is the read the toolchain repair makes before it decides what to run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const stale = staleLaunchRecords(folder.destination);
            // ```
            let stale: Vec<std::path::PathBuf> = stale_launch_records(folder.destination.as_path());
            // `assert_eq!` fails unless every record came back as stale.
            assert_eq!(stale.len(), folder.count);
            // `black_box` keeps the result alive so the compiler cannot skip the read.
            black_box(stale);
        },
    );
}
