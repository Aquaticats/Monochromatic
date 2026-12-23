//! What:
//!     Describing and laying out one existing firewall rule choice.
//! Why:
//!     Two rules with one name are told apart by their description and port before either changes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function ruleChoiceRows(choices: RuleChoice[]): Line[]
//! ```

/// What:
///     `crate::left_alone::LeftAloneReason` names why an older rule or folder stayed untouched
///     after take-over.
/// Why:
///     A rule choice row shows the reason under its row when the rule was left alone,
///     so the option carries the plain reason kind alongside the choice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LeftAloneReason } from '../left_alone.ts';
/// ```
use crate::left_alone::LeftAloneReason;
/// What:
///     `crate::rule::{ Action, Direction, Networks, Target }` are the rule's action,
///     direction,
///     network profiles and target kind.
/// Why:
///     The choice description names the action,
///     direction and networks,
///     and the target text picks a program,
///     folder or port from `Target`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks, Target } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Direction,
    Networks,
    Target,
};
/// What:
///     `crate::screen::layout::Line` is one logical screen line and `Span` one text run inside it.
/// Why:
///     Each choice becomes one aligned `Line` built by pushing its prefix,
///     description and detail `Span`s.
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
///     `crate::screen::rows` helpers:
///     `max_index_digits` and `numbered_prefix` number rows,
///     `program_file_name` names a program file and `sanitized_path` escapes a full path.
/// Why:
///     Rule choices and rule rows share the same numbered prefix,
///     program file name and safe path as the stopped list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maxIndexDigits, numberedPrefix, programFileName, sanitizedPath } from './rows.ts';
/// ```
use crate::screen::rows::{
    max_index_digits,
    numbered_prefix,
    program_file_name,
    sanitized_path,
};
/// What:
///     `crate::screen::text::display_width` counts terminal columns,
///     counting wide characters as two and ignoring colour codes.
/// Why:
///     Choice rows align their detail column and padding by displayed width,
///     not by the number of bytes or characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { displayWidth } from './text.ts';
/// ```
use crate::screen::text::display_width;
/// What:
///     `crate::screen::values::RuleChoice` is one existing rule choice value.
/// Why:
///     Choice rows describe action,
///     direction,
///     networks,
///     port and program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleChoice } from './values.ts';
/// ```
use crate::screen::values::RuleChoice;
/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     A rule choice's program path is held as this path type and shown through `sanitized_path`
///     with control characters escaped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// The spaces between the widest rule-choice description and its port detail.
const CHOICE_DESCRIPTION_GAP: usize = 6;

/// What:
///     `network_phrase` names the Windows networks a rule covers in words a person knows.
/// Why:
///     The rule choice screen says `your home network` or `any public network` from the network flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function networkPhrase(networks: Networks): string
/// ```
pub(crate) fn network_phrase(networks: &Networks) -> String {
    // What: `!` negates the flag and `.to_string()` copies the borrowed literal into owned text.
    // Why: Every network combination gets one spoken phrase for the description column.
    if networks.public && !networks.private && !networks.domain {
        return "any public network".to_string();
    }
    if networks.private && !networks.public && !networks.domain {
        return "your home network".to_string();
    }
    if networks.private && networks.public && networks.domain {
        return "any network".to_string();
    }
    if networks.domain && networks.private && !networks.public {
        return "your domain and home networks".to_string();
    }
    if networks.private && networks.public && !networks.domain {
        return "home and public networks".to_string();
    }
    if networks.domain && networks.public && !networks.private {
        return "domain and public networks".to_string();
    }
    if networks.domain && !networks.private && !networks.public {
        return "your domain network".to_string();
    }
    return "some networks".to_string();
}

/// What:
///     `rule_choice_description` writes the description column of one existing rule choice.
/// Why:
///     Two rules with one name are told apart by what they let in or keep out and on which networks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleChoiceDescription(rule: RuleChoice): string
/// ```
pub(crate) fn rule_choice_description(rule: &RuleChoice) -> String {
    // `match` handles incoming and outgoing rules separately.
    match rule.direction {
        Direction::Incoming => {
            let networks: String = network_phrase(&rule.networks);
            if rule.action == Action::Allow {
                return format!("lets in {networks}");
            }
            return format!("keeps out {networks}");
        }
        Direction::Outgoing => {
            let name: String = match &rule.program_path {
                Some(path) => program_file_name(path),
                None => "a program".to_string(),
            };
            if rule.action == Action::Allow {
                return format!("{name} may use the internet");
            }
            return format!("{name} is kept off the internet");
        }
    }
}

/// What:
///     `rule_choice_detail` writes the right-hand detail of one rule choice,
///     such as `port 445`.
/// Why:
///     The choice screen shows the port or program beside each matching rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleChoiceDetail(rule: RuleChoice): string
/// ```
pub(crate) fn rule_choice_detail(rule: &RuleChoice) -> String {
    // What: `if let Some(port)` runs only when the optional port is present;
    //       `local_port` and `remote_port` are `Option<u16>`.
    // Why: A rule with a port shows that port in the detail column.
    if let Some(port) = rule.local_port {
        return format!("port {port}");
    }
    if let Some(port) = rule.remote_port {
        return format!("port {port}");
    }
    // What: `.as_ref()` turns `&Option<WindowsPath>` into `Option<&WindowsPath>` without taking ownership.
    // Why: A program rule shows its path while the rule still owns it.
    let program: Option<&WindowsPath> = rule.program_path.as_ref();
    if let Some(path) = program {
        return sanitized_path(path);
    }
    return String::new();
}

/// What:
///     `rule_choice_rows` builds the numbered rule choice rows with aligned descriptions and details.
/// Why:
///     `wfwc rules file sharing` lists the two matching rules so the person can pick one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleChoiceRows(choices: RuleChoice[], reasons: (LeftAloneReason | undefined)[]): Line[]
/// ```
pub(crate) fn rule_choice_rows(
    choices: &[RuleChoice],
    reasons: &[Option<LeftAloneReason>],
) -> Vec<Line> {
    // What: `Vec::new()` starts an empty owned list of `Line`;
    //       `Vec<Line>` is growable where `&[Line]` would borrow and `[Line; N]` has fixed length.
    // Why: One row is pushed for each choice, and a reason line after it when present.
    let mut lines: Vec<Line> = Vec::new();
    let max_digits: usize = max_index_digits(choices.len());
    let prefix_width: usize = 4 + max_digits + 2;
    let mut max_description_width: usize = 0;
    for choice in choices {
        let description: String = rule_choice_description(choice);
        let width: usize = display_width(&description);
        if width > max_description_width {
            max_description_width = width;
        }
    }
    let detail_column: usize = prefix_width + max_description_width + CHOICE_DESCRIPTION_GAP;
    // `.iter().enumerate()` walks the choices in order and pairs each with its zero-based index.
    for (zero_based, choice) in choices.iter().enumerate() {
        let prefix: String = numbered_prefix(zero_based + 1, max_digits);
        let description: String = rule_choice_description(choice);
        let detail: String = rule_choice_detail(choice);
        let mut spans: Vec<Span> = Vec::new();
        spans.push(Span::plain(&prefix));
        spans.push(Span::plain(&description));
        let mut detail_span: usize = 0;
        if !detail.is_empty() {
            let description_end: usize = prefix_width + display_width(&description);
            // `.saturating_sub` stops at zero instead of underflowing when the description is wider.
            let padding: usize = detail_column.saturating_sub(description_end);
            if padding > 0 {
                // `.repeat` builds a new `String` of the requested count of spaces.
                let spaces: String = " ".repeat(padding);
                spans.push(Span::plain(&spaces));
            }
            detail_span = spans.len();
            spans.push(Span::plain(&detail));
        }
        let mut row_line: Line = Line::new(spans);
        if !detail.is_empty() {
            row_line = row_line.with_detail_hang(detail_span, detail_column, prefix_width);
        }
        lines.push(row_line);
        // `reasons.get(zero_based)` returns `Option<&Option<LeftAloneReason>>`;
        // the nested `Some(Some(value))` picks a present reason and `_` covers absent or `None`.
        let reason: Option<&LeftAloneReason> = match reasons.get(zero_based) {
            Some(Some(value)) => Some(value),
            _ => None,
        };
        if let Some(found) = reason {
            // `*found` copies the enum out of the borrowed reference; `LeftAloneReason` is `Copy`.
            lines.push(crate::screen::left_alone::left_alone_rule_line(*found));
        }
    }
    return lines;
}

/// What:
///     `rule_target_text` writes the target column of one rule row.
/// Why:
///     A rule row shows the file name first,
///     the product name when it adds something,
///     or the folder or port.
pub(crate) fn rule_target_text(entry: &crate::screen::values::RuleEntry) -> String {
    // `match` on a borrow of the target extracts its fields without moving the rule.
    match &entry.rule.target {
        Target::Program {
            path,
            ..
        } => {
            return program_file_name(path);
        }
        Target::Folder {
            path,
        } => {
            return sanitized_path(path);
        }
        Target::Port {
            port,
            ..
        } => {
            return format!("port {port}, your home network");
        }
    }
}
