//! What:
//!  Control of which slots a receipt or a capture speaks for.
//! Why:
//!  A folder gone from a slot something still holds can be lost work and must reach a person.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a record accounts only for a slot nothing holds');
//! ```

/// The function under control and the names it reads.
use super::{
    SlotNames,
    the_records_left,
};
/// A disposable folder of this control's own.
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;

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
