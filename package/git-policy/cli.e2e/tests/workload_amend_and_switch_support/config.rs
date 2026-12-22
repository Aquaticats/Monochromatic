//! What:
//!  Behavior controls for one amend and switch replay stand-in.
//! Why:
//!  Captured cases differ in failure injection,
//!  barrier mode and held-editor mode.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ReplayConfig = { realGit; baseOid; sideOid; ... };
//! ```

use std::sync::Arc;

/// What:
///  Every control the replay process and scripted amend reader need.
/// Why:
///  One typed record replaces loose case arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const config: ReplayConfig = { ... };
/// ```
pub(crate) struct ReplayConfig {
    /// Fixed commit ID returned by `rev-parse HEAD`.
    pub base_oid: String,
    /// Fixed commit ID returned by `rev-parse refs/heads/side`.
    pub side_oid: String,
    /// Fixed staged blob ID returned by `ls-files --stage`.
    pub staged_oid: String,
    /// Exact staged blob bytes returned by `cat-file blob`.
    pub staged_bytes: Vec<u8>,
    /// Real-Git command substring that fails with exit 128.
    pub fail_on: Option<String>,
    /// Wrapper commit argument substring that fails with exit 7.
    pub wrapper_fail_on: Option<String>,
    /// Whether the held commit writes its `editor-open` marker and exits 1.
    pub branch_held: bool,
    /// Optional four-party barrier for concurrent wrapper commits.
    pub barrier: Option<Arc<tokio::sync::Barrier>>,
}
