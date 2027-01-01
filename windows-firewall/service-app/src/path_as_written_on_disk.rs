//! What:
//!     Writing the program or folder of a decision the way Windows writes it on disk.
//! Why:
//!     The event log of Windows reports paths in small letters,
//!     and a person types them as they like.
//!     Every decision that is stored or shown goes through this one function,
//!     so `C:\Games\App.exe` looks the same in every list and question.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function writeTargetAsOnDisk(target: Target): void
//! ```

/// What:
///     `wfwc_rule_core::is_windows_itself` recognizes `System`,
///     which has no file path on disk.
/// Why:
///     The letter case of Windows itself must not be looked up on disk as if it were a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWindowsItself } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::is_windows_itself;
/// What:
///     `wfwc_rule_core::{ Target, WindowsPath }` are what a decision is about and the path type inside it.
/// Why:
///     The path of a target is replaced by one with the letters as on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Target,
    WindowsPath,
};

/// What:
///     `write_target_as_on_disk` replaces the path in `target` by the same path with the letters as on disk.
///     `&mut Target` lets it change the target of the caller in place.
///     A path that is not there stays as it is,
///     and a port has none.
/// Why:
///     Comparing paths never looks at the size of letters,
///     so only what a person reads changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTargetAsOnDisk(target: Target): void
/// ```
pub(crate) fn write_target_as_on_disk(target: &mut Target) {
    // The first two kinds have a path, and `..` leaves the other fields of a program alone.
    match target {
        Target::Program {
            path,
            ..
        } => {
            // What: `is_windows_itself(path)` checks the one classifier for `System`.
            // Why: Windows itself has no file on disk whose letter case could be read.
            if is_windows_itself(path) {
                return;
            }
            let on_disk: String = wfwc_windows_access::disk_case_path(path.as_str());
            // `*path` is the path inside the target, not only the name for it here.
            *path = WindowsPath::new(on_disk.as_str());
        }
        Target::Folder {
            path,
        } => {
            let on_disk: String = wfwc_windows_access::disk_case_path(path.as_str());
            // `*path` is the path inside the target, not only the name for it here.
            *path = WindowsPath::new(on_disk.as_str());
        }
        Target::Port {
            ..
        } => {}
    }
}
