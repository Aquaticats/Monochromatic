//! What:
//!  The rename and link re-aiming step of applying an apply plan.
//! Why:
//!  Links are read before any moves,
//!  a moved link is re-aimed from its old target,
//!  a link serving several target folders is written beside its first copy,
//!  and every made folder,
//!  link and rename is recorded before the disk changes.
//!  Captured from `native-source-folder-move-applying-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const moved of plan.moved) { ... }
//! ```

/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the folder planning and error-kind helpers.
use crate::source_move_apply_folders::{
    answers_with_one_of,
    folders_to_make,
};
/// Import the narrow apply options.
use crate::source_move_apply_options::ApplyOptions;
/// Import the link target resolution helper.
use crate::source_move_apply_paths::resolve_from;
/// Import the plan,
/// moved path and integration trait records.
use crate::source_move_apply_plan_types::{
    ApplyMovedPath,
    ApplyPlan,
    LinkTargetAfterMove,
    LinkTargetRequest,
};
/// Import the undo log record.
use crate::source_move_apply_undo_log::UndoLog;
/// Import the sorted set of moved source paths already handled.
use std::collections::BTreeSet;
/// Import Unix symlink creation.
use std::os::unix::fs::symlink;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `read_link_targets` reads each moved link's target before any link moves.
///  Its sibling reading targets during the move would miss a renamed source path.
/// Why:
///  One link renamed once and created for several targets needs its original target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linkTargets = new Map(); for (const moved of plan.moved) { try { ...readlink... } catch ... }
/// ```
fn read_link_targets(
    crate_root: &Path,
    moved: &[ApplyMovedPath],
) -> Result<std::collections::BTreeMap<String, String>, SourceMoveApplyError> {
    // What: Each moved path's link target when that path is a link.
    // Why: Regular files and missing paths answer no target and stay in the map absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const linkTargets = new Map<string, string>();
    // ```
    let mut targets: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for entry in moved {
        if targets.contains_key(entry.from.as_str()) {
            continue;
        }
        match std::fs::read_link(crate_root.join(entry.from.as_str())) {
            Ok(target) => {
                targets.insert(entry.from.clone(), target.to_string_lossy().into_owned());
            }
            Err(error) => {
                let kinds: [std::io::ErrorKind; 2] = [
                    std::io::ErrorKind::InvalidInput,
                    std::io::ErrorKind::NotFound,
                ];
                if !answers_with_one_of(&error, kinds.as_slice()) {
                    return Err(SourceMoveApplyError::from_io(error));
                }
            }
        }
    }
    return Ok(targets);
}

/// What:
///  `create_write_parent` makes the folder a moved target path needs.
///  Its sibling creating only one level would fail below a new target folder.
/// Why:
///  The TypeScript calls recursive `mkdir(dirname(to))` before every move or link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(dirname(to), { recursive: true });
/// ```
fn create_write_parent(path: &Path) -> Result<(), SourceMoveApplyError> {
    match path.parent() {
        Some(parent) => {
            return std::fs::create_dir_all(parent).map_err(SourceMoveApplyError::from_io);
        }
        None => return Ok(()),
    }
}

/// One plan application's borrowed inputs used while moving a link.
struct LinkMoveContext<'a> {
    /// The plan application options.
    options: &'a ApplyOptions,
    /// The narrow plan.
    plan: &'a ApplyPlan,
    /// The injected link target rule.
    link_targets: &'a dyn LinkTargetAfterMove,
}

/// What:
///  `move_one_link` re-aims one moved link and records its undo step.
///  Its sibling moving a plain file renames without reading or writing a link target.
/// Why:
///  A moved link's relative target changes when its folder or the source root level changes.
fn move_one_link(
    context: &LinkMoveContext<'_>,
    undo: &mut UndoLog,
    moved: &ApplyMovedPath,
    target_spelling: &str,
    renamed: &mut BTreeSet<String>,
) -> Result<(), SourceMoveApplyError> {
    let options: &ApplyOptions = context.options;
    let plan: &ApplyPlan = context.plan;
    let link_targets: &dyn LinkTargetAfterMove = context.link_targets;
    // What: The link's absolute old path.
    // Why: Its folder and existing target resolve before the link moves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const from = join(crateRoot, moved.from);
    // ```
    let from: PathBuf = options.crate_root.join(moved.from.as_str());
    // What: The link's absolute new path.
    // Why: The new target is spelled relative to its new folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const to = join(crateRoot, moved.to);
    // ```
    let to: PathBuf = options.crate_root.join(moved.to.as_str());
    // What: The folder the old link stood in.
    // Why: A relative old target resolves from this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dirname(from);
    // ```
    let old_folder: &Path = from.parent().unwrap_or(Path::new("."));
    // What: The link's resolved old target.
    // Why: The shared link rule reads the folder it pointed at, not the relative spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oldTarget = resolve(dirname(from), target);
    // ```
    let old_target: PathBuf = resolve_from(old_folder, target_spelling)?;
    // What: The re-aimed target spelling for the new link path.
    // Why: Its folder name or the moved source root decides the new relative target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const newTarget = linkTargetAfterTheMove({ oldTarget, newLink: to, ... });
    // ```
    let request: LinkTargetRequest<'_> = LinkTargetRequest {
        old_target: old_target.as_path(),
        new_link: to.as_path(),
        crate_root: options.crate_root.as_path(),
        source_folder: options.source_folder.as_str(),
        source_root: plan.source_root.as_str(),
        level_take: plan.level_take,
        folder_paths: &plan.folder_paths,
    };
    let new_target: String = link_targets.target(&request);
    if renamed.contains(moved.from.as_str()) {
        undo.link(
            moved.from.clone(),
            moved.to.clone(),
            target_spelling.to_string(),
        );
        symlink(new_target.as_str(), to.as_path()).map_err(SourceMoveApplyError::from_io)?;
        return Ok(());
    }
    undo.link(
        moved.from.clone(),
        moved.to.clone(),
        target_spelling.to_string(),
    );
    let in_place: bool = from == to;
    if in_place {
        std::fs::remove_file(from.as_path()).map_err(SourceMoveApplyError::from_io)?;
    }
    symlink(new_target.as_str(), to.as_path()).map_err(SourceMoveApplyError::from_io)?;
    if !in_place {
        std::fs::remove_file(from.as_path()).map_err(SourceMoveApplyError::from_io)?;
    }
    renamed.insert(moved.from.clone());
    return Ok(());
}

/// What:
///  `apply_moved_paths` performs every rename and link re-aiming in plan order.
///  Its sibling `apply_plan` runs the later text and folder steps after this one.
/// Why:
///  Every target folder a rename needs is made and recorded before the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const moved of plan.moved) { ... }
/// ```
pub fn apply_moved_paths(
    options: &ApplyOptions,
    plan: &ApplyPlan,
    undo: &mut UndoLog,
    link_targets: &dyn LinkTargetAfterMove,
) -> Result<(), SourceMoveApplyError> {
    let targets: std::collections::BTreeMap<String, String> =
        read_link_targets(options.crate_root.as_path(), plan.moved.as_slice())?;
    let mut renamed: BTreeSet<String> = BTreeSet::new();
    for moved in &plan.moved {
        // What: Each folder the target path needs that does not stand yet.
        // Why: Every created folder is recorded so a stop can remove it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const folder of await foldersToMake({ crateRoot, path: moved.to })) undo.folderMade({ path: folder });
        // ```
        for folder in folders_to_make(options.crate_root.as_path(), moved.to.as_str())? {
            undo.folder_made(folder);
        }
        let from: PathBuf = options.crate_root.join(moved.from.as_str());
        let to: PathBuf = options.crate_root.join(moved.to.as_str());
        create_write_parent(to.as_path())?;
        if let Some(target_spelling) = targets.get(moved.from.as_str()) {
            let context: LinkMoveContext<'_> = LinkMoveContext {
                options,
                plan,
                link_targets,
            };
            move_one_link(
                &context,
                undo,
                moved,
                target_spelling.as_str(),
                &mut renamed,
            )?;
            continue;
        }
        // What: The rename step recorded before the disk rename.
        // Why: The TypeScript records it first, and the captured failed-rename case shows that order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // undo.rename({ from: moved.from, to: moved.to }); await rename(from, to);
        // ```
        undo.rename(moved.from.clone(), moved.to.clone());
        std::fs::rename(from.as_path(), to.as_path()).map_err(SourceMoveApplyError::from_io)?;
        renamed.insert(moved.from.clone());
    }
    return Ok(());
}
