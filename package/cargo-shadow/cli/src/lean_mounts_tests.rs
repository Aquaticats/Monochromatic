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

/// Imports the answer a control hands in for the kernel's question about a folder,
/// and the install that makes it this process's.
/// Why:
/// A file system unmounted while a pass runs is a state no control may build by mounting,
/// so the answer is handed in the way the three readings are.
use super::is_a_file_system_mounted_there_now::{
    TheAnswerAProcessIsGiven,
    install_the_answer_about_mounts_now,
};
/// Imports the record this tool keeps of the mount points a pass saw a file system mounted at its folders,
/// the name it is kept under,
/// its writer and its reader.
/// Why:
/// The three ways that record can be unreadable are three states of the file a pass writes,
/// so a control writes it with the writer and asks the reader what it makes of it,
/// rather than stating a reason of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MOUNT_RECORD_FILE_NAME, readApart, remember } from './remembered_mount_points.ts'
/// ```
use super::remembered_mount_points::{
    MOUNT_RECORD_FILE_NAME,
    read_apart,
    remember,
};
use super::{
    Absence,
    DeclaredMounts,
    MountTable,
    WhyNotConfirmed,
    install,
};
/// Imports the scratch folder a control works in,
/// and the answer a host that cannot build its schedule gets.
/// Why:
/// The third way is a mode,
/// and an account holding `CAP_DAC_OVERRIDE`, as root does, reads a file whatever its mode says,
/// so that control skips on such a host rather than asserting about a record this pass read whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch, skipOrFail } from './test_scratch.ts'
/// ```
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};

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
    return DeclaredMounts::Names(
        points
            .iter()
            .map(|point| {
                return (*point).to_path_buf();
            })
            .collect(),
    );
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
fn a_path_under_an_empty_folder_that_is_no_mount_point_may_be_on_a_file_system_that_is_not_mounted()
{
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
        absence
            .why_not_confirmed()
            .unwrap_or_default()
            .contains(&format!("{}", mount_point.display()))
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
fn a_hold_over_the_folders_a_reason_rests_on_opens_a_folder_that_is_there_and_skips_one_that_is_not()
 {
    // What: the removal holds one descriptor on every folder its reason rests on, and a folder that is not there answers no
    // descriptor rather than a refusal.
    // Why: the hold is what refuses an ordinary unmount of that file system for the span of the removal, and a folder that went
    // must not become a keep of its own: the look the removal takes just before its rename is what decides (issue 6856).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const there = mkdirSyncUnder(root, 'there'); const held = holdTheMountsAt([there, join(root, 'not-there')]); assert(held.length === 1); assert(fstat(held[0]) is a directory);
    // ```
    let root = scratch();
    let there: PathBuf = root.path().join("there");
    let not_there: PathBuf = root.path().join("not-there");
    fs::create_dir_all(&there).expect("the folder the reason rests on");
    let held: Vec<std::os::fd::OwnedFd> = super::hold_the_mounts_at(&[there.clone(), not_there]);
    assert_eq!(
        held.len(),
        1,
        "one descriptor for the folder that is there and none for the folder that is not"
    );
    assert!(
        fs::metadata(&there).expect("the folder").is_dir(),
        "the held folder is the folder the reason rests on"
    );
}

#[test]
fn a_gone_absence_rests_on_the_mount_point_the_table_names_above_it_and_on_no_other_folder() {
    // What: the mount table of this pass names a folder, the kernel says a file system is mounted at it now, and nothing names it in
    // the register or in the record, so the workspace below it is gone.
    // Why: this list is what a removal resting on that answer asks the kernel about once more just before its rename, and the folder
    // the register or the record names is a fact that keeps the tree already, so it is no mount point this answer stands on
    // (issue 6856).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mountPoint = mkdirSyncUnder(root, 'volume'); install({ mounted: names([mountPoint]), declared: names([mountPoint, join(root, 'registered')]), remembered: nothing() }); aFileSystemIsMountedAt([mountPoint]); assert(absenceOf(join(mountPoint, 'ws')).kind === 'gone'); assert.deepEqual(mountPointsAnAbsenceRestsOn(join(mountPoint, 'ws')), [mountPoint]);
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    let registered: PathBuf = root.path().join("registered");
    fs::create_dir_all(&mount_point).expect("the mount point");
    install(MountTable::from_parts(
        names(&[&mount_point]),
        names(&[&registered]),
        nothing(),
    ));
    a_file_system_is_mounted_at(&[&mount_point]);
    assert_eq!(super::absence_of(&mount_point.join("ws")), Absence::Gone);
    assert_eq!(
        super::mount_points_an_absence_rests_on(&mount_point.join("ws")),
        vec![mount_point.clone()],
        "the one folder the answer stands on is the table's own mount point"
    );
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
    fs::create_dir_all(mount_point.join("cargo-cache"))
        .expect("what was written while it was away");
    let missing: PathBuf = mount_point.join("ws");
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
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
    install(MountTable::from_parts(
        nothing(),
        names(&[&mount_point]),
        nothing(),
    ));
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
    fs::create_dir_all(mount_point.join("a-real-project"))
        .expect("an entry that a mounted file system holds");
    install(MountTable::from_parts(
        DeclaredMounts::NotRead(String::from(
            "/proc/self/mountinfo: Permission denied (os error 13)",
        )),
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
        notes[0].contains("/proc/self/mountinfo")
            && notes[0].contains("nothing is removed or retired on one"),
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
    fs::create_dir_all(mount_point.join("a-real-project"))
        .expect("an entry a strays test would read past");
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        DeclaredMounts::NotRead(String::from(
            "lean-mount-points: Permission denied (os error 13)",
        )),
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
fn a_path_whose_parent_is_a_regular_file_is_the_operating_system_s_own_answer_and_never_unconfirmed()
 {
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
    // What: each fact has its own sentence, and every one of them names the folder and a thing to do.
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
        WhyNotConfirmed::AnAutomountPointNothingIsMountedOver,
        WhyNotConfirmed::TheFolderHoldsNothing,
        WhyNotConfirmed::ALinkLeadsNowhere,
        WhyNotConfirmed::TheFolderIsNotThere,
        WhyNotConfirmed::TheMountTableCouldNotBeRead,
        WhyNotConfirmed::TheRecordCouldNotBeRead,
    ] {
        let absence: Absence = Absence::MaybeNotMounted {
            folder: folder.clone(),
            why,
        };
        let sentence: String = absence
            .why_not_confirmed()
            .expect("a sentence for every fact");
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
            sentence.contains("mount it and run again")
                || sentence.contains("mount the file system and run again")
                || sentence.contains("start the daemon that answers for that point and run again")
                || sentence.contains("the next pass reads"),
            "{why:?} says what a person does: {sentence}"
        );
        assert!(
            absence.may_be_an_unmounted_file_system(),
            "{why:?} is a state no removal rests on"
        );
    }
    // What: the empty folder is the one fact whose remedy is the folder itself: removing it is what lifts the keep, and what the line keeps is
    // not what a person removes.
    // Why: the sentence told a person to "delete what this line keeps", which on this account named every dated nightly while the empty folder
    // that froze them kept its place (Medium 5 of the second-pass read of `0.1.5-alpha.27`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sentence = { kind: 'maybe-not-mounted', folder, why: 'the-folder-holds-nothing' }.whyNotConfirmed(); assert(sentence.includes('remove that empty folder') && sentence.includes('reads the file it held as absent'));
    // ```
    let empty: String = Absence::MaybeNotMounted {
        folder,
        why: WhyNotConfirmed::TheFolderHoldsNothing,
    }
    .why_not_confirmed()
    .expect("a sentence for the empty folder");
    assert!(
        empty.contains("remove that empty folder")
            && empty.contains("reads the file it held as absent"),
        "the remedy names the folder a person removes and what the next pass then reads: {empty}"
    );
}

//region The mount point is the fact, wherever it stands above the missing path

/// What:
/// `fn stray_below(mount_point: &Path, folders: &[&str]) -> PathBuf` builds a folder that holds one stray file,
/// which is what something writes into a bare mount point while its file system is away.
/// Why:
/// Every state of this region differs from the next only in where that folder stands,
/// so the state is one helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const strayBelow = (mountPoint: string, folders: string[]): string => { const folder = join(mountPoint, ...folders); mkdirSync(folder, { recursive: true }); writeFileSync(join(folder, 'cargo-cache'), ''); return folder; };
/// ```
fn stray_below(
    mount_point: &Path,
    folders: &[&str],
) -> PathBuf {
    let mut folder: PathBuf = mount_point.to_path_buf();
    for name in folders {
        folder = folder.join(name);
    }
    fs::create_dir_all(&folder).expect("what was written while the file system was away");
    fs::write(folder.join("cargo-cache"), "").expect("an entry in the stray folder");
    return folder;
}

#[test]
fn a_recorded_mount_point_under_a_stray_folder_keeps_an_absence_unconfirmed() {
    // What: the record names the mount point, the mount point holds a stray folder, and the missing workspace lies in that stray folder.
    // Why: the deepest folder that is there is the stray one, which no fact names, and a rule that asks only about it reads the absence as
    // gone and removes the tree under a file system that is away
    // (Medium 2 of the second-pass read of `0.1.5-alpha.27`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stray = strayBelow(mountPoint, ['a']); install({ mounted: names([]), declared: names([]), remembered: names([mountPoint]) }); assert(absenceOf(join(stray, 'ws')) === MaybeNotMounted(mountPoint, APassSawItMounted));
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let stray: PathBuf = stray_below(&mount_point, &["a"]);
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(
        super::absence_of(&stray.join("ws")),
        Absence::MaybeNotMounted {
            folder: mount_point.clone(),
            why: WhyNotConfirmed::APassSawItMounted,
        },
        "the mount point is the fact, not the folder the pass happens to stop at"
    );
    assert!(!super::confirmed_gone(&stray.join("ws")));
}

#[test]
fn a_recorded_mount_point_several_folders_above_a_stray_folder_keeps_an_absence_unconfirmed() {
    // What: the same state with three folders between the mount point and the workspace.
    // Why: what a build recreates below a mount point is as deep as the workspace it builds in, so one folder is not the shape to hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stray = strayBelow(mountPoint, ['a']); install({ mounted: names([]), declared: names([]), remembered: names([mountPoint]) }); assert(absenceOf(join(stray, 'b/c/ws')).why === 'a-pass-saw-it-mounted');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let stray: PathBuf = stray_below(&mount_point, &["a"]);
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(
        super::absence_of(&stray.join("b").join("c").join("ws")),
        Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::APassSawItMounted,
        }
    );
}

#[test]
fn a_registered_mount_point_above_a_stray_folder_keeps_an_absence_unconfirmed() {
    // What: the register names the mount point and the record is empty.
    // Why: a row of `/etc/fstab` is the same fact as a line of the record, and the folder it names is as often above the path as it is at it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stray = strayBelow(mountPoint, ['a']); install({ mounted: names([]), declared: names([mountPoint]), remembered: names([]) }); assert(absenceOf(join(stray, 'ws')).why === 'a-register-names-it');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let stray: PathBuf = stray_below(&mount_point, &["a"]);
    install(MountTable::from_parts(
        nothing(),
        names(&[&mount_point]),
        nothing(),
    ));
    assert_eq!(
        super::absence_of(&stray.join("ws")),
        Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::ARegisterNamesIt,
        }
    );
}

#[test]
fn a_recorded_mount_point_that_is_not_there_at_all_keeps_an_absence_below_it_unconfirmed() {
    // What: the record names a mount point whose own folder was removed with the dataset, and a folder above it holds a stray.
    // Why: a mount point that is not there at all reads as gone, and the record is the only file that still names it
    // (`0.1.5-alpha.26`'s second-pass read recorded that state as one the rule could not cover).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stray = strayBelow(parent, ['a']); install({ mounted: names([]), declared: names([]), remembered: names([join(parent, 'volume')]) }); assert(absenceOf(join(parent, 'volume/ws')).folder === join(parent, 'volume'));
    // ```
    let root = scratch();
    let parent: PathBuf = root.path().join("datasets");
    let mount_point: PathBuf = parent.join("volume");
    // What: the folder that is there holds a stray, so nothing about it alone says a file system is missing above it.
    // Why: with an empty parent this state would be kept by the empty-folder arm and the test would hold nothing about the record.
    fs::create_dir_all(&parent).expect("the folder above the mount point");
    fs::write(parent.join("cargo-cache"), "").expect("an entry beside the mount point");
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(
        super::absence_of(&mount_point.join("ws")),
        Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::APassSawItMounted,
        },
        "the record still names a mount point whose own folder went with the dataset"
    );
}

#[test]
fn an_entry_under_a_recorded_mount_point_nothing_is_mounted_at_is_not_present() {
    // What: the mount point holds a folder a build recreated, and that folder is itself the path the pass asks about.
    // Why: a bare mount point is an ordinary folder that is there, so an entry in it answered `Present` and a build base whose dataset was
    // away was judged by what had been written into it with no file system behind it
    // (Medium 1 of the second-pass read of `0.1.5-alpha.27`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(mountPoint, 'toolchain')); install({ mounted: names([]), declared: names([]), remembered: names([mountPoint]) }); assert(absenceOf(join(mountPoint, 'toolchain')) === MaybeNotMounted(mountPoint, APassSawItMounted));
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    let toolchain: PathBuf = mount_point.join("toolchain");
    fs::create_dir_all(&toolchain).expect("a folder something recreated in the bare mount point");
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(
        super::absence_of(&toolchain),
        Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::APassSawItMounted,
        }
    );
}

#[test]
fn a_mounted_folder_above_a_stray_folder_is_still_a_folder_a_workspace_was_deleted_from() {
    // What: the mount point answers in the mount table, so its file system is there and the stray folder below it stands on it.
    // Why: the widened rule may only keep what it cannot prove unwanted, and the state it was written for must still be judged: this is the
    // control that shows an absence under a mounted file system is still confirmed gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stray = strayBelow(mountPoint, ['a']); install({ mounted: names([mountPoint]), declared: names([]), remembered: names([mountPoint]) }); assert(absenceOf(join(stray, 'ws')).kind === 'gone');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let stray: PathBuf = stray_below(&mount_point, &["a"]);
    install(MountTable::from_parts(
        names(&[&mount_point]),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(super::absence_of(&stray.join("ws")), Absence::Gone);
    assert!(super::confirmed_gone(&stray.join("ws")));
}

#[test]
fn a_folder_that_is_there_is_a_file_system_nothing_is_mounted_at_when_a_pass_saw_it_mounted() {
    // What: the question about a folder that is there answers the record, the table it could not read and the record it could not read,
    // and answers nothing when the folder is a mount point of the table now.
    // Why: the build base is such a folder, and asking whether an entry is there said nothing about the file system meant to hold it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ mounted: names([]), declared: names([]), remembered: names([mountPoint]) }); assert(fileSystemNotMountedAt(mountPoint).folder === mountPoint);
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(mount_point.join("toolchain"))
        .expect("the mount point holds what a build wrote into it");
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(
        super::absent_file_system_at(&mount_point),
        Some(Absence::MaybeNotMounted {
            folder: mount_point.clone(),
            why: WhyNotConfirmed::APassSawItMounted,
        })
    );
    assert_eq!(
        super::absent_file_system_at(&mount_point.join("toolchain")),
        Some(Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::APassSawItMounted,
        }),
        "a folder below the mount point is judged by the same question"
    );
}

#[test]
fn a_folder_that_is_a_mount_point_of_a_file_system_mounted_now_is_no_absent_file_system() {
    // What: the control of the question above: a folder the mount table names is mounted, so nothing is absent about its file system.
    // Why: a rule that kept every base would never retire a nightly on a machine whose base is mounted and in use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ mounted: names([mountPoint]), declared: names([]), remembered: names([mountPoint]) }); assert(fileSystemNotMountedAt(mountPoint) === undefined);
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    install(MountTable::from_parts(
        names(&[&mount_point]),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(super::absent_file_system_at(&mount_point), None);
}

#[test]
fn a_record_this_pass_could_not_read_answers_the_question_about_a_folder_that_is_there() {
    // What: the record an earlier pass kept could not be read, and the folder is there.
    // Why: a folder that is there is answered before that reading is reached by the rule about a missing path, so the question about the
    // build base has to ask it itself; a pass that did not would retire a nightly on a record it could not read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ mounted: names([]), declared: names([]), remembered: { kind: 'not-read', why: 'denied' } }); assert(fileSystemNotMountedAt(mountPoint).why === 'the-record-could-not-be-read');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        DeclaredMounts::NotRead(String::from(
            "lean-mount-points: Permission denied (os error 13)",
        )),
    ));
    assert_eq!(
        super::absent_file_system_at(&mount_point),
        Some(Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::TheRecordCouldNotBeRead,
        })
    );
}

#[test]
fn a_mount_table_this_pass_could_not_read_answers_the_question_about_a_folder_that_is_there() {
    // What: the table of the file systems mounted in this process could not be read, and the folder is there.
    // Why: the same silence as the record's, and the stronger one: with no table no folder can be told from a mount point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ mounted: { kind: 'not-read', why: 'denied' }, declared: names([]), remembered: names([]) }); assert(fileSystemNotMountedAt(mountPoint).why === 'the-mount-table-could-not-be-read');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    install(MountTable::from_parts(
        DeclaredMounts::NotRead(String::from(
            "/proc/self/mountinfo: Permission denied (os error 13)",
        )),
        nothing(),
        nothing(),
    ));
    assert_eq!(
        super::absent_file_system_at(&mount_point),
        Some(Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::TheMountTableCouldNotBeRead,
        })
    );
}

//endregion

//region A path reached under another spelling than the mount table's

/// What:
/// `fn symlinked(root: &Path, name: &str, target: &Path) -> PathBuf` makes a symbolic link to `target` under `root` and answers
/// the link's own path.
/// Why:
/// A spelling the mount table does not use is what a person makes with a link,
/// and the fixture of this region reaches a mount point only that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const symlinked = (root: string, name: string, target: string): string => { const link = join(root, name); symlinkSync(target, link); return link; };
/// ```
fn symlinked(
    root: &Path,
    name: &str,
    target: &Path,
) -> PathBuf {
    let link: PathBuf = root.join(name);
    symlink(target, &link).expect("a link to the folder");
    return link;
}

#[test]
fn a_mount_point_a_pass_saw_mounted_keeps_a_tree_reached_through_a_link_to_it() {
    // What: a state file names the folder a file system was mounted at, something wrote a stray into it, and the workspace is
    // reached through a symbolic link standing beside it, so the path the rule is asked about is spelled another way.
    // Why: the record keeps the spelling the mount table gave it, so a path under another spelling was matched with no line of it,
    // and the folder that held the workspace was read as a folder the workspace was deleted from: the tree went at the seven-day bar
    // (Low 3 of the second-pass read of `0.1.5-alpha.27`, which left it because the direction is keep, and the third reader's Medium 3,
    // where the same miss stands over a mount point that holds strays and the direction is removal).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(mountPoint, 'cargo-cache')); const link = symlinked(root, 'link', mountPoint); install({ mounted: names([]), declared: names([]), remembered: names([mountPoint]) }); assert(absenceOf(join(link, 'ws')) === MaybeNotMounted(mountPoint, 'a-pass-saw-it-mounted'));
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(mount_point.join("cargo-cache"))
        .expect("what was written while it was away");
    let link: PathBuf = symlinked(root.path(), "link", &mount_point);
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(
        super::absence_of(&link.join("ws")),
        Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::APassSawItMounted,
        },
        "the record names the mount point, and the path reaches it through a link"
    );
    assert!(!super::confirmed_gone(&link.join("ws")));
}

#[test]
fn a_mount_point_a_pass_saw_mounted_keeps_a_missing_workspace_reached_through_a_link_to_it() {
    // What: the same two folders, and the folder the workspace was in is itself gone, so the deepest folder that is there is the
    // mount point reached through the link.
    // Why: an absence under a mount point whose own folder went with its dataset reads as gone unless a line names the folder,
    // and a line that names it under the table's spelling may only be found when the spellings are matched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const link = symlinked(root, 'link', mountPoint); install({ mounted: names([]), declared: names([]), remembered: names([mountPoint]) }); assert(absenceOf(join(link, 'ws', 'below')) === MaybeNotMounted(mountPoint, 'a-pass-saw-it-mounted'));
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let link: PathBuf = symlinked(root.path(), "link", &mount_point);
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(
        super::absence_of(&link.join("ws").join("below")),
        Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::APassSawItMounted,
        }
    );
}

#[test]
fn a_mount_point_a_pass_saw_mounted_is_judged_the_same_however_the_folder_above_it_is_spelled() {
    // What: the question about a folder that is there, asked about the mount point under its own spelling and under a link to it.
    // Why: the build base is asked that question before any ledger is read, and a base a person configured through a link would
    // otherwise be judged by what was written into the bare mount point while its file system was away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const link = symlinked(root, 'link', mountPoint); install({ mounted: names([]), declared: names([]), remembered: names([mountPoint]) }); assert(fileSystemNotMountedAt(link)?.folder === mountPoint);
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(mount_point.join("toolchain")).expect("what a build wrote into it");
    let link: PathBuf = symlinked(root.path(), "link", &mount_point);
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(
        super::absent_file_system_at(&link),
        Some(Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::APassSawItMounted,
        })
    );
}

#[test]
fn a_link_that_leads_nowhere_keeps_the_absence_under_it() {
    // What: an entry that is a symbolic link whose target is not there, and a path asked about below it.
    // Why: an unmounted file system whose mount point went with its dataset leaves a link that leads nowhere, and reading it as
    // `Gone` removed what lies below it on no reading of the mount table, the register or the record at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync('/nowhere/build', join(root, 'link')); install({ mounted: names([]), declared: names([]), remembered: names([]) }); assert(absenceOf(join(link, 'ws')).why === 'a-link-leads-nowhere');
    // ```
    let root = scratch();
    let link: PathBuf = root.path().join("link");
    symlink("/nowhere/to/a/build/folder", &link).expect("a link that leads nowhere");
    install(MountTable::from_parts(nothing(), nothing(), nothing()));
    let absence: Absence = super::absence_of(&link.join("ws"));
    assert_eq!(
        absence,
        Absence::MaybeNotMounted {
            folder: link.clone(),
            why: WhyNotConfirmed::ALinkLeadsNowhere,
        },
        "a link that leads nowhere is not the operating system's answer that the folder was deleted"
    );
    assert!(!super::confirmed_gone(&link.join("ws")));
    let why: String = absence.why_not_confirmed().unwrap_or_default();
    assert!(
        why.contains(&format!("{}", link.display()))
            && why.contains("leads nowhere")
            && why.contains("remove that link"),
        "the sentence names the link, what it does, and what a person does about it: {why}"
    );
}

#[test]
fn a_folder_the_mount_table_names_is_gone_however_the_path_reaches_it() {
    // What: the control of the two arms above: the file system is mounted now, so what is missing below it is missing, and the
    // answer does not change because the path comes through a link.
    // Why: a rule that kept every absence under a link would never remove a tree from a mounted dataset that a person reaches
    // through one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(mountPoint, 'a-stray')); const link = symlinked(root, 'link', mountPoint); install({ mounted: names([mountPoint]), declared: names([]), remembered: names([mountPoint]) }); assert(absenceOf(join(link, 'ws')).kind === 'gone');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(mount_point.join("a-stray")).expect("a stray folder on the mounted dataset");
    let link: PathBuf = symlinked(root.path(), "link", &mount_point);
    install(MountTable::from_parts(
        names(&[&mount_point]),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(super::absence_of(&link.join("ws")), Absence::Gone);
    assert!(super::confirmed_gone(&link.join("ws")));
}

#[test]
fn a_mount_point_a_pass_saw_mounted_keeps_a_workspace_reached_through_a_link_to_a_folder_below_it()
{
    // What: the record names the mount point, something wrote a stray folder into the bare mount point, and the workspace is
    // reached through a link that points at that stray folder rather than at the mount point itself.
    // Why: the folder a link leads to is matched with the record's line, but the folders above that target are on another branch
    // of the tree than the folders the path spells, so a walk of the spelled folders alone never meets the mount point and the
    // absence read as gone while the file system was away (H-2 of the second-pass read of `0.1.5-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stray = strayBelow(mountPoint, ['cache']); const link = symlinked(root, 'link', stray); install({ mounted: names([]), declared: names([]), remembered: names([mountPoint]) }); assert(absenceOf(join(link, 'ws')) === MaybeNotMounted(mountPoint, 'a-pass-saw-it-mounted'));
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let stray: PathBuf = stray_below(&mount_point, &["cache"]);
    let link: PathBuf = symlinked(root.path(), "link", &stray);
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
    let absence: Absence = super::absence_of(&link.join("ws"));
    assert_eq!(
        absence,
        Absence::MaybeNotMounted {
            folder: mount_point.clone(),
            why: WhyNotConfirmed::APassSawItMounted,
        },
        "a folder a link leads to is under the folders above it, and the mount point stands among them"
    );
    assert!(!super::confirmed_gone(&link.join("ws")));
}

#[test]
fn a_mount_point_a_pass_saw_mounted_keeps_a_workspace_reached_through_a_chain_of_two_links() {
    // What: the same state, and the workspace is reached through a link to a link to the stray folder below the mount point.
    // Why: the path a pass is handed resolves through every link along it, so one link is not the shape to hold.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stray = strayBelow(mountPoint, ['cache']); const first = symlinked(root, 'first', stray); const second = symlinked(root, 'second', first); install({ mounted: names([]), declared: names([]), remembered: names([mountPoint]) }); assert(absenceOf(join(second, 'ws')) === MaybeNotMounted(mountPoint, 'a-pass-saw-it-mounted'));
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let stray: PathBuf = stray_below(&mount_point, &["cache"]);
    let first: PathBuf = symlinked(root.path(), "first", &stray);
    let second: PathBuf = symlinked(root.path(), "second", &first);
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(
        super::absence_of(&second.join("ws")),
        Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::APassSawItMounted,
        }
    );
}

#[test]
fn a_build_base_a_pass_saw_mounted_is_kept_when_a_link_to_a_folder_below_the_mount_point_names_it()
{
    // What: the configured build base is spelled through a link to a folder below the recorded mount point.
    // Why: the base is asked about before any ledger is read, and a base a person configured through such a link was judged by
    // what a build wrote into the bare mount point while the file system was away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stray = strayBelow(mountPoint, ['cache']); const link = symlinked(root, 'link', stray); install({ mounted: names([]), declared: names([]), remembered: names([mountPoint]) }); assert(fileSystemNotMountedAt(link)?.folder === mountPoint);
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let stray: PathBuf = stray_below(&mount_point, &["cache"]);
    let link: PathBuf = symlinked(root.path(), "link", &stray);
    install(MountTable::from_parts(
        nothing(),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(
        super::absent_file_system_at(&link),
        Some(Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::APassSawItMounted,
        })
    );
}

#[test]
fn a_folder_below_a_mounted_mount_point_is_gone_however_the_path_reaches_it() {
    // What: the control of the three arms above: the same link to the same stray folder below the same mount point, and the file
    // system is mounted there now.
    // Why: a walk that meets the folders above the link's target must still pass over a folder the mount table names, or every
    // path under a mounted dataset reached through a link would keep a tree that was deleted from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stray = strayBelow(mountPoint, ['cache']); const link = symlinked(root, 'link', stray); install({ mounted: names([mountPoint]), declared: names([]), remembered: names([mountPoint]) }); assert(absenceOf(join(link, 'ws')).kind === 'gone');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let stray: PathBuf = stray_below(&mount_point, &["cache"]);
    let link: PathBuf = symlinked(root.path(), "link", &stray);
    install(MountTable::from_parts(
        names(&[&mount_point]),
        nothing(),
        names(&[&mount_point]),
    ));
    assert_eq!(super::absence_of(&link.join("ws")), Absence::Gone);
    assert!(super::confirmed_gone(&link.join("ws")));
}

#[test]
fn a_chain_of_two_links_that_leads_nowhere_keeps_the_absence_under_it() {
    // What: two links, the second leading to the first and the first to a folder that is not there, and a path below the second.
    // Why: a link whose target is not there is the state a mount point leaves when it went with its dataset, and the walk of the
    // folders a path reaches must not read it as the kernel's answer that a folder was deleted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nowhere = join(root, 'nowhere'); const first = symlinked(root, 'first', nowhere); const second = symlinked(root, 'second', first); install({ mounted: names([]), declared: names([]), remembered: names([]) }); assert(absenceOf(join(second, 'ws')).why === 'a-link-leads-nowhere');
    // ```
    let root = scratch();
    let nowhere: PathBuf = root.path().join("nowhere");
    let first: PathBuf = symlinked(root.path(), "first", &nowhere);
    let second: PathBuf = symlinked(root.path(), "second", &first);
    install(MountTable::from_parts(nothing(), nothing(), nothing()));
    assert_eq!(
        super::absence_of(&second.join("ws")),
        Absence::MaybeNotMounted {
            folder: second.clone(),
            why: WhyNotConfirmed::ALinkLeadsNowhere,
        }
    );
    assert!(!super::confirmed_gone(&second.join("ws")));
}

#[test]
fn a_folder_that_is_no_mount_point_and_holds_entries_is_still_gone_through_a_link() {
    // What: the second control: a plain folder holding entries, reached through a link, keeps nothing.
    // Why: matching spellings must not turn every link into a keep, and a workspace deleted from a real folder is removed whether
    // the run reached the folder directly or through a link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(plain, 'other')); const link = symlinked(root, 'link', plain); install({ mounted: names([]), declared: names([]), remembered: names([]) }); assert(absenceOf(join(link, 'ws')).kind === 'gone');
    // ```
    let root = scratch();
    let plain: PathBuf = root.path().join("plain");
    fs::create_dir_all(plain.join("other")).expect("another project's folder");
    let link: PathBuf = symlinked(root.path(), "link", &plain);
    install(MountTable::from_parts(nothing(), nothing(), nothing()));
    assert_eq!(super::absence_of(&link.join("ws")), Absence::Gone);
}

//endregion

//endregion

//region A folder a pass asks about that is not there at all

#[test]
fn a_build_base_whose_own_folder_is_not_there_may_be_a_file_system_that_is_away() {
    // What: the question about a folder that is there, asked about a folder that is not there at all and that no register and no line
    // of the record names.
    // Why: a build base whose own folder went with its dataset is that state, and its ledgers are out of reach rather than empty, so
    // the nightly one of them pins was retired with no line about the base
    // (the third reader's Medium 3 on `0.1.5-alpha.28`, and the state the README names as a mount point whose folder went with its
    // dataset and that no line of the record names).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ mounted: names([]), declared: names([]), remembered: names([]) }); assert(fileSystemNotMountedAt(join(root, 'away-base'))?.why === 'the-folder-is-not-there');
    // ```
    let root = scratch();
    fs::create_dir_all(root.path().join("other"))
        .expect("a folder beside the base that was never one");
    fs::write(root.path().join("other").join("something"), "").expect("an entry of it");
    let base: PathBuf = root.path().join("away-base");
    install(MountTable::from_parts(nothing(), nothing(), nothing()));
    let absence: Option<Absence> = super::absent_file_system_at(&base);
    assert_eq!(
        absence,
        Some(Absence::MaybeNotMounted {
            folder: base.clone(),
            why: WhyNotConfirmed::TheFolderIsNotThere,
        })
    );
    let why: String = absence
        .and_then(|found| {
            return found.why_not_confirmed();
        })
        .unwrap_or_default();
    assert!(
        why.contains(&format!("{}", base.display())) && why.contains("not there at all"),
        "the sentence names the base and the state: {why}"
    );
}

#[test]
fn a_folder_that_is_there_and_that_nothing_names_is_no_absent_file_system() {
    // What: the control of the state above: the same question about a folder that is there, with nothing naming it.
    // Why: a rule that kept every base would never retire a nightly on a machine whose build folder is a plain folder, and the
    // question above was only widened for the folder that is not there at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(base); writeFileSync(join(base, 'x'), ''); install({ mounted: names([]), declared: names([]), remembered: names([]) }); assert(fileSystemNotMountedAt(base) === undefined);
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("away-base");
    fs::create_dir_all(&base).expect("a folder that is there");
    fs::write(base.join("something"), "").expect("an entry of it");
    install(MountTable::from_parts(nothing(), nothing(), nothing()));
    assert_eq!(super::absent_file_system_at(&base), None);
}

//endregion

//region A file system that left while the pass ran

/// What:
/// `install` for the state issue 6842 names,
/// where the table this pass read named the mount points and no file system is mounted at any of them now.
/// Why:
/// The readings are handed in as every control here hands them in,
/// and the one fact a pass learns by asking the kernel again is handed in too,
/// because a control may not mount anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aFileSystemLeftAtAll = (): void => installTheAnswerAboutMountsNow({ kind: 'only-these', mounted: [] });
/// ```
fn a_file_system_left_at(mounted_now: &[&Path]) {
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::OnlyThese(
        mounted_now
            .iter()
            .map(|folder| {
                return (*folder).to_path_buf();
            })
            .collect(),
    ));
}

#[test]
fn a_folder_the_table_named_and_no_file_system_is_mounted_at_now_keeps_the_absence_under_it() {
    // What: the pass read its table while a file system was mounted at the folder, and the file system has left since, so the folder
    // that held the missing workspace is no longer the root of a mount.
    // Why: the arm that answered `Gone` rested on a reading taken when the pass started, and a workspace whose file system is away is
    // not a workspace that was deleted (H-1 of the second-pass read of `0.1.5-alpha.30`, issue 6842).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ mounted: names([mountPoint]), declared: names([]), remembered: names([mountPoint]) }); aFileSystemLeftAt([]); assert(absenceOf(join(mountPoint, 'ws')) === MaybeNotMounted(mountPoint, AFileSystemLeftSinceThePassStarted));
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    install(MountTable::from_parts(
        names(&[&mount_point]),
        nothing(),
        names(&[&mount_point]),
    ));
    a_file_system_left_at(&[]);
    assert_eq!(
        super::absence_of(&mount_point.join("ws")),
        Absence::MaybeNotMounted {
            folder: mount_point.clone(),
            why: WhyNotConfirmed::AFileSystemLeftSinceThePassStarted,
        }
    );
    assert!(!super::confirmed_gone(&mount_point.join("ws")));
}

#[test]
fn a_mount_point_the_table_named_several_folders_above_the_workspace_keeps_the_absence_under_it() {
    // What: the same state with a stray folder written into the bare mount point while the file system was away.
    // Why: the walk over the folders above a path is the other place that stepped over a folder the table named as mounted, and a
    // mend that answered only the nearest existing folder would leave this state removing the tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stray = strayBelow(mountPoint, ['a']); install({ mounted: names([mountPoint]), declared: names([]), remembered: names([]) }); aFileSystemLeftAt([]); assert(absenceOf(join(stray, 'ws')).why === 'a-file-system-left-since-the-pass-started');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    let stray: PathBuf = stray_below(&mount_point, &["a"]);
    install(MountTable::from_parts(
        names(&[&mount_point]),
        nothing(),
        nothing(),
    ));
    a_file_system_left_at(&[]);
    assert_eq!(
        super::absence_of(&stray.join("ws")),
        Absence::MaybeNotMounted {
            folder: mount_point,
            why: WhyNotConfirmed::AFileSystemLeftSinceThePassStarted,
        }
    );
}

#[test]
fn a_folder_a_file_system_is_mounted_at_now_is_still_a_folder_a_workspace_was_deleted_from() {
    // What: the control of the two states above: the table names the folder and a file system is still mounted there.
    // Why: a mend that kept every absence under a folder the table named would never remove a tree whose workspace was deleted from
    // inside a mounted file system, and that is the removal the mounted arm was written for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ mounted: names([mountPoint]), declared: names([]), remembered: names([mountPoint]) }); aFileSystemLeftAt([mountPoint]); assert(absenceOf(join(mountPoint, 'ws')) === 'gone');
    // ```
    let root = scratch();
    let mount_point: PathBuf = root.path().join("volume");
    fs::create_dir_all(&mount_point).expect("the mount point");
    install(MountTable::from_parts(
        names(&[&mount_point]),
        nothing(),
        names(&[&mount_point]),
    ));
    a_file_system_left_at(&[&mount_point]);
    assert_eq!(super::absence_of(&mount_point.join("ws")), Absence::Gone);
}

#[test]
fn the_base_a_mount_table_named_and_no_file_system_is_mounted_at_now_is_kept() {
    // What: the build base itself is the folder the table named, and its file system has left since the pass started.
    // Why: the question about a folder that is there answered nothing for a folder the table named as mounted, so the nightly a
    // ledger inside it pins would be retired on a base the pass can no longer read
    // (`pins_in_workspaces_of` asks this question first).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ mounted: names([base]), declared: names([]), remembered: names([base]) }); aFileSystemLeftAt([]); assert(fileSystemNotMountedAt(base) === MaybeNotMounted(base, AFileSystemLeftSinceThePassStarted));
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("a-build-base");
    fs::create_dir_all(base.join("toolchain"))
        .expect("what a build wrote into the bare mount point");
    install(MountTable::from_parts(
        names(&[&base]),
        nothing(),
        names(&[&base]),
    ));
    a_file_system_left_at(&[]);
    assert_eq!(
        super::absent_file_system_at(&base),
        Some(Absence::MaybeNotMounted {
            folder: base.clone(),
            why: WhyNotConfirmed::AFileSystemLeftSinceThePassStarted,
        })
    );
    assert_eq!(
        super::absent_file_system_at(&base.join("toolchain")),
        Some(Absence::MaybeNotMounted {
            folder: base,
            why: WhyNotConfirmed::AFileSystemLeftSinceThePassStarted,
        }),
        "a folder below the mount point is judged by the same question"
    );
}

//endregion

//region A workspace reached through a bind mount of a path written another way

/// What:
/// `fn a_bind_table(folder: &str, bind_point: &Path) -> String` is a mount table's own text in which the root file system is
/// mounted at `/` and that file system's folder `folder` is bound onto `bind_point`.
/// Why:
/// The state issue 6843 names is a bind mount of a folder below a mount point whose file system is away,
/// and the table's own text is the only way a control can write one without mounting anything:
/// the folder inside its file system that a mount shows is the fourth field of its line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aBindTable = (folder: string, bindPoint: string): string => `36 35 8:1 / / rw,relatime - ext4 /dev/sda1 rw\n106 46 8:1 ${folder} ${bindPoint} rw,relatime - ext4 /dev/sda1 rw\n`;
/// ```
fn a_bind_table(
    folder: &str,
    bind_point: &Path,
) -> String {
    return format!(
        "36 35 8:1 / / rw,relatime - ext4 /dev/sda1 rw\n106 46 8:1 {folder} {bind_point} rw,relatime - ext4 /dev/sda1 rw\n",
        bind_point = bind_point.display()
    );
}

/// What:
/// `fn a_file_system_is_mounted_at(folders: &[&Path])` hands in the kernel's answer that exactly these folders are the roots of
/// mounts now.
/// Why:
/// The two states a bind mount makes are told apart by nothing but whether the file system where the bind leads is mounted,
/// and a control may not mount anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aFileSystemIsMountedAt = (folders: string[]): void => installTheAnswerAboutMountsNow({ kind: 'only-these', mounted: folders });
/// ```
fn a_file_system_is_mounted_at(folders: &[&Path]) {
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::OnlyThese(
        folders
            .iter()
            .map(|folder| {
                return (*folder).to_path_buf();
            })
            .collect(),
    ));
}

#[test]
fn a_workspace_reached_through_a_bind_mount_of_a_folder_a_pass_saw_mounted_is_kept() {
    // What: the bind mounts a folder of the root file system at `/mnt/b` because the dataset at `/data` was away when the bind was
    // made, and the record names `/data`, which no file system is mounted at now.
    // Why: `/mnt/b` is the root of a mount now, so the arm that answers `Gone` returned before the record was asked, and the tree
    // whose ledger names the workspace below it went at its seven days while the workspace was only away
    // (H-2 of the second-pass read of `0.1.5-alpha.30`, issue 6843).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install(fromTheTextOfTheMountTable(aBindTable('/data/x/y', bind), names([]), names(['/data']))); aFileSystemIsMountedAt(['/', bind]); assert(absenceOf(join(bind, 'ws')) === MaybeNotMounted('/data', 'a-pass-saw-it-mounted'));
    // ```
    let root = scratch();
    let bind_point: PathBuf = root.path().join("bind");
    fs::create_dir_all(&bind_point).expect("the bind mount point");
    let table: String = a_bind_table("/data/x/y", &bind_point);
    install(MountTable::from_the_text_of_the_mount_table(
        &table,
        nothing(),
        names(&[Path::new("/data")]),
    ));
    a_file_system_is_mounted_at(&[Path::new("/"), &bind_point]);
    let absence: Absence = super::absence_of(&bind_point.join("ws"));
    assert_eq!(
        absence,
        Absence::MaybeNotMounted {
            folder: PathBuf::from("/data"),
            why: WhyNotConfirmed::APassSawItMounted,
        },
        "a workspace under a bind mount of a folder the record saw a file system mounted at is only away"
    );
    assert!(!super::confirmed_gone(&bind_point.join("ws")));
    assert!(
        absence
            .why_not_confirmed()
            .unwrap_or_default()
            .contains("/data"),
        "the line names the folder a person mounts"
    );
}

#[test]
fn a_workspace_reached_through_a_bind_mount_of_a_folder_mounted_now_is_still_gone() {
    // What: the control of the state above: the same bind, and the dataset at `/data` is mounted, so the folder the bind shows is a
    // folder of a live file system.
    // Why: a mend that kept every absence under a bind mount would never remove a tree whose workspace was deleted from inside a
    // mounted file system, and it would keep every tree of a machine that mounts a container's root at a folder of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = `36 35 8:1 / / rw - ext4 /dev/sda1 rw\n200 36 8:2 / /data rw - ext4 /dev/loop0 rw\n106 46 8:2 /x/y ${bind} rw - ext4 /dev/loop0 rw\n`; install(fromTheTextOfTheMountTable(table, names([]), names(['/data']))); aFileSystemIsMountedAt(['/', '/data', bind]); assert(absenceOf(join(bind, 'ws')) === 'gone');
    // ```
    let root = scratch();
    let bind_point: PathBuf = root.path().join("bind");
    fs::create_dir_all(&bind_point).expect("the bind mount point");
    let table: String = format!(
        "36 35 8:1 / / rw,relatime - ext4 /dev/sda1 rw\n200 36 8:2 / /data rw,relatime - ext4 /dev/loop0 rw\n106 46 8:2 /x/y {bind_point} rw,relatime - ext4 /dev/loop0 rw\n",
        bind_point = bind_point.display()
    );
    install(MountTable::from_the_text_of_the_mount_table(
        &table,
        nothing(),
        names(&[Path::new("/data")]),
    ));
    a_file_system_is_mounted_at(&[Path::new("/"), Path::new("/data"), &bind_point]);
    assert_eq!(super::absence_of(&bind_point.join("ws")), Absence::Gone);
    assert!(super::confirmed_gone(&bind_point.join("ws")));
}

#[test]
fn the_base_a_pass_reaches_through_a_bind_mount_of_a_folder_a_pass_saw_mounted_is_kept() {
    // What: the build base is the bind mount point itself, the folder it leads into is a folder of the dataset the record names, and
    // no file system is mounted at the dataset now.
    // Why: the question about a folder that is there answered nothing while the folder was the root of a mount now, so the nightlies
    // a ledger under the base pins were retired on a base the pass could no longer read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install(fromTheTextOfTheMountTable(aBindTable('/data/x/y', base), names([]), names(['/data']))); aFileSystemIsMountedAt(['/', base]); assert(fileSystemNotMountedAt(base) === MaybeNotMounted('/data', 'a-pass-saw-it-mounted'));
    // ```
    let root = scratch();
    let base: PathBuf = root.path().join("a-build-base");
    fs::create_dir_all(base.join("toolchain"))
        .expect("what a build wrote below the bind mount point");
    let table: String = a_bind_table("/data/x/y", &base);
    install(MountTable::from_the_text_of_the_mount_table(
        &table,
        nothing(),
        names(&[Path::new("/data")]),
    ));
    a_file_system_is_mounted_at(&[Path::new("/"), &base]);
    assert_eq!(
        super::absent_file_system_at(&base),
        Some(Absence::MaybeNotMounted {
            folder: PathBuf::from("/data"),
            why: WhyNotConfirmed::APassSawItMounted,
        })
    );
}

//region A record this pass could not read, below a bind mount

/// What:
/// `fn a_whole_record(state: &Path, root: &Path)` has a pass of this tool write its record of mount points into this state
/// directory, naming one folder that is there.
/// Why:
/// The three ways the record can be unreadable are three states of the file a pass of this tool writes,
/// so a control writes that file with the writer rather than by hand,
/// and then makes it unreadable in the way it is named for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aWholeRecord = (state: string, root: string): void => { const seen = join(root, 'a-folder-a-pass-saw-a-file-system-mounted-at'); mkdirSync(seen); const notes = remember(state, [seen]); if (notes.length !== 0) throw new Error(notes.join('\n')) };
/// ```
fn a_whole_record(
    state: &Path,
    root: &Path,
) {
    // What: `seen` is a folder that is there, which is the only kind of mount point the record's writer keeps.
    // Why: a writer given no folder that is there writes nothing and says nothing, so the control would test a state directory
    // with no record in it at all, which is the first pass of an account rather than a record this pass could not read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = join(root, 'a-folder-a-pass-saw-a-file-system-mounted-at'); mkdirSync(seen)
    // ```
    let seen: PathBuf = root.join("a-folder-a-pass-saw-a-file-system-mounted-at");
    fs::create_dir_all(&seen).expect("a folder a pass saw a file system mounted at");
    // What: `notes` is what the writer says when it could not keep the record.
    // Why: the record has to be there and be one this tool wrote, and a writer that said nothing is the only proof of that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notes = remember(state, [seen]); assert(notes.length === 0)
    // ```
    let notes: Vec<String> = remember(Some(state), &[seen]);
    assert!(
        notes.is_empty(),
        "the control's own whole record is written and the writer said nothing: {notes:?}"
    );
}

/// What:
/// `fn why_the_record_here_could_not_be_read(state: &Path) -> Option<String>` is the reason this tool's own reader gave for the
/// record in this state directory,
/// and nothing when it read it whole.
/// Why:
/// The three ways the record can be unreadable are told apart by that reader alone,
/// so a control hands the rule the reason the reader answered rather than a reason the control wrote itself,
/// and the state directory is the control's own because the account's is not a control's to write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyTheRecordHereCouldNotBeRead = (state: string): string | undefined => readApart(state).unread;
/// ```
fn why_the_record_here_could_not_be_read(state: &Path) -> Option<String> {
    return read_apart(Some(state)).unread;
}

#[test]
fn a_workspace_below_a_bind_mount_is_kept_when_a_link_stands_at_the_records_name() {
    // What: the state issue 6878 names, with the record of mount points made unreadable the first of the three ways: a symbolic
    // link stands at its name, and a whole record of this tool's shape is what that link leads to.
    // Why: the arm that answers `Gone` for a folder the mount table names and the kernel says a file system is mounted at now
    // returned before the record was asked, while the folders this bind shows are asked of the record;
    // so the tree went at its seven idle days while its workspace was only away
    // (H-1 of the second-pass read of `0.1.5-alpha.31`, issue 6878).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync(join(passBefore, 'lean-mount-points'), join(state, 'lean-mount-points')); install(fromTheTextOfTheMountTable(aBindTable('/data/x/y', bind), names([]), { kind: 'not-read', why })); aFileSystemIsMountedAt(['/', bind]); assert(absenceOf(join(bind, 'ws')) === MaybeNotMounted(bind, 'the-record-could-not-be-read'));
    // ```
    let root = scratch();
    // What: `pass_before` is a state directory whose record this tool writes whole, and `state` is the state directory under test.
    // Why: the link is at the record's name inside the state directory, and the file it leads to is the one a pass wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passBefore = join(root, 'a-state-directory-of-a-pass-before-this-one'); const state = join(root, 'the-state-directory'); aWholeRecord(passBefore, root)
    // ```
    let pass_before: PathBuf = root
        .path()
        .join("a-state-directory-of-a-pass-before-this-one");
    let state: PathBuf = root.path().join("the-state-directory");
    a_whole_record(&pass_before, root.path());
    // What: `symlink` names the record a pass wrote from the record's own name in the state directory under test.
    // Why: a link at that name is the first of the three ways the issue names, and the reader refuses it for what it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(state); symlinkSync(join(passBefore, MOUNT_RECORD_FILE_NAME), join(state, MOUNT_RECORD_FILE_NAME))
    // ```
    fs::create_dir_all(&state).expect("the state directory");
    symlink(
        pass_before.join(MOUNT_RECORD_FILE_NAME),
        state.join(MOUNT_RECORD_FILE_NAME),
    )
    .expect("a link at the record's name");
    let why: String = why_the_record_here_could_not_be_read(&state)
        .expect("a link at the record's name is one this pass could not read");
    // What: `bind_point` is the folder the table names as the root of a mount now, and its workspace is not there.
    // Why: the table and the kernel agree that a file system is mounted there, which is the arm this control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bindPoint = join(root, 'a-bind-mount-point'); mkdirSync(bindPoint); install(fromTheTextOfTheMountTable(aBindTable('/data/x/y', bindPoint), names([]), { kind: 'not-read', why })); aFileSystemIsMountedAt(['/', bindPoint])
    // ```
    let bind_point: PathBuf = root.path().join("a-bind-mount-point");
    fs::create_dir_all(&bind_point).expect("the bind mount point");
    let table: String = a_bind_table("/data/x/y", &bind_point);
    install(MountTable::from_the_text_of_the_mount_table(
        &table,
        nothing(),
        DeclaredMounts::NotRead(why),
    ));
    a_file_system_is_mounted_at(&[Path::new("/"), &bind_point]);
    // What: `absence` is the rule's answer about a workspace the ledger names below the bind mount point.
    // Why: a record this pass could not read is one of the readings the folders where the bind leads are asked of, so the
    // absence may not be one a removal rests on, and the line says which file was not read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absence = absenceOf(join(bindPoint, 'ws')); assert(absence === MaybeNotMounted(bindPoint, 'the-record-could-not-be-read')); assert(!confirmedGone(join(bindPoint, 'ws')))
    // ```
    let absence: Absence = super::absence_of(&bind_point.join("ws"));
    assert_eq!(
        absence,
        Absence::MaybeNotMounted {
            folder: bind_point.clone(),
            why: WhyNotConfirmed::TheRecordCouldNotBeRead,
        },
        "a workspace below a bind mount is not gone while the record of mount points could not be read"
    );
    assert!(!super::confirmed_gone(&bind_point.join("ws")));
    assert!(
        absence
            .why_not_confirmed()
            .unwrap_or_default()
            .contains("the record of the mount points an earlier pass saw could not be read"),
        "the line says that the record could not be read: {:?}",
        absence.why_not_confirmed()
    );
}

#[test]
fn a_workspace_below_a_bind_mount_is_kept_when_the_record_is_a_text_without_its_final_line_feed() {
    // What: the same state, with the record made unreadable the second of the three ways: the text of a record this tool wrote,
    // with its final line feed taken off, which is what a write a power loss stopped leaves.
    // Why: that text is no whole record, so its reader answers nothing for it, and the folders where the bind leads are asked of a
    // reading that names nothing (H-1 of the second-pass read of `0.1.5-alpha.31`, issue 6878).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(record, readFileSync(record, 'utf8').replace(/\n$/, '')); install(fromTheTextOfTheMountTable(aBindTable('/data/x/y', bind), names([]), { kind: 'not-read', why })); aFileSystemIsMountedAt(['/', bind]); assert(absenceOf(join(bind, 'ws')) === MaybeNotMounted(bind, 'the-record-could-not-be-read'));
    // ```
    let root = scratch();
    let state: PathBuf = root.path().join("the-state-directory");
    a_whole_record(&state, root.path());
    // What: `record` is the file the record's writer published, and `whole` is its text as the writer left it.
    // Why: the second way is a property of that file's text, and nothing else about the file changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = join(state, MOUNT_RECORD_FILE_NAME); const whole = readFileSync(record, 'utf8'); assert(whole.endsWith('\n'))
    // ```
    let record: PathBuf = state.join(MOUNT_RECORD_FILE_NAME);
    let whole: String = fs::read_to_string(&record).expect("the record this control wrote");
    assert!(
        whole.ends_with('\n'),
        "the record's writer ends its text with a line feed"
    );
    // What: `cut` is that text with its one final line feed taken off, and it is written back at the record's name.
    // Why: a text without its final line feed is the state a write that a power loss stopped leaves, and its reader refuses it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeFileSync(record, whole.slice(0, -1))
    // ```
    let cut: &str = whole.strip_suffix('\n').unwrap_or(&whole);
    fs::write(&record, cut).expect("the record's text without its final line feed");
    let why: String = why_the_record_here_could_not_be_read(&state).expect(
        "a text without its final line feed is no whole record, so this pass could not read it",
    );
    let bind_point: PathBuf = root.path().join("a-bind-mount-point");
    fs::create_dir_all(&bind_point).expect("the bind mount point");
    let table: String = a_bind_table("/data/x/y", &bind_point);
    install(MountTable::from_the_text_of_the_mount_table(
        &table,
        nothing(),
        DeclaredMounts::NotRead(why),
    ));
    a_file_system_is_mounted_at(&[Path::new("/"), &bind_point]);
    let absence: Absence = super::absence_of(&bind_point.join("ws"));
    assert_eq!(
        absence,
        Absence::MaybeNotMounted {
            folder: bind_point.clone(),
            why: WhyNotConfirmed::TheRecordCouldNotBeRead,
        },
        "a workspace below a bind mount is not gone while the record of mount points is no whole record"
    );
    assert!(!super::confirmed_gone(&bind_point.join("ws")));
    assert!(
        absence
            .why_not_confirmed()
            .unwrap_or_default()
            .contains("the record of the mount points an earlier pass saw could not be read"),
        "the line says that the record could not be read: {:?}",
        absence.why_not_confirmed()
    );
}

#[test]
fn a_workspace_below_a_bind_mount_is_kept_when_the_record_is_a_file_this_account_may_not_read() {
    // What: the same state, with the record made unreadable the third of the three ways: the record this tool wrote, its mode set
    // so that this account may not read it.
    // Why: the read answers that refusal and nothing of what the file names, so the folders where the bind leads are asked of a
    // reading that names nothing (H-1 of the second-pass read of `0.1.5-alpha.31`, issue 6878).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(record, 0o000); const why = whyTheRecordHereCouldNotBeRead(state); chmodSync(record, 0o600); install(fromTheTextOfTheMountTable(aBindTable('/data/x/y', bind), names([]), { kind: 'not-read', why })); aFileSystemIsMountedAt(['/', bind]); assert(absenceOf(join(bind, 'ws')) === MaybeNotMounted(bind, 'the-record-could-not-be-read'));
    // ```
    let root = scratch();
    let state: PathBuf = root.path().join("the-state-directory");
    a_whole_record(&state, root.path());
    // What: `record` is the file the record's writer published.
    // Why: the third way is a mode of that file, and nothing else about the file changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = join(state, MOUNT_RECORD_FILE_NAME); chmodSync(record, 0o000)
    // ```
    let record: PathBuf = state.join(MOUNT_RECORD_FILE_NAME);
    fs::set_permissions(&record, std::os::unix::fs::PermissionsExt::from_mode(0o000))
        .expect("a mode that refuses this account the read");
    // What: `the_reason` is the reader's answer, taken while the mode refuses the read.
    // Why: the reader opens the file, so the mode has to stand at the moment it asks, and the answer names the mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theReason = whyTheRecordHereCouldNotBeRead(state)
    // ```
    let the_reason: Option<String> = why_the_record_here_could_not_be_read(&state);
    // What: the file's mode is put back before anything asserts, so a failed control leaves no file this account may not read in
    // the build folder.
    // Why: a fixture that fails while it denies the read leaves a file a later reader of the scratch folder cannot read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(record, 0o600)
    // ```
    fs::set_permissions(&record, std::os::unix::fs::PermissionsExt::from_mode(0o600))
        .expect("the mode this account reads the record with");
    // What: `let ... else` ends the control here when this account read the file anyway.
    // Why: an account holding `CAP_DAC_OVERRIDE`, as root does, reads a file of mode 0o000, so this fixture denies it nothing and
    // the third way cannot be built there; a control that went on would assert about a record this pass read whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (why === undefined) { skipOrFail('this account may read a file of mode 0o000'); return }
    // ```
    let Some(why) = the_reason else {
        skip_or_fail(
            "this account may read a file of mode 0o000, as a test run as root does, so this control cannot refuse the record to the pass",
        );
        return;
    };
    let bind_point: PathBuf = root.path().join("a-bind-mount-point");
    fs::create_dir_all(&bind_point).expect("the bind mount point");
    let table: String = a_bind_table("/data/x/y", &bind_point);
    install(MountTable::from_the_text_of_the_mount_table(
        &table,
        nothing(),
        DeclaredMounts::NotRead(why),
    ));
    a_file_system_is_mounted_at(&[Path::new("/"), &bind_point]);
    let absence: Absence = super::absence_of(&bind_point.join("ws"));
    assert_eq!(
        absence,
        Absence::MaybeNotMounted {
            folder: bind_point.clone(),
            why: WhyNotConfirmed::TheRecordCouldNotBeRead,
        },
        "a workspace below a bind mount is not gone while the record of mount points is a file this account may not read"
    );
    assert!(!super::confirmed_gone(&bind_point.join("ws")));
    assert!(
        absence
            .why_not_confirmed()
            .unwrap_or_default()
            .contains("the record of the mount points an earlier pass saw could not be read"),
        "the line says that the record could not be read: {:?}",
        absence.why_not_confirmed()
    );
}

#[test]
fn a_workspace_below_a_bind_mount_of_a_folder_mounted_now_is_still_gone_when_the_record_is_read() {
    // What: the control of the three states above: the same bind mount, and the record read, naming no folder at all.
    // Why: a mend that kept every absence below a bind mount, or every absence at all while a record existed, would never remove
    // a tree whose workspace was deleted from inside a mounted file system, and that is the removal the arm exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install(fromTheTextOfTheMountTable(aBindTable('/data/x/y', bind), names([]), names([]))); aFileSystemIsMountedAt(['/', bind]); assert(absenceOf(join(bind, 'ws')) === 'gone'); assert(confirmedGone(join(bind, 'ws')))
    // ```
    let root = scratch();
    let bind_point: PathBuf = root.path().join("a-bind-mount-point");
    fs::create_dir_all(&bind_point).expect("the bind mount point");
    // What: the record is the one a control hands in for a file that is there and names nothing.
    // Why: this is the state that must answer `Gone` after the mend as it did before it, and a record naming a folder would ask a
    // different question: whether that folder's file system is mounted now.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install(fromTheTextOfTheMountTable(aBindTable('/data/x/y', bindPoint), nothing(), nothing()))
    // ```
    let table: String = a_bind_table("/data/x/y", &bind_point);
    install(MountTable::from_the_text_of_the_mount_table(
        &table,
        nothing(),
        nothing(),
    ));
    a_file_system_is_mounted_at(&[Path::new("/"), &bind_point]);
    assert_eq!(super::absence_of(&bind_point.join("ws")), Absence::Gone);
    assert!(super::confirmed_gone(&bind_point.join("ws")));
}

//endregion

//region A workspace below an automount point

/// What:
/// `fn an_automount_table(point: &Path) -> String` is a mount table's own text in which `point` is the mount point of an automount
/// trigger and nothing is mounted over it.
/// Why:
/// The state issue 6892 names is a workspace below an automount point whose daemon is gone,
/// and the kernel then answers every lookup below the point `ENOENT` while the table still names the point,
/// because the trigger is a mount of its own;
/// no control may mount anything, so the line is the one this machine's table writes for its own trigger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anAutomountTable = (point: string): string => `36 35 8:1 / / rw,relatime - ext4 /dev/sda1 rw\n43 30 0:38 / ${point} rw,relatime shared:13 - autofs systemd-1 rw,fd=44,pgrp=1,timeout=0,minproto=5,maxproto=5,direct,pipe_ino=47694\n`;
/// ```
fn an_automount_table(point: &Path) -> String {
    // What: the two lines are this machine's `/proc/self/mountinfo` lines 25 and 13 of 2026-12-02 (kernel 7.3.6), with the automount
    // point replaced by the fixture's folder.
    // Why: the trigger's line is copied rather than made up, so its fields are the ones a person's machine writes, and a reader can tell
    // the `autofs` type in the field after the separator from the point in the fifth field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `36 35 8:1 / / rw,relatime - ext4 /dev/sda1 rw\n43 30 0:38 / ${point} rw,relatime shared:13 - autofs systemd-1 rw,fd=44,pgrp=1,timeout=0,minproto=5,maxproto=5,direct,pipe_ino=47694\n`
    // ```
    return format!(
        "36 35 8:1 / / rw,relatime - ext4 /dev/sda1 rw\n43 30 0:38 / {point} rw,relatime shared:13 - autofs systemd-1 rw,fd=44,pgrp=1,timeout=0,minproto=5,maxproto=5,direct,pipe_ino=47694\n",
        point = point.display()
    );
}

/// What:
/// `fn an_automount_table_with_a_file_system_over_it(point: &Path) -> String` is the same table with the line of a file system mounted
/// over the trigger.
/// Why:
/// The two states the read tells apart differ by one line and by nothing else:
/// an automount point whose trigger mounted a file system names that point twice,
/// and the absence below such a point is the real one the arm exists for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anAutomountTableWithAFileSystemOverIt = (point: string): string => anAutomountTable(point) + `304 43 0:68 / ${point} rw,nosuid,nodev,noexec,relatime shared:263 - binfmt_misc binfmt_misc rw\n`;
/// ```
fn an_automount_table_with_a_file_system_over_it(point: &Path) -> String {
    // What: the third line is this machine's `/proc/self/mountinfo` line 33 of 2026-12-02, which is the line the trigger's own mount made
    // when it mounted `binfmt_misc` over its point.
    // Why: a real stacked line is the second state, and its parent field names the trigger's mount the way the kernel writes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return anAutomountTable(point) + `304 43 0:68 / ${point} rw,nosuid,nodev,noexec,relatime shared:263 - binfmt_misc binfmt_misc rw\n`
    // ```
    return format!(
        "{trigger}304 43 0:68 / {point} rw,nosuid,nodev,noexec,relatime shared:263 - binfmt_misc binfmt_misc rw\n",
        trigger = an_automount_table(point),
        point = point.display()
    );
}

/// What:
/// `fn installed_from(table: &str, mounted_now: &[&Path])` installs a table's own text as this process's mount table and the kernel's
/// answer about the folders a file system is mounted at now.
/// Why:
/// The two states below differ in the table's text and in nothing a control may mount,
/// so one place installs both and each control reads its own answer from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const installedFrom = (table: string, mountedNow: string[]): void => { install(fromTheTextOfTheMountTable(table, nothing(), nothing())); aFileSystemIsMountedAt(mountedNow); };
/// ```
fn installed_from(
    table: &str,
    mounted_now: &[&Path],
) {
    // What: the register and the record name no folder, which is a machine whose trigger is the only thing the table says about the
    // point.
    // Why: a register or a record that named the folder would answer first, and the control would then hold nothing about the table's own
    // line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install(fromTheTextOfTheMountTable(table, nothing(), nothing()))
    // ```
    install(MountTable::from_the_text_of_the_mount_table(
        table,
        nothing(),
        nothing(),
    ));
    // What: the kernel's answer about the folders that are the roots of mounts now, which the arm reads once it has the point from the
    // table.
    // Why: an automount point is the root of a mount whether or not anything is mounted over it, so this answer is `mounted` in both
    // states and the two are told apart by the table's text alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // aFileSystemIsMountedAt(mountedNow)
    // ```
    a_file_system_is_mounted_at(mounted_now);
}

#[test]
fn a_workspace_below_an_automount_point_nothing_is_mounted_over_is_kept() {
    // What: the table names the automount point once, because the trigger is the only mount there, and every lookup below the point answers
    // `ENOENT` because the daemon that answers for it is gone.
    // Why: the kernel answers that the point is the root of a mount, so the arm answered `Gone` and the tree went at its seven idle days
    // while its workspace was only out of reach (L-1 of the second-pass read of `0.1.5-alpha.32`, issue 6892).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const point = join(root, 'an-automount-point'); mkdirSync(point); installedFrom(anAutomountTable(point), ['/', point]); const ws = join(point, 'ws'); const absence = absenceOf(ws); assert(!confirmedGone(ws)); assert(absence.kind === 'maybe-not-mounted' && absence.folder === point); assert(absence.why === 'an-automount-point-nothing-is-mounted-over');
    // ```
    let root = scratch();
    let automount_point: PathBuf = root.path().join("an-automount-point");
    fs::create_dir_all(&automount_point).expect("the automount point");
    let table: String = an_automount_table(&automount_point);
    installed_from(&table, &[
        Path::new("/"),
        &automount_point,
    ]);
    // What: `workspace` is the folder a ledger of the tree names, one folder below the automount point, and nothing below the point answers.
    // Why: the read of the workspace is the `lstat` whose `ENOENT` the kernel answers for every lookup that needs the trigger's daemon.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workspace = join(point, 'ws')
    // ```
    let workspace: PathBuf = automount_point.join("ws");
    // What: `absence` is the answer the rule gives the workspace, which must keep the tree and name the point a person mounts.
    // Why: the mechanised form of the state above, so a change that answered `Gone` again, or that kept the tree for another reason at
    // another folder, fails here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absence = absenceOf(workspace)
    // ```
    let absence: Absence = super::absence_of(&workspace);
    assert_eq!(
        absence,
        Absence::MaybeNotMounted {
            folder: automount_point.clone(),
            why: WhyNotConfirmed::AnAutomountPointNothingIsMountedOver,
        },
        "a workspace below an automount point nothing is mounted over may be out of reach, and the line names the point a person mounts"
    );
    assert!(!super::confirmed_gone(&workspace));
    assert!(
        absence
            .why_not_confirmed()
            .unwrap_or_default()
            .contains("an automount whose daemon is gone answers as an absent folder does"),
        "the line says what a person looks at: {:?}",
        absence.why_not_confirmed()
    );
}

#[test]
fn a_workspace_below_an_automount_point_with_a_file_system_mounted_over_it_is_still_gone() {
    // What: the control of the state above: the trigger mounted a file system over its own point, so the table names the point twice and the
    // top-most of the two is the file system a workspace is deleted from.
    // Why: a mend that kept every absence below a folder the table names as an automount would never remove a tree whose workspace was
    // deleted from inside the file system the trigger mounted, and that removal is the one the mounted arm exists for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // installedFrom(anAutomountTableWithAFileSystemOverIt(point), ['/', point]); assert(absenceOf(join(point, 'ws')) === 'gone'); assert(confirmedGone(join(point, 'ws')))
    // ```
    let root = scratch();
    let automount_point: PathBuf = root.path().join("an-automount-point-a-file-system-is-mounted-over");
    fs::create_dir_all(&automount_point).expect("the automount point");
    let table: String = an_automount_table_with_a_file_system_over_it(&automount_point);
    installed_from(&table, &[
        Path::new("/"),
        &automount_point,
    ]);
    let workspace: PathBuf = automount_point.join("ws");
    assert_eq!(super::absence_of(&workspace), Absence::Gone);
    assert!(super::confirmed_gone(&workspace));
}

//endregion
