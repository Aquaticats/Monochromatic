//! What is counted as open while a drive is being ejected.

use super::*;

/// The answer to an eject is given once the count is zero,
/// and reads the count once more.
/// An opening that is refused opens nothing,
/// so it must not be counted even for a moment:
/// it would be there when the count is read.
#[test]
fn a_refused_opening_is_never_counted() {
    crate::sweep_gate::SweepGate::shared().set_drive_leaving(true);
    let before: u64 = COUNTED_SO_FAR.load(Ordering::Acquire);
    let opened = Counted::<std::fs::File>::open(std::path::Path::new("fixture/seek.flac"));
    let after: u64 = COUNTED_SO_FAR.load(Ordering::Acquire);
    crate::sweep_gate::SweepGate::shared().set_drive_leaving(false);
    assert!(opened.is_err(), "nothing is opened while the drive leaves");
    assert_eq!(after, before, "the refused opening was counted");
}

/// What:
///     A quit refuses every new open,
///     file read and folder listing,
///     and none of them is counted as started.
/// Why:
///     the quit must stop the measuring before the drive does more kernel work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweepGate.close();
/// expect(countedFileOpen()).rejects.toThrow();
/// expect(countedSoFar()).toBe(before);
/// expect(readFolderListing()).toEqual({ folder: null });
/// ```
#[test]
fn a_quit_refuses_every_open_file_read_and_folder_listing() {
    // What: `reset_listing_counts` clears the test's listing counter before the positive control.
    // Why: the control proves the counter moves before the quit and stays still after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resetListingCounts();
    // ```
    crate::folder_listing::reset_listing_counts();
    let before_quit =
        crate::folder_listing::read_folder_listing(Path::new("fixture"), Path::new("fixture"));
    assert!(
        before_quit.folder.is_some(),
        "the fixture folder lists before the quit"
    );
    assert_eq!(
        crate::folder_listing::listed_folders(),
        1,
        "the control listing counted"
    );
    let counted_before: u64 = counted_so_far();
    // What: `close` raises the shared quit sign.
    // Why: the checks below all read it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // SweepGate.shared().close();
    // ```
    crate::sweep_gate::SweepGate::shared().close();
    let opened = Counted::<std::fs::File>::open(Path::new("fixture/tone.flac"));
    assert!(opened.is_err(), "no file opens after the quit");
    assert_eq!(
        counted_so_far(),
        counted_before,
        "the refused open was counted"
    );
    let after_quit =
        crate::folder_listing::read_folder_listing(Path::new("fixture"), Path::new("fixture"));
    assert!(
        after_quit.folder.is_none(),
        "no folder lists after the quit"
    );
    assert_eq!(
        after_quit.unanswered,
        [Path::new("fixture")],
        "it gave no answer, which is not the same as empty"
    );
    assert_eq!(
        crate::folder_listing::listed_folders(),
        1,
        "the refused listing counted"
    );
    let file = std::fs::File::open("fixture/tone.flac").expect("the fixture opens");
    let mut counted = Counted::new(file);
    let mut buffer = [0_u8; 8];
    let read = std::io::Read::read(&mut counted, &mut buffer);
    assert!(
        read.is_err(),
        "an open file refuses its next piece after the quit"
    );
}
