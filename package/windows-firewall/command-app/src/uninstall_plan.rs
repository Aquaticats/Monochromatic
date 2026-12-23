//! What:
//!     Pure decisions for removing wfwc:
//!     which stored answers last forever,
//!     which end by themselves,
//!     which Windows rules belong to an ending answer,
//!     and which rules are wfwc's own.
//! Why:
//!     These choices are tested on Linux while the Windows host only does the calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function lastingAnswers(rules: Rule[]): Rule[]
//! export function endingAnswers(rules: Rule[]): Rule[]
//! export function ruleNameBelongsToId(name: string, id: string): boolean
//! ```

/// What:
///     `wfwc_rule_core::{ Expiry, Rule }` are the stored answers and their lifetime.
/// Why:
///     Only an answer that lasts forever can stay after wfwc is gone.
use wfwc_rule_core::{
    Expiry,
    Rule,
};

/// What:
///     `AnswersToKeep` is the split of stored answers that removal works from.
/// Why:
///     Keeping answers means keeping lasting ones and always removing those that end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswersToKeep = { lasting: Rule[]; ending: Rule[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AnswersToKeep {
    /// Answers that last until the person changes them.
    pub lasting: Vec<Rule>,
    /// Answers that end at a time or at the next restart and always go.
    pub ending: Vec<Rule>,
}

/// What:
///     `split_answers` divides stored answers into lasting and ending ones.
/// Why:
///     Removal always removes ending answers because nothing would end them later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitAnswers(rules: Rule[]): AnswersToKeep
/// ```
pub fn split_answers(rules: &[Rule]) -> AnswersToKeep {
    // `Vec::new()` starts both lists empty.
    let mut lasting: Vec<Rule> = Vec::new();
    let mut ending: Vec<Rule> = Vec::new();
    for rule in rules {
        if matches!(rule.expiry, Expiry::Forever) {
            lasting.push(rule.clone());
        } else {
            ending.push(rule.clone());
        }
    }
    return AnswersToKeep {
        lasting,
        ending,
    };
}

/// What:
///     `rule_name_belongs_to_id` says whether a Windows rule name starts with `wfwc <id>`.
/// Why:
///     Every Windows rule of one answer carries the answer id after the wfwc prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleNameBelongsToId(name: string, id: string): boolean
/// ```
pub fn rule_name_belongs_to_id(
    name: &str,
    id: &str,
) -> bool {
    // `split_whitespace` walks the safe name tokens wfwc, id and readable words.
    let mut words = name.split_whitespace();
    let prefix: Option<&str> = words.next();
    let second: Option<&str> = words.next();
    if prefix != Some("wfwc") {
        return false;
    }
    return second == Some(id);
}

/// What:
///     `rule_is_wfwc_own` says whether a rule's group tag says wfwc made it.
/// Why:
///     Deleted decisions remove only rules wfwc made and never a rule of another program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleIsWfwcOwn(grouping: string): boolean { return grouping === 'wfwc'; }
/// ```
pub fn rule_is_wfwc_own(grouping: &str) -> bool {
    return grouping == "wfwc";
}

/// What:
///     `rule_belongs_to_ending_answer` says whether one Windows rule belongs to an answer that ends.
/// Why:
///     Keeping decisions must delete rules of ending answers while leaving lasting ones alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleBelongsToEndingAnswer(grouping: string, name: string, ending: Rule[]): boolean
/// ```
pub fn rule_belongs_to_ending_answer(
    grouping: &str,
    name: &str,
    ending: &[Rule],
) -> bool {
    if !rule_is_wfwc_own(grouping) {
        return false;
    }
    return ending
        .iter()
        .any(|answer| return rule_name_belongs_to_id(name, answer.id.as_str()));
}

/// What:
///     `rule_is_unknown_wfwc` says whether one wfwc rule matches no stored answer.
/// Why:
///     An older or half set-up wfwc can own rules no stored answer explains,
///     and removal says what stays instead of deleting without an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleIsUnknownWfwc(grouping: string, name: string, answers: Rule[]): boolean
/// ```
pub fn rule_is_unknown_wfwc(
    grouping: &str,
    name: &str,
    answers: &[Rule],
) -> bool {
    if !rule_is_wfwc_own(grouping) {
        return false;
    }
    let known: bool = answers
        .iter()
        .any(|answer| return rule_name_belongs_to_id(name, answer.id.as_str()));
    return !known;
}
