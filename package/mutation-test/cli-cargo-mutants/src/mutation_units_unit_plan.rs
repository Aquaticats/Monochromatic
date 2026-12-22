//! What:
//!  The typed record of one planned campaign unit,
//!  shared by unit launching and image-tag preparation.
//! Why:
//!  Launching needs each unit's name,
//!  file and systemd-run arguments,
//!  while image preparation reads its file and tag.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { UnitPlan } from './plan.ts';
//! ```

/// Import serialization for fixture comparisons.
use serde::Serialize;

/// What:
///  `UnitPlan` is one file's campaign ready to start.
///  `file`,
///  `unit`,
///  `log_base` and `tag` own their texts because a plan outlives planning;
///  `systemd_run_arguments` owns its argument words for the same reason.
/// Why:
///  `launch_units` and `ensure_unit_images` read one typed plan shape without
///  re-deriving unit names,
///  log paths or tags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitPlan = {
///   readonly file: string;
///   readonly unit: string;
///   readonly logBase: string;
///   readonly tag: string;
///   readonly systemdRunArguments: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitPlan {
    /// Source file whose campaign the unit runs.
    pub file: String,
    /// Systemd unit name.
    pub unit: String,
    /// Attempt-log path prefix.
    pub log_base: String,
    /// Image tag this unit's campaign uses.
    pub tag: String,
    /// Arguments passed after the `systemd-run` program name.
    pub systemd_run_arguments: Vec<String>,
}
