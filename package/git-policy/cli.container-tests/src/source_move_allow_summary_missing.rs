//! What:
//!  The summaries a shelf owes for groups whose folders its files landed in.
//! Why:
//!  A `summary-missing` line becomes one line per entry the group's summary owes a link to,
//!  each proved by the file that used the moved folder and the moved file it named.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { summaryMissingLines } from './native-source-folder-move-summary-missing-lines.ts';
//! ```

/// Import the ordered map for proof accumulation.
use crate::source_move_allow_collections::OrderedStringMap;
/// Import the folder entry and group path readers.
use crate::source_move_allow_folders::{
    entry_of,
    group_paths_of,
};
/// Import the wire records.
use crate::source_move_allow_model::{
    AddedAllowLine,
    AllowLineAnswer,
    AllowLineProof,
    MovedEnd,
    SummaryMissingLinesInput,
    UseProofInput,
};
/// Import the use-proof reader and sorting helpers.
use crate::source_move_allow_text::{
    sort_code_units,
    target_path_under_src,
    targets_of,
};
/// What:
///  `use_proof` collects the files that prove one allow-list line's use before and after a move,
///  with `below_only` reading only files below the group folder.
///  Its sibling `names_group_proof` follows a group folder name rather than a `crate::` module path.
/// Why:
///  a rewritten `summary-missing` line is kept only where files below that group use it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proof = useProof({ placements, oldSourceText, folder: groupFolder, target, movedEnd: 'right', splitIndexes, sourceRoot, belowOnly: true });
/// ```
use crate::source_move_allow_use_proof::use_proof;

/// The count of words a `summary-missing` line writes before kept words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS_BEFORE_THE_KEPT_WORDS = 3;
/// ```
const WORDS_BEFORE_THE_KEPT_WORDS: usize = 3;

/// The lines one `summary-missing` line becomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function summaryMissingLines(input) { const groupFolder = group.startsWith('src/') ? group.slice(4) : group; const groups = groupPathsOf({ group: groupRecord, sourceRoot, levelTake }); const proofs = new Map(); for (const target of targetsOf({ placements })) { const proof = useProof({ placements, oldSourceText, folder: groupFolder, target, movedEnd: 'right', splitIndexes, sourceRoot, belowOnly: true }); if (proof.usedBy.length === 0) continue; const entry = entryOf({ path: folderPaths.get(target) ?? target, groups }); const known = proofs.get(entry) ?? { usedBy: [], stoodBefore: [] }; for (const path of proof.usedBy) if (!known.usedBy.includes(path)) known.usedBy.push(path); for (const path of proof.stoodBefore) if (!known.stoodBefore.includes(path)) known.stoodBefore.push(path); proofs.set(entry, known); } const entries = [...proofs.keys()].toSorted(); const written = []; const added = []; for (const entry of entries) { const proof = proofs.get(entry) ?? { usedBy: [], stoodBefore: [] }; const next = ['summary-missing', words[1], `src/${entry}`, ...words.slice(3)].join(' '); written.push(next); added.push({ line: next, usedBy: proof.usedBy, stoodBefore: proof.stoodBefore }); } return { lines: written, added }; }
/// ```
pub fn summary_missing_lines(input: &SummaryMissingLinesInput) -> AllowLineAnswer {
    let group_folder: String = if input.group.starts_with("src/") {
        input.group[4..].to_string()
    } else {
        input.group.clone()
    };
    let groups: Vec<String> = group_paths_of(
        &input.group_record,
        &input.source_root,
        input.level_take,
    );
    let mut proofs: OrderedStringMap<AllowLineProof> = OrderedStringMap::new();
    for target in targets_of(&input.placements) {
        let proof: AllowLineProof = use_proof(&UseProofInput {
            placements: input.placements.clone(),
            old_source_text: input.old_source_text.clone(),
            folder: group_folder.clone(),
            target: target.clone(),
            moved_end: MovedEnd::Right,
            split_indexes: input.split_indexes.clone(),
            source_root: input.source_root.clone(),
            below_only: true,
        });
        if proof.used_by.is_empty() {
            continue;
        }
        let target_folder: String = match input.folder_paths.get(&target) {
            Some(found) => found.clone(),
            None => target.clone(),
        };
        let entry: String = entry_of(&target_folder, &groups);
        match proofs.get_mut(&entry) {
            Some(known) => {
                for path in &proof.used_by {
                    if !known.used_by.contains(path) {
                        known.used_by.push(path.clone());
                    }
                }
                for path in &proof.stood_before {
                    if !known.stood_before.contains(path) {
                        known.stood_before.push(path.clone());
                    }
                }
            }
            None => {
                proofs.insert(entry, proof);
            }
        }
    }
    let mut entries: Vec<String> = proofs.keys().cloned().collect();
    sort_code_units(&mut entries);
    let mut written: Vec<String> = Vec::new();
    let mut added: Vec<AddedAllowLine> = Vec::new();
    let line_group: String = match input.words.get(1) {
        Some(found) => found.clone(),
        None => String::new(),
    };
    let kept: Vec<String> = input
        .words
        .iter()
        .skip(WORDS_BEFORE_THE_KEPT_WORDS)
        .cloned()
        .collect();
    for entry in entries {
        let proof: &AllowLineProof = match proofs.get(&entry) {
            Some(found) => found,
            None => continue,
        };
        let mut parts: Vec<String> = vec![
            "summary-missing".to_string(),
            line_group.clone(),
            format!("src/{entry}"),
        ];
        parts.extend(kept.iter().cloned());
        let next: String = parts.join(" ");
        written.push(next.clone());
        added.push(AddedAllowLine {
            line: next,
            used_by: proof.used_by.clone(),
            stood_before: proof.stood_before.clone(),
        });
    }
    return AllowLineAnswer {
        lines: written,
        added,
    };
}

/// Re-export the target path helper used by callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `src/${folderPaths.get(target) ?? target}`;
/// ```
pub fn summary_target_path(
    folder_paths: &OrderedStringMap<String>,
    target: &str,
) -> String {
    return target_path_under_src(folder_paths, target);
}
