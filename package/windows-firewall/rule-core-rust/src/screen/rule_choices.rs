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
///     `crate::rule::{ Action, Direction, Networks }` are the rule's action,
///     direction and network profiles.
/// Why:
///     The choice description says what a rule lets in or blocks on which networks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks } from '../rule.ts';
/// ```
use crate::left_alone::LeftAloneReason;
/// What:
///     `crate::rule::{ Action, Direction, Networks, Target }` are the rule's action,
///     direction,
///     network profiles and target kind.
/// Why:
///     The choice description and detail words come from these shared rule values.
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
///     `crate::screen::layout::{ Line, Span }` build the choice rows.
/// Why:
///     Choice rows are aligned logical lines before wrapping and colour.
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
///     `crate::screen::rows` supplies shared numbering,
///     names and safe paths.
/// Why:
///     Choice rows use the same numbered prefix and sanitized program names as other lists.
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
///     `crate::screen::text::{ display_width, sanitize_external }` measure columns
///     and make external text safe.
/// Why:
///     Choice rows pad by display columns and sanitize rule names and paths.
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
///     `crate::windows_path::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     A rule choice's program path is shown with control characters escaped.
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
    if let Some(port) = rule.local_port {
        return format!("port {port}");
    }
    if let Some(port) = rule.remote_port {
        return format!("port {port}");
    }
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
            let padding: usize = detail_column.saturating_sub(description_end);
            if padding > 0 {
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
        let reason: Option<&LeftAloneReason> = match reasons.get(zero_based) {
            Some(Some(value)) => Some(value),
            _ => None,
        };
        if let Some(found) = reason {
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
