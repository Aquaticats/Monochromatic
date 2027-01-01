//! What:
//!  Control of which slots a receipt or a capture speaks for.
//! Why:
//!  A folder gone from a slot something still holds can be lost work and must reach a person.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a record accounts only for a slot nothing holds');
//! ```

/// The functions under control.
use super::super::the_missing_slots_with_nothing_left::{
    slots_with_nothing_left,
    the_records_left,
};
/// The slot names reader the controls use.
use super::SlotNames;
/// The mount row parser,
/// so a planted mount has the kernel's own shape.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::parse_mount_table;
/// A disposable folder of this control's own.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
/// The ordered set of clone slot names the pool holds.
use std::collections::BTreeSet;

/// A receipt or a capture speaks for a gone folder only where nothing still holds the name.
#[test]
fn only_a_record_of_a_slot_nothing_holds_accounts_for_its_gone_folder() {
    let root = fixture("doctor-records-left");
    let common = root.join("checkout").join(".git");
    std::fs::create_dir_all(common.join("worktrees").join("registered")).expect("a registration");
    let mut slots = SlotNames::default();
    for name in ["removed", "added-again", "registered", "bound", "claimed"] {
        slots.retired.insert(String::from(name));
    }
    slots.captured.insert(String::from("added-again"));
    slots.captured.insert(String::from("cut-off"));
    slots.swept_cut_off_adds.insert(String::from("swept"));
    slots
        .swept_cut_off_adds
        .insert(String::from("swept-added-again"));
    slots.captured.insert(String::from("swept-added-again"));
    slots.bindings.insert(String::from("bound"));
    slots.claimed.insert(String::from("claimed"));
    let left = the_records_left(&slots, common.as_path());
    assert!(
        left.finished_removals
            .iter()
            .map(String::as_str)
            .eq(["removed"]),
        "{left:?}"
    );
    assert!(
        left.cut_off_adds.iter().map(String::as_str).eq([
            "added-again",
            "cut-off",
            "swept-added-again"
        ]),
        "{left:?}"
    );
    assert!(
        left.swept_cut_off_adds
            .iter()
            .map(String::as_str)
            .eq(["swept"]),
        "{left:?}"
    );
}

/// What:
///  A recorded slot whose folder is gone is classified as needing nobody only while
///  the pool answered that no clone stands and no registration,
///  mount or clone record holds it.
/// Why:
///  Counting one that still has something left would hide work a person can do,
///  and counting one on a failed pool answer would treat no answer as absence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(slotsWithNothingLeft(...)).toEqual(new Set(['gone']));
/// expect(slotsWithNothingLeft(...clone...)).toEqual(new Set());
/// ```
#[test]
fn a_missing_recorded_folder_is_classified_only_with_no_clone_registration_mount_or_record_left() {
    let root = fixture("doctor-slots-nothing-left");
    let parent = root.join("checkout").join(".claude").join("worktrees");
    let common = root.join("checkout").join(".git");
    std::fs::create_dir_all(parent.as_path()).expect("the worktrees parent");
    let slot: &str = "gone";
    let store_slots: Vec<String> = vec![String::from(slot)];
    let mut slots = SlotNames::default();
    let no_clones: BTreeSet<String> = BTreeSet::new();
    let no_rows = Vec::new();
    let found: BTreeSet<String> = slots_with_nothing_left(
        store_slots.as_slice(),
        &slots,
        common.as_path(),
        parent.as_path(),
        no_rows.as_slice(),
        &no_clones,
        true,
    );
    assert!(found.iter().map(String::as_str).eq([slot]), "{found:?}");
    let with_clone: BTreeSet<String> = BTreeSet::from([String::from(slot)]);
    assert!(
        slots_with_nothing_left(
            store_slots.as_slice(),
            &slots,
            common.as_path(),
            parent.as_path(),
            no_rows.as_slice(),
            &with_clone,
            true,
        )
        .is_empty()
    );
    assert!(
        slots_with_nothing_left(
            store_slots.as_slice(),
            &slots,
            common.as_path(),
            parent.as_path(),
            no_rows.as_slice(),
            &no_clones,
            false,
        )
        .is_empty()
    );
    let registration = common.join("worktrees").join(slot);
    std::fs::create_dir_all(registration.as_path()).expect("a registration");
    assert!(
        slots_with_nothing_left(
            store_slots.as_slice(),
            &slots,
            common.as_path(),
            parent.as_path(),
            no_rows.as_slice(),
            &no_clones,
            true,
        )
        .is_empty()
    );
    std::fs::remove_dir(registration.as_path()).expect("the registration goes");
    let slot_path = parent.join(slot);
    let rows = parse_mount_table(
        format!(
            "1 0 0:42 / {} rw,relatime - zfs zpcachyos/slot rw,posixacl\n",
            slot_path.display()
        )
        .as_bytes(),
    );
    assert!(
        slots_with_nothing_left(
            store_slots.as_slice(),
            &slots,
            common.as_path(),
            parent.as_path(),
            rows.as_slice(),
            &no_clones,
            true,
        )
        .is_empty()
    );
    std::fs::create_dir_all(slot_path.as_path()).expect("a folder at the slot");
    assert!(
        slots_with_nothing_left(
            store_slots.as_slice(),
            &slots,
            common.as_path(),
            parent.as_path(),
            no_rows.as_slice(),
            &no_clones,
            true,
        )
        .is_empty()
    );
    std::fs::remove_dir(slot_path.as_path()).expect("the folder goes");
    for slot_name in ["binding", "claimed", "other"] {
        match slot_name {
            "binding" => {
                slots.bindings.insert(String::from(slot));
            }
            "claimed" => {
                slots.claimed.insert(String::from(slot));
            }
            _ => {
                slots.other_records.insert(String::from(slot));
            }
        }
        assert!(
            slots_with_nothing_left(
                store_slots.as_slice(),
                &slots,
                common.as_path(),
                parent.as_path(),
                no_rows.as_slice(),
                &no_clones,
                true,
            )
            .is_empty(),
            "{slot_name}"
        );
    }
    slots.bindings.clear();
    slots.claimed.clear();
    slots.other_records.clear();
    slots.incomplete = true;
    assert!(
        slots_with_nothing_left(
            store_slots.as_slice(),
            &slots,
            common.as_path(),
            parent.as_path(),
            no_rows.as_slice(),
            &no_clones,
            true,
        )
        .is_empty()
    );
    slots.incomplete = false;
    let again: BTreeSet<String> = slots_with_nothing_left(
        store_slots.as_slice(),
        &slots,
        common.as_path(),
        parent.as_path(),
        no_rows.as_slice(),
        &no_clones,
        true,
    );
    assert!(again.iter().map(String::as_str).eq([slot]), "{again:?}");
}
