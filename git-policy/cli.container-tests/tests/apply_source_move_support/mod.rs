//! What:
//!  Shared replay support for the committed apply-source-move command fixtures.
//! Why:
//!  Each captured case materializes one fixture base in a disposable folder,
//!  runs one command binary with a native stand-in Git and sterile environment,
//!  and compares the normalized outcome.

/// Fixture loading and materialization helpers.
mod apply_source_move_fixture;
/// Captured case execution and comparison.
mod apply_source_move_replay;
/// Tree snapshots and root normalization helpers.
mod apply_source_move_snapshot;

/// Replay one captured apply-source-move command case by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCase('source-folder-dry-run');
/// ```
pub fn replay_case(case_name: &str) {
    return apply_source_move_replay::replay_case(case_name);
}

/// Replay the every-source-file case with the explicit flag removed from its arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCaseWithoutFlag('every-source-file-dry-run', '--every-file');
/// ```
pub fn replay_every_source_file_without_flag(case_name: &str) {
    return apply_source_move_replay::replay_every_source_file_without_flag(case_name);
}
