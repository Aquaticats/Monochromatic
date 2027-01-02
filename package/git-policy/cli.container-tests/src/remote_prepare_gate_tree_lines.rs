//! What:
//!  The lines a rented gate script runs to lay the tree down from an archive or a fetched commit.
//! Why:
//!  An archive unpack replaces the tree whole as the account,
//!  while a fetched commit checks out its exact hash from an anonymous remote and keeps `.git`.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-script.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gateTreeLinesOf({ archivePath, fetchedCommit })
//! ```

/// What:
/// imports ACCOUNT_WORDS,
/// line_as_the_account.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_script_words::{
    ACCOUNT_WORDS,
    line_as_the_account,
};
/// What:
/// imports CommitCheckoutOptions,
/// commit_checkout_lines_of.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::rented_commit_checkout::{
    CommitCheckoutOptions,
    commit_checkout_lines_of,
};
/// What:
/// imports crate::rented_commit_source::RentedFetchedCommit.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::rented_commit_source::RentedFetchedCommit;
/// What:
/// imports RENTED_MACHINE_ACCOUNT,
/// RENTED_MACHINE_ROOT.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::remote_prepare_downloaded_release_constants::{
    RENTED_MACHINE_ACCOUNT,
    RENTED_MACHINE_ROOT,
};
/// What:
/// imports git_policy_rented_try::remote_prepare_machine_constants::RENTED_REPOSITORY_DIR.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::remote_prepare_machine_constants::RENTED_REPOSITORY_DIR;

/// What:
///  `GATE_REPOSITORY_DIR` is the tree's folder inside the machine,
///  equal to `RENTED_REPOSITORY_DIR`.
/// Why:
///  The gate tree lines and commit checkout derive every path from one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryDir = `${RENTED_MACHINE_ROOT}/repository`;
/// ```
const GATE_REPOSITORY_DIR: &str = RENTED_REPOSITORY_DIR;

/// What:
///  `gate_tree_lines_of` returns the lines that put the worktree in place on the machine.
/// Why:
///  With no fetched commit the pushed archive is unpacked as the account;
///  with one the exact commit is checked out from its anonymous remote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateTreeLinesOf({ archivePath, fetchedCommit }): string[]
/// ```
pub fn gate_tree_lines_of(
    archive_path: &str,
    fetched_commit: Option<&RentedFetchedCommit>,
) -> Vec<String> {
    if let Some(fetched) = fetched_commit {
        let before_init: Vec<String> = vec![format!(
            "chown {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {GATE_REPOSITORY_DIR}"
        )];
        let mut prefix: String = ACCOUNT_WORDS.join(" ");
        prefix.push(' ');
        let options: CommitCheckoutOptions<'_> = CommitCheckoutOptions {
            repository_dir: GATE_REPOSITORY_DIR,
            remote_url: fetched.remote_url.as_str(),
            commit: fetched.commit.as_str(),
            git_prefix: prefix.as_str(),
            before_init_lines: before_init.as_slice(),
        };
        return commit_checkout_lines_of(&options);
    }
    return vec![
        format!("rm --recursive --force {GATE_REPOSITORY_DIR}"),
        format!("mkdir --parents {GATE_REPOSITORY_DIR}"),
        format!("chown {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {GATE_REPOSITORY_DIR}"),
        line_as_the_account(&format!(
            "tar --extract --gzip --file {} --directory {GATE_REPOSITORY_DIR}",
            git_policy_rented_try::rented_commit_shell_quote::shell_quote(archive_path)
        )),
    ];
}

/// What:
///  `machine_root` returns the machine root used by the gate scripts.
/// Why:
///  A single accessor keeps tests from rediscovering the root constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// RENTED_MACHINE_ROOT;
/// ```
pub fn machine_root() -> &'static str {
    return RENTED_MACHINE_ROOT;
}
