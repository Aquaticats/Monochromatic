//! What:
//!     The screen shown when a policy rule of whoever manages this PC keeps a program off the internet.
//! Why:
//!     `wfwc allow` cannot delete a policy rule,
//!     so it names the rule and says allowing changes nothing without asking.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function programBlockedByPolicyScreen(program: ProgramMatch, ruleNames: string[]): Screen
//! ```

/// What:
///     `crate::screen::Screen` is the finished screen the policy refusal returns.
/// Why:
///     The refusal is lines with no question,
///     built like every other screen in this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Screen } from './screen.ts';
/// ```
use crate::screen::Screen;
/// What:
///     `crate::screen::layout::Line` is one logical screen line.
/// Why:
///     The policy refusal has one line per named rule and the two closing sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Line } from './layout.ts';
/// ```
use crate::screen::layout::Line;
/// What:
///     `crate::screen::rows::program_display_name` names a program by product name when it has one,
///     otherwise by its file name.
/// Why:
///     The refusal sentence names the program the person tried to allow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programDisplayName } from './rows.ts';
/// ```
use crate::screen::rows::program_display_name;
/// What:
///     `crate::screen::text::sanitize_external` escapes control characters in rule names from Windows.
/// Why:
///     A rule name comes from outside this program and must not fake a line or change colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sanitizeExternal } from './text.ts';
/// ```
use crate::screen::text::sanitize_external;
/// What:
///     `crate::word_lookup_types::ProgramMatch` is the program the person tried to allow.
/// Why:
///     The refusal names that program beside each policy rule that keeps it off the internet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch } from '../word_lookup_types.ts';
/// ```
use crate::word_lookup_types::ProgramMatch;

/// What:
///     `program_blocked_by_policy_screen` names every policy rule keeping a program off the internet
///     and says allowing changes nothing.
/// Why:
///     A policy rule cannot be deleted here,
///     so the question is not asked and nothing is changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programBlockedByPolicyScreen(program: ProgramMatch, ruleNames: string[]): Screen
/// ```
pub fn program_blocked_by_policy_screen(
    program: &ProgramMatch,
    rule_names: &[String],
) -> Screen {
    // What: `Vec::new()` starts the empty owned list of lines for this refusal.
    // Why: The screen grows one named rule at a time before its two closing sentences.
    let mut lines: Vec<Line> = Vec::new();
    let name: String = program_display_name(program);
    for rule_name in rule_names {
        let safe_name: String = sanitize_external(rule_name);
        lines.push(Line::indented(&format!(
            "A rule named \"{safe_name}\" keeps {name} off the internet."
        )));
    }
    let closing: &str = if rule_names.len() == 1 {
        "Whoever manages this PC set it, so allowing changes nothing."
    } else {
        "Whoever manages this PC set those rules, so allowing changes nothing."
    };
    lines.push(Line::indented(closing));
    lines.push(Line::indented("Nothing was changed."));
    return Screen::new(lines, None);
}
