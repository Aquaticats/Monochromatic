//! What:
//!     The kinds of decisions a removal counts and the sentences saying what removing each kind does.
//! Why:
//!     A removal screen names only the kinds of decisions that exist,
//!     and whether an effect follows depends on Windows' own default for outgoing traffic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type DecisionKinds = { allowed_programs: number; blocked_programs: number; opened_ports: number; blocked_ports: number };
//! export function deletingEffectLines(kinds: DecisionKinds, outboundBlocked: boolean): string[]
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` turn the decision counts into JSON for the removal snapshot and summary.
/// Why:
///     The raised removal part reports counts as data and a retry reads the same saved counts.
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
///     `DecisionKinds` counts the person's decisions by what each one changes:
///     allowed programs and folders,
///     blocked programs and folders,
///     opened ports,
///     and blocked ports.
///     Its sibling is one bare total,
///     which cannot say which effects deleting them has.
/// Why:
///     Each kind has its own true consequence when it is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DecisionKinds = { allowed_programs: number; blocked_programs: number; opened_ports: number; blocked_ports: number };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DecisionKinds {
    /// How many lasting decisions allow a program or folder.
    #[serde(default)]
    pub allowed_programs: usize,
    /// How many lasting decisions block a program or folder.
    #[serde(default)]
    pub blocked_programs: usize,
    /// How many lasting decisions open a port to visitors.
    #[serde(default)]
    pub opened_ports: usize,
    /// How many lasting decisions block a port from visitors.
    #[serde(default)]
    pub blocked_ports: usize,
}

/// The counting operations of the decision kinds.
impl DecisionKinds {
    /// What:
    ///     `total` returns the sum of every kind count.
    /// Why:
    ///     A zero total means no sentence about any kind is shown.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// total(): number { return this.allowed_programs + this.blocked_programs + this.opened_ports + this.blocked_ports; }
    /// ```
    pub fn total(&self) -> usize {
        // `saturating_add` keeps the sum from wrapping when counts are huge.
        return self
            .allowed_programs
            .saturating_add(self.blocked_programs)
            .saturating_add(self.opened_ports)
            .saturating_add(self.blocked_ports);
    }
}

/// What:
///     `lasting_kinds` subtracts the ending decisions from all decisions of each kind.
/// Why:
///     A question says what deleting lasting decisions does separately from what happens to ending ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastingKinds(all: DecisionKinds, ending: DecisionKinds): DecisionKinds
/// ```
pub(crate) fn lasting_kinds(
    all: &DecisionKinds,
    ending: &DecisionKinds,
) -> DecisionKinds {
    return DecisionKinds {
        // `saturating_sub` never goes below zero when the two counts disagree.
        allowed_programs: all.allowed_programs.saturating_sub(ending.allowed_programs),
        blocked_programs: all.blocked_programs.saturating_sub(ending.blocked_programs),
        opened_ports: all.opened_ports.saturating_sub(ending.opened_ports),
        blocked_ports: all.blocked_ports.saturating_sub(ending.blocked_ports),
    };
}

/// What:
///     `programs_phrase` names one or many programs of one decision kind.
/// Why:
///     A sentence about one allowed or blocked program must not say "programs".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programsPhrase(count: number, action: 'allowed' | 'blocked'): string
/// ```
fn programs_phrase(
    count: usize,
    action: &str,
) -> String {
    if count == 1 {
        // `format!` builds the singular phrase in owned text.
        return format!("the program you {action}");
    }
    return format!("the programs you {action}");
}

/// What:
///     `ports_phrase` names one or many ports of one decision kind.
/// Why:
///     A sentence about one opened or blocked port must not say "ports".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portsPhrase(count: number, action: 'opened' | 'blocked'): string
/// ```
fn ports_phrase(
    count: usize,
    action: &str,
) -> String {
    if count == 1 {
        return format!("the port you {action}");
    }
    return format!("the ports you {action}");
}

/// What:
///     `deleting_effect_lines` states what deleting each present lasting kind does.
/// Why:
///     The question and the confirmation after `d` must say only effects that are so for this PC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deletingEffectLines(kinds: DecisionKinds, outboundBlocked: boolean): string[]
/// ```
pub(crate) fn deleting_effect_lines(
    kinds: &DecisionKinds,
    outbound_blocked: bool,
) -> Vec<String> {
    // `Vec::new()` starts the list of effect sentences empty.
    let mut lines: Vec<String> = Vec::new();
    if kinds.allowed_programs > 0 && outbound_blocked {
        let subject: String = programs_phrase(kinds.allowed_programs, "allowed");
        lines.push(format!(
            "Windows stops every program here that nobody allowed, so deleting cuts off {subject}."
        ));
    }
    if kinds.opened_ports > 0 {
        let subject: String = ports_phrase(kinds.opened_ports, "opened");
        lines.push(format!("Deleting closes {subject}."));
    }
    if kinds.blocked_programs > 0 && !outbound_blocked {
        let subject: String = programs_phrase(kinds.blocked_programs, "blocked");
        lines.push(format!(
            "Windows lets every program here go out unless something blocks it, so deleting lets {subject} use the internet again."
        ));
    }
    if kinds.blocked_ports > 0 {
        lines.push(String::from(
            "Deleting removes the rules that kept visitors out on the ports you blocked.",
        ));
    }
    return lines;
}

/// What:
///     `ending_effect_lines` states what happens when decisions that end by themselves go.
/// Why:
///     Those decisions go in any case,
///     so the question,
///     confirmation and end screen must say what their going does only for kinds present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endingEffectLines(kinds: DecisionKinds, outboundBlocked: boolean): string[]
/// ```
pub(crate) fn ending_effect_lines(
    kinds: &DecisionKinds,
    outbound_blocked: bool,
) -> Vec<String> {
    // `Vec::new()` starts the list of sentences about ending decisions empty.
    let mut lines: Vec<String> = Vec::new();
    // The opening phrase depends on whether one decision or several end.
    let opening: &str = if kinds.total() == 1 {
        "When it goes, "
    } else {
        "When they go, "
    };
    if kinds.allowed_programs > 0 && outbound_blocked {
        let subject: String = programs_phrase(kinds.allowed_programs, "allowed for a while");
        let verb: &str = if kinds.allowed_programs == 1 {
            "is"
        } else {
            "are"
        };
        lines.push(format!(
            "{opening}{subject} {verb} cut off, because Windows stops every program here that nobody allowed."
        ));
    }
    if kinds.opened_ports > 0 {
        let subject: String = ports_phrase(kinds.opened_ports, "opened for a while");
        let verb: &str = if kinds.opened_ports == 1 { "is" } else { "are" };
        lines.push(format!("{opening}{subject} {verb} closed."));
    }
    if kinds.blocked_programs > 0 && !outbound_blocked {
        let subject: String = programs_phrase(kinds.blocked_programs, "blocked for a while");
        lines.push(format!(
            "{opening}{subject} can use the internet again, because Windows lets every program here go out unless something blocks it."
        ));
    }
    if kinds.blocked_ports > 0 {
        let subject: String = ports_phrase(kinds.blocked_ports, "blocked for a while");
        let rule_word: &str = if kinds.blocked_ports == 1 {
            "the rule that kept visitors out on"
        } else {
            "the rules that kept visitors out on"
        };
        let verb: &str = if kinds.blocked_ports == 1 {
            "is"
        } else {
            "are"
        };
        lines.push(format!("{opening}{rule_word} {subject} {verb} gone."));
    }
    return lines;
}

/// What:
///     `removed_effect_lines` states what removing each present kind has done.
///     `ended_by_itself` says that these decisions had an end of their own.
/// Why:
///     The end screen reports the outcome after removal,
///     without the word "deleting" when the person kept other decisions,
///     and tells a program allowed for a while from one that stays allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removedEffectLines(kinds: DecisionKinds, outboundBlocked: boolean, endedByItself: boolean): string[]
/// ```
pub(crate) fn removed_effect_lines(
    kinds: &DecisionKinds,
    outbound_blocked: bool,
    ended_by_itself: bool,
) -> Vec<String> {
    let for_a_while: &str = if ended_by_itself { " for a while" } else { "" };
    // `Vec::new()` starts the list of outcome sentences empty.
    let mut lines: Vec<String> = Vec::new();
    if kinds.allowed_programs > 0 && outbound_blocked {
        let subject: String =
            programs_phrase(kinds.allowed_programs, &format!("allowed{for_a_while}"));
        let verb: &str = if kinds.allowed_programs == 1 {
            "is"
        } else {
            "are"
        };
        lines.push(format!(
            "{} {verb} cut off, because Windows stops every program here that nobody allowed.",
            capitalize_first(subject.as_str())
        ));
    }
    if kinds.opened_ports > 0 {
        let subject: String = ports_phrase(kinds.opened_ports, &format!("opened{for_a_while}"));
        let verb: &str = if kinds.opened_ports == 1 { "is" } else { "are" };
        lines.push(format!(
            "{} {verb} closed.",
            capitalize_first(subject.as_str())
        ));
    }
    if kinds.blocked_programs > 0 && !outbound_blocked {
        let subject: String =
            programs_phrase(kinds.blocked_programs, &format!("blocked{for_a_while}"));
        lines.push(format!(
            "{} can use the internet again, because Windows lets every program here go out unless something blocks it.",
            capitalize_first(subject.as_str())
        ));
    }
    if kinds.blocked_ports > 0 {
        let subject: String = ports_phrase(kinds.blocked_ports, &format!("blocked{for_a_while}"));
        let rule_word: &str = if kinds.blocked_ports == 1 {
            "The rule that kept visitors out on"
        } else {
            "The rules that kept visitors out on"
        };
        let verb: &str = if kinds.blocked_ports == 1 {
            "is"
        } else {
            "are"
        };
        lines.push(format!("{rule_word} {subject} {verb} gone."));
    }
    return lines;
}

/// What:
///     `capitalize_first` capitalizes the first character of a phrase used at a sentence start.
/// Why:
///     The removed sentences start with a phrase built for the middle of a sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function capitalizeFirst(text: string): string { return text.charAt(0).toUpperCase() + text.slice(1); }
/// ```
fn capitalize_first(text: &str) -> String {
    let mut characters = text.chars();
    // `Some(first)` runs when the text is not empty; an empty phrase stays empty.
    let Some(first) = characters.next() else {
        return String::new();
    };
    // `String::new()` starts the capitalized phrase empty before its first character.
    let mut result: String = String::new();
    result.extend(first.to_uppercase());
    result.push_str(characters.as_str());
    return result;
}
