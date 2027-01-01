//! What:
//!     Holds the graph read failure facts and formats the one-line diagnostic for the actual outcome.
//! Why:
//!     A stale or unreadable graph must say whether the call runs on the standard executor or is refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type GraphFailureInfo = { reason: string; staleLock: boolean };
//! function diagnosticLine(target: CrateTarget, failure: GraphFailureInfo, willRefuse: boolean): string;
//! ```

/// What:
///     `CrateTarget` supplies the crate name,
///     manifest path and crate folder named in the diagnostic.
/// Why:
///     The one-line message names the affected crate and both paths a caller can inspect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::CrateTarget;

/// What:
///     `GraphFailureInfo` records why the normal dependency graph could not be read and whether the lock is stale.
/// Why:
///     The caller only knows whether the call is refused after the standard-executor lock attempt,
///     so the diagnostic is formatted from that actual outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GraphFailureInfo = { reason: string; staleLock: boolean };
/// ```
pub(crate) struct GraphFailureInfo {
    /// The Cargo or lock reason text shown inside the parentheses.
    pub(crate) reason: String,
    /// Whether Cargo refused the lock as stale rather than failed for another graph reason.
    pub(crate) stale_lock: bool,
}

/// What:
///     `impl GraphFailureInfo` formats the one diagnostic line for the outcome.
/// Why:
///     A running call says async calls use the standard executor,
///     while a refused call says it is refused and keeps the same `cargo tree` inspection command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function diagnosticLine(target: CrateTarget, failure: GraphFailureInfo, willRefuse: boolean): string {
///   const outcome = willRefuse ? 'this call is refused' : failure.staleLock ? 'async calls from this crate will run on the standard executor until the lock is updated' : 'async calls from this crate will run on the standard executor until Cargo can read the graph';
///   return `rust-cli-fy: cannot read the normal dependency graph of crate ${target.packageName} at ${target.manifestPath} (${failure.reason}); ${outcome}; run cargo tree ... --locked ...`;
/// }
/// ```
impl GraphFailureInfo {
    /// What:
    ///     Formats the one-line graph diagnostic for a refused or running call.
    /// Why:
    ///     The output states the outcome the caller will actually see,
    ///     names the crate and failure,
    ///     and suggests a `--locked` tree command that cannot rewrite the lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return `rust-cli-fy: cannot read the normal dependency graph of crate ...`;
    /// ```
    pub(crate) fn diagnostic_line(
        &self,
        target: &CrateTarget,
        will_refuse: bool,
    ) -> String {
        // `outcome` states what happens to async calls in this call.
        let outcome: &str = if will_refuse {
            "this call is refused"
        } else if self.stale_lock {
            "async calls from this crate will run on the standard executor until the lock is updated"
        } else {
            "async calls from this crate will run on the standard executor until Cargo can read the graph"
        };
        // `repair` names the lock update or graph fix after the inspection command.
        let repair: &str = if self.stale_lock {
            "update the called crate's Cargo.lock with `cargo generate-lockfile` or `cargo update`, and retry"
        } else {
            "fix it, and retry"
        };
        return format!(
            "rust-cli-fy: cannot read the normal dependency graph of crate {} at {} ({}); {}; run `cargo tree --manifest-path {} --package {} --locked --edges normal,no-proc-macro` in {} to see the Cargo error, {}",
            target.package_name,
            target.manifest_path.display(),
            self.reason,
            outcome,
            target.manifest_path.display(),
            target.package_name,
            target.crate_directory.display(),
            repair
        );
    }
}
