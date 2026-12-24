//! What:
//!  Converts a composition plan and move options into the apply family's records.
//! Why:
//!  The apply family keeps its own narrow plan shape and ordered text writes,
//!  while the composition plan keeps the shared model shape and insertion order.

/// Import the apply option and plan records.
use crate::source_move_apply_options::{
    ApplyOptions,
    GitContext,
};
/// What:
///  The apply family's own plan records:
///  a carried folder,
///  the allow-list text,
///  a made link,
///  a moved path,
///  a path rewrite,
///  the plan itself,
///  a rewritten file and one text write.
///  Their sibling the composition plan's shared model shape holds the same facts before conversion.
/// Why:
///  the apply steps read these narrow shapes and not the composition records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan: ApplyPlan = { moved, rewritten, texts, allowList };
/// ```
use crate::source_move_apply_plan_types::{
    ApplyCarriedFolder,
    ApplyListText,
    ApplyMadeLink,
    ApplyMovedPath,
    ApplyPathRewrite,
    ApplyPlan,
    ApplyRewrittenFile,
    ApplyText,
};
/// What:
///  `CompositionPlan` is the shared model plan the composition step composed,
///  holding the ordered text writes and move records this module converts.
///  Its sibling `ApplyPlan` is the converted shape the apply family reads.
/// Why:
///  `apply_plan_of` reads one composition plan and answers its apply plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan: CompositionPlan = planOf({ ... });
/// ```
use crate::source_move_composition_plan::CompositionPlan;
/// Import the move option record.
use crate::source_move_model_records::MoveOptions;
/// Import path types for the crate and repository roots.
use std::path::{
    Path,
    PathBuf,
};

/// Convert one composition plan into the apply plan with ordered text writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toApplyPlan(plan);
/// ```
pub fn apply_plan_of(plan: &CompositionPlan) -> ApplyPlan {
    // The shared model plan.
    let model = &plan.write_plan;
    // Every text write in insertion order.
    let mut texts: Vec<ApplyText> = Vec::new();
    for (path, text) in &plan.ordered_texts {
        texts.push(ApplyText {
            path: path.clone(),
            text: text.clone(),
        });
    }
    // Every moved path in apply shape.
    let mut moved: Vec<ApplyMovedPath> = Vec::new();
    for item in &model.moved {
        moved.push(ApplyMovedPath {
            from: item.from.clone(),
            to: item.to.clone(),
        });
    }
    // Every rewritten file in apply shape.
    let mut rewritten: Vec<ApplyRewrittenFile> = Vec::new();
    for item in &model.rewritten {
        rewritten.push(ApplyRewrittenFile {
            path: item.path.clone(),
            lines: item.lines.clone(),
        });
    }
    // The allow-list write, when one exists.
    let allow_list: Option<ApplyListText> = model.allow_list.as_ref().map(|list| {
        return ApplyListText {
            path: list.path.clone(),
            text: list.text.clone(),
        };
    });
    // The published-name list write, when one exists.
    let item_list: Option<ApplyListText> = model.item_list.as_ref().map(|list| {
        return ApplyListText {
            path: list.path.clone(),
            text: list.text.clone(),
        };
    });
    // Every made link in apply shape.
    let mut links_made: Vec<ApplyMadeLink> = Vec::new();
    for link in &model.links_made {
        links_made.push(ApplyMadeLink {
            path: link.path.clone(),
            to: link.to.clone(),
        });
    }
    // Every carried folder in apply shape.
    let mut carried: Vec<ApplyCarriedFolder> = Vec::new();
    for folder in &model.carried {
        carried.push(ApplyCarriedFolder {
            from: folder.from.clone(),
            path_under_src: folder.path_under_src.clone(),
            to: folder.to.clone(),
            under: folder.under.clone(),
        });
    }
    // Every path rewrite in apply shape.
    let mut rewrites: Vec<ApplyPathRewrite> = Vec::new();
    for rewrite in &model.rewrites {
        rewrites.push(ApplyPathRewrite {
            from: rewrite.from.clone(),
            to: rewrite.to.clone(),
            a_whole_path: rewrite.a_whole_path,
            a_list_of_every_target_folder: rewrite.a_list_of_every_target_folder,
        });
    }
    return ApplyPlan {
        source_root: model.source_root.clone(),
        level_take: model.level_take,
        folder_paths: model.folder_paths.clone(),
        moved,
        rewritten,
        texts,
        allow_list,
        item_list,
        removed: model.removed.clone(),
        links_made,
        removed_links: model.removed_links.clone(),
        carried,
        rewrites,
        child_folders: model.child_folders.clone(),
    };
}

/// Build the Git context one move's commands run in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { repositoryRoot: options.repositoryRoot, gitEnvironment: options.gitEnvironment }
/// ```
pub fn git_context_of(options: &MoveOptions) -> GitContext {
    return GitContext {
        repository_root: PathBuf::from(options.repository_root.as_str()),
        environment: options.git_environment.clone(),
    };
}

/// Build the apply options one plan applies under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { crateRoot: options.crateRoot, sourceFolder: options.sourceFolder }
/// ```
pub fn apply_options_of(options: &MoveOptions) -> ApplyOptions {
    return ApplyOptions {
        crate_root: PathBuf::from(options.crate_root.as_str()),
        source_folder: options.source_folder.clone(),
    };
}

/// Borrow a crate root path from a move option record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// options.crateRoot;
/// ```
pub fn crate_root_path(options: &MoveOptions) -> &Path {
    return Path::new(options.crate_root.as_str());
}
