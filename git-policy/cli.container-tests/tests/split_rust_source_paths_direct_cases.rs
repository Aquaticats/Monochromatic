//! Direct Rust controls for branches not reached by a committed case
//! and for the TypeScript cases that exercise the source path helpers.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::split_rust_source_paths::{
    CrateSources,
    MoversReadingError,
    WhereEachTargetFolderStandsReading,
    declared_files_of,
    is_old_index,
    is_old_index_file,
    module_chain_of,
    subjects_of_sidecars,
    test_targets_of,
    the_movers_reading_of,
    where_each_target_folder_stands_of,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

// Build a source walk record from absolute paths and their texts.
fn crate_sources_of(entries: &[(&str, &str)]) -> CrateSources {
    let mut sources: Vec<String> = Vec::new();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for (path, text) in entries {
        sources.push((*path).to_string());
        let _ = texts.insert((*path).to_string(), (*text).to_string());
    }
    return CrateSources {
        files: sources.clone(),
        sources,
        texts,
    };
}

// Build the path-under-src map for the given absolute source paths.
fn under_of_paths(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
    let mut under_of: BTreeMap<String, String> = BTreeMap::new();
    for (absolute, under) in entries {
        let _ = under_of.insert((*absolute).to_string(), (*under).to_string());
    }
    return under_of;
}

// Create one disposable repository directory under the package target folder.
fn scratch() -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("split-rust-source-paths-direct-cases");
    fs::create_dir_all(parent.as_path()).expect("direct scratch parent is created");
    return tempfile::Builder::new()
        .prefix("direct-")
        .tempdir_in(parent)
        .expect("direct scratch folder is created");
}

// Write one text file under a disposable root, creating its parents.
fn write_file(
    root: &Path,
    relative: &str,
    text: &str,
) {
    let full: PathBuf = root.join(relative);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).expect("fixture parent folder is created");
    }
    fs::write(full, text).expect("fixture file is written");
}

#[test]
fn a_file_a_mod_line_of_the_folders_index_file_declares_still_stands_inside_the_folders_module() {
    let sources = crate_sources_of(&[
        (
            "/repo/src/native/repair/mod.rs",
            "mod a_module_of_the_folder;\n",
        ),
        ("/repo/src/native/repair/a_module_of_the_folder.rs", ""),
    ]);
    let under_of = under_of_paths(&[
        ("/repo/src/native/repair/mod.rs", "native/repair/mod.rs"),
        (
            "/repo/src/native/repair/a_module_of_the_folder.rs",
            "native/repair/a_module_of_the_folder.rs",
        ),
    ]);
    let subjects = subjects_of_sidecars(&sources, &under_of);
    assert!(!subjects.contains_key("/repo/src/native/repair/a_module_of_the_folder.rs"));
    let chain = module_chain_of("native/repair/a_module_of_the_folder.rs", &subjects);
    assert_eq!(chain, vec!["native", "repair", "a_module_of_the_folder"]);
}

#[test]
fn a_sidecar_still_follows_the_subject_whose_path_line_declares_it() {
    let sources = crate_sources_of(&[
        (
            "/repo/src/native/repair/a_subject_of_a_sidecar.rs",
            "#[path = \"a_subject_of_a_sidecar_tests.rs\"]\nmod tests;\n",
        ),
        (
            "/repo/src/native/repair/a_subject_of_a_sidecar_tests.rs",
            "",
        ),
    ]);
    let under_of = under_of_paths(&[
        (
            "/repo/src/native/repair/a_subject_of_a_sidecar.rs",
            "native/repair/a_subject_of_a_sidecar.rs",
        ),
        (
            "/repo/src/native/repair/a_subject_of_a_sidecar_tests.rs",
            "native/repair/a_subject_of_a_sidecar_tests.rs",
        ),
    ]);
    let subjects = subjects_of_sidecars(&sources, &under_of);
    let sidecar = subjects
        .get("/repo/src/native/repair/a_subject_of_a_sidecar_tests.rs")
        .expect("the sidecar has its subject");
    assert_eq!(
        sidecar.declaring_file,
        "/repo/src/native/repair/a_subject_of_a_sidecar.rs"
    );
    assert_eq!(sidecar.module.as_deref(), Some("tests"));
    let chain = module_chain_of("native/repair/a_subject_of_a_sidecar_tests.rs", &subjects);
    assert_eq!(
        chain,
        vec![
            "native",
            "repair",
            "a_subject_of_a_sidecar",
            "a_subject_of_a_sidecar_tests",
        ]
    );
}

#[test]
fn declared_files_read_main_rs_index_lines_and_ignore_other_files_mod_lines() {
    let sources = crate_sources_of(&[
        ("/repo/src/main.rs", "mod one_tests;\nmod plain;\n"),
        ("/repo/src/other.rs", "mod ignored;\n"),
    ]);
    let declared = declared_files_of(&sources);
    assert!(!declared.contains_key("/repo/src/other.rs"));
    let main = declared
        .get("/repo/src/main.rs")
        .expect("main.rs declarations are read");
    assert_eq!(main.len(), 2);
    assert_eq!(main[0].name, "one_tests.rs");
    assert_eq!(main[0].module.as_deref(), Some("one_tests"));
    assert!(main[0].of_index_file);
    assert_eq!(main[1].name, "plain.rs");
}

#[test]
fn a_path_line_without_a_mod_line_declares_the_file_with_its_own_module() {
    let sources = crate_sources_of(&[
        (
            "/repo/src/native/folder/declaring.rs",
            "#[path = \"only_tests.rs\"]\nconst X: u8 = 1;\n",
        ),
        ("/repo/src/native/folder/only_tests.rs", ""),
    ]);
    let under_of = under_of_paths(&[(
        "/repo/src/native/folder/only_tests.rs",
        "native/folder/only_tests.rs",
    )]);
    let subjects = subjects_of_sidecars(&sources, &under_of);
    let declaration = subjects
        .get("/repo/src/native/folder/only_tests.rs")
        .expect("the path line declares the sidecar");
    assert_eq!(
        declaration.declaring_file,
        "/repo/src/native/folder/declaring.rs"
    );
    assert_eq!(declaration.module, None);
}

#[test]
fn test_targets_of_keeps_only_src_paths_in_test_sections() {
    let folder = scratch();
    write_file(
        folder.path(),
        "package/git-policy/cli/Cargo.toml",
        "[[test]]\npath = \"tests/outside_tests.rs\"\n[[test]]\npath = 42\n[[test]]\npath = \"src/inside_tests.rs\"\n[[lib]]\npath = \"src/not_tests.rs\"\n",
    );
    let targets = test_targets_of(folder.path()).expect("manifest parses");
    assert_eq!(
        targets.into_iter().collect::<Vec<String>>(),
        vec!["inside_tests.rs".to_string()]
    );
}

#[test]
fn old_index_predicates_share_the_same_answer() {
    assert_eq!(is_old_index("a/mod.rs"), is_old_index_file("a/mod.rs"));
    assert!(is_old_index_file("a/mod.rs"));
    assert!(!is_old_index_file("a/main.rs"));
}

#[test]
fn the_movers_reading_maps_decided_json_to_syntax_error() {
    let folder = scratch();
    write_file(
        folder.path(),
        "doc/planning/cli-git-source-layout-groups.json",
        "{\"after_the_reformat\":{\"placements\":{},\"folder_placement\":{}}}\n",
    );
    write_file(
        folder.path(),
        "package/git-policy/cli/layout-placement/decided/native__folder.json",
        "not json\n",
    );
    let error = the_movers_reading_of(
        folder.path().join("package/git-policy/cli").as_path(),
        folder
            .path()
            .join("doc/planning/cli-git-source-layout-groups.json")
            .as_path(),
        folder
            .path()
            .join("package/git-policy/cli/layout-placement/decided")
            .as_path(),
        folder
            .path()
            .join("package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json")
            .as_path(),
    )
    .expect_err("bad decided JSON is refused");
    assert!(matches!(error, MoversReadingError::Json { .. }));
    assert_eq!(error.name(), "SyntaxError");
}

#[test]
fn the_movers_reading_maps_a_layout_refusal_to_source_layout_error() {
    let folder = scratch();
    write_file(
        folder.path(),
        "doc/planning/cli-git-source-layout-groups.json",
        "{\"after_the_reformat\":{\"placements\":{\"module\":[\"cli\",\"folder\",\"module\"]},\"folder_placement\":{}}}\n",
    );
    write_file(
        folder.path(),
        "package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json",
        "{\"lifted, in the order of the lifts\":[],\"folded into the program\":[]}\n",
    );
    write_file(
        folder.path(),
        "package/git-policy/cli/Cargo.toml",
        "[lib]\npath = \"src/first/lib.rs\"\n[[bin]]\npath = \"src/second/main.rs\"\n",
    );
    let error = the_movers_reading_of(
        folder.path().join("package/git-policy/cli").as_path(),
        folder
            .path()
            .join("doc/planning/cli-git-source-layout-groups.json")
            .as_path(),
        folder
            .path()
            .join("package/git-policy/cli/layout-placement/decided")
            .as_path(),
        folder
            .path()
            .join("package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json")
            .as_path(),
    )
    .expect_err("two source roots are refused by the layout reader");
    assert_eq!(error.name(), "SourceLayoutError");
    assert!(error.message().contains("source roots in 2 folders"));
}

#[test]
fn where_each_target_folder_accepts_json_arrays_as_empty_maps() {
    let folder = scratch();
    write_file(
        folder.path(),
        "package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json",
        "{\"target_folders\":[],\"libraries\":[]}\n",
    );
    match where_each_target_folder_stands_of(folder.path()) {
        WhereEachTargetFolderStandsReading::Stands {
            stands,
        } => {
            assert_eq!(stands.rows, 0);
            assert!(stands.crate_of_spelled_folder().is_empty());
            let row = git_policy_cli_container_tests::crate_loop_reading_steps::PlacementRow {
                crate_name: "cli".to_string(),
                folder: "missing".to_string(),
                file: "module".to_string(),
            };
            let standing = stands.standing_of(&row);
            assert_eq!(standing.folder, "");
            assert_eq!(standing.missing.as_deref(), Some("cli/missing"));
        }
        WhereEachTargetFolderStandsReading::Problem {
            problem,
        } => {
            panic!("the array maps answer stands, got problem: {problem}");
        }
    }
}
