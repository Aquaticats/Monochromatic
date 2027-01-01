//! What:
//! Finds the texts in a line that rules look at.
//! Why:
//! All rules that see the same line share the result,
//! because the grammar takes longer than a rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function takeApart(line: string, context: EvalContext): LineToCheck;
//! ```

/// What:
/// A function that finds every command in a line.
/// Why:
/// Most rules are about a command,
/// and a line can hold several.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandOccurrences } from './commands_in_a_line.ts';
/// ```
use crate::reading_shell_text::commands_in_a_line::command_occurrences;

/// What:
/// The variables one command would see.
/// Why:
/// A rule about the whole line is tested without the variables of any one command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandEnvironment } from './variables_a_command_sees.ts';
/// ```
use crate::applying_rules_to_a_line::variables_a_command_sees::CommandEnvironment;

/// What:
/// A function that works out those variables for a command.
/// Why:
/// Conditions can ask for a variable,
/// and `BEFORE_ENTER=off` is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandEnvironment } from './variables_a_command_sees.ts';
/// ```
use crate::applying_rules_to_a_line::variables_a_command_sees::command_environment;

/// What:
/// What stays the same while one line is checked.
/// Why:
/// It knows the shell,
/// whose grammar is needed,
/// and where the part starts that may still change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EvalContext } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalContext;

/// What:
/// A line together with the texts in it that rules look at.
/// Why:
/// This is what the rules get instead of the bare line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LineToCheck } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::LineToCheck;

/// What:
/// One text that a rule looks at.
/// Why:
/// Commands and whole lines go through the same steps,
/// so both take this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Unit } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::Unit;

/// What:
/// Takes a line apart into its commands,
/// without those that no rule may look at.
/// Why:
/// A command with `BEFORE_ENTER=off` in front was typed by someone who wants no rules,
/// and one that ends before the new line was checked when it was typed.
pub(crate) fn take_apart(
    line: &str,
    context: &EvalContext,
) -> LineToCheck {
    let mut commands: Vec<Unit> = Vec::new();
    let mut switched_off: bool = false;
    for occurrence in command_occurrences(context.shell, line) {
        let env: CommandEnvironment = command_environment(context.shell, line, &occurrence);
        // What:
        // `as_deref` lends the text inside the `Option`,
        // so that it can be compared with a text that is written here.
        // Why:
        // A rule for the whole line cannot leave out a part of it,
        // so one such command keeps it away from all of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (lookup(env, 'BEFORE_ENTER') === 'off') { switchedOff = true; continue; }
        // ```
        if env.lookup("BEFORE_ENTER").as_deref() == Some("off") {
            switched_off = true;
            continue;
        }
        // What:
        // `is_some_and` is true when there is a value and the small function says yes to it.
        // Why:
        // The shell already took the earlier lines of an unfinished command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (context.editFloor !== undefined && occurrence.rawEnd <= context.editFloor) continue;
        // ```
        if context
            .edit_floor
            .is_some_and(|floor| return occurrence.raw_end <= floor)
        {
            continue;
        }
        commands.push(Unit {
            start: occurrence.start,
            text: line[occurrence.start..occurrence.end].to_string(),
            env,
            occurrence: Some(occurrence),
        });
    }
    let mut whole: Vec<Unit> = Vec::new();
    if !switched_off {
        // What:
        // `CommandEnvironment::default()` is one without any variable written in the line.
        // Why:
        // Variables in front of one command say nothing about the whole line,
        // so conditions see the exported ones.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // whole.push({ start: 0, text: line, env: emptyEnvironment });
        // ```
        whole.push(Unit {
            start: 0,
            text: line.to_string(),
            env: CommandEnvironment::default(),
            occurrence: None,
        });
    }
    return LineToCheck {
        text: line.to_string(),
        commands,
        whole,
    };
}
