//! Naming any rule,
//! including ones wfwc did not create,
//! by something a person can type.

/// What:
///     `use crate::identity::{ Classification, classify, };` imports `Classification`,
///     `classify` from the sibling module `crate::identity` inside this crate.
/// Why:
///     This file needs `Classification`,
///     `classify` for its job:
///     Naming any rule,
///     including ones wfwc did not create,
///     by something a person can type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Classification, classify } from './identity';
/// ```
use crate::identity::{
    Classification,
    classify,
};
/// What:
///     `use crate::model::Rule;` imports `Rule` from the sibling module `crate::model::Rule` inside this crate.
/// Why:
///     This file needs `Rule` for its job:
///     Naming any rule,
///     including ones wfwc did not create,
///     by something a person can type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule } from './model';
/// ```
use crate::model::Rule;

/// Length of the short code given to rules that carry no wfwc id.
const SHORT_CODE_LENGTH: usize = 8;

/// The id a person types for this rule.
///
/// wfwc's own rules keep their random id.
/// Every other rule gets a code computed from all its properties,
/// which stays the same until the rule changes.
/// Two exact copies of one rule share a code,
/// and then either copy serves.
pub fn short_id(rule: &Rule) -> String {
    if let Classification::Managed(identity) = classify(rule) {
        return identity.id;
    }
    // FNV-1a. A lookup code, not a security measure, so it only has to be stable across runs.
    // Hashed as if switched on, so disabling a rule does not change the id that enables it again.
    let mut fixed = rule.clone();
    fixed.enabled = true;
    let text = serde_json::to_string(&fixed).unwrap_or_default();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut code = format!("{hash:016x}");
    code.truncate(SHORT_CODE_LENGTH);
    return code;
}

/// Whether the rule's name or program contains the text,
/// ignoring case.
pub fn mentions(
    rule: &Rule,
    needle: &str,
) -> bool {
    let lowered = needle.to_lowercase();
    return rule.name.to_lowercase().contains(&lowered)
        || rule
            .program
            .as_deref()
            .is_some_and(|p| return p.to_lowercase().contains(&lowered));
}

/// What:
///     `fn label` returns the name a person knows the rule by,
///     as an owned,
///     growable `String` (its sibling `&str` would only borrow,
///     and Windows' resolved names are new text).
///     A wfwc rule is stored as `wfwc <id> <label> <way>`,
///     and only `<label>` is returned.
/// Why:
///     `--name Web` must be found again as `Web`,
///     and listings already show the id and direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const label = (rule: Rule): string => /^wfwc \S+ (.+) \S+$/.exec(rule.name)?.[1] ?? readableName(rule.name);
/// ```
pub fn label(rule: &Rule) -> String {
    // `&rule.name` lends the stored name; Windows' `@file,-id` references come back as words.
    let full = crate::system_text::readable_name(&rule.name);
    if !rule.is_wfwc_grouped() {
        return full;
    }
    // `collect` gathers the borrowed words into a growable list.
    let words: Vec<&str> = full.split(' ').collect();
    // What: `match` on the list's shape; `name @ ..` binds every word between the id and the direction.
    // Why: a name that does not have that shape is shown unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return words.length > 3 && words[0] === 'wfwc' ? words.slice(2, -1).join(' ') : full;
    // ```
    return match words.as_slice() {
        ["wfwc", _id, name @ .., _way] if !name.is_empty() => name.join(" "),
        _ => full,
    };
}

/// Rules a person meant by `query`:
/// an id,
/// an exact name,
/// or an exact program path.
pub fn find<'a>(
    rules: &'a [Rule],
    query: &str,
) -> Vec<&'a Rule> {
    let by_id: Vec<&Rule> = rules
        .iter()
        .filter(|r| return short_id(r).eq_ignore_ascii_case(query))
        .collect();
    if !by_id.is_empty() {
        return by_id;
    }
    return rules
        .iter()
        .filter(|r| {
            return r.name.eq_ignore_ascii_case(query)
                // The part a person typed with `--name`.
                || label(r).eq_ignore_ascii_case(query)
                || r.program
                    .as_deref()
                    .is_some_and(|p| return p.eq_ignore_ascii_case(query));
        })
        .collect();
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `rule_lookup.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "rule_lookup_tests.rs"]
mod tests;
