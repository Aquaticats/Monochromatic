//! What:
//!  Direct Rust controls for the split file and library readings public
//!  surface.
//! Why:
//!  The corpus reaches the round functions and the package list helpers,
//!  and these controls bind the facade's reused path helpers and the shared
//!  missing-list clause to their public typed records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { libraryManifestOf, namedInTree } from './the-crate-split-rounds-left-library-and-folder-readings.ts';
//! ```

/// Import the facade's public helpers and records.
use git_policy_cli_container_tests::split_file_and_library_readings::{
    PackageListReading,
    SplitFileAndLibraryReadingsError,
    entries_of_the_lists,
    file_rule_list_of,
    folder_rule_list_of,
    library_manifest_of,
    lists_that_are_missing,
    lists_that_stand,
    missing_lists_said,
    named_in_tree,
};
/// Import the lifted crate names refusal for a direct error arm check.
use git_policy_cli_container_tests::split_lifted_crate_names_error::LiftedCrateNamesError;
/// Import the standing package record.
use git_policy_cli_container_tests::split_lifted_crate_names_standing_packages::StandingLiftedPackage;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The facade re-exports the existing manifest path and tree name helpers.
/// Why:
///  The follow-up binding needs both names on this group's public surface.
#[test]
fn split_file_and_library_readings_facade_reexports_manifest_and_tree_name_helpers() {
    // The manifest path computed through the facade.
    let manifest: PathBuf = library_manifest_of(Path::new("/repo"), "a-library");
    assert_eq!(
        manifest,
        PathBuf::from("/repo/package/a-library/core-rust/Cargo.toml")
    );
    // The tree-relative name computed through the facade.
    let named: String =
        named_in_tree(Path::new("/repo"), Path::new("/repo/package/a.rs"));
    assert_eq!(named, "package/a.rs");
}

/// What:
///  The package list helpers split standing and missing lists and join their
///  entries and missing clauses in record order.
/// Why:
///  Rounds three and nine both print these clauses.
#[test]
fn split_file_and_library_readings_package_list_helpers_keep_record_order() {
    // One standing package with its two list paths.
    let package = StandingLiftedPackage {
        library: "a-library".to_string(),
        file_rule_allow_list: PathBuf::from("/repo/file-rule.txt"),
        folder_rule_allow_list: PathBuf::from("/repo/folder-rule.txt"),
    };
    assert_eq!(
        file_rule_list_of(&package),
        PathBuf::from("/repo/file-rule.txt")
    );
    assert_eq!(
        folder_rule_list_of(&package),
        PathBuf::from("/repo/folder-rule.txt")
    );
    // Two list readings, one standing and one missing.
    let lists: Vec<PackageListReading> = vec![
        PackageListReading {
            library: "first".to_string(),
            list: "package/first/file-rule.txt".to_string(),
            entries: Some(vec![
                "file-uses a".to_string(),
                "index-item b".to_string(),
            ]),
        },
        PackageListReading {
            library: "second".to_string(),
            list: "package/second/file-rule.txt".to_string(),
            entries: None,
        },
    ];
    // The standing lists, borrowed from the record list.
    let standing = lists_that_stand(lists.as_slice());
    // The missing lists, borrowed from the record list.
    let missing = lists_that_are_missing(lists.as_slice());
    assert_eq!(standing.len(), 1);
    assert_eq!(missing.len(), 1);
    // The entries of the standing list.
    let entries = entries_of_the_lists(standing.as_slice());
    assert_eq!(entries.len(), 2);
    // The missing-list clause for the package without its list.
    let said: String = missing_lists_said(missing.as_slice(), "file-rule allow list");
    assert_eq!(
        said,
        "no file-rule allow list stands for second at package/second/file-rule.txt"
    );
}

/// What:
///  The round refusal wraps a lifted crate names refusal with its class name
///  and sentence.
/// Why:
///  The standing-package reader's arm stays reachable through this group's
///  public error type.
#[test]
fn split_file_and_library_readings_error_wraps_lifted_crate_names_refusal() {
    // The wrapped plain refusal.
    let error = SplitFileAndLibraryReadingsError::from(LiftedCrateNamesError::new(
        "a manifest could not be read",
    ));
    assert_eq!(error.name(), "Error");
    assert_eq!(error.message(), "a manifest could not be read");
    assert_eq!(error.code(), None);
    assert_eq!(error.path(), None);
    assert_eq!(error.owned_path(), None);
    assert_eq!(error.io_kind(), None);
    assert_eq!(error.to_string(), "a manifest could not be read");
}
