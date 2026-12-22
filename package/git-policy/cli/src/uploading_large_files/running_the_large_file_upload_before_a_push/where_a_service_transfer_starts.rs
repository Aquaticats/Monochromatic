//! What:
//!  Choose a directory that can outlive the linked worktree during a service upload.
//! Why:
//!  A completed commit can be followed immediately by a worktree removal.
//!  A Git or Git LFS child waiting for a server would keep that directory busy.
//!  Verify the checkout and the shared repository agree before using stable paths for every child.
//!  When an address uses the current directory the transfer still needs that directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const transfer = outsideTheWorktree(git, layout, pushAddresses) ?? git;
//! ```

use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query_run_of_one_command::QueryOutput;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{PushGit, run_query, run_query_awaiting};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::disk_and_directory_facts::small_file_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::turning_the_text_of_a_git_settings_file_into_entries::repo_read_config_text::parse_config_text;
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
///  Planning and coordination still describe the committing worktree.
///  A candidate must pass a comparison of the two effective configurations before any transfer.
///  A failed or ambiguous URL check leaves the call where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env = { ...git.env, GIT_DIR: layout.commonDir, GIT_WORK_TREE: mainRoot };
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
    if !independent_environment(&git.environment) || location.common_dir.file_name()? != ".git" {
        return None;
    }
    let root = location.common_dir.parent()?;
    let overlay = [
        (OsString::from("GIT_DIR"), location.common_dir.clone().into_os_string()),
        (OsString::from("GIT_WORK_TREE"), root.as_os_str().to_owned()),
    ];
    return Some(PushGit {
        real_git: git.real_git.clone(),
        cwd: location.common_dir.clone(),
        environment: environment_with_overlay(&git.environment, &overlay),
        lfs: git.lfs,
    });
}

/// A program found on an absolute PATH or given by absolute path can be run from the shared repository.
/// A relative file,
/// a shell expression or an unrecognized invocation still needs the caller's directory.
fn independent_program(value: &str) -> bool {
    if value.is_empty() {
        return true;
    }
    if value.contains(['\n', '\r', '\t', ' ', '\'', '"', '\\', ';', '|', '$', '&', '`', '<', '>', '(', ')']) {
        return false;
    }
    return Path::new(value).is_absolute() || (!value.contains('/') && !matches!(value, "." | ".."));
}

/// Git resolves a named helper through its own program search.
/// Accept a simple absolute command and the store helper's absolute filename.
/// An unknown command line can read a file relative to the checkout.
fn independent_helper(value: &str) -> bool {
    if let Some(command) = value.strip_prefix('!') {
        let program = command.strip_suffix(" auth git-credential").unwrap_or(command);
        return Path::new(program).is_absolute() && independent_program(program);
    }
    if let Some(file) = value.strip_prefix("store --file ").or(value.strip_prefix("store --file=")) {
        return Path::new(file).is_absolute() && independent_program(file);
    }
    return independent_program(value);
}

/// Directory-sensitive helper choices must be checked even for an absolute URL.
/// Inputs stay in memory and never go into a notice or the log.
fn independent_environment(environment: &[(OsString, OsString)]) -> bool {
    for (name, value) in environment {
        if name == "PATH" {
            for directory in std::env::split_paths(value) {
                if directory.is_relative() {
                    return false;
                }
            }
            continue;
        }
        let Some(key) = name.to_str() else {
            return false;
        };
        if matches!(key, "GIT_SSH" | "GIT_SSH_COMMAND" | "GIT_PROXY_COMMAND" | "GIT_ASKPASS" | "SSH_ASKPASS")
            && !value.to_str().is_some_and(independent_program)
        {
            return false;
        }
        if matches!(key, "GIT_SSL_CAINFO" | "GIT_SSL_CAPATH" | "GIT_SSL_CERT" | "GIT_SSL_KEY")
            && !Path::new(value).is_absolute()
        {
            return false;
        }
    }
    return true;
}

/// In Git's NUL-separated listing each key precedes its value by a newline.
/// Remote helpers,
/// SSH commands and transport files can depend on the cwd even
/// when the effective configuration is identical in both checkouts.
fn independent_setting(entry: &str) -> bool {
    let (name, value) = entry.split_once('\n').unwrap_or((entry, ""));
    let field = name.rsplit('.').next().unwrap_or(name);
    if matches!(name, "lfs.url" | "lfs.pushurl")
        || (name.starts_with("remote.") && matches!(field, "lfsurl" | "lfspushurl"))
    {
        return independent(value);
    }
    // Git lists the include directive even when its condition is currently false.
    // A checkout can change branches between the upload and the push.
    if name == "core.worktree" || name.starts_with("includeif.") {
        return false;
    }
    if name == "user.signingkey" {
        // Git can interpret an unqualified name as a key file for SSH signing.
        return Path::new(value).is_absolute() || value.starts_with("key::");
    }
    if name.starts_with("credential.") && field == "helper" {
        return independent_helper(value);
    }
    if matches!(name, "core.sshcommand" | "core.askpass" | "core.gitproxy" | "core.fsmonitor")
        || (name.starts_with("gpg.") && field == "program")
        || (name.starts_with("remote.") && matches!(field, "receivepack" | "uploadpack" | "vcs"))
        || (name.starts_with("lfs.customtransfer.") && field == "path")
    {
        return independent_program(value);
    }
    if name.starts_with("lfs.customtransfer.") && field == "args" {
        return !value.contains('/') && independent_program(value);
    }
    if name == "lfs.storage" || (name.starts_with("http.") && matches!(field,
        "sslcert" | "sslkey" | "sslcainfo" | "sslcapath" | "cookiefile" | "pinnedpubkey"
            | "proxysslcert" | "proxysslkey" | "proxysslcainfo"))
    {
        return Path::new(value).is_absolute();
    }
    return true;
}

/// Compare effective settings rather than assuming a linked worktree has no config.worktree or conditional include.
/// Never print or store the contents.
fn same_settings(own: &QueryOutput, shared: &QueryOutput) -> bool {
    if own.code != Some(0) || shared.code != Some(0) || own.stdout != shared.stdout {
        return false;
    }
    let Ok(fields) = std::str::from_utf8(&own.stdout) else {
        return false;
    };
    return fields.ends_with('\0') && fields.split_terminator('\0').all(independent_setting);
}

/// Worktree selection affects which conditional includes Git uses.
fn settings_query() -> Vec<OsString> {
    return ["config", "--null", "--list", "--includes"].into_iter().map(OsString::from).collect();
}

/// Use the same durable repository from the first LFS upload through the last Git command.
/// A removed or recycled worktree registration is never consulted.
pub(super) fn verified_transfer(
    git: &PushGit,
    location: Option<&RepoLayout>,
    arguments: &[OsString],
) -> Option<PushGit> {
    let addresses = address_query(git, location, arguments)?;
    let answer = run_query(git, &addresses).ok()?;
    let candidate = outside(git, location, Some(&answer))?;
    let keys = settings_query();
    let own = run_query(git, &keys).ok()?;
    let shared = run_query(&candidate, &keys).ok()?;
    return same_settings(&own, &shared).then_some(candidate);
}

/// The service waits for its Git queries on its existing runtime.
pub(super) async fn verified_transfer_awaiting(
    git: &PushGit,
    location: Option<&RepoLayout>,
    arguments: &[OsString],
) -> Option<PushGit> {
    let addresses = address_query(git, location, arguments)?;
    let answer = run_query_awaiting(git, &addresses).await.ok()?;
    let candidate = outside(git, location, Some(&answer))?;
    let keys = settings_query();
    let (own, shared) = tokio::join!(run_query_awaiting(git, &keys), run_query_awaiting(&candidate, &keys));
    return same_settings(&own.ok()?, &shared.ok()?).then_some(candidate);
}

/// A repository-local LFS file is portable only for recognized endpoints.
/// Unsupported entries and relative file addresses keep their original context.
fn independent_lfs_config(bytes: &[u8]) -> bool {
    let Some(entries) = parse_config_text(bytes) else {
        return false;
    };
    for entry in entries {
        let Some(raw) = entry.value else {
            return false;
        };
        let Ok(value) = std::str::from_utf8(&raw) else {
            return false;
        };
        if !matches!(entry.key.as_str(), "lfs.url" | "lfs.pushurl") || !independent(value) {
            return false;
        }
    }
    return true;
}

/// Uncertain,
/// non-regular or different checkout-specific LFS settings
/// keep the upload in the linked worktree until the last transfer finishes.
/// Called with repository discovery on the blocking pool.
pub(super) fn shared_lfs_settings(location: Option<&RepoLayout>) -> bool {
    let Some(repo) = location else {
        return false;
    };
    if repo.git_dir == repo.common_dir {
        return false;
    }
    let Some(root) = repo.common_dir.parent() else {
        return false;
    };
    let first = repo.worktree_root.join(".lfsconfig");
    let second = root.join(".lfsconfig");
    match (std::fs::symlink_metadata(&first), std::fs::symlink_metadata(&second)) {
        (Err(left), Err(right)) => {
            return left.kind() == std::io::ErrorKind::NotFound && right.kind() == std::io::ErrorKind::NotFound;
        }
        (Ok(left), Ok(right)) if left.is_file() && right.is_file() && left.len() == right.len() => {
            let Some(bytes) = small_file_bytes(&first) else {
                return false;
            };
            return independent_lfs_config(&bytes) && small_file_bytes(&second).as_ref() == Some(&bytes);
        }
        _ => return false,
    }
}

/// The query and fallback controls run without accessing a real remote.
#[cfg(test)]
#[path = "where_a_service_transfer_starts_tests.rs"]
mod tests;
