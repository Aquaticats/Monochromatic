//! What:
//!  One file's text with every path that names the moved folder rewritten,
//!  which is the move's single rewriting pass.
//! Why:
//!  The rewrite order matters:
//!  include literals first,
//!  then attribute and `super::` paths,
//!  then module pairs,
//!  then the folder's own crate path last.
//!  Captured from `native-source-folder-move-rewriting-a-files-text.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { rewriteText } from './native-source-folder-move-rewriting-a-files-text.ts';
//! ```

/// Import the text replacements and use-name keeping.
use crate::source_move_path_folder_twice::{
    replace_whole_path,
    use_names_kept,
};
/// Import the linear matchers.
use crate::source_move_path_lexing::{
    AfterRule,
    BeforeRule,
    after_js_spaces,
    replace_all_literal,
    replace_matches,
    starts_with_at,
};
/// Import path helpers.
use crate::source_move_path_paths::{
    dirname,
    folder_path_of_placement,
    module_path_of,
    relative_path,
};
/// Import the path rewrite record.
use crate::source_move_path_types::PathRewrite;
/// Import the shared placement record.
use crate::source_placement::FilePlacement;

/// The inputs one file's single rewriting pass takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RewriteTextInput = { text: string; folder: string; sourceFolder?: string; placements: readonly FilePlacement[]; paths: readonly PathRewrite[]; reexports?: readonly PathRewrite[]; superRewrites?: readonly PathRewrite[]; pathAttributes?: readonly PathRewrite[]; includes?: ReadonlyMap<string, string>; bracedUses?: readonly PathRewrite[]; declaredPairs?: readonly PathRewrite[]; bareFolder: boolean; theFolderGoes?: boolean; namesEveryTargetFolder?: boolean };
/// ```
pub struct RewriteTextInput<'a> {
    /// The file's own text.
    pub text: &'a str,
    /// The old folder's name.
    pub folder: &'a str,
    /// The source root's own folder,
    /// defaulting to the old folder.
    pub source_folder: Option<&'a str>,
    /// The files the move places.
    pub placements: &'a [FilePlacement],
    /// The path rewrites the move writes.
    pub paths: &'a [PathRewrite],
    /// The rewrites a re-exported name takes.
    pub reexports: Option<&'a [PathRewrite]>,
    /// The rewrites a `super::` path takes.
    pub super_rewrites: Option<&'a [PathRewrite]>,
    /// The rewrites a `#[path]` value takes.
    pub path_attributes: Option<&'a [PathRewrite]>,
    /// The include paths the file writes,
    /// with their new spellings.
    pub includes: Option<&'a [(String, String)]>,
    /// The rewrites a braced `use` item's prefix takes.
    pub braced_uses: Option<&'a [PathRewrite]>,
    /// The declared `#[path]` module pairs.
    pub declared_pairs: Option<&'a [PathRewrite]>,
    /// Whether the folder's own bare name is rewritten.
    pub bare_folder: bool,
    /// Whether the move carries the folder away,
    /// defaulting to true.
    pub the_folder_goes: Option<bool>,
    /// Whether the file names every target folder,
    /// defaulting to false.
    pub names_every_target_folder: Option<bool>,
}

/// What:
///  `or_empty` answers the given rewrite list or an empty list when none was given.
/// Why:
///  an optional list of rewrites then reads the same as a list that stands empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// items ?? [];
/// ```
fn or_empty<'a>(items: Option<&'a [PathRewrite]>) -> &'a [PathRewrite] {
    return items.unwrap_or(&[]);
}

/// What:
///  `replace_include_macro` replaces one include macro's quoted literal wherever it stands in a text.
/// Why:
///  an include path moves with the file it names while the rest of the line stays as written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(`${macroName}("${named}")`, `${macroName}("${rewritten}")`);
/// ```
fn replace_include_macro(
    text: &str,
    macro_name: &str,
    named: &str,
    rewritten: &str,
) -> String {
    let bytes: &[u8] = text.as_bytes();
    let mut out: String = String::new();
    let mut copy_from: usize = 0;
    let mut at: usize = 0;
    while at < bytes.len() {
        if !starts_with_at(text, at, macro_name) {
            at += 1;
            continue;
        }
        let mut quote_at: usize = at + macro_name.len();
        if bytes.get(quote_at) != Some(&b'(') {
            at += 1;
            continue;
        }
        quote_at = after_js_spaces(text, quote_at + 1);
        if bytes.get(quote_at) != Some(&b'"') {
            at += 1;
            continue;
        }
        let path_start: usize = quote_at + 1;
        if !starts_with_at(text, path_start, named) {
            at += 1;
            continue;
        }
        let close: usize = path_start + named.len();
        if bytes.get(close) != Some(&b'"') {
            at += 1;
            continue;
        }
        out.push_str(&text[copy_from..quote_at]);
        out.push('"');
        out.push_str(rewritten);
        out.push('"');
        at = close + 1;
        copy_from = at;
    }
    out.push_str(&text[copy_from..]);
    return out;
}

/// What:
///  `one_path` rewrites one path in a text under the move's whole-path rules,
///  skipping a page-list rewrite when the file names no target folder.
/// Why:
///  a whole path is replaced only at its boundary and a list of folders only where the file names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.aListOfEveryTargetFolder && !namesEveryTargetFolder ? text : replaceMatches(...);
/// ```
fn one_path(
    text: &str,
    path: &PathRewrite,
    names_every_target_folder: bool,
) -> String {
    if path.a_list_of_every_target_folder == Some(true) && !names_every_target_folder {
        return text.to_string();
    }
    if path.a_whole_path != Some(true) {
        return replace_whole_path(text, &path.from, &path.to);
    }
    return replace_matches(
        text,
        &path.from,
        &path.to,
        BeforeRule::WholeRewrite,
        AfterRule::WholeRewrite,
        false,
    );
}

/// What:
///  `apply_paths` applies one list of path rewrites after another to a text.
/// Why:
///  the rewrites stand in the planner's order and each sees the previous answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let next = text; for (const list of lists) for (const path of list) next = onePath(next, path, namesEveryTargetFolder);
/// ```
fn apply_paths(
    text: &str,
    lists: &[&[PathRewrite]],
    names_every_target_folder: bool,
) -> String {
    let mut next: String = text.to_string();
    for list in lists {
        for path in *list {
            next = one_path(&next, path, names_every_target_folder);
        }
    }
    return next;
}

/// What:
///  `pairs_of` rewrites the module pairs a moved file's `crate::` paths write.
/// Why:
///  a path naming the folder and its module changes when the module lands in a target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const placement of placements) stepped = applyPaths(stepped, [`${folder}::${module}`, `${placement.target_folder}::${module}`], ...);
/// ```
fn pairs_of(
    stepped: &str,
    input: &RewriteTextInput<'_>,
    folder_goes: bool,
) -> String {
    let folder: &str = input.folder;
    let source_folder: &str = input.source_folder.unwrap_or(input.folder);
    let mut pairs: String = stepped.to_string();
    for placement in input.placements {
        if !folder_goes && placement.source == placement.target {
            continue;
        }
        let nested: String = relative_path(source_folder, &dirname(&placement.source));
        let named: String = if nested.is_empty() {
            placement.module.clone()
        } else {
            let parent: String = nested.split('/').collect::<Vec<&str>>().join("::");
            format!("{parent}::{}", placement.module)
        };
        let from: String = format!("{folder}::{named}");
        pairs = replace_matches(
            &pairs,
            &from,
            &module_path_of(placement),
            BeforeRule::Name,
            AfterRule::Name,
            false,
        );
    }
    for declared in or_empty(input.declared_pairs) {
        pairs = replace_whole_path(&pairs, &declared.from, &declared.to);
    }
    return pairs;
}

/// The rewritten text of one file,
/// with every module path and source path the moved folder's names stand for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rewriteText({ text, folder, sourceFolder, placements, paths, reexports, superRewrites, pathAttributes, includes, bracedUses, declaredPairs, bareFolder, theFolderGoes, namesEveryTargetFolder });
/// ```
pub fn rewrite_text(input: &RewriteTextInput<'_>) -> String {
    let folder: &str = input.folder;
    let folder_goes: bool = input.the_folder_goes.unwrap_or(true);
    let names_every: bool = input.names_every_target_folder.unwrap_or(false);
    let mut next: String = use_names_kept(input.text, folder, input.placements);
    if let Some(includes) = input.includes {
        for (named, rewritten) in includes {
            for macro_name in ["include_str!", "include_bytes!", "include!"] {
                next = replace_include_macro(&next, macro_name, named, rewritten);
            }
        }
    }
    let path_attributes: &[PathRewrite] = or_empty(input.path_attributes);
    let super_rewrites: &[PathRewrite] = or_empty(input.super_rewrites);
    let braced_uses: &[PathRewrite] = or_empty(input.braced_uses);
    let reexports: &[PathRewrite] = or_empty(input.reexports);
    next = apply_paths(
        &next,
        &[path_attributes, super_rewrites, input.paths],
        names_every,
    );
    next = apply_paths(
        &next,
        &[braced_uses, path_attributes, super_rewrites, input.paths],
        names_every,
    );
    next = pairs_of(&next, input, folder_goes);
    for path in reexports {
        next = replace_whole_path(&next, &path.from, &path.to);
    }
    let first_option: Option<&FilePlacement> = input.placements.first();
    if folder_goes
        && let Some(first) = first_option
        && input
            .placements
            .iter()
            .all(|one| return one.target_folder == first.target_folder && one.shelf == first.shelf)
    {
        let target_path: String = folder_path_of_placement(first);
        next = replace_all_literal(
            &next,
            &format!("crate::{folder}::"),
            &format!("crate::{target_path}::"),
        );
        next = replace_matches(
            &next,
            &format!("{folder}::"),
            &format!("{target_path}::"),
            BeforeRule::Colon,
            AfterRule::None,
            false,
        );
        if input.bare_folder {
            next = replace_all_literal(
                &next,
                &format!("`{folder}`"),
                &format!("`{}`", first.target_folder),
            );
        }
    }
    return next;
}
