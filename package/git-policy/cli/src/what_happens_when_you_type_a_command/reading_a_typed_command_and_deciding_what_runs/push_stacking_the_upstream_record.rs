//! What:
//!  The upstream settings a typed push asked Git to record for each branch it publishes,
//!  and the local writes that record them without another push.
//! Why:
//!  Git records an upstream only from a refspec that names the branch,
//!  and the merge push names a commit;
//!  repeating the typed push can read another branch or publish a commit nobody sent,
//!  so the wrapper writes the same settings Git's successful push would have written.
//!  A push that asks no upstream records none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const request = upstreamRequest(region, configured, snapshot, currentBranch);
//! recordUpstreams(git, request, targets, stderr);
//! ```

/// The table-driven read of a push's options.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::{
    ConfiguredPush,
    PUSH_TABLE,
    SET_UPSTREAM,
    push_shape,
};
/// The option table's parser.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option::parse_options;
/// The push options' default mode and the question whether one option ended on.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::DEFAULT_MODE;
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::questions_about_typed_options::is_enabled;
/// The one read of Git's configuration that the push already made.
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::ConfigSnapshot;
/// One confirmed update of the failed push.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::one_pushed_ref_and_query_limits::PushUpdate;
/// The coordinator's Git and its bounded query runner.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query,
};
/// What the typed push asked Git to record as upstream.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::UpstreamRequest;
/// The read-only query runner's argument builder.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::argv;
/// The reader of the local branch a failed push sent from.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::push_stacking_the_command_itself::source_branch_ref;
/// What every line a run adds begins with.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::run_line_prefix;
/// One shell word for a printed command.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
/// Owned OS strings for Git arguments.
use std::ffi::OsString;
/// Standard error as a writable stream.
use std::io::Write;

/// What:
///  The local branch and the remote branch whose upstream settings are written.
/// Why:
///  Git's successful push writes these three values for each branch its refspec named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UpstreamTarget = { localBranch: string; remoteName: string; remoteRef: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct UpstreamTarget {
    /// The short name of the local branch,
    /// under `refs/heads/`.
    pub(crate) local_branch: String,
    /// The name of the destination remote.
    pub(crate) remote_name: String,
    /// The full reference of the branch on the remote.
    pub(crate) remote_ref: String,
}

/// What:
///  The last value a configuration listing holds for `key`,
///  or nothing when it holds none.
/// Why:
///  Git's last value wins for these settings,
///  and the listing already holds every scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lastText = (snapshot, key) => snapshot.entries.findLast(e => e.key === key)?.value;
/// ```
fn last_text(
    snapshot: &ConfigSnapshot,
    key: &str,
) -> Option<String> {
    for entry in snapshot.entries().iter().rev() {
        if entry.key == key {
            let Some(bytes) = entry.value.as_deref() else {
                return None;
            };
            return Some(String::from_utf8_lossy(bytes).trim().to_owned());
        }
    }
    return None;
}

/// What:
///  Whether the configuration names any `merge` for `branch`.
/// Why:
///  `push.autoSetupRemote` sets an upstream only for a branch that has none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const branchHasMerge = (snapshot, branch) => snapshot.entries.some(e => e.key === `branch.${branch}.merge`);
/// ```
fn branch_has_merge(
    snapshot: &ConfigSnapshot,
    branch: &str,
) -> bool {
    let key: String = format!("branch.{branch}.merge");
    for entry in snapshot.entries() {
        if entry.key == key {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether `remote.<name>.push` is set for the remote this push would use by default.
/// Why:
///  Git skips its default refspec setup when the remote names its own push refspecs,
///  so `push.autoSetupRemote` does not run there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remoteNamesPushRefspecs(snapshot, repository, branch): boolean
/// ```
fn remote_names_push_refspecs(
    snapshot: &ConfigSnapshot,
    repository: Option<&OsString>,
    branch: &str,
) -> bool {
    let remote: String = match repository {
        Some(word) => word.to_string_lossy().into_owned(),
        None => {
            let mut chosen: Option<String> =
                last_text(snapshot, &format!("branch.{branch}.pushRemote"));
            if chosen.is_none() {
                chosen = last_text(snapshot, "remote.pushDefault");
            }
            if chosen.is_none() {
                chosen = last_text(snapshot, &format!("branch.{branch}.remote"));
            }
            match chosen {
                Some(name) => name,
                None => String::from("origin"),
            }
        }
    };
    if remote.is_empty() {
        return false;
    }
    let key: String = format!("remote.{remote}.push");
    for entry in snapshot.entries() {
        if entry.key == key && entry.value.as_deref() != Some(b"") {
            return true;
        }
    }
    return false;
}

/// What:
///  The branch `push.autoSetupRemote` would give an upstream on this push,
///  if any.
/// Why:
///  Git's own decision needs the push.default mode,
///  the absence of a named refspec,
///  the remote's own push refspecs and the branch's missing upstream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function autoBranchOf(region, configured, snapshot, currentBranch): string | undefined
/// ```
fn auto_branch_of(
    region: &[OsString],
    configured: ConfiguredPush,
    snapshot: &ConfigSnapshot,
    current_branch: Option<&str>,
) -> Option<String> {
    if !configured.sets_up_upstream {
        return None;
    }
    let Some(branch) = current_branch else {
        return None;
    };
    let Some(shape) = push_shape(region) else {
        return None;
    };
    if !shape.refspecs.is_empty() || shape.branches || shape.tags || shape.mirror || shape.deletes {
        return None;
    }
    if remote_names_push_refspecs(snapshot, shape.repository.as_ref(), branch) {
        return None;
    }
    let mode: String = match last_text(snapshot, "push.default") {
        Some(value) => value,
        None => String::from("simple"),
    };
    if mode.eq_ignore_ascii_case("matching") || mode.eq_ignore_ascii_case("nothing") {
        return None;
    }
    if branch_has_merge(snapshot, branch) {
        return None;
    }
    return Some(branch.to_owned());
}

/// What:
///  Read what the typed push asks Git to record as upstream,
///  and whether `branch.autoSetupRebase` asks for rebase tracking.
/// Why:
///  Both depend on the words and configuration of the push the person typed,
///  not on whatever a later push would read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function upstreamRequest(region, configured, snapshot, currentBranch): UpstreamRequest
/// ```
pub(crate) fn upstream_request(
    region: &[OsString],
    configured: ConfiguredPush,
    snapshot: Option<&ConfigSnapshot>,
    current_branch: Option<&str>,
) -> UpstreamRequest {
    let Ok(parsed) = parse_options(region, PUSH_TABLE, DEFAULT_MODE, &[]) else {
        return UpstreamRequest::default();
    };
    let explicit: bool = is_enabled(&parsed, SET_UPSTREAM);
    let Some(snapshot) = snapshot else {
        return UpstreamRequest {
            explicit,
            auto_branch: None,
            setup_rebase: false,
        };
    };
    let setup_rebase: bool = matches!(
        last_text(snapshot, "branch.autosetuprebase").as_deref(),
        Some(value)
            if value.eq_ignore_ascii_case("always") || value.eq_ignore_ascii_case("remote")
    );
    let auto_branch: Option<String> = if explicit {
        None
    } else {
        auto_branch_of(region, configured, snapshot, current_branch)
    };
    return UpstreamRequest {
        explicit,
        auto_branch,
        setup_rebase,
    };
}

/// What:
///  The short name of the branch `HEAD` is on,
///  or nothing for a detached `HEAD`.
/// Why:
///  Git's default push reads the branch at the push's start,
///  so the wrapper reads it once before that push runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentBranchOf(git): string | undefined
/// ```
pub(crate) fn current_branch_of(git: &PushGit) -> Option<String> {
    let arguments: Vec<OsString> = argv(&["symbolic-ref", "--quiet", "HEAD"]);
    let answer = match run_query(git, arguments.as_slice()) {
        Ok(answer) if answer.code == Some(0) => answer,
        _ => return None,
    };
    let full: String = String::from_utf8_lossy(answer.stdout.as_slice())
        .trim()
        .to_owned();
    return match full.strip_prefix("refs/heads/") {
        Some(name) => Some(name.to_owned()),
        None => None,
    };
}

/// What:
///  One upstream target for a local branch and destination ref,
///  when the request applies to that branch and the destination is a branch.
/// Why:
///  Git writes upstream settings only for a pair of branches,
///  and a delete or tag destination gets none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetFor(request, localBranch, remoteName, remoteRef): UpstreamTarget | undefined
/// ```
pub(crate) fn target_for(
    request: &UpstreamRequest,
    local_branch: &str,
    remote_name: &str,
    remote_ref: &str,
) -> Option<UpstreamTarget> {
    if !request.applies_to(local_branch) {
        return None;
    }
    if !remote_ref.starts_with("refs/heads/") || remote_ref == "refs/heads/" {
        return None;
    }
    return Some(UpstreamTarget {
        local_branch: local_branch.to_owned(),
        remote_name: remote_name.to_owned(),
        remote_ref: remote_ref.to_owned(),
    });
}

/// What:
///  The upstream targets of the branches in `updates` that this request covers.
/// Why:
///  Each update names the local ref it sent and its destination,
///  and a deletion or a non-branch source gets no upstream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetsOfUpdates(git, updates, request): UpstreamTarget[]
/// ```
pub(crate) fn targets_of_updates(
    git: &PushGit,
    updates: &[PushUpdate],
    request: &UpstreamRequest,
) -> Vec<UpstreamTarget> {
    let mut targets: Vec<UpstreamTarget> = Vec::new();
    for update in updates {
        if update.local_oid.is_none() {
            continue;
        }
        let Some(full_local) = source_branch_ref(git, update.local_ref.as_str()) else {
            continue;
        };
        let Some(local_branch) = full_local.strip_prefix("refs/heads/") else {
            continue;
        };
        if let Some(target) = target_for(
            request,
            local_branch,
            update.remote_name.as_str(),
            update.remote_ref.as_str(),
        ) {
            targets.push(target);
        }
    }
    return targets;
}

/// What:
///  One reason text on one line,
///  keeping Git's words.
/// Why:
///  The report is one line and a Git diagnostic can carry line breaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oneLine = (text) => text.trim().split(/\r?\n/).join(' ');
/// ```
fn one_line(text: &str) -> String {
    return text.trim().lines().collect::<Vec<&str>>().join(" ");
}

/// What:
///  Set one configuration key to one value,
///  or answer Git's reason when it could not.
/// Why:
///  Git's own `install_branch_config` replaces all values of `branch.<name>.remote` and `branch.<name>.merge`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setConfig(git, key, value): string | undefined
/// ```
fn set_config(
    git: &PushGit,
    key: &str,
    value: &str,
) -> Option<String> {
    let arguments: Vec<OsString> = argv(&["config", "--replace-all", "--", key, value]);
    return match run_query(git, arguments.as_slice()) {
        Ok(answer) if answer.code == Some(0) => None,
        Ok(answer) => {
            let said: String = String::from_utf8_lossy(answer.stderr.as_slice())
                .trim()
                .to_owned();
            if said.is_empty() {
                Some(format!("git config exited with {:?}", answer.code))
            } else {
                Some(one_line(said.as_str()))
            }
        }
        Err(error) => Some(one_line(error.to_string().as_str())),
    };
}

/// What:
///  One line on standard error saying the upstream could not be recorded,
///  with Git's reason and a command that records it.
/// Why:
///  The publication is already done,
///  so the person needs the cause and the way to write the local setting without another push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayNotRecorded(stderr, target, reason): void
/// ```
fn say_not_recorded(
    stderr: &mut dyn Write,
    target: &UpstreamTarget,
    reason: &str,
) {
    let local: String = shell_quote(target.local_branch.as_bytes());
    let remote_key: String =
        shell_quote(format!("branch.{}.remote", target.local_branch).as_bytes());
    let remote_value: String = shell_quote(target.remote_name.as_bytes());
    let merge_key: String = shell_quote(format!("branch.{}.merge", target.local_branch).as_bytes());
    let merge_value: String = shell_quote(target.remote_ref.as_bytes());
    // Terminal output error: the report is advisory; the exit status already carries the result.
    let _written = writeln!(
        stderr,
        "{}the upstream of branch {local} could not be recorded: {reason}. Record it with `git config --replace-all -- {remote_key} {remote_value}` and `git config --replace-all -- {merge_key} {merge_value}`.",
        run_line_prefix("push")
    );
}

/// What:
///  Write the local upstream settings for each published target,
///  and say on standard error when one could not be written.
/// Why:
///  This is the same pair of `branch.<name>.remote` and `branch.<name>.merge` values Git's push writes,
///  plus `branch.<name>.rebase = true` where `branch.autoSetupRebase` asks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordUpstreams(git, request, targets, stderr): void
/// ```
pub(crate) fn record_upstreams(
    git: &PushGit,
    request: &UpstreamRequest,
    targets: &[UpstreamTarget],
    stderr: &mut dyn Write,
) {
    for target in targets {
        let remote_key: String = format!("branch.{}.remote", target.local_branch);
        let merge_key: String = format!("branch.{}.merge", target.local_branch);
        let mut failure: Option<String> =
            set_config(git, remote_key.as_str(), target.remote_name.as_str());
        if failure.is_none() {
            failure = set_config(git, merge_key.as_str(), target.remote_ref.as_str());
        }
        if failure.is_none() && request.setup_rebase {
            let rebase_key: String = format!("branch.{}.rebase", target.local_branch);
            failure = set_config(git, rebase_key.as_str(), "true");
        }
        if let Some(reason) = failure {
            say_not_recorded(stderr, target, reason.as_str());
        }
    }
}
