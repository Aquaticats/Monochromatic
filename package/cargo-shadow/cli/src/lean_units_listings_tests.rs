//! The controls of the remembered tree walks:
//! a key taken before the walk makes a change during it visible,
//! and a removed tree leaves the record after the next complete pass.

use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

use crate::failpoints::directory_listing::arm_listing_that_fails_at;
use crate::lean_build_trees::profile_dirs_of_keyed;
use crate::lean_clock::Judgement;
use crate::lean_identity::Deadline;
use crate::lean_policy::GRACE_SECONDS;
use crate::lean_run::unit_profile_listing::unit_profiles_with_memory;
use crate::lean_run_steps::{
    UnitsTriggers,
    sweep_and_cap_with,
};
use crate::lean_test_support::{
    HOUR,
    NOW,
    a_deadline_that_does_not_pass,
    add_old_unit,
    make_profile,
    make_tree,
    real_environment,
};
use crate::lean_units_listings::{
    LISTINGS_FILE_NAME,
    ListingsMemory,
    TARGET_RETRY_SECONDS,
    listing_still_holds,
    read_listings,
    remember_listing,
    save_listings,
};
use crate::test_scratch::scratch;

const OLD_COMPILER: u64 = 111;
const NEW_COMPILER: u64 = 222;

fn at(now: i64) {
    crate::lean_clock::install(Some(Judgement {
        now,
        skew: 0,
        keeps_everything: false,
        lines: Vec::new(),
    }));
}

fn target_world(root: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let checkout: PathBuf = root.join("checkout");
    let target: PathBuf = checkout
        .join("package")
        .join("category")
        .join("name")
        .join("target");
    let profile: PathBuf = make_profile(&target, "debug");
    for index in 0..12 {
        let folder: PathBuf = target.join(format!("beside{index:02}"));
        fs::create_dir_all(folder.join("nested")).expect("beside folder");
        fs::write(folder.join("entry"), b"x").expect("beside entry");
    }
    let extra: PathBuf = target.join("extra");
    fs::create_dir_all(extra.join("nested")).expect("extra nested folder");
    fs::write(extra.join("boom"), b"x").expect("armed entry");
    return (checkout, target, profile);
}

#[test]
fn a_change_between_a_walk_and_its_remembering_is_seen_next_pass() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/0123456789abcdef", None);
    let deadline: Deadline = a_deadline_that_does_not_pass();
    let (profiles, visited) =
        profile_dirs_of_keyed(&tree, &deadline).expect("the fixture tree walks");
    make_profile(&tree, "release");
    let mut memory: ListingsMemory = ListingsMemory::default();
    remember_listing(&mut memory, &tree, profiles, visited);
    assert!(
        listing_still_holds(&memory, &tree).is_none(),
        "a change between the walk and the end of the walk was remembered as unchanged"
    );
}

#[test]
fn a_removed_tree_leaves_the_listings_record_after_the_next_pass() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/0123456789abcdef", None);
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let deadline: Deadline = a_deadline_that_does_not_pass();
    let mut memory: ListingsMemory = ListingsMemory::default();
    unit_profiles_with_memory(Some(&base), &[], &deadline, &mut memory)
        .expect("the listing completes");
    save_listings(&state, &memory).expect("save the listings");
    let saved: String =
        fs::read_to_string(state.join(LISTINGS_FILE_NAME)).expect("the listings file");
    assert!(
        saved.contains(&tree.display().to_string()),
        "the first listing did not remember the tree"
    );
    fs::remove_dir_all(&tree).expect("remove the tree");
    let second: crate::lean_run::unit_profile_listing::ProfileListing =
        unit_profiles_with_memory(Some(&base), &[], &deadline, &mut memory)
            .expect("the second listing completes");
    assert!(
        second.profiles.is_empty(),
        "the removed tree left a profile"
    );
    save_listings(&state, &memory).expect("save the pruned listings");
    let (reread, notes) = read_listings(&state);
    assert!(notes.is_empty(), "{notes:?}");
    assert!(
        reread.listings.is_empty(),
        "a removed tree stayed in the listings record: {:?}",
        reread.listings.keys().collect::<Vec<&PathBuf>>()
    );
}

#[test]
fn the_listings_text_for_a_thousand_trees_round_trips() {
    let root = scratch();
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let mut memory: ListingsMemory = ListingsMemory::default();
    let count: usize = 1_000;
    for index in 0..count {
        let root_path: PathBuf = PathBuf::from(format!("/home/user/.cargo/build/ab/{index:016x}"));
        let profile: PathBuf = root_path.join("debug");
        let visited: Vec<(PathBuf, String)> = vec![
            (root_path.clone(), format!("66:{index}:1:2:3:4")),
            (profile.clone(), format!("66:{}:1:2:3:4", index + 1)),
        ];
        let target_path: PathBuf = root_path.join("target");
        memory.listings.insert(
            root_path,
            crate::lean_units_listings::Listing {
                dirs: visited,
                profiles: vec![profile],
            },
        );
        memory.targets.insert(
            target_path.clone(),
            crate::lean_units_listings::TargetListing {
                searched_at: NOW + index as i64,
                key: format!("66:{index}:2:3:4:5"),
                profiles: vec![target_path.join("debug")],
            },
        );
    }
    save_listings(&state, &memory).expect("save the listings");
    let bytes: u64 = fs::metadata(state.join(LISTINGS_FILE_NAME))
        .expect("the listings file")
        .len();
    println!("listings_bytes_for_1000_trees={bytes}");
    let (reread, notes) = read_listings(&state);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(reread, memory);
}

/// A target that holds no profile directory is remembered like every other one:
/// its line reads back,
/// and it never makes the whole record count as damaged.
#[test]
fn a_target_without_a_profile_directory_reads_back_and_damages_nothing() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let (checkout, target, profile) = target_world(root.path());
    let logs_only: PathBuf = checkout
        .join("package")
        .join("category")
        .join("logs-only")
        .join("target");
    fs::create_dir_all(logs_only.join("verification").join("run")).expect("a target of logs");
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let deadline: Deadline = a_deadline_that_does_not_pass();
    at(NOW);
    let mut memory: ListingsMemory = ListingsMemory::default();
    unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut memory,
    )
    .expect("the listing completes");
    assert_eq!(
        memory
            .targets
            .get(&logs_only)
            .map(|found| return found.profiles.len()),
        Some(0),
        "the target without a profile directory is remembered"
    );
    save_listings(&state, &memory).expect("save the listings");
    let (reread, notes) = read_listings(&state);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(reread, memory);
    assert_eq!(
        reread
            .targets
            .get(&target)
            .map(|found| return found.profiles.clone()),
        Some(vec![profile]),
        "the neighbour's answer is still there"
    );
}

/// The answer an earlier release kept for a target,
/// with the key of every folder below it,
/// leaves the record once the target has its new answer.
#[test]
fn the_earlier_answer_of_a_target_leaves_the_record() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let (checkout, target, profile) = target_world(root.path());
    let deadline: Deadline = a_deadline_that_does_not_pass();
    at(NOW);
    let mut memory: ListingsMemory = ListingsMemory::default();
    remember_listing(
        &mut memory,
        &target,
        vec![profile],
        vec![(target.clone(), String::from("66:1:2:3:4:5"))],
    );
    unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut memory,
    )
    .expect("the listing completes");
    assert!(memory.targets.contains_key(&target));
    assert!(
        !memory.listings.contains_key(&target),
        "the earlier answer stayed in the listings record"
    );
}

#[test]
fn a_second_pass_asks_nothing_below_an_unchanged_target_folder() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let (checkout, target, profile) = target_world(root.path());
    let deadline: Deadline = a_deadline_that_does_not_pass();
    at(NOW);
    let mut memory: ListingsMemory = ListingsMemory::default();
    let first = unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut memory,
    )
    .expect("the first listing completes");
    assert!(
        first
            .profiles
            .iter()
            .any(|(found, _, _)| return found == &profile)
    );
    fs::write(target.join("extra").join("nested").join("later"), b"x")
        .expect("an entry below a subfolder");
    arm_listing_that_fails_at(&target.join("extra"), "boom");
    let second = unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut memory,
    )
    .expect("the second listing completes");
    let found_profile: bool = second
        .profiles
        .iter()
        .any(|(found, _, _)| return found == &profile);
    let mut lines: Vec<String> = Vec::new();
    second.report_skipped_targets(&mut lines);
    assert!(
        found_profile,
        "the second pass walked the unchanged target again and lost its profiles: {lines:?}"
    );
    assert!(
        lines.is_empty(),
        "the second pass looked into the unchanged target: {lines:?}"
    );
}

#[test]
fn a_profile_directory_that_appears_later_is_found_once_the_target_memory_ends() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let (checkout, target, _profile) = target_world(root.path());
    let deadline: Deadline = a_deadline_that_does_not_pass();
    at(NOW);
    let mut memory: ListingsMemory = ListingsMemory::default();
    unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut memory,
    )
    .expect("the first listing completes");
    let later: PathBuf = make_profile(&target.join("extra").join("late"), "debug");
    at(NOW + 10);
    let young = unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut memory,
    )
    .expect("the young listing completes");
    assert!(
        young
            .profiles
            .iter()
            .all(|(found, _, _)| return found != &later),
        "a profile directory below an unchanged target was walked before the six hours ended"
    );
    at(NOW + TARGET_RETRY_SECONDS);
    let aged = unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut memory,
    )
    .expect("the aged listing completes");
    assert!(
        aged.profiles
            .iter()
            .any(|(found, _, _)| return found == &later),
        "the profile directory that appeared later was not found once the memory ended"
    );
}

#[test]
fn a_target_that_changed_is_walked_again_within_the_six_hours() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let (checkout, target, _profile) = target_world(root.path());
    let deadline: Deadline = a_deadline_that_does_not_pass();
    at(NOW);
    let mut memory: ListingsMemory = ListingsMemory::default();
    unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut memory,
    )
    .expect("the first listing completes");
    let added: PathBuf = make_profile(&target, "release");
    at(NOW + 10);
    let second = unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut memory,
    )
    .expect("the second listing completes");
    assert!(
        second
            .profiles
            .iter()
            .any(|(found, _, _)| return found == &added),
        "a profile directory that changed the target's own key was not found at once"
    );
}

#[test]
fn a_removed_target_leaves_the_record_after_the_next_pass() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let (checkout, target, _profile) = target_world(root.path());
    let deadline: Deadline = a_deadline_that_does_not_pass();
    at(NOW);
    let mut memory: ListingsMemory = ListingsMemory::default();
    unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut memory,
    )
    .expect("the first listing completes");
    assert!(memory.targets.contains_key(&target));
    fs::remove_dir_all(&target).expect("remove the target");
    at(NOW + 10);
    unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut memory,
    )
    .expect("the second listing completes");
    assert!(
        !memory.targets.contains_key(&target),
        "a removed target stayed in the listings record"
    );
}

#[test]
fn a_unit_that_became_old_enough_is_removed_while_the_target_memory_stands() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let (checkout, target, profile) = target_world(root.path());
    let stale: Vec<PathBuf> = add_old_unit(
        &profile,
        "alpha",
        "00000000000000aa",
        OLD_COMPILER,
        NOW - GRACE_SECONDS + 100,
    );
    add_old_unit(
        &profile,
        "beta",
        "00000000000000bb",
        NEW_COMPILER,
        NOW - HOUR,
    );
    let state: PathBuf = root.path().join("state");
    fs::create_dir_all(&state).expect("state");
    let deadline: Deadline = a_deadline_that_does_not_pass();
    at(NOW);
    let mut listings: ListingsMemory = ListingsMemory::default();
    let first_profiles = unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut listings,
    )
    .expect("the first listing completes")
    .profiles;
    assert!(listings.targets.contains_key(&target));
    let first = sweep_and_cap_with(
        &first_profiles,
        None,
        Some(&state),
        false,
        &deadline,
        &real_environment(),
        &UnitsTriggers::default(),
    );
    assert_eq!(first.read, 1, "{:?}", first.lines);
    assert!(stale.iter().all(|path| return path.exists()));
    let searched_at: i64 = listings
        .targets
        .get(&target)
        .expect("remembered")
        .searched_at;
    at(NOW + 102);
    let second_profiles = unit_profiles_with_memory(
        None,
        std::slice::from_ref(&checkout),
        &deadline,
        &mut listings,
    )
    .expect("the second listing completes")
    .profiles;
    assert_eq!(
        listings
            .targets
            .get(&target)
            .expect("remembered")
            .searched_at,
        searched_at,
        "the target memory did not stand between the two passes"
    );
    let second = sweep_and_cap_with(
        &second_profiles,
        None,
        Some(&state),
        false,
        &deadline,
        &real_environment(),
        &UnitsTriggers::default(),
    );
    assert_eq!(second.read, 1, "{:?}", second.lines);
    assert!(
        stale.iter().all(|path| return !path.exists()),
        "the unit that became old enough was not removed while the target memory stood: {:?}",
        second.lines
    );
}
