//! What:
//!     Mapping a kernel device path such as `\device\harddiskvolume3\a.exe`
//!     to the drive-letter path a person recognises.
//! Why:
//!     Windows event 5157 names the program by its device path,
//!     while a firewall rule and a person use `C:\...`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type DeviceMapping = { device: string; driveLetter: string };
//! export function driveLetterPath(path: string, mappings: DeviceMapping[]): string
//! ```

/// What:
///     `DeviceMapping` pairs one kernel device prefix with the drive letter Windows mounted it as.
///     Its sibling is a bare pair of strings,
///     which would not say which side is the letter.
/// Why:
///     The event log parser receives plain mappings so it can run on Linux tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeviceMapping = { device: string; driveLetter: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeviceMapping {
    /// The kernel path prefix Windows reports,
    /// such as `\Device\HarddiskVolume2`.
    pub device: String,
    /// The drive letter that prefix is mounted as,
    /// such as `C`.
    pub drive_letter: char,
}

/// What:
///     `drive_letter_path` replaces a matching device prefix with `X:` and keeps the rest.
///     The match ignores ASCII letter case because Windows path text does.
///     It returns owned text because the prefix is replaced;
///     no mapping found returns the input unchanged.
/// Why:
///     Event 5157 names `\device\harddiskvolume2\...`,
///     and wfwc's lists and rules use drive-letter paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function driveLetterPath(path: string, mappings: DeviceMapping[]): string
/// ```
pub fn drive_letter_path(
    path: &str,
    mappings: &[DeviceMapping],
) -> String {
    for mapping in mappings {
        let prefix: &str = mapping.device.as_str();
        // `get(..prefix.len())` returns nothing when the prefix length falls inside a Unicode character.
        let Some(head) = path.get(..prefix.len()) else {
            continue;
        };
        if !head.eq_ignore_ascii_case(prefix) {
            continue;
        }
        let Some(rest) = path.get(prefix.len()..) else {
            continue;
        };
        if !rest.starts_with('\\') {
            continue;
        }
        // `format!` builds `C:\rest` in owned text.
        return format!("{}:{rest}", mapping.drive_letter);
    }
    return path.to_string();
}

/// What:
///     `mod tests` declares `src/device_map_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls cover a matching device prefix,
///     an unknown device and the separator a prefix needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `device_map_tests.rs` beside `device_map.rs`.
/// ```
#[cfg(test)]
#[path = "device_map_tests.rs"]
mod tests;
