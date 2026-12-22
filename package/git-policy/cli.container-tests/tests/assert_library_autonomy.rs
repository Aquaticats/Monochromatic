//! What:
//!  Rust controls for the placement checks the TypeScript library autonomy
//!  suites make over the real checkout and their fixture trees.
//! Why:
//!  The review found live rows,
//!  control placements and integrated program-path findings unchecked in Rust.
//!  Each test asserts the TypeScript behavior on the same tree or a deterministic
//!  fixture,
//!  and each negative control mutates a disposable copy so the guard is shown
//!  to fail on a planted defect.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await describe({ name: 'library autonomy', children: [it(...)] });
//! ```

mod assert_library_autonomy_support;

use assert_library_autonomy_support::{
    LibraryReading,
    LibraryTestFilesReading,
    PANIC_CONTROL_FILE,
    PANIC_LIBRARY_SOURCE_FOLDER,
    PANIC_SUBJECT_FILE,
    PARALLEL_LIBRARY,
    PARALLEL_LIBRARY_FOLDER,
    ParallelLibraryRows,
    ProgramPath,
    REPAIR_LIBRARY,
    REPAIR_LIFTED_TEST_FILE_RELATIVE,
    REPAIR_PROGRAM_FOLDER,
    TRANSACTION_CONTROL_FILE,
    TRANSACTION_PROGRAM_FOLDER,
    TRANSACTION_SOURCE_FOLDER,
    TRANSACTION_SUBJECT_FILE,
    VERSION_LIBRARY,
    VERSION_LIFTED_READER_RELATIVE,
    VERSION_PROGRAM_FOLDER,
    VERSION_PROGRAM_GROUP,
    expected_entry,
    materialize_fixture,
    new_fixture,
    panic_control_fault_of,
    parallel_library_rows_of,
    placing_targets_of_file,
    program_paths_of_a_library,
    program_paths_of_the_librarys_test_files,
    source_layout_base,
    transaction_control_fault_of,
};
use git_policy_cli_container_tests::source_layout_repair_library_tests::library_test_files_of;
use git_policy_cli_container_tests::source_layout_repair_placings::placings_of_files_named;
use git_policy_cli_container_tests::split_library_code_uses::written_name_of;
use git_policy_cli_container_tests::split_library_source_rounds::{
    lifted_library_files_of,
    read_lifted_library_sources,
};
use git_policy_cli_container_tests::split_placement_inputs::{
    PROGRAM_CRATE,
    ReadingContext,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// The repository root three folders above this package.
fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
}

/// Read one JSON file into a mutable value.
fn read_json(path: &Path) -> Value {
    // What: The JSON file's text.
    // Why:  Negative controls edit a parsed document and write it back.
    let text: String = fs::read_to_string(path).expect("fixture JSON file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture JSON file is valid JSON");
}

/// Write one JSON value with one trailing line feed.
fn write_json(
    path: &Path,
    value: &Value,
) {
    // What: The serialized document.
    // Why:  A single final newline matches the repository policy.
    let text: String = format!(
        "{}\n",
        serde_json::to_string_pretty(value).expect("fixture JSON serializes")
    );
    fs::write(path, text).expect("fixture JSON file is written");
}

/// Assert one serializable reading equals its captured TypeScript entry.
fn assert_matches_capture<T: Serialize>(
    actual: &T,
    section: &str,
    case_name: &str,
) {
    // What: The reading in its captured JSON shape.
    // Why:  The capture compares fields and their order-sensitive lists exactly.
    let actual_value: Value = serde_json::to_value(actual).expect("reading serializes");
    let expected: Value = expected_entry(section, case_name);
    assert_eq!(
        actual_value,
        expected,
        "case {case_name} differs from its TypeScript capture"
    );
}

// Materialize one repair fixture and compare its full reading with the capture.
fn assert_repair_case(
    from: &Path,
    case_name: &str,
) -> LibraryTestFilesReading {
    // What: The disposable fixture tree.
    // Why:  The reading never touches the committed fixture bytes.
    let (_temporary, root) = materialize_fixture(from, "repair-autonomy-");
    // What: The full integrated repair reading.
    // Why:  It asserts test files, names and program paths together.
    let reading: LibraryTestFilesReading =
        program_paths_of_the_librarys_test_files(root.as_path(), REPAIR_LIBRARY)
            .expect("repair library reading answers");
    assert_matches_capture(&reading, "repair", case_name);
    return reading;
}

// Materialize one version-bump fixture and compare its full reading with the capture.
fn assert_version_case(
    from: &Path,
    case_name: &str,
) -> LibraryReading {
    // What: The disposable fixture tree.
    // Why:  The reading never touches the committed fixture bytes.
    let (_temporary, root) = materialize_fixture(from, "version-autonomy-");
    // What: The full integrated version-bump reading.
    // Why:  It asserts the file count and every program path together.
    let reading: LibraryReading =
        program_paths_of_a_library(root.as_path(), VERSION_LIBRARY)
            .expect("version-bump library reading answers");
    assert_matches_capture(&reading, "version", case_name);
    return reading;
}

// Check one placing case against its captured TypeScript outcome.
fn assert_placings_case(
    from: &Path,
    case_name: &str,
    names: &[String],
) {
    // What: The disposable fixture tree.
    // Why:  Placings read the tree without mutating committed fixtures.
    let (_temporary, root) = materialize_fixture(from, "placings-autonomy-");
    // What: The files placed by the production placing operation.
    // Why:  The captured outcome names every placing and unplaced path.
    let found = placings_of_files_named(root.as_path(), names)
        .expect("placings reader answers");
    assert_matches_capture(&found, "placings", case_name);
}

// The row key the baseline parallel fixture places one job under.
fn parallel_job_row_key(role: &str) -> String {
    // What: The decided row key for one job file.
    // Why:  Negative controls edit one row by the same key it was written under.
    return format!("native/{PARALLEL_LIBRARY_FOLDER}/{role}.rs");
}

// The source-folder path of one in-crate repair file.
fn repair_source_file(
    root: &Path,
    shape_level: &str,
    name: &str,
) -> PathBuf {
    // What: The path of one repair source file in the disposable tree.
    // Why:  Tests add or edit files through named source paths.
    return root
        .join("package/git-policy/cli/src")
        .join(shape_level)
        .join("repair")
        .join(name);
}

// The source-folder path of one in-crate version reader file.
fn version_source_file(
    root: &Path,
    shape_level: &str,
    name: &str,
) -> PathBuf {
    // What: The path of one version-bump source file in the disposable tree.
    // Why:  Tests edit the reader in either tree shape.
    return root
        .join("package/git-policy/cli/src")
        .join(shape_level)
        .join("reading_a_version")
        .join(name);
}

// Drop every line starting with one prefix from a file.
fn drop_lines_starting_with(
    path: &Path,
    prefix: &str,
) {
    // What: The file's text before the edit.
    // Why:  The negative control keeps the remaining declarations intact.
    let text: String = fs::read_to_string(path).expect("edited fixture file is readable");
    // What: Every line not starting with the removed prefix.
    // Why:  A program crate-name use is one line in these fixtures.
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| return !line.starts_with(prefix))
        .collect();
    fs::write(path, format!("{}\n", kept.join("\n"))).expect("edited fixture file is written");
}

// The three differential fixture file names.
fn differential_fixture_names() -> Vec<String> {
    // What: The fixture base names with their Rust endings.
    // Why:  The live control and fixture control ask for the same three files.
    let stems: [&str; 3] = [
        "dependent_version_fixture_cases",
        "dependent_version_fixture_json",
        "dependent_version_fixture_output",
    ];
    let mut names: Vec<String> = Vec::new();
    for stem in stems {
        names.push(format!("{stem}.rs"));
    }
    return names;
}

//region Parallel library live and negative placement controls

/// Every live row of the parallel library stands in its package,
/// not the program crate.
#[test]
fn parallel_library_rows_stand_in_its_package_not_the_program_crate() {
    // What: The live placement reading of the parallel library.
    // Why:  The TypeScript control checks the whole live row set and package.
    let reading: ParallelLibraryRows =
        parallel_library_rows_of(repository_root().as_path(), PARALLEL_LIBRARY)
            .expect("live parallel placement reading answers");
    assert!(
        reading.row_count > 0,
        "the live placement data names the parallel library"
    );
    assert!(
        reading.amiss.is_empty(),
        "every row's file stands in the package and not the program crate: {:?}",
        reading.amiss
    );
    // What: The one target folder the plan gives the library.
    // Why:  Every row must name this folder and no other.
    let mut expected_folders: BTreeSet<String> = BTreeSet::new();
    let _ = expected_folders.insert(PARALLEL_LIBRARY_FOLDER.to_string());
    assert_eq!(reading.folders, expected_folders);
}

/// Moving one parallel row or its file makes the placement guard fail.
#[test]
fn parallel_library_placement_control_fails_on_a_moved_row_or_file() {
    // What: The committed baseline fixture tree.
    // Why:  It is the positive control before each mutation.
    let baseline_fixture: PathBuf = new_fixture("parallel-library/baseline");
    // What: The folded name a moved row uses in the negative control.
    // Why:  It is clearly different from the one fixed folder.
    let other_folder: &str = "some_other_folder";
    // What: The role of one job row and file to move.
    // Why:  One moved row and one moved file exercise both fault branches.
    let moved_job: &str = "job_b";
    {
        let (_temporary, root) = materialize_fixture(baseline_fixture.as_path(), "parallel-base-");
        let reading = parallel_library_rows_of(root.as_path(), PARALLEL_LIBRARY)
            .expect("baseline parallel fixture answers");
        assert_eq!(reading.amiss, Vec::<String>::new());
        assert_eq!(reading.row_count, 2);
        assert!(reading.folders.contains(PARALLEL_LIBRARY_FOLDER));
    }
    {
        let (_temporary, root) = materialize_fixture(baseline_fixture.as_path(), "parallel-row-");
        // What: The fixture's decided row file.
        // Why:  The negative control changes one row there.
        let decided_path: PathBuf = root
            .join("package/git-policy/cli/layout-placement/decided/native__parallel.json");
        let mut decided: Value = read_json(decided_path.as_path());
        let row_key: String = parallel_job_row_key(moved_job);
        decided[row_key.as_str()]["folder"] = Value::String(other_folder.to_string());
        write_json(decided_path.as_path(), &decided);
        let moved = parallel_library_rows_of(root.as_path(), PARALLEL_LIBRARY)
            .expect("moved-row fixture answers");
        assert!(moved.folders.contains(other_folder));
        assert!(!moved.folders.contains(PARALLEL_LIBRARY_FOLDER) || moved.folders.len() > 1);
    }
    {
        let (_temporary, root) = materialize_fixture(baseline_fixture.as_path(), "parallel-file-");
        // What: The row's file in the package before the move.
        // Why:  Moving it into the program crate leaves the row without its package file.
        let from: PathBuf = root
            .join("package/parallel-work-within-a-budget/core-rust/src")
            .join(format!("{moved_job}.rs"));
        // What: The same basename inside the program crate.
        // Why:  Both the missing and still-in-program branches then hold.
        let to: PathBuf = root
            .join("package/git-policy/cli/src")
            .join(format!("{moved_job}.rs"));
        fs::rename(from.as_path(), to.as_path()).expect("the row's library file is moved");
        let moved_file = parallel_library_rows_of(root.as_path(), PARALLEL_LIBRARY)
            .expect("moved-file fixture answers");
        let expected_amiss: String = format!("{PARALLEL_LIBRARY_FOLDER}/{moved_job}");
        assert_eq!(moved_file.amiss, vec![expected_amiss]);
    }
}

/// The live transaction Git step's row names the program folder that owns it.
#[test]
fn transaction_git_awaiting_row_places_it_in_the_word_a_typed_line_folder() {
    // What: The live target strings for the awaited Git step's row.
    // Why:  The TypeScript control asserts the one crate and folder.
    let targets: Vec<String> =
        placing_targets_of_file(repository_root().as_path(), "transaction_git_awaiting")
            .expect("live transaction row answers");
    assert!(!targets.is_empty(), "the live data places the awaited Git step");
    // What: The one target the program folder names.
    // Why:  Every row for the file must point to this crate and folder.
    let expected_target: String = format!("{PROGRAM_CRATE}/{TRANSACTION_PROGRAM_FOLDER}");
    assert_eq!(targets, vec![expected_target]);
}

/// Sending the transaction row elsewhere makes the placing control fail.
#[test]
fn transaction_git_awaiting_row_control_fails_when_sent_elsewhere() {
    // What: The committed baseline fixture tree.
    // Why:  Its transaction row starts in the expected program folder.
    let baseline_fixture: PathBuf = new_fixture("parallel-library/baseline");
    // What: The folded name a moved transaction row uses.
    // Why:  It differs from the program folder the fixture starts with.
    let other_folder: &str = "somewhere_else";
    // What: The decided row key of the transaction row.
    // Why:  The mutation edits this one row.
    let row_key: &str = "native/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/transaction_git_awaiting.rs";
    {
        let (_temporary, root) = materialize_fixture(baseline_fixture.as_path(), "transaction-base-");
        let targets = placing_targets_of_file(root.as_path(), "transaction_git_awaiting")
            .expect("baseline transaction row answers");
        let expected_target: String = format!("{PROGRAM_CRATE}/{TRANSACTION_PROGRAM_FOLDER}");
        assert_eq!(targets, vec![expected_target]);
    }
    let (_temporary, root) = materialize_fixture(baseline_fixture.as_path(), "transaction-row-");
    // What: The fixture's decided row file.
    // Why:  The negative control changes the transaction row there.
    let decided_path: PathBuf = root
        .join("package/git-policy/cli/layout-placement/decided/native__parallel.json");
    let mut decided: Value = read_json(decided_path.as_path());
    decided[row_key]["folder"] = Value::String(other_folder.to_string());
    write_json(decided_path.as_path(), &decided);
    let moved = placing_targets_of_file(root.as_path(), "transaction_git_awaiting")
        .expect("moved transaction row answers");
    // What: The row's target after the move.
    // Why:  The guard sees the changed folder instead of the expected one.
    let moved_target: String = format!("{PROGRAM_CRATE}/{other_folder}");
    assert_eq!(moved, vec![moved_target]);
}

//endregion Parallel library live and negative placement controls

//region Parallel library control files

/// The live awaited-Git control stands beside its subject and is declared by its path line.
#[test]
fn transaction_git_awaiting_control_stands_beside_it_and_is_declared() {
    assert_eq!(
        transaction_control_fault_of(repository_root().as_path()),
        None,
        "the live transaction control stands beside its subject and is declared"
    );
}

/// Removing,
/// moving or undeclaring the transaction control makes its guard fail.
#[test]
fn transaction_git_awaiting_control_faults_when_removed_moved_or_undeclared() {
    // What: The committed control fixture tree.
    // Why:  Each mutation starts from one fresh copy of it.
    let controls_fixture: PathBuf = new_fixture("parallel-controls");
    // What: The folder holding the transaction subject and control.
    // Why:  Every mutation edits one path inside it.
    let relative_folder: PathBuf = PathBuf::from("package/git-policy/cli/src")
        .join(TRANSACTION_SOURCE_FOLDER);
    {
        let (_temporary, root) = materialize_fixture(controls_fixture.as_path(), "transaction-control-base-");
        assert_eq!(transaction_control_fault_of(root.as_path()), None);
    }
    {
        let (_temporary, root) = materialize_fixture(controls_fixture.as_path(), "transaction-control-move-");
        // What: The control file before it is moved.
        // Why:  Moving it out of its subject's folder leaves the sibling missing.
        let control: PathBuf = root.join(relative_folder.as_path()).join(TRANSACTION_CONTROL_FILE);
        // What: A nested folder the control is moved into.
        // Why:  It remains in the package but is no longer beside the subject.
        let nested: PathBuf = root
            .join(relative_folder.as_path())
            .join("a_nested_folder");
        fs::create_dir_all(nested.as_path()).expect("nested control folder is created");
        fs::rename(control.as_path(), nested.join(TRANSACTION_CONTROL_FILE))
            .expect("the transaction control is moved");
        assert!(transaction_control_fault_of(root.as_path()).is_some());
    }
    {
        let (_temporary, root) = materialize_fixture(controls_fixture.as_path(), "transaction-control-drop-");
        // What: The subject file whose declaration is removed.
        // Why:  The `#[path]` line must be present for the guard to pass.
        let subject: PathBuf = root.join(relative_folder.as_path()).join(TRANSACTION_SUBJECT_FILE);
        drop_lines_starting_with(subject.as_path(), "#[path =");
        assert!(transaction_control_fault_of(root.as_path()).is_some());
    }
    {
        let (_temporary, root) = materialize_fixture(controls_fixture.as_path(), "transaction-control-absent-");
        // What: The control file that is deleted.
        // Why:  An absent file must fault rather than pass silently.
        let control: PathBuf = root.join(relative_folder.as_path()).join(TRANSACTION_CONTROL_FILE);
        fs::remove_file(control.as_path()).expect("the transaction control is removed");
        assert!(transaction_control_fault_of(root.as_path()).is_some());
    }
}

/// The live panic control stands beside its subject and names no other module's helper.
#[test]
fn a_panic_that_ends_one_item_control_stands_beside_its_subject() {
    assert_eq!(
        panic_control_fault_of(repository_root().as_path()),
        None,
        "the live panic control stands beside its subject without crate::merge::"
    );
}

/// Moving,
/// undeclaring,
/// deleting or naming `crate::merge::` in the panic control faults it.
#[test]
fn a_panic_that_ends_one_item_control_faults_on_move_missing_path_or_crate_merge() {
    // What: The committed control fixture tree.
    // Why:  Each mutation starts from one fresh copy of it.
    let controls_fixture: PathBuf = new_fixture("parallel-controls");
    // What: The folder holding the panic subject and control.
    // Why:  Every mutation edits one path inside it.
    let relative_folder: PathBuf = PathBuf::from(PANIC_LIBRARY_SOURCE_FOLDER).join(PARALLEL_LIBRARY_FOLDER);
    {
        let (_temporary, root) = materialize_fixture(controls_fixture.as_path(), "panic-control-base-");
        assert_eq!(panic_control_fault_of(root.as_path()), None);
    }
    {
        let (_temporary, root) = materialize_fixture(controls_fixture.as_path(), "panic-control-move-");
        // What: The control file before it is moved.
        // Why:  A moved control no longer shares its subject's folder.
        let control: PathBuf = root.join(relative_folder.as_path()).join(PANIC_CONTROL_FILE);
        // What: A nested folder the control is moved into.
        // Why:  The folder comparison must notice the change.
        let nested: PathBuf = root
            .join(relative_folder.as_path())
            .join("a_nested_folder");
        fs::create_dir_all(nested.as_path()).expect("nested panic folder is created");
        fs::rename(control.as_path(), nested.join(PANIC_CONTROL_FILE))
            .expect("the panic control is moved");
        assert!(panic_control_fault_of(root.as_path()).is_some());
    }
    {
        let (_temporary, root) = materialize_fixture(controls_fixture.as_path(), "panic-control-drop-");
        // What: The subject file whose path line is removed.
        // Why:  The guard must fail when the declaration is dropped.
        let subject: PathBuf = root.join(relative_folder.as_path()).join(PANIC_SUBJECT_FILE);
        drop_lines_starting_with(subject.as_path(), "#[path =");
        assert!(panic_control_fault_of(root.as_path()).is_some());
    }
    {
        let (_temporary, root) = materialize_fixture(controls_fixture.as_path(), "panic-control-merge-");
        // What: The control file that gains another module's helper name.
        // Why:  The guard forbids exactly this dependency direction.
        let control: PathBuf = root.join(relative_folder.as_path()).join(PANIC_CONTROL_FILE);
        let text: String = fs::read_to_string(control.as_path()).expect("panic control is readable");
        fs::write(
            control.as_path(),
            format!("{text}\nuse crate::merge::SomeHelper;\n"),
        )
        .expect("panic control is written");
        assert!(panic_control_fault_of(root.as_path()).is_some());
    }
    {
        let (_temporary, root) = materialize_fixture(controls_fixture.as_path(), "panic-control-absent-");
        // What: The control file that is deleted.
        // Why:  An absent control must fault rather than pass silently.
        let control: PathBuf = root.join(relative_folder.as_path()).join(PANIC_CONTROL_FILE);
        fs::remove_file(control.as_path()).expect("the panic control is removed");
        assert!(panic_control_fault_of(root.as_path()).is_some());
    }
}

//endregion Parallel library control files

//region Repair library live and fixture controls

/// The live repair test files are reached and none of them names the program.
#[test]
fn repair_library_test_files_name_no_program_module_live() {
    // What: The live repository root.
    // Why:  Both the layout reader and the integrated reading read this checkout.
    let root: PathBuf = repository_root();
    // What: The ported layout reading of the repair library's test files.
    // Why:  It proves the live walk reached the library's files and names.
    let layout = library_test_files_of(root.as_path(), REPAIR_LIBRARY)
        .expect("live repair layout reading answers");
    // What: The live lifted library sources.
    // Why:  The lifted crate reader is part of the same program-use reading.
    let context: ReadingContext = ReadingContext::new(root.clone());
    let libraries = read_lifted_library_sources(&context).expect("live lifted library sources read");
    let lifted_files = lifted_library_files_of(libraries.as_slice());
    assert!(lifted_files.iter().any(|file| return file.library == REPAIR_LIBRARY));
    // What: The integrated live repair test-file reading.
    // Why:  It asserts the layout count and names with empty program paths.
    let reading: LibraryTestFilesReading =
        program_paths_of_the_librarys_test_files(root.as_path(), REPAIR_LIBRARY)
            .expect("live repair integrated reading answers");
    assert!(layout.test_files > 0, "the live repair library holds test files");
    assert_eq!(reading.test_files, layout.test_files);
    assert_eq!(reading.names, layout.names);
    assert_eq!(reading.program_paths, Vec::<ProgramPath>::new());
}

/// Planting the program crate's name in a lifted repair test file is reported.
#[test]
fn repair_library_lifted_test_file_reports_a_planted_program_crate_name() {
    // What: The committed lifted repair fixture tree.
    // Why:  Its package test file is the place a lifted crate-name use lands.
    let lifted_fixture: PathBuf = new_fixture("repair/lifted-one-level-up");
    let (_temporary, root) = materialize_fixture(lifted_fixture.as_path(), "repair-planted-");
    // What: The lifted test file in the disposable package.
    // Why:  The negative control edits this file's one body line.
    let test_file: PathBuf = root.join(REPAIR_LIFTED_TEST_FILE_RELATIVE);
    // What: A lifted test file that names only its own crate.
    // Why:  The baseline is a tree whose program path list is empty.
    let own_only: String = format!(
        "//! A lifted library test file naming only its own crate.\n\nuse crate::a_library_module::AnotherThing;\n"
    );
    fs::write(test_file.as_path(), own_only.as_str()).expect("lifted test file is written");
    let baseline = program_paths_of_the_librarys_test_files(root.as_path(), REPAIR_LIBRARY)
        .expect("own-only lifted fixture answers");
    assert!(baseline.program_paths.is_empty());
    // What: The program crate's name as Rust writes it.
    // Why:  A lifted library names the program by this crate name.
    let program_name: String = written_name_of(PROGRAM_CRATE);
    // What: The planted line that names a program module.
    // Why:  The reading must report this path under the lifted package file.
    let planted: String = format!(
        "{own_only}\nuse {program_name}::{REPAIR_PROGRAM_FOLDER}::a_program_module::AThing;\n"
    );
    fs::write(test_file.as_path(), planted.as_str()).expect("planted lifted test file is written");
    let reading = program_paths_of_the_librarys_test_files(root.as_path(), REPAIR_LIBRARY)
        .expect("planted lifted fixture answers");
    // What: The captured program path of this fixture.
    // Why:  The planted reading equals the TypeScript capture's program paths.
    let expected_paths: Value = expected_entry("repair", "repair-lifted-up")["programPaths"].clone();
    assert_eq!(
        serde_json::to_value(&reading.program_paths).expect("paths serialize"),
        expected_paths
    );
}

/// The under-level repair fixture reports the library test file's program path.
#[test]
fn repair_library_test_files_report_program_paths_under_the_level() {
    let _ = assert_repair_case(
        source_layout_base("repair-program-names-level").as_path(),
        "repair-program-names-level",
    );
}

/// The one-level-up repair fixture reports the same test file's program path.
#[test]
fn repair_library_test_files_report_the_same_program_paths_one_level_up() {
    let _ = assert_repair_case(
        source_layout_base("repair-program-names-up").as_path(),
        "repair-program-names-up",
    );
}

/// The no-program repair fixtures report no program path in either tree shape.
#[test]
fn repair_library_test_files_name_no_program_in_either_shape() {
    // What: The two fixture bases and their captured case names.
    // Why:  The same row set is read under the level and one level up.
    let cases: [(&str, &str); 2] = [
        ("repair-no-program-level", "repair-no-program-level"),
        ("repair-no-program-up", "repair-no-program-up"),
    ];
    for (base_name, case_name) in cases {
        let reading: LibraryTestFilesReading =
            assert_repair_case(source_layout_base(base_name).as_path(), case_name);
        assert!(reading.program_paths.is_empty());
        assert!(reading.test_files > 0);
    }
}

/// A planted program use in a no-program repair fixture is reported.
#[test]
fn repair_library_no_program_control_fails_on_a_planted_program_use() {
    // What: The committed under-level no-program repair fixture.
    // Why:  A copy is mutated with one program path.
    let no_program_fixture: PathBuf = source_layout_base("repair-no-program-level");
    let (_temporary, root) = materialize_fixture(no_program_fixture.as_path(), "repair-planted-path-");
    // What: The fixture's library test file under the level.
    // Why:  The planted use belongs in this file.
    let test_file: PathBuf = repair_source_file(
        root.as_path(),
        "native",
        "a_library_test_file_tests.rs",
    );
    let existing: String = fs::read_to_string(test_file.as_path()).expect("repair test file is readable");
    // What: The planted program path line.
    // Why:  It names a module the plan places in the program.
    let planted_line: String = format!(
        "use crate::{REPAIR_PROGRAM_FOLDER}::a_program_module::AThing;"
    );
    fs::write(
        test_file.as_path(),
        format!("{existing}\n{planted_line}\n"),
    )
    .expect("planted repair test file is written");
    let reading = program_paths_of_the_librarys_test_files(root.as_path(), REPAIR_LIBRARY)
        .expect("planted repair fixture answers");
    // What: The captured program path of the under-level repair fixture.
    // Why:  The negative control must equal that exact finding.
    let expected_paths: Value = expected_entry("repair", "repair-program-names-level")["programPaths"].clone();
    assert_eq!(
        serde_json::to_value(&reading.program_paths).expect("paths serialize"),
        expected_paths
    );
}

/// The empty repair fixture reads no test file and no program path.
#[test]
fn repair_library_empty_tree_reads_no_test_files_or_program_paths() {
    let reading: LibraryTestFilesReading = assert_repair_case(
        source_layout_base("repair-none-up").as_path(),
        "repair-none-up",
    );
    assert_eq!(reading.test_files, 0);
    assert!(reading.names.is_empty());
    assert!(reading.program_paths.is_empty());
}

/// Adding one test file beside its subject makes the empty repair fixture count it.
#[test]
fn repair_library_empty_tree_control_counts_an_added_test_file() {
    // What: The committed empty repair fixture.
    // Why:  It starts with no library test file.
    let empty_fixture: PathBuf = source_layout_base("repair-none-up");
    let (_temporary, root) = materialize_fixture(empty_fixture.as_path(), "repair-added-file-");
    // What: The committed under-level source files used to fill the empty tree.
    // Why:  The same subject and sidecar make the added file place as a sidecar.
    let donor_fixture: PathBuf = source_layout_base("repair-program-names-up");
    let donor_subject: PathBuf = donor_fixture
        .join("package/git-policy/cli/src/repair/a_library_test_file.rs.fixture");
    let donor_test: PathBuf = donor_fixture
        .join("package/git-policy/cli/src/repair/a_library_test_file_tests.rs.fixture");
    // What: The folder the added files go into.
    // Why:  The one-level-up tree keeps repair files directly under src/repair.
    let target_folder: PathBuf = root.join("package/git-policy/cli/src/repair");
    fs::create_dir_all(target_folder.as_path()).expect("repair folder is created");
    let _ = fs::copy(
        donor_subject.as_path(),
        target_folder.join("a_library_test_file.rs").as_path(),
    )
    .expect("repair subject is copied");
    let _ = fs::copy(
        donor_test.as_path(),
        target_folder.join("a_library_test_file_tests.rs").as_path(),
    )
    .expect("repair test file is copied");
    let reading = program_paths_of_the_librarys_test_files(root.as_path(), REPAIR_LIBRARY)
        .expect("added-file repair fixture answers");
    // What: The captured result of the same file added one level up.
    // Why:  The count, name and program path must match that whole reading.
    let expected: Value = expected_entry("repair", "repair-program-names-up");
    assert_eq!(
        serde_json::to_value(&reading).expect("reading serializes"),
        expected
    );
}

/// The lifted repair test file reports its package file path and crate-name path.
#[test]
fn repair_library_lifted_test_file_reports_program_crate_name_path() {
    let reading: LibraryTestFilesReading = assert_repair_case(
        new_fixture("repair/lifted-one-level-up").as_path(),
        "repair-lifted-up",
    );
    assert_eq!(reading.test_files, 1);
    assert_eq!(reading.program_paths.len(), 1);
    assert_eq!(reading.program_paths[0].file, REPAIR_LIFTED_TEST_FILE_RELATIVE);
    // What: The program crate's name as Rust writes it.
    // Why:  A lifted file names the program by this crate name.
    let program_name: String = written_name_of(PROGRAM_CRATE);
    let expected_prefix: String = format!("{program_name}::");
    assert!(reading.program_paths[0].path.starts_with(expected_prefix.as_str()));
}

/// Removing the crate-name use from the lifted repair test file empties its program paths.
#[test]
fn repair_library_lifted_test_file_control_drops_when_crate_name_use_is_removed() {
    // What: The committed lifted repair fixture tree.
    // Why:  A copy loses the one program crate-name line.
    let lifted_fixture: PathBuf = new_fixture("repair/lifted-one-level-up");
    let (_temporary, root) = materialize_fixture(lifted_fixture.as_path(), "repair-removed-use-");
    // What: The lifted test file whose crate-name use is removed.
    // Why:  Its own-crate use remains, so the test file is still counted.
    let test_file: PathBuf = root.join(REPAIR_LIFTED_TEST_FILE_RELATIVE);
    let program_prefix: String = format!("use {}::", written_name_of(PROGRAM_CRATE));
    drop_lines_starting_with(test_file.as_path(), program_prefix.as_str());
    let reading = program_paths_of_the_librarys_test_files(root.as_path(), REPAIR_LIBRARY)
        .expect("removed-use repair fixture answers");
    assert_eq!(reading.test_files, 1);
    assert!(reading.program_paths.is_empty());
}

//endregion Repair library live and fixture controls

//region Version-bump library live and fixture controls

/// The live version-bump library holds files and none of them names the program.
#[test]
fn version_bump_library_files_are_read_live() {
    // What: The live repository root.
    // Why:  The integrated reading reads its placement data and lifted sources.
    let root: PathBuf = repository_root();
    let reading: LibraryReading = program_paths_of_a_library(root.as_path(), VERSION_LIBRARY)
        .expect("live version-bump reading answers");
    assert!(
        reading.library_files > 0,
        "the live placement data places files in the version-bump library"
    );
    // What: The live lifted library sources.
    // Why:  The lifted package is part of the same library file count.
    let context: ReadingContext = ReadingContext::new(root.clone());
    let libraries = read_lifted_library_sources(&context).expect("live lifted library sources read");
    let lifted_files = lifted_library_files_of(libraries.as_slice());
    assert!(lifted_files.iter().any(|file| return file.library == VERSION_LIBRARY));
}

/// The live version-bump library names no program module.
#[test]
fn version_bump_library_files_name_no_program_module_live() {
    let reading: LibraryReading =
        program_paths_of_a_library(repository_root().as_path(), VERSION_LIBRARY)
            .expect("live version-bump reading answers");
    assert!(reading.library_files > 0);
    assert_eq!(reading.program_paths, Vec::<ProgramPath>::new());
}

/// A lifts list that names no library leaves the lifted package unread.
#[test]
fn version_bump_library_count_falls_to_zero_when_lifts_names_no_library() {
    // What: The committed lifted version-bump fixture tree.
    // Why:  Its package files are read only because the lifts list names the library.
    let lifted_fixture: PathBuf = new_fixture("version-bump/lifted-one-level-up");
    let (_temporary, root) = materialize_fixture(lifted_fixture.as_path(), "version-no-lifts-");
    // What: The fixture's lifts decision file.
    // Why:  Blanking its lifted list removes the library from the package reader.
    let lifts_path: PathBuf = root
        .join("package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json");
    let mut lifts: Value = read_json(lifts_path.as_path());
    lifts["lifted, in the order of the lifts"] = Value::Array(Vec::new());
    write_json(lifts_path.as_path(), &lifts);
    let reading = program_paths_of_a_library(root.as_path(), VERSION_LIBRARY)
        .expect("no-lifts version fixture answers");
    assert_eq!(reading.library_files, 0);
    assert!(reading.program_paths.is_empty());
}

/// Planting the program crate's name in the lifted version-bump file is reported.
#[test]
fn version_bump_library_program_paths_report_a_planted_program_crate_name() {
    // What: The committed lifted version-bump fixture tree.
    // Why:  Its package reader is the file a planted crate-name use goes into.
    let lifted_fixture: PathBuf = new_fixture("version-bump/lifted-one-level-up");
    let (_temporary, root) = materialize_fixture(lifted_fixture.as_path(), "version-planted-name-");
    // What: The lifted reader file in the disposable package.
    // Why:  The negative control edits this file's one program line.
    let reader_path: PathBuf = root.join(VERSION_LIFTED_READER_RELATIVE);
    let own_only: String = format!(
        "//! A lifted reader naming only its own crate.\n\nuse crate::another_library_module::AnotherThing;\n"
    );
    fs::write(reader_path.as_path(), own_only.as_str()).expect("lifted reader is written");
    let baseline = program_paths_of_a_library(root.as_path(), VERSION_LIBRARY)
        .expect("own-only version fixture answers");
    assert!(baseline.program_paths.is_empty());
    // What: The program crate's name as Rust writes it.
    // Why:  A lifted library names the program by this crate name.
    let program_name: String = written_name_of(PROGRAM_CRATE);
    // What: The planted crate-name path into the program group and folder.
    // Why:  The reading must report this path under the lifted package reader.
    let planted: String = format!(
        "{own_only}\nuse {program_name}::{VERSION_PROGRAM_GROUP}::{VERSION_PROGRAM_FOLDER}::a_program_module::AThing;\n"
    );
    fs::write(reader_path.as_path(), planted.as_str()).expect("planted lifted reader is written");
    let reading = program_paths_of_a_library(root.as_path(), VERSION_LIBRARY)
        .expect("planted version fixture answers");
    // What: The captured program path of this fixture.
    // Why:  The planted reading equals the TypeScript capture's program paths.
    let expected_paths: Value = expected_entry("version", "version-lifted-one-level-up")["programPaths"].clone();
    assert_eq!(
        serde_json::to_value(&reading.program_paths).expect("paths serialize"),
        expected_paths
    );
}

/// The three live differential fixtures stand in the program's version-bump folder.
#[test]
fn version_bump_differential_fixtures_stand_in_the_program_folder_live() {
    // What: The three fixture file names the plan moves.
    // Why:  The TypeScript control asks the same names.
    let names: Vec<String> = differential_fixture_names();
    let found = placings_of_files_named(repository_root().as_path(), names.as_slice())
        .expect("live differential fixture placings answer");
    assert!(found.unplaced.is_empty(), "every differential fixture has a row");
    assert_eq!(found.placings.len(), names.len());
    // What: The one target every differential fixture must name.
    // Why:  The program folder owns the version-bump check's fixtures.
    let expected_target: String = format!("{PROGRAM_CRATE}/{VERSION_PROGRAM_FOLDER}");
    for placing in &found.placings {
        let target: String = format!("{}/{}", placing.crate_name, placing.folder);
        assert_eq!(target, expected_target);
    }
}

/// Moving one differential fixture's row makes the placing control fail.
#[test]
fn version_bump_differential_placing_control_fails_on_a_moved_row() {
    // What: The committed differential fixture tree.
    // Why:  Its three rows start in the program folder.
    let fixture_tree: PathBuf = new_fixture("version-bump/differential-fixtures");
    // What: The three names the control asks for.
    // Why:  The baseline and moved cases use the same names.
    let names: Vec<String> = differential_fixture_names();
    // What: The folded name one moved row uses.
    // Why:  It differs from the program folder the fixture starts with.
    let other_folder: &str = "some_other_folder";
    {
        let (_temporary, root) = materialize_fixture(fixture_tree.as_path(), "differential-base-");
        let found = placings_of_files_named(root.as_path(), names.as_slice())
            .expect("baseline differential placings answer");
        let expected_target: String = format!("{PROGRAM_CRATE}/{VERSION_PROGRAM_FOLDER}");
        assert!(found.unplaced.is_empty());
        assert_eq!(found.placings.len(), names.len());
        for placing in &found.placings {
            let target: String = format!("{}/{}", placing.crate_name, placing.folder);
            assert_eq!(target, expected_target);
        }
    }
    let (_temporary, root) = materialize_fixture(fixture_tree.as_path(), "differential-row-");
    // What: The fixture's decided row file.
    // Why:  The negative control moves one file's row there.
    let decided_path: PathBuf = root
        .join("package/git-policy/cli/layout-placement/decided/native__dependent_version.json");
    let mut decided: Value = read_json(decided_path.as_path());
    // What: The moved fixture's stem.
    // Why:  Its row is the one moved in this control.
    let moved_stem: &str = "dependent_version_fixture_cases";
    let row_key: String = format!("native/dependent_version/{moved_stem}.rs");
    decided[row_key.as_str()]["folder"] = Value::String(other_folder.to_string());
    write_json(decided_path.as_path(), &decided);
    let moved = placings_of_files_named(root.as_path(), names.as_slice())
        .expect("moved differential placings answer");
    let moved_target: String = format!("{PROGRAM_CRATE}/{other_folder}");
    // What: The placing of the one moved file.
    // Why:  Its target must now name the other folder rather than the program folder.
    let moved_under: String = format!("native/dependent_version/{moved_stem}.rs");
    let moved_placings: Vec<String> = moved
        .placings
        .iter()
        .filter(|placing| return placing.under == moved_under)
        .map(|placing| return format!("{}/{}", placing.crate_name, placing.folder))
        .collect();
    assert_eq!(moved_placings, vec![moved_target]);
    assert!(moved.unplaced.is_empty());
}

/// The under-level version-bump fixture reports the library file's program path.
#[test]
fn version_bump_library_program_paths_under_the_level() {
    let _ = assert_version_case(
        new_fixture("version-bump/program-under-level").as_path(),
        "version-program-under-level",
    );
}

/// The one-level-up version-bump fixture reports the same library file's program path.
#[test]
fn version_bump_library_program_paths_one_level_up() {
    let _ = assert_version_case(
        new_fixture("version-bump/program-one-level-up").as_path(),
        "version-program-one-level-up",
    );
}

/// The library reader is placed in its target folder in both tree shapes.
#[test]
fn version_bump_library_file_is_placed_in_both_tree_shapes() {
    // What: The two fixture trees and their captured placing case names.
    // Why:  One row set serves the under-level and one-level-up shapes.
    let cases: [(&str, &str); 2] = [
        ("version-bump/program-under-level", "version-program-under-level"),
        ("version-bump/program-one-level-up", "version-program-one-level-up"),
    ];
    // What: The one file name the placing control asks for.
    // Why:  The library reader is the file both rows place.
    let names: Vec<String> = vec!["a_library_reader.rs".to_string()];
    for (fixture_relative, case_name) in cases {
        assert_placings_case(new_fixture(fixture_relative).as_path(), case_name, names.as_slice());
    }
}

/// Removing the library reader's row reports the file among the unplaced paths.
#[test]
fn version_bump_placing_control_reports_a_missing_row() {
    // What: The under-level version-bump fixture tree.
    // Why:  The missing-row control removes its reader's decided row.
    let fixture_tree: PathBuf = new_fixture("version-bump/program-under-level");
    let (_temporary, root) = materialize_fixture(fixture_tree.as_path(), "version-missing-row-");
    // What: The fixture's decided row file.
    // Why:  The reader's row is removed from this document.
    let decided_path: PathBuf = root
        .join("package/git-policy/cli/layout-placement/decided/native__reading_a_version.json");
    let mut decided: Value = read_json(decided_path.as_path());
    // What: The key of the reader's row.
    // Why:  Removing it leaves the reader file with no row.
    let row_key: &str = "native/reading_a_version/a_library_reader.rs";
    let removed: Option<Value> = decided
        .as_object_mut()
        .expect("decided row file holds an object")
        .remove(row_key);
    assert!(removed.is_some(), "the baseline fixture held the reader's row");
    write_json(decided_path.as_path(), &decided);
    // What: The file name the placing control asks for.
    // Why:  The same name finds the now-unplaced file.
    let names: Vec<String> = vec!["a_library_reader.rs".to_string()];
    let found = placings_of_files_named(root.as_path(), names.as_slice())
        .expect("missing-row placings answer");
    // What: The captured under path of the reader.
    // Why:  The unplaced list names this exact path.
    let expected_under: String = expected_entry("placings", "version-program-under-level")["placings"][0]["under"]
        .as_str()
        .expect("captured under path is text")
        .to_string();
    assert!(found.placings.is_empty());
    assert_eq!(found.unplaced, vec![expected_under]);
}

/// The no-program version-bump fixtures report no program path in either shape.
#[test]
fn version_bump_library_names_no_program_in_either_shape() {
    // What: The two fixture trees and their captured reading case names.
    // Why:  Both shapes must report the same zero program paths and counts.
    let cases: [(&str, &str); 2] = [
        ("version-bump/no-program-under-level", "version-no-program-under-level"),
        ("version-bump/no-program-one-level-up", "version-no-program-one-level-up"),
    ];
    for (fixture_relative, case_name) in cases {
        let reading: LibraryReading =
            assert_version_case(new_fixture(fixture_relative).as_path(), case_name);
        assert_eq!(reading.library_files, 2);
        assert!(reading.program_paths.is_empty());
    }
}

/// Planting a program use in a no-program version-bump fixture is reported.
#[test]
fn version_bump_no_program_control_fails_on_a_planted_program_path() {
    // What: The under-level no-program version-bump fixture.
    // Why:  A copy is mutated with one program use.
    let fixture_tree: PathBuf = new_fixture("version-bump/no-program-under-level");
    let (_temporary, root) = materialize_fixture(fixture_tree.as_path(), "version-planted-path-");
    // What: The library reader file under the level.
    // Why:  The planted path belongs in this file.
    let reader_path: PathBuf = version_source_file(root.as_path(), "native", "a_library_reader.rs");
    let existing: String = fs::read_to_string(reader_path.as_path()).expect("reader file is readable");
    // What: The planted program path line.
    // Why:  It names a module the plan places in the program.
    let planted_line: String = format!(
        "use crate::{VERSION_PROGRAM_FOLDER}::a_program_module::AThing;"
    );
    fs::write(
        reader_path.as_path(),
        format!("{existing}\n{planted_line}\n"),
    )
    .expect("planted reader is written");
    let reading = program_paths_of_a_library(root.as_path(), VERSION_LIBRARY)
        .expect("planted version fixture answers");
    let expected_paths: Value = expected_entry("version", "version-program-under-level")["programPaths"].clone();
    assert_eq!(
        serde_json::to_value(&reading.program_paths).expect("paths serialize"),
        expected_paths
    );
}

/// The empty version-bump fixture reads no library file and no program path.
#[test]
fn version_bump_empty_tree_reads_no_library_file_or_program_path() {
    let reading: LibraryReading = assert_version_case(
        new_fixture("version-bump/none-one-level-up").as_path(),
        "version-none-one-level-up",
    );
    assert_eq!(reading.library_files, 0);
    assert!(reading.program_paths.is_empty());
}

/// Adding one library file to the empty version-bump fixture makes the count one.
#[test]
fn version_bump_empty_tree_control_counts_an_added_library_file() {
    // What: The committed empty version-bump fixture.
    // Why:  It starts with no library file.
    let empty_fixture: PathBuf = new_fixture("version-bump/none-one-level-up");
    let (_temporary, root) = materialize_fixture(empty_fixture.as_path(), "version-added-file-");
    // What: The committed no-program reader file used to fill the empty tree.
    // Why:  Its text names no program module and its row places it in the library.
    let donor_fixture: PathBuf = new_fixture("version-bump/no-program-one-level-up");
    let donor_reader: PathBuf = donor_fixture
        .join("package/git-policy/cli/src/reading_a_version/a_library_reader.rs.fixture");
    let donor_text: String = fs::read_to_string(donor_reader.as_path()).expect("donor reader is readable");
    // What: The added library reader's path in the disposable tree.
    // Why:  The decided row maps this one-level-up path to the library.
    let added_reader: PathBuf = root
        .join("package/git-policy/cli/src/reading_a_version/a_library_reader.rs");
    let parent = added_reader.parent().expect("added reader has a folder");
    fs::create_dir_all(parent).expect("added reader folder is created");
    fs::write(added_reader.as_path(), donor_text.as_str()).expect("added reader is written");
    let reading = program_paths_of_a_library(root.as_path(), VERSION_LIBRARY)
        .expect("added-file version fixture answers");
    assert_eq!(reading.library_files, 1);
    assert!(reading.program_paths.is_empty());
}

/// The lifted version-bump file reports its package path and crate-name program path.
#[test]
fn version_bump_lifted_file_reports_program_crate_name_path() {
    let reading: LibraryReading = assert_version_case(
        new_fixture("version-bump/lifted-one-level-up").as_path(),
        "version-lifted-one-level-up",
    );
    assert_eq!(reading.library_files, 2);
    assert_eq!(reading.program_paths.len(), 1);
    assert_eq!(reading.program_paths[0].file, VERSION_LIFTED_READER_RELATIVE);
    // What: The program crate's name as Rust writes it.
    // Why:  A lifted file names the program by this crate name.
    let program_name: String = written_name_of(PROGRAM_CRATE);
    let expected_prefix: String = format!("{program_name}::");
    assert!(reading.program_paths[0].path.starts_with(expected_prefix.as_str()));
}

/// Removing the crate-name use from the lifted version-bump file empties its program paths.
#[test]
fn version_bump_lifted_file_control_drops_when_crate_name_use_is_removed() {
    // What: The committed lifted version-bump fixture tree.
    // Why:  A copy loses the one program crate-name line.
    let lifted_fixture: PathBuf = new_fixture("version-bump/lifted-one-level-up");
    let (_temporary, root) = materialize_fixture(lifted_fixture.as_path(), "version-removed-use-");
    // What: The lifted reader file whose crate-name use is removed.
    // Why:  Its own-crate use remains, so the library file is still counted.
    let reader_path: PathBuf = root.join(VERSION_LIFTED_READER_RELATIVE);
    let program_prefix: String = format!("use {}::", written_name_of(PROGRAM_CRATE));
    drop_lines_starting_with(reader_path.as_path(), program_prefix.as_str());
    let reading = program_paths_of_a_library(root.as_path(), VERSION_LIBRARY)
        .expect("removed-use version fixture answers");
    // What: The captured baseline reading of this fixture.
    // Why:  The library file count stays the same while program paths empty.
    let baseline: Value = expected_entry("version", "version-lifted-one-level-up");
    let expected_count: usize = baseline["libraryFiles"]
        .as_u64()
        .expect("captured library count is a number") as usize;
    assert_eq!(reading.library_files, expected_count);
    assert!(reading.program_paths.is_empty());
}

//endregion Version-bump library live and fixture controls
