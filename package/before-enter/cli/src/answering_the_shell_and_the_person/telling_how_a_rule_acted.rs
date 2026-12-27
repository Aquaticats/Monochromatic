//! What:
//! Words what one rule looked at and did,
//! for `explain`.
//! Why:
//! One rule report has many lines and one place that writes them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function reportText(report: RuleReport): string;
//! ```

/// What:
/// Whether a rule looks at each command or at the whole line.
/// Why:
/// The report names which of the two it looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { On } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::On;

/// What:
/// What one rule did,
/// for `explain`.
/// Why:
/// Its name,
/// patterns,
/// actions and line after it are written from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleReport } from '../applying_rules_to_a_line/what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::RuleReport;

/// What:
/// Words what one rule looked at,
/// what it did and what the line was afterwards.
/// Why:
/// With the line after every rule a person can see which one went wrong.
pub fn report_text(report: &RuleReport) -> String {
    let looked_at: &str = match report.on {
        On::Command => "command",
        On::Line => "line",
    };
    let mut text: String = format!("rule {} on {looked_at}:\n", report.name);
    for pattern in &report.patterns {
        text.push_str(&format!("  pattern: {pattern}\n"));
    }
    for action in &report.actions {
        text.push_str(&format!("  action: {action}\n"));
    }
    if report.held {
        text.push_str("  held: yes\n");
    }
    text.push_str(&format!("  line: {}\n", report.line_after));
    return text;
}
