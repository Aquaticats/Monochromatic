//! Tests of the path comparison;
//! they make folders of their own under the build folder and touch no trash.

use super::*;

/// An empty folder of this test's own below the package's build folder.
fn scratch_dir(tag: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/test-scratch")
        .join(format!("comparable-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("the scratch folder is created");
    return folder;
}

#[cfg(unix)]
#[test]
fn a_trash_item_recorded_under_the_real_folder_matches_a_path_through_a_symlink() {
    let base = scratch_dir("symlink");
    let real = base.join("real");
    std::fs::create_dir_all(&real).expect("the real folder is created");
    let link = base.join("link");
    std::os::unix::fs::symlink(&real, &link).expect("the symlink is created");
    // The trashed file no longer exists: only its folder does.
    let recorded = real.join("01 Another Xronixle.wav");
    let opened_through_link = link.join("01 Another Xronixle.wav");
    assert!(same_original_path(&recorded, &opened_through_link));
    assert!(same_original_path(&opened_through_link, &recorded));
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn a_different_file_name_or_folder_does_not_match() {
    let base = scratch_dir("different");
    let other = base.join("other");
    std::fs::create_dir_all(&other).expect("the other folder is created");
    assert!(!same_original_path(
        &base.join("a.wav"),
        &base.join("b.wav")
    ));
    assert!(!same_original_path(
        &base.join("a.wav"),
        &other.join("a.wav")
    ));
    std::fs::remove_dir_all(&base).ok();
}

#[test]
fn identical_paths_match_even_when_their_folder_is_gone() {
    let gone = PathBuf::from("/nonexistent-trash-test-folder/a.wav");
    assert!(same_original_path(&gone, &gone));
    assert!(!same_original_path(
        &gone,
        Path::new("/nonexistent-trash-test-folder/b.wav")
    ));
}
