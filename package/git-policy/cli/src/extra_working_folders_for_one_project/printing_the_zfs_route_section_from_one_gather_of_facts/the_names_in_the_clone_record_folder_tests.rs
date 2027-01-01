//! A listing reports the living owner without taking a claim.
//! An unsafe name cannot become a slot path or a second line on the terminal.
use super::names_in;
use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    take_claim,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::common_directory_in;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    SWEPT_CUT_OFF_ADD_SUFFIX,
    binding_name,
    claim_prefix,
    clone_inventory_name,
    home_folder,
    origin_inventory_name,
};
use crate::the_doctor_report_of_your_setup::the_facts_of_this_machine_the_zfs_route_report_reads::one_fixtures_places_and_readers::TheFixturesReaders;
/// The same isolated fixture root used by the wrapper's other raw filename tests.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;

/// A live add can leave evidence alongside the binding or before publication.
/// Its absence from the binding list must still be visible for that slot.
#[test]
fn add_evidence_names_only_its_own_slot_and_never_counts_as_a_binding() {
    use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
        capture_name,
        capture_staging_name,
        marker_name,
        settle_name,
    };
    use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::fill_tree_name;
    let fixture = TheFixturesReaders::made("doctor-add-evidence");
    let common = common_directory_in(&fixture.checkout);
    let home = home_folder(&common);
    std::fs::create_dir_all(&home).expect("a disposable record folder");
    let slot = "topic.claim.7";
    for name in [
        capture_name(slot),
        capture_staging_name(slot),
        marker_name(slot),
        settle_name(slot),
        fill_tree_name(slot),
    ] {
        let path = home.join(name);
        std::fs::write(&path, []).expect("plant an add record");
        let listed = names_in(&fixture.checkout, &common);
        assert!(!listed.incomplete, "{:?}", listed.notes);
        assert!(listed.bindings.is_empty());
        assert!(listed.other_records.iter().map(String::as_str).eq([slot]));
        std::fs::remove_file(path).expect("remove only this fixture entry");
    }
    for name in [
        capture_name(".."),
        settle_name("bad\nname"),
        String::from("topic.foreign"),
    ] {
        let path = home.join(name);
        std::fs::write(&path, []).expect("plant an invalid record");
        let listed = names_in(&fixture.checkout, &common);
        assert!(listed.incomplete);
        assert!(listed.bindings.is_empty() && listed.other_records.is_empty());
        assert!(!listed.notes.join("").contains('\n'));
        std::fs::remove_file(path).expect("remove only this fixture entry");
    }
}

/// Count a binding and its inventories as distinct files for one slot.
/// A released claim keeps its file and loses its live owner.
#[test]
fn the_count_includes_a_released_claim_but_its_pid_disappears() {
    let fixture = TheFixturesReaders::made("report-claim");
    let common = common_directory_in(&fixture.checkout);
    let home = home_folder(&common);
    std::fs::create_dir_all(&home).expect("a disposable record folder");
    let slot = "nested.claim.7";
    let files = [
        binding_name(slot),
        origin_inventory_name(slot),
        clone_inventory_name(slot),
    ];
    for file in &files {
        std::fs::write(home.join(file), []).expect("a listing needs only the name");
    }
    let prefix = claim_prefix(slot);
    let ClaimOutcome::Held(mut held) = take_claim(&home, &prefix).expect("take a real claim")
    else {
        panic!("no other process owns this slot");
    };
    let before = names_in(&fixture.checkout, &common);
    let count = format!("claims=1, records={}", files.len());
    let owner = format!("slot `{slot}` is claimed by process {}", std::process::id());
    let notes = before.notes.join("\n");
    assert!(notes.contains(&count), "{notes}");
    assert!(notes.contains(&owner), "{notes}");
    assert!(before.bindings.iter().map(String::as_str).eq([slot]));
    held.release().expect("the listing left the claim held");
    let released = names_in(&fixture.checkout, &common).notes.join("\n");
    assert!(released.contains(&count), "{released}");
    assert!(!released.contains(&owner), "{released}");
}

/// A refused name must not swallow a separate binding or inject a diagnostic.
#[test]
fn malformed_record_names_are_quoted_and_do_not_hide_other_slots() {
    // A UTF-8-only dataset rejects the raw byte before doctor sees it.
    // The helper runs this exact test on its own temporary filesystem when needed.
    if !in_a_fixture_root_taking_any_name(
        "extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_names_in_the_clone_record_folder::tests::malformed_record_names_are_quoted_and_do_not_hide_other_slots",
    ) {
        // The child ran the assertions. The parent must leave its original filesystem alone.
        return;
    }
    let fixture = TheFixturesReaders::made("report-unsafe-names");
    let common = common_directory_in(&fixture.checkout);
    let home = home_folder(&common);
    std::fs::create_dir_all(&home).expect("a disposable record folder");
    let slot = "valid";
    for file in [
        OsString::from(binding_name(slot)),
        OsString::from(binding_name("..")),
        OsString::from(binding_name("ordinary\nzfs: pass")),
        OsString::from_vec(vec![u8::MAX]),
    ] {
        std::fs::write(home.join(file), []).expect("plant the file");
    }
    let result = names_in(&fixture.checkout, &common);
    assert!(result.incomplete);
    assert!(result.bindings.iter().map(String::as_str).eq([slot]));
    let notes = result.notes.join("\n");
    assert!(notes.contains("non-UTF-8"), "{notes}");
    assert!(notes.contains("ordinary\\nzfs: pass"), "{notes}");
    assert!(!notes.contains("\nzfs: pass"), "{notes}");
}

/// A symlink with a plausible binding behind it must stay unexplored.
#[test]
fn the_binding_folder_cannot_redirect_doctor_to_another_checkout() {
    let fixture = TheFixturesReaders::made("report-link");
    let common = common_directory_in(&fixture.checkout);
    let home = home_folder(&common);
    let other = fixture.checkout.join("somewhere-else");
    std::fs::create_dir_all(home.parent().expect("the parent")).expect("create the parent");
    std::fs::create_dir(&other).expect("a different folder");
    std::fs::write(other.join(binding_name("outside")), []).expect("a binding elsewhere");
    std::os::unix::fs::symlink(&other, &home).expect("redirect the listing");
    let result = names_in(&fixture.checkout, &common);
    assert!(result.incomplete);
    assert!(result.bindings.is_empty());
    assert!(result.notes.join("\n").contains("could not open"));
}

/// A completed mount receipt has no live registration and cannot make the listing incomplete.
#[test]
fn a_retired_mount_has_no_live_slot_and_preserves_the_listing() {
    let fixture = TheFixturesReaders::made("completed-mount-record");
    let common = common_directory_in(&fixture.checkout);
    let home = home_folder(&common);
    std::fs::create_dir_all(&home).expect("a disposable record folder");
    std::fs::write(home.join("nested.claim.7.retired"), b"receipt").expect("retired");
    let entries = names_in(&fixture.checkout, &common);
    assert!(!entries.incomplete, "{:?}", entries.notes);
    assert!(entries.bindings.is_empty() && entries.other_records.is_empty());
    std::fs::write(home.join("..retired"), []).expect("invalid name");
    assert!(names_in(&fixture.checkout, &common).incomplete);
}

/// Every name the wrapper writes in this folder is its own,
/// and a name it does not write is still said.
#[test]
fn every_entry_the_wrapper_writes_is_known_and_any_other_is_still_named() {
    use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
        CLONE_WRITTEN_SUFFIX,
        COMPARE_CLONE_SUFFIX,
        LEFT_OUT_CHANGES_SUFFIX,
        LEFT_OVER_FOLDER,
        MARKER_SUFFIX,
        RESTORE_CHANGES_SUFFIX,
        UNANSWERED_PROOF_SUFFIX,
        capture_name,
    };
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::FORCED_ACTS_FOLDER;
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
        LEAVE_OUT_LIST_TEMP_PREFIX,
        SnapshotIdentity,
        leave_out_list_file_name,
    };
    let fixture = TheFixturesReaders::made("doctor-written-entries");
    let common = common_directory_in(&fixture.checkout);
    let home = home_folder(&common);
    std::fs::create_dir_all(home.join(FORCED_ACTS_FOLDER)).expect("the forced acts folder");
    std::fs::create_dir_all(home.join(LEFT_OVER_FOLDER)).expect("the left over folder");
    for name in [
        format!("one{LEFT_OUT_CHANGES_SUFFIX}"),
        format!("one{RESTORE_CHANGES_SUFFIX}"),
        format!("one{CLONE_WRITTEN_SUFFIX}"),
        format!("one{UNANSWERED_PROOF_SUFFIX}"),
        format!("one{MARKER_SUFFIX}.pending"),
        format!("one{COMPARE_CLONE_SUFFIX}"),
        capture_name("two"),
        String::from("three.retired"),
        format!("four{SWEPT_CUT_OFF_ADD_SUFFIX}"),
        leave_out_list_file_name(
            "five",
            SnapshotIdentity {
                guid: 11,
                creation_txg: 22,
            },
        ),
        format!("{LEAVE_OUT_LIST_TEMP_PREFIX}0123456789abcdef0123456789abcdef"),
        String::from("six.claim.3.purpose"),
        String::from("stranger.txt"),
    ] {
        std::fs::write(home.join(name), []).expect("plant an entry");
    }
    let listed = names_in(&fixture.checkout, &common);
    let mut unrecognized: Vec<&String> = Vec::new();
    for note in &listed.notes {
        if note.contains("unrecognized entry") {
            unrecognized.push(note);
        }
    }
    assert_eq!(unrecognized.len(), 1, "{:?}", listed.notes);
    assert!(unrecognized[0].contains("stranger.txt"), "{unrecognized:?}");
    assert!(
        listed
            .other_records
            .iter()
            .map(String::as_str)
            .eq(["five", "one", "two"])
    );
    assert!(listed.captured.iter().map(String::as_str).eq(["two"]));
    assert!(listed.retired.iter().map(String::as_str).eq(["three"]));
    assert!(
        listed
            .swept_cut_off_adds
            .iter()
            .map(String::as_str)
            .eq(["four"])
    );
}

/// What:
///  A note left beside a released claim is an entry the sweep knows,
///  and the released claim with its note leaves no unknown note and names no live owner.
/// Why:
///  A kill between the claim's rewrite and the note's removal leaves that pair,
///  which readers disregard and the sweep reports without an unknown entry.
#[test]
fn a_claim_purpose_note_is_an_entry_the_sweep_knows() {
    let fixture = TheFixturesReaders::made("doctor-claim-purpose-note");
    let common = common_directory_in(&fixture.checkout);
    let home = home_folder(&common);
    std::fs::create_dir_all(&home).expect("a disposable record folder");
    std::fs::write(
        home.join("one.claim.7"),
        b"monochromatic-git-policy-cli owner-claim v1\nreleased\n",
    )
    .expect("plant a released claim");
    std::fs::write(home.join("one.claim.7.purpose"), b"purpose note").expect("plant a note");
    let listed = names_in(&fixture.checkout, &common);
    assert!(!listed.incomplete, "{:?}", listed.notes);
    assert!(
        !listed
            .notes
            .iter()
            .any(|note| return note.contains("unrecognized entry")),
        "{:?}",
        listed.notes
    );
    assert!(
        !listed.claimed.contains("one"),
        "the released claim names no live owner: {:?}",
        listed.claimed
    );
}

/// The folder of the copies adds set aside holds no slot's record:
/// the report reads it as neither a record nor an entry it does not know.
#[test]
fn the_folder_of_set_aside_copies_names_no_slot() {
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::given_up_folder;
    let fixture = TheFixturesReaders::made("doctor-set-aside-folder");
    let common = common_directory_in(&fixture.checkout);
    let folder = given_up_folder(&common);
    std::fs::create_dir_all(&folder).expect("the folder of set-aside copies");
    let listed = names_in(&fixture.checkout, &common);
    assert!(!listed.incomplete, "{:?}", listed.notes);
    assert!(listed.bindings.is_empty() && listed.other_records.is_empty());
}
