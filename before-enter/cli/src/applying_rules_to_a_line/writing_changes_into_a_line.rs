//! What:
//! Puts changes into the order of a line and writes them.
//! Why:
//! A rule finds all its places in the line as it was,
//! and parallel rules do too,
//! so the changes are written together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function changeThatWrites(shell: Shell, place: number, variables: VariableChange[]): TextEdit;
//! function changesThatCount(line: string, changes: TextEdit[]): TextEdit[];
//! function writeChanges(line: string, changes: TextEdit[]): string;
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Variables are quoted in the way of the shell the line runs in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// One variable to set or take away,
/// with its final value.
/// Why:
/// A change that writes variables is made from these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledEnvOp } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledEnvOp;

/// What:
/// The text of variables as it stands in front of a command.
/// Why:
/// One rule writes its variables and so do several parallel rules together,
/// and both texts have to look the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeVariables } from './variables_a_command_sees.ts';
/// ```
use crate::applying_rules_to_a_line::variables_a_command_sees::write_variables;

/// What:
/// What made a change:
/// a rewrite,
/// variables,
/// or several rules in a row.
/// Why:
/// A change that writes variables says so,
/// because it fits beside other changes that a rewrite would clash with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOrigin } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::ChangeOrigin;

/// What:
/// One piece of text to replace.
/// Why:
/// Each change says which bytes to replace and with what.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TextEdit } from './what_a_rule_looks_at_and_changes.ts';
/// ```
use crate::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::TextEdit;

/// What:
/// The change that writes variables at a place in the line.
/// Why:
/// It replaces nothing,
/// so it starts and ends at the same byte.
pub(crate) fn change_that_writes(
    shell: Shell,
    place: usize,
    variables: Vec<CompiledEnvOp>,
) -> TextEdit {
    return TextEdit {
        start: place,
        end: place,
        replacement: write_variables(shell, &variables),
        origin: ChangeOrigin::Variables(variables),
    };
}

/// What:
/// Sorts changes into the order of the line,
/// and leaves out those that change nothing or sit in text that another one already replaced.
/// Why:
/// Where one command contains another,
/// a rule finds the same text in both,
/// and it has to be changed once.
pub(crate) fn changes_that_count(
    line: &str,
    changes: &[TextEdit],
) -> Vec<TextEdit> {
    // What:
    // `to_vec` copies the lent changes,
    // and a pair is compared by its first value and then by its second.
    // Why:
    // The changes come in the order the commands were found,
    // not in the order of the line.
    // Text that is put in at a place comes before a change of the text behind that place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sorted = changes.toSorted((a, b) => a.start - b.start || a.end - b.end);
    // ```
    let mut sorted: Vec<TextEdit> = changes.to_vec();
    sorted.sort_by_key(|change| return (change.start, change.end));
    // The same text put in at the same place twice counts once.
    sorted.dedup();
    let mut counted: Vec<TextEdit> = Vec::new();
    // Everything in front of this byte belongs to a change that was already taken.
    let mut taken: usize = 0;
    for change in sorted {
        if change.start < taken {
            continue;
        }
        taken = change.end;
        counted.push(change);
    }
    counted.retain(|change| return line[change.start..change.end] != change.replacement);
    return counted;
}

/// What:
/// Writes changes into a line.
/// They have to be in its order and apart from each other,
/// as `changes_that_count` leaves them.
/// Why:
/// All of them are counted in the line as it was,
/// so none may be written before the place of the next one is known.
pub(crate) fn write_changes(
    line: &str,
    changes: &[TextEdit],
) -> String {
    let mut out: String = String::with_capacity(line.len());
    // Everything in front of this byte is written.
    let mut written: usize = 0;
    for change in changes {
        // What:
        // `push_str` adds a lent text at the end,
        // and `&line[a..b]` lends a part of the line.
        // Why:
        // What stands between two changes stays as it was typed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out += line.slice(written, change.start) + change.replacement;
        // ```
        out.push_str(&line[written..change.start]);
        out.push_str(&change.replacement);
        written = change.end;
    }
    out.push_str(&line[written..]);
    return out;
}
