//! What:
//!     The worktree path's digest and the old template name that is still looked up.
//! Why:
//!     A template made yesterday must still be found by today's run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/run-commit-name-words.ts and run-commit-machine-name.ts
//! ```

/// Import the prefix normaliser.
use super::words::{
    js_slice_prefix,
    normalise_run_commit_prefix,
};
/// Import the digest helper.
use crate::sha256_text::sha256_hex_of_parts;

/// Hexadecimal characters kept from the SHA-256 digest of the worktree path.
const WORKTREE_HASH_HEX_LENGTH: usize = 12;

/// Prefix the old name carries when the caller names none.
const DEFAULT_RUN_COMMIT_PREFIX: &str = "wt-";

/// What:
///     `fn worktree_digest_of(canonical_top: &str) -> String` digests the canonical worktree path.
/// Why:
///     Two worktrees get different templates and the same one finds its template again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreeDigestOf({ root }: { root: string }): Promise<string>
/// ```
pub fn worktree_digest_of(canonical_top: &str) -> String {
    let hex = sha256_hex_of_parts(&[canonical_top]);
    return js_slice_prefix(hex.as_str(), WORKTREE_HASH_HEX_LENGTH);
}

/// What:
///     `fn legacy_worktree_machine_name_of(canonical_top: &str, prefix: Option<&str>) -> Result<String, String>`
///     answers the old template name of this worktree.
/// Why:
///     A newer mvm looks this name up so a warm template made yesterday is still found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function legacyWorktreeMachineNameOf({ root, prefix }: { root: string; prefix?: string }): Promise<string>
/// ```
pub fn legacy_worktree_machine_name_of(
    canonical_top: &str,
    prefix: Option<&str>,
) -> Result<String, String> {
    let digest = worktree_digest_of(canonical_top);
    let legacy_prefix = match prefix {
        Some(given) => normalise_run_commit_prefix(given)?,
        None => String::from(DEFAULT_RUN_COMMIT_PREFIX),
    };
    return Ok(format!("{legacy_prefix}{digest}"));
}
