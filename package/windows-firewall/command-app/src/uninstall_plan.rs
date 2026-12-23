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
///     `wfwc_rule_core::screen::DecisionKinds` counts answers by the consequence removing each kind has.
/// Why:
///     The removal inventory and snapshot carry the counts the screens describe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecisionKinds } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::DecisionKinds;
/// What:
///     `wfwc_rule_core::{ Action, Expiry, Rule, Target }` are allow or block,
///     how long an answer lasts,
///     one stored answer and what it applies to.
/// Why:
///     Only an answer that lasts forever can stay after wfwc is gone,
///     only folder answers need the folder count,
///     and the removal screens need each answer's action and target kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Rule, Target } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Rule,
    Target,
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
///     `count_folder_answers` counts answers whose target is a folder.
/// Why:
///     The last screen warns that nobody covers new programs in a folder only when such an answer stayed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countFolderAnswers(rules: Rule[]): number
/// ```
pub fn count_folder_answers(rules: &[Rule]) -> usize {
    return rules
        .iter()
        .filter(|rule| return matches!(rule.target, Target::Folder { .. }))
        .count();
}

/// What:
///     `is_old_running_copy_name` recognizes `wfwc-uninstall-<pid>-<ms>.exe` copies left until a restart.
/// Why:
///     Repeated uninstalls on one start must not pile up copies of the running program in ProgramData.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOldRunningCopyName(name: string): boolean
/// ```
pub fn is_old_running_copy_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("wfwc-uninstall-") else {
        return false;
    };
    let Some(stem) = rest.strip_suffix(".exe") else {
        return false;
    };
    let mut parts = stem.split('-');
    let Some(pid) = parts.next() else {
        return false;
    };
    let Some(millis) = parts.next() else {
        return false;
    };
    if parts.next().is_some() {
        return false;
    }
    return !pid.is_empty()
        && !millis.is_empty()
        && pid
            .chars()
            .all(|character| return character.is_ascii_digit())
        && millis
            .chars()
            .all(|character| return character.is_ascii_digit());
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
    return answer_id_from_rule_name(name).as_deref() == Some(id);
}

/// What:
///     `answer_id_from_rule_name` returns the answer id after the `wfwc` prefix of a rule name.
/// Why:
///     Counting wfwc rules without readable state gives the decision count after a killed removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerIdFromRuleName(name: string): string | undefined
/// ```
pub fn answer_id_from_rule_name(name: &str) -> Option<String> {
    // `split_whitespace` walks the safe name tokens wfwc, id and readable words.
    let mut words = name.split_whitespace();
    let prefix: Option<&str> = words.next();
    let second: Option<&str> = words.next();
    if prefix != Some("wfwc") {
        return None;
    }
    return second.map(|id| return id.to_string());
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

/// What:
///     `kind_counts` counts answers of each kind the removal screens name.
/// Why:
///     Each present kind has its own true consequence,
///     and a missing kind gets no sentence at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kindCounts(rules: Rule[]): DecisionKinds
/// ```
pub fn kind_counts(rules: &[Rule]) -> DecisionKinds {
    // `DecisionKinds::default()` starts all four counts at zero.
    let mut kinds: DecisionKinds = DecisionKinds::default();
    for rule in rules {
        // `match` sends each target and action pair to its one kind count.
        match (rule.target.direction(), rule.action) {
            (wfwc_rule_core::Direction::Outgoing, Action::Allow) => {
                kinds.allowed_programs = kinds.allowed_programs.saturating_add(1);
            }
            (wfwc_rule_core::Direction::Outgoing, Action::Block) => {
                kinds.blocked_programs = kinds.blocked_programs.saturating_add(1);
            }
            (wfwc_rule_core::Direction::Incoming, Action::Allow) => {
                kinds.opened_ports = kinds.opened_ports.saturating_add(1);
            }
            (wfwc_rule_core::Direction::Incoming, Action::Block) => {
                kinds.blocked_ports = kinds.blocked_ports.saturating_add(1);
            }
        }
    }
    return kinds;
}
