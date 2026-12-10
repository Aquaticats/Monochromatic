//! What:
//!  The controls of the refusal sentence:
//!  it names the refused name,
//!  it says in plain words which test refused it,
//!  it shows a name that passes,
//!  and every example it offers is a name the classifier really passes.
//! Why:
//!  A refusal that only said "not descriptive" would leave a person guessing,
//!  and an example the policy itself would refuse is worse than none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(refusalMessage({ name: 'feat/ccc-push', verdict: 'shortNamespacedTail' })).toContain('feat/ccc-push');
//! ```

/// The sentence,
/// its examples and the verdicts they are offered for.
use super::{
    example_of,
    refusal_message,
};
use crate::understanding_the_git_command_you_typed::spellings_that_switch_the_wrapper_off::escape_hatch_spellings::NAME_DESCRIPTION_ESCAPE_HATCH;
use crate::running_every_check_in_order::the_built_in_policies::name_description_verdict::{
    NameDescriptionVerdict,
    judge_name,
};
use crate::understanding_the_git_command_you_typed::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::{
    PolicyId,
    policy_descriptor,
};

/// Every verdict but a pass has an example,
/// and every example passes the classifier it is offered as passing.
#[test]
fn every_example_is_a_name_the_classifier_passes() {
    for verdict in [
        NameDescriptionVerdict::TooFewWords,
        NameDescriptionVerdict::AllUppercase,
        NameDescriptionVerdict::BareCamelIdentifier,
        NameDescriptionVerdict::ShortNamespacedTail,
        NameDescriptionVerdict::StartsWithNoWithoutMarker,
        NameDescriptionVerdict::StartsWithNotWithoutMarker,
        NameDescriptionVerdict::ShortPhraseLacksSpecificityMarker,
    ] {
        let example: &str = example_of(verdict);
        assert_eq!(
            judge_name(example,),
            NameDescriptionVerdict::Descriptive,
            "{verdict:?} offers `{example}`"
        );
    }
}

/// The sentence names the name,
/// the test in plain words,
/// an example,
/// and the way past it for one invocation.
#[test]
fn the_sentence_says_which_test_refused_the_name() {
    let message: String =
        refusal_message("feat/ccc-push", NameDescriptionVerdict::ShortNamespacedTail);
    assert!(
        message.starts_with("monochromatic-git-policy-cli: "),
        "{message}"
    );
    assert!(message.contains("`feat/ccc-push`"), "{message}");
    assert!(
        message.contains("what follows its namespace holds fewer than 3 words"),
        "{message}"
    );
    assert!(
        message.contains("`feat/parse-the-config-file-before-the-merge`"),
        "{message}"
    );
    assert!(message.contains(NAME_DESCRIPTION_ESCAPE_HATCH), "{message}");
    // The sentence describes the name and never its author.
    for judgement in ["lazy", "careless", "bad", "wrong", "poor", "sloppy"] {
        assert!(!message.contains(judgement), "{judgement}: {message}");
    }
}

/// Every test's clause is its own,
/// so a person reading a refusal learns which test saw what.
#[test]
fn each_test_has_its_own_clause() {
    let mut clauses: Vec<String> = Vec::<String>::new();
    for verdict in [
        NameDescriptionVerdict::TooFewWords,
        NameDescriptionVerdict::AllUppercase,
        NameDescriptionVerdict::BareCamelIdentifier,
        NameDescriptionVerdict::ShortNamespacedTail,
        NameDescriptionVerdict::StartsWithNoWithoutMarker,
        NameDescriptionVerdict::StartsWithNotWithoutMarker,
        NameDescriptionVerdict::ShortPhraseLacksSpecificityMarker,
    ] {
        let message: String = refusal_message("a-name-the-test-refused", verdict);
        assert!(
            !clauses.contains(&message),
            "{verdict:?} repeats another test's sentence"
        );
        clauses.push(message);
    }
}

/// The spelling the sentence offers is the one the control table recognizes for this policy.
#[test]
fn the_hatch_is_the_policys_own_enforce_spelling() {
    let expected: String = format!(
        "--no-enforce-{}",
        policy_descriptor(PolicyId::NameDescription).name
    );
    assert_eq!(NAME_DESCRIPTION_ESCAPE_HATCH, expected);
}
