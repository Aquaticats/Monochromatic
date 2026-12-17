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
/// Formats a mistake with its file path,
/// line and column.
/// Why:
/// The design requires every mistake reported with its file and line.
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
    // Many terminals and editors turn `path:line:column` into a link.
    return format!(
        "{path}:{}:{}: {}",
        mistake.place.line, mistake.place.column, mistake.message
    );
}
