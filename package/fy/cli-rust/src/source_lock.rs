//! What:
//!     Reads the called crate's workspace Cargo.lock and explains a Cargo refusal to change it.
//! Why:
//!     Calls and `--list` share the same missing-lock and stale-lock messages,
//!     and both refuse before creating generated entry files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readSourceLock(target: CrateTarget): Uint8Array;
//! function lockfileRefusal(target: CrateTarget, stderr: string): Error | undefined;
//! ```

/// What:
///     `CrateTarget` carries the workspace lock path and crate folder named in lock failures.
/// Why:
///     The same crate facts name the missing lock,
///     the unreadable lock and the stale lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::CrateTarget;
/// What:
///     `CliError` carries the plain message printed for a lock failure.
/// Why:
///     `?` returns the message instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CliError } from './error.ts';
/// ```
use crate::error::CliError;
/// What:
///     `fs` reads the called crate's Cargo.lock bytes.
///     Its sibling `File` would open a stream instead of reading the whole lock.
/// Why:
///     The lock check needs only whether the file is readable before entry setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
///     `read_source_lock` reads the called crate's workspace Cargo.lock before entry setup.
/// Why:
///     A missing or unreadable lock is refused with a fix before any target folder file is created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSourceLock(target: CrateTarget): Uint8Array {
///   try { return readFileSync(target.workspaceLockPath); }
///   catch (error) { throw new Error(`... run \`cargo generate-lockfile\` ...`); }
/// }
/// ```
pub(crate) fn read_source_lock(target: &CrateTarget) -> Result<Vec<u8>, CliError> {
    // `fs::read` reads the whole lockfile or reports the operating system error.
    match fs::read(&target.workspace_lock_path) {
        Ok(bytes) => return Ok(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Err(CliError::new(format!(
                "the called crate at {} has no Cargo.lock; run `cargo generate-lockfile` there (or in its workspace root) and retry",
                target.crate_directory.display()
            )));
        }
        Err(error) => {
            return Err(CliError::new(format!(
                "cannot read the called crate's Cargo.lock at {}: {error}; check its permissions or run `cargo generate-lockfile` there and retry",
                target.workspace_lock_path.display()
            )));
        }
    }
}

/// What:
///     `stale_lock_error` names a Cargo.lock that does not match its manifest and both update fixes.
/// Why:
///     Cargo's own refusal names the tool's internal `--locked` flag instead of the caller's fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function staleLockError(target: CrateTarget): Error {
///   return new Error(`the called crate's Cargo.lock at ${target.workspaceLockPath} does not match its Cargo.toml; ...`);
/// }
/// ```
pub(crate) fn stale_lock_error(target: &CrateTarget) -> CliError {
    // `format!` names both the stale lock and the folder where the fix runs.
    return CliError::new(format!(
        "the called crate's Cargo.lock at {} does not match its Cargo.toml; Cargo refused to change it while building. Update the called crate's lockfile with `cargo generate-lockfile` or `cargo update` in {} and retry.",
        target.workspace_lock_path.display(),
        target.crate_directory.display()
    ));
}

/// What:
///     `lockfile_refusal` recognizes Cargo's refusal to change a stale lock under `--locked`.
/// Why:
///     Call builds and rustdoc builds turn the same Cargo refusal into the same plain update message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockfileRefusal(target: CrateTarget, stderr: string): Error | undefined {
///   for (const line of stderr.split('\n')) {
///     if (!line.startsWith('error:')) continue;
///     if (line.includes('--locked') || line.includes('cannot update the lock file') || line.includes('needs to be updated')) return staleLockError(target);
///   }
/// }
/// ```
pub(crate) fn lockfile_refusal(
    target: &CrateTarget,
    stderr: &str,
) -> Option<CliError> {
    for line in stderr.lines() {
        // Only Cargo's own error lines may choose the stale-lock explanation.
        if !(line == "error:" || line.starts_with("error: ")) {
            continue;
        }
        // Cargo's lock refusal mentions one of these phrases when `--locked` stops an update.
        if line.contains("--locked")
            || line.contains("cannot update the lock file")
            || line.contains("needs to be updated")
        {
            // `Some` wraps the shared stale-lock message for the caller to return.
            return Some(stale_lock_error(target));
        }
    }
    // `None` means Cargo failed for another reason.
    return None;
}
