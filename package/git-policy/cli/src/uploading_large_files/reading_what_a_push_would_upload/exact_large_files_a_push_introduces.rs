//! What:
//!  Narrow an upload plan from "scan these refs with `git-lfs`" to the exact objects the push introduces,
//! decided in process,
//! or to nothing.
//! Why:
//!  Most pushes add no LFS object,
//! and then no `git-lfs` process and no request to the LFS server is needed.
//! The tips come from the plan's refs;
//! the commits already known to the destination are the tracking refs the destination itself reports at the
//!  commits held here,
//! ref by ref,
//! so a ref a teammate moved on or a merged branch left behind drops only itself;
//! with none of them the whole history of the pushed refs is scanned,
//! which keeps the case where no tracking ref describes the destination correct.
//! When the readers decline,
//! or an object the scan found is missing
//!  from `.git/lfs` (where `git-lfs push` words the failure and honours `lfs.allowincompletepush`),
//! the plan stays as it was and `git-lfs` scans.
//! The readers' scan lives beside this file in `exact_large_files_a_push_introduces_unix_readers.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const narrowed = narrowPlan(plan, layout); // undefined: nothing to upload; same plan: ask git-lfs
//! ```

use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::RepoLayout;
use crate::uploading_large_files::reading_what_a_push_would_upload::lfs_upload_plan_itself::UploadPlan;
use crate::uploading_large_files::reading_what_a_push_would_upload::settings_the_upload_plan_reads::{
    GitQuery,
    GitQueryAwaiting,
};
#[cfg(unix)]
use super::exact_large_files_a_push_introduces_unix_readers::scan;

/// What:
///  The plan to run:
/// the same plan when the readers decline,
/// the plan with its objects named when the scan found some,
///  nothing when it found none.
/// Why:
///   See the module text.
/// Non-Unix hosts have no readers and keep the plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function narrowPlan(plan: UploadPlan, layout?: RepoLayout): UploadPlan | undefined;
/// ```
pub fn narrow_plan(
    plan: UploadPlan,
    layout: Option<&RepoLayout>,
) -> Option<UploadPlan> {
    return narrow_plan_with_commits(plan, layout, None);
}

/// What:
///  The same narrowing,
///  given the commit names Git already listed as new.
/// Why:
///   Git's `rev-list` stops at the confirmed tracking refs with its commit-graph,
///   where the in-process walk can expand thousands of tips.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// narrowPlanWithCommits(plan, layout, commitNames);
/// ```
pub fn narrow_plan_with_commits(
    plan: UploadPlan,
    layout: Option<&RepoLayout>,
    commits: Option<&[String]>,
) -> Option<UploadPlan> {
    #[cfg(unix)]
    {
        let Some(found) = layout else {
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::scan_said(
                crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::GitLfsWord::NoLayout,
            );
            return Some(plan);
        };
        return match scan(&plan, found, commits) {
            None => Some(plan),
            Some(objects) if objects.is_empty() => None,
            Some(objects) => Some(UploadPlan {
                objects: Some(objects),
                ..plan
            }),
        };
    }
    #[cfg(not(unix))]
    {
        let _unused = layout;
        let _unused_commits = commits;
        crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::scan_said(
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::GitLfsWord::NoReaders,
        );
        return Some(plan);
    }
}

/// What:
///  The commits a push adds,
///  listed by Git through the query the plan already uses.
/// Why:
///   `rev-list <pushed tips> --not <confirmed tracking refs>` lets Git's commit-graph find the stops;
///   `None` keeps the in-process walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// newCommitsNamedByGit(plan, query); // string[] | undefined
/// ```
pub fn new_commits_named_by_git(
    plan: &UploadPlan,
    query: &mut dyn GitQuery,
) -> Option<Vec<String>> {
    if plan.everything || plan.refs.is_empty() || plan.confirmed_tracking_refs.is_empty() {
        return None;
    }
    let mut owned: Vec<String> = vec![String::from("rev-list")];
    for reference in &plan.refs {
        owned.push(reference.to_str()?.to_owned());
    }
    owned.push(String::from("--not"));
    for reference in &plan.confirmed_tracking_refs {
        owned.push(reference.clone());
    }
    let arguments: Vec<&str> = owned.iter().map(String::as_str).collect();
    let answer: String = query.ask(arguments.as_slice()).ok()?;
    let mut lines: Vec<String> = Vec::new();
    for line in answer.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed.to_owned());
        }
    }
    return Some(lines);
}

/// What:
///  The awaited form of `new_commits_named_by_git`.
/// Why:
///   A push of the landing round runs as a task and asks Git asynchronously.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await newCommitsNamedByGitAwaiting(plan, query);
/// ```
pub async fn new_commits_named_by_git_awaiting(
    plan: &UploadPlan,
    query: &mut (dyn GitQueryAwaiting + Send),
) -> Option<Vec<String>> {
    if plan.everything || plan.refs.is_empty() || plan.confirmed_tracking_refs.is_empty() {
        return None;
    }
    let mut owned: Vec<String> = vec![String::from("rev-list")];
    for reference in &plan.refs {
        owned.push(reference.to_str()?.to_owned());
    }
    owned.push(String::from("--not"));
    for reference in &plan.confirmed_tracking_refs {
        owned.push(reference.clone());
    }
    let arguments: Vec<&str> = owned.iter().map(String::as_str).collect();
    let answer: String = query.ask(arguments.as_slice()).await.ok()?;
    let mut lines: Vec<String> = Vec::new();
    for line in answer.lines() {
        let trimmed: &str = line.trim();
        if !trimmed.is_empty() {
            lines.push(trimmed.to_owned());
        }
    }
    return Some(lines);
}

/// The narrowing is controlled in the test module.
#[cfg(test)]
#[path = "exact_large_files_a_push_introduces_tests.rs"]
mod tests;
