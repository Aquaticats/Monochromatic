//! What:
//!  How a scratch entry is removed within its ceiling.
//! Why:
//!  A removal that waits for a stalled device is what the commit latency record measured,
//!  and one that removes a name it did not make,
//!  or a tree a live command still owns,
//!  would destroy work.
//! Each control runs its body in a child process of its own:
//!  the count of removals in flight and the record of those that did not finish belong to the whole process,
//!  and a removal that outlasts its ceiling keeps working on its own thread after its caller is told
//!  (`testing/process_wide_state_child_test_support.rs`,
//!  issue 6487).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(removeWithin(tree, 1)).toBe('unfinished');
//! ```

/// The rules under control.
use super::{
    Removal,
    SCRATCH_REMOVAL_CEILING,
    remove_within,
    unfinished_removals,
};
/// The record's count of removals that did not finish.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::time_spent_outside_the_phases::outside_the_phases;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
/// Holding the process's places for blocking work to one,
/// so a stalled removal has nowhere to go.
/// The setter refuses outside the child this control runs its body in,
/// because the bound belongs to the whole process.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::hold_the_blocking_jobs_to;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// A removal of an entry that is already gone is finished,
/// a removal that is refused says so,
/// and a removal that cannot finish within its ceiling is counted as unfinished.
#[test]
fn a_removal_says_what_became_of_it() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_removal_says_what_became_of_it",
        || {
            let root: PathBuf = fixture("scratch-removal-outcomes");
            std::fs::create_dir_all(root.as_path()).expect("fixture");
            assert!(
                remove_within(root.join("absent").as_path(), SCRATCH_REMOVAL_CEILING).finished(),
                "an entry that is gone is removed"
            );

            let sealed: PathBuf = root.join("sealed");
            let inside: PathBuf = sealed.join("tree");
            std::fs::create_dir_all(&inside).expect("tree");
            std::fs::write(inside.join("file"), b"x").expect("a file in the tree");
            std::fs::set_permissions(sealed.as_path(), std::fs::Permissions::from_mode(0o500))
                .expect("seal");
            let refused: Removal = remove_within(inside.as_path(), SCRATCH_REMOVAL_CEILING);
            std::fs::set_permissions(sealed.as_path(), std::fs::Permissions::from_mode(0o700))
                .expect("unseal");
            assert!(
                matches!(&refused, Removal::Failed(_)),
                "a refusal is named: {refused:?}"
            );
            assert!(
                inside.exists(),
                "a refused removal leaves the tree for the next sweep"
            );

            // A tree of many entries removed within a microsecond cannot finish, and the record counts it.
            let many: PathBuf = root.join("many");
            std::fs::create_dir_all(&many).expect("tree");
            for at in 0..500 {
                std::fs::write(many.join(format!("entry-{at}")), b"x").expect("an entry");
            }
            let before: u64 = outside_the_phases().removals_that_did_not_finish;
            let late: Removal = remove_within(many.as_path(), Duration::from_micros(1));
            assert!(
                matches!(&late, Removal::Unfinished),
                "a removal that outlasts its ceiling says so: {late:?}"
            );
            assert_eq!(
                outside_the_phases().removals_that_did_not_finish,
                before + 1,
                "the record counts it"
            );
            remove(root.as_path());
        },
    );
}

/// A tree of `entries` files,
/// whose removal takes longer than a microsecond ceiling.
fn a_tree_of(
    root: &Path,
    name: &str,
    entries: usize,
) -> PathBuf {
    let tree: PathBuf = root.join(name);
    std::fs::create_dir_all(&tree).expect("tree");
    for at in 0..entries {
        std::fs::write(tree.join(format!("entry-{at}")), b"x").expect("an entry");
    }
    return tree;
}

/// How many removals one control makes before it has met the state it watches for,
/// so a place that comes back late is met rather than hoped for.
/// Why:
///  A place stayed held after its removal answered finished in about one removal in a hundred
///  (208 of 20,000 removals of one small file each,
///  measured in the gate's image on 2026-11-11),
///  so a thousand removals meet that state about ten times
///  and the loop still costs a fraction of a second.
const REMOVALS_A_PLACE_MUST_COME_BACK_BEFORE: usize = 1000;

/// What:
///  A removal that answers `Finished` has already given its place back.
/// Why:
///  A sweep that follows one whose removals were just reported finds the places those removals took;
///  a place still held there is a sweep that starts nothing and answers 0
///  where the entries it had just made stale were 2,
///  which is how the gate of 2026-11-10 failed
///  (`doc/planning/cli-git-scratch-locations.md`,
///  "Why a sweep answered nothing for two stale entries").
///  The answer states the promise:
///  a caller told a removal finished may start the next sweep without waiting for anything.
///  `a_removal_reported_failed_has_given_its_place_back` states the same of a refused removal.
#[test]
fn a_removal_reported_finished_has_given_its_place_back() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_removal_reported_finished_has_given_its_place_back",
        || {
            let root: PathBuf = fixture("scratch-removal-place-back");
            std::fs::create_dir_all(root.as_path()).expect("fixture");
            let held_before: usize = unfinished_removals();
            for at in 0..REMOVALS_A_PLACE_MUST_COME_BACK_BEFORE {
                let entry: PathBuf = root.join(format!("entry-{at}"));
                std::fs::write(&entry, b"x").expect("an entry");
                let removal: Removal = remove_within(entry.as_path(), SCRATCH_REMOVAL_CEILING);
                assert!(
                    removal.finished(),
                    "a removal of one small file finished: {removal:?}"
                );
                assert_eq!(
                    unfinished_removals(),
                    held_before,
                    "the place of the removal reported finished at round {at} is back before its caller is told"
                );
            }
            remove(root.as_path());
        },
    );
}

/// What:
///  A removal that answers `Failed` has already given its place back.
/// Why:
///  The place comes back when the removal's own work ends,
///  and a refusal ends that work as surely as a removal does;
///  a caller told a removal was refused may start the next sweep without waiting for anything,
///  exactly as a caller told one finished may
///  (`a_removal_reported_finished_has_given_its_place_back`).
#[test]
fn a_removal_reported_failed_has_given_its_place_back() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_removal_reported_failed_has_given_its_place_back",
        || {
            let root: PathBuf = fixture("scratch-removal-refused-place-back");
            std::fs::create_dir_all(root.as_path()).expect("fixture");
            // A tree whose parent is sealed, so every removal of the tree is refused and the tree stays for the next attempt.
            let sealed: PathBuf = root.join("sealed");
            let inside: PathBuf = sealed.join("tree");
            std::fs::create_dir_all(&inside).expect("tree");
            std::fs::write(inside.join("file"), b"x").expect("a file in the tree");
            std::fs::set_permissions(sealed.as_path(), std::fs::Permissions::from_mode(0o500))
                .expect("seal");
            let held_before: usize = unfinished_removals();
            let mut refusals: usize = 0;
            let mut held_late: Option<usize> = None;
            for attempt in 0..REMOVALS_A_PLACE_MUST_COME_BACK_BEFORE {
                let refused: Removal = remove_within(inside.as_path(), SCRATCH_REMOVAL_CEILING);
                let held_after: usize = unfinished_removals();
                if matches!(&refused, Removal::Failed(_)) {
                    refusals += 1;
                }
                if held_after != held_before && held_late.is_none() {
                    held_late = Some(attempt);
                }
            }
            std::fs::set_permissions(sealed.as_path(), std::fs::Permissions::from_mode(0o700))
                .expect("unseal");
            assert_eq!(
                refusals, REMOVALS_A_PLACE_MUST_COME_BACK_BEFORE,
                "every removal of a sealed tree is refused and says so"
            );
            assert!(
                held_late.is_none(),
                "the place of the removal reported failed at round {held_late:?} is back before its caller is told"
            );
            remove(root.as_path());
        },
    );
}

/// A removal that outlasts its ceiling keeps its thread,
/// so the number of places those threads may take is bounded:
///  a removal that finds every place held takes none,
///  returns at once and leaves its entry to a later sweep,
///  and a place comes back when the thread that took it ends.
#[test]
fn removals_that_outlast_their_ceiling_hold_a_bounded_number_of_places() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "removals_that_outlast_their_ceiling_hold_a_bounded_number_of_places",
        || {
            // One place, set before any blocking job of this process could have made the budget without the cap.
            hold_the_blocking_jobs_to(1);
            let root: PathBuf = fixture("scratch-removal-places");
            let first: PathBuf = a_tree_of(root.as_path(), "first", 500);
            let second: PathBuf = a_tree_of(root.as_path(), "second", 500);
            let began: Instant = Instant::now();
            let late: Removal = remove_within(first.as_path(), Duration::from_micros(1));
            assert!(
                matches!(&late, Removal::Unfinished),
                "a removal that outlasts its ceiling says so: {late:?}"
            );
            assert!(
                unfinished_removals() >= 1,
                "the stalled removal holds a place"
            );
            let refused: Removal = remove_within(second.as_path(), SCRATCH_REMOVAL_CEILING);
            assert!(
                matches!(&refused, Removal::Unfinished),
                "a removal that finds every place held says so: {refused:?}"
            );
            assert!(
                second.exists(),
                "an entry no place was free for is left to a later sweep"
            );
            assert!(
                began.elapsed() < SCRATCH_REMOVAL_CEILING,
                "a removal with no place does not wait for one"
            );
            // The place comes back with the thread that took it.
            let waited: Instant = Instant::now();
            while unfinished_removals() > 0 {
                assert!(
                    waited.elapsed() < Duration::from_secs(30),
                    "the stalled removal never gave its place back"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            let again: Removal = remove_within(second.as_path(), SCRATCH_REMOVAL_CEILING);
            assert!(
                again.finished(),
                "the place came back with the thread: {again:?}"
            );
            assert!(!second.exists(), "the entry goes once a place is free");
            remove(root.as_path());
        },
    );
}
