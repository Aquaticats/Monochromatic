//! What:
//!  Every file's text after a move:
//!  the paths of each file rewritten,
//!  the removed files skipped,
//!  the disagreements refused,
//!  and the crate root's level taken off every path when the level goes.
//! Why:
//!  This group owns the path rewrites and the changed-line report,
//!  and the widening,
//!  parent dropping and crate-root text arrive through the typed collaborator
//!  points in `source_move_path_new_text_types`.
//!  Captured from `native-source-folder-move-the-new-text-of-every-file.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { theNewTextOfEveryFile } from './native-source-folder-move-the-new-text-of-every-file.ts';
//! ```

/// Import the braced-use rewrite.
use crate::source_move_path_braced_uses::braced_use_rewrites_of;
/// Import the file walk and missing-file reader.
use crate::source_move_path_file_reading::text_or_nothing;
/// Import the file walk and missing-file reader.
use crate::source_move_path_files_to_rewrite::{
    FilesToRewriteInput,
    files_to_rewrite,
};
/// Import the disagreement refusal.
use crate::source_move_path_folder_twice::{
    SpellingsThatDisagreeInput,
    spellings_that_disagree,
};
/// Import the include and braced-use rewrites.
use crate::source_move_path_includes::{
    changed_lines,
    include_rewrites_of,
};
/// Import the new-text records and collaborator trait.
use crate::source_move_path_new_text_types::{
    CrateRootTextRequest,
    MoveTextCollaborators,
    NewTextOptions,
    TheMovePathsInput,
    TheMoveTexts,
    WidenRequest,
    WideningAnswer,
};
/// Import the path-attribute rewrite.
use crate::source_move_path_path_attributes_of_file::{
    PathAttributeRewritesInput,
    path_attribute_rewrites_of,
};
/// Import path helpers.
use crate::source_move_path_paths::{
    relative_path,
    under_source_root,
    without_level,
};
/// Import the single text rewriting pass.
use crate::source_move_path_rewrite_text::{
    RewriteTextInput,
    rewrite_text,
};
/// Import the `super::` path rewrite.
use crate::source_move_path_super_rewrites::super_rewrites_of;
/// Import the narrow records and errors.
use crate::source_move_path_types::{
    PathRewrite,
    RewrittenFile,
    SourceMovePathError,
    SourceMovePathRefusal,
    Widened,
    WidenedField,
};
/// Import the shared placement record.
use crate::source_placement::FilePlacement;
/// Import paths.
use std::path::Path;

/// What:
///  `map_get` reads one value from an ordered list of name-value pairs.
///  Its sibling `map_set` writes one entry instead of reading it.
/// Why:
///  the new-text pass keeps its texts in JavaScript `Map` insertion order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = pairs.find(([held]) => held === key)?.[1];
/// ```
fn map_get<'a>(
    pairs: &'a [(String, String)],
    key: &str,
) -> Option<&'a String> {
    return pairs
        .iter()
        .find(|(held, _value)| return held == key)
        .map(|(_held, value)| return value);
}

/// What:
///  `map_set` sets one entry in an ordered list of name-value pairs,
///  updating in place and keeping insertion order as JavaScript's `Map.set` does.
/// Why:
///  a path that stands in the list keeps its position when its text changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pairs.set(key, value);
/// ```
fn map_set(
    pairs: &mut Vec<(String, String)>,
    key: String,
    value: String,
) {
    match pairs.iter_mut().find(|(held, _value)| return held == &key) {
        Some((_held, slot)) => *slot = value,
        None => pairs.push((key, value)),
    }
}

/// Rewrites every file a move reads,
/// and answers the text each path is written with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theNewTextOfEveryFile({ options, movePaths });
/// ```
pub fn the_new_text_of_every_file(
    options: &NewTextOptions<'_>,
    move_paths: &TheMovePathsInput<'_>,
    collaborators: &dyn MoveTextCollaborators,
) -> Result<TheMoveTexts, SourceMovePathError> {
    let read: Vec<String> = files_to_rewrite(&FilesToRewriteInput {
        crate_root: options.crate_root,
        beside_the_crate: options.beside_the_crate,
    })?;
    let mut texts: Vec<(String, String)> = Vec::new();
    let mut rewritten: Vec<RewrittenFile> = Vec::new();
    let mut widened: Vec<Widened> = Vec::new();
    let mut widened_fields: Vec<WidenedField> = Vec::new();
    let mut old_source_text: Vec<(String, String)> = Vec::new();
    let mut new_source_text: Vec<(String, String)> = Vec::new();
    let crate_root_file: String = format!(
        "src/{}",
        under_source_root(move_paths.source_root, "lib.rs")
    );
    let crate_root_text: String = options.crate_root.to_string_lossy().replace('\\', "/");
    for path in &read {
        let text: String = match text_or_nothing(Path::new(path))? {
            Some(text) => text,
            None => continue,
        };
        let path_under_crate: String = relative_path(&crate_root_text, path);
        if path_under_crate.starts_with("src/") {
            map_set(&mut old_source_text, path_under_crate.clone(), text.clone());
        }
        let placed_here: Option<&FilePlacement> = move_paths.placements.iter().find(|placement| {
            return format!("src/{}", placement.source) == path_under_crate;
        });
        let written_at: String = match map_get(move_paths.new_path_of, &path_under_crate) {
            Some(found) => found.clone(),
            None => {
                if move_paths.level_take {
                    without_level(&path_under_crate, move_paths.source_root)
                } else {
                    path_under_crate.clone()
                }
            }
        };
        let include_rewrites: Vec<(String, String)> = if path_under_crate.ends_with(".rs") {
            include_rewrites_of(
                &path_under_crate,
                &written_at,
                &text,
                move_paths.new_path_of,
            )
        } else {
            Vec::new()
        };
        let may_change: bool = move_paths.level_take
            || text.contains(move_paths.old_folder)
            || text.contains("#[path =")
            || text.contains("super::")
            || placed_here.is_some()
            || !include_rewrites.is_empty();
        if !may_change {
            if path_under_crate.starts_with("src/") {
                map_set(&mut new_source_text, path_under_crate.clone(), text.clone());
            }
            continue;
        }
        let super_rewrites: Vec<PathRewrite> =
            super_rewrites_of(&path_under_crate, move_paths.placements);
        let braced_uses: Vec<PathRewrite> = braced_use_rewrites_of(
            &text,
            &path_under_crate,
            move_paths.old_folder,
            move_paths.placements,
            move_paths.the_folder_goes,
        )?;
        let path_attributes: Vec<PathRewrite> =
            path_attribute_rewrites_of(&PathAttributeRewritesInput {
                source: &path_under_crate,
                placements: move_paths.placements,
                text: &text,
                crate_root: Some(options.crate_root),
                source_root: move_paths.source_root,
            })?;
        let mut next: String = rewrite_text(&RewriteTextInput {
            text: &text,
            folder: move_paths.old_folder,
            source_folder: Some(options.source_folder),
            placements: move_paths.placements,
            paths: move_paths.paths,
            reexports: Some(move_paths.reexports),
            super_rewrites: Some(&super_rewrites),
            path_attributes: Some(&path_attributes),
            includes: Some(&include_rewrites),
            braced_uses: Some(&braced_uses),
            declared_pairs: Some(move_paths.declared_pairs),
            bare_folder: !path.ends_with(".ts"),
            the_folder_goes: Some(move_paths.the_folder_goes),
            names_every_target_folder: Some(path.ends_with(".md")),
        });
        if let Some(placement) = placed_here
            && path.ends_with(".rs")
        {
            let answer: WideningAnswer = collaborators.widen(WidenRequest {
                text: &next,
                source: &path_under_crate,
                placement,
                folder_of: move_paths.folder_of,
                old_source_text: &old_source_text,
                moved_sources: move_paths.leaving_sources,
            })?;
            next = answer.text;
            widened.extend(answer.widened);
            widened_fields.extend(answer.fields);
        }
        if move_paths.level_take {
            next = collaborators.drop_one_parent(&next, &path_under_crate);
        }
        if path_under_crate == crate_root_file {
            next = collaborators.crate_root_text(CrateRootTextRequest {
                text: &next,
                crate_root: options.crate_root,
                old_folder: move_paths.old_folder,
                placements: move_paths.placements,
                group: move_paths.group,
                the_folder_goes: move_paths.the_folder_goes,
                leaving_sources: move_paths.leaving_sources,
            })?;
        }
        if next == text {
            if path_under_crate.starts_with("src/") {
                map_set(&mut new_source_text, path_under_crate.clone(), text.clone());
            }
            continue;
        }
        if move_paths.removed.contains(&path_under_crate) {
            if path_under_crate.starts_with("src/") {
                map_set(&mut new_source_text, path_under_crate.clone(), next);
            }
            continue;
        }
        let disagreements: Vec<String> = spellings_that_disagree(&SpellingsThatDisagreeInput {
            path: &written_at,
            before: &text,
            after: &next,
            carried: move_paths.carried,
            rewrites: move_paths.paths,
            source_root: move_paths.source_root,
            child_folders: move_paths.child_folders,
        });
        if !disagreements.is_empty() {
            return Err(SourceMovePathError::Refusal(SourceMovePathRefusal {
                message: disagreements.join(" "),
            }));
        }
        map_set(&mut texts, written_at.clone(), next.clone());
        if path_under_crate.starts_with("src/") {
            map_set(&mut new_source_text, path_under_crate.clone(), next.clone());
        }
        if !move_paths
            .placement_moved
            .iter()
            .any(|moved| return moved.from == path_under_crate)
        {
            rewritten.push(RewrittenFile {
                path: written_at,
                lines: changed_lines(&text, &next),
            });
        }
    }
    return Ok(TheMoveTexts {
        texts,
        rewritten,
        widened,
        widened_fields,
        new_source_text,
        old_source_text,
    });
}
