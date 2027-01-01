//! Tests of the pure notice view of `folder_write_notice`.
//!
//! What:
//! these tests split each design text into its bold first line and paragraph,
//! mark the three change situations as prominent,
//! and check the help address the Learn more action hands to its callback.
//! Why:
//! the window draws the words of `folder_write_failure` without a second copy,
//! and the help address names the release the app was built as.

/// Imports the situations and decision type the module turns into a notice view.
use crate::folder_write_failure::{
    FolderWriteFailureFacts,
    FolderWriteFailureNotice,
    FolderWriteFailureSituation,
    WriteFailureErrorKind,
    decide_folder_write_failure,
};
/// Imports the notice view helpers under test.
use crate::folder_write_notice::{
    FolderWriteNoticeView,
    help_page_url,
    is_prominent_situation,
    notice_view,
    split_notice_text,
};

/// What:
/// `facts_for` builds the minimal facts that decide a situation.
/// Why:
/// the tests compare the view with the decision's own text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function factsFor(overrides: Partial<FolderWriteFailureFacts>): FolderWriteFailureFacts { ... }
/// ```
fn facts_for(
    error_kind: WriteFailureErrorKind,
    earlier_write_worked: bool,
) -> FolderWriteFailureFacts {
    // What:     The struct lists every sign the pure decision reads, each unknown unless set.
    // Why:      one helper keeps only the fields under test meaningful.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { errorKind, earlierWriteWorked, systemReason: "Permission denied" };
    // ```
    return FolderWriteFailureFacts {
        file_system: None,
        mount_read_only: None,
        superblock_read_only: None,
        device_read_only: None,
        device_removable: None,
        device_type: None,
        read_only_subvolume: None,
        owner_is_current_user: None,
        error_kind,
        system_reason: String::from("Permission denied"),
        earlier_write_worked,
    };
}

/// What:
/// `split_notice_text` puts the first line in the title and the rest in the body,
/// keeping every later line.
/// Why:
/// the design puts one bold line above one paragraph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// splitNoticeText("Title.\nBody."); // ["Title.", "Body."]
/// ```
#[test]
fn a_design_text_splits_into_its_title_line_and_paragraph() {
    let (title, body): (String, String) = split_notice_text(
        "This drive is full.\nNew track levels and your place stay in this app until there is room.",
    );
    assert_eq!(
        title, "This drive is full.",
        "the first line is the bold title"
    );
    assert_eq!(
        body, "New track levels and your place stay in this app until there is room.",
        "the rest is the paragraph"
    );
}

/// What:
/// `split_notice_text` on a text with no newline gives the whole text as title and an empty body.
/// Why:
/// every current design text has two lines,
/// but a future one-line text must not lose its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// splitNoticeText("One line."); // ["One line.", ""]
/// ```
#[test]
fn a_one_line_text_keeps_every_word_as_its_title() {
    let (title, body): (String, String) = split_notice_text("One line.");
    assert_eq!(title, "One line.");
    assert_eq!(body, "");
}

/// What:
/// Exactly the three change situations are prominent,
/// and none of the others is.
/// Why:
/// the design lets only the texts about a change stand out a little more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(isProminentSituation("fullDrive"));
/// assert(!isProminentSituation("sharedFolder"));
/// ```
#[test]
fn only_the_three_change_situations_are_prominent() {
    let prominent: [FolderWriteFailureSituation; 3] = [
        FolderWriteFailureSituation::DriveBecameReadOnly,
        FolderWriteFailureSituation::FolderCouldBeWrittenBefore,
        FolderWriteFailureSituation::FullDrive,
    ];
    for situation in &prominent {
        assert!(
            is_prominent_situation(situation),
            "{situation:?} is a change situation and stands out more"
        );
    }
    let ordinary: [FolderWriteFailureSituation; 6] = [
        FolderWriteFailureSituation::Snapshot,
        FolderWriteFailureSituation::DiskImage,
        FolderWriteFailureSituation::SharedFolder,
        FolderWriteFailureSituation::DriveConnectedReadOnly,
        FolderWriteFailureSituation::AnotherAccountsFolder,
        FolderWriteFailureSituation::AnythingElse,
    ];
    for situation in &ordinary {
        assert!(
            !is_prominent_situation(situation),
            "{situation:?} is not a change situation"
        );
    }
}

/// What:
/// `notice_view` carries the decided text split in two,
/// the situation's prominence,
/// the help address and the same title as the Settings line.
/// Why:
/// the component draws one title,
/// one paragraph and one link,
/// and Settings repeats the title line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const view = noticeView(decideFolderWriteFailure(factsFor("storageFull", false)));
/// ```
#[test]
fn the_view_splits_the_decided_text_and_repeats_its_title_in_settings() {
    let notice: FolderWriteFailureNotice =
        decide_folder_write_failure(&facts_for(WriteFailureErrorKind::StorageFull, false));
    let view: FolderWriteNoticeView = notice_view(&notice);
    assert_eq!(view.title, "This drive is full.");
    assert_eq!(
        view.body, "New track levels and your place stay in this app until there is room.",
        "the paragraph is the decided text after its first line"
    );
    assert!(view.prominent, "a full drive is a change situation");
    assert_eq!(view.settings_line, view.title, "Settings repeats the title");
    assert_eq!(
        view.help_url,
        help_page_url(env!("CARGO_PKG_VERSION")),
        "the view carries the release's help address"
    );
}

/// What:
/// `help_page_url` names the release tag and the help page path.
/// Why:
/// the design says the link names the release the app was built as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// helpPageUrl("0.1.21"); // "https://github.com/Aquaticats/Monochromatic/blob/music-player-v0.1.21/package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md"
/// ```
#[test]
fn the_help_address_names_the_release_tag_and_the_help_page() {
    let address: String = help_page_url("0.1.21");
    assert_eq!(
        address,
        "https://github.com/Aquaticats/Monochromatic/blob/music-player-v0.1.21/package/music-player/help/music-in-a-folder-the-player-cannot-write-to.md"
    );
}
