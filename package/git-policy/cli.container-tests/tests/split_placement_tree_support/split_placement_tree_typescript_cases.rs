//! What:
//!  Captured TypeScript unit cases that reach the placement tree and data producers.
//! Why:
//!  The producer functions are exercised by the placement suites through fixture trees;
//!  these controls keep each suite case name and check the tree facts and data reading that case depends on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node package/git-policy/cli/bin/the-crate-split-rounds-left-a-path-declared-child-module.unit.test.ts
//! ```

/// Import the source file record.
use git_policy_cli_container_tests::source_placement::SourceFile;
/// Import the reading context.
use git_policy_cli_container_tests::split_placement_inputs_reading::ReadingContext;
/// Import the placement tree operations.
use git_policy_cli_container_tests::split_placement_tree::{
    files_of_each_folder_of,
    placement_data_of,
    placement_tree_of,
};
/// Import the module chain reader.
use git_policy_cli_container_tests::split_rust_source_paths::module_chain_of;
/// Import the walked source record.
use git_policy_cli_container_tests::split_rust_source_paths_sources::CrateSources;
/// Import ordered sets for test targets.
use std::collections::BTreeSet;
/// Import path types for the synthetic source root.
use std::path::Path;

use super::split_placement_tree_fixture_tree::materialize_tree;

// Build one source walk record from entries relative to the source root.
fn crate_sources_of(
    source_root: &str,
    entries: &[(&str, &str)],
) -> CrateSources {
    let mut paths: Vec<String> = Vec::new();
    let mut texts: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for (relative, text) in entries {
        let absolute: String = format!("{source_root}/{relative}");
        paths.push(absolute.clone());
        let _ = texts.insert(absolute, (*text).to_string());
    }
    return CrateSources {
        files: paths.clone(),
        sources: paths,
        texts,
    };
}

// Find one file of a folder list by its path under `src`.
fn file_at<'a>(
    files: &'a [SourceFile],
    path: &str,
) -> &'a SourceFile {
    return files
        .iter()
        .find(|file| return file.path == path)
        .expect("the folder holds the named file");
}

/// TypeScript case:
/// a child's path to a module a sibling line declares names that module's library,
/// not the folder above.
#[test]
fn a_child_s_path_to_a_module_a_sibling_line_declares_names_that_module_s_library_not_the_folder_above()
 {
    let source_root = "/repo/package/git-policy/cli/src";
    let sources = crate_sources_of(
        source_root,
        &[
            (
                "native/repair/a_declaring_module.rs",
                "#[path = \"a_declaring_module_a_sibling.rs\"]\nmod a_sibling;\n#[path = \"a_declaring_module_a_reader.rs\"]\nmod a_reader;\n",
            ),
            (
                "native/repair/a_declaring_module_a_sibling.rs",
                "//! Sibling.\n",
            ),
            (
                "native/repair/a_declaring_module_a_reader.rs",
                "//! Reader.\n",
            ),
        ],
    );
    let tree = placement_tree_of(&sources, Path::new(source_root));
    assert_eq!(
        tree.declarers.get("a_declaring_module_a_sibling.rs"),
        Some(&vec!["native/repair/a_declaring_module.rs".to_string()])
    );
    let declaration = tree
        .subjects
        .get("native/repair/a_declaring_module_a_sibling.rs")
        .expect("the sibling has its declaration");
    assert_eq!(
        declaration.declaring_file,
        "native/repair/a_declaring_module.rs"
    );
    assert_eq!(declaration.module.as_deref(), Some("a_sibling"));
    assert_eq!(
        module_chain_of(
            "native/repair/a_declaring_module_a_sibling.rs",
            &tree.subjects
        ),
        vec![
            "native".to_string(),
            "repair".to_string(),
            "a_declaring_module".to_string(),
            "a_sibling".to_string(),
        ]
    );
}

/// TypeScript case:
/// a child's bare path names the module of the file that declares it.
#[test]
fn a_child_s_bare_path_names_the_module_of_the_file_that_declares_it() {
    let source_root = "/repo/package/git-policy/cli/src";
    let sources = crate_sources_of(
        source_root,
        &[
            (
                "native/repair/a_declaring_module.rs",
                "#[path = \"a_declaring_module_a_reader.rs\"]\nmod a_reader;\n",
            ),
            (
                "native/repair/a_declaring_module_a_reader.rs",
                "//! Reader.\n",
            ),
        ],
    );
    let tree = placement_tree_of(&sources, Path::new(source_root));
    let declaration = tree
        .subjects
        .get("native/repair/a_declaring_module_a_reader.rs")
        .expect("the reader has its declaration");
    assert_eq!(
        declaration.declaring_file,
        "native/repair/a_declaring_module.rs"
    );
    assert_eq!(declaration.module.as_deref(), Some("a_reader"));
    assert_eq!(
        module_chain_of(
            "native/repair/a_declaring_module_a_reader.rs",
            &tree.subjects
        ),
        vec![
            "native".to_string(),
            "repair".to_string(),
            "a_declaring_module".to_string(),
            "a_reader".to_string(),
        ]
    );
}

/// TypeScript case:
/// a file a `mod` line of the folder's index file declares still stands inside the folder's module.
#[test]
fn a_file_a_mod_line_of_the_folders_index_file_declares_still_stands_inside_the_folders_module() {
    let source_root = "/repo/package/git-policy/cli/src";
    let sources = crate_sources_of(
        source_root,
        &[
            (
                "native/repair/mod.rs",
                "mod a_module_of_the_folder;\nmod a_sidecar_tests;\n",
            ),
            (
                "native/repair/a_module_of_the_folder.rs",
                "pub const ONE: u8 = 1;\n",
            ),
            ("native/repair/a_sidecar_tests.rs", "//! Sidecar.\n"),
        ],
    );
    let tree = placement_tree_of(&sources, Path::new(source_root));
    assert!(
        !tree
            .subjects
            .contains_key("native/repair/a_module_of_the_folder.rs"),
        "an index mod line records only a sidecar"
    );
    assert!(
        tree.subjects
            .contains_key("native/repair/a_sidecar_tests.rs"),
        "the index declares its sidecar"
    );
    assert_eq!(
        tree.standing.get("native/repair"),
        Some(&vec!["a_module_of_the_folder".to_string()])
    );
    assert_eq!(
        module_chain_of("native/repair/a_module_of_the_folder.rs", &tree.subjects),
        vec![
            "native".to_string(),
            "repair".to_string(),
            "a_module_of_the_folder".to_string(),
        ]
    );
}

/// TypeScript case:
/// a sidecar still follows the subject whose `#[path]` line declares it.
#[test]
fn a_sidecar_still_follows_the_subject_whose_path_line_declares_it() {
    let source_root = "/repo/package/git-policy/cli/src";
    let sources = crate_sources_of(
        source_root,
        &[
            (
                "native/repair/a_subject_of_a_sidecar.rs",
                "#[path = \"a_subject_of_a_sidecar_tests.rs\"]\nmod tests;\n",
            ),
            (
                "native/repair/a_subject_of_a_sidecar_tests.rs",
                "//! Sidecar.\n",
            ),
        ],
    );
    let tree = placement_tree_of(&sources, Path::new(source_root));
    let declaration = tree
        .subjects
        .get("native/repair/a_subject_of_a_sidecar_tests.rs")
        .expect("the sidecar has its declaration");
    assert_eq!(
        declaration.declaring_file,
        "native/repair/a_subject_of_a_sidecar.rs"
    );
    assert_eq!(declaration.module.as_deref(), Some("tests"));
    assert_eq!(
        tree.declarers.get("a_subject_of_a_sidecar_tests.rs"),
        Some(&vec!["native/repair/a_subject_of_a_sidecar.rs".to_string()])
    );
    let files = files_of_each_folder_of(&tree, &BTreeSet::new());
    let folder_files = files
        .own
        .get("native/repair")
        .expect("the source folder holds its files");
    let sidecar = file_at(
        folder_files.as_slice(),
        "native/repair/a_subject_of_a_sidecar_tests.rs",
    );
    assert!(sidecar.sidecar);
    assert!(!sidecar.test_target);
    assert_eq!(
        sidecar.declared_by,
        vec!["native/repair/a_subject_of_a_sidecar.rs".to_string()]
    );
}

/// TypeScript case:
/// a `#[path]` child is still placed by its own row,
/// in the library that row names.
#[test]
fn a_path_child_is_still_placed_by_its_own_row_in_the_library_that_row_names() {
    let source_root = "/repo/package/git-policy/cli/src";
    let sources = crate_sources_of(
        source_root,
        &[
            (
                "native/repair/a_declaring_module.rs",
                "#[path = \"a_declaring_module_a_sibling.rs\"]\nmod a_sibling;\n#[path = \"a_declaring_module_a_reader.rs\"]\nmod a_reader;\n",
            ),
            (
                "native/repair/a_declaring_module_a_sibling.rs",
                "//! Sibling.\n",
            ),
            (
                "native/repair/a_declaring_module_a_reader.rs",
                "//! Reader.\n",
            ),
        ],
    );
    let tree = placement_tree_of(&sources, Path::new(source_root));
    assert_eq!(
        tree.standing.get("native/repair"),
        Some(&vec![
            "a_declaring_module".to_string(),
            "a_declaring_module_a_sibling".to_string(),
            "a_declaring_module_a_reader".to_string(),
        ])
    );
    let reader = tree
        .subjects
        .get("native/repair/a_declaring_module_a_reader.rs")
        .expect("the reader has its declaration");
    assert_eq!(reader.module.as_deref(), Some("a_reader"));
    let sibling = tree
        .subjects
        .get("native/repair/a_declaring_module_a_sibling.rs")
        .expect("the sibling has its declaration");
    assert_eq!(sibling.module.as_deref(), Some("a_sibling"));
}

/// TypeScript case:
/// reads the sources and the decided rows,
/// so a reading that reached neither says so.
#[test]
fn reads_the_sources_and_the_decided_rows_so_a_reading_that_reached_neither_says_so() {
    let (_temporary, root, _case) = materialize_tree("full-facts");
    let context: ReadingContext = ReadingContext::new(root);
    let data = placement_data_of(&context).expect("the fixture placement data reads");
    assert!(!data.placements.is_empty());
    assert!(!data.folder_targets.is_empty());
    assert!(!data.decided.is_empty());
    assert!(!data.lifted.is_empty());
    assert!(!data.folded.is_empty());
    assert!(
        data.test_targets
            .as_ref()
            .is_some_and(|targets| return !targets.is_empty())
    );
    let tree = data.tree.as_ref().expect("the tree facts are read");
    assert!(!tree.sources.sources.is_empty());
    assert!(!tree.paths.is_empty());
}

/// TypeScript case:
/// reads every source file,
/// every queued folder and the mover's own placements,
/// so a reading that reached nothing says so.
#[test]
fn reads_every_source_file_every_queued_folder_and_the_mover_s_own_placements_so_a_reading_that_reached_nothing_says_so()
 {
    let (_temporary, root, _case) = materialize_tree("full-facts");
    let context: ReadingContext = ReadingContext::new(root);
    let data = placement_data_of(&context).expect("the fixture placement data reads");
    let tree = data.tree.as_ref().expect("the tree facts are read");
    assert!(!tree.sources.sources.is_empty());
    assert!(!tree.standing.is_empty());
    assert!(!data.folder_targets.is_empty());
    assert!(!data.decided.is_empty());
    let mover = data.mover.as_ref().expect("the mover reading is made");
    assert!(!mover.decided.is_empty());
    assert!(!mover.data.placements.is_empty());
}

/// TypeScript case:
/// round 5 names the list of lifted libraries it could not read,
/// and counts no library file.
#[test]
fn round_5_names_the_list_of_lifted_libraries_it_could_not_read_and_counts_no_library_file() {
    let (_temporary, root, _case) = materialize_tree("lifts-invalid-json");
    let context: ReadingContext = ReadingContext::new(root);
    let data = placement_data_of(&context).expect("the placement data reads beside a broken list");
    let problem = data
        .lifted_libraries_problem
        .as_ref()
        .expect("the broken libraries list is named");
    assert!(problem.contains("the-libraries-the-split-lifts.json"));
    assert!(problem.contains("is not valid JSON"));
    assert!(data.lifted.is_empty());
    assert!(data.folded.is_empty());
    let tree = data.tree.as_ref().expect("the tree facts are read");
    assert!(tree.sources.sources.is_empty());
}
