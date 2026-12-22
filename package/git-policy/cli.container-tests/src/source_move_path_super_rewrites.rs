//! What:
//!  The `super::` paths one moved file needs rewritten.
//! Why:
//!  A module of a folder names a sibling with `super::<module>`,
//!  and a move that sends the two files to different target folders leaves
//!  that path naming nothing.
//!  Captured from `native-source-folder-move-includes-and-path-attributes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { superRewritesOf } from './native-source-folder-move-includes-and-path-attributes.ts';
//! ```

/// Import the longest-first rewrite sort.
use crate::source_move_path_lexing::sort_longest_first;
/// Import the folder path helper.
use crate::source_move_path_paths::folder_path_of_placement;
/// Import the path rewrite record.
use crate::source_move_path_types::PathRewrite;
/// Import the shared placement record.
use crate::source_placement::FilePlacement;

/// The `super::` paths one moved file needs rewritten
/// because the sibling each names ends in another target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// superRewritesOf({ source, placements });
/// ```
pub fn super_rewrites_of(
    source: &str,
    placements: &[FilePlacement],
) -> Vec<PathRewrite> {
    let own_option: Option<&FilePlacement> = placements.iter().find(|placement| {
        return format!("src/{}", placement.source) == source
            || source.ends_with(&format!("/{}", placement.source));
    });
    let own: &FilePlacement = match own_option {
        Some(value) => value,
        None => return Vec::new(),
    };
    if own.source.ends_with("/mod.rs") {
        return Vec::new();
    }
    let mut rewrites: Vec<PathRewrite> = Vec::new();
    for sibling in placements {
        if sibling.module == own.module || sibling.source.ends_with("/mod.rs") {
            continue;
        }
        let elsewhere: bool =
            sibling.target_folder != own.target_folder || sibling.shelf != own.shelf;
        if elsewhere {
            rewrites.push(PathRewrite {
                from: format!("super::{}", sibling.module),
                to: format!(
                    "crate::{}::{}",
                    folder_path_of_placement(sibling),
                    sibling.target_module
                ),
                a_whole_path: None,
                a_list_of_every_target_folder: None,
            });
        } else if sibling.module != sibling.target_module {
            rewrites.push(PathRewrite {
                from: format!("super::{}", sibling.module),
                to: format!("super::{}", sibling.target_module),
                a_whole_path: None,
                a_list_of_every_target_folder: None,
            });
        }
    }
    sort_longest_first(&mut rewrites);
    return rewrites;
}
