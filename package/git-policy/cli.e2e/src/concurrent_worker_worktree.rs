//! What:
//!  Worktree writes and reads,
//!  index entry capture and the attempt message token.
//! Why:
//!  The concurrent worker records what it wrote to the worktree,
//!  captures explicit paths from the worktree and index paths from the index,
//!  and embeds an attempt token in every commit message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './worker-fixture.ts': writeWorktree, readWorktree, readIndexEntry, attemptToken
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger_model::{
    CapturedBytes,
    CapturedPath,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_process::ConcurrentWorkerProcess;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_repository::{
    ConcurrentWorkerRepository,
    real_git_output,
    real_git_spec,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::fs;

/// What:
///  Build the message token for an attempt label.
/// Why:
///  The token appears in the commit message and identifies the attempt in history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `E2E-TOKEN-${label}`
/// ```
pub fn attempt_token(label: &str) -> String {
    return format!("E2E-TOKEN-{label}");
}

/// What:
///  Copy captured bytes into their ledger newtype.
/// Why:
///  Write recording keeps exact bytes beside the repository path.
fn captured_bytes_of(data: &[u8]) -> CapturedBytes {
    return CapturedBytes(data.to_vec());
}

/// What:
///  Write or remove one worktree path and record the harness intent in the ledger.
/// Why:
///  Later observation compares repository state against the last written or removed content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeWorktree({ repository, ledger, path, bytes });
/// ```
pub async fn write_worktree(
    repository: &dyn ConcurrentWorkerRepository,
    ledger: &mut WorkloadLedger,
    path: &str,
    bytes: Option<&[u8]>,
) -> Result<(), String> {
    let absolute = repository.worktree().join(path);
    match bytes {
        None => match fs::remove_file(&absolute) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        },
        Some(content) => {
            if let Some(parent) = absolute.parent()
                && let Err(error) = fs::create_dir_all(parent)
            {
                return Err(error.to_string());
            }
            if let Err(error) = fs::write(&absolute, content) {
                return Err(error.to_string());
            }
        }
    }
    let entry = CapturedPath {
        path: path.to_owned(),
        bytes: bytes.map(captured_bytes_of),
    };
    ledger.record_worktree(&entry);
    return Ok(());
}

/// What:
///  Read worktree bytes for one repository path.
/// Why:
///  Launch captures explicit and amend paths from the worktree,
///  and a missing path is recorded without bytes rather than as an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readWorktree({ repository, path });
/// ```
pub async fn read_worktree(
    repository: &dyn ConcurrentWorkerRepository,
    path: &str,
) -> Result<CapturedPath, String> {
    let absolute = repository.worktree().join(path);
    match fs::read(&absolute) {
        Ok(data) => {
            return Ok(CapturedPath {
                path: path.to_owned(),
                bytes: Some(CapturedBytes(data)),
            });
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(CapturedPath {
                path: path.to_owned(),
                bytes: None,
            });
        }
        Err(error) => return Err(error.to_string()),
    }
}

/// What:
///  Read the stage-zero index bytes of one repository path.
/// Why:
///  An index-mode attempt captures what the index will commit,
///  not what the worktree currently holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listed = await realGit({ repository, args: ['ls-files', '--stage', '-z', '--', path] });
/// const [, oid] = listed.split(' ');
/// if (listed === '' || oid === undefined) return { path };
/// return { path, bytes: await runBytes({ command: repository.realGit, args: ['cat-file', 'blob', oid], ... }) };
/// ```
pub async fn read_index_entry(
    process: &dyn ConcurrentWorkerProcess,
    repository: &dyn ConcurrentWorkerRepository,
    path: &str,
) -> Result<CapturedPath, String> {
    let listed: String = real_git_output(
        process,
        repository,
        &["ls-files", "--stage", "-z", "--", path],
    )
    .await?;
    if listed.is_empty() {
        return Ok(CapturedPath {
            path: path.to_owned(),
            bytes: None,
        });
    }
    let mut fields = listed.split(' ');
    let _mode = fields.next();
    let Some(blob_oid) = fields.next() else {
        return Ok(CapturedPath {
            path: path.to_owned(),
            bytes: None,
        });
    };
    let spec = real_git_spec(repository, &["cat-file", "blob", blob_oid]);
    let bytes: Vec<u8> = process.read_bytes(&spec).await?;
    return Ok(CapturedPath {
        path: path.to_owned(),
        bytes: Some(CapturedBytes(bytes)),
    });
}

/// What:
///  Fixture and unit controls for the worker worktree and index functions.
/// Why:
///  These tests replay the committed worktree,
///  token and editor option captures and run real Git index cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_worker_worktree_tests.rs and concurrent_worker_index_capture_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_worker_worktree_tests.rs"]
mod tests;

/// What:
///  Controls that replay the real-Git index capture fixture.
/// Why:
///  Index capture reads Git's stage-zero object bytes,
///  so its controls use the supervised process boundary and real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_worker_index_capture_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_worker_index_capture_tests.rs"]
mod index_capture_tests;
