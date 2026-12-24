//! What:
//!  Captured-fixture and real-tree controls for scratch ageing and collection.
//! Why:
//!  The helper must age both release spellings past the production grace,
//!  leave unrelated entries untouched and reject non-directory scratch roots.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // leftover.unit.test.ts scratch age and rejection cases
//! ```

use crate::concurrent_leftovers_fixture::{
    error_mentions_code,
    leftover_fixture,
    scratch_directory,
};
use crate::concurrent_leftovers_scratch_age::{
    SCRATCH_TREE_ABANDONED_AFTER_MS,
    age_abandoned_scratch_trees,
    age_abandoned_scratch_trees_at,
    wait_for_scratch_trees_collected_with,
};
use std::fs;
use std::fs::FileTimes;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///  Convert milliseconds since the Unix epoch into a system time.
/// Why:
///  Captured timestamps are recorded as integer milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Date(milliseconds)
/// ```
fn time_at_milliseconds(milliseconds: u64) -> SystemTime {
    // What: Add the millisecond duration to the Unix epoch.
    // Why: SystemTime arithmetic is used by the ageing boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Date(milliseconds);
    // ```
    return UNIX_EPOCH + Duration::from_millis(milliseconds);
}

/// What:
///  Read a path's modification time in milliseconds since the Unix epoch.
/// Why:
///  Captured mtime offsets and preserved times are exact millisecond values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.round((await lstat(path)).mtimeMs)
/// ```
fn modification_milliseconds(path: &Path) -> u64 {
    // What: Read metadata without following a symbolic link.
    // Why: The captured entries are directories and regular files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const info = await lstat(path);
    // ```
    let metadata = fs::symlink_metadata(path).expect("the fixture path has metadata");
    // What: Read the modification time relative to the Unix epoch.
    // Why: The capture records epoch milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // info.mtimeMs
    // ```
    let modified: SystemTime = metadata
        .modified()
        .expect("the path has a modification time");
    let elapsed = modified
        .duration_since(UNIX_EPOCH)
        .expect("the fixture time is after the Unix epoch");
    // What: Convert the duration to whole milliseconds.
    // Why: A millisecond-sized value fits u64.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Math.round(elapsedMs)
    // ```
    return u64::try_from(elapsed.as_millis()).expect("the fixture time fits u64 milliseconds");
}

/// What:
///  Set one file's access and modification time to a fixed instant.
/// Why:
///  The capture preserves unrelated entries at a known timestamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await utimes(path, keptTime, keptTime);
/// ```
fn set_file_time(
    path: &Path,
    milliseconds: u64,
) {
    // What: Open the file without changing its contents.
    // Why: `set_times` works from an open descriptor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = await open(path);
    // ```
    let file = fs::File::open(path).expect("the fixture entry opens for timestamping");
    // What: Build the exact access and modification times.
    // Why: Both are set to the same captured value as the TypeScript call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const time = new Date(milliseconds);
    // ```
    let time: SystemTime = time_at_milliseconds(milliseconds);
    let times: FileTimes = FileTimes::new().set_accessed(time).set_modified(time);
    // What: Apply the times to the open entry.
    // Why: The preserved file must keep its captured timestamp after ageing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await file.utimes(time, time);
    // ```
    file.set_times(times)
        .expect("the fixed timestamp is applied");
}

/// What:
///  Make the current and earlier scratch roots with one tree each.
/// Why:
///  Ageing must visit both folder names the reference knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(join(commonDir, 'monochromatic-git-policy-cli-scratch', currentName), { recursive: true });
/// await mkdir(join(commonDir, 'cli-git-scratch', earlierName), { recursive: true });
/// ```
fn make_scratch_trees(common_dir: &Path) -> (PathBuf, PathBuf) {
    // What: Build the current and earlier scratch directory paths.
    // Why: The helper joins fixed folder names below the common directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const currentRoot = join(commonDir, 'monochromatic-git-policy-cli-scratch');
    // const earlierRoot = join(commonDir, 'cli-git-scratch');
    // ```
    let current_root: PathBuf = common_dir.join("monochromatic-git-policy-cli-scratch");
    let earlier_root: PathBuf = common_dir.join("cli-git-scratch");
    // What: Choose captured tree names for both releases.
    // Why: The names match the fixture's remaining-tree expectations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const currentTree = join(currentRoot, 'monochromatic-git-policy-cli-service-0a1b-0');
    // const earlierTree = join(earlierRoot, 'cli-git-service-0c2d-0');
    // ```
    let current_tree: PathBuf = current_root.join("monochromatic-git-policy-cli-service-0a1b-0");
    let earlier_tree: PathBuf = earlier_root.join("cli-git-service-0c2d-0");
    fs::create_dir_all(current_tree.as_path()).expect("the current scratch tree is created");
    fs::create_dir_all(earlier_tree.as_path()).expect("the earlier scratch tree is created");
    // What: Return the two disposable tree paths.
    // Why: The test inspects and later removes them by path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [currentTree, earlierTree];
    // ```
    return (current_tree, earlier_tree);
}

/// What:
///  Compare the captured abandonment age with the Rust constant.
/// Why:
///  The fixture's TypeScript value must equal the module's production mirror.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(SCRATCH_TREE_ABANDONED_AFTER_MS).toBe(captured);
/// ```
#[test]
fn scratch_age_constant_matches_capture() {
    let fixture = leftover_fixture();
    // What: Check both captured constant locations.
    // Why: One copy lives in the top constants and one in the scratch-age case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(fixture.constants.SCRATCH_TREE_ABANDONED_AFTER_MS).toBe(SCRATCH_TREE_ABANDONED_AFTER_MS);
    // ```
    assert_eq!(
        fixture.constants.scratch_tree_abandoned_after_milliseconds,
        SCRATCH_TREE_ABANDONED_AFTER_MS
    );
    assert_eq!(
        fixture
            .scratch_age
            .scratch_tree_abandoned_after_milliseconds,
        SCRATCH_TREE_ABANDONED_AFTER_MS
    );
    // What: Check the captured age and its extra minute.
    // Why: Both determine the exact timestamp the helper writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(fixture.scratchAge.agedTreeAgeMilliseconds).toBe(7_260_000);
    // ```
    assert_eq!(
        fixture.scratch_age.aged_tree_age_milliseconds,
        SCRATCH_TREE_ABANDONED_AFTER_MS + 60_000
    );
    assert_eq!(
        fixture
            .scratch_age
            .aged_tree_age_beyond_abandonment_milliseconds,
        60_000
    );
}

/// What:
///  Age a real disposable tree at the captured fixed clock and compare the timestamps.
/// Why:
///  The fixture pins exact aged times,
///  preserved unrelated entries and collection results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ageAbandonedScratchTrees({ commonDir });
/// ```
#[tokio::test]
async fn fixed_clock_ageing_and_collection_match_capture() {
    let fixture = leftover_fixture();
    let scratch = fixture.scratch_age;
    // What: Create a disposable common directory and both scratch roots.
    // Why: The helper reads real directories and modifies real timestamps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commonDir = join(root.path, '.git');
    // ```
    let root = scratch_directory("concurrent-leftovers-scratch-age-");
    let common_dir: PathBuf = root.path().join(".git");
    let (current_tree, earlier_tree) = make_scratch_trees(common_dir.as_path());
    // What: Create one unrelated and one non-directory prefixed entry.
    // Why: Ageing must leave both untouched while it dates only directory trees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(other, 'keep');
    // await writeFile(serviceFile, 'keep');
    // ```
    let current_root: PathBuf = common_dir.join("monochromatic-git-policy-cli-scratch");
    let unrelated: PathBuf = current_root.join("other-entry");
    let service_file: PathBuf = current_root.join("monochromatic-git-policy-cli-service-file");
    fs::write(unrelated.as_path(), "keep").expect("the unrelated entry is written");
    fs::write(service_file.as_path(), "keep").expect("the prefixed file is written");
    set_file_time(unrelated.as_path(), scratch.kept_time_milliseconds);
    set_file_time(service_file.as_path(), scratch.kept_time_milliseconds);
    // What: Age the trees relative to the captured fixed clock.
    // Why: Injected clocks keep the captured mtime exact across runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Date.now = () => fixedNowMilliseconds;
    // await ageAbandonedScratchTrees({ commonDir });
    // ```
    age_abandoned_scratch_trees_at(
        common_dir.as_path(),
        time_at_milliseconds(scratch.fixed_now_milliseconds),
    )
    .await
    .expect("ageing the disposable trees succeeds");
    // What: Compare both aged tree mtimes with the captured offsets.
    // Why: A tree must be dated exactly the captured age before the fixed clock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(currentStat.mtimeMs - fixedNow).toBe(-7_260_000);
    // ```
    let fixed_as_i64 =
        i64::try_from(scratch.fixed_now_milliseconds).expect("the captured clock fits i64");
    let expected_age = u64::try_from(fixed_as_i64 + scratch.current_tree_mtime_offset_milliseconds)
        .expect("the expected current tree time is non-negative");
    assert_eq!(
        modification_milliseconds(current_tree.as_path()),
        expected_age
    );
    let expected_earlier =
        u64::try_from(fixed_as_i64 + scratch.earlier_tree_mtime_offset_milliseconds)
            .expect("the expected earlier tree time is non-negative");
    assert_eq!(
        modification_milliseconds(earlier_tree.as_path()),
        expected_earlier
    );
    assert_eq!(
        scratch.fixed_now_milliseconds - modification_milliseconds(current_tree.as_path()),
        scratch.aged_tree_age_milliseconds
    );
    // What: Compare the unrelated and prefixed file mtimes.
    // Why: Neither a non-tree name nor a regular file may be aged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect((await stat(other)).mtimeMs).toBe(keptTime.getTime());
    // ```
    assert_eq!(
        modification_milliseconds(unrelated.as_path()),
        scratch.unrelated_entry_mtime_milliseconds
    );
    assert_eq!(
        modification_milliseconds(service_file.as_path()),
        scratch.service_file_mtime_milliseconds
    );
    // What: Remove the prefixed file while both trees remain.
    // Why: The captured collection wait observes only the two tree names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rm(serviceFile);
    // ```
    fs::remove_file(service_file.as_path()).expect("the prefixed file is removed");
    // What: Wait with an immediate deadline while the trees remain.
    // Why: The wait must return the surviving names in the captured order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remaining = await waitForScratchTreesCollected({ commonDir });
    // ```
    let remaining: Vec<String> =
        wait_for_scratch_trees_collected_with(common_dir.as_path(), Duration::ZERO, Duration::ZERO)
            .await
            .expect("the collection wait reports remaining trees");
    assert_eq!(remaining, scratch.remaining_trees.names);
    // What: Remove both scratch trees and wait twice.
    // Why: The captured test checks the wait returns an empty list after removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await rm(currentTree, { recursive: true });
    // await rm(earlierTree, { recursive: true });
    // expect(await waitForScratchTreesCollected({ commonDir })).toEqual([]);
    // ```
    fs::remove_dir_all(current_tree.as_path()).expect("the current tree is removed");
    fs::remove_dir_all(earlier_tree.as_path()).expect("the earlier tree is removed");
    let collected: Vec<String> =
        wait_for_scratch_trees_collected_with(common_dir.as_path(), Duration::ZERO, Duration::ZERO)
            .await
            .expect("the collection wait succeeds after removal");
    assert_eq!(collected, scratch.collected_after_removal);
    let collected_again: Vec<String> =
        wait_for_scratch_trees_collected_with(common_dir.as_path(), Duration::ZERO, Duration::ZERO)
            .await
            .expect("the second collection wait succeeds");
    assert_eq!(collected_again, scratch.collected_after_removal_second);
    // What: Age and wait on a common directory with no scratch folders.
    // Why: Missing roots must succeed and return no trees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await ageAbandonedScratchTrees({ commonDir: missingCommon });
    // ```
    let missing_common: PathBuf = root.path().join("missing").join(".git");
    fs::create_dir_all(missing_common.as_path()).expect("the empty common directory is made");
    age_abandoned_scratch_trees_at(
        missing_common.as_path(),
        time_at_milliseconds(scratch.fixed_now_milliseconds),
    )
    .await
    .expect("missing scratch roots age without error");
    assert!(!scratch.age_missing_roots.rejected);
    let missing_collected: Vec<String> = wait_for_scratch_trees_collected_with(
        missing_common.as_path(),
        Duration::ZERO,
        Duration::ZERO,
    )
    .await
    .expect("missing scratch roots collect to an empty list");
    assert_eq!(missing_collected, scratch.collected_from_missing);
}

/// What:
///  Age a fresh tree with the production clock and check it crosses the grace age.
/// Why:
///  The scenario helper uses the real current time rather than an injected reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await ageAbandonedScratchTrees({ commonDir });
/// ```
#[tokio::test]
async fn production_clock_ageing_dates_trees_past_the_grace_age() {
    let fixture = leftover_fixture();
    let scratch = fixture.scratch_age;
    // What: Create one disposable tree and one unrelated entry.
    // Why: Only the tree should be aged by the production-clock helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commonDir = join(root.path, '.git');
    // ```
    let root = scratch_directory("concurrent-leftovers-scratch-live-");
    let common_dir: PathBuf = root.path().join(".git");
    let (current_tree, _earlier_tree) = make_scratch_trees(common_dir.as_path());
    // What: Write an unrelated entry with a fixed old timestamp.
    // Why: The production clock must not touch entries outside the tree names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(other, 'keep');
    // await utimes(other, keptTime, keptTime);
    // ```
    let unrelated: PathBuf = common_dir
        .join("monochromatic-git-policy-cli-scratch")
        .join("other-entry");
    fs::write(unrelated.as_path(), "keep").expect("the unrelated entry is written");
    set_file_time(unrelated.as_path(), scratch.kept_time_milliseconds);
    // What: Age using the production current clock.
    // Why: The exported helper has no clock parameter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await ageAbandonedScratchTrees({ commonDir });
    // ```
    age_abandoned_scratch_trees(common_dir.as_path())
        .await
        .expect("production-clock ageing succeeds");
    // What: Check the aged tree is no newer than the grace cutoff.
    // Why: A surviving tree after a kill must be old enough for the sweep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(treeTimes.every((time) => time <= Date.now() - SCRATCH_TREE_ABANDONED_AFTER_MS)).toBe(true);
    // ```
    let cutoff: SystemTime =
        SystemTime::now() - Duration::from_millis(SCRATCH_TREE_ABANDONED_AFTER_MS);
    let tree_modified: SystemTime = fs::symlink_metadata(current_tree.as_path())
        .expect("the current tree has metadata")
        .modified()
        .expect("the current tree has a modification time");
    assert!(tree_modified <= cutoff);
    assert_eq!(
        modification_milliseconds(unrelated.as_path()),
        scratch.kept_time_milliseconds
    );
}

/// What:
///  Compare non-directory scratch root rejections with the captured error codes.
/// Why:
///  Both ageing and collection wait must reject a root that is a regular file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(ageAbandonedScratchTrees({ commonDir })).rejects.toThrow();
/// ```
#[tokio::test]
async fn non_directory_scratch_roots_are_rejected() {
    let fixture = leftover_fixture();
    // What: Create the rejected common directory with a file as the current scratch root.
    // Why: Reading that root must fail with ENOTDIR in both helpers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(commonDir, { recursive: true });
    // await writeFile(join(commonDir, 'monochromatic-git-policy-cli-scratch'), 'not a directory');
    // ```
    let root = scratch_directory("concurrent-leftovers-scratch-rejected-");
    let common_dir: PathBuf = root.path().join(".git");
    fs::create_dir_all(common_dir.as_path()).expect("the rejected common directory is made");
    fs::write(
        common_dir
            .join("monochromatic-git-policy-cli-scratch")
            .as_path(),
        "not a directory",
    )
    .expect("the non-directory scratch root is written");
    // What: Find the captured rejection rows by operation.
    // Why: The fixture records only the normalized error code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ageRow = rejections.find((row) => row.name.includes('age'));
    // ```
    let age_row = fixture
        .scratch_age
        .rejections
        .iter()
        .find(|row| {
            return row.name.contains("age");
        })
        .expect("the fixture records the age rejection");
    assert!(age_row.rejected);
    assert_eq!(age_row.error_name.as_deref(), Some("Error"));
    // What: Age the rejected root and expect a boundary error.
    // Why: A non-directory root must not be treated as an empty directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await ageAbandonedScratchTrees({ commonDir });
    // ```
    let age_error: String = age_abandoned_scratch_trees_at(
        common_dir.as_path(),
        time_at_milliseconds(fixture.scratch_age.fixed_now_milliseconds),
    )
    .await
    .expect_err("the non-directory scratch root is rejected by ageing");
    let age_code: &str = age_row
        .error_code
        .as_deref()
        .expect("the capture records the error code");
    assert!(
        error_mentions_code(age_error.as_str(), age_code),
        "{age_error}"
    );
    // What: Find the captured collection-wait rejection row.
    // Why: Both helpers must reject the same non-directory root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waitRow = rejections.find((row) => row.name.includes('wait'));
    // ```
    let wait_row = fixture
        .scratch_age
        .rejections
        .iter()
        .find(|row| {
            return row.name.contains("wait");
        })
        .expect("the fixture records the wait rejection");
    assert!(wait_row.rejected);
    // What: Wait on the rejected root and expect a boundary error.
    // Why: The wait must not report a false empty collection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await waitForScratchTreesCollected({ commonDir });
    // ```
    let wait_error: String =
        wait_for_scratch_trees_collected_with(common_dir.as_path(), Duration::ZERO, Duration::ZERO)
            .await
            .expect_err("the non-directory scratch root is rejected by the wait");
    let wait_code: &str = wait_row
        .error_code
        .as_deref()
        .expect("the capture records the error code");
    assert!(
        error_mentions_code(wait_error.as_str(), wait_code),
        "{wait_error}"
    );
}
