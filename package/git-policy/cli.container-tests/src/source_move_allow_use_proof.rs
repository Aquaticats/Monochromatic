//! What:
//!  The file pair proving one allow-list use before the move and the lines one use splits into.
//! Why:
//!  A fanned-out line needs the files that made its use and the moved files they named,
//!  and a split folder's use line becomes one line per target folder that reaches it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { splitUseLine, useProof, namesGroupProof } from './native-source-folder-move-a-use-that-proves-a-line.ts';
//! ```

/// Import the wire records for answers and proofs.
use crate::source_move_allow_model::{
    AddedAllowLine,
    AllowFilePlacement,
    AllowLineAnswer,
    AllowLineProof,
    MovedEnd,
    NamesGroupProofInput,
    SplitUseLineInput,
    UseProofInput,
};
/// Import the allow-list text helpers.
use crate::source_move_allow_collections::OrderedStringMap;
/// Import the text and path helpers.
use crate::source_move_allow_text::{
    compare_code_units,
    crate_path_mentions_name,
    dirname,
    folder_after_the_move,
    includes,
    module_path_of_folder,
    production_text_of,
    sort_code_units,
    target_path_under_src,
    targets_of,
    text_names_folder,
};

/// One `uses` line split into one line per target folder the use reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitUseLine(input) { const folder = other.startsWith('src/') ? other.slice(4) : other; const otherAfter = folderAfterTheMove({ path: other, levelTake, sourceRoot }); const written = []; const added = []; for (const target of targetsOf({ placements })) { const named = `src/${folderPaths.get(target) ?? target}`; if (named === otherAfter) continue; const proof = useProof({ placements, oldSourceText, folder, target, movedEnd, splitIndexes, sourceRoot }); if (proof.usedBy.length === 0) continue; const next = movedEnd === 'right' ? `uses ${other} -> ${named}` : `uses ${named} -> ${other}`; if (written.length === 0) { written.push(next); continue; } written.push(next); added.push({ line: next, usedBy: proof.usedBy, stoodBefore: proof.stoodBefore }); } return { lines: written, added }; }
/// ```
pub fn split_use_line(input: &SplitUseLineInput) -> AllowLineAnswer {
    let folder: String = if input.other.starts_with("src/") {
        input.other[4..].to_string()
    } else {
        input.other.clone()
    };
    let other_after: String =
        folder_after_the_move(&input.other, input.level_take, &input.source_root);
    let mut written: Vec<String> = Vec::new();
    let mut added: Vec<AddedAllowLine> = Vec::new();
    for target in targets_of(&input.placements) {
        let named: String = target_path_under_src(&input.folder_paths, &target);
        if named == other_after {
            continue;
        }
        let proof: AllowLineProof = use_proof(&UseProofInput {
            placements: input.placements.clone(),
            old_source_text: input.old_source_text.clone(),
            folder: folder.clone(),
            target: target.clone(),
            moved_end: input.moved_end,
            split_indexes: input.split_indexes.clone(),
            source_root: input.source_root.clone(),
            below_only: false,
        });
        if proof.used_by.is_empty() {
            continue;
        }
        let next: String = match input.moved_end {
            MovedEnd::Right => format!("uses {} -> {named}", input.other),
            MovedEnd::Left => format!("uses {named} -> {}", input.other),
        };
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
    return AllowLineAnswer {
        lines: written,
        added,
    };
}

/// The files that made one folder-to-folder use before the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useProof(input) { const usedBy = []; const stoodBefore = []; const movedModules = placements.filter((p) => p.targetFolder === target); if (movedEnd === 'right') { const movedNames = [...movedModules.map((p) => ({ name: p.module === 'mod' ? chain : `${chain}::${p.module}`, stoodAt: `src/${p.source}` })), ...splitIndexes.filter((s) => s.targetFolder === target).flatMap((s) => s.reexportedNames.map((name) => ({ name: `${chain}::${name}`, stoodAt: `src/${s.source}` })))]; for (const [path, text] of oldSourceText) { if (!path.startsWith(`src/${folder}/`)) continue; if (belowOnly && dirname(path) === `src/${folder}`) continue; const read = productionTextOf({ text, path }); if (read === '') continue; for (const named of movedNames) { if (!new RegExp(`(?<![A-Za-z0-9_])crate::${escapeForRegExp(named.name)}(?![A-Za-z0-9_])`, 'u').test(read)) continue; if (!usedBy.includes(path)) usedBy.push(path); if (!stoodBefore.includes(named.stoodAt)) stoodBefore.push(named.stoodAt); } } return { usedBy: usedBy.toSorted(), stoodBefore: stoodBefore.toSorted() }; } for (const placement of movedModules) { const standing = `src/${placement.source}`; const text = productionTextOf({ text: oldSourceText.get(standing) ?? '', path: standing }); if (text === '') continue; if (!textNamesFolder({ text, folder, sourceRoot, sourcePaths: [...oldSourceText.keys()] })) continue; usedBy.push(standing); stoodBefore.push(standing); } return { usedBy: usedBy.toSorted(), stoodBefore: stoodBefore.toSorted() }; }
/// ```
pub fn use_proof(input: &UseProofInput) -> AllowLineProof {
    let mut used_by: Vec<String> = Vec::new();
    let mut stood_before: Vec<String> = Vec::new();
    let moved_modules: Vec<&AllowFilePlacement> = input
        .placements
        .iter()
        .filter(|placement| return placement.target_folder == input.target)
        .collect();
    if input.moved_end == MovedEnd::Right {
        let mut moved_names: Vec<(String, String)> = Vec::new();
        for placement in &moved_modules {
            let chain: String = module_path_of_folder(
                &dirname(&placement.source),
                &input.source_root,
            )
            .replace('/', "::");
            let name: String = if placement.module == "mod" {
                chain
            } else {
                format!("{chain}::{}", placement.module)
            };
            moved_names.push((name, format!("src/{}", placement.source)));
        }
        for split in &input.split_indexes {
            if split.target_folder != input.target {
                continue;
            }
            let chain: String = module_path_of_folder(
                &dirname(&split.source),
                &input.source_root,
            )
            .replace('/', "::");
            for name in &split.reexported_names {
                moved_names.push((
                    format!("{chain}::{name}"),
                    format!("src/{}", split.source),
                ));
            }
        }
        let folder_prefix: String = format!("src/{}/", input.folder);
        for (path, text) in input.old_source_text.iter() {
            if !path.starts_with(&folder_prefix) {
                continue;
            }
            if input.below_only && dirname(path) == format!("src/{}", input.folder) {
                continue;
            }
            let read: String = production_text_of(text, path);
            if read.is_empty() {
                continue;
            }
            for (name, stood_at) in &moved_names {
                if !crate_path_mentions_name(&read, name) {
                    continue;
                }
                if !includes(&used_by, path) {
                    used_by.push(path.clone());
                }
                if !includes(&stood_before, stood_at) {
                    stood_before.push(stood_at.clone());
                }
            }
        }
        used_by.sort_by(|left, right| return compare_code_units(left, right));
        stood_before.sort_by(|left, right| return compare_code_units(left, right));
        return AllowLineProof {
            used_by,
            stood_before,
        };
    }
    let source_paths: Vec<String> = input.old_source_text.keys().cloned().collect();
    let no_folder_paths: OrderedStringMap<String> = OrderedStringMap::new();
    for placement in &moved_modules {
        let standing: String = format!("src/{}", placement.source);
        let text: String = match input.old_source_text.get(&standing) {
            Some(found) => production_text_of(found, &standing),
            None => production_text_of("", &standing),
        };
        if text.is_empty() {
            continue;
        }
        if !text_names_folder(
            &text,
            &input.folder,
            &input.source_root,
            &source_paths,
            &no_folder_paths,
        ) {
            continue;
        }
        used_by.push(standing.clone());
        stood_before.push(standing);
    }
    sort_code_units(&mut used_by);
    sort_code_units(&mut stood_before);
    return AllowLineProof {
        used_by,
        stood_before,
    };
}

/// The files that named a group before the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesGroupProof(input) { const usedBy = []; const stoodBefore = []; for (const placement of placements) { if (placement.targetFolder !== target) continue; const standing = `src/${placement.source}`; const text = productionTextOf({ text: oldSourceText.get(standing) ?? '', path: standing }); if (!textNamesFolder({ text, folder: groupPath, sourceRoot, sourcePaths: [...oldSourceText.keys()] })) continue; usedBy.push(standing); stoodBefore.push(standing); } return { usedBy: usedBy.toSorted(), stoodBefore: stoodBefore.toSorted() }; }
/// ```
pub fn names_group_proof(input: &NamesGroupProofInput) -> AllowLineProof {
    let mut used_by: Vec<String> = Vec::new();
    let mut stood_before: Vec<String> = Vec::new();
    let source_paths: Vec<String> = input.old_source_text.keys().cloned().collect();
    let no_folder_paths: OrderedStringMap<String> = OrderedStringMap::new();
    for placement in &input.placements {
        if placement.target_folder != input.target {
            continue;
        }
        let standing: String = format!("src/{}", placement.source);
        let text: String = match input.old_source_text.get(&standing) {
            Some(found) => production_text_of(found, &standing),
            None => production_text_of("", &standing),
        };
        if !text_names_folder(
            &text,
            &input.group_path,
            &input.source_root,
            &source_paths,
            &no_folder_paths,
        ) {
            continue;
        }
        used_by.push(standing.clone());
        stood_before.push(standing);
    }
    sort_code_units(&mut used_by);
    sort_code_units(&mut stood_before);
    return AllowLineProof {
        used_by,
        stood_before,
    };
}
