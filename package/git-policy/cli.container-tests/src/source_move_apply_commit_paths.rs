//! What:
//!  Repository path spelling,
//!  emptied folder ordering and staging for the move commit.
//! Why:
//!  The commit names every touched path from the repository root,
//!  stages both ends of each rename once in touch order,
//!  and removes emptied folders deepest first.
//!  Captured from `native-source-folder-move-committing-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // repositoryPath, emptiedFolders, stageEveryPath
//! ```

/// Import the lexical path resolution helper.
use crate::release_smoke_paths::resolve_path;
/// Import the shared Git command boundary and context.
use crate::source_move_apply_commit_paths_git_boundary::commit_git;
/// What:
///  `SourceMoveApplyError` is the failure type every apply step returns,
///  carrying either an authored refusal or an operating-system failure.
///  Its sibling a plain `String` would lose the class name the fixtures compare.
/// Why:
///  the commit-path step returns it when Git refuses the commit or a path cannot be staged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new SourceFolderMoveRefusalError(message);
/// ```
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the narrow Git context record.
use crate::source_move_apply_options::GitContext;
/// Import the narrow path helpers.
use crate::source_move_apply_paths::{
    dirname_text,
    relative_path_spelling,
};
/// Import the plan records and the plan itself.
use crate::source_move_apply_plan_types::{
    ApplyMovedPath,
    ApplyPlan,
};
/// Import the sorted set used to keep each touched path once.
use std::collections::BTreeSet;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `repository_path` spells one crate-relative path from the repository root.
///  Its sibling `Path::join` would keep a crate prefix a Git pathspec never uses.
/// Why:
///  Every Git command names paths relative to the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relative(repositoryRoot, join(crateRoot, path));
/// ```
pub fn repository_path(
    crate_root: &Path,
    repository_root: &Path,
    path: &str,
) -> Result<String, SourceMoveApplyError> {
    // What: The path under the crate resolved lexically.
    // Why: Node's `path.relative` resolves both inputs before comparing them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const full = join(crateRoot, path);
    // ```
    let full: PathBuf =
        resolve_path(crate_root.join(path).as_path()).map_err(SourceMoveApplyError::from_io)?;
    return relative_path_spelling(repository_root, full.as_path());
}

/// What:
///  `emptied_folders` lists the folders a move may empty,
///  deepest first.
///  Its sibling a sorted set would lose the insertion order ties keep.
/// Why:
///  A stop records each removed folder in this order and folds its `uses` child in too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// emptiedFolders({ sourceFolder, moved });
/// ```
pub fn emptied_folders(
    source_folder: &str,
    moved: &[ApplyMovedPath],
) -> Vec<String> {
    // What: Folder spellings in first-seen order.
    // Why: The stable sort below keeps this order for folders of equal depth.
    //
    // In TS you'd write (pseudocode):
    // ```
    // const folders = new Set<string>();
    // ```
    let mut folders: Vec<String> = Vec::new();
    // What: Membership check for folders already seen.
    // Why: A folder named by several moved files is listed once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // folders.has(name);
    // ```
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for path in moved {
        // What: The folder the old path stood in.
        // Why: A folder left empty after the rename is removed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // folders.add(dirname(path.from));
        // ```
        let folder: String = dirname_text(path.from.as_str());
        if seen.insert(folder.clone()) {
            folders.push(folder);
        }
    }
    // What: The source folder and its link child, added even when no moved path named them.
    // Why: The move always tries removing both after its renames.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // folders.add(`src/${sourceFolder}`); folders.add(`src/${sourceFolder}/uses`);
    // ```
    for extra in [
        format!("src/{source_folder}"),
        format!("src/{source_folder}/uses"),
    ] {
        if seen.insert(extra.clone()) {
            folders.push(extra);
        }
    }
    // What: The same folders ordered by decreasing number of slash-separated pieces.
    // Why: A child folder goes before its parent so removal succeeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // list.sort((left, right) => right.split('/').length - left.split('/').length);
    // ```
    folders.sort_by(|left, right| {
        return right.split('/').count().cmp(&left.split('/').count());
    });
    return folders;
}

/// What:
///  `stage_every_path` stages both ends of every rename,
///  each written text and both lists.
///  Its sibling `git add --all` would sweep up paths the move never touched.
/// Why:
///  The commit includes only paths this move wrote,
///  in the order it touched them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stageEveryPath({ options, plan });
/// ```
pub fn stage_every_path(
    crate_root: &Path,
    context: &GitContext,
    plan: &ApplyPlan,
    backend: &dyn crate::source_move_apply_git_command::GitBackend,
) -> Result<(), SourceMoveApplyError> {
    // What: Every touched path in touch order before duplicates disappear.
    // Why: The TypeScript builds the touched list by concatenating each plan section.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const touched = [...plan.moved.map(m => m.to), ...plan.moved.map(m => m.from), ...];
    // ```
    let mut touched: Vec<String> = Vec::new();
    for moved in &plan.moved {
        touched.push(moved.to.clone());
    }
    for moved in &plan.moved {
        touched.push(moved.from.clone());
    }
    for text in &plan.texts {
        touched.push(text.path.clone());
    }
    touched.extend(plan.removed.iter().cloned());
    for made in &plan.links_made {
        touched.push(made.path.clone());
    }
    touched.extend(plan.removed_links.iter().cloned());
    if let Some(allow_list) = plan.allow_list.as_ref() {
        touched.push(allow_list.path.clone());
    }
    if let Some(item_list) = plan.item_list.as_ref() {
        touched.push(item_list.path.clone());
    }
    // What: The touched paths each once, in first-seen order.
    // Why: `git add` receives one pathspec per touched path without repeated entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = [...new Set(touched)];
    // ```
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut paths: Vec<String> = Vec::new();
    for path in touched {
        if seen.insert(path.clone()) {
            paths.push(path);
        }
    }
    // What: The command words naming every touched path.
    // Why: Each path is spelled from the repository root and no bulk flag is passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await git({ options, args: ['add', '--', ...paths] });
    // ```
    let mut args: Vec<String> = Vec::new();
    args.push("add".to_string());
    args.push("--".to_string());
    for path in paths {
        args.push(repository_path(
            crate_root,
            context.repository_root.as_path(),
            path.as_str(),
        )?);
    }
    commit_git(context, args.as_slice(), backend)?;
    return Ok(());
}
