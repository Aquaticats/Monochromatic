//! What:
//!  The verdict one branch or worktree name gets:
//!  is it descriptive enough,
//!  and if not,
//!  which test refused it.
//!  The checks are the oxlint rule `no-low-information-symbol-description`'s (`classify.ts`),
//!  in the order that rule tries them,
//!  with the test for a repeated word left out.
//! Why:
//!  The owner's answer of 2026-12-04 is that the policy runs that classifier on a branch or a worktree name
//!  with the repeated-word test left out,
//!  and that `main` and `changeset-release/main` are exempt by name.
//!  One verdict here and one refusal sentence are the policy's whole judgement,
//!  so the two ways into a refusal name a test a person can look at.
//! Gotcha:
//!  Left out,
//!  not set aside:
//!  a name that repeats a word still meets every check below the repetition one,
//!  and `my-namespace/push-push` is refused for its short tail although repetition is what the rule would
//!  have refused it for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! judgeName({ name: 'feat/ccc-push' }); // 'shortNamespacedTail'
//! ```

use crate::running_every_check_in_order::the_built_in_policies::name_description_markers::{
    all_alphabetic_words_uppercase,
    ends_verb_like,
    has_specificity_marker,
    is_bare_camel_identifier,
};
use crate::running_every_check_in_order::the_built_in_policies::name_description_namespace::namespace_parts;
use crate::running_every_check_in_order::the_built_in_policies::name_description_thresholds::{
    MIN_DISTINCT_WORD_COUNT,
    MIN_NAMESPACED_TAIL_WORD_COUNT,
    MIN_WORD_COUNT,
    NEGATION_PREFIX_NO,
    NEGATION_PREFIX_NOT,
    SHORT_PHRASE_WORD_COUNT,
};
use crate::running_every_check_in_order::the_built_in_policies::name_description_words::{
    lower_words,
    split_description_words,
};
use std::collections::HashSet;

/// What:
///  The names the owner's answer exempts,
///  whatever the tests would say about them.
///  `&[&str]` is a borrowed,
///  read-only list of borrowed text baked into the program;
///  the sibling `Vec<String>` would own copies nothing needs.
/// Why:
///  `main` is the branch every checkout starts on and holds two words' worth of nothing to say,
///  and `changeset-release/main` is the release bot's own name for its version branch:
///  both are made by a program or by Git itself,
///  never by a person naming work.
/// Gotcha:
///  This list holds exactly the two names the owner's answer names.
///  A third name is the owner's to add,
///  and no program of this repository may be answered with one here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXEMPT_NAMES = ['main', 'changeset-release/main'] as const;
/// ```
const EXEMPT_NAMES: &[&str] = &["main", "changeset-release/main"];

/// What:
///  `pub(crate) enum NameDescriptionVerdict` is one name's verdict:
///  descriptive,
///  or the one test that refused it.
///  An `enum` is a closed set of named alternatives;
///  `#[derive(...)]` asks the compiler to generate copying (`Clone`,
///  `Copy`),
///  debug printing (`Debug`) and `==` (`Eq`,
///  `PartialEq`).
/// Why:
///  The policy asks "is this descriptive" and the refusal sentence asks "which test said no",
///  and one type answers both without a second list of names for the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NameDescriptionVerdict = 'descriptive' | 'tooFewWords' | 'allUppercase'
///   | 'bareCamelIdentifier' | 'shortNamespacedTail' | 'startsWithNoWithoutMarker'
///   | 'startsWithNotWithoutMarker' | 'shortPhraseLacksSpecificityMarker';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum NameDescriptionVerdict {
    /// A person reading the name alone can tell what the work is.
    Descriptive,
    /// Fewer than three words,
    /// or fewer than three different words.
    TooFewWords,
    /// Every word holding a letter is written in capitals.
    AllUppercase,
    /// One camel-case or Pascal-case identifier with no separators.
    BareCamelIdentifier,
    /// A namespace prefix with fewer than three words after it.
    ShortNamespacedTail,
    /// Opens with `no`,
    /// has no specificity mark,
    /// and has no namespace.
    StartsWithNoWithoutMarker,
    /// Opens with `not`,
    /// gated exactly as `no` is.
    StartsWithNotWithoutMarker,
    /// Exactly three words,
    /// no specificity mark,
    /// and no event ending.
    ShortPhraseLacksSpecificityMarker,
}

/// What:
///  `pub(crate) fn is_exempt_name({ name }) -> bool` answers whether the owner's answer exempts a name.
///  `&str` borrows the name;
///  `bool` is true or false.
/// Why:
///  The verdict asks this before any test,
///  so an exempt name is descriptive however it is written,
///  and the reason lives in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isExemptName({ name }): boolean {
///   return EXEMPT_NAMES.includes(name);
/// }
/// ```
pub(crate) fn is_exempt_name(name: &str) -> bool {
    // What: `.contains(&name)` borrows the name for the lookup;
    //       `&name` is already a borrowed `&str`, so `&name` makes the `&&str` the list holds.
    // Why:  Two names over a linear scan beats a set nothing else reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return EXEMPT_NAMES.includes(name);
    // ```
    return EXEMPT_NAMES.contains(&name);
}

/// What:
///  `pub(crate) fn judge_name({ name }) -> NameDescriptionVerdict` answers one name's verdict.
/// Why:
///  This is the policy's single reading of a name:
///  the exempt names,
///  then the rule's tests in the rule's order,
///  with the repeated-word test left out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judgeName({ name }): NameDescriptionVerdict;
/// ```
pub(crate) fn judge_name(name: &str) -> NameDescriptionVerdict {
    if is_exempt_name(name) {
        return NameDescriptionVerdict::Descriptive;
    }
    return classify_name(name);
}

/// What:
///  `pub(crate) fn classify_name(name: &str) -> NameDescriptionVerdict` is the lint rule's own judgement of a name,
///  with its repetition test left out and nothing exempt.
/// Why:
///  The agreement control holds this half to the rule's own verdicts,
///  name for name,
///  and the exemption is the policy's layer above it rather than something the rule says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyName(name: string): NameDescriptionVerdict;
/// ```
pub(crate) fn classify_name(name: &str) -> NameDescriptionVerdict {
    // What: `split_description_words({ description: name })` borrows the name and answers owned words.
    // Why:  Every test below is a fact about these words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = splitDescriptionWords({ description: name });
    // ```
    let words: Vec<String> = split_description_words(name);
    let lowered: Vec<String> = lower_words(words.as_slice());
    // What: `HashSet<&String>` is a set of borrowed words, built from the borrowed lowercase list;
    //       `.len()` is how many different words it holds.
    // Why:  A set answers "how many different words" without sorting or comparing pairs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const distinctCount = new Set(lowered).size;
    // ```
    let distinct: HashSet<&String> = lowered.iter().collect::<HashSet<&String>>();
    let namespace = namespace_parts(name);
    let marker: bool = has_specificity_marker(name, words.as_slice());
    if (words.len() < MIN_WORD_COUNT) || (distinct.len() < MIN_DISTINCT_WORD_COUNT) {
        return NameDescriptionVerdict::TooFewWords;
    }
    if all_alphabetic_words_uppercase(words.as_slice()) {
        return NameDescriptionVerdict::AllUppercase;
    }
    if is_bare_camel_identifier(name, words.as_slice()) {
        return NameDescriptionVerdict::BareCamelIdentifier;
    }
    // What: The repetition test stands here in the rule, and this policy leaves it out on purpose.
    // Why:  A word said twice is still a name a person can read (the owner's answer of 2026-12-04),
    //       and every test below still refuses a name that deserves it.
    if namespace.is_namespaced && (namespace.tail_words.len() < MIN_NAMESPACED_TAIL_WORD_COUNT) {
        return NameDescriptionVerdict::ShortNamespacedTail;
    }
    // What: `.first()` answers `Option<&String>`, the first word or nothing.
    // Why:  A name with no words has already been refused for too few words, so this is never empty here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = lowered[0];
    // ```
    let first: Option<&String> = lowered.first();
    if (!namespace.is_namespaced)
        && (first.map(String::as_str) == Some(NEGATION_PREFIX_NO))
        && (!marker)
    {
        return NameDescriptionVerdict::StartsWithNoWithoutMarker;
    }
    if (!namespace.is_namespaced)
        && (first.map(String::as_str) == Some(NEGATION_PREFIX_NOT))
        && (!marker)
    {
        return NameDescriptionVerdict::StartsWithNotWithoutMarker;
    }
    if (!namespace.is_namespaced) && (words.len() == SHORT_PHRASE_WORD_COUNT) && (!marker) {
        // What: `.get(2)` answers `Option<&String>`, the third word or nothing;
        //       `.is_some_and(|word| ...)` runs the closure only when there is one.
        // Why:  Only the last word of a three-word phrase decides whether it ends like an event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const thirdWord = words[2];
        // if (thirdWord !== undefined && !endsVerbLike({ word: thirdWord })) return 'shortPhraseLacksSpecificityMarker';
        // ```
        let ends_like_an_event: bool = match words.get(2) {
            Some(word) => ends_verb_like(word.as_str()),
            None => false,
        };
        if !ends_like_an_event {
            return NameDescriptionVerdict::ShortPhraseLacksSpecificityMarker;
        }
    }
    return NameDescriptionVerdict::Descriptive;
}

/// One name's verdict,
/// and the exemptions.
#[cfg(test)]
#[path = "name_description_verdict_tests.rs"]
mod tests;

/// The table the wrapper's classifier and the lint rule's are both held to.
#[cfg(test)]
#[path = "name_description_agreement_tests.rs"]
mod agreement_tests;
