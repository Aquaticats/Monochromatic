//! Shared support for the single-file move result suite.
//!
//! Each case replays a captured TypeScript input from
//! `fixtures/assert-single-file-move-results` in a disposable tree,
//! compares its normalized outcome with the committed oracle,
//! and keeps the recorded commit words for the caller's own assertions.

/// Fixture loading,
/// materialization and tree snapshots.
mod fixture_files;
/// Small outcome readers used by the move tests.
mod assertion_helpers;
/// Text normalization and JSON helpers.
mod fixture_values;
/// Disposable tree snapshots and file reads.
mod fixture_snapshot;
/// The in-process Git stand-in that records every argument array.
mod recording_git;
/// Moving one named file or a folder through the Rust composition.
mod move_case_runner;
/// Moved-tree reader case runner.
mod reader_case_runner;
/// Rewrite-text and braced-use case runners.
mod pure_case_runner;
/// Two-step and two-form comparison case runners.
mod multi_case_runner;

/// Replay one captured simple case by its operation name.
pub use case_dispatch::replay_case;
/// Outcome readers for path pairs,
/// widened lines,
/// tree text and commit names.
pub use assertion_helpers::assert_commit_names;
pub use assertion_helpers::moved_pairs;
pub use assertion_helpers::placement_pairs;
pub use assertion_helpers::tree_text;
pub use assertion_helpers::widened_lines;
/// Read one file's text from a replayed tree.
pub use fixture_snapshot::read_tree_file;
/// Replay one captured move case and compare its full report,
/// tree and commit words.
pub use move_case_runner::replay_move_case;
/// Replay the sweep-versus-two-file-move case.
pub use multi_case_runner::replay_sweep_and_two_files;
/// Replay the inner-folder-pass case.
pub use multi_case_runner::replay_inner_folder_pass;

/// Dispatch one captured simple case by its operation name.
mod case_dispatch {
    use super::fixture_files::load_case;
    use super::fixture_files::ReplayedCase;
    use super::move_case_runner::replay_move_case;
    use super::pure_case_runner::replay_braced_uses_case;
    use super::pure_case_runner::replay_rewrite_text_case;
    use super::reader_case_runner::replay_readers_case;

    /// Replay one captured case whose name maps to one operation.
    pub fn replay_case(case_name: &str) -> ReplayedCase {
        // The committed case JSON.
        let case = load_case(case_name);
        // The operation the case names.
        let operation: &str = case
            .get("operation")
            .and_then(serde_json::Value::as_str)
            .expect("case names its operation");
        return match operation {
            "move" => replay_move_case(case_name),
            "readers" => replay_readers_case(case_name),
            "rewriteText" => replay_rewrite_text_case(case_name),
            "bracedUses" => replay_braced_uses_case(case_name),
            other => panic!("unsupported simple case operation {other}"),
        };
    }
}
