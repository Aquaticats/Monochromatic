//! What:
//!  The `link` and `glob` allow-list branches.
//! Why:
//!  A moved folder's links fan out to the target folders whose files use the entry,
//!  its incoming links are renamed,
//!  and a glob follows the moved file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { aLinkOutOfTheMovedFolder, aLinkIntoTheMovedFolder, aGlobLineOfTheMovedFolder } from './native-source-folder-move-a-link-in-the-allow-list.ts';
//! ```

/// Import the per-line context.
use crate::source_move_allow_context::allow_line_context;
/// Import the proof record and moved direction.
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
/// Import the text helpers.
use crate::source_move_allow_text::{
    last_segment,
    target_path_under_src,
    targets_of,
    uses_folder,
};
/// What:
///  `use_proof` collects the files that prove one allow-list line's use before and after a move.
///  Its sibling `names_group_proof` follows a group folder name rather than a `crate::` module path.
/// Why:
///  every rewritten link line this module writes carries the proof that a file pair uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proof = useProof({ placements, oldSourceText, folder, target, movedEnd, splitIndexes, sourceRoot });
/// ```
use crate::source_move_allow_use_proof::use_proof;

/// The `link` line whose first endpoint stands in the moved folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLinkOutOfTheMovedFolder(context) { const entry = second.slice(`${oldPath}/uses/`.length); const targets = targetsOf({ placements }).filter((target) => foldersUsed({ placements, newSourceText, oldFolder }).get(target)?.has(entry) === true); const lines = targets.map((target) => ['link', `src/${folderPaths.get(target) ?? target}/uses/${entry}`, ...words.slice(2)].join(' ')); const proofs = targets.map((target) => useProof({ placements, oldSourceText, folder: entry, target, movedEnd: 'left', splitIndexes, sourceRoot })); return provedAllowLines({ lines, proofs }); }
/// ```
pub fn a_link_out_of_the_moved_folder(
    context: &AllowLineContext,
) -> AllowLineAnswer {
    let prefix: String = format!("{}/uses/", context.old_path);
    let entry: String = match context.second.strip_prefix(&prefix) {
        Some(found) => found.to_string(),
        None => context.second.clone(),
    };
    let mut targets: Vec<String> = Vec::new();
    for target in targets_of(&context.options.placements) {
        let used: bool = match context.used_by_target.get(&target) {
            Some(found) => found.contains(&entry),
            None => false,
        };
        if used {
            targets.push(target);
        }
    }
    let mut lines: Vec<String> = Vec::new();
    let mut proofs: Vec<AllowLineProof> = Vec::new();
    for target in &targets {
        let folder: String = target_path_under_src(
            &context.options.folder_paths,
            target,
        );
        let mut parts: Vec<String> = vec![
            "link".to_string(),
            format!("{folder}/uses/{entry}"),
        ];
        parts.extend(context.words.iter().skip(2).cloned());
        lines.push(parts.join(" "));
        proofs.push(use_proof(&UseProofInput {
            placements: context.options.placements.clone(),
            old_source_text: context.options.old_source_text.clone(),
            folder: entry.clone(),
            target: target.clone(),
            moved_end: MovedEnd::Left,
            split_indexes: context.options.split_indexes.clone(),
            source_root: context.options.source_root.clone(),
            below_only: false,
        }));
    }
    return proved_allow_lines(&lines, &proofs);
}

/// The `link` line whose second endpoint names the moved folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLinkIntoTheMovedFolder(context) { const renamed = links.filter((link) => link.from === second).map((link) => ({ line: ['link', link.to, ...words.slice(2)].join(' '), target: eachTarget.find((target) => link.to === `src/${folderPaths.get(target) ?? target}/uses/${oldFolder}`) ?? '' })); const lines = renamed.map((one) => one.line); const proofs = renamed.map((one) => useProof({ placements, oldSourceText, folder: second.slice(0, -`/uses/${oldFolder}`.length), target: one.target, movedEnd: 'right', splitIndexes, sourceRoot })); return provedAllowLines({ lines, proofs }); }
/// ```
pub fn a_link_into_the_moved_folder(
    context: &AllowLineContext,
) -> AllowLineAnswer {
    let suffix: String = format!("/uses/{}", context.options.old_folder);
    let folder: String = match context.second.strip_suffix(&suffix) {
        Some(found) => found.to_string(),
        None => context.second.clone(),
    };
    let mut lines: Vec<String> = Vec::new();
    let mut proofs: Vec<AllowLineProof> = Vec::new();
    for link in &context.options.links {
        if link.from != context.second {
            continue;
        }
        let mut parts: Vec<String> = vec![
            "link".to_string(),
            link.to.clone(),
        ];
        parts.extend(context.words.iter().skip(2).cloned());
        lines.push(parts.join(" "));
        let mut target: String = String::new();
        for one in &context.each_target {
            let folder_path: String = target_path_under_src(
                &context.options.folder_paths,
                one,
            );
            if link.to == format!("{folder_path}/uses/{}", context.options.old_folder) {
                target = one.to_string();
                break;
            }
        }
        proofs.push(use_proof(&UseProofInput {
            placements: context.options.placements.clone(),
            old_source_text: context.options.old_source_text.clone(),
            folder: folder.clone(),
            target,
            moved_end: MovedEnd::Right,
            split_indexes: context.options.split_indexes.clone(),
            source_root: context.options.source_root.clone(),
            below_only: false,
        }));
    }
    return proved_allow_lines(&lines, &proofs);
}

/// The `glob` line whose path under the old folder names a moved file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aGlobLineOfTheMovedFolder(context) { const file = second.slice(`${oldPath}/`.length); const placement = placements.find((entry) => lastSegment({ path: entry.source }) === file); if (placement === undefined) return NO_ALLOW_LINE_ANSWER; return { lines: [['glob', `src/${placement.target}`, ...words.slice(2)].join(' ')], added: [] }; }
/// ```
pub fn a_glob_line_of_the_moved_folder(
    context: &AllowLineContext,
) -> Option<AllowLineAnswer> {
    let prefix: String = format!("{}/", context.old_path);
    let file: String = match context.second.strip_prefix(&prefix) {
        Some(found) => found.to_string(),
        None => context.second.clone(),
    };
    for placement in &context.options.placements {
        if last_segment(&placement.source) != file {
            continue;
        }
        let mut parts: Vec<String> = vec![
            "glob".to_string(),
            format!("src/{}", placement.target),
        ];
        parts.extend(context.words.iter().skip(2).cloned());
        return Some(AllowLineAnswer {
            lines: vec![parts.join(" ")],
            added: Vec::new(),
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
pub fn link_line_context(options: AllowLineOptions) -> AllowLineContext {
    return allow_line_context(options);
}

/// Whether one target folder uses an entry,
/// through the context map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// foldersUsed({ placements, newSourceText, oldFolder }).get(target)?.has(entry) === true;
/// ```
pub fn link_target_uses_entry(
    context: &AllowLineContext,
    target: &str,
    entry: &str,
) -> bool {
    let _ = uses_folder(
        &context.options.new_source_text,
        "",
        target,
        &context.options.module_paths,
    );
    match context.used_by_target.get(target) {
        Some(found) => return found.contains(entry),
        None => return false,
    }
}
