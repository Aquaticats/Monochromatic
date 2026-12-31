//! Checks the typed new-text collaborator points and their call wiring.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::source_move_path_new_text::the_new_text_of_every_file;
use git_policy_cli_container_tests::source_move_path_new_text_types::CrateRootTextRequest;
use git_policy_cli_container_tests::source_move_path_new_text_types::MoveTextCollaborators;
use git_policy_cli_container_tests::source_move_path_new_text_types::NewTextOptions;
use git_policy_cli_container_tests::source_move_path_new_text_types::TheMovePathsInput;
use git_policy_cli_container_tests::source_move_path_new_text_types::WidenRequest;
use git_policy_cli_container_tests::source_move_path_new_text_types::WideningAnswer;
use git_policy_cli_container_tests::source_move_path_types::MovedPath;
use git_policy_cli_container_tests::source_move_path_types::PathRewrite;
use git_policy_cli_container_tests::source_move_path_types::SourceMovePathError;
use git_policy_cli_container_tests::source_move_path_types::Widened;
use git_policy_cli_container_tests::source_move_path_types::WidenedField;
use git_policy_cli_container_tests::source_placement::FilePlacement;
use git_policy_cli_container_tests::source_placement_group_record::TheGroupOfEachTargetFolder;
use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

// The recording stand-in proves each collaborator point is called.
struct RecordingCollaborators {
    widen_calls: RefCell<usize>,
    drop_calls: RefCell<usize>,
    root_calls: RefCell<usize>,
}

// Record each callback and return a visibly marked transform result.
impl MoveTextCollaborators for RecordingCollaborators {
    fn widen(
        &self,
        request: WidenRequest<'_>,
    ) -> Result<WideningAnswer, SourceMovePathError> {
        *self.widen_calls.borrow_mut() += 1;
        return Ok(WideningAnswer {
            text: format!("{}\n// widened", request.text),
            widened: vec![Widened {
                file: request.source.to_string(),
                line: 1,
                item: "a".to_string(),
                used_by: "src/user.rs".to_string(),
                folder: "elsewhere".to_string(),
            }],
            fields: vec![WidenedField {
                file: request.source.to_string(),
                line: 1,
                field_type: "A".to_string(),
            }],
        });
    }

    // Mark the dropped-parent text so its call is visible in the output.
    fn drop_one_parent(
        &self,
        text: &str,
        _path: &str,
    ) -> String {
        *self.drop_calls.borrow_mut() += 1;
        return format!("{text}// dropped");
    }

    // Mark the crate-root text so its call is visible in the output.
    fn crate_root_text(
        &self,
        request: CrateRootTextRequest<'_>,
    ) -> Result<String, SourceMovePathError> {
        *self.root_calls.borrow_mut() += 1;
        return Ok(format!("{}\n// crate root", request.text));
    }
}

// Build one placement record for the collaborator fixture.
fn placement(
    source: &str,
    target: &str,
) -> FilePlacement {
    return FilePlacement {
        source: source.to_string(),
        module: "a".to_string(),
        target: target.to_string(),
        target_module: "a".to_string(),
        target_folder: "the_first".to_string(),
        module_path: "the_first".to_string(),
        shelf: Some("the_first".to_string()),
        crate_name: "cli".to_string(),
        rule: "row".to_string(),
    };
}

// Create one disposable crate folder under the package target directory.
fn fixture_dir() -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return tempfile::tempdir_in(parent).expect("disposable follower is created");
}

// Write one fixture source file with its parent folders created.
fn write_file(
    root: &Path,
    path: &str,
    text: &str,
) {
    let full: PathBuf = root.join(path);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).expect("fixture parent is created");
    }
    fs::write(full, text).expect("fixture file is written");
}

/// The new-text pass calls widening,
/// parent dropping and crate-root text at their points.
#[test]
fn new_text_calls_each_collaborator_and_keeps_its_result() {
    let temp: tempfile::TempDir = fixture_dir();
    write_file(temp.path(), "src/source_folder/a.rs", "pub struct A;\n");
    write_file(temp.path(), "src/lib.rs", "pub mod source_folder;\n");
    let placements: Vec<FilePlacement> = vec![placement("source_folder/a.rs", "the_first/a.rs")];
    let group: TheGroupOfEachTargetFolder = TheGroupOfEachTargetFolder::default();
    let options = NewTextOptions {
        crate_root: temp.path(),
        source_folder: "source_folder",
        beside_the_crate: &[],
    };
    let moved: Vec<MovedPath> = vec![MovedPath {
        from: "src/source_folder/a.rs".to_string(),
        to: "src/the_first/a.rs".to_string(),
    }];
    let paths: Vec<PathRewrite> = vec![PathRewrite {
        from: "src/source_folder/a.rs".to_string(),
        to: "src/the_first/a.rs".to_string(),
        a_whole_path: None,
        a_list_of_every_target_folder: None,
    }];
    let new_path_of: Vec<(String, String)> = vec![(
        "src/source_folder/a.rs".to_string(),
        "src/the_first/a.rs".to_string(),
    )];
    let move_paths = TheMovePathsInput {
        source_root: "",
        level_take: false,
        group: &group,
        old_folder: "source_folder",
        leaving_sources: None,
        the_folder_goes: true,
        placements: &placements,
        placement_moved: &moved,
        paths: &paths,
        reexports: &[],
        removed: &[],
        carried: &[],
        child_folders: &[],
        declared_pairs: &[],
        folder_of: &[(
            "src/source_folder/a.rs".to_string(),
            "the_first".to_string(),
        )],
        new_path_of: &new_path_of,
    };
    let collaborators = RecordingCollaborators {
        widen_calls: RefCell::new(0),
        drop_calls: RefCell::new(0),
        root_calls: RefCell::new(0),
    };
    let answer = the_new_text_of_every_file(&options, &move_paths, &collaborators)
        .expect("new text succeeds for the fixture");
    assert_eq!(*collaborators.widen_calls.borrow(), 1);
    assert_eq!(*collaborators.root_calls.borrow(), 1);
    assert_eq!(*collaborators.drop_calls.borrow(), 0);
    assert_eq!(answer.widened.len(), 1);
    assert_eq!(answer.widened_fields.len(), 1);
    assert!(
        answer
            .texts
            .iter()
            .any(|(path, text)| return path == "src/the_first/a.rs" && text.contains("// widened")),
        "the widened placed file is in the answer"
    );
    assert!(
        answer
            .texts
            .iter()
            .any(|(path, text)| return path == "src/lib.rs" && text.contains("// crate root")),
        "the crate root transform is in the answer"
    );
}

/// A level take calls the parent-dropping collaborator on each changed file.
#[test]
fn new_text_calls_drop_one_parent_when_the_level_goes() {
    let temp: tempfile::TempDir = fixture_dir();
    write_file(
        temp.path(),
        "src/native/source_folder/a.rs",
        "//! src/native/source_folder/a.rs\npub struct A;\n",
    );
    let placements: Vec<FilePlacement> =
        vec![placement("native/source_folder/a.rs", "the_first/a.rs")];
    let group: TheGroupOfEachTargetFolder = TheGroupOfEachTargetFolder::default();
    let options = NewTextOptions {
        crate_root: temp.path(),
        source_folder: "native/source_folder",
        beside_the_crate: &[],
    };
    let paths: Vec<PathRewrite> = vec![PathRewrite {
        from: "src/native".to_string(),
        to: "src".to_string(),
        a_whole_path: None,
        a_list_of_every_target_folder: None,
    }];
    let move_paths = TheMovePathsInput {
        source_root: "native",
        level_take: true,
        group: &group,
        old_folder: "source_folder",
        leaving_sources: None,
        the_folder_goes: true,
        placements: &placements,
        placement_moved: &[],
        paths: &paths,
        reexports: &[],
        removed: &[],
        carried: &[],
        child_folders: &[],
        declared_pairs: &[],
        folder_of: &[],
        new_path_of: &[],
    };
    let collaborators = RecordingCollaborators {
        widen_calls: RefCell::new(0),
        drop_calls: RefCell::new(0),
        root_calls: RefCell::new(0),
    };
    let answer = the_new_text_of_every_file(&options, &move_paths, &collaborators)
        .expect("new text succeeds for the level fixture");
    assert_eq!(*collaborators.drop_calls.borrow(), 1);
    assert!(
        answer
            .texts
            .iter()
            .any(|(_path, text)| return text.contains("// dropped")),
        "the dropped-parent text is in the answer"
    );
}
