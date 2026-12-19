//! What:
//! Runs the Cargo last-use database check for one shadow start and writes its one outcome line.
//! Why:
//! The shim calls this once before a command runs,
//! and a command entering the private Cargo namespace must check the shared database without changing the shared
//! Cargo home's verified record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // global-cache-repair/report.ts
//! export function repairAndReportCargoGlobalCache(entersPrivateNamespace: boolean): void;
//! ```

/// What:
/// `use super::GlobalCacheOutcome;` imports the outcome type this module reports.
/// Why:
/// The check returns the outcome this module prints the line for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GlobalCacheOutcome } from './global-cache-repair.ts';
/// ```
use super::GlobalCacheOutcome;
/// What:
/// `use super::cargo_home_from_environment;` imports the Cargo home resolver.
/// Why:
/// The check reads the Cargo home Cargo itself will use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cargoHomeFromEnvironment } from './global-cache-repair.ts';
/// ```
use super::cargo_home_from_environment;
/// What:
/// `use super::outcome_line;` imports the one-line outcome formatter.
/// Why:
/// A deletion or refusal prints exactly the line that formatter builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outcomeLine } from './global-cache-repair/outcome-line.ts';
/// ```
use super::outcome_line;
/// What:
/// `use super::repair_cargo_global_cache_updating;` imports the check with its verified-record update switch.
/// Why:
/// A command entering the private Cargo namespace must leave the shared Cargo home's record untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repairCargoGlobalCacheUpdating } from './global-cache-repair.ts';
/// ```
use super::repair_cargo_global_cache_updating;
/// What:
/// `use super::verified_record::record_path;` imports the name of the verified record beside Cargo's database.
/// Why:
/// The check reads and updates that record for commands that stay on the shared Cargo home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordPath } from './verified-record.ts';
/// ```
use super::verified_record::record_path;
/// What:
/// `use std::io::Write;` imports the trait that writes bytes.
/// Why:
/// A failed write of the one stderr line is ignored so it cannot abort the shadow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeSync } from 'node:fs';
/// ```
use std::io::Write;
/// What:
/// `use std::path::PathBuf;` imports the owned path type.
/// Why:
/// The record path is built inside the Cargo home before the check runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string
/// ```
use std::path::PathBuf;

/// What:
/// `pub fn repair_and_report_cargo_global_cache(enters_private_namespace: bool)` checks Cargo's shared database before
/// cargo runs and prints the one line a deletion or refusal earned.
/// Why:
/// The shim calls this before it enters a private Cargo namespace,
/// inside that namespace the private `.global-cache` belongs to that run and must not be read or locked,
/// and a command that enters the namespace must leave the shared Cargo home unchanged,
/// so it neither writes nor removes the verified record there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairAndReportCargoGlobalCache(entersPrivateNamespace: boolean): void {
///   if (process.env.CARGO_SHADOW_PRIVATE_NAMESPACE_ACTIVE) return;
///   const home = cargoHomeFromEnvironment();
///   if (home === undefined) return;
///   const line = outcomeLine(repairCargoGlobalCacheUpdating(home, !entersPrivateNamespace));
///   if (line !== undefined) try { writeSync(2, line + '\n'); } catch {}
/// }
/// ```
pub fn repair_and_report_cargo_global_cache(enters_private_namespace: bool) {
    if crate::private_build_home::inside_private_namespace() {
        return;
    }
    // `let Some(..) else` binds the Cargo home when both variables allow one and returns otherwise.
    let Some(cargo_home) = cargo_home_from_environment() else {
        return;
    };
    let record: PathBuf = record_path(&cargo_home);
    let outcome: GlobalCacheOutcome =
        repair_cargo_global_cache_updating(&cargo_home, &record, !enters_private_namespace);
    // `if let Some(..)` prints only when the outcome earned a line.
    if let Some(line) = outcome_line(&outcome) {
        // `write_all` returns an error for a closed stderr, and ignoring it keeps cargo running.
        let _ = std::io::stderr().write_all(format!("{line}\n").as_bytes());
    }
}
