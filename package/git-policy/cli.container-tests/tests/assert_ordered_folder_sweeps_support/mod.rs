//! What:
//!  Shared helpers for the every-source-folder assertion controls.
//! Why:
//!  The suite replays captured TypeScript command cases through the real Rust binary
//!  with an inert Git stand-in and also reads the live repository placement data.

/// Fixture loading,
/// materialization and overlay helpers.
mod assert_ordered_folder_sweeps_fixture;
/// Tree snapshots and disposable-root normalization.
mod assert_ordered_folder_sweeps_snapshot;
/// Captured case replay and step comparison.
mod assert_ordered_folder_sweeps_replay;

/// Replay one captured case through the real every-source-folder binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCase(caseName);
/// ```
pub fn replay_case(case_name: &str) {
    return assert_ordered_folder_sweeps_replay::replay_case(case_name);
}

/// Check that the two split folders place every file and refuse none from live data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await readPlacement({ crateRoot, sourceFolder, dataPath, decidedPath });
/// expect(answer.placements.length).toBeGreaterThan(0);
/// expect(answer.refused).toEqual([]);
/// ```
pub fn assert_live_split_folders_place_without_refusal() {
    return assert_ordered_folder_sweeps_replay::assert_live_split_folders_place_without_refusal();
}

/// Run the compiled stand-in Git directly from a closed search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = spawnSync('git', ['rev-parse', 'HEAD'], { env });
/// expect(standIn.status).toBe(0);
/// expect(standIn.stdout.trim()).toBe(STAND_IN_HASH);
/// ```
pub fn assert_compiled_stand_in_answers_from_search_path() {
    return assert_ordered_folder_sweeps_replay::assert_compiled_stand_in_answers_from_search_path();
}
