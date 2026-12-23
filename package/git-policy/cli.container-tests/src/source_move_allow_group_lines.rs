//! What:
//!  The `names-group`,
//!  `summary-missing` and `group-file` allow-list branches.
//! Why:
//!  These lines name a group or a group file of the moved folder,
//!  and each branch rewrites them to the target folders,
//!  shelves or kept line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { aGroupFileLineOfTheMovedFolder, aNamesGroupLineOfTheMovedFolder, aNamesGroupLineThatNamesTheMovedFolder, aSummaryMissingLineThatNamesTheMovedFolder } from './native-source-folder-move-a-group-line-in-the-allow-list.ts';
//! ```

/// Import the per-line context.
use crate::source_move_allow_context::allow_line_context;
/// Import the shelves reader.
use crate::source_move_allow_folders::shelves_of_the_move;
/// Import the answer and proof records.
use crate::source_move_allow_model::{
    AddedAllowLine,
    AllowLineAnswer,
    AllowLineContext,
    AllowLineOptions,
    AllowLineResult,
    NamesGroupProofInput,
    no_allow_line_answer,
};
/// Import the path helpers.
use crate::source_move_allow_text::{
    folder_after_the_move,
    target_path_under_src,
    targets_of,
    word_of,
    without_level,
};
/// What:
///  `without_the_src_prefix` drops a leading `src/` from one allow-list path word.
///  Its sibling `without_level` strips a configured source-root level instead.
/// Why:
///  a `names-group` line's group word is compared with the folder paths the move plans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.startsWith('src/') ? path.slice(4) : path;
/// ```
use crate::source_move_allow_text::without_the_src_prefix;
/// What:
///  `names_group_proof` collects the files that name a group folder before and after a move.
///  Its sibling `use_proof` follows `crate::` module paths instead of a group folder name.
/// Why:
///  a `names-group` line is kept only when the files prove the group still names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proof = namesGroupProof({ placements, oldSourceText, target, groupPath, sourceRoot });
/// ```
use crate::source_move_allow_use_proof::names_group_proof;

/// The kept words of a `names-group` line start at its third word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_FROM_POSITION = 2;
/// ```
const KEPT_FROM_POSITION: usize = 2;

/// The kept words after a `names-group` line's group path start at its fourth word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AFTER_THE_GROUP_PATH = 3;
/// ```
const AFTER_THE_GROUP_PATH: usize = 3;

/// The `names-group` line of the moved folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aNamesGroupLineOfTheMovedFolder(context) { const groupPath = withoutTheSrcPrefix(wordOf({ words, position: 2 })); const each = targetsOf({ placements }); const only = each.length === 1 ? each[0] : undefined; if (only !== undefined) return { lines: [['names-group', `src/${folderPaths.get(only) ?? only}`, ...words.slice(2)].join(' ')], added: [] }; const kept = []; const proofs = []; for (const target of each) { const proof = namesGroupProof({ placements, oldSourceText, target, groupPath, sourceRoot }); if (proof.usedBy.length === 0) continue; const next = ['names-group', `src/${folderPaths.get(target) ?? target}`, ...words.slice(2)].join(' '); kept.push(next); proofs.push({ line: next, usedBy: proof.usedBy, stoodBefore: proof.stoodBefore }); } return { lines: kept, added: proofs }; }
/// ```
pub fn a_names_group_line_of_the_moved_folder(
    context: &AllowLineContext,
) -> Result<AllowLineAnswer, crate::source_move_allow_text::SourceFolderMoveRefusalError> {
    let group_word: String = word_of(&context.words, 2)?;
    let group_path: String = without_the_src_prefix(&group_word);
    let each: Vec<String> = targets_of(&context.options.placements);
    if each.len() == 1 {
        let only: &String = &each[0];
        let mut parts: Vec<String> = vec![
            "names-group".to_string(),
            target_path_under_src(&context.options.folder_paths, only),
        ];
        parts.extend(context.words.iter().skip(2).cloned());
        return Ok(AllowLineAnswer {
            lines: vec![parts.join(" ")],
            added: Vec::new(),
        });
    }
    let mut kept: Vec<String> = Vec::new();
    let mut proofs: Vec<AddedAllowLine> = Vec::new();
    for target in each {
        let proof = names_group_proof(&NamesGroupProofInput {
            placements: context.options.placements.clone(),
            old_source_text: context.options.old_source_text.clone(),
            target: target.clone(),
            group_path: group_path.clone(),
            source_root: context.options.source_root.clone(),
        });
        if proof.used_by.is_empty() {
            continue;
        }
        let mut parts: Vec<String> = vec![
            "names-group".to_string(),
            target_path_under_src(&context.options.folder_paths, &target),
        ];
        parts.extend(
            context.words.iter().skip(KEPT_FROM_POSITION).cloned(),
        );
        let next: String = parts.join(" ");
        kept.push(next.clone());
        proofs.push(AddedAllowLine {
            line: next,
            used_by: proof.used_by,
            stood_before: proof.stood_before,
        });
    }
    return Ok(AllowLineAnswer {
        lines: kept,
        added: proofs,
    });
}

/// The `names-group` line whose group end names the moved folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aNamesGroupLineThatNamesTheMovedFolder(context) { const groupShelves = shelvesOfTheMove({ placements, folderPaths }); if (groupShelves.length > 0) { const otherAfter = folderAfterTheMove({ path: wordOf({ words, position: 1 }), levelTake, sourceRoot }); return { lines: groupShelves.map((shelf) => ['names-group', otherAfter, `src/${shelf}`, ...words.slice(3)].join(' ')), added: [] }; } return NO_ALLOW_LINE_ANSWER; }
/// ```
pub fn a_names_group_line_that_names_the_moved_folder(
    context: &AllowLineContext,
) -> Result<AllowLineResult, crate::source_move_allow_text::SourceFolderMoveRefusalError> {
    let group_shelves: Vec<String> = shelves_of_the_move(
        &context.options.placements,
        &context.options.folder_paths,
    );
    if group_shelves.is_empty() {
        return Ok(no_allow_line_answer());
    }
    let other: String = word_of(&context.words, 1)?;
    let other_after: String = folder_after_the_move(
        &other,
        context.options.level_take,
        &context.options.source_root,
    );
    let mut lines: Vec<String> = Vec::new();
    for shelf in group_shelves {
        let mut parts: Vec<String> = vec![
            "names-group".to_string(),
            other_after.clone(),
            format!("src/{shelf}"),
        ];
        parts.extend(
            context.words.iter().skip(AFTER_THE_GROUP_PATH).cloned(),
        );
        lines.push(parts.join(" "));
    }
    return Ok(AllowLineResult::Answered(AllowLineAnswer {
        lines,
        added: Vec::new(),
    }));
}

/// The `summary-missing` line whose first folder names the moved folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aSummaryMissingLineThatNamesTheMovedFolder(context) { const shelves = shelvesOfTheMove({ placements, folderPaths }); if (shelves.length > 0) return { lines: shelves.map((shelf) => ['summary-missing', `src/${shelf}`, ...words.slice(2)].join(' ')), added: [] }; return NO_ALLOW_LINE_ANSWER; }
/// ```
pub fn a_summary_missing_line_that_names_the_moved_folder(
    context: &AllowLineContext,
) -> AllowLineResult {
    let shelves: Vec<String> = shelves_of_the_move(
        &context.options.placements,
        &context.options.folder_paths,
    );
    if shelves.is_empty() {
        return no_allow_line_answer();
    }
    let mut lines: Vec<String> = Vec::new();
    for shelf in shelves {
        let mut parts: Vec<String> = vec![
            "summary-missing".to_string(),
            format!("src/{shelf}"),
        ];
        parts.extend(context.words.iter().skip(2).cloned());
        lines.push(parts.join(" "));
    }
    return AllowLineResult::Answered(AllowLineAnswer {
        lines,
        added: Vec::new(),
    });
}

/// The `group-file` line of the moved folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aGroupFileLineOfTheMovedFolder(context) { const file = wordOf({ words, position: 2 }); const placement = placements.find((entry) => entry.source === `${sourceFolder}/${file}`); if (placement === undefined || placement.source === placement.target) return { lines: [line], added: [] }; return { lines: [], added: [] }; }
/// ```
pub fn a_group_file_line_of_the_moved_folder(
    context: &AllowLineContext,
) -> Result<AllowLineAnswer, crate::source_move_allow_text::SourceFolderMoveRefusalError> {
    let file: String = word_of(&context.words, 2)?;
    let wanted: String = format!("{}/{}", context.options.source_folder, file);
    for placement in &context.options.placements {
        if placement.source != wanted {
            continue;
        }
        if placement.source == placement.target {
            return Ok(AllowLineAnswer {
                lines: vec![context.options.line.clone()],
                added: Vec::new(),
            });
        }
        return Ok(AllowLineAnswer {
            lines: Vec::new(),
            added: Vec::new(),
        });
    }
    return Ok(AllowLineAnswer {
        lines: vec![context.options.line.clone()],
        added: Vec::new(),
    });
}

/// Re-export the withoutLevel helper for callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withoutLevel({ path, sourceRoot });
/// ```
pub fn group_line_without_level(
    path: &str,
    source_root: &str,
) -> String {
    return without_level(path, source_root);
}

/// Build the context for one line's branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// allowLineContext(options);
/// ```
pub fn group_line_context(options: AllowLineOptions) -> AllowLineContext {
    return allow_line_context(options);
}
