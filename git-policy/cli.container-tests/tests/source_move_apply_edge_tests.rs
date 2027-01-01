//! Direct branch checks for the source-move-apply port beyond the captured corpus.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::source_move_apply_check::{
    CheckRunner,
    run_check,
};
use git_policy_cli_container_tests::source_move_apply_error::SourceMoveApplyError;
use git_policy_cli_container_tests::source_move_apply_folders::{
    answers_with_one_of,
    is_missing_path_error,
};
use git_policy_cli_container_tests::source_move_apply_git_command::{
    GitBackend,
    GitRequest,
    git,
};
use git_policy_cli_container_tests::source_move_apply_options::{
    ApplyOptions,
    GitContext,
};
use git_policy_cli_container_tests::source_move_apply_paths::{
    dirname_text,
    relative_path_spelling,
    resolve_from,
};
use git_policy_cli_container_tests::source_move_apply_plan::apply_plan;
use git_policy_cli_container_tests::source_move_apply_plan_types::{
    ApplyMovedPath,
    ApplyPlan,
    DisagreementRequest,
    LinkTargetAfterMove,
    LinkTargetRequest,
    TextDisagreements,
};
use git_policy_cli_container_tests::source_move_apply_process_error::ProcessFailure;
use git_policy_cli_container_tests::source_move_apply_undo_log::UndoLog;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// A check runner whose program never starts.
struct MissingCheck;

impl CheckRunner for MissingCheck {
    fn run(
        &self,
        _crate_root: &Path,
        _command: &str,
    ) -> Result<(), ProcessFailure> {
        return Err(ProcessFailure::default());
    }
}

/// A Git backend whose program never starts.
struct MissingGit;

impl GitBackend for MissingGit {
    fn run(
        &self,
        _request: &GitRequest,
    ) -> Result<String, ProcessFailure> {
        return Err(ProcessFailure::default());
    }
}

/// A link target rule that answers the link's new folder.
struct SameFolder;

impl LinkTargetAfterMove for SameFolder {
    fn target(
        &self,
        _request: &LinkTargetRequest<'_>,
    ) -> String {
        return String::from(".");
    }
}

/// A disagreement checker that finds none.
struct NoDisagreements;

impl TextDisagreements for NoDisagreements {
    fn disagreeing(
        &self,
        _request: &DisagreementRequest<'_>,
    ) -> Vec<String> {
        return Vec::new();
    }
}

/// A move failure records its class name,
/// sentence and operating-system marker.
#[test]
fn error_kind_and_text_follow_the_two_error_classes() {
    let refusal: SourceMoveApplyError = SourceMoveApplyError::refusal(String::from("stopped"));
    assert_eq!(refusal.name(), "SourceFolderMoveRefusalError");
    assert_eq!(refusal.message(), "stopped");
    assert_eq!(refusal.to_string(), "stopped");
    assert!(!refusal.is_io());
    let other: SourceMoveApplyError = SourceMoveApplyError::other(String::from("git failed"));
    assert_eq!(other.name(), "Error");
    assert_eq!(other.message(), "git failed");
    let io_error: SourceMoveApplyError =
        SourceMoveApplyError::from_io(std::io::Error::new(std::io::ErrorKind::NotFound, "missing"));
    assert_eq!(io_error.name(), "Error");
    assert!(io_error.is_io());
}

/// Missing-path and answer-kind checks match the four error kinds they read.
#[test]
fn error_kind_predicates_cover_all_answers() {
    let missing: std::io::Error = std::io::Error::from(std::io::ErrorKind::NotFound);
    let not_folder: std::io::Error = std::io::Error::from(std::io::ErrorKind::NotADirectory);
    let invalid: std::io::Error = std::io::Error::from(std::io::ErrorKind::InvalidInput);
    let other: std::io::Error = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
    assert!(is_missing_path_error(&missing));
    assert!(is_missing_path_error(&not_folder));
    assert!(!is_missing_path_error(&invalid));
    let kinds: [std::io::ErrorKind; 2] = [
        std::io::ErrorKind::InvalidInput,
        std::io::ErrorKind::NotFound,
    ];
    assert!(answers_with_one_of(&invalid, kinds.as_slice()));
    assert!(answers_with_one_of(&missing, kinds.as_slice()));
    assert!(!answers_with_one_of(&other, kinds.as_slice()));
}

/// Path helpers answer a bare filename folder,
/// a same path and a parent target.
#[test]
fn path_helpers_cover_root_and_same_path_edges() {
    assert_eq!(dirname_text("a.rs"), ".");
    let same: String = relative_path_spelling(Path::new("/repo/a"), Path::new("/repo/a"))
        .expect("same path spells");
    assert_eq!(same, "");
    let target: PathBuf =
        resolve_from(Path::new("/repo/src/x"), "../y").expect("parent target resolves");
    assert_eq!(target, PathBuf::from("/repo/src/y"));
}

/// A check program that never starts reports exit 1 and the empty tail newline.
#[test]
fn a_check_start_failure_reports_exit_one_and_blank_tail() {
    let result = run_check(Path::new("/nonexistent"), "check words", &MissingCheck);
    let error: SourceMoveApplyError = match result {
        Ok(_) => panic!("a missing check program must refuse"),
        Err(found) => found,
    };
    assert_eq!(error.name(), "SourceFolderMoveRefusalError");
    assert_eq!(
        error.message(),
        "the check command 'check words' exited 1 before the commit:\n\n"
    );
}

/// A Git program that never starts reports exit 1 and an empty error stream.
#[test]
fn a_git_start_failure_reports_exit_one_and_no_stderr() {
    let context: GitContext = GitContext {
        repository_root: PathBuf::from("/repo"),
        environment: None,
    };
    let args: [String; 2] = [String::from("status"), String::from("--porcelain")];
    let result = git(&context, args.as_slice(), &MissingGit);
    let error: SourceMoveApplyError = match result {
        Ok(_) => panic!("a missing git program must refuse"),
        Err(found) => found,
    };
    assert_eq!(error.name(), "Error");
    assert_eq!(error.message(), "git status --porcelain exited 1: ");
}

/// A moved path whose parent is a regular file propagates the read-link failure.
#[test]
fn apply_plan_propagates_a_read_link_error_outside_the_answer_kinds() {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target directory exists");
    let temp = tempfile::tempdir_in(parent.as_path()).expect("disposable root is created");
    let root: &Path = temp.path();
    fs::create_dir_all(root.join("src")).expect("source folder is created");
    fs::write(root.join("src/file"), "a regular file\n").expect("blocking file is written");
    let mut folder_paths: BTreeMap<String, String> = BTreeMap::new();
    folder_paths.insert(String::from("new"), String::from("new"));
    let plan: ApplyPlan = ApplyPlan {
        source_root: String::from("native"),
        level_take: false,
        folder_paths,
        moved: vec![ApplyMovedPath {
            from: String::from("src/file/a.rs"),
            to: String::from("src/new/a.rs"),
        }],
        rewritten: Vec::new(),
        texts: Vec::new(),
        allow_list: None,
        item_list: None,
        removed: Vec::new(),
        links_made: Vec::new(),
        removed_links: Vec::new(),
        carried: Vec::new(),
        rewrites: Vec::new(),
        child_folders: BTreeSet::new(),
    };
    let options: ApplyOptions = ApplyOptions {
        crate_root: root.to_path_buf(),
        source_folder: String::from("old"),
    };
    let mut undo: UndoLog = UndoLog::new();
    let result = apply_plan(&options, &plan, &mut undo, &SameFolder, &NoDisagreements);
    let error: SourceMoveApplyError = match result {
        Ok(()) => panic!("a read-link failure must propagate"),
        Err(found) => found,
    };
    assert_eq!(error.name(), "Error");
    assert!(error.is_io());
}
