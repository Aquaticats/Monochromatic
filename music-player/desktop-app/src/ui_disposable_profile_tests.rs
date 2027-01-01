//! A window of a test never reads or writes the configuration folder of whoever runs it.
//!
//! The macOS test step of the release workflow checks the same for the whole suite:
//! it fails when the runner's configuration folder exists after the tests.

#[test]
fn a_window_of_a_test_keeps_its_records_in_a_folder_of_its_own() {
    crate::ui_test_support::init_platform();
    let profile = music_player::identity::profile_folder().expect("a profile folder");
    assert!(
        profile.starts_with(crate::test_scratch::scratch_root()),
        "a window test would write {}",
        profile.display()
    );
}
