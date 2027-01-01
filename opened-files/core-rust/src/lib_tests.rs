//! Tests of the stand-in on systems without this session bus.

use super::*;
use std::path::PathBuf;

#[test]
fn a_start_without_a_bus_goes_on_alone_with_files_or_without_them() {
    let with_files = hand_over_or_serve(
        "dev.monochromatic.test",
        &[PathBuf::from("/music/a.flac")],
        false,
        STEP_BOUND,
    );
    assert!(matches!(with_files, Started::Alone), "with files");
    let without_files = hand_over_or_serve("dev.monochromatic.test", &[], false, STEP_BOUND);
    assert!(matches!(without_files, Started::Alone), "without files");
}

#[test]
fn the_holder_of_these_systems_holds_nothing() {
    let holder = Holder;
    holder.deliver_to(|_opened| {});
    holder.release_name();
}
