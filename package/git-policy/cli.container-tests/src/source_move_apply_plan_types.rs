//! What:
//!  Narrow apply-plan records and the two integration traits a plan application calls.
//! Why:
//!  The authoritative shared move model is owned by another port family,
//!  so this file carries only the fields application reads and the typed seams for
//!  link re-aiming and folder-spelling disagreement detection.
//!  Captured from the plan shapes in `native-source-folder-move-types.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type WritePlan = { sourceRoot: string; levelTake: boolean; moved: MovedPath[]; ... };
//! ```

/// Import sorted maps and sets for folder paths and child folders.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import serialization for captured plan shapes.
use serde::{
    Deserialize,
    Serialize,
};
/// Import borrowed path type for request records.
use std::path::Path;

/// One path renamed from its old spelling to its new spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MovedPath = { from: string; to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyMovedPath {
    /// The path the file or link stood at.
    pub from: String,
    /// The path the file or link stands at now.
    pub to: String,
}

/// One file's rewritten text and the line numbers that changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RewrittenFile = { path: string; lines: number[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyRewrittenFile {
    /// The file's path after the move.
    pub path: String,
    /// The one-based line numbers whose text changed.
    pub lines: Vec<usize>,
}

/// One planned text write keyed by its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readonly [path: string, text: string];
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyText {
    /// The written file's path under the crate root.
    pub path: String,
    /// The new text the file receives.
    pub text: String,
}

/// One planned list write with its path and new text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListWrite = { path: string; text: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyListText {
    /// The list file's path under the crate root.
    pub path: String,
    /// The new text the list receives.
    pub text: String,
}

/// One `uses` link a move creates at a path where no link stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MadeLink = { path: string; to: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyMadeLink {
    /// The link's path under the crate root.
    pub path: String,
    /// The folder it points at,
    /// as its path under `src/`.
    pub to: String,
}

/// One folder the move carries away and the target paths its files reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CarriedFolder = { from: string; pathUnderSrc: string; to: string[]; under: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyCarriedFolder {
    /// The folder's own name before the move.
    pub from: String,
    /// Its path under `src/` before the move.
    pub path_under_src: String,
    /// Every path its files' folders reach after the move.
    pub to: Vec<String>,
    /// Every old path that names this folder.
    pub under: Vec<String>,
}

/// One path pair a move rewrites in file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathRewrite = { from: string; to: string; aWholePath?: boolean; aListOfEveryTargetFolder?: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyPathRewrite {
    /// The old path spelling.
    pub from: String,
    /// The new path spelling.
    pub to: String,
    /// Whether only a whole path matches.
    #[serde(default)]
    pub a_whole_path: Option<bool>,
    /// Whether the new spelling lists several target folders.
    #[serde(default)]
    pub a_list_of_every_target_folder: Option<bool>,
}

/// The apply plan fields application reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ApplyPlan = { sourceRoot: string; levelTake: boolean; folderPaths: Map<string, string>; moved: MovedPath[]; rewritten: RewrittenFile[]; texts: Map<string, string>; allowList?: ListWrite; itemList?: ListWrite; removed: string[]; linksMade: MadeLink[]; removedLinks: string[]; carried: CarriedFolder[]; rewrites: PathRewrite[]; childFolders: Set<string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyPlan {
    /// The crate's source root under `src/`.
    pub source_root: String,
    /// Whether the move takes the source root's own level.
    pub level_take: bool,
    /// Each target folder's path under `src/`.
    pub folder_paths: BTreeMap<String, String>,
    /// Every path renamed,
    /// both ends.
    pub moved: Vec<ApplyMovedPath>,
    /// Every rewritten file,
    /// with its changed lines.
    #[serde(default)]
    pub rewritten: Vec<ApplyRewrittenFile>,
    /// Every planned text write in plan order.
    pub texts: Vec<ApplyText>,
    /// The folder allow list's new text when planned.
    #[serde(default)]
    pub allow_list: Option<ApplyListText>,
    /// The published-name list's new text when planned.
    #[serde(default)]
    pub item_list: Option<ApplyListText>,
    /// Every path the move removes.
    #[serde(default)]
    pub removed: Vec<String>,
    /// Every `uses` link the move creates.
    #[serde(default)]
    pub links_made: Vec<ApplyMadeLink>,
    /// Every `uses` link the move removes.
    #[serde(default)]
    pub removed_links: Vec<String>,
    /// Every folder the move carries away.
    #[serde(default)]
    pub carried: Vec<ApplyCarriedFolder>,
    /// Every path pair the move rewrites in text.
    #[serde(default)]
    pub rewrites: Vec<ApplyPathRewrite>,
    /// Folders standing inside a carried folder.
    #[serde(default)]
    pub child_folders: BTreeSet<String>,
}

/// The request one link re-aiming boundary receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinkTargetRequest = { oldTarget: string; newLink: string; crateRoot: string; sourceFolder: string; sourceRoot: string; levelTake: boolean; folderPaths: ReadonlyMap<string, string> };
/// ```
pub struct LinkTargetRequest<'a> {
    /// The link's resolved old target.
    pub old_target: &'a Path,
    /// The link's new path.
    pub new_link: &'a Path,
    /// The crate's root.
    pub crate_root: &'a Path,
    /// The moved folder's path under `src/`.
    pub source_folder: &'a str,
    /// The crate's source root under `src/`.
    pub source_root: &'a str,
    /// Whether the move takes the source root's level.
    pub level_take: bool,
    /// Each target folder's path under `src/`.
    pub folder_paths: &'a BTreeMap<String, String>,
}

/// What:
///  `LinkTargetAfterMove` supplies the new target spelling of a moved link.
///  Its sibling a local copy would duplicate another port family's path rule.
/// Why:
///  The shared helper belongs to `native-source-folder-move-the-path-of-each-move.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface LinkTargetAfterMove { target(request: LinkTargetRequest): string }
/// ```
pub trait LinkTargetAfterMove {
    /// Answer the link target spelling relative to the link's new folder.
    fn target(
        &self,
        request: &LinkTargetRequest<'_>,
    ) -> String;
}

/// The request one folder-spelling disagreement boundary receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DisagreementRequest = { path: string; before: string; after: string; carried: CarriedFolder[]; rewrites: PathRewrite[]; sourceRoot: string; childFolders: ReadonlySet<string> };
/// ```
pub struct DisagreementRequest<'a> {
    /// The written file's path under the crate root.
    pub path: &'a str,
    /// The file's text before the rewrite.
    pub before: &'a str,
    /// The file's text after the rewrite.
    pub after: &'a str,
    /// The folders this move carries.
    pub carried: &'a [ApplyCarriedFolder],
    /// The path pairs this move rewrites.
    pub rewrites: &'a [ApplyPathRewrite],
    /// The crate's source root.
    pub source_root: &'a str,
    /// The folders standing inside a carried folder.
    pub child_folders: &'a BTreeSet<String>,
}

/// What:
///  `TextDisagreements` reports refusal sentences for a file that writes one path two ways.
///  Its sibling a boolean would lose the sentence the refusal prints.
/// Why:
///  The shared helper belongs to `native-source-folder-move-a-file-that-writes-a-folder-twice.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TextDisagreements { disagreeing(request: DisagreementRequest): string[] }
/// ```
pub trait TextDisagreements {
    /// Answer one refusal sentence per path the file writes two ways.
    fn disagreeing(
        &self,
        request: &DisagreementRequest<'_>,
    ) -> Vec<String>;
}
