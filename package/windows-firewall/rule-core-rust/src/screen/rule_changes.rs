//! What:
//!     Screens for changing an existing rule:
//!     what follows `c` for the person's own rule,
//!     what follows `c` for a rule that came with Windows or another program,
//!     the duration,
//!     port and audience choices.
//! Why:
//!     Every word of changing a rule lives with the one screen place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ownRuleChangeScreen(change: OwnRuleChange, now: number): Screen
//! export function otherRuleChangeScreen(change: OtherRuleChange): Screen
//! ```

/// What:
///     `crate::rule::{ Action, Direction, Expiry, Target }`
///     are the stored rule pieces and rule targets these screens describe.
/// Why:
///     Own-rule changes read a stored `Rule`,
///     while other-rule changes read a `RuleChoice`'s action and direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Expiry, Target } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Expiry,
    Target,
};
/// What:
///     `crate::screen::Screen` is the screen value these builders return:
///     its lines and the choice or port question at the end.
/// Why:
///     Own-rule and other-rule change screens each return one `Screen`
///     so the command loop reads the answer from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::Line` is one logical screen line and `Span` one text run inside it.
/// Why:
///     These change screens build lines of spans,
///     and an own-rule path stays whole in an unbreakable `Span`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line, Span } from './layout.ts';
/// ```
use crate::screen::layout::{
    Line,
    Span,
};
/// What:
///     `crate::screen::question::{ number_choice_question, port_question }`
///     build the questions these screens end with.
/// Why:
///     Choosing an option and typing a port share the question values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { numberChoiceQuestion, portQuestion } from './question.ts';
/// ```
use crate::screen::question::{
    number_choice_question,
    port_question,
};
/// What:
///     `crate::screen::rows::{ max_index_digits, numbered_prefix }` write numbered choice rows.
/// Why:
///     These screens number their options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maxIndexDigits, numberedPrefix } from './rows.ts';
/// ```
use crate::screen::rows::{
    max_index_digits,
    numbered_prefix,
};
/// What:
///     `crate::screen::rule_choices::rule_choice_description` writes what an existing rule does.
/// Why:
///     The change choice screen describes the rule from its fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleChoiceDescription } from './rule_choices.ts';
/// ```
use crate::screen::rule_choices::rule_choice_description;
/// What:
///     `crate::screen::text::{ format_remaining, sanitize_external }` speak remaining time
///     and make external names safe.
/// Why:
///     An own-rule summary shows how long it still lasts,
///     and rule names come from Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { formatRemaining, sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::{
    format_remaining,
    sanitize_external,
};
/// What:
///     `crate::screen::values` holds the change values and choice enums.
/// Why:
///     These screens take plain rule values and write every offered choice from the shared enums.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudienceChoice, ExpiryChoice, OtherRuleChange, OwnRuleChange,
///   RuleChoice } from './values.ts';
/// ```
use crate::screen::values::{
    AudienceChoice,
    ExpiryChoice,
    OtherRuleChange,
    OwnRuleChange,
    RuleChoice,
};

/// What:
///     `option_rows` lays out numbered labels like the change-choice screens show.
/// Why:
///     Every change option list uses the same left-aligned number prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionRows(labels: string[]): Line[]
/// ```
fn option_rows(labels: &[String]) -> Vec<Line> {
    // An owned list starts empty; `Vec::new()` is its constructor.
    let mut lines: Vec<Line> = Vec::new();
    let max_digits: usize = max_index_digits(labels.len());
    for (zero_based, label) in labels.iter().enumerate() {
        let prefix: String = numbered_prefix(zero_based + 1, max_digits);
        let text: String = format!("{prefix}{label}");
        lines.push(Line::plain(&text));
    }
    return lines;
}

/// What:
///     `port_of_rule` returns the port an existing rule uses,
///     if it has one.
/// Why:
///     A rule with a protocol but no port offers no `change the port` choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portOfRule(rule: RuleChoice): number | undefined
/// ```
pub(crate) fn port_of_rule(rule: &RuleChoice) -> Option<u16> {
    return rule.local_port.or(rule.remote_port);
}

/// What:
///     `opposite_action_label` writes `block it instead` for an allowed rule
///     and `allow it instead` for a blocked rule.
/// Why:
///     Both own-rule and other-rule change screens offer the opposite action first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oppositeActionLabel(action: Action): string
/// ```
fn opposite_action_label(action: Action) -> String {
    if action == Action::Allow {
        return "block it instead".to_string();
    }
    return "allow it instead".to_string();
}

/// What:
///     `own_duration_text` writes how long one of the person's own rules lasts.
/// Why:
///     The change-own-rule screen shows the current duration before offering a new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownDurationText(expiry: Expiry, now: number): string
/// ```
fn own_duration_text(
    expiry: &Expiry,
    now_unix_seconds: i64,
) -> String {
    // `match` picks each expiry shape without moving the rule.
    match expiry {
        Expiry::At {
            unix_seconds,
        } => {
            return format_remaining(unix_seconds.saturating_sub(now_unix_seconds));
        }
        Expiry::UntilRestart {
            ..
        } => {
            return "until the PC restarts".to_string();
        }
        Expiry::Forever => {
            return "until you change it".to_string();
        }
    }
}

/// What:
///     `own_rule_summary_line` writes the action,
///     full target and duration of one of the person's own rules.
/// Why:
///     The change-own-rule screen starts by naming the rule the person chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownRuleSummaryLine(change: OwnRuleChange, now: number): Line
/// ```
fn own_rule_summary_line(
    change: &OwnRuleChange,
    now_unix_seconds: i64,
) -> Line {
    let action_word: &str = if change.rule.action == Action::Allow {
        "Allowed"
    } else {
        "Blocked"
    };
    let duration: String = own_duration_text(&change.rule.expiry, now_unix_seconds);
    // `match` picks the target kind and keeps program and folder paths whole spans.
    match &change.rule.target {
        Target::Program {
            path,
            ..
        }
        | Target::Folder {
            path,
        } => {
            let lead: String = format!("  {action_word}: ");
            let tail: String = format!(", {duration}");
            let spans: Vec<Span> = Vec::from([
                Span::plain(&lead),
                Span::unbreakable(path.as_str()),
                Span::plain(&tail),
            ]);
            return Line::new(spans);
        }
        Target::Port {
            port,
            ..
        } => {
            let text: String =
                format!("  {action_word}: port {port}, your home network, {duration}");
            return Line::plain(&text);
        }
    }
}

/// What:
///     `own_rule_change_screen` shows one of the person's own rules and asks what to change.
/// Why:
///     After `c` on the person's own rule,
///     the screen offers allowing or blocking it instead and changing how long it lasts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownRuleChangeScreen(change: OwnRuleChange, now: number): Screen
/// ```
pub fn own_rule_change_screen(
    change: &OwnRuleChange,
    now_unix_seconds: i64,
) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    lines.push(own_rule_summary_line(change, now_unix_seconds));
    lines.push(Line::empty());
    let labels: Vec<String> = Vec::from([
        opposite_action_label(change.rule.action),
        "change how long it lasts".to_string(),
    ]);
    for row in option_rows(&labels) {
        lines.push(row);
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(number_choice_question(labels.len())));
}

/// What:
///     `expiry_choice_label` writes one duration option as the accepted screens show it.
/// Why:
///     The duration choice screen and its line numbers share this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expiryChoiceLabel(choice: ExpiryChoice): string
/// ```
fn expiry_choice_label(choice: ExpiryChoice) -> &'static str {
    // `match` maps every duration variant to its exact words.
    match choice {
        ExpiryChoice::FiveMinutes => return "5 minutes",
        ExpiryChoice::OneHour => return "1 hour",
        ExpiryChoice::TwelveHours => return "12 hours",
        ExpiryChoice::UntilRestart => return "until the PC restarts",
        ExpiryChoice::Forever => return "until you change it",
    }
}

/// What:
///     `change_expiry_screen` lists the durations a person can choose for a rule.
/// Why:
///     Changing how long an answer lasts picks one of these fixed durations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeExpiryScreen(): Screen
/// ```
pub fn change_expiry_screen() -> Screen {
    let mut labels: Vec<String> = Vec::new();
    for choice in ExpiryChoice::ALL {
        // `*choice` reads the copied enum value out of the shared slice entry.
        let label: &'static str = expiry_choice_label(*choice);
        labels.push(label.to_string());
    }
    let mut lines: Vec<Line> = Vec::new();
    for row in option_rows(&labels) {
        lines.push(row);
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(number_choice_question(labels.len())));
}

/// What:
///     `other_rule_summary_text` writes one existing rule's name and what it does.
/// Why:
///     A rule that came with Windows or another program is shown by its name and its effect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleSummaryText(change: OtherRuleChange): string
/// ```
fn other_rule_summary_text(change: &OtherRuleChange) -> String {
    let name: String = sanitize_external(&change.name);
    let description: String = rule_choice_description(&change.rule);
    let port_clause: String = match port_of_rule(&change.rule) {
        Some(port) => format!(" on port {port}"),
        None => String::new(),
    };
    // A saved rule without a usable Windows name is shown by what it does alone.
    if name.trim().is_empty() {
        return format!("{description}{port_clause}.");
    }
    return format!("\"{name}\" {description}{port_clause}.");
}

/// What:
///     `other_rule_change_screen` shows one rule that came with Windows or another program
///     and asks what to change.
/// Why:
///     After `c`,
///     the screen offers the opposite action,
///     a new port when the rule has one,
///     and a new audience.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function otherRuleChangeScreen(change: OtherRuleChange): Screen
/// ```
pub fn other_rule_change_screen(change: &OtherRuleChange) -> Screen {
    let mut lines: Vec<Line> = Vec::new();
    let summary: String = format!("  {}", other_rule_summary_text(change));
    lines.push(Line::plain(&summary));
    lines.push(Line::empty());
    let mut labels: Vec<String> = Vec::new();
    labels.push(opposite_action_label(change.rule.action));
    if port_of_rule(&change.rule).is_some() {
        labels.push("change the port".to_string());
    }
    labels.push("change who it is for".to_string());
    for row in option_rows(&labels) {
        lines.push(row);
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(number_choice_question(labels.len())));
}

/// What:
///     `change_port_screen` asks the person to type a new port or leave.
/// Why:
///     Changing a rule's port takes any valid port number,
///     not a listed choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changePortScreen(): Screen
/// ```
pub fn change_port_screen() -> Screen {
    let lines: Vec<Line> = Vec::new();
    return Screen::new(lines, Some(port_question()));
}

/// What:
///     `audience_choice_label` writes one audience option as the accepted screen shows it.
/// Why:
///     The audience choice screen and its line numbers share this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function audienceChoiceLabel(choice: AudienceChoice): string
/// ```
fn audience_choice_label(choice: AudienceChoice) -> &'static str {
    // `match` maps every audience variant to its exact words.
    match choice {
        AudienceChoice::HomeNetwork => return "people on your home network",
        AudienceChoice::AnyPrivateNetwork => return "people on any private network",
        AudienceChoice::Everyone => return "everyone",
    }
}

/// What:
///     `change_audience_screen` lists the audiences a rule can be limited to.
/// Why:
///     Changing who a rule is for picks one of these fixed audiences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeAudienceScreen(): Screen
/// ```
pub fn change_audience_screen() -> Screen {
    let mut labels: Vec<String> = Vec::new();
    for choice in AudienceChoice::ALL {
        let label: &'static str = audience_choice_label(*choice);
        labels.push(label.to_string());
    }
    let mut lines: Vec<Line> = Vec::new();
    for row in option_rows(&labels) {
        lines.push(row);
    }
    lines.push(Line::empty());
    return Screen::new(lines, Some(number_choice_question(labels.len())));
}
