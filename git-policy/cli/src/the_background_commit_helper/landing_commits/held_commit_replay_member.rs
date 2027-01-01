//! What:
//!  Writing one carried commit of a held batch with its own message scratch folder.
//! Why:
//!  The message file is published with an exclusive create,
//!  so every carried commit of a batch needs a scratch folder of its
//!  own or the second commit of a batch cannot be written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const rebuilt = writeCarriedCommit(git, held, fields, prepared, merged, parents, messageFolder)
//! ```

use crate::asking_the_commit_service_to_save_a_commit::what_one_commit_is_made_of_and_the_record_of_its_attempt::service_amend_replayed_the_commit_made_again::{
    AmendedCommit,
    BuildSite,
    rebuilt_onto_parents,
};
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::Path;

/// What:
///  Writes one carried commit with its own message scratch folder,
///  its first parent the branch as it is now and,
///  for a merge conclusion,
///  the merged branch after it.
/// Why:
///  The message file is published with an exclusive create,
///  so every carried commit of a batch needs a scratch folder of its
///  own or the second commit of a batch cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rebuilt = writeCarriedCommit(git, held, fields, prepared, merged, parents, messageFolder)
/// ```
pub(crate) fn write_carried_commit(
    git: &GitContext,
    held: &Held,
    fields: &AmendedCommit,
    prepared: &str,
    merged: &str,
    parents: &[&str],
    message_folder: &Path,
) -> Result<String, String> {
    let Ok(commit_scratch) = tempfile::tempdir_in(message_folder) else {
        return Err(String::from(
            "a temporary directory for the commit message cannot be made",
        ));
    };
    let site: BuildSite<'_> = BuildSite {
        context: git,
        cwd: held.repository.as_path(),
        scratch: commit_scratch.path(),
        signing: None,
    };
    return match rebuilt_onto_parents(fields, &site, merged, parents) {
        Ok(rebuilt) => Ok(rebuilt),
        Err(_stop) => Err(format!(
            "the commit made from {prepared} could not be written"
        )),
    };
}
