//! What:
//!  The allow-list branch whose two-ended line names a nested folder inside the moved folder.
//! Why:
//!  A nested folder's files move to target folders,
//!  so a `uses` or `missing-link` line becomes one line per target folder,
//!  kept only when its proof stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { aTwoEndedLineWithANestedEnd } from './native-source-folder-move-a-two-ended-line-in-the-allow-list.ts';
//! ```

/// Import the per-line context.
use crate::source_move_allow_context::allow_line_context;
/// Import the wire records.
use crate::source_move_allow_model::{
    AddedAllowLine,
    AllowFilePlacement,
    AllowLineAnswer,
    AllowLineContext,
    AllowLineOptions,
    AllowLineProof,
    MovedEnd,
    UseProofInput,
};
/// Import the proof predicate and reader.
use crate::source_move_allow_proof::line_may_stand;
/// What:
///  `target_path_under_src` names a target folder under `src/`,
///  `targets_of` lists every target folder of a move and `without_the_src_prefix` drops a leading `src/`.
///  Their sibling reading the placements here would repeat the folder-path lookup in every branch.
/// Why:
///  this branch writes one line per target folder with those path forms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = `src/${folderPaths.get(target) ?? target}`;
/// ```
use crate::source_move_allow_text::{
    target_path_under_src,
    targets_of,
    without_the_src_prefix,
};
/// What:
///  `use_proof` collects the files that prove one allow-list line's use before and after a move.
///  Its sibling `names_group_proof` follows a group folder name rather than a `crate::` module path.
/// Why:
///  a rewritten line with a nested end is kept only where a file pair proves its use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proof = useProof({ placements: nestedPlacements, oldSourceText, folder, target, movedEnd, splitIndexes, sourceRoot });
/// ```
use crate::source_move_allow_use_proof::use_proof;

/// The index of a two-ended line's fourth word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_FOURTH_WORD = 3;
/// ```
const THE_FOURTH_WORD: usize = 3;

/// One branch of the folder rule's allow list for a nested end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aTwoEndedLineWithANestedEnd(context) { const left = words[1] ?? ''; const right = words[3] ?? ''; const leftIsInside = left.startsWith(`${oldPath}/`); const rightIsInside = right.startsWith(`${oldPath}/`); if (leftIsInside || rightIsInside) { const movedEnd = leftIsInside ? 'left' : 'right'; const nested = (leftIsInside ? left : right).slice(oldPath.length + 1); const nestedPlacements = placements.filter((p) => p.source.startsWith(`${sourceFolder}/${nested}/`)); const other = leftIsInside ? right : left; const folder = other.startsWith('src/') ? other.slice(4) : other; const written = []; const added = []; for (const target of targetsOf({ placements: nestedPlacements })) { const named = `src/${folderPaths.get(target) ?? target}`; const next = movedEnd === 'right' ? `${words[0]} ${other} -> ${named}` : `${words[0]} ${named} -> ${other}`; const proof = useProof({ placements: nestedPlacements, oldSourceText, folder, target, movedEnd, splitIndexes, sourceRoot }); if (!lineMayStand({ stood: line, next, proof })) continue; if (written.length === 0) { written.push(next); continue; } written.push(next); added.push({ line: next, usedBy: proof.usedBy, stoodBefore: proof.stoodBefore }); } if (written.length > 0) return { lines: written, added }; } return NO_ALLOW_LINE_ANSWER; }
/// ```
pub fn a_two_ended_line_with_a_nested_end(
    context: &AllowLineContext,
) -> Option<AllowLineAnswer> {
    let left: String = match context.words.get(1) {
        Some(found) => found.clone(),
        None => String::new(),
    };
    let right: String = match context.words.get(THE_FOURTH_WORD) {
        Some(found) => found.clone(),
        None => String::new(),
    };
    let left_inside: bool = left.starts_with(&format!("{}/", context.old_path));
    let right_inside: bool = right.starts_with(&format!("{}/", context.old_path));
    if !left_inside && !right_inside {
        return None;
    }
    let moved_end: MovedEnd = if left_inside {
        MovedEnd::Left
    } else {
        MovedEnd::Right
    };
    let carried: &String = if left_inside { &left } else { &right };
    let nested: String = carried[context.old_path.len() + 1..].to_string();
    let prefix: String = format!("{}/{nested}/", context.options.source_folder);
    let nested_placements: Vec<AllowFilePlacement> = context
        .options
        .placements
        .iter()
        .filter(|placement| return placement.source.starts_with(&prefix))
        .cloned()
        .collect();
    let other: String = if left_inside {
        right.clone()
    } else {
        left.clone()
    };
    let folder: String = without_the_src_prefix(&other);
    let word_zero: String = match context.words.first() {
        Some(found) => found.clone(),
        None => String::new(),
    };
    let mut written: Vec<String> = Vec::new();
    let mut added: Vec<AddedAllowLine> = Vec::new();
    for target in targets_of(&nested_placements) {
        let named: String =
            target_path_under_src(&context.options.folder_paths, &target);
        let next: String = match moved_end {
            MovedEnd::Right => format!("{word_zero} {other} -> {named}"),
            MovedEnd::Left => format!("{word_zero} {named} -> {other}"),
        };
        let proof: AllowLineProof = use_proof(&UseProofInput {
            placements: nested_placements.clone(),
            old_source_text: context.options.old_source_text.clone(),
            folder: folder.clone(),
            target: target.clone(),
            moved_end,
            split_indexes: context.options.split_indexes.clone(),
            source_root: context.options.source_root.clone(),
            below_only: false,
        });
        if !line_may_stand(&context.options.line, &next, &proof) {
            continue;
        }
        if written.is_empty() {
            written.push(next);
            continue;
        }
        written.push(next.clone());
        added.push(AddedAllowLine {
            line: next,
            used_by: proof.used_by,
            stood_before: proof.stood_before,
        });
    }
    if !written.is_empty() {
        return Some(AllowLineAnswer {
            lines: written,
            added,
        });
    }
    return None;
}

/// Build the context for one line's branches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// allowLineContext(options);
/// ```
pub fn two_ended_line_context(options: AllowLineOptions) -> AllowLineContext {
    return allow_line_context(options);
}
