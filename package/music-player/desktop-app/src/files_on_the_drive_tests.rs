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
