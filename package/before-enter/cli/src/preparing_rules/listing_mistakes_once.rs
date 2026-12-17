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
/// and two are the same when part and message are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::Mistake;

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
/// Adds a mistake unless the same one is there already.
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
/// Words a mistake with the rule or string it is in.
/// Why:
/// A name can be searched for,
/// and it stays right when lines are added in front of it.
/// A mistake of the whole file has no such name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mistakeWithItsRule = ({ part, message }: Mistake) => part.label === '' ? message : `${part.label}: ${message}`;
/// ```
pub fn mistake_with_its_rule(mistake: &Mistake) -> String {
    let label: &str = &mistake.part.label;
    if label.is_empty() {
        return mistake.message.clone();
    }
    return format!("{label}: {}", mistake.message);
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
    // const path = program.metas[mistake.part.file]?.path ?? '<unknown file>';
    // ```
    let path: String = program
        .metas
        .get(mistake.part.file)
        .map(|meta| return meta.path.display().to_string())
        .unwrap_or_else(|| return String::from("<unknown file>"));
    return format!("{path}: {}", mistake_with_its_rule(mistake));
}
