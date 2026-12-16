//! The pin report groups the original mount evidence by native path and cause.

/// The observations already returned by the mount reader.
use super::{
    Absence,
    PinScan,
    WhyNotConfirmed,
};
/// Build paths that cannot be mistaken for fields in a diagnostic.
use std::path::PathBuf;

/// Every reason has its own short description.
/// Keep the existing detailed explanation beside the grouped report.
#[test]
fn a_group_keeps_the_original_reason_and_quotes_the_folder_on_one_line() {
    let folder: PathBuf = PathBuf::from("folder: north\nsecond line");
    for (why, label) in [
        (WhyNotConfirmed::ARegisterNamesIt, "declared mount"),
        (WhyNotConfirmed::APassSawItMounted, "remembered mount"),
        (
            WhyNotConfirmed::AFileSystemLeftSinceThePassStarted,
            "mount lost during this pass at",
        ),
        (
            WhyNotConfirmed::AnAutomountPointNothingIsMountedOver,
            "automount without a mounted filesystem at",
        ),
        (WhyNotConfirmed::TheFolderHoldsNothing, "empty folder"),
        (WhyNotConfirmed::ALinkLeadsNowhere, "unresolved link at"),
        (WhyNotConfirmed::TheFolderIsNotThere, "unconfirmed folder"),
        (
            WhyNotConfirmed::TheMountTableCouldNotBeRead,
            "unreadable mount table for",
        ),
        (
            WhyNotConfirmed::TheRecordCouldNotBeRead,
            "unreadable mount record for",
        ),
    ] {
        let mut scan: PinScan = PinScan::new();
        let missing: Absence = Absence::MaybeNotMounted {
            folder: folder.clone(),
            why,
        };
        let detail: String = missing
            .why_not_confirmed()
            .expect("the original explanation");
        assert_eq!(scan.explain(&missing), detail);
        assert_eq!(scan.explain(&missing), detail);
        let (_, lines) = scan.finish();
        assert_eq!(
            lines,
            [format!("  2 pin checks blocked by {label} {folder:?}")]
        );
        assert_eq!(lines[0].lines().count(), 1);
    }
}

/// A folder can have two observations during the same pass.
/// The remaining count is the number of entries beyond the cutoff.
#[test]
fn a_change_in_the_observed_cause_creates_a_separate_entry() {
    let mut scan: PinScan = PinScan::new();
    for index in (1..=5).rev() {
        for why in [
            WhyNotConfirmed::TheFolderHoldsNothing,
            WhyNotConfirmed::APassSawItMounted,
        ] {
            let missing: Absence = Absence::MaybeNotMounted {
                folder: PathBuf::from(format!("root-{index}")),
                why,
            };
            let _detail: String = scan.explain(&missing);
        }
    }
    let (_, lines) = scan.finish();
    assert_eq!(lines.len(), 9);
    assert_eq!(lines[0], "  1 pin check blocked by empty folder \"root-1\"");
    assert_eq!(
        lines[1],
        "  1 pin check blocked by remembered mount \"root-1\""
    );
    assert_eq!(lines[8], "  2 more folder entries omitted");
}

/// A syntax error freezes retirement independently of any mount ambiguity.
#[test]
fn an_unreadable_file_alone_does_not_invent_a_blocked_mount() {
    let mut scan: PinScan = PinScan::new();
    assert!(scan.explain(&Absence::Present).is_empty());
    assert!(scan.explain(&Absence::Gone).is_empty());
    scan.result
        .not_read(std::path::Path::new("settings.toml"), "malformed settings");
    let (pins, lines) = scan.finish();
    assert!(lines.is_empty());
    assert_eq!(pins.files_not_read_count(), 1);
    assert!(
        pins.unread_reason()
            .expect("a hold")
            .contains("malformed settings")
    );
}
