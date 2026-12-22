//! What:
//!  Choose a directory that can outlive the linked worktree during a service upload.
//! Why:
//!  A completed commit can be followed immediately by a worktree removal.
//!  A Git or Git LFS child waiting for a server would keep that directory busy.
//!  Retain the linked Git directory and original tree explicitly for configuration and attributes.
//!  When an address uses the current directory the transfer still needs that directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const transfer = outsideTheWorktree(git, layout, pushAddresses) ?? git;
//! ```

use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query_run_of_one_command::QueryOutput;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay;
use std::ffi::{OsStr, OsString};
use std::path::Path;

/// What:
///  The destination in the argument forms built by `push_arguments` and the merge pusher.
/// Why:
///  Query the already chosen remote including all its push URLs and Git's rewrites.
///  A newly introduced argument form must keep the original working directory until understood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remote = args[1] === '--set-upstream' ? args[2] : args[1];
/// ```
pub(super) fn address_query(
    git: &PushGit,
    layout: Option<&RepoLayout>,
    arguments: &[OsString],
) -> Option<Vec<OsString>> {
    let location = layout?;
    if location.common_dir == location.git_dir
        || location.worktree_root != git.cwd
        || location.common_dir.starts_with(&location.worktree_root)
        || arguments.first()? != "push"
    {
        return None;
    }
    let (_, rest) = arguments.split_first()?;
    let (first, others) = rest.split_first()?;
    let remote: &OsStr = if first == "--set-upstream" { others.first()? } else { first };
    if remote.is_empty() || remote.as_encoded_bytes().starts_with(b"-") {
        return None;
    }
    let mut query: Vec<OsString> = ["remote", "get-url", "--push", "--all", "--"]
        .into_iter()
        .map(OsString::from)
        .collect();
    query.push(remote.to_owned());
    return Some(query);
}

/// What:
///  An absolute path or a transport with its own server.
/// Why:
///  An address without a server such as `../backup.git` is relative to the child.
///  Unknown transports may have their own path rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// absolute(address) || knownServerAddress(address)
/// ```
fn independent(address: &str) -> bool {
    if Path::new(address).is_absolute() {
        return true;
    }
    if let Some((scheme, rest)) = address.split_once("://") {
        return matches!(scheme, "ssh" | "http" | "https" | "git" | "file") && !rest.is_empty();
    }
    let Some((host, path)) = address.split_once(':') else {
        return false;
    };
    return !host.is_empty() && !host.contains('/') && !path.is_empty() && !path.starts_with(':');
}

/// What:
///  A transfer context for the long-lived children only.
/// Why:
///  The earlier plan and every later coordination query still describe the committing worktree.
///  The upload must see its configuration even when another branch is checked out in the main tree.
///  A failed or ambiguous URL check leaves the call where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { ...git.env, GIT_DIR: layout.gitDir, GIT_WORK_TREE: layout.worktreeRoot };
/// return { ...git, env, cwd: layout.commonDir };
/// ```
pub(super) fn outside(
    git: &PushGit,
    layout: Option<&RepoLayout>,
    answer: Option<&QueryOutput>,
) -> Option<PushGit> {
    let location = layout?;
    let addresses = answer?;
    if addresses.code != Some(0) || addresses.stdout.is_empty() {
        return None;
    }
    let text = std::str::from_utf8(&addresses.stdout).ok()?;
    if !text.lines().all(independent) {
        return None;
    }
    // A relative PATH entry would search for another program after changing directory.
    for (key, value) in &git.environment {
        if key != "PATH" {
            continue;
        }
        for directory in std::env::split_paths(value) {
            if directory.is_relative() {
                return None;
            }
        }
    }
    let overlay = [
        (OsString::from("GIT_DIR"), location.git_dir.clone().into_os_string()),
        (OsString::from("GIT_WORK_TREE"), location.worktree_root.clone().into_os_string()),
    ];
    return Some(PushGit {
        real_git: git.real_git.clone(),
        cwd: location.common_dir.clone(),
        environment: environment_with_overlay(&git.environment, &overlay),
        lfs: git.lfs,
    });
}

/// The query and fallback controls run without accessing a real remote.
#[cfg(test)]
#[path = "where_a_service_transfer_starts_tests.rs"]
mod tests;
