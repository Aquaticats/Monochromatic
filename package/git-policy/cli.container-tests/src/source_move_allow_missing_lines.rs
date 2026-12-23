//! What:
//!  The `missing-link` allow-list branches.
//! Why:
//!  A line whose endpoints name the moved folder becomes one line per target folder that uses another folder
//!  or whose files are used,
//!  and one line per target folder beside the moved folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { aMissingLinkTheMovedFolderUses, aMissingLinkThatUsesTheMovedFolder, aMissingLinkBesideTheMovedFolder } from './native-source-folder-move-a-missing-link-in-the-allow-list.ts';
//! ```

/// Import the per-line context.
use crate::source_move_allow_context::allow_line_context;
/// Import the folder text-use readers.
use crate::source_move_allow_folders::target_uses_folder;
/// Import the wire records.
use crate::source_move_allow_model::{
    AllowLineAnswer,
    AllowLineContext,
    AllowLineOptions,
    AllowLineProof,
    MovedEnd,
    UseProofInput,
};
/// Import the proof reader.
use crate::source_move_allow_proof::proved_allow_lines;
/// Import the path and text helpers.
use crate::source_move_allow_text::{
    SourceFolderMoveRefusalError,
    folder_after_the_move,
    target_path_under_src,
    targets_of,
    uses_folder,
    without_the_src_prefix,
    word_of,
};
/// What:
///  `use_proof` collects the files that prove one allow-list line's use before and after a move.
///  Its sibling `names_group_proof` follows a group folder name rather than a `crate::` module path.
/// Why:
///  every rewritten missing-link line this module writes carries the proof that a file pair uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proof = useProof({ placements, oldSourceText, folder, target, movedEnd, splitIndexes, sourceRoot });
/// ```
use crate::source_move_allow_use_proof::use_proof;

/// The index of a missing-link line's third word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIRD_WORD = 3;
/// ```
const THIRD_WORD: usize = 3;

/// The missing-link line whose second endpoint names the moved folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aMissingLinkTheMovedFolderUses(context) { const other = words[1] ?? ''; const folder = withoutTheSrcPrefix(other); const open = eachTarget.filter((target) => { if (!usesFolder({ newSourceText, folder, target, modulePaths })) return false; if (`src/${folderPaths.get(target) ?? target}` === folderAfterTheMove({ path: other, levelTake, sourceRoot })) return false; return !links.some((link) => link.to === `${other}/uses/${target}`); }); const lines = open.map((target) => `missing-link ${other} -> src/${folderPaths.get(target) ?? target}`); return provedAllowLines({ lines, proofs: open.map((target) => useProof({ placements, oldSourceText, folder, target, movedEnd: 'right', splitIndexes, sourceRoot })) }); }
/// ```
pub fn a_missing_link_the_moved_folder_uses(
    context: &AllowLineContext,
) -> AllowLineAnswer {
    let other: String = match context.words.get(1) {
        Some(found) => found.clone(),
        None => String::new(),
    };
    let folder: String = without_the_src_prefix(&other);
    let other_after: String = folder_after_the_move(
        &other,
        context.options.level_take,
        &context.options.source_root,
    );
    let mut open: Vec<String> = Vec::new();
    for target in &context.each_target {
        if !uses_folder(
            &context.options.new_source_text,
            &folder,
            target,
            &context.options.module_paths,
        ) {
            continue;
        }
        let target_path: String =
            target_path_under_src(&context.options.folder_paths, target);
        if target_path == other_after {
            continue;
        }
        let link_path: String = format!("{other}/uses/{target}");
        if context
            .options
            .links
            .iter()
            .any(|link| return link.to == link_path)
        {
            continue;
        }
        open.push(target.clone());
    }
    let mut lines: Vec<String> = Vec::new();
    let mut proofs: Vec<AllowLineProof> = Vec::new();
    for target in &open {
        let target_path: String =
            target_path_under_src(&context.options.folder_paths, target);
        lines.push(format!("missing-link {other} -> {target_path}"));
        proofs.push(use_proof(&UseProofInput {
            placements: context.options.placements.clone(),
            old_source_text: context.options.old_source_text.clone(),
            folder: folder.clone(),
            target: target.clone(),
            moved_end: MovedEnd::Right,
            split_indexes: context.options.split_indexes.clone(),
            source_root: context.options.source_root.clone(),
            below_only: false,
        }));
    }
    return proved_allow_lines(&lines, &proofs);
}

/// The missing-link line whose first endpoint names the moved folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aMissingLinkThatUsesTheMovedFolder(context) { const other = wordOf({ words, position: 3 }); const folder = withoutTheSrcPrefix(other); const open = eachTarget.filter((target) => { if (!targetUsesFolder({ placements, newSourceText, target, folder, folderPaths, sourceRoot })) return false; if (`src/${folderPaths.get(target) ?? target}` === folderAfterTheMove({ path: other, levelTake, sourceRoot })) return false; return !links.some((link) => link.to === `src/${folderPaths.get(target) ?? target}/uses/${folder}`); }); const lines = open.map((target) => `missing-link src/${folderPaths.get(target) ?? target} -> ${other}`); return provedAllowLines({ lines, proofs: open.map((target) => useProof({ placements, oldSourceText, folder, target, movedEnd: 'left', splitIndexes, sourceRoot })) }); }
/// ```
pub fn a_missing_link_that_uses_the_moved_folder(
    context: &AllowLineContext,
) -> Result<AllowLineAnswer, SourceFolderMoveRefusalError> {
    let other: String = word_of(&context.words, THIRD_WORD)?;
    let folder: String = without_the_src_prefix(&other);
    let other_after: String = folder_after_the_move(
        &other,
        context.options.level_take,
        &context.options.source_root,
    );
    let mut open: Vec<String> = Vec::new();
    for target in &context.each_target {
        if !target_uses_folder(
            &context.options.placements,
            &context.options.new_source_text,
            target,
            &folder,
            &context.options.folder_paths,
            &context.options.source_root,
        ) {
            continue;
        }
        let target_path: String =
            target_path_under_src(&context.options.folder_paths, target);
        if target_path == other_after {
            continue;
        }
        let link_path: String = format!("{target_path}/uses/{folder}");
        if context
            .options
            .links
            .iter()
            .any(|link| return link.to == link_path)
        {
            continue;
        }
        open.push(target.clone());
    }
    let mut lines: Vec<String> = Vec::new();
    let mut proofs: Vec<AllowLineProof> = Vec::new();
    for target in &open {
        let target_path: String =
            target_path_under_src(&context.options.folder_paths, target);
        lines.push(format!("missing-link {target_path} -> {other}"));
        proofs.push(use_proof(&UseProofInput {
            placements: context.options.placements.clone(),
            old_source_text: context.options.old_source_text.clone(),
            folder: folder.clone(),
            target: target.clone(),
            moved_end: MovedEnd::Left,
            split_indexes: context.options.split_indexes.clone(),
            source_root: context.options.source_root.clone(),
            below_only: false,
        }));
    }
    return Ok(proved_allow_lines(&lines, &proofs));
}

/// The missing-link line whose second folder stands beside the moved folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aMissingLinkBesideTheMovedFolder(context) { const words1 = wordOf({ words, position: 1 }); const folder = withoutTheSrcPrefix(words1); const targets = targetsOf({ placements }).filter((target) => { if (!usesFolder({ newSourceText, folder, target, modulePaths })) return false; return `src/${folderPaths.get(target) ?? target}` !== folderAfterTheMove({ path: wordOf({ words, position: 1 }), levelTake, sourceRoot }); }); const open = targets.filter((target) => !links.some((link) => link.to === `${words[1]}/uses/${target}`)); if (open.length === 0) return { lines: [], added: [] }; const lines = open.map((target) => `missing-link ${words[1]} -> src/${folderPaths.get(target) ?? target}`); return provedAllowLines({ lines, proofs: open.map((target) => useProof({ placements, oldSourceText, folder, target, movedEnd: 'left', splitIndexes, sourceRoot })) }); }
/// ```
pub fn a_missing_link_beside_the_moved_folder(
    context: &AllowLineContext,
) -> Result<AllowLineAnswer, SourceFolderMoveRefusalError> {
    let word_one: String = word_of(&context.words, 1)?;
    let folder: String = without_the_src_prefix(&word_one);
    let other_after: String = folder_after_the_move(
        &word_one,
        context.options.level_take,
        &context.options.source_root,
    );
    let mut targets: Vec<String> = Vec::new();
    for target in targets_of(&context.options.placements) {
        if !uses_folder(
            &context.options.new_source_text,
            &folder,
            &target,
            &context.options.module_paths,
        ) {
            continue;
        }
        let target_path: String =
            target_path_under_src(&context.options.folder_paths, &target);
        if target_path == other_after {
            continue;
        }
        targets.push(target);
    }
    let mut open: Vec<String> = Vec::new();
    for target in targets {
        let link_path: String = format!("{word_one}/uses/{target}");
        if context
            .options
            .links
            .iter()
            .any(|link| return link.to == link_path)
        {
            continue;
        }
        open.push(target);
    }
    if open.is_empty() {
        return Ok(AllowLineAnswer {
            lines: Vec::new(),
            added: Vec::new(),
        });
    }
    let mut lines: Vec<String> = Vec::new();
    let mut proofs: Vec<AllowLineProof> = Vec::new();
    for target in &open {
        let target_path: String =
            target_path_under_src(&context.options.folder_paths, target);
        lines.push(format!("missing-link {word_one} -> {target_path}"));
        proofs.push(use_proof(&UseProofInput {
            placements: context.options.placements.clone(),
            old_source_text: context.options.old_source_text.clone(),
            folder: folder.clone(),
            target: target.clone(),
            moved_end: MovedEnd::Left,
            split_indexes: context.options.split_indexes.clone(),
            source_root: context.options.source_root.clone(),
            below_only: false,
        }));
    }
    return Ok(proved_allow_lines(&lines, &proofs));
}

/// Build the context for one line's branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// allowLineContext(options);
/// ```
pub fn missing_line_context(options: AllowLineOptions) -> AllowLineContext {
    return allow_line_context(options);
}
