//! What:
//!  The sentence a refused name is reported with:
//!  the name,
//!  the test that refused it in plain words,
//!  a name of the same kind that passes,
//!  and the wrapper flag that skips the check for one invocation.
//! Why:
//!  A refusal that only says "not descriptive" leaves a person guessing which of seven tests saw what,
//!  and the lint rule this policy follows answers in the same shape:
//!  it names the test and shows an example that passes.
//! Gotcha:
//!  Every word here describes the name.
//!  None of them describes the person who typed it,
//!  and no example names a program or a session:
//!  `example_of` and the refusal read as one sentence per test,
//!  so a test can hold each example to the classifier it is offered as passing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! refusalMessage({ name: 'feat/ccc-push', verdict: 'shortNamespacedTail' });
//! ```

use crate::understanding_the_git_command_you_typed::spellings_that_switch_the_wrapper_off::escape_hatch_spellings::NAME_DESCRIPTION_ESCAPE_HATCH;
use crate::running_every_check_in_order::the_built_in_policies::name_description_thresholds::{
    MIN_DISTINCT_WORD_COUNT,
    MIN_NAMESPACED_TAIL_WORD_COUNT,
    MIN_WORD_COUNT,
    SHORT_PHRASE_WORD_COUNT,
};
use crate::running_every_check_in_order::the_built_in_policies::name_description_verdict::NameDescriptionVerdict;

/// What:
///  `fn what_the_test_saw({ verdict }) -> &'static str` is the clause saying which test refused the name,
///  in words that name no rule and no code.
///  `&'static str` is borrowed text that lives for the whole run.
/// Why:
///  One clause per test keeps the sentence readable and keeps the plain reading in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheTestSaw({ verdict }): string;
/// ```
fn what_the_test_saw(verdict: NameDescriptionVerdict) -> &'static str {
    // `match` picks one arm per verdict; the compiler refuses a forgotten one.
    // The numbers are the rule's own constants, so this sentence and the check cannot disagree.
    match verdict {
        NameDescriptionVerdict::Descriptive => return "it passed every test",
        NameDescriptionVerdict::TooFewWords => {
            return "it holds fewer than 3 words, or fewer than 3 different words";
        }
        NameDescriptionVerdict::AllUppercase => {
            return "every word of it that holds a letter is written in capitals";
        }
        NameDescriptionVerdict::BareCamelIdentifier => {
            return "it is one camel-case identifier with no separator";
        }
        NameDescriptionVerdict::ShortNamespacedTail => {
            return "what follows its namespace holds fewer than 3 words";
        }
        NameDescriptionVerdict::StartsWithNoWithoutMarker => {
            return "it opens with `no`, and it carries no number, capital letter, dot, underscore or \
                    vowel-free token to say what is absent";
        }
        NameDescriptionVerdict::StartsWithNotWithoutMarker => {
            return "it opens with `not`, and it carries no number, capital letter, dot, underscore or \
                    vowel-free token to say what is not the case";
        }
        NameDescriptionVerdict::ShortPhraseLacksSpecificityMarker => {
            return "it is 3 words, it carries no such mark, and it does not end like an event (`ed` or \
                    `ing`)";
        }
    }
}

/// What:
///  `pub(crate) fn example_of({ verdict }) -> &'static str` is a name that passes,
///  offered to a person whose name was refused by that test.
/// Why:
///  An example a person can copy is worth more than a rule they must read,
///  and a test holds every one of these to `judge_name`,
///  so no example here is a name the policy would refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exampleOf({ verdict }): string;
/// ```
pub(crate) fn example_of(verdict: NameDescriptionVerdict) -> &'static str {
    // `match` picks the example of the same test, so a person sees what that test wanted.
    match verdict {
        NameDescriptionVerdict::Descriptive => return "feat/git-policy-cli-btrfs-worktree-add",
        NameDescriptionVerdict::TooFewWords => return "feat/git-policy-cli-parse-the-config-file",
        NameDescriptionVerdict::AllUppercase => return "fix/gh009-session-token-expired",
        NameDescriptionVerdict::BareCamelIdentifier => return "fix/gh009-run-with-context",
        NameDescriptionVerdict::ShortNamespacedTail => {
            return "feat/parse-the-config-file-before-the-merge";
        }
        NameDescriptionVerdict::StartsWithNoWithoutMarker => return "fix/no-upstream-branch-set",
        NameDescriptionVerdict::StartsWithNotWithoutMarker => {
            return "fix/not-inside-a-git-worktree";
        }
        NameDescriptionVerdict::ShortPhraseLacksSpecificityMarker => {
            return "config-file-missing-on-disk";
        }
    }
}

/// What:
///  `pub(crate) fn refusal_message({ name, verdict }) -> String` builds the sentence a refused name is reported with.
///  `&str` borrows the name;
///  `String` owns the sentence,
///  which the caller keeps past this call.
/// Why:
///  The event the engine prints is text,
///  and a person reads the name,
///  the test and an example in one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalMessage({ name, verdict }): string {
/// return `monochromatic-git-policy-cli: the branch or worktree name \`${name}\` is not descriptive: ${whatTheTestSaw({ verdict })}, so it says little about the work. A name that passes says what the work does, for example \`${exampleOf({ verdict })}\`. The tests are the lint rule no-low-information-symbol-description's (3 words, 3 different words, a namespace tail of 3 words), with its test for a repeated word left out; pass ${ESCAPE_HATCH} to bypass for this invocation.`;
/// }
/// ```
pub(crate) fn refusal_message(
    name: &str,
    verdict: NameDescriptionVerdict,
) -> String {
    // What: `format!(...)` builds owned text from the parts; `{name}`, `{verdict}`-shaped holes inline the
    // variables of the same name.
    // Why: One sentence, built once, with the numbers the policy really checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `...`;
    // ```
    return format!(
        "monochromatic-git-policy-cli: the branch or worktree name `{name}` is not descriptive: {}, so it says \
         little about the work. A name that passes says what the work does, for example `{}`. The tests are the \
         lint rule `no-low-information-symbol-description`'s ({MIN_WORD_COUNT} words, \
         {MIN_DISTINCT_WORD_COUNT} different words, a namespace tail of {MIN_NAMESPACED_TAIL_WORD_COUNT} words, \
         and a {SHORT_PHRASE_WORD_COUNT}-word name that carries no mark and no event ending), with its test for a \
         repeated word left out; pass {NAME_DESCRIPTION_ESCAPE_HATCH} to bypass for this invocation.",
        what_the_test_saw(verdict,),
        example_of(verdict,),
    );
}

///  The refusal sentence and the examples it offers.
#[cfg(test)]
#[path = "name_description_refusal_tests.rs"]
mod tests;
