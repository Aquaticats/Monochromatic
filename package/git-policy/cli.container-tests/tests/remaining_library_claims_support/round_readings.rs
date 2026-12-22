//! What:
//!  Replay one captured round reading over a materialized placement tree.
//! Why:
//!  The remaining TypeScript assertions name round outputs that the older Rust
//!  tests never invoked for these trees,
//!  so each case compares the real round result with its captured oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { ten, eleven, thirteen } = await readRounds(root);
//! expect(eleven.reason).toContain(...);
//! ```

/// Import the round ten and round eleven readers.
use git_policy_cli_container_tests::split_file_and_library_readings::{
    round_eleven,
    round_ten,
};
/// Import the shared reading context,
/// round record and source walk.
use git_policy_cli_container_tests::split_placement_inputs::{
    CrateSources,
    ReadingContext,
    RoundReading,
    read_crate_sources,
};
/// Import the round thirteen reader.
use git_policy_cli_container_tests::split_program_dependencies::round_thirteen;
/// Import JSON values for captured case records.
use serde_json::Value;
/// Import filesystem operations.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

use super::fixture_tree::materialize_case;

/// What:
///  The root holding the committed captured round readings.
/// Why:
///  Tests resolve the oracle from the package folder rather than the host
///  checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'fixtures/assert-library-placement-claims');
/// ```
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assert-library-placement-claims");
}

// Read the captured cases file as JSON.
fn load_corpus() -> Value {
    // The captured cases file's absolute path.
    let path: PathBuf = fixture_root().join("cases.json");
    // The captured cases file's whole text.
    let text: String = fs::read_to_string(path.as_path()).expect("captured cases file is readable");
    return serde_json::from_str(text.as_str()).expect("captured cases file is valid JSON");
}

// Run one named round over the materialized tree.
fn reading_of_round(
    round_name: &str,
    case_name: &str,
    root: &Path,
    context: &ReadingContext,
    sources: &CrateSources,
) -> RoundReading {
    return match round_name {
        "roundTen" => match round_ten(root, sources) {
            Ok(reading) => reading,
            Err(error) => panic!("round ten failed for case {case_name}: {error:?}"),
        },
        "roundEleven" => match round_eleven(root, sources) {
            Ok(reading) => reading,
            Err(error) => panic!("round eleven failed for case {case_name}: {error:?}"),
        },
        "roundThirteen" => match round_thirteen(context, None) {
            Ok(reading) => reading,
            Err(error) => panic!("round thirteen failed for case {case_name}: {error:?}"),
        },
        other => panic!("unknown captured round {other} for case {case_name}"),
    };
}

/// What:
///  Run every captured round for one case tree and compare the whole reading.
/// Why:
///  The TypeScript assertions checked done and reason clauses,
///  and the exact captured reading holds both plus the read count and round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkRoundCase(caseName: string): void
/// ```
pub(super) fn check_round_case(case_name: &str) {
    // The disposable tree and its root for this case.
    let (_temporary, root) = materialize_case(case_name);
    // The committed captured round readings.
    let corpus: Value = load_corpus();
    // The rounds captured for this case.
    let rounds = corpus["cases"][case_name]["rounds"]
        .as_object()
        .unwrap_or_else(|| {
            panic!("no captured rounds for case {case_name}");
        });
    assert!(
        !rounds.is_empty(),
        "captured rounds for case {case_name} are not empty"
    );
    // The reading context over the disposable tree root.
    let context: ReadingContext = ReadingContext::new(root.clone());
    // The program crate's sources, read once for every round of the case.
    let sources: CrateSources = read_crate_sources(&context).expect("program sources read");
    for (round_name, expected_value) in rounds {
        // The captured reading parsed into the shared round record.
        let expected: RoundReading =
            serde_json::from_value(expected_value.clone()).expect("captured round reading parses");
        // The reading the ported round returns for this tree.
        let actual: RoundReading = reading_of_round(
            round_name.as_str(),
            case_name,
            root.as_path(),
            &context,
            &sources,
        );
        assert_eq!(actual, expected, "case {case_name} round {round_name}");
    }
}
