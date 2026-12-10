//! What:
//!  The two repositories a fixture can be given:
//!  the one whose configuration is exactly what a person's Git writes,
//!  and the one made with Git's automatic maintenance off.
//! Why:
//!  Every `git commit` ends by starting `git maintenance run --auto` detached,
//!  and that run takes `<object database>/maintenance.lock` and gives it up again
//!  (`builtin/gc.c:1398` to `:1434`;
//!  `builtin/commit.c`'s `run_auto_maintenance`).
//!  So a control that lists or copies a fixture's Git directory meets a file its own test did not write
//!  (`doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md`;
//!  issue 6351),
//!  and a control that must see every name there takes the fixture whose commit starts no such run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function repository(parent: string, name: string): string
//! export function repositoryWithoutAutomaticMaintenance(parent: string, name: string): string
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
    let root: PathBuf = a_repository_before_its_commit(parent, name);
    git(
        root.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    return root;
}

/// Create a repository with one empty commit on `main` inside a fixture directory,
/// made with Git's automatic maintenance off,
/// so no child of the fixture's own Git writes into it once the commit has returned.
/// Why:
///  The setting goes into the fixture's own configuration before the one commit it makes,
///  because a setting given to that commit alone reaches no commit a control makes later.
/// Gotcha:
///  The fixture is then not the repository a person's Git makes:
///  its configuration carries `maintenance.auto=false`,
///  and no automatic maintenance runs on anything a control commits there.
///  A control whose subject is what such a run does keeps `repository`,
///  whose configuration is exactly what a person's Git writes,
///  and asks for the run itself.
pub(crate) fn repository_without_automatic_maintenance(
    parent: &Path,
    name: &str,
) -> PathBuf {
    let root: PathBuf = a_repository_before_its_commit(parent, name);
    git(root.as_path(), &["config", "maintenance.auto", "false"]);
    git(
        root.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    return root;
}

/// The repository both makers above start from:
/// one initialised on `main` with nothing committed in it yet.
/// Why:
///  The two fixtures differ in nothing but what stands before the one commit they make,
/// so they are made in one place and their commits are made in each own.
fn a_repository_before_its_commit(
    parent: &Path,
    name: &str,
) -> PathBuf {
    let root: PathBuf = parent.join(name);
    std::fs::create_dir(&root).expect("repository directory");
    git(
        root.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    return root;
}

/// The two fixtures above,
/// and what tells them apart.
#[cfg(test)]
#[path = "fixture_repository_makers_tests.rs"]
mod tests;
