//! What:
//!  Direct Rust controls for the split lifted path claims public surface.
//! Why:
//!  Exported records,
//!  sentence branches and typed rejections stay checked beside the corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Direct assertions on the exported path claims surface.
//! ```

/// Import the shared source reader.
use git_policy_cli_container_tests::split_placement_inputs::{
    PLACEMENT_DATA,
    ReadingContext,
    read_crate_sources,
};
/// Import this group's public records and operations.
use git_policy_cli_container_tests::split_lifted_path_claims::{
    ExpectedFiles,
    LiftPathClaimsError,
    LiftedLibraryReadingsInput,
    UnplacedFilesSentenceInput,
    lifted_library_readings_of,
    no_expected_files,
    unplaced_files_sentence_of,
};
/// Import the placement data refusal and source read refusal.
use git_policy_cli_container_tests::split_placement_tree::SplitPlacementTreeError;
/// Import the shared error enum.
use git_policy_cli_container_tests::split_placement_inputs::SplitPlacementInputsError;
/// Import owned path type.
use std::path::PathBuf;

use super::fixture_tree::materialize_case;

/// The empty expected-file set has no paths and no missing shelf.
#[test]
fn split_lifted_path_claims_direct_no_expected_files_is_empty() {
    let expected: ExpectedFiles = no_expected_files();
    assert!(expected.paths.is_empty());
    assert_eq!(expected.count, 0);
    assert!(expected.missing_shelves.is_empty());
}

/// An unreadable shelf without a problem names the default detail.
#[test]
fn split_lifted_path_claims_direct_sentence_unreadable_defaults() {
    let expected: ExpectedFiles = ExpectedFiles {
        paths: Vec::new(),
        count: 0,
        missing_shelves: Vec::new(),
    };
    let sentence = unplaced_files_sentence_of(UnplacedFilesSentenceInput {
        library: "a-library",
        expected: &expected,
        paths_no_file_stands_at: &[],
        shelf_readable: false,
        shelf_problem: None,
    });
    assert_eq!(
        sentence,
        Some(
            "the file that names each target folder's shelf could not be read, so no path inside its package is known: no file names it"
                .to_string()
        )
    );
}

/// A standing shelf with every expected path present owes no sentence.
#[test]
fn split_lifted_path_claims_direct_sentence_all_present_is_none() {
    let expected: ExpectedFiles = ExpectedFiles {
        paths: vec![PathBuf::from("a")],
        count: 1,
        missing_shelves: Vec::new(),
    };
    let sentence = unplaced_files_sentence_of(UnplacedFilesSentenceInput {
        library: "a-library",
        expected: &expected,
        paths_no_file_stands_at: &[],
        shelf_readable: true,
        shelf_problem: None,
    });
    assert_eq!(sentence, None);
}

/// A missing placement data file rejects with the path and not-found kind.
#[test]
fn split_lifted_path_claims_direct_missing_placement_data_is_not_found() {
    let (_temporary, root, _case) = materialize_case("readings-reject-missing-placement-data");
    let context = ReadingContext::new(root.clone());
    let sources = read_crate_sources(&context).expect("program sources read");
    let libraries: [String; 1] = ["disposable-test-folders".to_string()];
    let outcome = lifted_library_readings_of(LiftedLibraryReadingsInput {
        root: root.as_path(),
        sources: &sources,
        libraries: libraries.as_slice(),
    });
    let error = match outcome {
        Err(found) => found,
        Ok(readings) => panic!("expected a rejection, read {readings:?}"),
    };
    assert_eq!(error.name(), "Error");
    assert_eq!(error.code(), Some("ENOENT"));
    assert_eq!(error.io_kind(), Some(std::io::ErrorKind::NotFound));
    match error {
        LiftPathClaimsError::PlacementData(SplitPlacementTreeError::Inputs(
            SplitPlacementInputsError::Read {
                path,
                kind,
                ..
            },
        )) => {
            assert_eq!(kind, std::io::ErrorKind::NotFound);
            assert!(path.ends_with(PLACEMENT_DATA));
        }
        other => panic!("expected a missing placement data read refusal, got {other:?}"),
    }
}

/// Malformed placement data rejects as a syntax error without a file code.
#[test]
fn split_lifted_path_claims_direct_invalid_placement_data_is_syntax_error() {
    let (_temporary, root, _case) =
        materialize_case("readings-reject-invalid-placement-data");
    let context = ReadingContext::new(root.clone());
    let sources = read_crate_sources(&context).expect("program sources read");
    let libraries: [String; 1] = ["disposable-test-folders".to_string()];
    let outcome = lifted_library_readings_of(LiftedLibraryReadingsInput {
        root: root.as_path(),
        sources: &sources,
        libraries: libraries.as_slice(),
    });
    let error = match outcome {
        Err(found) => found,
        Ok(readings) => panic!("expected a rejection, read {readings:?}"),
    };
    assert_eq!(error.name(), "SyntaxError");
    assert_eq!(error.code(), None);
}
