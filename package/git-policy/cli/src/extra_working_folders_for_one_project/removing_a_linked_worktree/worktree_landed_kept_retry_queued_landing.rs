//! What:
//!  The landing record kept inside a registration,
//!  as the commit service reads it for a removal that waited for it.
//! Why:
//!  It names the branch the work landed on,
//!  whose checkout is compared,
//!  and it says whether that landing still stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const landedOn = queuedDestination(target, registration); checkQueuedLanding(context, commonDir, target, registration);
//! ```

/// What:
///  `super::` names the folder this file is in;
///  these are the retry record module's readers of one record.
/// Why:
///  The queued record has the same file name,
///  bytes and place rule as a retry record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decode, keptRetryDirectory, recordName } from './worktree_landed_kept_retry';
/// ```
use super::worktree_landed_kept_retry::{
    decode,
    kept_retry_directory,
    record_name,
};
/// What:
///  `read_plain_text` reads a small file as text,
///  refusing anything that is not a plain file.
/// Why:
///  The record is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// What:
///  `Lineage` answers which of two branches was made from the other,
///  and `landing_still_stands` whether the destination still contains the recorded tip.
/// Why:
///  A removal asks both again after it waited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Lineage } from './worktree_branch_which_was_made_from_which';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;
/// What:
///  See the block above;
///  this is the second question.
/// Why:
///  The destination may have moved since.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { landingStillStands } from './worktree_branch_tips';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::landing_still_stands;
/// What:
///  `Path` is a borrowed filesystem path.
/// Why:
///  The folders are lent in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;
/// What:
///  `OwnedLanding` is the branch a landing named and the commit that landed.
/// Why:
///  The reading of the record answers with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OwnedLanding } from './worktree_removal_the_checkout_a_landed_commit_is_compared_in';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_checkout_a_landed_commit_is_compared_in::OwnedLanding;

/// What:
///  The branch the landing record in this registration says the work landed on and the commit that landed,
///  or nothing when no landing record stands there.
///  `Result<Option<OwnedLanding>, String>` is that record,
///  nothing,
///  or the words of a failed reading.
/// Why:
///  The service finds the checkout to compare the ignored files with from the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queuedLanding(target: string, registration: string): OwnedLanding | undefined // throws
/// ```
pub(crate) fn queued_landing(
    target: &Path,
    registration: &Path,
) -> Result<Option<OwnedLanding>, String> {
    // What: `&` lends the path; `join` appends the record's name.
    // Why:  the record was written under the registration before the hand-over.
    let path = kept_retry_directory(registration).join(record_name(target));
    let text = match read_plain_text(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "the queued landing at {} cannot be read ({error})",
                path.display()
            ));
        }
    };
    // What: `?` returns a failed decoding to the caller; `Some` is the present value.
    // Why:  a broken record proves nothing.
    let record = decode(&path, &text)?;
    return Ok(Some(OwnedLanding {
        branch: record.destination,
        tip: record.tip,
    }));
}

/// What:
///  Check the landing again after a removal has waited for the service.
/// Why:
///  The shared retry list can change while the request waits.
///  The service reads the proof kept with this registration even after a later sweep retired the shared retry.
///  Older and explicit requests have no landing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (queuedLanding) await requireUnchangedTipOnDestination(queuedLanding)
/// ```
/// # Errors
///
/// A broken record,
/// a changed registration or a merge that no longer stands.
pub(crate) fn check_queued_landing(
    context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
    common_dir: &Path,
    target: &Path,
    registration: &Path,
) -> Result<(), String> {
    let path = kept_retry_directory(registration).join(record_name(target));
    let text = match read_plain_text(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "the queued landing at {} cannot be read ({error})",
                path.display()
            ));
        }
    };
    let record = decode(&path, &text)?;
    let standing = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(
        target,
        registration,
    )?;
    let branch = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::branch_of_registration(
        registration,
    );
    if record.worktree != target
        || record.registration != registration
        || record.identity != standing
        || branch.as_deref() != Some(record.branch.as_str())
    {
        return Err(format!(
            "the queued landing no longer matches the worktree, registration or branch at {}",
            target.display()
        ));
    }
    if !landing_still_stands(context, common_dir, &record)? {
        return Err(format!(
            "the branch {} no longer has the same tip merged into {}, so the worktree stays",
            record.branch, record.destination
        ));
    }
    // A removal queued by an earlier release can stand on a merge that only brought this branch
    // into one made from it (issue 7271).
    let destination: String = format!("refs/heads/{}", record.destination);
    let lineage = Lineage::read(context, common_dir);
    if !lineage.landed(record.branch.as_str(), destination.as_str()) {
        return Err(format!(
            "nothing shows that the work of {} landed on {}: it was not made from {}, and {} is not the main checkout's branch, so the worktree stays",
            record.branch, record.destination, record.destination, record.destination
        ));
    }
    let finished = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_others_still_build_on::finished_branches(
        context,
        common_dir,
        &lineage,
        record.destination.as_str(),
    )?;
    if let Some(builder) = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_others_still_build_on::a_branch_builds_on_tip(
        context,
        common_dir,
        &lineage,
        record.branch.as_str(),
        record.tip.as_str(),
        record.destination.as_str(),
        &finished,
        record.landed_commit.as_deref(),
    )? {
        return Err(format!(
            "the branch {builder} contains the tip of {}, so {} is still built on and the worktree stays",
            record.branch, record.branch
        ));
    }
    return Ok(());
}
