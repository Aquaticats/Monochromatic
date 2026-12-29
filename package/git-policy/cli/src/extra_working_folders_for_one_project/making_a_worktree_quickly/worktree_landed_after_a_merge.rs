//! What:
//!  The one place a merge that moved the branch hands the landed worktrees to the service.
//! Why:
//!   The sweep needs the branch as it was before the merge and as it is after,
//!  the merge's own branch,
//!  the root of the worktree it must not remove,
//!  and the worktrees the repository registered before the merge ran,
//!  which is what keeps a worktree another command added while the merge ran,
//! or after it landed,
//!  out of the sweep.
//!  Only the command that ran the merge knows all of these,
//!  so it writes them into one durable record and wakes the service,
//!  and returns as soon as the merge is complete.
//!  A merge that ended with a nonzero status,
//!  or one that moved nothing,
//!  sweeps nothing:
//!  no branch landed in it.
//!  Nothing here can fail the merge,
//!  and nothing here writes to standard output,
//!  which carries the merge's own report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const window = mergeWindow(context, identity);          // one Git start and one directory read, before the merge
//! afterAMerge(context, identity, window, code);           // after it ended; records the sweep and wakes the service
//! ```

use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
    GitRequest,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::{
    RegisteredBefore,
    registered_before,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::candidates_landed_by_merge_with_reasons;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedSweep;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_notice::landed_sweep_lines;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::{
    LandedCandidate,
    LandedSweepRecord,
    record_sweep,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::wake_the_service;
use std::ffi::OsString;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A directory of the repository a query can run in,
///  and the branch the worktree there has checked out.
/// Why:
///   Every query names absolute paths,
///  so any directory of the repository works,
///  and a bare repository's common directory is itself a repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cwd = identity.worktreeRoot ?? identity.commonDir;
/// ```
fn working_directory(identity: &WorktreeIdentity) -> Option<PathBuf> {
    // `match` on the repository shape: a worktree root, or the bare repository's directory.
    match identity {
        WorktreeIdentity::MainWorktree {
            worktree_root,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            worktree_root,
            ..
        } => return Some(worktree_root.clone()),
        WorktreeIdentity::BareRepository {
            common_dir,
            ..
        } => return Some(common_dir.clone()),
        WorktreeIdentity::OutsideWorktree => return None,
    }
}

/// The root of the worktree the command runs in,
/// which the sweep never removes.
pub(crate) fn current_root(identity: &WorktreeIdentity) -> Option<PathBuf> {
    // `match` on the repository shape: only a worktree has a root.
    match identity {
        WorktreeIdentity::MainWorktree {
            worktree_root,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            worktree_root,
            ..
        } => return Some(worktree_root.clone()),
        WorktreeIdentity::BareRepository {
            ..
        }
        | WorktreeIdentity::OutsideWorktree => return None,
    }
}

/// The repository's common Git directory,
/// which owns every registration.
pub(crate) fn common_directory(identity: &WorktreeIdentity) -> Option<PathBuf> {
    match identity {
        WorktreeIdentity::MainWorktree {
            common_dir,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            common_dir,
            ..
        }
        | WorktreeIdentity::BareRepository {
            common_dir,
            ..
        } => return Some(common_dir.clone()),
        WorktreeIdentity::OutsideWorktree => return None,
    }
}

/// What:
///  The commit the branch in this worktree points at,
///  one Git start,
///  or nothing when the branch has no commit yet.
/// Why:
///   The merge's own report does not say where the branch was before it ran,
///  and a branch that has no commit has nothing that could land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// headOf(context, identity) // string | undefined
/// ```
pub fn head_of(
    context: &GitContext,
    identity: &WorktreeIdentity,
) -> Option<String> {
    let directory: PathBuf = working_directory(identity)?;
    let arguments: Vec<OsString> = [OsString::from("rev-parse"), OsString::from("HEAD")].to_vec();
    let output: GitOutput = run_git(
        context,
        &GitRequest::new(directory.as_path(), arguments.as_slice()),
    )
    .ok()?;
    if output.code != Some(0) {
        return None;
    }
    let text: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
    return (!text.is_empty()).then_some(text);
}

/// What:
///  The branch as the merge finds it,
///  the registrations the repository has then,
///  and the context any later reading of them needs,
///  or nothing when the branch has no commit yet.
/// Why:
///   The sweep compares the landed branch before and after the merge,
///  so the branch has to be read before Git moves it,
///  and it removes only the worktrees that were registered then:
///  a worktree a command adds while the merge runs,
///  or after it lands,
///  did not exist when the merge did,
///  and a registration read after the merge would otherwise be taken for one of them
///  (a cross-vendor review of the landed sweep).
///  Both readings are taken before Git starts,
///  and the pair is what the caller keeps until the merge ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// window(context, identity) // [context, { before, registered }] | undefined
/// ```
pub fn window(
    context: GitContext,
    identity: &WorktreeIdentity,
) -> Option<(GitContext, LandedWindow)> {
    let before: String = head_of(&context, identity)?;
    let common_dir: PathBuf = common_directory(identity)?;
    return Some((
        context,
        LandedWindow {
            before,
            registered: registered_before(common_dir.as_path()),
        },
    ));
}

/// What:
///  What a merge that will run found before it did:
///  the branch,
///  and the registrations the repository had.
/// Why:
///   Only the command that ran the merge knows this,
///  and every sweep after it reads both.
///  A registry that could not be read is kept as the reason,
///  because a sweep without it must not remove anything:
///  nothing would prove a worktree existed when the merge landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LandedWindow = { before: string; registered: { admins } | string };
/// ```
pub struct LandedWindow {
    /// The branch as the merge found it.
    pub(crate) before: String,
    /// The registrations the repository had then,
    /// or why they could not be listed.
    pub(crate) registered: Result<RegisteredBefore, String>,
}

/// The branch this worktree has checked out,
/// in Git's own short spelling,
/// or nothing for a detached `HEAD`.
fn current_branch(
    context: &GitContext,
    directory: &Path,
) -> Option<String> {
    let arguments: Vec<OsString> = ["symbolic-ref", "--quiet", "--short", "HEAD"]
        .map(OsString::from)
        .to_vec();
    let output: GitOutput =
        run_git(context, &GitRequest::new(directory, arguments.as_slice())).ok()?;
    if output.code != Some(0) {
        return None;
    }
    let text: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
    return (!text.is_empty()).then_some(text);
}

/// What:
///  Hand the worktrees whose branches this merge landed to the commit service,
///  as one durable record the service sweeps on its own,
///  and return as soon as the merge is complete.
/// Why:
///   Called once per merge that ended well,
///  from the one place that knows where the branch was before it:
///  a merge that moved nothing,
///  or one that failed,
///  sweeps nothing and costs one comparison.
///  What the merge still does is small and does not grow with the number or size of the registered worktrees:
///  it chooses the branches it brought in,
///  writes one record with the heads,
///  the candidates and the registrations that stood before the merge,
///  and wakes the service once.
///  When no service can be reached it says so in one line and returns;
///  the record stays until a later command wakes the service.
///  The lines about what was removed or left come on the person's next command,
///  from the service's notices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterAMerge(context, identity, window, code) // LandedSweep | undefined
/// ```
pub fn after_a_merge(
    context: &GitContext,
    identity: &WorktreeIdentity,
    window: &LandedWindow,
    code: i32,
) -> Option<LandedSweep> {
    return after_a_merge_telling(context, identity, window, code, &wake_the_service);
}

/// What:
///  The same hand-over with the wake it uses given by its caller.
/// Why:
///   A control must not reach a real commit service of the machine,
///  so it hands in an answer of its own while the release wakes the service of the repository.
pub(crate) fn after_a_merge_telling(
    context: &GitContext,
    identity: &WorktreeIdentity,
    window: &LandedWindow,
    code: i32,
    tell: &dyn Fn(&GitContext, &Path) -> Result<(), String>,
) -> Option<LandedSweep> {
    if code != 0 {
        return None;
    }
    let now: String = head_of(context, identity)?;
    if now == window.before {
        return None;
    }
    let directory: PathBuf = working_directory(identity)?;
    let common_dir: PathBuf = common_directory(identity)?;
    let root: Option<PathBuf> = current_root(identity);
    let branch: String = match current_branch(context, directory.as_path()) {
        Some(found) => found,
        None => String::from("a head with no branch"),
    };
    let registered: &RegisteredBefore = match window.registered.as_ref() {
        Ok(found) => found,
        // Nothing proves which worktrees existed when the merge landed, so this merge removes none of them and says why.
        Err(reason) => {
            let sweep: LandedSweep = LandedSweep {
                landed_branch: branch.clone(),
                failed: Some(reason.clone()),
                ..LandedSweep::default()
            };
            let mut stderr: std::io::Stderr = std::io::stderr();
            for line in landed_sweep_lines(&sweep) {
                let _written = writeln!(stderr, "{line}");
            }
            return Some(sweep);
        }
    };
    let lineage: Lineage<'_> = Lineage::read(context, common_dir.as_path());
    let candidates: Vec<LandedCandidate> = match candidates_landed_by_merge_with_reasons(
        context,
        directory.as_path(),
        common_dir.as_path(),
        window.before.as_str(),
        now.as_str(),
        branch.as_str(),
        &lineage,
    ) {
        Ok(found) => {
            let mut landed: Vec<LandedCandidate> = Vec::new();
            for one in found.into_iter() {
                landed.push(LandedCandidate {
                    reference: one.landing.reference,
                    tip: one.landing.tip,
                    kept_reason: one.kept_reason,
                });
            }
            landed
        }
        Err(reason) => {
            let sweep: LandedSweep = LandedSweep {
                landed_branch: branch.clone(),
                failed: Some(reason),
                ..LandedSweep::default()
            };
            let mut stderr: std::io::Stderr = std::io::stderr();
            for line in landed_sweep_lines(&sweep) {
                let _written = writeln!(stderr, "{line}");
            }
            return Some(sweep);
        }
    };
    if candidates.is_empty() {
        return Some(LandedSweep {
            landed_branch: branch,
            ..LandedSweep::default()
        });
    }
    let record: LandedSweepRecord = LandedSweepRecord {
        landed_branch: branch.clone(),
        before: window.before.clone(),
        after: now,
        source_root: root,
        candidates,
        registered_before: registered.admins(),
    };
    if let Err(reason) = record_sweep(common_dir.as_path(), &record) {
        let sweep: LandedSweep = LandedSweep {
            landed_branch: branch,
            failed: Some(reason),
            ..LandedSweep::default()
        };
        let mut stderr: std::io::Stderr = std::io::stderr();
        for line in landed_sweep_lines(&sweep) {
            let _written = writeln!(stderr, "{line}");
        }
        return Some(sweep);
    }
    if let Err(why) = tell(context, common_dir.as_path()) {
        let reason: String = why.replace('\n', " ");
        let mut stderr: std::io::Stderr = std::io::stderr();
        let _written = writeln!(
            stderr,
            "monochromatic-git-policy-cli: the removal of the worktrees whose branches landed is recorded and not woken ({reason}); they stay until a later command wakes the commit service."
        );
    }
    return Some(LandedSweep {
        landed_branch: branch,
        ..LandedSweep::default()
    });
}
