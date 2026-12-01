//! Controls for the record one staged copy writes about the entries it left out:
//! the five lists it holds,
//! and the two states of a stage that holds none of them.

use super::*;
use crate::path_bytes_in_records::hex_of_bytes;
use crate::test_support::{
    fixture,
    remove,
};

/// What:
/// The five lists one stage records come back as they were written,
/// a repository path that is not text included.
/// Why:
/// The notice names repository paths,
/// and a path whose bytes are not text must reach the person as the same path the walk left out;
/// the record is the only carrier between the command that staged and the command that installs the stage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordStageLeftOut(container, {unreadable: [bytes(0xff)], ...}); expect(await leftOutOf(container)).toEqual(same);
/// ```
#[test]
fn the_five_lists_come_back_as_they_were_written() {
    let root: PathBuf = fixture("stage-left-out-round-trip");
    let container: PathBuf = root.join("stage");
    std::fs::create_dir(container.as_path()).expect("container");
    // What: one path whose bytes are not text, and one that is.
    // Why: a name that is text takes the record's plain field and one that is not takes its bytes field, and both must
    // come back as the walk wrote them.
    let not_text: Vec<u8> = vec![b'a', 0xff, b'/', b'b'];
    let snapshot: StagedSnapshot = StagedSnapshot {
        entries: Vec::new(),
        selected_roots: Vec::new(),
        source_root: root.clone(),
        stage_container: container.clone(),
        stage_root: container.join("payload"),
        unreadable: vec![not_text.clone(), b"cache/locked".to_vec()],
        uncopiable: vec![b"node_modules/dev.sock".to_vec()],
        unsettled: vec![b".cache/log".to_vec()],
        other_file_system: vec![b"package/output".to_vec()],
        mount_table_unreadable: vec![b".cache/unknown".to_vec()],
    };
    record_stage_left_out(container.as_path(), &snapshot).expect("recorded");
    let read: StagedLeftOut = left_out_of(container.as_path()).expect("read");
    assert_eq!(read.unreadable, snapshot.unreadable, "the unreadable set");
    assert_eq!(read.uncopiable, snapshot.uncopiable, "the uncopiable set");
    assert_eq!(read.unsettled, snapshot.unsettled, "the unsettled set");
    assert_eq!(
        read.other_file_system, snapshot.other_file_system,
        "the other-file-system set"
    );
    assert_eq!(
        read.mount_table_unreadable, snapshot.mount_table_unreadable,
        "the set the walk could not place"
    );
    // What: the bytes the record holds for the path that is not text.
    // Why: a reader that took the text form for that name would name another path than the walk left out.
    let text: String =
        std::fs::read_to_string(container.join(STAGE_LEFT_OUT_NAME)).expect("the record's text");
    assert!(
        text.contains(hex_of_bytes(not_text.as_slice()).as_str()),
        "the path that is not text is written as its bytes: {text}"
    );
    remove(root.as_path());
}

/// What:
/// A stage that holds no left-out record,
/// or one whose bytes are not this release's,
/// answers every list empty instead of failing the command that installs it.
/// Why:
/// A stage an earlier release filled holds no such record,
/// and only a notice rests on it,
/// so damage here costs four sentences and never the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await leftOutOf(missing)).toEqual(empty); await write(container/'left-out', '{'); expect(await leftOutOf(container)).toEqual(empty);
/// ```
#[test]
fn a_stage_with_no_record_or_a_damaged_one_answers_nothing_left_out() {
    let root: PathBuf = fixture("stage-left-out-absent-and-damaged");
    let container: PathBuf = root.join("stage");
    std::fs::create_dir(container.as_path()).expect("container");
    assert_eq!(
        left_out_of(container.as_path()).expect("an absent record reads as nothing"),
        StagedLeftOut::default(),
        "a stage an earlier release filled left nothing out this release can read"
    );
    std::fs::write(container.join(STAGE_LEFT_OUT_NAME), b"{not the record")
        .expect("a damaged record");
    assert_eq!(
        left_out_of(container.as_path()).expect("a damaged record reads as nothing"),
        StagedLeftOut::default(),
        "damage to a notice's record never fails the copy"
    );
    remove(root.as_path());
}
