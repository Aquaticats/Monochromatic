//! What:
//!     Screens for the question before changing an existing rule
//!     and the refusal for a rule set by whoever manages this PC.
//! Why:
//!     Every change to an existing window or program rule is confirmed in words;
//!     a managed rule is refused with its name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ruleChangeConfirmationScreen(change: RuleChangeConfirmation): Screen
//! export function managedRuleScreen(ruleName: string): Screen
//! ```

/// What:
///     `crate::rule::{ Action, Direction, Networks }` are the stored rule pieces these sentences read.
/// Why:
///     The confirmation compares the old and new action,
///     direction,
///     networks and port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Direction,
    Networks,
};
/// What:
///     `crate::screen::Screen` is the screen value these builders return:
///     its lines and at most one question.
/// Why:
///     The change confirmation and the managed-rule refusal each return one `Screen`
///     with the question only on the confirmation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::Line` is one logical screen line built from spans.
/// Why:
///     The confirmation and the refusal each build their sentences as `Line` values
///     before the `Screen` wraps them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line } from './layout.ts';
/// ```
use crate::screen::layout::Line;
/// What:
///     `crate::screen::question::confirmation_question` builds the `y` or Enter question
///     with the shared confirmation meanings.
/// Why:
///     A rule change asks before changing anything,
///     and its question uses the same `y` and Enter meanings as every other change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { confirmationQuestion } from './question.ts';
/// ```
use crate::screen::question::confirmation_question;
/// What:
///     `crate::screen::rows::program_file_name` names a program in a confirmation sentence.
/// Why:
///     An outgoing rule change names the program file it covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programFileName } from './rows.ts';
/// ```
use crate::screen::rows::program_file_name;
/// What:
///     `crate::screen::rule_changes::port_of_rule` reads the port an existing rule uses.
/// Why:
///     The confirmation names the port only when the rule has one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { portOfRule } from './rule_changes.ts';
/// ```
use crate::screen::rule_changes::port_of_rule;
/// What:
///     `crate::screen::rule_choices::network_phrase` names the networks an old rule covered.
/// Why:
///     The `Until now` sentence speaks of the networks the rule used to cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { networkPhrase } from './rule_choices.ts';
/// ```
use crate::screen::rule_choices::network_phrase;
/// What:
///     `crate::screen::text::sanitize_external` makes external rule names safe.
/// Why:
///     Rule names come from Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::sanitize_external;
/// What:
///     `crate::screen::values::{ RuleChangeConfirmation, RuleChoice }` hold the change values.
/// Why:
///     The confirmation takes the old and new rule values and the name Windows shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleChangeConfirmation, RuleChoice } from './values.ts';
/// ```
use crate::screen::values::{
    RuleChangeConfirmation,
    RuleChoice,
};

/// What:
///     `future_audience_phrase` names who an incoming rule will let in or keep out after a change.
/// Why:
///     The confirmation sentence speaks of people,
///     while an existing rule description speaks of networks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function futureAudiencePhrase(rule: RuleChoice): string
/// ```
fn future_audience_phrase(rule: &RuleChoice) -> String {
    // `&rule.networks` borrows the network flags read-only without copying them.
    let networks: &Networks = &rule.networks;
    if networks.private && !networks.public && !networks.domain {
        // What: `.as_deref()` lends `Option<String>` as `Option<&str>`;
        //       `match` reads the optional address and compares it without regard to case.
        // Why: A private rule for `LocalSubnet` means the person's own home network.
        let home: bool = match rule.address.as_deref() {
            Some(address) => address.eq_ignore_ascii_case("LocalSubnet"),
            None => false,
        };
        if home {
            return "people on your home network".to_string();
        }
        return "people on any private network".to_string();
    }
    if networks.public && !networks.private && !networks.domain {
        return "people on any public network".to_string();
    }
    if networks.domain && networks.private && networks.public {
        return "everyone".to_string();
    }
    let phrase: String = network_phrase(networks);
    return format!("people on {phrase}");
}

/// What:
///     `port_clause_for_new_rule` writes the port part of a future rule sentence.
/// Why:
///     A rule with a port says `on port N`;
///     a rule with a protocol but no port has no port clause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portClauseForNewRule(rule: RuleChoice): string
/// ```
fn port_clause_for_new_rule(rule: &RuleChoice) -> String {
    // What: `match` on the optional port picks the present port text or the absent empty text.
    // Why: A rule with a protocol but no port has no port clause.
    return match port_of_rule(rule) {
        Some(port) => format!(" on port {port}"),
        None => String::new(),
    };
}

/// What:
///     `future_rule_phrase` writes what a rule will do after a change.
/// Why:
///     The confirmation sentence names the new action,
///     audience or program and port before asking `y`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function futureRulePhrase(rule: RuleChoice): string
/// ```
fn future_rule_phrase(rule: &RuleChoice) -> String {
    let port_clause: String = port_clause_for_new_rule(rule);
    // `match` handles incoming and outgoing rules separately.
    match rule.direction {
        Direction::Incoming => {
            let verb: &str = if rule.action == Action::Allow {
                "will let in"
            } else {
                "will keep out"
            };
            let audience: String = future_audience_phrase(rule);
            return format!("{verb} {audience}{port_clause}");
        }
        Direction::Outgoing => {
            let name: String = match &rule.program_path {
                Some(path) => program_file_name(path),
                None => "a program".to_string(),
            };
            if rule.action == Action::Allow {
                return format!("will let {name} use the internet{port_clause}");
            }
            return format!("will keep {name} off the internet{port_clause}");
        }
    }
}

/// What:
///     `past_port_clause` writes the old port only when the change moved it.
/// Why:
///     The `Until now` sentence names what changed,
///     and the accepted screen omits a port that stays the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pastPortClause(old: RuleChoice, next: RuleChoice): string
/// ```
fn past_port_clause(
    old: &RuleChoice,
    next: &RuleChoice,
) -> String {
    let old_port: Option<u16> = port_of_rule(old);
    let new_port: Option<u16> = port_of_rule(next);
    match old_port {
        Some(port) => {
            // `Option` values compare by `==` too; equal ports add no clause.
            if old_port != new_port {
                return format!(" on port {port}");
            }
            return String::new();
        }
        None => return String::new(),
    }
}

/// What:
///     `past_rule_phrase` writes what a rule did before a change.
/// Why:
///     The `Until now` line lets the person compare the old answer with the new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pastRulePhrase(old: RuleChoice, next: RuleChoice): string
/// ```
fn past_rule_phrase(
    old: &RuleChoice,
    next: &RuleChoice,
) -> String {
    let port_clause: String = past_port_clause(old, next);
    // `match` handles incoming and outgoing rules separately.
    match old.direction {
        Direction::Incoming => {
            let verb: &str = if old.action == Action::Allow {
                "let in"
            } else {
                "kept out"
            };
            let audience: String = network_phrase(&old.networks);
            return format!("{verb} {audience}{port_clause}");
        }
        Direction::Outgoing => {
            let name: String = match &old.program_path {
                Some(path) => program_file_name(path),
                None => "a program".to_string(),
            };
            if old.action == Action::Allow {
                return format!("let {name} use the internet{port_clause}");
            }
            return format!("kept {name} off the internet{port_clause}");
        }
    }
}

/// What:
///     `rule_change_confirmation_screen` says what a rule will do after a change
///     and what it did until now,
///     then asks `y`.
/// Why:
///     Every change to an existing window or program rule is confirmed before Windows changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleChangeConfirmationScreen(change: RuleChangeConfirmation): Screen
/// ```
pub fn rule_change_confirmation_screen(change: &RuleChangeConfirmation) -> Screen {
    // What: `Vec::new()` starts an empty owned list of `Line`.
    // Why: The confirmation pushes the future sentence, the past sentence and a blank line.
    let mut lines: Vec<Line> = Vec::new();
    let name: String = sanitize_external(&change.name);
    let future: String = future_rule_phrase(&change.new);
    lines.push(Line::plain(&format!("  \"{name}\" {future}.")));
    let past: String = past_rule_phrase(&change.old, &change.new);
    lines.push(Line::plain(&format!("  Until now it {past}.")));
    lines.push(Line::empty());
    return Screen::new(lines, Some(confirmation_question()));
}

/// What:
///     `managed_rule_screen` says a rule set by whoever manages the PC cannot be changed here.
/// Why:
///     A policy-managed rule is refused with its name and nothing is changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function managedRuleScreen(ruleName: string): Screen
/// ```
pub fn managed_rule_screen(rule_name: &str) -> Screen {
    let name: String = sanitize_external(rule_name);
    let first: String =
        format!("  \"{name}\" was set by whoever manages this PC, so it cannot be changed here.");
    let lines: Vec<Line> = Vec::from([Line::plain(&first), Line::plain("  Nothing was changed.")]);
    return Screen::new(lines, None);
}
