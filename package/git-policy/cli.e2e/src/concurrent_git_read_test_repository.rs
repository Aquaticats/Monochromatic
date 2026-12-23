//! What:
//!  Test-only repository handle and path normalization for the Git read fixtures.
//! Why:
//!  Real Git reads run against one deterministic fixture repository
//!  and compare symbolic commit names and root placeholders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture repository handle for git-read-cases.json
//! ```

/// Import the Git read target and checked helper.
/// What:
///     `GitReadTarget` names the worktree and environment.
/// Why:
///     Cases build their target from the materialized worktree and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture.ts';
/// ```
use crate::concurrent_git_read_target::GitReadTarget;

/// Import the complete environment map and path types.
/// What:
///     `BTreeMap` owns the isolated environment,
///     and `Path`/`PathBuf` name fixture directories.
/// Why:
///     The handle stores the materialized paths and borrows one for conversions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::collections::BTreeMap;
/// What:
///  `Path` is a borrowed filesystem path slice.
///  Its sibling `PathBuf` owns and grows a path,
///  and `&str` is plain text with no path rules.
/// Why:
///  `target_for` takes an optional Git executable as a borrowed path it copies into the target,
///  so a case can name its own Git or fall back to `REAL_GIT`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string; // TS has no separate path type
/// ```
use std::path::Path;
/// What:
///  `PathBuf` is an owned,
///  growable filesystem path.
///  Its sibling `Path` is a borrowed slice of one,
///  and `String` is plain text with no path rules.
/// Why:
///  the handle stores its fixture folder and worktree as owned paths that outlive the materializer call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the temporary directory type.
/// What:
///     `TempDir` removes the fixture repository when the handle is dropped.
/// Why:
///     The repository lives only for one verification run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtempDisposable(join(scratchRoot(), 'repo-'))
/// ```
use tempfile::TempDir;

/// Import the captured fixture JSON value type.
/// What:
///     `Value` holds the captured recipe and read expectations.
/// Why:
///     The test modules share one parser for the fixture document and its byte arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('git-read-cases.json', 'utf8'))
/// ```
use serde_json::Value;

/// What:
///  Read the captured Git read fixture document.
/// Why:
///  Recipe and all read expectations live in one committed oracle file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('git-read-cases.json', 'utf8'))
/// ```
pub(crate) fn git_read_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-git-read/git-read-cases.json"
    ))
    .expect("the git read reference fixture is JSON");
}

/// What:
///  Read a JSON byte array field.
/// Why:
///  Tree,
///  merge and state cases store exact bytes as number arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(row)
/// ```
pub(crate) fn bytes_field(value: &Value) -> Vec<u8> {
    return serde_json::from_value(value.clone()).expect("the fixture byte array is numbers");
}

/// What:
///  Absolute path of the real Git executable used by the captured fixtures.
/// Why:
///  The TypeScript fixture setup names `/usr/bin/git` as the real Git executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYSTEM_GIT_DIRECTORY = '/usr/bin';
/// ```
pub(crate) const REAL_GIT: &str = "/usr/bin/git";

/// What:
///  One materialized fixture repository and its symbolic commit map.
/// Why:
///  Cases resolve commit tokens to actual IDs and normalize actual IDs back to tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { repository, empty, notRepo, remote, commits }
/// ```
pub(crate) struct TestRepository {
    /// Temporary directory owning every fixture path.
    pub(crate) _temp: TempDir,
    /// Scenario root directory.
    pub root: PathBuf,
    /// Main repository worktree.
    pub worktree: PathBuf,
    /// Empty Git repository path.
    pub empty_worktree: PathBuf,
    /// Plain non-repository directory path.
    pub not_repo: PathBuf,
    /// Path of the absent Git executable used for start rejection.
    pub missing_git: PathBuf,
    /// Complete isolated environment.
    pub env: BTreeMap<String, String>,
    /// Symbolic commit name to actual commit ID.
    pub commits: BTreeMap<String, String>,
    /// Actual commit ID to `commit:<name>` token.
    pub oid_tokens: BTreeMap<String, String>,
}

/// What:
///  Build a read target for one named fixture worktree and optional Git executable.
/// Why:
///  Captured cases name the main,
///  empty and non-repository targets and one absent executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// targetFor(worktree, realGit)
/// ```
impl TestRepository {
    /// What:
    ///  Return the target named by a fixture worktree label.
    /// Why:
    ///  Every real-Git case runs with one complete environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { worktree, realGit, realEnv }
    /// ```
    pub(crate) fn target_for(
        &self,
        worktree_kind: &str,
        real_git: Option<&Path>,
    ) -> GitReadTarget {
        let worktree: PathBuf = match worktree_kind {
            "main" => self.worktree.clone(),
            "empty" => self.empty_worktree.clone(),
            _ => self.not_repo.clone(),
        };
        let executable: PathBuf = match real_git {
            Some(path) => path.to_path_buf(),
            None => PathBuf::from(REAL_GIT),
        };
        return GitReadTarget {
            worktree,
            real_git: executable,
            real_env: self.env.clone(),
        };
    }

    /// What:
    ///  Translate a fixture `commit:<name>` token to the materialized commit ID.
    /// Why:
    ///  Inputs name commits symbolically because their IDs vary with commit time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// token.startsWith('commit:') ? oids.get(token.slice(7)) : token
    /// ```
    pub(crate) fn resolve_commit(
        &self,
        token: &str,
    ) -> String {
        if let Some(name) = token.strip_prefix("commit:") {
            return match self.commits.get(name) {
                Some(oid) => oid.clone(),
                None => token.to_owned(),
            };
        }
        return token.to_owned();
    }

    /// What:
    ///  Replace actual commit IDs with their `commit:<name>` tokens.
    /// Why:
    ///  Actual outputs must compare with fixtures captured at another time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// oidTokens.get(oid) ?? oid
    /// ```
    pub(crate) fn token_of_oid(
        &self,
        oid: &str,
    ) -> String {
        return match self.oid_tokens.get(oid) {
            Some(token) => token.clone(),
            None => oid.to_owned(),
        };
    }

    /// What:
    ///  Replace every actual commit ID and the fixture root path with captured placeholders.
    /// Why:
    ///  Captured error messages name commit tokens and `<root>` instead of run-specific paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// normalizeText(message, [[root, '<root>'], ...oidTokens])
    /// ```
    pub(crate) fn normalize_text(
        &self,
        text: &str,
    ) -> String {
        let mut result: String = text.replace(self.root.to_string_lossy().as_ref(), "<root>");
        for (oid, token) in &self.oid_tokens {
            result = result.replace(oid.as_str(), token.as_str());
        }
        return result;
    }
}
