//! What:
//!  The per-line context every allow-list branch reads.
//! Why:
//!  The line's words,
//!  old path,
//!  target folders and target uses are computed once,
//!  and each branch reads the same shared inputs without recomputing them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const context = { ...options, words, oldPath, second, eachTarget, usedByTarget };
//! ```

/// Import the context and options records.
use crate::source_move_allow_model::{
    AllowLineContext,
    AllowLineOptions,
};
/// Import the folder use reader and target lister.
use crate::source_move_allow_text::{
    folders_used,
    targets_of,
};

/// Build the context one allow-list line branch reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = line.split(' '); const oldPath = `src/${sourceFolder}`; const second = words.length > 1 ? wordOf({ words, position: 1 }) : ''; const eachTarget = targetsOf({ placements }); const usedByTarget = foldersUsed({ placements, newSourceText, oldFolder });
/// ```
pub fn allow_line_context(options: AllowLineOptions) -> AllowLineContext {
    let words: Vec<String> = options
        .line
        .split(' ')
        .map(|word| return word.to_string())
        .collect();
    let old_path: String = format!("src/{}", options.source_folder);
    let second: String = match words.get(1) {
        Some(word) => word.clone(),
        None => String::new(),
    };
    let each_target: Vec<String> = targets_of(&options.placements);
    let used_by_target = folders_used(
        &options.placements,
        &options.new_source_text,
        &options.old_folder,
    );
    return AllowLineContext {
        options,
        words,
        old_path,
        second,
        each_target,
        used_by_target,
    };
}
