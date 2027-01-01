//! Controls for the record one staged copy writes about the entries it left out:
//! the five lists it holds,
//! and the two states of a stage that holds none of them.

use super::*;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_bytes;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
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

/// What:
/// The bytes of a record just past the bound:
/// one field the reader asks for nothing about,
/// and a value that fills the bound with more to spare.
/// Why:
/// The record is this command's own file and the writer is unbounded,
/// so a record past the bound is a state a stage can stand in;
/// the shortest one shows the refusal without a copy of a real checkout's paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const past = `{"padding":"${'x'.repeat(LEFT_OUT_RECORD_LIMIT)}"}`;
/// ```
fn a_record_past_the_bound() -> String {
    let opening: &str = "{\"padding\":\"";
    let closing: &str = "\"}";
    let room: u64 = LEFT_OUT_RECORD_LIMIT + 1 - (opening.len() + closing.len()) as u64;
    return format!("{opening}{}{closing}", "x".repeat(room as usize));
}

/// What:
/// A record past `LEFT_OUT_RECORD_LIMIT` is refused with the bound and the record named,
/// and the refusal says what ends it.
/// Why:
/// A person who meets this refusal has to know which two things stood in the way,
/// the record and this command's own bound,
/// and what to do about them;
/// the reader's own sentence about its limit named neither,
/// and nothing else the command says about this copy names the record at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(container/'left-out', aRecordPast(LIMIT)); expect((await leftOutOf(container)).message).toContain(String(LIMIT));
/// ```
#[test]
fn a_record_past_the_bound_is_refused_with_its_bound_and_its_path() {
    let root: PathBuf = fixture("stage-left-out-past-the-bound");
    let container: PathBuf = root.join("stage");
    std::fs::create_dir(container.as_path()).expect("container");
    let record: PathBuf = container.join(STAGE_LEFT_OUT_NAME);
    std::fs::write(record.as_path(), a_record_past_the_bound()).expect("a record past the bound");
    let refused: WorktreeCopyError =
        left_out_of(container.as_path()).expect_err("a record past the bound");
    assert!(
        refused.0.contains(record.to_string_lossy().as_ref()),
        "the refusal names the record it could not read: {}",
        refused.0
    );
    assert!(
        refused
            .0
            .contains(format!("{}", LEFT_OUT_RECORD_LIMIT).as_str()),
        "the refusal names the bound this command reads at: {}",
        refused.0
    );
    assert!(
        refused.0.contains("Removing that record file"),
        "the refusal names what leaves the next command to finish the copy: {}",
        refused.0
    );
    remove(root.as_path());
}

/// What:
/// A record refused for a reason that is not the bound names neither the bound nor a line about one.
/// Why:
/// The two failures a person can meet at this name are told apart in the words:
/// one asks for a record to be taken away,
/// and the other is a permission or a name that is no plain file,
/// so a person who reads of the bound knows there is no permission to seek.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlink(target, container/'left-out'); expect((await leftOutOf(container)).message).not.toContain(String(LIMIT));
/// ```
#[cfg(unix)]
#[test]
fn a_record_refused_for_another_reason_does_not_name_the_bound() {
    let root: PathBuf = fixture("stage-left-out-refused-record");
    let container: PathBuf = root.join("stage");
    std::fs::create_dir(container.as_path()).expect("container");
    let record: PathBuf = container.join(STAGE_LEFT_OUT_NAME);
    let target: PathBuf = root.join("outside-the-stage");
    std::fs::write(target.as_path(), b"{not the record").expect("the file the link leads to");
    std::os::unix::fs::symlink(target.as_path(), record.as_path())
        .expect("a link at the record's name");
    let refused: WorktreeCopyError =
        left_out_of(container.as_path()).expect_err("a link at the record's name");
    assert!(
        refused.0.contains(record.to_string_lossy().as_ref()),
        "the refusal names the record it could not read: {}",
        refused.0
    );
    assert!(
        !refused
            .0
            .contains(format!("{}", LEFT_OUT_RECORD_LIMIT).as_str()),
        "a refusal that is not the bound's does not name the bound: {}",
        refused.0
    );
    assert!(
        !refused.0.contains("Removing that record file"),
        "a refusal that is not the bound's asks for no removal: {}",
        refused.0
    );
    remove(root.as_path());
}
