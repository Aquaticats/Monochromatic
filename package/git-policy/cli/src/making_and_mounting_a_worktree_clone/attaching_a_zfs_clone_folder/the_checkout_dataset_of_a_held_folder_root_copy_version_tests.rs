//! What:
//!  Controls of the root-copy version reading and the sentences that name an old copy.
//! Why:
//!  A version comparison that read a final release as older than an alpha,
//!  or a sentence that told a person to make the mount shared again,
//!  would send them back to the state the next root run undoes,
//!  so each branch is judged on a line this test writes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(rootCopyIsOlderThanTheSharedCheckout(line)).toBe(true);
//! ```

use super::{
    FIRST_RELEASE_WITH_A_SHARED_CHECKOUT,
    ROOT_COPY_PATH,
    changeover_commands_sentence,
    old_root_copy_decline_sentence,
    old_root_copy_doctor_sentence,
    release_of_version_line,
    root_copy_is_older_than_the_shared_checkout,
    version_line_of,
};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::parse_mount_table;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::path::Path;
use std::path::PathBuf;

/// One private checkout mount written in the kernel's grammar.
fn a_private_checkout() -> crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts{
    let line: String =
        format!("48 31 0:42 / /work/checkout rw,relatime - zfs pool/home/checkout rw,xattr\n");
    return parse_mount_table(line.as_bytes())
        .pop()
        .expect("one checkout mount");
}

/// A release older than the shared checkout release by its alpha number is older.
#[test]
fn an_older_alpha_release_is_older_than_the_shared_checkout_release() {
    for word in ["0.6.1-alpha.0", "0.6.1-alpha.106", "0.6.1-alpha.109"] {
        let line: String = format!("monochromatic-git-policy-cli zfs-root {word}");
        assert!(
            root_copy_is_older_than_the_shared_checkout(line.as_str()),
            "{line}"
        );
    }
}

/// The threshold and every later or final release are not older.
#[test]
fn the_shared_checkout_release_and_later_ones_are_not_older() {
    for word in [
        FIRST_RELEASE_WITH_A_SHARED_CHECKOUT,
        "0.6.1-alpha.111",
        "0.6.1",
        "0.6.2-alpha.0",
        "0.7.0-alpha.0",
    ] {
        let line: String = format!("monochromatic-git-policy-cli zfs-root {word}");
        assert!(
            !root_copy_is_older_than_the_shared_checkout(line.as_str()),
            "{line}"
        );
    }
}

/// A line whose release cannot be read proves no old root copy.
#[test]
fn an_unreadable_version_line_proves_no_old_root_copy() {
    for line in [
        "",
        "not a release",
        "monochromatic-git-policy-cli zfs-root 0.6.1-beta.1",
        "0.6.1-alpha.x",
    ] {
        assert!(!root_copy_is_older_than_the_shared_checkout(line), "{line}");
    }
    assert_eq!(
        release_of_version_line("monochromatic-git-policy-cli zfs-root 0.6.1-alpha.106")
            .map(|found| return found.alpha),
        Some(Some(106))
    );
}

/// The version line is read from what the file prints with `--version`.
#[test]
fn the_version_line_is_read_from_the_files_own_answer() {
    let folder: PathBuf = fixture("root-copy-version-line");
    let program: PathBuf = folder.join("root-copy");
    let line: String = format!(
        "#!/bin/sh\nprintf '%s\\n' 'monochromatic-git-policy-cli zfs-root {FIRST_RELEASE_WITH_A_SHARED_CHECKOUT}'\n"
    );
    executable(program.as_path(), line.as_bytes());
    assert_eq!(
        version_line_of(program.as_path()).as_deref(),
        Some(
            format!("monochromatic-git-policy-cli zfs-root {FIRST_RELEASE_WITH_A_SHARED_CHECKOUT}")
                .as_str()
        )
    );
    assert_eq!(version_line_of(folder.join("missing").as_path()), None);
    remove(folder.as_path());
}

/// The decline sentence names the old root copy and never offers make-shared as the cure.
#[test]
fn the_decline_sentence_names_the_root_copy_and_the_changeover() {
    let mount = a_private_checkout();
    let checkout = Path::new("/work/checkout");
    let executable_path = Path::new("/release/monochromatic-git-policy-cli");
    let sentence: String = old_root_copy_decline_sentence(
        &mount,
        checkout,
        "monochromatic-git-policy-cli zfs-root 0.6.1-alpha.106",
        Some(executable_path),
    );
    assert!(sentence.contains("0.6.1-alpha.106"), "{sentence}");
    assert!(sentence.contains(ROOT_COPY_PATH), "{sentence}");
    assert!(sentence.contains("install --mode=0755"), "{sentence}");
    assert!(
        sentence.contains("write-boot-units --checkout"),
        "{sentence}"
    );
    assert!(sentence.contains("reload the manager"), "{sentence}");
    assert!(sentence.contains("mount --make-rshared"), "{sentence}");
    assert!(!sentence.contains("--make-shared"), "{sentence}");
    assert!(sentence.contains("/work/checkout"), "{sentence}");
}

/// The `doctor` sentence names the old root copy and never offers make-shared as the cure.
#[test]
fn the_doctor_sentence_names_the_root_copy_and_the_changeover() {
    let sentence: String = old_root_copy_doctor_sentence(
        Path::new("/work/checkout"),
        "private",
        "monochromatic-git-policy-cli zfs-root 0.6.1-alpha.106",
        Some(Path::new("/release/monochromatic-git-policy-cli")),
    );
    assert!(sentence.contains("0.6.1-alpha.106"), "{sentence}");
    assert!(sentence.contains("private"), "{sentence}");
    assert!(sentence.contains(ROOT_COPY_PATH), "{sentence}");
    assert!(sentence.contains("install --mode=0755"), "{sentence}");
    assert!(
        sentence.contains("write-boot-units --checkout"),
        "{sentence}"
    );
    assert!(sentence.contains("reload the manager"), "{sentence}");
    assert!(sentence.contains("mount --make-rshared"), "{sentence}");
    assert!(!sentence.contains("--make-shared"), "{sentence}");
}

/// The changeover commands quote a checkout whose path has a space.
#[test]
fn the_changeover_commands_quote_the_checkout_as_one_word() {
    let commands: String = changeover_commands_sentence(
        Path::new("/work/a checkout"),
        Some(Path::new("/release/monochromatic-git-policy-cli")),
    );
    assert!(commands.contains("'/work/a checkout'"), "{commands}");
}
