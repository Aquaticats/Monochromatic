//! The tests of the question whether a file system is mounted at a folder now.
//! Each test either asks the real kernel about a folder this machine has,
//! or hands in the answer a state a host cannot build without mounting something would give.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::{
    MountedNow,
    TheAnswerAProcessIsGiven,
    install_the_answer_about_mounts_now,
    is_a_file_system_mounted_there_now,
};
use crate::test_scratch::scratch;

/// What:
/// `fn a_folder(root: &Path, name: &str) -> PathBuf` is an ordinary folder under the test's own scratch folder,
/// which no file system of this machine is mounted at.
/// Why:
/// It is the shape an unmounted mount point has,
/// and the kernel's own answer about it is the one the rule needs about a reading that went stale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aFolder = (root: string, name: string): string => { const folder = join(root, name); mkdirSync(folder, { recursive: true }); return folder; };
/// ```
fn a_folder(
    root: &Path,
    name: &str,
) -> PathBuf {
    let folder: PathBuf = root.join(name);
    fs::create_dir_all(&folder).expect("the folder");
    return folder;
}

#[test]
fn the_kernel_answers_that_a_file_system_is_mounted_at_a_folder_this_machine_has_mounted() {
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::AsTheKernelAnswers);
    assert_eq!(
        is_a_file_system_mounted_there_now(Path::new("/proc")),
        MountedNow::Mounted,
        "every Linux has a file system mounted at /proc, and the pass needs that answer to keep judging a folder as mounted"
    );
}

#[test]
fn the_kernel_answers_that_no_file_system_is_mounted_at_an_ordinary_folder() {
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::AsTheKernelAnswers);
    let root = scratch();
    let folder: PathBuf = a_folder(root.path(), "an-ordinary-folder");
    assert_eq!(
        is_a_file_system_mounted_there_now(&folder),
        MountedNow::NotMounted,
        "a folder no file system is mounted at is what a mount point looks like once its file system left"
    );
}

#[test]
fn the_kernel_answers_that_no_file_system_is_mounted_at_a_folder_that_is_not_there() {
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::AsTheKernelAnswers);
    let root = scratch();
    let gone: PathBuf = a_folder(root.path(), "a-folder").join("that-is-not-there");
    assert_eq!(
        is_a_file_system_mounted_there_now(&gone),
        MountedNow::NotMounted,
        "a mount point whose own folder went with its dataset may not answer as mounted"
    );
}

#[test]
fn a_control_hands_in_the_folders_a_file_system_is_mounted_at_now() {
    let root = scratch();
    let mounted: PathBuf = a_folder(root.path(), "a-file-system-that-is-there");
    let left: PathBuf = a_folder(root.path(), "a-file-system-that-left");
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::OnlyThese(vec![mounted.clone()]));
    assert_eq!(
        is_a_file_system_mounted_there_now(&mounted),
        MountedNow::Mounted
    );
    assert_eq!(
        is_a_file_system_mounted_there_now(&left),
        MountedNow::NotMounted,
        "the folders a control did not name are the ones whose file system left"
    );
}
