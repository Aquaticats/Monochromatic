//! Controls for the one slot folder contents check:
//! an empty folder and the expected absolute or relative Git pointer pass,
//! a file,
//! a link and an empty folder in it are refused with escaped names,
//! and the names read and printed are bounded.

use super::{
    SlotFolderRefusal,
    check_the_slot_folder,
    listed_slot_entries_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::open_folder;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::ffi::OsString;
use std::path::PathBuf;

/// One slot folder and the expected registration path it belongs to.
struct Slot {
    root: PathBuf,
    slot: PathBuf,
    expected: PathBuf,
}

impl Slot {
    /// Make one empty slot folder under a checkout path.
    fn new(name: &str) -> Self {
        let root: PathBuf = fixture(name);
        let checkout: PathBuf = root.join("checkout");
        let slot: PathBuf = checkout.join(".claude").join("worktrees").join("one");
        std::fs::create_dir_all(slot.as_path()).expect("the slot folder is made");
        let expected: PathBuf = checkout.join(".git").join("worktrees").join("one");
        return Self {
            root,
            slot,
            expected,
        };
    }

    /// Check the slot folder as the walk does.
    fn check(&self) -> Result<(), SlotFolderRefusal> {
        let folder: std::fs::File =
            open_folder(self.slot.as_path()).expect("the fixture slot folder opens without a link");
        return check_the_slot_folder(&folder, self.slot.as_path(), self.expected.as_path(), "one");
    }

    /// Remove this fixture.
    fn clean(self) {
        remove(self.root.as_path());
    }
}

/// An empty slot folder and one holding the expected pointer,
/// absolute or relative,
/// pass.
#[test]
fn an_empty_slot_and_the_expected_pointer_pass() {
    let empty: Slot = Slot::new("slot-contents-empty");
    empty.check().expect("an empty slot passes");
    empty.clean();

    let absolute: Slot = Slot::new("slot-contents-absolute");
    std::fs::write(
        absolute.slot.join(".git"),
        format!("gitdir: {}\n", absolute.expected.display()),
    )
    .expect("the absolute pointer");
    absolute
        .check()
        .expect("the expected absolute pointer passes");
    absolute.clean();

    let relative: Slot = Slot::new("slot-contents-relative");
    std::fs::write(
        relative.slot.join(".git"),
        b"gitdir: ../../../.git/worktrees/one\n",
    )
    .expect("the relative pointer");
    relative
        .check()
        .expect("the expected relative pointer passes");
    relative.clean();
}

/// A file,
/// a link and an empty folder in the slot are refused,
/// the report escapes a line end and an escape sequence,
/// and every entry stays as it was.
#[test]
fn a_file_a_link_and_an_empty_folder_are_refused_with_escaped_names() {
    let slot: Slot = Slot::new("slot-contents-foreign");
    let notes: PathBuf = slot.slot.join("notes.txt");
    std::fs::write(notes.as_path(), b"my notes\n").expect("the person's file");
    let outside: PathBuf = slot.root.join("outside.txt");
    std::fs::write(outside.as_path(), b"outside\n").expect("the link's target");
    let link: PathBuf = slot.slot.join("draft-link");
    std::os::unix::fs::symlink(outside.as_path(), link.as_path()).expect("the person's link");
    let empty: PathBuf = slot.slot.join("drafts");
    std::fs::create_dir(empty.as_path()).expect("the person's empty folder");
    let escape: PathBuf = slot.slot.join("line\n\u{1b}[31mred");
    std::fs::write(escape.as_path(), b"escaped\n").expect("the escaped name");
    let refusal: SlotFolderRefusal = slot.check().expect_err("foreign entries are refused");
    let SlotFolderRefusal::ForeignEntries {
        names,
        more,
    } = refusal
    else {
        panic!("foreign entries answer their names: {refusal:?}");
    };
    assert!(!more, "fewer entries stand than the bound");
    assert!(
        names.iter().any(|name| return name == "notes.txt"),
        "{names:?}"
    );
    assert!(
        names.iter().any(|name| return name == "draft-link"),
        "{names:?}"
    );
    assert!(
        names.iter().any(|name| return name == "drafts"),
        "{names:?}"
    );
    let text: String = listed_slot_entries_text(names.as_slice(), more);
    assert!(text.contains("notes.txt"), "{text}");
    assert!(text.contains("draft-link"), "{text}");
    assert!(text.contains("drafts"), "{text}");
    assert!(text.contains("line\\n\\033[31mred"), "{text}");
    assert!(
        !text.contains('\n'),
        "the report holds no raw line end: {text:?}"
    );
    assert!(
        !text.contains('\u{1b}'),
        "the report holds no raw escape: {text:?}"
    );
    assert_eq!(
        std::fs::read(notes.as_path()).expect("the file stays"),
        b"my notes\n"
    );
    assert_eq!(
        std::fs::read_link(link.as_path()).expect("the link stays"),
        outside
    );
    assert!(empty.is_dir(), "the empty folder stays a folder");
    assert!(escape.is_file(), "the escaped-name file stays");
    slot.clean();
}

/// A slot folder holding more entries than the printed bound reads and names only that many,
/// and says more stand beyond them.
#[test]
fn many_entries_are_bounded_in_what_is_read_and_printed() {
    let slot: Slot = Slot::new("slot-contents-bounded");
    for number in 0..crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::how_many_paths_a_message_names::SHARED_PATHS_NAMED + 2 {
        std::fs::write(slot.slot.join(format!("entry-{number}")), b"x")
            .expect("one entry is written");
    }
    let refusal: SlotFolderRefusal = slot
        .check()
        .expect_err("more entries than the bound are refused");
    let SlotFolderRefusal::ForeignEntries {
        names,
        more,
    } = refusal
    else {
        panic!("foreign entries answer their names: {refusal:?}");
    };
    assert_eq!(
        names.len(),
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::how_many_paths_a_message_names::SHARED_PATHS_NAMED,
        "only the printed bound of names is kept"
    );
    assert!(more, "the listing says more entries stand beyond the bound");
    let text: String = listed_slot_entries_text(names.as_slice(), more);
    assert!(text.contains("more entries beyond these"), "{text}");
    slot.clean();
}

/// The text helper names no entry when there are none,
/// and never turns a non-UTF-8 byte into a raw control character.
#[test]
fn a_non_utf8_name_is_escaped_too() {
    use std::os::unix::ffi::OsStringExt;
    let names: Vec<OsString> = vec![OsString::from_vec(b"bad\xffname".to_vec())];
    let text: String = listed_slot_entries_text(names.as_slice(), false);
    assert!(text.contains("\\377"), "{text}");
    assert_eq!(listed_slot_entries_text(&[], false), "");
    assert_eq!(
        listed_slot_entries_text(&[], true),
        ", and more entries beyond these"
    );
}
