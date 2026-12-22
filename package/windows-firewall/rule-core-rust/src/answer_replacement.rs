//! What:
//!     Putting a new answer into the stored rules in place of the answer already there
//!     for the same thing.
//! Why:
//!     A person changing the answer for a program,
//!     a folder or a port must replace the old one,
//!     and undo needs the replaced rules back to restore them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function putAnswer(rules: Rule[], answer: Rule): Rule[]
//! ```

/// What:
///     `crate::rule::{ Rule, Target }` are the one stored answer type and the target cases a rule covers.
/// Why:
///     The function compares a stored rule's target with the new answer's target
///     to decide whether they are for the same thing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule, Target } from './rule.ts';
/// ```
use crate::rule::{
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
///     `put_answer` adds `answer` to `rules`,
///     removing every stored rule for the same thing first and returning those removed rules.
///     `Vec<Rule>` is a growable owned list of rules,
///     where `&[Rule]` would borrow a list someone else owns and `[Rule; N]` has a fixed length.
/// Why:
///     A new answer replaces the old answer for the same target,
///     and the removed rules let undo put the old answer back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putAnswer(rules: Rule[], answer: Rule): Rule[]
/// ```
pub fn put_answer(
    rules: &mut Vec<Rule>,
    answer: Rule,
) -> Vec<Rule> {
    // Two owned lists start empty; `Vec::new()` is the constructor.
    let mut removed: Vec<Rule> = Vec::new();
    let mut kept: Vec<Rule> = Vec::new();
    // `drain(..)` takes every stored rule out of the caller's list so it can be moved
    // into either the kept list or the removed list.
    for stored_rule in rules.drain(..) {
        if same_target(&stored_rule.target, &answer.target) {
            removed.push(stored_rule);
        } else {
            kept.push(stored_rule);
        }
    }
    // The new answer goes at the end, so a later rule of the same depth cannot win over it.
    kept.push(answer);
    // `*rules = kept` puts the rebuilt list back where the caller's list was.
    *rules = kept;
    return removed;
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
