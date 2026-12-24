//! What:
//!  The text,
//!  list,
//!  removal,
//!  emptied-folder and `uses` link steps of applying a plan.
//! Why:
//!  Each step reads the before text or link target before changing disk,
//!  records the change in the undo log first,
//!  and lets only the answer errors the TypeScript tolerates pass.
//!  Captured from `native-source-folder-move-applying-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // text writes, allow lists, removed paths, emptied folders, links made and removed
//! ```

/// Import the repo emptied-folder ordering.
use crate::source_move_apply_commit_paths::emptied_folders;
/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the folder planning and presence helpers.
use crate::source_move_apply_folders::{
    folders_to_make,
    is_there,
};
/// Import the narrow apply options.
use crate::source_move_apply_options::ApplyOptions;
/// Import the relative link spelling helper.
use crate::source_move_apply_paths::relative_path_spelling;
/// Import the narrow plan and disagreement records.
use crate::source_move_apply_plan_types::{
    ApplyPlan,
    DisagreementRequest,
    TextDisagreements,
};
/// Import the current-text reader.
use crate::source_move_apply_texts::text_or_nothing;
/// Import the undo log record.
use crate::source_move_apply_undo_log::UndoLog;
/// Import Unix symlink creation.
use std::os::unix::fs::symlink;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `apply_text_writes` checks each planned text for spelling disagreement then writes it.
///  Its sibling writing without the check would leave a file naming one path two ways.
/// Why:
///  A file that names one moved path as two spellings is refused before it is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [path, text] of plan.texts) { const before = await textOrNothing(...); if (...) throw ...; undo.write(...); await writeFile(...); }
/// ```
pub fn apply_text_writes(
    crate_root: &Path,
    plan: &ApplyPlan,
    undo: &mut UndoLog,
    disagreements: &dyn TextDisagreements,
) -> Result<(), SourceMoveApplyError> {
    for text in &plan.texts {
        // What: The absolute path of the file being written.
        // Why: Both the current-text read and the write target this one path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // join(crateRoot, path);
        // ```
        let path: PathBuf = crate_root.join(text.path.as_str());
        let before: Option<String> = text_or_nothing(path.as_path())?;
        if let Some(before_text) = before.as_ref() {
            let request: DisagreementRequest<'_> = DisagreementRequest {
                path: text.path.as_str(),
                before: before_text.as_str(),
                after: text.text.as_str(),
                carried: plan.carried.as_slice(),
                rewrites: plan.rewrites.as_slice(),
                source_root: plan.source_root.as_str(),
                child_folders: &plan.child_folders,
            };
            let messages: Vec<String> = disagreements.disagreeing(&request);
            if !messages.is_empty() {
                return Err(SourceMoveApplyError::refusal(messages.join(" ")));
            }
        }
        undo.write(text.path.clone(), before);
        std::fs::write(path.as_path(), text.text.as_str())
            .map_err(SourceMoveApplyError::from_io)?;
    }
    return Ok(());
}

/// What:
///  `write_one_list` reads a list's before text,
///  records it and writes its new text.
///  Its sibling writing a missing list without its parent would fail differently.
/// Why:
///  Both owned lists are written the same way as planned text files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = await textOrNothing(...); undo.write({ path, ...(before === sentinel ? {} : { before }) }); await writeFile(...);
/// ```
fn write_one_list(
    crate_root: &Path,
    path_text: &str,
    text: &str,
    undo: &mut UndoLog,
) -> Result<(), SourceMoveApplyError> {
    let full: PathBuf = crate_root.join(path_text);
    let before: Option<String> = text_or_nothing(full.as_path())?;
    undo.write(path_text.to_string(), before);
    return std::fs::write(full.as_path(), text).map_err(SourceMoveApplyError::from_io);
}

/// What:
///  `apply_lists` writes the allow list and published-name list when the plan carries them.
///  Its sibling a loop over an array keeps their fixed order.
/// Why:
///  Both lists are outside the text map and are written after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const list of [plan.allowList, plan.itemList]) { if (list === undefined) continue; ... }
/// ```
pub fn apply_lists(
    crate_root: &Path,
    plan: &ApplyPlan,
    undo: &mut UndoLog,
) -> Result<(), SourceMoveApplyError> {
    if let Some(allow_list) = plan.allow_list.as_ref() {
        write_one_list(
            crate_root,
            allow_list.path.as_str(),
            allow_list.text.as_str(),
            undo,
        )?;
    }
    if let Some(item_list) = plan.item_list.as_ref() {
        write_one_list(
            crate_root,
            item_list.path.as_str(),
            item_list.text.as_str(),
            undo,
        )?;
    }
    return Ok(());
}

/// What:
///  `apply_removed_files` records each removed path's before text and unlinks it.
///  Its sibling removing without recording would lose the old index on a stop.
/// Why:
///  An already absent path is treated as written back with no text and its removal ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const path of plan.removed) { const before = await textOrNothing(...); undo.write(...); try { await unlink(...); } catch (e) { if (!ENOENT) throw e; } }
/// ```
pub fn apply_removed_files(
    crate_root: &Path,
    plan: &ApplyPlan,
    undo: &mut UndoLog,
) -> Result<(), SourceMoveApplyError> {
    for path_text in &plan.removed {
        let full: PathBuf = crate_root.join(path_text.as_str());
        let before: Option<String> = text_or_nothing(full.as_path())?;
        undo.write(path_text.clone(), before);
        match std::fs::remove_file(full.as_path()) {
            Ok(()) => {}
            Err(error) => {
                if error.kind() != std::io::ErrorKind::NotFound {
                    return Err(SourceMoveApplyError::from_io(error));
                }
            }
        }
    }
    return Ok(());
}

/// What:
///  `apply_emptied_folders` removes each emptied folder deepest first when it stands.
///  Its sibling removing a non-empty folder would stop the move instead of keeping it.
/// Why:
///  The move records a removed folder before it tries and tolerates a folder still holding files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const folder of emptiedFolders({ sourceFolder, moved })) { if (!await isThere(...)) continue; undo.folderRemoved({ path: folder }); try { await rmdir(...); } catch (e) { if (!['ENOTEMPTY','EEXIST','ENOENT'].includes(e.code)) throw e; } }
/// ```
pub fn apply_emptied_folders(
    options: &ApplyOptions,
    plan: &ApplyPlan,
    undo: &mut UndoLog,
) -> Result<(), SourceMoveApplyError> {
    let folders: Vec<String> =
        emptied_folders(options.source_folder.as_str(), plan.moved.as_slice());
    for folder in folders {
        let full: PathBuf = options.crate_root.join(folder.as_str());
        if !is_there(full.as_path())? {
            continue;
        }
        undo.folder_removed(folder.clone());
        match std::fs::remove_dir(full.as_path()) {
            Ok(()) => {}
            Err(error) => {
                let tolerated: bool = matches!(
                    error.kind(),
                    std::io::ErrorKind::DirectoryNotEmpty
                        | std::io::ErrorKind::AlreadyExists
                        | std::io::ErrorKind::NotFound
                );
                if !tolerated {
                    return Err(SourceMoveApplyError::from_io(error));
                }
            }
        }
    }
    return Ok(());
}

/// What:
///  `apply_links_made` creates each planned `uses` link relative to its own folder.
///  Its sibling an absolute target would break when the tree moves.
/// Why:
///  A created link points at its folder as an absolute target spelled relative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const made of plan.linksMade) { ... await symlink(relative(dirname(at), join(crateRoot, 'src', made.to)), at, 'dir'); }
/// ```
pub fn apply_links_made(
    crate_root: &Path,
    plan: &ApplyPlan,
    undo: &mut UndoLog,
) -> Result<(), SourceMoveApplyError> {
    for made in &plan.links_made {
        for folder in folders_to_make(crate_root, made.path.as_str())? {
            undo.folder_made(folder);
        }
        // What: The link's absolute path.
        // Why: Its parent creates the folder and receives the symlink.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = join(crateRoot, made.path);
        // ```
        let at: PathBuf = crate_root.join(made.path.as_str());
        when_parent_missing_create(at.as_path())?;
        undo.link_made(made.path.clone());
        let parent: &Path = at.parent().unwrap_or(crate_root);
        let target: PathBuf = crate_root.join("src").join(made.to.as_str());
        let spelling: String = relative_path_spelling(parent, target.as_path())?;
        symlink(spelling.as_str(), at.as_path()).map_err(SourceMoveApplyError::from_io)?;
    }
    return Ok(());
}

/// What:
///  `when_parent_missing_create` creates a path's parent folder recursively.
///  Its sibling `create_dir_all` would fail if the parent path is absent from a relative spelling.
/// Why:
///  A link's parent is created before the link is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(dirname(at), { recursive: true });
/// ```
fn when_parent_missing_create(path: &Path) -> Result<(), SourceMoveApplyError> {
    match path.parent() {
        Some(parent) => {
            return std::fs::create_dir_all(parent).map_err(SourceMoveApplyError::from_io);
        }
        None => return Ok(()),
    }
}

/// What:
///  `apply_removed_links` reads each removed link's target,
///  records it and unlinks the link.
///  Its sibling ignoring a missing link would differ from the TypeScript readlink failure.
/// Why:
///  A stop writes the link back with the exact target spelling it held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const path of plan.removedLinks) { const at = join(crateRoot, path); undo.linkRemoved({ path, target: await readlink(at) }); await unlink(at); }
/// ```
pub fn apply_removed_links(
    crate_root: &Path,
    plan: &ApplyPlan,
    undo: &mut UndoLog,
) -> Result<(), SourceMoveApplyError> {
    for path_text in &plan.removed_links {
        let at: PathBuf = crate_root.join(path_text.as_str());
        let target: String = std::fs::read_link(at.as_path())
            .map_err(SourceMoveApplyError::from_io)?
            .to_string_lossy()
            .into_owned();
        undo.link_removed(path_text.clone(), target);
        std::fs::remove_file(at.as_path()).map_err(SourceMoveApplyError::from_io)?;
    }
    return Ok(());
}
