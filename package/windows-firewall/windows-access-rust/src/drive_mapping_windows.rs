//! What:
//!     Reading the kernel device path mounted for each drive letter.
//! Why:
//!     Event 5157 names programs by device paths such as `\Device\HarddiskVolume2`,
//!     and the event log reader maps them to drive letters with this list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function driveMappings(): DeviceMapping[]
//! ```

/// What:
///     `crate::device_map::DeviceMapping` pairs one device prefix with its drive letter.
/// Why:
///     The pure mapping function takes these plain pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeviceMapping } from './device_map.ts';
/// ```
use crate::device_map::DeviceMapping;
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A failed device query returns an error keeping Windows' message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::version_value::string_from_wide_units` decodes the UTF-16 device path Windows returns.
/// Why:
///     `QueryDosDeviceW` writes UTF-16 code units terminated by zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value::string_from_wide_units;
/// What:
///     `windows::Win32::Storage::FileSystem::QueryDosDeviceW` reports the device path mounted at a drive letter.
/// Why:
///     Windows' own mount table maps each drive letter to its kernel device path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to QueryDosDeviceW.
/// ```
use windows::Win32::Storage::FileSystem::QueryDosDeviceW;
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend the wide drive name and buffer.
/// Why:
///     `QueryDosDeviceW` takes a wide drive name and fills a wide buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide-string types.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `DEVICE_BUFFER_UNITS` is the number of UTF-16 units the test/general buffer holds for one device path.
///     `usize` matches slice lengths;
///     its sibling `u32` would need a cast at the slice boundary.
/// Why:
///     Windows device paths are far shorter than this buffer,
///     which also leaves room for its zero unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEVICE_BUFFER_UNITS = 1024;
/// ```
const DEVICE_BUFFER_UNITS: usize = 1024;

/// What:
///     `drive_mappings` lists each present drive letter beside the device path Windows reports for it.
/// Why:
///     The event log parser needs the plain pairs to give event 5157 a drive-letter program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driveMappings(): DeviceMapping[]
/// ```
pub(crate) fn drive_mappings() -> Result<Vec<DeviceMapping>, AccessError> {
    // `Vec::new()` starts an empty owned list of device mappings.
    let mut mappings: Vec<DeviceMapping> = Vec::new();
    for letter in b'A'..=b'Z' {
        // `char::from` turns the drive byte into the letter the mapping stores.
        let drive_letter: char = char::from(letter);
        let drive_name: String = format!("{drive_letter}:");
        let drive_wide: HSTRING = HSTRING::from(drive_name.as_str());
        // `[0u16; DEVICE_BUFFER_UNITS]` is the wide buffer `QueryDosDeviceW` fills.
        let mut buffer: [u16; DEVICE_BUFFER_UNITS] = [0u16; DEVICE_BUFFER_UNITS];
        // SAFETY: the drive name is null-terminated and the buffer's length travels with it.
        let length: u32 =
            unsafe { QueryDosDeviceW(PCWSTR(drive_wide.as_ptr()), Some(&mut buffer)) };
        if length == 0 {
            continue;
        }
        let device: String = string_from_wide_units(&buffer);
        if device.is_empty() {
            continue;
        }
        mappings.push(DeviceMapping {
            device,
            drive_letter,
        });
    }
    return Ok(mappings);
}
