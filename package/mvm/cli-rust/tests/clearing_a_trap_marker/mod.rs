#![allow(dead_code)]
//! What:
//!     Removes a marker that an earlier trap case left behind.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use crate::Trap;
/// Import a type the helpers in this module use.
use std::fs;

/// Remove a marker left by one case before the next case runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearMarker(marker: string): void { if (fs.existsSync(marker)) fs.rmSync(marker); }
/// ```
pub(crate) fn clear_marker(trap: &Trap) {
    if trap.marker.exists() {
        fs::remove_file(trap.marker.as_path()).expect("the old marker must be removable");
    }
}
