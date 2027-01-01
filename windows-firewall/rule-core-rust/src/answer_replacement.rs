//! What:
//!     Putting a new answer into the stored rules in place of the answer already there
//!     for the same thing,
//!     and letting an active answer with an end hide the lasting one.
//! Why:
//!     A lasting answer must survive an answer that ends,
//!     so the old decision returns when the end passes,
//!     and undo needs the earlier list back exactly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function putAnswer(rules: Rule[], answer: Rule): AnswerReplacement
//! export function isHiddenByEnding(rules: Rule[], candidate: Rule,
//!   nowUnixSeconds: number, currentBootId: number): boolean
//! ```

/// What:
///     `crate::rule::{ Expiry, Rule, Target }` are the stored rule,
///     its expiry and its target cases.
/// Why:
///     Replacement and hiding compare targets and whether an expiry has an end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry, Rule, Target } from './rule.ts';
/// ```
use crate::rule::{
    Expiry,
    Rule,
    Target,
};
/// What:
///     `crate::update_following::follows_update` says whether a stored program rule follows
///     a file that moved to a new version folder.
/// Why:
///     A new answer for an updated program must replace its old answer for the older version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { followsUpdate } from './update_following.ts';
/// ```
use crate::update_following::follows_update;
/// What:
///     `serde::{ Deserialize, Serialize }` are the traits that turn `ReplacedRule` and
///     `AnswerReplacement` into stored JSON and build them back from stored JSON.
/// Why:
///     The replacement record is passed to undo as data,
///     so undo can restore the earlier stored list after the command exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `ReplacedRule` is one stored rule that `put_answer` took out,
///     with the list position it had before the call.
/// Why:
///     Undo needs the position as well as the rule to restore the earlier list exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReplacedRule = { index: number; rule: Rule };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ReplacedRule {
    /// The index the rule had in the stored list before `put_answer` ran;
    /// `usize` is the type list indexes use,
    /// where `u32` would need casting on every insert.
    pub index: usize,
    /// The rule that was removed.
    pub rule: Rule,
}

/// What:
///     `AnswerReplacement` is what `put_answer` changed:
///     where the new answer sits and every rule it took out,
///     with each rule's old position.
/// Why:
///     Undo removes the answer at `inserted_at`,
///     then puts each replaced rule back at its old index,
///     restoring the earlier list exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerReplacement = {
///   inserted_at: number;
///   replaced: ReplacedRule[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AnswerReplacement {
    /// The index of the new answer in the list after `put_answer` returned;
    /// `usize` matches list indexing,
    /// where `u32` would need casting.
    pub inserted_at: usize,
    /// Every rule `put_answer` removed,
    /// in its old list order.
    pub replaced: Vec<ReplacedRule>,
}

/// What:
///     `put_answer` adds `answer` to `rules`,
///     replacing stored rules for the same thing according to whether the new answer ends.
///     A lasting answer replaces every earlier answer for the same thing,
///     while an answer with an end replaces only earlier answers with an end
///     and stays beside the lasting one.
/// Why:
///     A lasting block must not be erased by a timed allow,
///     and the returned record lets undo restore the earlier list exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putAnswer(rules: Rule[], answer: Rule): AnswerReplacement
/// ```
pub fn put_answer(
    rules: &mut Vec<Rule>,
    answer: Rule,
) -> AnswerReplacement {
    // A lasting answer replaces every earlier answer for the same thing;
    // an answer with an end replaces only those that also end.
    let incoming_lasts: bool = !has_end(&answer.expiry);
    // Two owned lists start empty; `Vec::new()` is the constructor.
    let mut replaced: Vec<ReplacedRule> = Vec::new();
    let mut kept: Vec<Rule> = Vec::new();
    // `.enumerate()` adds each rule's list index,
    // and `drain(..)` takes every stored rule out so it can be moved into either list.
    for (index, stored_rule) in rules.drain(..).enumerate() {
        let same_thing: bool = same_target(&stored_rule.target, &answer.target);
        let replaces: bool = same_thing && (incoming_lasts || has_end(&stored_rule.expiry));
        if replaces {
            replaced.push(ReplacedRule {
                index,
                rule: stored_rule,
            });
        } else {
            kept.push(stored_rule);
        }
    }
    // The new answer goes at the end, so a later rule of the same depth cannot win over it.
    let inserted_at: usize = kept.len();
    kept.push(answer);
    // `*rules = kept` puts the rebuilt list back where the caller's list was.
    *rules = kept;
    return AnswerReplacement {
        inserted_at,
        replaced,
    };
}

/// What:
///     `active_ending_rules` collects the active rules that end by themselves once,
///     so a question about every rule of a list does not scan the whole list for each one.
/// Why:
///     A lasting rule is hidden only by an active rule with an end;
///     finding those once keeps the work linear in the list's length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function activeEndingRules(rules: Rule[], nowUnixSeconds: number, currentBootId: number): Rule[]
/// ```
pub(crate) fn active_ending_rules<'a>(
    rules: &'a [Rule],
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> Vec<&'a Rule> {
    // `Vec::new()` starts the borrowed list empty.
    let mut active: Vec<&'a Rule> = Vec::new();
    for rule in rules {
        if has_end(&rule.expiry) && rule.is_active(now_unix_seconds, current_boot_id) {
            active.push(rule);
        }
    }
    return active;
}

/// What:
///     `is_hidden_by_active_ending` says whether a lasting rule is hidden by one of the active rules with an end
///     collected once for the list.
/// Why:
///     While an answer with an end is active it decides alone for its thing,
///     so Windows gets one rule and no conflict between the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isHiddenByActiveEnding(activeEndings: Rule[], candidate: Rule): boolean
/// ```
pub(crate) fn is_hidden_by_active_ending(
    active_endings: &[&Rule],
    candidate: &Rule,
) -> bool {
    // A rule with an end is never hidden by another rule; it is the one that decides.
    if has_end(&candidate.expiry) {
        return false;
    }
    for other in active_endings {
        if same_target(&other.target, &candidate.target) {
            return true;
        }
    }
    return false;
}

/// What:
///     `has_end` says whether an expiry ends by itself,
///     from a time or at the next restart.
/// Why:
///     Replacement and hiding both depend on whether an answer is lasting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasEnd(expiry: Expiry): boolean
/// ```
fn has_end(expiry: &Expiry) -> bool {
    // `match` picks the expiry case without copying its contents.
    match expiry {
        Expiry::At {
            ..
        }
        | Expiry::UntilRestart {
            ..
        } => return true,
        Expiry::Forever => return false,
    }
}

/// What:
///     `same_target` says whether two targets are for the same thing:
///     the same program and limit,
///     including an older version the rule follows;
///     the same folder;
///     or the same port and protocol.
/// Why:
///     The action and expiry of an answer may change,
///     while a different limit,
///     folder,
///     port or protocol is a separate thing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameTarget(stored: Target, incoming: Target): boolean
/// ```
fn same_target(
    stored: &Target,
    incoming: &Target,
) -> bool {
    // `match` on the pair of targets compares their kinds and extracts only when both sides match.
    match (stored, incoming) {
        (
            Target::Program {
                path: stored_path,
                signer: stored_signer,
                limit: stored_limit,
            },
            Target::Program {
                path: incoming_path,
                signer: incoming_signer,
                limit: incoming_limit,
            },
        ) => {
            // A different limit makes it a different thing.
            if stored_limit != incoming_limit {
                return false;
            }
            // The exact same program file is the same thing whatever its signature says.
            if stored_path == incoming_path {
                return true;
            }
            // `.as_deref()` lends each stored owned signer as `Option<&str>`,
            // the borrowed form `follows_update` takes.
            let stored_company: Option<&str> = stored_signer.as_deref();
            let incoming_company: Option<&str> = incoming_signer.as_deref();
            return follows_update(stored_path, stored_company, incoming_path, incoming_company);
        }
        (
            Target::Folder {
                path: stored_path,
            },
            Target::Folder {
                path: incoming_path,
            },
        ) => {
            // A folder has no limit, so the same path is the same folder.
            return stored_path == incoming_path;
        }
        (
            Target::Port {
                port: stored_port,
                protocol: stored_protocol,
            },
            Target::Port {
                port: incoming_port,
                protocol: incoming_protocol,
            },
        ) => {
            // The same port on another protocol is a separate thing.
            return stored_port == incoming_port && stored_protocol == incoming_protocol;
        }
        // Different target kinds never describe the same thing.
        _ => return false,
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "answer_replacement_tests.rs"]
mod tests;
