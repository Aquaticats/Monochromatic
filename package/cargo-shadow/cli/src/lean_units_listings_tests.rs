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

use crate::lean_build_trees::profile_dirs_of_keyed;
use crate::lean_identity::Deadline;
use crate::lean_run::unit_profile_listing::unit_profiles_with_memory;
use crate::lean_test_support::{
    a_deadline_that_does_not_pass,
    make_profile,
    make_tree,
};
use crate::lean_units_listings::{
    LISTINGS_FILE_NAME,
    ListingsMemory,
    listing_still_holds,
    read_listings,
    remember_listing,
    save_listings,
};
use crate::test_scratch::scratch;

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
        memory.listings.insert(
            root_path,
            crate::lean_units_listings::Listing {
                dirs: visited,
                profiles: vec![profile],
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
