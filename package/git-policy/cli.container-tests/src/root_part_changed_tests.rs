//! What:
//!  Unit checks of the source files root's modes reach and the report lines.
//! Why:
//!  The release question must find a reached change,
//!  ignore an unreached one and follow a re-export through an index file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './root-part-changed.unit.test.ts';
//! ```

/// Import the report types and checks from the parent module.
use super::{
    RootPartAnswer,
    exit_status_of,
    lines_of,
};
/// Import the crate tree and reach reader.
use crate::root_part_changed_source_tree::{
    CrateTree,
    ROOT_FOLDERS,
    reach_of,
};
/// Import the ordered map type for fixture files.
use std::collections::BTreeMap;
/// Import the path type for the look at this repository's own folders.
use std::path::Path;

/// The fixture crate manifest with the library root.
const FIXTURE_MANIFEST: &str = "[lib]\nname = \"git_policy_cli\"\npath = \"src/lib.rs\"\n";
/// The root-handler module path under the fixture crate's source folder.
const ROOT_MODULE: &str = "removing_a_worktree_clone_and_settling_what_it_leaves/running_the_root_handler_and_the_sweep_it_begins/mod.rs";
/// The parent module path that declares the root-handler module.
const PARENT_MODULE: &str = "removing_a_worktree_clone_and_settling_what_it_leaves/mod.rs";
/// The repository path of the shared fixture file.
const SHARED_PATH: &str = "package/git-policy/cli/src/shared.rs";
/// The repository path of the unreached fixture file.
const UNUSED_PATH: &str = "package/git-policy/cli/src/unused.rs";

/// Build one fixture crate tree from its source files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const treeOf = (files: Record<string, string>): CrateTree => ({ manifest: fixtureManifest, files: new Map(Object.entries(files)) });
/// ```
fn tree_of(entries: &[(&str, &str)]) -> CrateTree {
    // What: `files` holds every fixture source file keyed by its path under `src`.
    // Why:  the crate tree record reads files by that key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = new Map<string, string>();
    // ```
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for (path, text) in entries {
        let _ = files.insert((*path).to_owned(), (*text).to_owned());
    }
    return CrateTree {
        manifest: String::from(FIXTURE_MANIFEST),
        files,
    };
}

/// Build the fixture whose root uses `shared` and leaves `unused` alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exampleTree = (shared: string): CrateTree => treeOf({ ... });
/// ```
fn example_tree(shared_text: &str) -> CrateTree {
    return tree_of(&[
        (
            "lib.rs",
            "pub mod removing_a_worktree_clone_and_settling_what_it_leaves;\npub mod shared;\npub mod unused;\n",
        ),
        (
            PARENT_MODULE,
            "pub mod running_the_root_handler_and_the_sweep_it_begins;\n",
        ),
        (ROOT_MODULE, "use crate::shared::called;\n"),
        ("shared.rs", shared_text),
        ("unused.rs", "pub fn other() {}\n"),
    ]);
}

/// Build the fixture whose root uses an item re-exported by an index file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reexportTree = (inner: string): CrateTree => treeOf({ ... });
/// ```
fn reexport_tree(inner_text: &str) -> CrateTree {
    return tree_of(&[
        (
            "lib.rs",
            "pub mod removing_a_worktree_clone_and_settling_what_it_leaves;\npub mod facade;\n",
        ),
        (
            PARENT_MODULE,
            "pub mod running_the_root_handler_and_the_sweep_it_begins;\n",
        ),
        (ROOT_MODULE, "use crate::facade::Thing;\n"),
        ("facade/mod.rs", "mod inner;\npub use inner::Thing;\n"),
        ("facade/inner.rs", inner_text),
    ]);
}

/// A changed file root's code reaches is in the reach and reported with exit status one.
#[test]
fn a_changed_file_root_reaches_is_found() {
    let tree: CrateTree = example_tree("pub fn called() { 2; }\n");
    let reach = reach_of(&tree).expect("the fixture reach reads");
    assert!(reach.files.contains("shared.rs"), "{:?}", reach.files);
    assert!(!reach.files.contains("unused.rs"), "{:?}", reach.files);
    let answer: RootPartAnswer = RootPartAnswer {
        from: String::from("0.1.0"),
        to: String::from("0.2.0"),
        from_commit: String::from("a"),
        to_commit: String::from("b"),
        reached_changed: vec![String::from(SHARED_PATH)],
        other_package_changes: Vec::new(),
        other_crates: Vec::new(),
        left_out_version_requirements: Vec::new(),
    };
    assert_eq!(exit_status_of(&answer), 1);
    let printed: String = lines_of(&answer).join("\n");
    assert!(printed.contains(SHARED_PATH), "{printed}");
    assert!(
        !printed.contains("no file root's code can reach changed"),
        "{printed}"
    );
}

/// A changed file root's code does not reach is ignored and the answer exits zero.
#[test]
fn a_changed_file_root_does_not_reach_is_ignored() {
    let tree: CrateTree = example_tree("pub fn called() { 1; }\n");
    let reach = reach_of(&tree).expect("the fixture reach reads");
    assert!(!reach.files.contains("unused.rs"), "{:?}", reach.files);
    let answer: RootPartAnswer = RootPartAnswer {
        from: String::from("0.1.0"),
        to: String::from("0.2.0"),
        from_commit: String::from("a"),
        to_commit: String::from("b"),
        reached_changed: Vec::new(),
        other_package_changes: Vec::new(),
        other_crates: Vec::new(),
        left_out_version_requirements: Vec::new(),
    };
    assert_eq!(exit_status_of(&answer), 0);
    let printed: String = lines_of(&answer).join("\n");
    assert!(
        printed.contains("no file root's code can reach changed"),
        "{printed}"
    );
    assert!(!printed.contains(UNUSED_PATH), "{printed}");
}

/// A path through a re-exported index file reaches both the index and the inner file.
#[test]
fn a_re_export_through_an_index_file_is_followed() {
    let tree: CrateTree = reexport_tree("pub struct Thing { pub n: u8 }\n");
    let reach = reach_of(&tree).expect("the fixture reach reads");
    assert!(reach.files.contains("facade/mod.rs"), "{:?}", reach.files);
    assert!(reach.files.contains("facade/inner.rs"), "{:?}", reach.files);
}

/// The printed lines plainly state the other-package and lockfile and compiler limits.
#[test]
fn the_printed_lines_state_what_is_not_checked() {
    let answer: RootPartAnswer = RootPartAnswer {
        from: String::from("0.1.0"),
        to: String::from("0.2.0"),
        from_commit: String::from("a"),
        to_commit: String::from("b"),
        reached_changed: Vec::new(),
        other_package_changes: vec![String::from("package/other/crate/src/lib.rs")],
        other_crates: vec![String::from("monochromatic_starting_and_watching_programs")],
        left_out_version_requirements: vec![String::from("package/other/crate/Cargo.toml: tokio")],
    };
    let printed: String = lines_of(&answer).join("\n");
    assert!(
        printed.contains("monochromatic_starting_and_watching_programs"),
        "{printed}"
    );
    assert!(
        printed.contains("package/other/crate/src/lib.rs"),
        "{printed}"
    );
    assert!(
        printed.contains("not checked whether root's code reaches them"),
        "{printed}"
    );
    assert!(printed.contains("not checked: Cargo.lock"), "{printed}");
    assert!(
        printed.contains("not checked: compiler or toolchain version"),
        "{printed}"
    );
    assert!(
        printed.contains("not checked: version requirements of outside libraries"),
        "{printed}"
    );
    assert!(
        printed.contains("package/other/crate/Cargo.toml: tokio"),
        "{printed}"
    );
}

/// A tree without root's folders is refused instead of answered with no change.
#[test]
fn a_tree_without_roots_code_is_refused() {
    let refusal: String = reach_of(&tree_of(&[
        ("lib.rs", "pub mod shared;\n"),
        ("shared.rs", ""),
    ]))
    .expect_err("nothing says where root's code starts");
    for folder in ROOT_FOLDERS {
        assert!(refusal.contains(folder), "{refusal}");
    }
}

/// Every folder the reach starts in stands in this repository,
/// so a renamed one turns this test red instead of shrinking the answer.
#[test]
fn every_folder_the_reach_starts_in_stands_in_this_repository() {
    let source: &Path = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../cli/src"));
    for folder in ROOT_FOLDERS {
        let index = source.join(folder).join("mod.rs");
        assert!(index.is_file(), "{} is not there", index.display());
    }
}

/// The second root folder starts the reach too,
/// and the entry file is root's code without what it starts for the account.
#[test]
fn the_second_folder_and_the_entry_file_belong_to_root() {
    let mut tree: CrateTree = tree_of(&[
        (
            "lib.rs",
            "pub mod the_parts_that_run_as_root_and_the_scans_they_make;\npub mod shared;\npub mod unused;\n",
        ),
        (
            "main.rs",
            "use git_policy_cli::unused::other;\nfn main() {}\n",
        ),
        (
            "the_parts_that_run_as_root_and_the_scans_they_make/mod.rs",
            "use crate::shared::called;\n",
        ),
        ("shared.rs", "pub fn called() {}\n"),
        ("unused.rs", "pub fn other() {}\n"),
    ]);
    tree.manifest
        .push_str("[[bin]]\nname = \"program\"\npath = \"src/main.rs\"\n");
    let reach = reach_of(&tree).expect("the fixture reach reads");
    assert!(reach.files.contains("shared.rs"), "{:?}", reach.files);
    assert!(reach.files.contains("main.rs"), "{:?}", reach.files);
    assert!(!reach.files.contains("unused.rs"), "{:?}", reach.files);
}

/// The folder of a crate root's code uses is read from the manifest,
/// and a change there asks for a new copy.
#[test]
fn a_package_roots_code_uses_counts_as_changed() {
    let mut tree: CrateTree = tree_of(&[
        (
            "lib.rs",
            "pub mod removing_a_worktree_clone_and_settling_what_it_leaves;\n",
        ),
        (
            PARENT_MODULE,
            "pub mod running_the_root_handler_and_the_sweep_it_begins;\n",
        ),
        (ROOT_MODULE, "use monochromatic_used_by_root::called;\n"),
    ]);
    tree.manifest.push_str(
        "[dependencies]\nmonochromatic-used-by-root = { path = \"../../used/core-rust\", version = \"=0.1.0\" }\nmonochromatic-other = { path = \"../../other/core-rust\", version = \"=0.1.0\" }\n",
    );
    let reach = reach_of(&tree).expect("the fixture reach reads");
    let folders: Vec<&str> = reach
        .other_packages
        .iter()
        .map(|folder| return folder.as_str())
        .collect();
    assert_eq!(folders, ["package/used/core-rust/"]);
    let answer: RootPartAnswer = RootPartAnswer {
        from: String::from("0.1.0"),
        to: String::from("0.2.0"),
        from_commit: String::from("a"),
        to_commit: String::from("b"),
        reached_changed: Vec::new(),
        other_package_changes: vec![String::from("package/used/core-rust/src/lib.rs")],
        other_crates: vec![String::from("monochromatic_used_by_root")],
        left_out_version_requirements: Vec::new(),
    };
    assert_eq!(exit_status_of(&answer), 1);
    let printed: String = lines_of(&answer).join("\n");
    assert!(
        !printed.contains("no file root's code can reach changed"),
        "{printed}"
    );
}
