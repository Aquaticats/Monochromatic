//! What:
//!  The optional `worktree-place` policy:
//!  every worktree this repository adds or moves lives under the folder its settings file names.
//! Why:
//!  The owner chose an ordinary policy on 2026-11-30
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "The shape of the worktree rule (issue 6313)"):
//!  a repository that does not list the policy refuses nothing,
//!  every add through the wrapper is covered,
//!  and a destination the wrapper cannot read is refused with the reason.
//! Gotcha:
//!  An add started from a bare repository or outside a worktree reads no settings file and is left to Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! checkWorktreePlace(facts, options, ['worktree', 'add', '/var/lib/topic'], startDir);
//! ```

use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
#[cfg(unix)]
use crate::running_every_check_in_order::the_built_in_policies::policy_worktree_place_messages::{
    inside_a_linked_worktree_message,
    outside_place_message,
    unreadable_destination_message,
};
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::{
    clean,
    fact_unavailable,
    rejected,
};
#[cfg(unix)]
use crate::running_every_check_in_order::the_built_in_policies::worktree_place_destination::{
    DestinationReading,
    destination_is_under_place,
    resolved_worktree_place,
    worktree_place_question,
};
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::WorktreePlaceOptions;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The finding code of a worktree refused for standing outside the place.
pub(crate) const WORKTREE_PLACE_CODE: &str = "outside-the-place";

/// The finding code of a destination the wrapper could not read.
pub(crate) const WORKTREE_PLACE_UNREADABLE_CODE: &str = "destination-unreadable";

/// The finding code of a destination inside the linked worktree the command runs in.
pub(crate) const WORKTREE_PLACE_INSIDE_LINKED_CODE: &str = "inside-a-linked-worktree";

/// What:
///  The worktree-place check.
/// Why:
///   A repository whose settings do not list the policy never runs it;
///  a repository that lists it refuses an add or move whose destination the wrapper reads outside the place,
///  and refuses one whose destination it cannot read at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkWorktreePlace(facts, options, args, start): Promise<PolicyOutcome>;
/// ```
#[cfg(unix)]
pub(crate) fn check_worktree_place(
    facts: &mut dyn RepositoryFacts,
    options: &WorktreePlaceOptions,
    arguments: &[OsString],
    start_directory: Option<&Path>,
) -> PolicyOutcome {
    let Some(question) = worktree_place_question(arguments, start_directory) else {
        return clean();
    };
    let location: RepositoryLocation = match facts.location() {
        Ok(found) => found,
        Err(message) => return fact_unavailable(message),
    };
    let (main_root, linked_root): (PathBuf, Option<PathBuf>) = match &location.identity {
        WorktreeIdentity::MainWorktree {
            worktree_root,
            ..
        } => (worktree_root.clone(), None),
        WorktreeIdentity::LinkedWorktree {
            worktree_root,
            ..
        } => match facts.main_worktree_root() {
            Ok(found) => (found, Some(worktree_root.clone())),
            Err(message) => return fact_unavailable(message),
        },
        WorktreeIdentity::BareRepository {
            ..
        }
        | WorktreeIdentity::OutsideWorktree => return clean(),
    };
    let place: PathBuf = match resolved_worktree_place(main_root.as_path(), options.place.as_str())
    {
        Some(found) => found,
        None => {
            let expected: PathBuf = main_root.join(options.place.as_str());
            return rejected(
                WORKTREE_PLACE_UNREADABLE_CODE,
                unreadable_destination_message(
                    &question,
                    expected.as_path(),
                    "the repository's worktree place could not be read",
                ),
            );
        }
    };
    match &question.destination {
        DestinationReading::Unreadable(reason) => {
            return rejected(
                WORKTREE_PLACE_UNREADABLE_CODE,
                unreadable_destination_message(&question, place.as_path(), reason.as_str()),
            );
        }
        DestinationReading::Readable(destination) => {
            if let Some(linked) = linked_root.as_ref()
                && destination_is_under_place(destination.as_path(), linked.as_path())
            {
                return rejected(
                    WORKTREE_PLACE_INSIDE_LINKED_CODE,
                    inside_a_linked_worktree_message(
                        &question,
                        place.as_path(),
                        destination.as_path(),
                        linked.as_path(),
                    ),
                );
            }
            if destination_is_under_place(destination.as_path(), place.as_path()) {
                return clean();
            }
            return rejected(
                WORKTREE_PLACE_CODE,
                outside_place_message(&question, place.as_path(), destination.as_path()),
            );
        }
    }
}

///  The worktree-place check over scripted facts.
#[cfg(all(test, unix))]
#[path = "policy_worktree_place_tests.rs"]
mod tests;

///  Other platforms have no worktree destination this wrapper reads,
///  so the check leaves every command to Git.
#[cfg(not(unix))]
pub(crate) fn check_worktree_place(
    _facts: &mut dyn RepositoryFacts,
    _options: &WorktreePlaceOptions,
    _arguments: &[OsString],
    _start_directory: Option<&Path>,
) -> PolicyOutcome {
    return clean();
}
