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

/// Re-export the mover's runtime constants and sentinels.
pub use crate::source_move_model_constants::DOC_LINE_TEXT_LIMIT;
pub use crate::source_move_model_constants::NO_ALLOW_LINE_ANSWER;
pub use crate::source_move_model_constants::NO_FILES_KEPT;
pub use crate::source_move_model_constants::NO_FILE_AT_THE_PATH;
pub use crate::source_move_model_constants::NO_GIT_ANSWER;
pub use crate::source_move_model_constants::NoAllowLineAnswer;
pub use crate::source_move_model_constants::NoFileAtThePath;
pub use crate::source_move_model_constants::NoFilesKept;
pub use crate::source_move_model_constants::NoGitAnswer;
pub use crate::source_move_model_constants::OLD_TOP_DOCS_PAGE;
pub use crate::source_move_model_constants::PATHS_NAMED_IN_A_REFUSAL;
pub use crate::source_move_model_constants::THE_FILE_KEYED_MOVERS_TEST_FILE;
pub use crate::source_move_model_constants::THE_FILE_SUFFIXES_A_MOVE_READS;
pub use crate::source_move_model_constants::THE_REMOVED_ITEM_MARKER;
pub use crate::source_move_model_constants::THIS_TOOLS_OWN_FILE_STEM;

/// Re-export the mover's refusal class and typed error.
pub use crate::source_move_model_error::SourceFolderMoveRefusalError;
pub use crate::source_move_model_error::SourceMoveError;
pub use crate::source_move_model_error::SourceMoveFailure;

/// Re-export the group record serializer shared by the report records.
pub use crate::source_move_model_group_wire::serialize_group;

/// Re-export the report records.
pub use crate::source_move_model_report_records::AddedAllowLine;
pub use crate::source_move_model_report_records::AllowListRenamedLine;
pub use crate::source_move_model_report_records::AllowListReport;
pub use crate::source_move_model_report_records::IndexReport;
pub use crate::source_move_model_report_records::LevelTake;
pub use crate::source_move_model_report_records::MoveCheckReport;
pub use crate::source_move_model_report_records::MoveCommitReport;
pub use crate::source_move_model_report_records::MoveReport;
pub use crate::source_move_model_report_records::ReportItemList;
pub use crate::source_move_model_report_records::RewrittenFile;
pub use crate::source_move_model_report_records::Widened;
pub use crate::source_move_model_report_records::WidenedField;
pub use crate::source_move_model_report_records::WideningSummary;

/// Re-export the plan,
/// option,
/// block,
/// path and undo records.
pub use crate::source_move_model_records::AllowListPlan;
pub use crate::source_move_model_records::CarriedFolder;
pub use crate::source_move_model_records::MadeLink;
pub use crate::source_move_model_records::MoveOptions;
pub use crate::source_move_model_records::MovedPath;
pub use crate::source_move_model_records::OldTopDocsPage;
pub use crate::source_move_model_records::PathRewrite;
pub use crate::source_move_model_records::TargetBlock;
pub use crate::source_move_model_records::TargetBlockFile;
pub use crate::source_move_model_records::TargetFolderFile;
pub use crate::source_move_model_records::UndoAnswer;
pub use crate::source_move_model_records::UndoAnswerIndex;
pub use crate::source_move_model_records::UndoStep;
pub use crate::source_move_model_records::WritePlan;
pub use crate::source_move_model_records::WritePlanItemList;

/// Re-export the allow-list record family.
pub use crate::source_move_model_allow_line_records::AllowLineAnswer;
pub use crate::source_move_model_allow_line_records::AllowLineContext;
pub use crate::source_move_model_allow_line_records::AllowLineOptions;

/// Re-export the layout record and boundary traits of the integration seams.
pub use crate::source_move_model_boundaries::DeclaredPairsInput;
pub use crate::source_move_model_boundaries::FolderModulePaths;
pub use crate::source_move_model_boundaries::MoveTargetChecks;
pub use crate::source_move_model_boundaries::ReadsTextOrNothing;
pub use crate::source_move_model_boundaries::ReadsTheSourceLayout;
pub use crate::source_move_model_boundaries::ReexportsInput;
pub use crate::source_move_model_boundaries::RewritePathsInput;
pub use crate::source_move_model_boundaries::SourceLayoutFacts;
pub use crate::source_move_model_boundaries::SourceLayoutRecord;
pub use crate::source_move_model_boundaries::TestFileNames;
pub use crate::source_move_model_boundaries::TheMovePathBoundaries;

/// Re-export the folder map and move path records.
pub use crate::source_move_model_folder_paths_of_a_move::FolderMapsInput;
pub use crate::source_move_model_folder_paths_of_a_move::NestedFolderRewritesInput;
pub use crate::source_move_model_folder_paths_of_a_move::TheFolderMaps;
pub use crate::source_move_model_paths_a_move_writes::PlanMoveOptions;
pub use crate::source_move_model_paths_a_move_writes::TheMovePaths;

/// Re-export the files-kept records and the leaving answer.
pub use crate::source_move_model_files_a_folder_keeps::FilesLeavingAnswer;
pub use crate::source_move_model_files_a_folder_keeps::SidecarsInput;
pub use crate::source_move_model_files_a_folder_keeps::TheFilesKept;
pub use crate::source_move_model_files_a_folder_keeps::TheFilesLeaving;
pub use crate::source_move_model_files_a_folder_leaves::FilesLeavingWithInput;
pub use crate::source_move_model_files_a_folder_leaves::ReadFilesLeavingInput;
pub use crate::source_move_model_files_a_target_folder_holds::FilesOfTargetFolderInput;
pub use crate::source_move_model_files_a_target_folder_holds::FilesStandingBesideInput;
pub use crate::source_move_model_path_of_each_move::LinkTargetAfterTheMoveInput;
pub use crate::source_move_model_reading_the_placement::ReadPlacementInput;
pub use crate::source_move_model_reading_the_placement::ReadPlacementWithInput;
