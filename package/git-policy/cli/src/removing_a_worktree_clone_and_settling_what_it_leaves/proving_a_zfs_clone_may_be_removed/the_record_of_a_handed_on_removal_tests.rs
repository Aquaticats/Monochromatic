//! Controls for the record one handed-on removal leaves under its slot's name:
//!  its two writes and its end,
//!  the grammar it is read by,
//!  the line it answers at the three commands that name its slot,
//!  and the answer a record another clone's work is.
//! Why:
//!  The record is the only thing that tells a person a removal handed on to a new program finished with something left to do,
//!  and every control here is a state one of those commands meets (round C7 of the unmount build plan).
//!  The fixture is the crate's own,
//!  one throwaway repository per control,
//!  handed in by `fixture`,
//!  and no control writes outside its own folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const common = fixture('a-record-names-work');
//! writeTheFinishedRecord({ commonDir: common, slot: 'topic', cloneGuid: guid, namesWork: true });
//! expect(theLineOfAHandedOnRemoval(common, 'topic')).toContain('names something still to do');
//! ```

use super::{
    AHandedOnRemoval,
    end_the_record,
    parse_the_record,
    the_line_of_a_handed_on_removal,
    the_line_of_a_record_that_could_not_be_read,
    the_record_path,
    write_the_finished_record,
    write_the_handed_on_record,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::a_fixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::RemovalFixture;
use std::path::PathBuf;

/// The slot every control here names,
/// which is the key the record is filed under.
const A_SLOT: &str = "a-slot-a-hand-over-left";

/// One clone's GUID,
/// which is a value this control made up and no dataset of any machine carries.
const ONE_CLONE: &str = "7828944690444299989";

/// Another clone's GUID,
/// which the control of a record of another clone's work hands in.
const ANOTHER_CLONE: &str = "3319234289617658931";

/// What:
///  One clone's GUID read from the text a control states.
/// Why:
///  Every GUID here is a made-up value,
///  and one read keeps the assertion about the clone and the record's own field one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guid = DatasetGuid.parse(ONE_CLONE);   // throws when the text is no GUID
/// ```
fn a_guid(text: &str) -> DatasetGuid {
    return DatasetGuid::parse(text).expect("the control's own GUID is one");
}

#[test]
fn a_finished_removal_whose_report_names_work_is_a_line_naming_the_lines_file() {
    let common: PathBuf = fixture("a_finished_removal_whose_report_names_work_is_a_line");
    let clone: DatasetGuid = a_guid(ONE_CLONE);
    write_the_finished_record(common.as_path(), A_SLOT, clone, true)
        .expect("the record lands in the fixture's own record home");
    let line: String = the_line_of_a_handed_on_removal(common.as_path(), A_SLOT)
        .expect("a record that names work answers one line");
    assert!(
        line.contains("names something still to do"),
        "the line says the report names something a person acts on: {line}"
    );
    let lines_file: PathBuf =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::forced_act_traces::ForcedActTraces::home(
            common.as_path(),
        )
        .lines_path(clone);
    assert!(
        line.contains(lines_file.display().to_string().as_str()),
        "the line names the file the new program kept the report in, which is {}: {line}",
        lines_file.display()
    );
    assert!(
        line.contains(A_SLOT),
        "the line names the slot a person types: {line}"
    );
    assert!(
        line.contains("Nothing was written, moved or rewritten to say this line."),
        "the line promises that nothing was written to say it: {line}"
    );
}

#[test]
fn a_finished_removal_whose_report_names_nothing_prints_nothing() {
    let common: PathBuf = fixture("a_finished_removal_whose_report_names_nothing_prints_nothing");
    write_the_finished_record(common.as_path(), A_SLOT, a_guid(ONE_CLONE), false)
        .expect("the record lands");
    assert_eq!(
        the_line_of_a_handed_on_removal(common.as_path(), A_SLOT),
        None,
        "a clean finish stays silent, which is the option the owner chose"
    );
}

#[test]
fn a_hand_over_that_has_not_finished_prints_nothing() {
    let common: PathBuf = fixture("a_hand_over_that_has_not_finished_prints_nothing");
    write_the_handed_on_record(common.as_path(), A_SLOT, a_guid(ONE_CLONE))
        .expect("the record lands");
    assert_eq!(
        the_line_of_a_handed_on_removal(common.as_path(), A_SLOT),
        None,
        "a child that has not said what its report came to says nothing"
    );
}

#[test]
fn a_record_of_another_clone_is_not_read_as_this_slots() {
    let fixture: RemovalFixture = a_fixture("a_record_of_another_clone_is_not_read_as_this_slots");
    let slot: String = fixture.recorded().slot.clone();
    let clone: DatasetGuid = fixture.recorded().clone_guid;
    write_the_finished_record(fixture.common(), slot.as_str(), clone, true)
        .expect("the record lands");
    // What: the slot's own binding,
    // rewritten to name a clone the record does not.
    // Why: a slot added again holds another clone,
    // and the binding is what tells this slot's clone from the record's;
    // the release's own reader and writer keep the grammar out of the control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bound = readBinding(home, slot); bound.cloneGuid = aGuid(ANOTHER_CLONE); writeBinding(home, slot, bound);
    // ```
    let home: PathBuf = home_folder(fixture.common());
    let handle: std::fs::File =
        std::fs::File::open(home.as_path()).expect("the fixture's record home opens");
    let mut bound: BindingRecord =
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding(
            home.as_path(),
            slot.as_str(),
        )
        .expect("the fixture's own binding reads");
    assert_eq!(
        bound.clone_guid,
        Some(clone),
        "the fixture's binding names the clone its removal destroyed"
    );
    bound.clone_guid = Some(a_guid(ANOTHER_CLONE));
    write_binding(&handle, slot.as_str(), &bound).expect("the control's binding is written");
    assert_eq!(
        the_line_of_a_handed_on_removal(fixture.common(), slot.as_str()),
        None,
        "a record of another clone is not this slot's news"
    );
}

#[test]
fn a_slot_added_again_has_its_record_removed() {
    let common: PathBuf = fixture("a_slot_added_again_has_its_record_removed");
    write_the_finished_record(common.as_path(), A_SLOT, a_guid(ONE_CLONE), true)
        .expect("the record lands");
    let path: PathBuf = the_record_path(common.as_path(), A_SLOT);
    assert!(
        path.exists(),
        "the record stands before the slot is added again"
    );
    end_the_record(common.as_path(), A_SLOT).expect("the record's end answers");
    assert!(
        !path.exists(),
        "the record of a slot added again is gone, and the next command of that slot prints nothing"
    );
    assert_eq!(
        the_line_of_a_handed_on_removal(common.as_path(), A_SLOT),
        None,
        "a slot whose record ended says nothing any more"
    );
}

#[test]
fn a_record_that_stands_and_cannot_be_read_is_named_with_the_readers_reason() {
    let common: PathBuf = fixture("a_record_that_stands_and_cannot_be_read_is_named");
    let path: PathBuf = the_record_path(common.as_path(), A_SLOT);
    // What: a file at the record's name that is no record of this grammar.
    // Why: a person's mistake or a damaged file is the state the clause is about,
    // and a command that stayed silent about it would hide a record that may name work left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(dirname(path), { recursive: true, mode: 0o700 }); writeFileSync(path, 'not a record\n');
    // ```
    std::fs::create_dir_all(
        path.parent()
            .expect("the record's own file is inside a folder"),
    )
    .expect("the record's folder is the fixture's own");
    std::fs::write(path.as_path(), "not a record of this grammar\n")
        .expect("the control writes its own file");
    let line: String = the_line_of_a_handed_on_removal(common.as_path(), A_SLOT)
        .expect("a record that cannot be read is said to be so");
    assert!(
        line.contains(path.display().to_string().as_str()),
        "the line names the file that could not be read: {line}"
    );
    assert!(
        line.contains("its first line is not"),
        "the line carries the reader's own reason: {line}"
    );
    assert!(
        line.contains("This line stops nothing"),
        "the line says that it stops nothing: {line}"
    );
}

#[test]
fn a_grammar_that_is_not_this_one_is_refused_with_the_line_it_broke() {
    let refused: String = parse_the_record("another-record v1\nslot a\n", A_SLOT)
        .expect_err("a file of another grammar is no record of this one");
    assert!(
        refused.contains("its first line is not"),
        "the refusal names the grammar's first line: {refused}"
    );
}

#[test]
fn a_record_read_back_holds_what_its_writer_wrote() {
    let common: PathBuf = fixture("a_record_read_back_holds_what_its_writer_wrote");
    let clone: DatasetGuid = a_guid(ONE_CLONE);
    write_the_handed_on_record(common.as_path(), A_SLOT, clone).expect("the record lands");
    let path: PathBuf = the_record_path(common.as_path(), A_SLOT);
    let text: String =
        std::fs::read_to_string(path.as_path()).expect("the control reads its own file");
    let read: AHandedOnRemoval = parse_the_record(text.as_str(), A_SLOT)
        .expect("the record's own writer writes its grammar");
    assert_eq!(
        read.slot, A_SLOT,
        "the record repeats the slot it is keyed by"
    );
    assert_eq!(read.clone_guid, clone, "the record names the clone");
    assert_eq!(
        read.finished, None,
        "a record the command wrote before the child said anything holds no finish"
    );
    write_the_finished_record(common.as_path(), A_SLOT, clone, true).expect("the finish lands");
    let finished_text: String =
        std::fs::read_to_string(path.as_path()).expect("the control reads its own file");
    let after: AHandedOnRemoval = parse_the_record(finished_text.as_str(), A_SLOT)
        .expect("a record the child finished writes the same grammar");
    let finished = after.finished.expect("the child's finish stands");
    assert!(
        finished.names_work,
        "the child's finish says the report names work"
    );
    assert!(
        !finished.time.is_empty(),
        "the finish carries the clock's own time rather than a round figure"
    );
}

#[test]
fn a_record_file_the_slot_does_not_match_is_refused() {
    let refused: String = parse_the_record(
        "handed-on-removal v1\nslot another-slot\nclone 7828944690444299989\n",
        A_SLOT,
    )
    .expect_err("a record keyed by another slot is not this slot's");
    assert!(
        refused.contains("its slot is"),
        "the refusal names the slot the file repeats: {refused}"
    );
}

#[test]
fn the_line_of_a_record_that_could_not_be_read_names_the_file_and_the_reason() {
    let line: String = the_line_of_a_record_that_could_not_be_read(
        A_SLOT,
        std::path::Path::new("/a/fixture/handed-on-removal"),
        "it could not be read (Permission denied)",
    );
    assert!(
        line.contains("/a/fixture/handed-on-removal"),
        "the line names the file: {line}"
    );
    assert!(
        line.contains("Permission denied"),
        "the line carries the reader's own reason: {line}"
    );
}
