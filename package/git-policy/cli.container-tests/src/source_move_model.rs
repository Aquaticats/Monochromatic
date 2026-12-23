//! What:
//!  The authoritative shared data model of the source-folder mover.
//! Why:
//!  Every sibling port and the eventual runner read one set of records,
//!  one set of runtime constants and one refusal class,
//!  with camelCase TypeScript wire names on serde fields and snake_case Rust names in code.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-types.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { MoveReport, MoveOptions, WritePlan } from './native-source-folder-move-types.ts';
//! ```

/// The characters one doc-comment line may carry before it wraps.
pub use crate::source_move_model_constants::DOC_LINE_TEXT_LIMIT;
/// The sentinel a line every allow-list branch declined answers with.
pub use crate::source_move_model_constants::NO_ALLOW_LINE_ANSWER;
/// The sentinel a folder that keeps no file standing answers with.
pub use crate::source_move_model_constants::NO_FILES_KEPT;
/// The sentinel a read answers where no file of the crate stands.
pub use crate::source_move_model_constants::NO_FILE_AT_THE_PATH;
/// The sentinel a step Git answered nothing for carries.
pub use crate::source_move_model_constants::NO_GIT_ANSWER;
/// The type of the sentinel a line every allow-list branch declined answers with,
/// distinct from every string a branch could return.
pub use crate::source_move_model_constants::NoAllowLineAnswer;
/// The type of the sentinel a read answers where no file stands,
/// so a missing read is never read as an empty file's text.
pub use crate::source_move_model_constants::NoFileAtThePath;
/// The type of the sentinel a folder that keeps no file standing answers with,
/// telling that apart from a folder that keeps some files.
pub use crate::source_move_model_constants::NoFilesKept;
/// The type of the sentinel a step Git answered nothing for carries,
/// telling that apart from an empty Git answer.
pub use crate::source_move_model_constants::NoGitAnswer;
/// The underscore-separated page path under the crate's root that keeps the top docs
/// of the folder indexes a move replaced.
pub use crate::source_move_model_constants::OLD_TOP_DOCS_PAGE;
/// How many paths a refusal sentence names before it counts the rest,
/// keeping a long collision list readable.
pub use crate::source_move_model_constants::PATHS_NAMED_IN_A_REFUSAL;
/// The path of the file-keyed mover's own unit test file under `bin`,
/// which a folder sweep leaves alone because its fixture strings are made up.
pub use crate::source_move_model_constants::THE_FILE_KEYED_MOVERS_TEST_FILE;
/// The file suffixes a move reads,
/// in code-unit order,
/// which end a quoted path run.
pub use crate::source_move_model_constants::THE_FILE_SUFFIXES_A_MOVE_READS;
/// The target marker the planning data writes for an item a named change takes away,
/// which places nothing and is not refused as stale.
pub use crate::source_move_model_constants::THE_REMOVED_ITEM_MARKER;
/// The file-name stem of every TypeScript file of the mover's own family,
/// which a move leaves unrewritten because their examples are their own sentences.
pub use crate::source_move_model_constants::THIS_TOOLS_OWN_FILE_STEM;

/// The refusal class matching TypeScript's `SourceFolderMoveRefusalError`.
pub use crate::source_move_model_error::SourceFolderMoveRefusalError;
/// The one error shape this group's readers return,
/// carrying each underlying class's name and sentence.
pub use crate::source_move_model_error::SourceMoveError;
/// A named failure an integration seam returned,
/// kept typed without depending on that seam's module.
pub use crate::source_move_model_error::SourceMoveFailure;

/// Serialises the group record for the report records that print it.
pub use crate::source_move_model_group_wire::serialize_group;

/// One allow-list line the move added,
/// with the files that prove it and where the use stood before.
pub use crate::source_move_model_report_records::AddedAllowLine;
/// One allow-list line whose key named the moved folder,
/// with the keys it stands under now.
pub use crate::source_move_model_report_records::AllowListRenamedLine;
/// What the move did to `layout-allow-list/folder-rule.txt`:
/// its line counts and its renamed,
/// deleted and added lines.
pub use crate::source_move_model_report_records::AllowListReport;
/// What one target folder's index carries and the orders the target-tree page gives it.
pub use crate::source_move_model_report_records::IndexReport;
/// How many source-root entries a level take moves up beside the folder.
pub use crate::source_move_model_report_records::LevelTake;
/// The check command a move ran and its exit status.
pub use crate::source_move_model_report_records::MoveCheckReport;
/// The commit a move made,
/// with its message,
/// pathspecs and hash.
pub use crate::source_move_model_report_records::MoveCommitReport;
/// What one move did,
/// for the caller to print,
/// with optional fields present only for the steps that ran.
pub use crate::source_move_model_report_records::MoveReport;
/// The published-name list's path,
/// line count and renamed key count in the report.
pub use crate::source_move_model_report_records::ReportItemList;
/// One file whose text the move rewrote,
/// with its changed one-based line numbers.
pub use crate::source_move_model_report_records::RewrittenFile;
/// One item a move widened to `pub(crate)`,
/// with the user that reaches it.
pub use crate::source_move_model_report_records::Widened;
/// One field a move widened,
/// with the type whose visibility it takes.
pub use crate::source_move_model_report_records::WidenedField;
/// What widening added,
/// both written lines and fields.
pub use crate::source_move_model_report_records::WideningSummary;

/// The allow-list plan's path,
/// text and report.
pub use crate::source_move_model_records::AllowListPlan;
/// One folder a move carries away and the paths its files reach after it.
pub use crate::source_move_model_records::CarriedFolder;
/// One `uses/` link a move writes at a path where no link stood.
pub use crate::source_move_model_records::MadeLink;
/// What the move was told to do:
/// its paths,
/// folders,
/// message and check command.
pub use crate::source_move_model_records::MoveOptions;
/// The two ends of one moved path,
/// each relative to the crate's root.
pub use crate::source_move_model_records::MovedPath;
/// The page keeping old top docs,
/// with its new text and paragraph count.
pub use crate::source_move_model_records::OldTopDocsPage;
/// One textual rewrite of a path naming a moved file or folder.
pub use crate::source_move_model_records::PathRewrite;
/// One target folder's block of the target tree's file-by-file page.
pub use crate::source_move_model_records::TargetBlock;
/// One target-folder block file row with the sentence under it.
pub use crate::source_move_model_records::TargetBlockFile;
/// One file of a target folder after the move,
/// with its name,
/// module and rewritten text.
pub use crate::source_move_model_records::TargetFolderFile;
/// What a stop put back:
/// every restored path and Git's index answer.
pub use crate::source_move_model_records::UndoAnswer;
/// What Git answered for the index,
/// or the no-git-answer sentinel.
pub use crate::source_move_model_records::UndoAnswerIndex;
/// One step of a move that a stop must undo.
pub use crate::source_move_model_records::UndoStep;
/// Every text the move writes,
/// worked out before anything changes on disk.
pub use crate::source_move_model_records::WritePlan;
/// The published-name list's new text and counts in a write plan.
pub use crate::source_move_model_records::WritePlanItemList;

/// The allow-list answer and options family of one line's rewrite.
pub use crate::source_move_model_allow_line_records::AllowLineAnswer;
/// What one allow-list branch is handed beyond the line's options:
/// the split words,
/// old path and each target folder's uses.
pub use crate::source_move_model_allow_line_records::AllowLineContext;
/// What one line of the folder rule's allow list is rewritten with:
/// the line,
/// placement table and texts.
pub use crate::source_move_model_allow_line_records::AllowLineOptions;

/// The inputs of the declared-pairs seam.
pub use crate::source_move_model_boundaries::DeclaredPairsInput;
/// The module path a folder's path under `src/` spells,
/// omitting the source root's own level when the move takes it.
pub use crate::source_move_model_boundaries::FolderModulePaths;
/// The two collision checks a placement reader calls before answering:
/// a taken target and a retired index with a standing child.
pub use crate::source_move_model_boundaries::MoveTargetChecks;
/// Reading one file's text,
/// where a missing path answers nothing rather than empty text.
pub use crate::source_move_model_boundaries::ReadsTextOrNothing;
/// The seam that reads a crate's source layout,
/// resolving the default libraries path and handing the three paths on.
pub use crate::source_move_model_boundaries::ReadsTheSourceLayout;
/// The inputs of the sibling re-export rewrite seam.
pub use crate::source_move_model_boundaries::ReexportsInput;
/// The inputs of the sibling path rewrite seam:
/// the placements and the folder names.
pub use crate::source_move_model_boundaries::RewritePathsInput;
/// The few source-layout facts the mover's readers and path planner need.
pub use crate::source_move_model_boundaries::SourceLayoutFacts;
/// The three layout facts the mover's readers and path planner share,
/// as one integration record.
pub use crate::source_move_model_boundaries::SourceLayoutRecord;
/// Whether one path is a file only tests compile,
/// read by the target-folder file list and the mounted test-only names.
pub use crate::source_move_model_boundaries::TestFileNames;
/// Every sibling seam the path planner calls in dependency order,
/// so a test can record each seam's answer.
pub use crate::source_move_model_boundaries::TheMovePathBoundaries;

/// The inputs of the folder map reader.
pub use crate::source_move_model_folder_paths_of_a_move::FolderMapsInput;
/// The inputs of the nested-folder rewrite builder.
pub use crate::source_move_model_folder_paths_of_a_move::NestedFolderRewritesInput;
/// The maps a move reads a placed file's folders from:
/// target folder paths,
/// module paths and folder paths.
pub use crate::source_move_model_folder_paths_of_a_move::TheFolderMaps;
/// What a move was handed to plan its paths:
/// the options,
/// placement answer and records already read.
pub use crate::source_move_model_paths_a_move_writes::PlanMoveOptions;
/// Every path a move writes,
/// worked out before the mover reads or writes a file.
pub use crate::source_move_model_paths_a_move_writes::TheMovePaths;

/// The placement answer with the files that leave a folder.
pub use crate::source_move_model_files_a_folder_keeps::FilesLeavingAnswer;
/// The inputs of the sidecar-chain walk.
pub use crate::source_move_model_files_a_folder_keeps::SidecarsInput;
/// Which files one folder keeps standing in it.
pub use crate::source_move_model_files_a_folder_keeps::TheFilesKept;
/// Which files leave one folder,
/// with every file that stays beside them.
pub use crate::source_move_model_files_a_folder_keeps::TheFilesLeaving;
/// The inputs of the leaving reader from rows the caller already read.
pub use crate::source_move_model_files_a_folder_leaves::FilesLeavingWithInput;
/// The inputs of the leaving reader that reads every file from disk.
pub use crate::source_move_model_files_a_folder_leaves::ReadFilesLeavingInput;
/// The inputs of the target-folder file list.
pub use crate::source_move_model_files_a_target_folder_holds::FilesOfTargetFolderInput;
/// The inputs of the standing-index file list.
pub use crate::source_move_model_files_a_target_folder_holds::FilesStandingBesideInput;
/// The inputs of the link target rule.
pub use crate::source_move_model_path_of_each_move::LinkTargetAfterTheMoveInput;
/// The inputs of the full placement reader.
pub use crate::source_move_model_reading_the_placement::ReadPlacementInput;
/// The inputs of the placement reader from already-read layout and group.
pub use crate::source_move_model_reading_the_placement::ReadPlacementWithInput;
