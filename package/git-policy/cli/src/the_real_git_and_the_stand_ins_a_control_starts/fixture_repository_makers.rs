//! What:
//!  The repository a fixture is given:
//!  one initialised on `main` with one empty commit.
//! Why:
//!  Many controls start from it.
//!  Its commit starts no automatic maintenance,
//!  because the fixture's Git reads the shared global configuration,
//!  so no detached process of it writes into the repository once the commit has returned
//!  (`doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function repository(parent: string, name: string): string
//! ```

/// The commands a fixture's Git is started with,
/// which name no account setting of this machine.
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
/// `Path` is a borrowed filesystem path of raw OS bytes,
/// and `PathBuf` one this fixture owns.
use std::path::{
    Path,
    PathBuf,
};

/// Create a repository with one empty commit on `main` inside a fixture directory.
pub(crate) fn repository(
    parent: &Path,
    name: &str,
) -> PathBuf {
    let root: PathBuf = parent.join(name);
    std::fs::create_dir(&root).expect("repository directory");
    git(
        root.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    git(
        root.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    return root;
}

/// What the fixture maker's repository says about automatic maintenance.
#[cfg(test)]
#[path = "fixture_repository_makers_tests.rs"]
mod tests;
