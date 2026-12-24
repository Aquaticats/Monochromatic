//! A test of the binary never reads or writes the configuration folder of whoever runs it.

#[test]
fn the_binarys_tests_keep_their_records_in_a_folder_of_their_own() {
    let profile = music_player::identity::profile_folder().expect("a profile folder");
    assert!(
        profile.starts_with(crate::test_scratch::scratch_root()),
        "the tests would write {}: the dev-dependency of this package on itself has to turn on disposable-profile",
        profile.display()
    );
}
