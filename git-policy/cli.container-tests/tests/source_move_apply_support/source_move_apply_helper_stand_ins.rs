//! What:
//!  Native stand-ins for the two shared helpers outside this port group.
//! Why:
//!  `linkTargetAfterTheMove` and `spellingsThatDisagree` belong to other port families,
//!  so tests inject reference stand-ins through the typed integration traits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // linkTargetAfterTheMove(...); spellingsThatDisagree(...);
//! ```

/// Import the relative path spelling helper.
use git_policy_cli_container_tests::source_move_apply_paths::relative_path_spelling;
/// Import the link target request and trait.
use git_policy_cli_container_tests::source_move_apply_plan_types::{
    DisagreementRequest,
    LinkTargetAfterMove,
    LinkTargetRequest,
    TextDisagreements,
};
/// Import JSON values for captured integration records.
use serde_json::Value;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Remove the source root level from a path spelling as the shared link helper does.
fn without_level(
    path: &str,
    source_root: &str,
) -> String {
    // What: The crate-relative prefix with `src/` and the source root.
    // Why: A path from the crate root carries one more level than a path under `src/`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const underSrc = `src/${sourceRoot}/`;
    // ```
    let under_src: String = format!("src/{source_root}/");
    if let Some(rest) = path.strip_prefix(under_src.as_str()) {
        return format!("src/{rest}");
    }
    // What: The source root prefix without the crate's `src/`.
    // Why: A path already under `src/` only carries this one prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `${sourceRoot}/`;
    // ```
    let prefix: String = format!("{source_root}/");
    if let Some(rest) = path.strip_prefix(prefix.as_str()) {
        return rest.to_string();
    }
    return path.to_string();
}

/// The reference link target rule the capture used,
/// kept as a test stand-in.
pub struct ReferenceLinkTargets;

impl LinkTargetAfterMove for ReferenceLinkTargets {
    /// Answer the link target relative to the new link folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// linkTargetAfterTheMove({ oldTarget, newLink, crateRoot, sourceFolder, sourceRoot, levelTake, folderPaths });
    /// ```
    fn target(
        &self,
        request: &LinkTargetRequest<'_>,
    ) -> String {
        let under_crate: String = relative_path_spelling(request.crate_root, request.old_target)
            .expect("old target relative spelling");
        let moved_folder: String = format!("src/{}", request.source_folder);
        let inside: bool = under_crate == moved_folder
            || under_crate.starts_with(format!("{moved_folder}/").as_str());
        let new_relative: String = relative_path_spelling(request.crate_root, request.new_link)
            .expect("new link relative spelling");
        let spelled: String = match new_relative.rsplit('/').next() {
            Some(last) => last.to_string(),
            None => String::new(),
        };
        // What: The folder the link points at after the move as an absolute path.
        // Why: A link inside the move follows its target folder's new path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folder = insideTheMove ? join(crateRoot, 'src', folderPaths.get(spelled) ?? spelled) : join(crateRoot, ...);
        // ```
        let folder: PathBuf = if inside {
            let target_folder: String = match request.folder_paths.get(spelled.as_str()) {
                Some(found) => found.clone(),
                None => spelled,
            };
            request.crate_root.join("src").join(target_folder)
        } else {
            let adjusted: String = if request.level_take {
                without_level(under_crate.as_str(), request.source_root)
            } else {
                under_crate
            };
            request.crate_root.join(adjusted)
        };
        let new_folder: &Path = match request.new_link.parent() {
            Some(found) => found,
            None => Path::new("."),
        };
        return relative_path_spelling(new_folder, folder.as_path())
            .expect("new link target spelling");
    }
}

/// A scripted disagreement checker answering the messages captured for one file path.
pub struct ScriptedDisagreements {
    /// Messages keyed by file path.
    messages: std::collections::BTreeMap<String, Vec<String>>,
}

impl ScriptedDisagreements {
    /// Build the checker from the case's optional integration records.
    pub fn from_input(input: &Value) -> Self {
        let mut messages: std::collections::BTreeMap<String, Vec<String>> =
            std::collections::BTreeMap::new();
        if let Some(table) = input["integration"]["disagreementMessages"].as_object() {
            for (path, list) in table {
                let mut texts: Vec<String> = Vec::new();
                if let Some(entries) = list.as_array() {
                    for entry in entries {
                        texts.push(entry.as_str().expect("message is a string").to_string());
                    }
                }
                messages.insert(path.clone(), texts);
            }
        }
        return Self {
            messages,
        };
    }
}

impl TextDisagreements for ScriptedDisagreements {
    /// Answer the scripted refusal sentences for one file path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spellingsThatDisagree({ path, before, after, carried, rewrites, sourceRoot, childFolders });
    /// ```
    fn disagreeing(
        &self,
        request: &DisagreementRequest<'_>,
    ) -> Vec<String> {
        return match self.messages.get(request.path) {
            Some(found) => found.clone(),
            None => Vec::new(),
        };
    }
}
