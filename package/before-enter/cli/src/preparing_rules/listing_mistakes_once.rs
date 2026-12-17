//! What:
//! Adds mistakes to a list without repeats,
//! and words a mistake for printing.
//! Why:
//! One wrong piece can be met on several ways,
//! and the person should read about it once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function pushUnique(mistakes: Mistake[], mistake: Mistake): void;
//! function formatMistake(program: CompiledProgram, mistake: Mistake): string;
//! ```

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// These are what the lists hold,
/// and two are the same when place and message are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Mistake;

/// What:
/// A file,
/// a line and a column.
/// Why:
/// The place of a mistake tells which rule it is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Place } from '../reading_rule_files/json_values_with_their_places.ts';
/// ```
use crate::reading_rule_files::json_values_with_their_places::Place;

/// What:
/// Everything that was read from the rule files.
/// Why:
/// It has every rule and string with its start and its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ParsedFiles } from '../reading_rule_files/reading_the_rule_folder.ts';
/// ```
use crate::reading_rule_files::reading_the_rule_folder::ParsedFiles;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// It has the paths of the files,
/// which a worded mistake starts with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// A rule or a named string with the words to call it by.
/// Why:
/// A worded mistake says which of them it is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NamedPart } from './rules_ready_to_run.ts';
/// ```
use crate::preparing_rules::rules_ready_to_run::NamedPart;

/// What:
/// Adds a mistake unless the exact same place and message already has one.
/// Why:
/// The same string or pattern can be reached through more than one resolution path.
pub(crate) fn push_unique(
    mistakes: &mut Vec<Mistake>,
    mistake: Mistake,
) {
    // Every entry is compared,
    // which is fine for a list that a person will read.
    if !mistakes.contains(&mistake) {
        mistakes.push(mistake);
    }
}

/// What:
/// Removes duplicate mistakes while keeping first-seen order.
/// Why:
/// Parse and compile phases may both see the same mistake in a shared file.
pub(crate) fn dedupe_mistakes(mistakes: Vec<Mistake>) -> Vec<Mistake> {
    let mut unique: Vec<Mistake> = Vec::new();
    for mistake in mistakes {
        if !unique.contains(&mistake) {
            unique.push(mistake);
        }
    }
    return unique;
}

/// What:
/// Lists every rule and named string with the words to call it by.
/// Why:
/// A rule without a name is called by its line,
/// because nothing else tells it apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedParts(parsed: ParsedFiles): NamedPart[]
/// ```
pub(crate) fn named_parts(parsed: &ParsedFiles) -> Vec<NamedPart> {
    let mut parts: Vec<NamedPart> = Vec::new();
    for rule in &parsed.rules {
        // What:
        // `Some((name, _))` is a name with its place,
        // of which the place is not needed,
        // and `None` is a rule without a name.
        // Why:
        // Both kinds need something to be called by.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const label = rule.name ? `rule "${rule.name.text}"` : `rule on line ${rule.place.line}`;
        // ```
        let label: String = match &rule.name {
            Some((name, _)) => format!("rule \"{name}\""),
            None => format!("rule on line {}", rule.place.line),
        };
        parts.push(NamedPart {
            label,
            start: rule.place.clone(),
            end: rule.end.clone(),
        });
    }
    for definition in &parsed.strings {
        parts.push(NamedPart {
            label: format!("string \"{}\"", definition.name),
            // The name itself can be the mistake,
            // when another string has it already.
            start: definition.name_place.clone(),
            end: definition.end.clone(),
        });
    }
    return parts;
}

/// What:
/// Words a mistake with the rule or string it is in.
/// Why:
/// A name can be searched for,
/// and it stays right when lines are added in front of it.
/// Outside of rules and strings the message itself says where to look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mistakeWithItsRule(program: CompiledProgram, mistake: Mistake): string
/// ```
pub fn mistake_with_its_rule(
    program: &CompiledProgram,
    mistake: &Mistake,
) -> String {
    let place: &Place = &mistake.place;
    for part in &program.parts {
        // What:
        // `(a, b) <= (c, d)` compares the first numbers,
        // and the second ones only when the first are equal.
        // Why:
        // The column matters only on the same line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const startsBefore = start.line < place.line || (start.line === place.line && start.column <= place.column);
        // ```
        let starts_before: bool =
            (part.start.line, part.start.column) <= (place.line, place.column);
        let ends_behind: bool = (place.line, place.column) < (part.end.line, part.end.column);
        if part.start.file == place.file && starts_before && ends_behind {
            return format!("{}: {}", part.label, mistake.message);
        }
    }
    // What:
    // `clone` makes a copy of the text.
    // Why:
    // The mistake keeps its own,
    // because it can be worded more than once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mistake.message;
    // ```
    return mistake.message.clone();
}

/// What:
/// Words a mistake with its file and the rule or string it is in.
/// Why:
/// The person has to open the file and find the rule.
pub fn format_mistake(
    program: &CompiledProgram,
    mistake: &Mistake,
) -> String {
    // What:
    // `get` gives an entry or `None`,
    // `map` works on it when it is there,
    // and `unwrap_or_else` fills in for `None`.
    // Why:
    // A mistake holds only the number of its file,
    // and the person needs the path to open it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = program.metas[mistake.place.file]?.path ?? '<unknown file>';
    // ```
    let path: String = program
        .metas
        .get(mistake.place.file)
        .map(|meta| return meta.path.display().to_string())
        .unwrap_or_else(|| return String::from("<unknown file>"));
    return format!("{path}: {}", mistake_with_its_rule(program, mistake));
}
