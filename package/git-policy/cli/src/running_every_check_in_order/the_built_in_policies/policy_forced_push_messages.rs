//! What:
//!  The sentences the forced-push policy reports:
//!  the refusal naming the branch,
//!  the rule and every way forward,
//!  and the notice for a push whose forced targets the wrapper could not read.
//! Why:
//!  Rule `DGT` asks a refusal to name the affected input and every valid remedy;
//!  a push the wrapper could not check runs unchanged under rule `BKU` and says why.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! forcedPushMessage(); uncheckedPushMessage(reason);
//! ```

use crate::running_every_check_in_order::the_built_in_policies::forced_push_region::{
    PROTECTED_BRANCH,
    PROTECTED_REF,
};
use crate::understanding_the_git_command_you_typed::spellings_that_switch_the_wrapper_off::escape_hatch_spellings::FORCED_PUSH_ESCAPE_HATCH;

/// The sentence for a push that forces `main`.
pub(crate) fn forced_push_message() -> String {
    return format!(
        "monochromatic-git-policy-cli: refused a push that forces `{PROTECTED_BRANCH}` ({PROTECTED_REF}) on the \
         remote: a forced push can rewrite or delete that branch, and this repository lists the `forced-push` \
         policy in monochromatic-git-policy-cli.config.jsonc. Nothing was pushed. Ways forward: push without force, \
         as in `git push`; push a different branch; pass {FORCED_PUSH_ESCAPE_HATCH} on this command if forcing \
         `{PROTECTED_BRANCH}` is intended; or run `/usr/bin/git` with the same arguments, which does not go through \
         this wrapper."
    );
}

/// The sentence for a push whose forced targets could not be established.
pub(crate) fn unchecked_push_message(reason: &str) -> String {
    return format!(
        "monochromatic-git-policy-cli: could not check whether this push forces {PROTECTED_BRANCH}, so the push runs \
         unchanged: {reason}\n"
    );
}

/// The sentence for a bare push whose configuration could not be read.
pub(crate) fn unreadable_configuration_message() -> String {
    return format!(
        "monochromatic-git-policy-cli: could not read the repository configuration to check whether this bare push \
         forces {PROTECTED_BRANCH}, so the push runs unchanged.\n"
    );
}
