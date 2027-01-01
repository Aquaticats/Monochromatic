//! What:
//!  The pool of finished shadow repositories a commit can take instead of making one:
//! where it lives,
//!  one `rename` to claim a member,
//! the fill the resident service runs ahead,
//! and the sweeps of a fill that was killed and of a worktree Git no longer lists.
//! Why:
//!  The folder's name,
//! the checks on its path and its two sweeps are in `shadow_pool_sweeps.rs`.
//!  The creation makes about 40 directory-entry creations per commit on a volume where those calls wait seconds,
//!  and `shadow links` alone held 11,383 ms of 22,657 ms of `buildMs` in one measured window
//! (`doc/planning/cli-git-commit-latency-under-many-agents.md`,
//! "The ranking").
//!  The owner chose this way off it
//! (`package/git-policy/cli/SPEC.md`,
//! "A shadow taken from the pool":
//! "Pool made ahead (Recommended),
//! We don't need to build a shadow for every commit.
//! Be smarter.").
//!  A claim is one `rename`,
//! which fails for the second claimant,
//! so a member is reserved without a lock
//! (`AGENTS.md`,
//! `NLK`).
//!  An empty pool is not a failure:
//! the commit makes its creation exactly as it did before.
//!  A member this invocation refuses is the wrapper's own cache being repaired,
//! which the person can neither cause nor fix:
//! the refusal is kept in the debug log and named in the commit's timing record,
//!  as a build part,
//! and never written to the terminal
//! (`shadow_pool_member.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const member = await take(template, shadow); // true when the pool had one
//! await fill({ context, template });            // the service's work, never a commit's
//! ```

/// The build's named stretches,
/// which the fill names its own work under
/// and the claim names a refusal in.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::{
    BuildPartClock,
    note_build_part,
};
/// Private directory creation,
/// and the removal of a tree the wrapper made.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::{
    create_private_directory_all,
    remove_tree,
};
/// Random member names.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// What the pool's folder is called,
/// beside the repository scratch directory.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SHADOW_POOL_FOLDER;
/// The facts a creation is made from.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_template::ShadowTemplate;
/// The creation without a commit's own parts.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_the_commit_free_parts::create_shadow_template;
/// Whether a worktree's shadows can be taken from a pool at all.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_links::keeps_its_own_info;
/// What a member must be for this invocation.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_member::refusal;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_sweeps::pool_key;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_sweeps::the_pool_path_is_the_wrappers_own;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_sweeps::{
    FILLING_PREFIX,
    sweep_abandoned,
};
/// One Git start.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
};
/// Paths and time.
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// How many finished shadows are kept for one worktree.
/// Measured:
/// the busiest ten minutes of the wrapper's own records of 2026-11-10 hold 43 commits,
/// each claim takes one member,
/// and one fill at a time is as many as a landing makes,
/// so a pool of two covers the moment two commits of one worktree overlap while the fill after the last landing runs,
/// and a third member is one a busy repository would keep for nothing.
/// (`doc/planning/cli-git-commit-latency-under-many-agents.md`,
/// "What each part of a commit's private repository is for,
/// and how many commits need it".)
pub const POOL_LIMIT: usize = 2;

/// The prefix of a finished member's name.
const MEMBER_PREFIX: &str = "member-";

/// What a refused member is named as in the commit's timing record.
/// Why:
///  The record already names the creation a refusal forced,
/// and what happened before it is the one fact a reading of a slow commit needs:
///  a person sees nothing,
/// because a member of the wrapper's own cache is nothing they can act on,
///  and the name is a fixed one rather than a path or a reason,
///  which is what a build part may hold.
const REFUSED_PART: &str = "shadow pool refused";

/// How many members one claim looks at before it makes its own shadow.
/// Two members is the pool's whole size,
/// and a refused one is removed as it is found,
/// so a claim that finds more than this is looking at a pool another fill is repairing.
const CLAIM_ATTEMPTS: usize = 4;

/// What:
///  The folder of finished shadows for one worktree.
/// Why:
///  A member's config names the worktree root,
/// so a linked worktree's members are its own;
/// the service of a worktree is the one that fills them.
///  It sits in the Git common directory beside the repository scratch directory and never inside it:
/// a member is standing state the owner asked for
/// (`package/git-policy/cli/SPEC.md`,
/// "A shadow taken from the pool"),
/// not scratch,
/// so the check that a commit leaves no scratch behind keeps meaning what it says,
/// and no sweep,
/// no release of a commit's tree and no reclamation of a removed worktree treats a pooled shadow as a leftover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// poolRoot(template) // <common-dir>/monochromatic-git-policy-cli-shadow-pool/<worktree>
/// ```
pub fn pool_root(template: &ShadowTemplate) -> PathBuf {
    return pool_root_for(template.common_dir.as_path(), template.git_dir.as_path());
}

/// What:
///  The folder of finished shadows for one worktree,
///  from the two directories that name it.
/// Why:
///   The service asks whether a fill is needed at all before it reads any fact that costs a Git start,
/// and the paths are all that answer needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// poolRootFor(commonDir, gitDir)
/// ```
pub fn pool_root_for(
    common_dir: &Path,
    git_dir: &Path,
) -> PathBuf {
    return common_dir
        .join(SHADOW_POOL_FOLDER)
        .join(pool_key(common_dir, git_dir));
}

/// What:
///  Takes one finished shadow into `destination`,
/// and answers whether the pool had one this invocation can use.
/// Why:
///  The `rename` is the claim:
/// two commits cannot rename one member,
/// so no lock is taken and no commit waits for another.
///  A member that is not what this invocation's creation would make is removed and the next one is tried,
/// and a pool with none left,
/// or one whose entries a concurrent sweep took,
/// leaves the commit to make its own creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// take(template, destination) // true when the destination is now a member
/// ```
pub fn take(
    template: &ShadowTemplate,
    destination: &Path,
) -> bool {
    // A reftable repository's shadow is Git's own tables, which no member of this pool holds.
    if template.ref_format == crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::RefFormat::Reftable {
        return false;
    }
    let root: PathBuf = pool_root(template);
    // A path that is not the wrapper's own is no pool: a link there would put the claim's `rename`, and the removal of a
    // refused claim, inside whatever tree it names.
    if !the_pool_path_is_the_wrappers_own(root.as_path()) {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(root.as_path()) else {
        return false;
    };
    let mut examined: usize = 0;
    for entry in entries.flatten() {
        if examined == CLAIM_ATTEMPTS {
            break;
        }
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with(MEMBER_PREFIX) {
            continue;
        }
        examined += 1;
        // Another commit that claimed this member first leaves nothing here to rename.
        if std::fs::rename(entry.path(), destination).is_err() {
            continue;
        }
        match refusal(template, destination) {
            Ok(None) => return true,
            Ok(Some(reason)) => note_refusal(name.as_str(), reason.as_str()),
            Err(error) => note_refusal(name.as_str(), error.to_string().as_str()),
        }
        remove_claim(destination);
    }
    return false;
}

/// What:
///  Removes a claimed entry that was refused,
///  whatever kind of entry the claim renamed here.
/// Why:
///   The pool's names are the wrapper's,
/// but the claim trusts nothing about them:
/// a link or a file at a member's name is refused,
///  and `remove_dir_all` refuses those two,
/// so a claim left at this path would make the creation that follows fail on every later commit of the worktree.
///  A removed claim is the wrapper cleaning up after itself,
/// and a claim that cannot be removed is named in the debug log rather than written to the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeClaim(destination) // the tree, or the one name a link or a file is
/// ```
fn remove_claim(path: &Path) {
    let removed: std::io::Result<()> = match std::fs::symlink_metadata(path) {
        // A real directory goes with its entries; every other kind is the one name the claim moved, which is never followed.
        Ok(metadata) if metadata.is_dir() => remove_tree(path),
        Ok(_) => std::fs::remove_file(path),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    };
    if let Err(error) = removed {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "shadowPool",
            format!(
                "the refused claim {} cannot be removed: {error}",
                path.display()
            )
            .as_str(),
        );
    }
}

/// What:
///  Keeps a refused member where a person diagnosing a commit can find it:
///  in this commit's timing record and in the debug log,
/// and nowhere on the terminal.
/// Why:
///  The member was the wrapper's,
/// so no line about it is something the person did or can do,
/// and a timestamped warning in the middle of a commit's output only alarms them
/// (`AGENTS.md`,
/// the rule that a confusing behaviour we control is a defect).
///  The refusal moved that commit onto the creation,
/// which the record already names,
/// so the part says why the build paid for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noteRefusal(name, reason); // build part + debug line, no warning
/// ```
fn note_refusal(
    name: &str,
    reason: &str,
) {
    note_build_part(REFUSED_PART, Duration::ZERO, Duration::ZERO);
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
        "shadowPool",
        format!("refused the pooled shadow {name}: {reason}").as_str(),
    );
}

/// What:
///  Makes one finished shadow ahead,
/// when the pool holds room for it.
/// Why:
///   The resident service runs this beside the landing of a commit it already answered,
/// so no commit pays for the creation of another.
///  An empty pool is not a failure:
/// a fill that cannot run leaves an empty pool,
/// and the next commit makes its own creation.
///  A worktree that keeps its own `info` directory is filled for nothing:
/// every member of it would be refused,
/// so a fill makes none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await fill({ context, template }) // the member's path, or undefined when none was made
/// ```
///
/// # Errors
///
/// `GitFailure` when the shadow could not be created;
/// the half-made member is removed first,
/// so the pool never holds one.
pub fn fill(
    context: &GitContext,
    template: &ShadowTemplate,
) -> Result<Option<PathBuf>, GitFailure> {
    if template.ref_format == crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::RefFormat::Reftable {
        return Ok(None);
    }
    match keeps_its_own_info(template.common_dir.as_path(), template.git_dir.as_path()) {
        Ok(false) => {}
        Ok(true) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "shadowPool",
                format!("made no member for {}: the worktree keeps its own info directory, so its shadows are made where the commit is", template.common_dir.display()).as_str(),
            );
            return Ok(None);
        }
        Err(error) => {
            return Err(GitFailure(format!(
                "whether the worktree keeps its own info directory cannot be read: {error}"
            )));
        }
    }
    let root: PathBuf = pool_root(template);
    // A link or a file anywhere on the pool's path is nobody's pool: a member made there would land in the tree the link
    // names, and the sweep below would remove that tree's own entries that look like a half-made member.
    if !the_pool_path_is_the_wrappers_own(root.as_path()) {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "shadowPool",
            format!(
                "made no member at {}: it is not a folder this wrapper's pool can be",
                root.display()
            )
            .as_str(),
        );
        return Ok(None);
    }
    if members(root.as_path()).len() >= POOL_LIMIT {
        return Ok(None);
    }
    if let Err(error) = create_private_directory_all(root.as_path()) {
        return Err(GitFailure(format!(
            "the shadow pool {} cannot be made: {error}",
            root.display()
        )));
    }
    sweep_abandoned(root.as_path(), SystemTime::now());
    let staging: PathBuf = root.join(format!(
        "{FILLING_PREFIX}{}",
        random_uuid().unwrap_or_default()
    ));
    // What: The staging name is made here and claimed before anything is written into it.
    // Why:  The claim is what a sweep reads before it takes a half-made member for one a killed fill left
    //       (`tree_held_by_a_live_process.rs`), and the age that sweep goes by is a wall clock that may step forward.
    //       The creation's first directory is this one, so making it here costs the creation no call it would not have made.
    if let Err(error) = crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory(
        staging.as_path(),
    ) {
        return Err(GitFailure(format!(
            "the staging folder of the finished shadow {} cannot be made: {error}",
            staging.display()
        )));
    }
    // What: The staging tree is claimed as it is made, and a tree a sweep had already taken is one this fill leaves.
    // Why:  A half-made member belongs to the fill that is making it, and a tree a removal owns is one whose files would go
    //       under this creation (`tree_held_by_a_live_process.rs`, `claim_a_made_tree`).
    //       A fill that cannot keep its tree makes no member at all, which is the answer a pool that could not be filled gives.
    let claimed: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree =
        match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::claim_a_made_tree(
            staging.clone(),
        ) {
            Ok(claimed) => claimed,
            Err(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::TreeIsGoing) => {
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                    "shadowPool",
                    format!(
                        "made no member: a sweep is removing the staging tree {}",
                        staging.display()
                    )
                    .as_str(),
                );
                return Ok(None);
            }
        };
    let staging_path: PathBuf = match &claimed {
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree::Claimed(taken) => {
            taken.path().to_path_buf()
        }
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::tree_held_by_a_live_process::ClaimOnAMadeTree::TheVolumeCannotSay(unanswered) => {
            unanswered.clone()
        }
    };
    // The creation names its own stretches; nothing reads them here, so they are taken and dropped rather than
    // left in the process's ledger for a record that this process never writes.
    let mut clock: BuildPartClock = BuildPartClock::begin("shadow fill");
    let made: Result<(), GitFailure> =
        create_shadow_template(context, template, staging_path.as_path(), &mut clock);
    let _parts = crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::drain_build_parts();
    if let Err(error) = made {
        let _removed: std::io::Result<()> = remove_tree(staging_path.as_path());
        return Err(error);
    }
    let member: PathBuf = root.join(format!(
        "{MEMBER_PREFIX}{}",
        random_uuid().unwrap_or_default()
    ));
    // One `rename` publishes the member whole, so no claim can take a tree that is still being made.
    if let Err(error) = std::fs::rename(staging_path.as_path(), member.as_path()) {
        let _removed: std::io::Result<()> = remove_tree(staging_path.as_path());
        return Err(GitFailure(format!(
            "the finished shadow {} cannot be published: {error}",
            staging_path.display()
        )));
    }
    // The claim goes with the fill: the staging tree is gone from its name once it is published.
    drop(claimed);
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
        "shadowPool",
        format!("filled the shadow pool with {}", member.display()).as_str(),
    );
    return Ok(Some(member));
}

///  The finished shadows the pool holds now.
/// Why:
///   A fill makes nothing when the pool is full,
/// and a control counts what a claim could find.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// members(root)
/// ```
pub fn members(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(MEMBER_PREFIX) {
            found.push(entry.path());
        }
    }
    return found;
}

/// Pool controls stay out of the release executable.
#[cfg(test)]
#[path = "shadow_pool_tests.rs"]
mod tests;
