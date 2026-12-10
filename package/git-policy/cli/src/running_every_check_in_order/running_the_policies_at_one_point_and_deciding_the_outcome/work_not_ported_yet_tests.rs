//! What:
//!  The exact notice of every refusal,
//!  and the mapping from the engine's answer.
//! Why:
//!  The notice is the only thing telling a person why their command did not run;
//!  a
//!      wrong or empty subject would send them looking in the wrong place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(unportedNotice({ kind: 'commit-transaction' }, 'commit')).toBe('monochromatic-git-policy-cli: the commit transaction ...\n');
//! ```

/// The refusal list,
///  its notice and the engine answer it is built from.
use super::{
    Unported,
    unported_from_unavailable,
    unported_notice,
};
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::Unavailable;
use crate::understanding_the_git_command_you_typed::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use std::path::PathBuf;

/// The sentence around every subject.
fn notice(
    subject: &str,
    command: &str,
) -> String {
    return format!(
        "monochromatic-git-policy-cli: {subject} is not implemented in this native development executable, so git {command} was not run. Run it with the installed monochromatic-git-policy-cli.\n"
    );
}

/// Each reason has its own subject,
///  and the command is named as typed.
#[test]
fn every_reason_names_what_is_missing() {
    for (what, command, subject) in [
        (
            Unported::TransactionRecovery(PathBuf::from("/r/.git/cli-git-transactions")),
            "add",
            "recovering or waiting for the commit transactions recorded in /r/.git/cli-git-transactions",
        ),
        (
            Unported::Lifecycle(Trigger::ManualPush),
            "push",
            "the manual-push policy lifecycle",
        ),
        (
            Unported::Lifecycle(Trigger::PostCommit),
            "commit",
            "the post-commit policy lifecycle",
        ),
        (
            Unported::PolicyNeeds {
                policy: PolicyId::FinalNewline,
                needs: "predicting what git add would stage",
            },
            "add",
            "predicting what git add would stage, which the policy final-newline needs,",
        ),
        (
            Unported::PolicyNeeds {
                policy: PolicyId::ForbiddenStrings,
                needs: "reading the selected files",
            },
            "monochromatic-git-policy-cli check",
            "reading the selected files, which the policy security/forbidden-strings needs,",
        ),
    ] {
        assert_eq!(
            unported_notice(&what, command),
            notice(subject, command),
            "{what:?}"
        );
    }
}

/// The engine's two answers map to the two refusals that carry the same facts.
#[test]
fn engine_answers_keep_their_facts() {
    assert_eq!(
        unported_from_unavailable(Unavailable::Lifecycle(Trigger::ManualPush)),
        Unported::Lifecycle(Trigger::ManualPush)
    );
    assert_eq!(
        unported_from_unavailable(Unavailable::Policy {
            policy: PolicyId::MarkdownAutofix,
            needs: "candidate content",
        }),
        Unported::PolicyNeeds {
            policy: PolicyId::MarkdownAutofix,
            needs: "candidate content",
        }
    );
}
