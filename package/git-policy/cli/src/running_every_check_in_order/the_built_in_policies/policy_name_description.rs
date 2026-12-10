//! What:
//!  The name policy,
//!  `name-description`:
//!  it refuses a new branch or worktree name the lint rule `no-low-information-symbol-description` refuses,
//!  with that rule's test for a repeated word left out.
//! Why:
//!  The owner's answers of 2026-12-02 and 2026-12-04 settle this as a wrapper policy and nothing else,
//!  optional and an error where a repository lists it.
//!  A name is judged by its structure,
//!  and the judgement is the rule's,
//!  so no word list,
//!  no allowlist and no stamp rule stands here.
//! Gotcha:
//!  Only the names a command creates are judged:
//!  `git worktree add`,
//!  `git worktree move`,
//!  and the forms that create a branch explicitly.
//!  A command that only reads a name is forwarded untouched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkNameDescription(['worktree', 'add', '-b', 'feat/ccc-push', '../ccc-push']) => a finding naming feat/ccc-push
//! ```

use crate::running_every_check_in_order::the_built_in_policies::rule_name_description::names_the_command_creates;
use crate::running_every_check_in_order::the_built_in_policies::name_description_refusal::refusal_message;
use crate::running_every_check_in_order::the_built_in_policies::name_description_verdict::{
    NameDescriptionVerdict,
    judge_name,
};
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::{
    clean,
    rejected,
};
use std::ffi::OsString;

/// What:
///  `pub(crate) const NAME_DESCRIPTION_CODE: &str = "non-descriptive-name"` is the finding code of a refusal.
///  `&str` is borrowed text baked into the program.
/// Why:
///  A caller identifies the finding by this stable code,
///  which the engine prints as `name-description/non-descriptive-name`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAME_DESCRIPTION_CODE = 'non-descriptive-name';
/// ```
pub(crate) const NAME_DESCRIPTION_CODE: &str = "non-descriptive-name";

/// What:
///  `pub(crate) fn check_name_description(arguments: &[OsString]) -> PolicyOutcome` judges every name one
///  command creates and reports the first one refused.
///  `&[OsString]` borrows the arguments the wrapper received,
///  already free of its own control tokens;
///  `PolicyOutcome` is the engine's answer:
///  one finding,
///  or nothing found.
/// Why:
///  A command makes at most two names here,
///  and one finding naming the first refused one says what to rename
///  without burying a person in a second sentence about the same mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkNameDescription(args: string[]): PolicyOutcome {
/// for (const name of namesTheCommandCreates(args)) {
/// const verdict = judgeName(name);
/// if (verdict !== 'descriptive') return rejected(NAME_DESCRIPTION_CODE, refusalMessage(name, verdict));
/// }
/// return clean();
/// }
/// ```
pub(crate) fn check_name_description(arguments: &[OsString]) -> PolicyOutcome {
    // `for ... in ...` borrows each owned name the rule answered, in the order the command writes them.
    for name in names_the_command_creates(arguments) {
        // `judge_name(name.as_str())` reads the name as borrowed text and answers the one test that refused it.
        let verdict: NameDescriptionVerdict = judge_name(name.as_str());
        if verdict != NameDescriptionVerdict::Descriptive {
            // `rejected(code, message)` is the one-finding answer every command policy of this folder gives.
            return rejected(
                NAME_DESCRIPTION_CODE,
                refusal_message(name.as_str(), verdict),
            );
        }
    }
    // `clean()` is the "nothing found" answer.
    return clean();
}

///  The check over the commands that make a name.
#[cfg(test)]
#[path = "policy_name_description_tests.rs"]
mod tests;
