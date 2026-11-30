//! The tests of the one rule: which absences may be a file system that is not mounted.
//! Each test builds its state as a folder under this crate's scratch folder,
//! which needs no mount:
//! the mount point of a file system that is not mounted is an ordinary empty directory,
//! and the mount table and the register are handed in through `install`,
//! because no test may write `/etc/fstab` and no test may mount anything.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};

use super::{
    Absence,
    DeclaredMounts,
    MountTable,
    install,
};
use crate::test_scratch::scratch;

/// What:
/// `fn names(points: &[&Path]) -> DeclaredMounts` is a reading of a file that names these mount points.
/// Why:
/// Every test here builds the two readings from the state it made rather than from a file,
/// so the assertions are about the rule and not about this machine's mounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = (points: string[]): DeclaredMounts => ({ kind: 'names', names: points });
/// ```
fn names(points: &[&Path]) -> DeclaredMounts {
    return DeclaredMounts::Names(points.iter().map(|point| {
        return (*point).to_path_buf();
    }).collect());
}

#[test]
fn a_path_under_an_empty_folder_that_is_no_mount_point_may_be_on_a_file_system_that_is_not_mounted() {
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let missing: PathBuf = mount_point.join("ws");
    install(MountTable::from_parts(names(&[]), names(&[])));
    let absence: Absence = super::absence_of(&missing);
    assert_eq!(
        absence,
        Absence::MaybeNotMounted {
            folder: mount_point.clone(),
            declared: false,
        },
        "an empty folder that no mount table names is not proof that the path was deleted"
    );
    assert!(
        absence.why_not_confirmed().unwrap_or_default().contains(&format!("{}", mount_point.display()))
    );
    assert!(!super::confirmed_gone(&missing));
}

#[test]
fn a_path_under_a_folder_that_holds_anything_is_confirmed_gone() {
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(mount_point.join("other-project")).expect("something else in the folder");
    let missing: PathBuf = mount_point.join("ws");
    install(MountTable::from_parts(names(&[]), names(&[])));
    assert_eq!(super::absence_of(&missing), Absence::Gone);
    assert!(super::confirmed_gone(&missing));
}

#[test]
fn a_path_under_a_folder_that_is_a_mounted_mount_point_is_confirmed_gone() {
    // What: a file system that is mounted and empty answers about the paths under it exactly as one that is not mounted does, and
    // only the mount table tells the two apart.
    // Why: keeping every absence under an empty folder would keep a tree whose workspace was deleted from inside an empty dataset
    // for good.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ mounted: names([mountPoint]), declared: names([mountPoint]) }); assert(absenceOf(join(mountPoint, 'ws')).kind === 'gone');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    install(MountTable::from_parts(names(&[&mount_point]), names(&[&mount_point])));
    assert_eq!(super::absence_of(&mount_point.join("ws")), Absence::Gone);
}

#[test]
fn a_path_whose_entry_is_there_is_present_whatever_the_table_says() {
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let there: PathBuf = mount_point.join("ws");
    fs::write(&there, "").expect("an entry at the path");
    install(MountTable::from_parts(names(&[]), names(&[])));
    assert_eq!(super::absence_of(&there), Absence::Present);
}

#[test]
fn a_path_that_is_a_dangling_link_is_present_and_never_gone() {
    // What: a link that names nothing is an entry, and this rule is about the entry, never the link's target.
    // Why: a ledger that is a dangling link is a record that could not be read (Medium 3 of the second-pass read of `0.1.5-alpha.24`),
    // and a rule that followed the link would read it as an absent record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync('/nowhere', link); assert(absenceOf(link).kind === 'present');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let link: PathBuf = mount_point.join("ledger");
    symlink("/nowhere/at/all", &link).expect("a dangling link");
    install(MountTable::from_parts(names(&[]), names(&[])));
    assert_eq!(super::absence_of(&link), Absence::Present);
}

#[test]
fn a_path_whose_absence_cannot_be_read_at_all_is_gone_and_never_unconfirmed() {
    // What: a parent that is a regular file answers `ENOTDIR`, which is not absence, so the operating system's own answer decides and
    // this rule is never asked.
    // Why: the rule may only widen what is kept on evidence it read; a refusal is the operating system's answer and is already one the
    // caller keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(file, ''); assert(absenceOf(join(file, 'below')).kind === 'present');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let file: PathBuf = mount_point.join("afile");
    fs::write(&file, "").expect("a regular file");
    install(MountTable::from_parts(names(&[]), names(&[])));
    assert_eq!(super::absence_of(&file.join("below")), Absence::Present);
}

#[test]
fn a_register_that_names_the_folder_says_so_in_the_sentence() {
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    install(MountTable::from_parts(names(&[]), names(&[&mount_point])));
    let absence: Absence = super::absence_of(&mount_point.join("ws"));
    let why: String = absence.why_not_confirmed().unwrap_or_default();
    assert!(
        why.contains("a register of mounts names")
            && why.contains(&format!("{}", mount_point.display())),
        "the sentence names the register's mount point: {why}"
    );
    assert!(
        why.contains("mount it") && why.contains("delete what this line keeps"),
        "the sentence says both things a person can do: {why}"
    );
}

#[test]
fn a_register_that_could_not_be_read_is_reported_rather_than_read_as_a_file_that_names_nothing() {
    install(MountTable::from_parts(
        names(&[]),
        DeclaredMounts::NotRead(String::from("/etc/fstab: Permission denied (os error 13)")),
    ));
    assert_eq!(
        super::table().unread_reason(),
        Some("/etc/fstab: Permission denied (os error 13)")
    );
}
