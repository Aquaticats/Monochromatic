//! What:
//!  Post-run state reads of one disposable install fixture.
//! Why:
//!  Captured command cases compare commits,
//!  staged paths,
//!  the machine-global lock and recorded stand-in calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // install-fixture-checkout-reads-for-tests.ts
//! ```

use super::install_execution_fixture_programs::{
    plain_git_lines,
    plain_git_stdout,
};
use super::install_execution_install_fixture::InstallFixture;
use serde_json::Value;
use std::path::PathBuf;

/// What:
///  `impl InstallFixture` reads the checkout and call logs after an install.
/// Why:
///  Every captured command case reads the same state from these methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commitSubjects(fixture);
/// ```
impl InstallFixture {
    /// What:
    ///  `commit_subjects` returns the checkout's commit subjects newest first.
    /// Why:
    ///  Captured cases check whether the lock commit was made.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await commitSubjects({ repository: fixture.repository })
    /// ```
    pub fn commit_subjects(&self) -> Vec<String> {
        return plain_git_lines(
            self.repository.as_path(),
            self.home.as_path(),
            &["log", "--format=%s"],
        );
    }

    /// What:
    ///  `committed_lock_text` reads the lockfile text in the last commit.
    /// Why:
    ///  Captured cases check which release the commit recorded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await committedFileText({ repository: fixture.repository, name: 'chromapm.lock.json' })
    /// ```
    pub fn committed_lock_text(&self) -> String {
        return plain_git_stdout(
            self.repository.as_path(),
            self.home.as_path(),
            &["show", "HEAD:chromapm.lock.json"],
        );
    }

    /// What:
    ///  `staged_path_names` lists the paths a commit would record from the index.
    /// Why:
    ///  Captured cases check that nothing is left staged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await stagedPathNames({ repository: fixture.repository })
    /// ```
    pub fn staged_path_names(&self) -> Vec<String> {
        return plain_git_lines(
            self.repository.as_path(),
            self.home.as_path(),
            &["diff", "--cached", "--name-only"],
        );
    }

    /// What:
    ///  `global_lock_text` reads the fixture machine-global lock text when present.
    /// Why:
    ///  Captured cases check whether the repair left the lock untouched or moved
    ///  its wrapper row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// (await readFile(fixture.globalLockPath, 'utf8'))
    /// ```
    pub fn global_lock_text(&self) -> Option<String> {
        if !self.global_lock_path.exists() {
            return None;
        }
        return Some(
            std::fs::read_to_string(self.global_lock_path.as_path())
                .expect("the fixture machine-global lock is readable"),
        );
    }

    /// What:
    ///  `recorded_calls` parses one stand-in call log into JSON values.
    /// Why:
    ///  Captured cases compare recorded arguments and directories.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recordedCalls({ directory: fixture.directory, fileName: logName })
    /// ```
    pub fn recorded_calls(
        &self,
        log_name: &str,
    ) -> Vec<Value> {
        // `path` is the fixture call log file.
        let path: PathBuf = self.root.join(log_name);
        if !path.exists() {
            return Vec::new();
        }
        // `text` owns the JSON lines.
        let text: String =
            std::fs::read_to_string(path.as_path()).expect("the fixture call log is readable");
        // `calls` collects each parsed JSON line.
        let mut calls: Vec<Value> = Vec::new();
        for line in text.split('\n') {
            if line.trim().is_empty() {
                continue;
            }
            // `from_str` parses one recorded call.
            let call: Value =
                serde_json::from_str(line).expect("the fixture call log line is JSON");
            calls.push(call);
        }
        return calls;
    }
}
