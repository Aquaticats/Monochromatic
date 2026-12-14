//! What:
//! The one download every installer shares,
//! refused unless the bytes' SHA-256 equals the value the lock holds.
//! Why:
//! The bytes are written beside the target,
//! hashed while they stream in,
//! compared with the lock,
//! and renamed into place only on a match,
//! so no unverified file ever sits at the path an installer installs from.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-download-a-lock-checks.ts
//! export function downloadVerified(ctx: Context, url: string, target: string, sha256: string): string;  // throws
//! ```

/// Imports `fs` from `std`,
/// the module that removes a refused download and renames a verified one.
use std::fs;
/// Imports `Path` and `PathBuf` from `std::path`,
/// the borrowed path a caller hands in and the owned one this function hands back.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from the toolchain context module,
/// whose `http` seam streams the bytes.
use super::super::context::Context;
/// Imports `ToolchainError` from the toolchain error module,
/// the failure a refused download answers with.
use super::super::error::ToolchainError;
/// Recheck the cached archive against the digest the caller supplied.
use super::super::hash::cached_digest;
/// Imports the largest download this command accepts from the HTTP module,
/// so a stream that never ends is cut off rather than filling the disk.
use super::super::http::DEFAULT_MAX_DOWNLOAD_BYTES;
/// Imports the file name of a path as the operating system holds it,
/// which carries no encoding assumption,
/// because the temporary name beside the target is built from it.
use super::super::util::file_name_os;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Downloads `url` to `target`,
/// refusing the file unless its SHA-256 equals `sha256` (the value in the lock).
/// Why:
/// This is the verification step of the bootstrap and of every archive install:
/// the bytes are written beside the target,
/// hashed while they stream in,
/// compared with the lock,
/// and renamed into place only on a match,
///           so an unverified file never sits at the target path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function downloadVerified(ctx: Context, url: string, target: string, sha256: string): string
/// ```
pub fn download_verified(
    ctx: &Context,
    url: &str,
    target: &Path,
    sha256: &str,
) -> Result<PathBuf, ToolchainError> {
    // Only the lock can authorize a hit. A miss keeps the existing verified
    // download and atomic rename so a failed transfer cannot replace the old copy.
    if cached_digest(target, DEFAULT_MAX_DOWNLOAD_BYTES).as_deref() == Some(sha256) {
        return Ok(target.to_path_buf());
    }
    let mut temporary_name = file_name_os(target);
    temporary_name.push(".download");
    let temporary: PathBuf = target.with_file_name(temporary_name);
    let observed: String = match ctx
        .http
        .download(url, &temporary, DEFAULT_MAX_DOWNLOAD_BYTES)
    {
        Ok(hash) => hash,
        Err(error) => {
            // Best effort: a partial download is useless, and the error below is what matters.
            let _ = fs::remove_file(&temporary);
            return Err(ToolchainError::failure(format!("download failed: {error}")));
        }
    };
    if observed != sha256 {
        let _ = fs::remove_file(&temporary);
        return Err(ToolchainError::failure(format!(
            "SHA-256 mismatch for {url}: the lock expects {sha256}, the download is {observed}; \
             the file was discarded and nothing was installed from it"
        )));
    }
    if let Err(error) = fs::rename(&temporary, target) {
        // Best effort: the verified temporary is useless at its name, and the error below is what matters.
        let _ = fs::remove_file(&temporary);
        return Err(ToolchainError::failure(format!(
            "cannot move the verified download to {}: {error}",
            shown_in_a_sentence(target)
        )));
    }
    return Ok(target.to_path_buf());
}
