//! What:
//! The rule the owner set for how much of one tool the cleanup keeps:
//! the two newest finished versions of the tool,
//! every version a known lock pins,
//! whatever its age or its number,
//! and every finished version the rule cannot tell is older than two of the versions it keeps.
//! Why:
//! The owner's answer of 2026-11-15 is "Only keep the newest 2 of any tool",
//! and asked whether a pinned version goes too,
//! "Newest two plus pinned",
//! at `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! lines 25 to 29.
//! The answer is the rule of every tool,
//! which is what the owner's answer of 2026-12-04 reads it as:
//! "for every other tool the two newest finished versions and every pinned one",
//! at `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! lines 8214 to 8218.
//! The `cargo` route keeps it through `plan_prune`,
//! and the version directories the `archive`,
//! `cargo-git`,
//! `go-install` and `android-sdk` routes install into keep it through
//! `the_version_directories_under_the_toolchain_root`,
//! which calls this one function over the finished copies of one tool directory.
//! A tool this repository publishes does not come here at all:
//! its own records are stricter,
//! "stale versions are deleted immediately after a new version is provisioned",
//! at `doc/decision/mpm-toolchain-adoption.md`,
//! lines 366 to 370,
//! and "No older repo-maintained tools should ever exist when newer is present",
//! at `doc/decision/file-enforcer-rust-rewrite.md`,
//! lines 261 to 267,
//! and `plan_prune` keeps its newest finished copy alone.
//! Only a version whose install finished is counted,
//! because a name an install is still writing is not a version of the tool yet:
//! counting it would let the leftover of a killed install and one install in flight take both places,
//! and plan the working copy for deletion,
//! which is the fault two controls in `prune_cargo_tests` hold.
//! A name is older than another by the version order first;
//! when that order answers Equal,
//! a name of a prefix and a whole number is ordered by its number against a name of the same prefix,
//! which places `b1399` above `b1398` and `b9829` above `b1391`.
//! A name the rule still cannot tell is older than two of the versions it keeps is kept,
//! because deleting it could delete the newer of two builds:
//! `compare_versions` calls `b1398` and `b1399` Equal,
//! which the second-pass read of `0.2.7-alpha.35` met in the machine-wide store
//! (`doc/second-pass-read-of-0.2.7-alpha.35-of-2026-12-06.md` M2),
//! and a name kept that way is what a run names in one line rather than deleting in silence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-versions-the-pass-keeps.ts
//! export const VERSION_NAMES_OF_A_TOOL_THAT_STAY = 2;
//! export function theNamesThatStay(versions: PresentVersion[], pinned?: Set<string>): TheNamesThatStay
//! ```

/// Imports the three-valued comparison result,
/// which the version order and the build-number order both answer with.
use std::cmp::Ordering;
/// Imports the sorted collection the answer is held in.
use std::collections::BTreeSet;

/// Imports one version directory found on disk,
/// with whether its install finished.
use super::the_rule_that_decides_what_goes::PresentVersion;

/// Imports the version order every newest-wins rule here uses.
use crate::version::compare_versions;

/// What:
/// How many version names of one tool stay,
/// two.
/// Why:
/// The owner's answer is "Only keep the newest 2 of any tool"
/// (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
/// lines 25 to 29).
/// The figure is a name here so the rule and the documents beside it cannot drift apart,
/// and so a control can state what it expects without a bare number.
/// Neither the size a store keeps nor any age is decided anywhere the records hold,
/// so nothing but this figure decides how many names stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const VERSION_NAMES_OF_A_TOOL_THAT_STAY = 2;
/// ```
pub(crate) const VERSION_NAMES_OF_A_TOOL_THAT_STAY: usize = 2;

/// What:
/// The names of one tool that stay,
/// and the ones among them that stay only because the order here cannot place them.
/// Why:
/// The pass removes what `names` does not hold,
/// so that set is the whole keep rule of the owner's answer of 2026-11-15 for one tool;
/// `cannot_order` is what a run says one line about,
/// because a name kept that way stays without the order saying why,
/// and a person who never learns which folders those are cannot remove them once no lock wants them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheNamesThatStay = { names: Set<string>; cannotOrder: Set<string> };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TheNamesThatStay {
    /// Every name that stays:
    /// the ones this rule's order keeps,
    /// and every name a known lock pins.
    pub(crate) names: BTreeSet<String>,
    /// The names kept only because no order here places them against another kept name,
    /// and that no known lock pins.
    pub(crate) cannot_order: BTreeSet<String>,
}

/// What:
/// The prefix and the whole number a version name ends with,
/// or `None` when it ends with no number.
/// Why:
/// `b1398` is the name of build 1398 of whatever `b` names,
/// and two such names of one prefix are ordered by those numbers;
/// a name that ends with anything else has no such number to be ordered by.
/// A name made only of digits is none of these:
/// the version order already reads it as a number,
/// so the empty prefix would add no order of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePrefixAndTheNumber(name: string): [string, string] | undefined {
///   const digits = /\d*$/.exec(name)![0];
///   if (digits.length === 0 || digits.length === name.length) return undefined;
///   return [name.slice(0, name.length - digits.length), digits];
/// }
/// ```
fn the_prefix_and_the_number(name: &str) -> Option<(&str, &str)> {
    // What: how many characters at the end of the name are ASCII digits.
    // Why: that run is the build number, and a run of none is what a name without one ends with.
    let digits_at_the_end: usize = name
        .chars()
        .rev()
        .take_while(|character| return character.is_ascii_digit())
        .count();
    // What: where in the name that run begins, from which the prefix is the text before it.
    // Why: the prefix is what two build names must share before their numbers are compared.
    let number_starts_at: usize = name.len() - digits_at_the_end;
    if digits_at_the_end == 0 || number_starts_at == 0 {
        return None;
    }
    return Some((&name[..number_starts_at], &name[number_starts_at..]));
}

/// What:
/// Whether the whole number `left` is below the whole number `right`.
/// Why:
/// A build number can be longer than any integer here holds,
/// so two texts of digits are compared as numbers without being parsed:
/// after leading zeros are dropped,
/// the text with fewer digits is the smaller number,
/// and two numbers with as many digits compare digit by digit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aWholeNumberIsBelow(left: string, right: string): boolean {
///   const a = left.replace(/^0+/, ''); const b = right.replace(/^0+/, '');
///   if (a.length !== b.length) return a.length < b.length;
///   return a < b;
/// }
/// ```
fn a_whole_number_is_below(
    left: &str,
    right: &str,
) -> bool {
    // What: the two numbers with the leading zeros that change no value dropped.
    // Why: `01398` and `1398` are one number, and comparing the texts as written would place them apart.
    let left_digits: &str = left.trim_start_matches('0');
    let right_digits: &str = right.trim_start_matches('0');
    if left_digits.len() != right_digits.len() {
        return left_digits.len() < right_digits.len();
    }
    return left_digits < right_digits;
}

/// What:
/// Whether the keep rule can tell that the version `left` is older than the version `right`.
/// Why:
/// The rule may delete a name only when it can say that name is older than two it keeps,
/// so this one answer is what every deletion of the count rests on;
/// the version order decides first,
/// and only when it answers Equal do the two build numbers decide,
/// which is the order `compare_versions` itself must not take:
/// the lock's update reads that order too,
/// and a build number is no version's precedence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRuleTellsLeftIsOlder(left: string, right: string): boolean {
///   const byVersion = compareVersions(left, right);
///   if (byVersion !== 0) return byVersion < 0;
///   const a = thePrefixAndTheNumber(left); const b = thePrefixAndTheNumber(right);
///   if (a === undefined || b === undefined) return false;
///   if (a[0] !== b[0]) return false;
///   return aWholeNumberIsBelow(a[1], b[1]);
/// }
/// ```
fn the_rule_tells_left_is_older(
    left: &str,
    right: &str,
) -> bool {
    // What: what the version order says about the two names.
    // Why: every name the version order places is decided by it, and only an Equal answer leaves room for a build number.
    let by_version: Ordering = compare_versions(left, right);
    if by_version != Ordering::Equal {
        return by_version.is_lt();
    }
    // What: the two build numbers, or one answer that there is none to compare.
    // Why: a name with no number at its end, and a pair whose prefixes differ, are two names the number cannot place.
    let numbers: Option<((&str, &str), (&str, &str))> = match (
        the_prefix_and_the_number(left),
        the_prefix_and_the_number(right),
    ) {
        (Some(left_name), Some(right_name)) => Some((left_name, right_name)),
        (Some(_), None) => None,
        (None, Some(_)) => None,
        (None, None) => None,
    };
    let ((left_prefix, left_number), (right_prefix, right_number)) = match numbers {
        Some(pair) => pair,
        None => return false,
    };
    if left_prefix != right_prefix {
        return false;
    }
    return a_whole_number_is_below(left_number, right_number);
}

/// What:
/// Whether no order here places `left` against `right`,
/// though the two names differ.
/// Why:
/// Such a pair is the state a run names in one line:
/// the rule keeps both,
/// because deleting either could delete the newer one,
/// and nothing here can say which of them a person asking for the newest would run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRuleCannotTellWhichIsNewer(left: string, right: string): boolean {
///   if (left === right) return false;
///   return !theRuleTellsLeftIsOlder(left, right) && !theRuleTellsLeftIsOlder(right, left);
/// }
/// ```
fn the_rule_cannot_tell_which_is_newer(
    left: &str,
    right: &str,
) -> bool {
    if left == right {
        return false;
    }
    return !the_rule_tells_left_is_older(left, right)
        && !the_rule_tells_left_is_older(right, left);
}

/// What:
/// The finished names of one tool that this rule keeps:
/// every name it cannot tell is older than [`VERSION_NAMES_OF_A_TOOL_THAT_STAY`] of the names it also keeps.
/// Why:
/// One deletion is what this settles,
/// and the answer does not depend on the order the file system listed the names in:
/// a name goes only when the rule can say it is older than two names that stay,
/// and those two are newer whatever order the names were read in.
/// The walk is repeated until no name qualifies,
/// because a name that qualified on two names which themselves go is older than the two that kept those
/// (the relation is transitive:
/// the version order is total,
/// and a build number decides inside one of its Equal answers),
/// so a pass that deleted on the first answer alone could delete a name whose only witnesses were deleted after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNamesTheRuleKeeps(finished: string[]): Set<string> {
///   let kept = new Set(finished);
///   for (;;) {
///     const doomed = [...kept].filter((name) => [...kept].filter((other) => theRuleTellsLeftIsOlder(name, other)).length >= VERSION_NAMES_OF_A_TOOL_THAT_STAY);
///     if (doomed.length === 0) return kept;
///     for (const name of doomed) kept.delete(name);
///   }
/// }
/// ```
fn the_names_the_rule_keeps(finished: &[&str]) -> BTreeSet<String> {
    // What: the names still under this rule's judgement, which begin as every finished name.
    // Why: the set shrinks only by names the rule can already call older than two of the rest.
    let mut kept: BTreeSet<String> = BTreeSet::new();
    for name in finished {
        kept.insert((*name).to_string());
    }
    loop {
        // What: the names this pass can tell are older than two names still under judgement.
        // Why: they are the ones a pass deletes, gathered first so the count of the names below reads the set it began with.
        let mut doomed: Vec<String> = Vec::new();
        for name in &kept {
            // What: how many of the names still under judgement this rule says are newer than this one.
            // Why: two of them is what makes this name the third newest or older, which is a name the count leaves out.
            let mut newer_names: usize = 0;
            for other in &kept {
                if the_rule_tells_left_is_older(name, other) {
                    newer_names += 1;
                }
            }
            if newer_names >= VERSION_NAMES_OF_A_TOOL_THAT_STAY {
                doomed.push(name.clone());
            }
        }
        if doomed.is_empty() {
            return kept;
        }
        for name in doomed {
            kept.remove(&name);
        }
    }
}

/// What:
/// The version names of one tool that stay:
/// the newest [`VERSION_NAMES_OF_A_TOOL_THAT_STAY`] finished ones of `versions` this rule can place,
/// every finished name it cannot tell is older than two of those,
/// and every name `pinned` holds.
/// Why:
/// The pass removes what this answer does not hold,
/// so one answer here is the whole keep rule of the owner's answer of 2026-11-15 for this route,
/// and a caller with no lock naming the tool passes `None` rather than an empty set,
/// which keeps the same names.
/// The count is over the finished versions only,
/// so no half-written name takes a place and no finished copy loses one to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theNamesThatStay(versions: PresentVersion[], pinned?: Set<string>): TheNamesThatStay {
///   const finished = versions.filter((v) => v.finished).map((v) => v.version);
///   const ordered = theNamesTheRuleKeeps(finished);
///   const names = new Set(ordered);
///   const cannotOrder = new Set([...ordered].filter((name) => [...ordered].some((other) => theRuleCannotTellWhichIsNewer(name, other))));
///   for (const name of pinned ?? []) { names.add(name); cannotOrder.delete(name); }
///   return { names, cannotOrder };
/// }
/// ```
pub(crate) fn the_names_that_stay(
    versions: &[PresentVersion],
    pinned: Option<&BTreeSet<String>>,
) -> TheNamesThatStay {
    // What: the names of the versions whose install finished.
    // Why: only a finished copy is a version of the tool, so only those can be one of the names that stay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finished = versions.filter((v) => v.finished).map((v) => v.version);
    // ```
    let mut finished: Vec<&str> = Vec::new();
    for candidate in versions {
        if !candidate.finished {
            continue;
        }
        finished.push(candidate.version.as_str());
    }
    // What: the names this rule keeps by itself, before any lock's pins are added.
    // Why: a pin keeps a name whatever the order says, so the count is decided over the finished names alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ordered = theNamesTheRuleKeeps(finished);
    // ```
    let ordered: BTreeSet<String> = the_names_the_rule_keeps(&finished);
    // What: every name that stays, which those names begin.
    // Why: a set and not a list, because every question asked of it is "does this name stay".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = new Set(ordered);
    // ```
    let mut names: BTreeSet<String> = ordered.clone();
    // What: the kept names the order cannot place against another kept name, which a run names in one line.
    // Why: a name kept that way is a folder a person can only remove by hand, and the line is the only thing that says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cannotOrder = new Set([...ordered].filter((name) => [...ordered].some((other) => theRuleCannotTellWhichIsNewer(name, other))));
    // ```
    let mut cannot_order: BTreeSet<String> = BTreeSet::new();
    for name in &ordered {
        for other in &ordered {
            if the_rule_cannot_tell_which_is_newer(name, other) {
                cannot_order.insert(name.clone());
                break;
            }
        }
    }
    // What: every version some known lock pins, which stays outside the two newest.
    // Why: the owner's answer keeps a pinned version beside the two newest ones,
    //  because a worktree that pins it may run it at any moment,
    //  and a pinned name is no name the line about an unplaceable one is about:
    //  the lock is the reason it stays, not the order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of pinned ?? []) { names.add(name); cannotOrder.delete(name); }
    // ```
    if let Some(pinned_names) = pinned {
        for name in pinned_names {
            names.insert(name.clone());
            cannot_order.remove(name);
        }
    }
    return TheNamesThatStay {
        names,
        cannot_order,
    };
}
