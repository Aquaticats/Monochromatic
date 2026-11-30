//! The tests of the one rule:
//! which absences may be a file system that is not mounted.
//! Each test builds its state as a folder under this crate's scratch folder,
//! which needs no mount:
//! the mount point of a file system that is not mounted is an ordinary empty directory,
//! and the three readings are handed in through `install`,
//! because no test may write `/etc/fstab`,
//! mount anything,
//! or write the record of the mount points this account's own passes saw.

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
    WhyNotConfirmed,
    install,
};
use crate::test_scratch::scratch;

/// What:
/// `fn names(points: &[&Path]) -> DeclaredMounts` is a reading of a file that names these mount points.
/// Why:
/// Every test here builds the three readings from the state it made rather than from a file,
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

/// What:
/// `fn nothing() -> DeclaredMounts` is a reading that names no mount point,
/// which is what a file that is there and names nothing answers.
/// Why:
/// The tests that are about one fact hand the other two in as silences rather than as this machine's mounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothing = (): DeclaredMounts => names([]);
/// ```
fn nothing() -> DeclaredMounts {
    return names(&[]);
}

#[test]
fn a_path_under_an_empty_folder_that_is_no_mount_point_may_be_on_a_file_system_that_is_not_mounted() {
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let missing: PathBuf = mount_point.join("ws");
    install(MountTable::from_parts(nothing(), nothing(), nothing()));
    let absence: Absence = super::absence_of(&missing);
    assert_eq!(
        absence,
        Absence::MaybeNotMounted {
            folder: mount_point.clone(),
            why: WhyNotConfirmed::TheFolderHoldsNothing,
        },
        "an empty folder that no reading names is not proof that the path was deleted"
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
    install(MountTable::from_parts(nothing(), nothing(), nothing()));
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
    // install({ mounted: names([mountPoint]), declared: names([mountPoint]), remembered: names([mountPoint]) }); assert(absenceOf(join(mountPoint, 'ws')).kind === 'gone');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    install(MountTable::from_parts(
        names(&[&mount_point]),
        names(&[&mount_point]),
        names(&[&mount_point]),
    ));
    assert_eq!(super::absence_of(&mount_point.join("ws")), Absence::Gone);
}

#[test]
fn a_folder_a_pass_saw_mounted_keeps_an_absence_unconfirmed_when_it_holds_a_stray_file() {
    // What: a dataset is not mounted and something wrote into its empty mount point while it was away, so the folder holds an entry
    // and no file system is mounted there now.
    // Why: this is the state the second-pass read of `0.1.5-alpha.26` measured: every path under such a folder read as confirmed
    // gone, so a tree whose only evidence lay there went at the seven-day bar (Medium 2 of that read). The record of the mount points
    // a pass saw is the one fact that tells it from a folder a workspace was deleted from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(mountPoint, 'stray')); install({ mounted: names([]), declared: names([]), remembered: names([mountPoint]) }); assert(absenceOf(join(mountPoint, 'ws')).why === 'a-pass-saw-it-mounted');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(mount_point.join("cargo-cache")).expect("what was written while it was away");
    let missing: PathBuf = mount_point.join("ws");
    install(MountTable::from_parts(nothing(), nothing(), names(&[&mount_point])));
    let absence: Absence = super::absence_of(&missing);
    assert_eq!(
        absence,
        Absence::MaybeNotMounted {
            folder: mount_point.clone(),
            why: WhyNotConfirmed::APassSawItMounted,
        },
        "a folder a pass saw a file system mounted at is not read as gone while it holds strays"
    );
    assert!(!super::confirmed_gone(&missing));
    let why: String = absence.why_not_confirmed().unwrap_or_default();
    assert!(
        why.contains(&format!("{}", mount_point.display())) && why.contains("lean-mount-points"),
        "the sentence names the folder and the line a person removes when nothing will be mounted there again: {why}"
    );
}

#[test]
fn a_folder_a_register_names_keeps_an_absence_unconfirmed_however_much_it_holds() {
    // What: a row of `/etc/fstab` names a file system at this folder, and the mount table does not, so the file system is away.
    // Why: the register is a declaration that the folder holds a file system, and a strays test alone was what read this state as a
    // folder a workspace was deleted from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(mountPoint, 'lost+found')); install({ mounted: names([]), declared: names([mountPoint]), remembered: names([]) }); assert(absenceOf(join(mountPoint, 'ws')).why === 'a-register-names-it');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(mount_point.join("lost+found")).expect("an entry in the mount point");
    install(MountTable::from_parts(nothing(), names(&[&mount_point]), nothing()));
    assert_eq!(
        super::absence_of(&mount_point.join("ws")),
        Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::ARegisterNamesIt,
        }
    );
}

#[test]
fn a_mount_table_that_could_not_be_read_keeps_every_absence_unconfirmed() {
    // What: the file that says what is mounted could not be read, so no folder can be told from a mount point of a mounted file
    // system.
    // Why: a pass that read the silence as "nothing is mounted" would remove what a live file system holds, and the line says which
    // file it could not read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ mounted: { kind: 'not-read', why: '/proc/self/mountinfo: Permission denied' }, declared: names([]), remembered: names([]) }); assert(absenceOf(join(mountPoint, 'ws')).why === 'the-mount-table-could-not-be-read');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(mount_point.join("a-real-project")).expect("an entry that a mounted file system holds");
    install(MountTable::from_parts(
        DeclaredMounts::NotRead(String::from("/proc/self/mountinfo: Permission denied (os error 13)")),
        nothing(),
        nothing(),
    ));
    let absence: Absence = super::absence_of(&mount_point.join("ws"));
    assert_eq!(
        absence,
        Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::TheMountTableCouldNotBeRead,
        }
    );
    let notes: Vec<String> = super::reading_notes();
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].contains("/proc/self/mountinfo") && notes[0].contains("nothing is removed or retired on one"),
        "one line names the file and what the pass did without it: {notes:?}"
    );
}

#[test]
fn a_mount_record_that_could_not_be_read_keeps_every_absence_unconfirmed() {
    // What: the record of the mount points a pass saw could not be read, so no folder can be told from one a file system was mounted
    // at.
    // Why: the record is the only witness a file system that no register names leaves, and a pass that went on without it would
    // remove exactly what the record was kept for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ mounted: names([]), declared: names([]), remembered: { kind: 'not-read', why: 'lean-mount-points: Permission denied' } }); assert(absenceOf(join(mountPoint, 'ws')).why === 'the-record-could-not-be-read');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(mount_point.join("a-real-project")).expect("an entry a strays test would read past");
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        DeclaredMounts::NotRead(String::from("lean-mount-points: Permission denied (os error 13)")),
    ));
    assert_eq!(
        super::absence_of(&mount_point.join("ws")),
        Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::TheRecordCouldNotBeRead,
        }
    );
    let notes: Vec<String> = super::reading_notes();
    assert!(
        notes.iter().any(|note| {
            return note.contains("lean-mount-points");
        }),
        "one line names the record: {notes:?}"
    );
}

#[test]
fn a_path_whose_entry_is_there_is_present_whatever_the_table_says() {
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let there: PathBuf = mount_point.join("ws");
    fs::write(&there, "").expect("an entry at the path");
    install(MountTable::from_parts(nothing(), nothing(), nothing()));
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
    install(MountTable::from_parts(nothing(), nothing(), nothing()));
    assert_eq!(super::absence_of(&link), Absence::Present);
}

#[test]
fn a_path_whose_parent_is_a_regular_file_is_the_operating_system_s_own_answer_and_never_unconfirmed() {
    // What: a parent that is a regular file answers `ENOTDIR`, where the path is there and below it no folder is,
    // so the rule answers `Present` and no removal rests on it.
    // Why: the rule may only widen what is kept on an answer it read; a refusal is the operating system's own, and the name of the
    // control used to say `Gone` while its assertion said `Present` (the second-pass read of `0.1.5-alpha.26`).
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
    install(MountTable::from_parts(nothing(), nothing(), nothing()));
    assert_eq!(super::absence_of(&file.join("below")), Absence::Present);
}

#[test]
fn every_fact_that_leaves_an_absence_open_says_the_folder_and_what_a_person_does() {
    // What: each of the five facts has its own sentence, and every one of them names the folder and a thing to do.
    // Why: a reader who is told only "kept" cannot tell a dataset that is not mounted from a file deleted out of a mounted folder,
    // and the two ask different things of a person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const why of facts) { const sentence = { kind: 'maybe-not-mounted', folder, why }.whyNotConfirmed(); assert(sentence.includes(folder) || why.startsWith('the-')); assert(sentence.includes('mount it and run again') || sentence.includes('the next pass')); }
    // ```
    let folder: PathBuf = PathBuf::from("/a/folder/that/existed");
    for why in [
        WhyNotConfirmed::ARegisterNamesIt,
        WhyNotConfirmed::APassSawItMounted,
        WhyNotConfirmed::TheFolderHoldsNothing,
        WhyNotConfirmed::TheMountTableCouldNotBeRead,
        WhyNotConfirmed::TheRecordCouldNotBeRead,
    ] {
        let absence: Absence = Absence::MaybeNotMounted {
            folder: folder.clone(),
            why,
        };
        let sentence: String = absence.why_not_confirmed().expect("a sentence for every fact");
        let names_the_folder: bool = sentence.contains("/a/folder/that/existed");
        let qualifies_nothing: bool = matches!(
            why,
            WhyNotConfirmed::TheMountTableCouldNotBeRead | WhyNotConfirmed::TheRecordCouldNotBeRead
        );
        assert!(
            names_the_folder || qualifies_nothing,
            "{why:?} names the folder where a folder decides it: {sentence}"
        );
        assert!(
            sentence.contains("mount it and run again") || sentence.contains("the next pass reads"),
            "{why:?} says what a person does: {sentence}"
        );
        assert!(
            absence.may_be_an_unmounted_file_system(),
            "{why:?} is a state no removal rests on"
        );
    }
}
