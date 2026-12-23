//! What:
//!  Concrete text collaborators,
//!  link target rule and disagreement detector.
//! Why:
//!  The new-text pass widens,
//!  drops parents and rewrites the crate root through this boundary,
//!  while plan application re-aims links and checks spellings here.

/// Import sorted maps and sets for widening inputs.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import the new-text collaborator trait and requests.
use crate::source_move_path_new_text_types::{
    CrateRootTextRequest,
    MoveTextCollaborators,
    WidenRequest,
    WideningAnswer,
};
/// Import the crate-root text planner and parent dropper.
use crate::source_move_index_crate_root_reexports::drop_one_parent;
/// What:
///  `the_crate_roots_text_of` rewrites the crate root files' text after a move,
///  and `TheCrateRootsTextOfInput` is the input that rewrite reads.
///  Their sibling `drop_one_parent` drops one `super::` level instead.
/// Why:
///  the new-text pass asks this transform for every crate root file it rewrites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = theCrateRootsTextOf({ ... });
/// ```
use crate::source_move_index_crate_roots_text::{
    TheCrateRootsTextOfInput,
    the_crate_roots_text_of,
};
/// Import the leaving record and index error family.
use crate::source_move_index_types::{
    LeavingFiles as IndexLeavingFiles,
    SourceMoveIndexError as IndexError,
};
/// Import the path error and record family.
use crate::source_move_path_types::{
    CarriedFolder as PathCarriedFolder,
    PathRewrite as PathSpellingRewrite,
    SourceMovePathError,
    SourceMovePathRefusal,
    Widened as PathWidened,
    WidenedField as PathWidenedField,
};
/// Import the visibility text widener and records.
use crate::source_move_visibility_types::WidenedField as VisibilityWidenedField;
/// What:
///  `widened_text_of` widens the text of one file for the items a user reaches from another folder,
///  and `WidenedTextInput` is the input that widening reads.
///  Their sibling `ConcreteTextCollaborators` is the trait object the pass calls.
/// Why:
///  the concrete collaborator widens one file's text through this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await widenedTextOf({ ... });
/// ```
use crate::source_move_visibility_widened_text::{
    WidenedTextInput,
    widened_text_of,
};
/// Import the apply plan traits and records.
use crate::source_move_apply_plan_types::{
    ApplyCarriedFolder,
    ApplyPathRewrite,
    DisagreementRequest,
    LinkTargetAfterMove,
    LinkTargetRequest,
    TextDisagreements,
};
/// Import the link target rule and disagreement detector.
use crate::source_move_model_path_of_each_move::{
    LinkTargetAfterTheMoveInput,
    link_target_after_the_move,
};
/// What:
///  `spellings_that_disagree` answers one refusal sentence per path a file writes two ways,
///  and `SpellingsThatDisagreeInput` is what that check reads.
///  Their sibling `the_new_text_of_every_file` rewrites text rather than refusing a spelling.
/// Why:
///  the disagreement collaborator refuses a file that writes one moved folder two ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusals = spellingsThatDisagree({ ... });
/// ```
use crate::source_move_path_folder_twice::{
    SpellingsThatDisagreeInput,
    spellings_that_disagree,
};

/// What:
///  Connects the new-text pass to widening,
///  parent dropping and crate-root text.
/// Why:
///  The new-text pass calls these three sibling transforms at fixed points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { widen, dropOneParent, crateRootText }
/// ```
pub struct ConcreteTextCollaborators;

/// What:
///  `impl MoveTextCollaborators for ConcreteTextCollaborators` makes the new-text pass call the real widening,
///  parent-dropping and crate-root transforms.
/// Why:
///  the new-text pass takes a `&dyn MoveTextCollaborators`,
///  and production passes this value at its three fixed points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConcreteTextCollaborators implements MoveTextCollaborators { ... }
/// ```
impl MoveTextCollaborators for ConcreteTextCollaborators {
    /// Widen the items a user reaches from another target folder.
    fn widen(
        &self,
        request: WidenRequest<'_>,
    ) -> Result<WideningAnswer, SourceMovePathError> {
        // The folder map in lookup form.
        let folder_of: BTreeMap<String, String> = request.folder_of.iter().cloned().collect();
        // The old source text in lookup form.
        let old_source_text: BTreeMap<String, String> =
            request.old_source_text.iter().cloned().collect();
        // The moved source set, when a partial file move supplies one.
        let moved_sources: Option<BTreeSet<String>> = request
            .moved_sources
            .map(|sources| return sources.iter().cloned().collect());
        // What the visibility widener answered.
        let widened = widened_text_of(WidenedTextInput {
            text: request.text,
            source: request.source,
            target_folder: request.placement.target_folder.as_str(),
            folder_of: &folder_of,
            old_source_text: &old_source_text,
            moved_sources: moved_sources.as_ref(),
        });
        // Each widened item in the path family's shape.
        let items: Vec<PathWidened> = widened
            .widened
            .into_iter()
            .map(|found| {
                return PathWidened {
                    file: found.file,
                    line: found.line,
                    item: found.item,
                    used_by: found.used_by,
                    folder: found.folder,
                };
            })
            .collect();
        // Each widened field in the path family's shape.
        let fields: Vec<PathWidenedField> = widened
            .fields
            .into_iter()
            .map(|field| {
                let VisibilityWidenedField {
                    file,
                    line,
                    type_name,
                } = field;
                return PathWidenedField {
                    file,
                    line,
                    field_type: type_name,
                };
            })
            .collect();
        return Ok(WideningAnswer {
            text: widened.text,
            widened: items,
            fields,
        });
    }

    /// Remove one parent step from include and path attributes when the level goes.
    fn drop_one_parent(
        &self,
        text: &str,
        path: &str,
    ) -> String {
        return drop_one_parent(text, path);
    }

    /// Rewrite the crate root's own module declarations.
    fn crate_root_text(
        &self,
        request: CrateRootTextRequest<'_>,
    ) -> Result<String, SourceMovePathError> {
        // The leaving files record, when some files leave and the folder stays.
        let leaving: Option<IndexLeavingFiles> = request.leaving_sources.map(|sources| {
            return IndexLeavingFiles {
                folder: request.old_folder.to_string(),
                folder_name: request.old_folder.to_string(),
                sources: sources.to_vec(),
                modules: Vec::new(),
                the_folder_goes: false,
            };
        });
        // The crate-root text planner input.
        let input = TheCrateRootsTextOfInput {
            text: request.text,
            crate_root: request.crate_root,
            old_folder: request.old_folder,
            placements: request.placements,
            group: request.group,
            the_folder_goes: request.the_folder_goes,
            leaving_files: leaving.as_ref(),
        };
        return the_crate_roots_text_of(&input).map_err(|error| match error {
            IndexError::Refusal(message) => {
                return SourceMovePathError::Refusal(SourceMovePathRefusal { message });
            }
            IndexError::Io(found) => return SourceMovePathError::Io(found),
            other => {
                return SourceMovePathError::Refusal(SourceMovePathRefusal {
                    message: other.message(),
                });
            }
        });
    }
}

/// What:
///  Connects plan application's link re-aiming seam to the path rule.
/// Why:
///  A moved link's new target depends on where its old target landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { target: (request) => linkTargetAfterTheMove(request) }
/// ```
pub struct ConcreteLinkTargets;

/// What:
///  `impl LinkTargetAfterMove for ConcreteLinkTargets` makes a moved link's new target come from the path rule.
/// Why:
///  plan application takes a `&dyn LinkTargetAfterMove`,
///  and production passes this value so every re-aimed link uses one spelling rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConcreteLinkTargets implements LinkTargetAfterMove { ... }
/// ```
impl LinkTargetAfterMove for ConcreteLinkTargets {
    /// Answer the relative target spelling for a moved link.
    fn target(
        &self,
        request: &LinkTargetRequest<'_>,
    ) -> String {
        // The old absolute target as text.
        let old_target: String = request.old_target.to_string_lossy().into_owned();
        // The new absolute link path as text.
        let new_link: String = request.new_link.to_string_lossy().into_owned();
        // The absolute crate root as text.
        let crate_root: String = request.crate_root.to_string_lossy().into_owned();
        return link_target_after_the_move(
            &LinkTargetAfterTheMoveInput {
                old_target: old_target.as_str(),
                new_link: new_link.as_str(),
                crate_root: crate_root.as_str(),
                source_folder: request.source_folder,
                source_root: request.source_root,
                level_take: request.level_take,
                folder_paths: request.folder_paths,
            },
        );
    }
}

/// What:
///  Connects plan application's disagreement seam to the spelling detector.
/// Why:
///  A file that writes one moved folder two ways is refused before writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { disagreeing: (request) => spellingsThatDisagree(request) }
/// ```
pub struct ConcreteTextDisagreements;

/// What:
///  `impl TextDisagreements for ConcreteTextDisagreements` makes plan application's disagreement seam call the spelling detector.
/// Why:
///  plan application takes a `&dyn TextDisagreements`,
///  and production passes this value so a file writing one folder two ways is refused before writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConcreteTextDisagreements implements TextDisagreements { ... }
/// ```
impl TextDisagreements for ConcreteTextDisagreements {
    /// Answer one refusal sentence per path the file writes two ways.
    fn disagreeing(
        &self,
        request: &DisagreementRequest<'_>,
    ) -> Vec<String> {
        // Each carried folder in the path family's shape.
        let mut carried: Vec<PathCarriedFolder> = Vec::new();
        for folder in request.carried {
            let ApplyCarriedFolder {
                from,
                path_under_src,
                to,
                under,
            } = folder;
            carried.push(PathCarriedFolder {
                from: from.clone(),
                path_under_src: path_under_src.clone(),
                to: to.clone(),
                under: under.clone(),
            });
        }
        // Each rewrite in the path family's shape.
        let mut rewrites: Vec<PathSpellingRewrite> = Vec::new();
        for rewrite in request.rewrites {
            let ApplyPathRewrite {
                from,
                to,
                a_whole_path,
                a_list_of_every_target_folder,
            } = rewrite;
            rewrites.push(PathSpellingRewrite {
                from: from.clone(),
                to: to.clone(),
                a_whole_path: *a_whole_path,
                a_list_of_every_target_folder: *a_list_of_every_target_folder,
            });
        }
        // The child folder names in set iteration order.
        let child_folders: Vec<String> = request.child_folders.iter().cloned().collect();
        return spellings_that_disagree(&SpellingsThatDisagreeInput {
            path: request.path,
            before: request.before,
            after: request.after,
            carried: carried.as_slice(),
            rewrites: rewrites.as_slice(),
            source_root: request.source_root,
            child_folders: child_folders.as_slice(),
        });
    }
}
