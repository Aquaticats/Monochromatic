//! Controls for turning kernel device paths into drive-letter paths.

/// What:
///     `use super::*;` pulls `DeviceMapping` and `drive_letter_path` out of `device_map.rs` into this test module,
///     its private helpers included.
/// Why:
///     The controls below hand kernel device paths and a mapping table to the one function this file tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as deviceMap from './device_map.ts';
/// ```
use super::*;

/// A kernel path with the matching device prefix becomes a drive-letter path.
#[test]
fn matching_device_prefix_becomes_drive_letter() {
    // What:     `vec![DeviceMapping { ... }]` builds a heap list of one mapping;
    //           `.to_string()` copies the borrowed device path into an owned `String`.
    // Why:      The mapping is what Windows' own device list reports for drive `C`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mappings = [{ device: '\\Device\\HarddiskVolume2', driveLetter: 'C' }];
    // ```
    let mappings: Vec<DeviceMapping> = vec![DeviceMapping {
        device: r"\Device\HarddiskVolume2".to_string(),
        drive_letter: 'C',
    }];
    // `&mappings` lends the list to the mapping call, which compares device prefixes in lower case.
    let path: String = drive_letter_path(
        r"\device\harddiskvolume2\windows\system32\cmd.exe",
        &mappings,
    );
    assert_eq!(path, r"C:\windows\system32\cmd.exe");
}

/// A path on a device with no drive letter stays as Windows reported it.
#[test]
fn unknown_device_path_is_unchanged() {
    let mappings: Vec<DeviceMapping> = vec![DeviceMapping {
        device: r"\Device\HarddiskVolume2".to_string(),
        drive_letter: 'C',
    }];
    // `let path: &str = ...` borrows the literal straight into the call below;
    // the literal outlives the call because it is baked into the binary.
    let path: &str = r"\Device\HarddiskVolume9\app.exe";
    assert_eq!(drive_letter_path(path, &mappings), path);
}

/// A prefix that only starts the same way without a following backslash is not a match.
#[test]
fn prefix_needs_a_path_separator_after_it() {
    let mappings: Vec<DeviceMapping> = vec![DeviceMapping {
        device: r"\Device\HarddiskVolume2".to_string(),
        drive_letter: 'C',
    }];
    // The `20` here starts like the mapped `2` but has no backslash after it,
    // which is the case this control guards.
    let path: &str = r"\Device\HarddiskVolume20\app.exe";
    assert_eq!(drive_letter_path(path, &mappings), path);
}

/// A later drive letter is found when two devices are mounted.
#[test]
fn second_mapping_is_used_when_it_matches() {
    let mappings: Vec<DeviceMapping> = vec![
        DeviceMapping {
            device: r"\Device\HarddiskVolume2".to_string(),
            drive_letter: 'C',
        },
        DeviceMapping {
            device: r"\Device\HarddiskVolume4".to_string(),
            drive_letter: 'D',
        },
    ];
    assert_eq!(
        drive_letter_path(r"\Device\HarddiskVolume4\tools\a.exe", &mappings),
        r"D:\tools\a.exe"
    );
}
