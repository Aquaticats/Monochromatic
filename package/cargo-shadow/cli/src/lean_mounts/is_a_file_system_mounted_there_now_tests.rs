//! The tests of the question whether a file system is mounted at a folder now.
//! Each test either asks the real kernel about a folder this machine has,
//! or hands in the answer a state a host cannot build without mounting something would give.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

use rustix::fs::{
    AtFlags,
    CWD,
    StatxAttributes,
    StatxFlags,
    statx,
};
use rustix::io::Errno;

use super::{
    MountedNow,
    TheAnswerAProcessIsGiven,
    install_the_answer_about_mounts_now,
    is_a_file_system_mounted_there_now,
    the_answer_about_the_attributes,
    the_answer_about_what_the_kernel_answered,
    the_flags_the_lookup_is_made_with,
};
use crate::test_scratch::{
    scratch,
    skip_or_fail,
};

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

/// What:
/// `fn an_answer_from_this_kernel_about(folder: &Path) -> rustix::fs::Statx` is one real answer from this machine's kernel about a folder
/// the test made.
/// Why:
/// The controls about the attributes start from an answer a real kernel gave and change only the part a kernel of another age or of
/// another file system would have answered differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anAnswerFromThisKernelAbout = (folder: string): Statx => statx(CWD, folder, theFlagsTheLookupIsMadeWith(), StatxFlags.empty())
/// ```
fn an_answer_from_this_kernel_about(folder: &Path) -> rustix::fs::Statx {
    return statx(
        CWD,
        folder,
        the_flags_the_lookup_is_made_with(),
        StatxFlags::empty(),
    )
    .expect("this machine's kernel answers about a folder the test made");
}

#[test]
fn a_kernel_before_the_extended_stat_leaves_the_reading_of_the_table_standing() {
    // What: `Err(Errno::NOSYS)` is the refusal a kernel before `statx` gives, which is `ENOSYS`.
    // Why: the arm answers Mounted there, so the table's reading stands and the tree is judged by the table alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theAnswerAboutWhatTheKernelAnswered(Errno.NOSYS)).toBe('mounted')
    // ```
    assert_eq!(
        the_answer_about_what_the_kernel_answered(Err(Errno::NOSYS)),
        MountedNow::Mounted,
        "a kernel that cannot be asked may not turn the table's reading into a removal"
    );
}

#[test]
fn a_refusal_other_than_a_folder_that_is_not_there_leaves_the_reading_of_the_table_standing() {
    // What: `Err(Errno::ACCESS)` is `EACCES`, the refusal a folder this account may not search gives.
    // Why: it is the other refusal the comment of that arm names, and it answers Mounted too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theAnswerAboutWhatTheKernelAnswered(Errno.ACCESS)).toBe('mounted')
    // ```
    assert_eq!(
        the_answer_about_what_the_kernel_answered(Err(Errno::ACCESS)),
        MountedNow::Mounted,
        "a folder this account may not search may not turn the table's reading into a removal"
    );
}

#[test]
fn a_folder_that_is_not_there_answers_that_no_file_system_is_mounted() {
    // What: `Err(Errno::NOENT)` is `ENOENT`, the kernel's own answer that the folder is not there.
    // Why: it is the one refusal that overturns the reading, and this control holds it at the decision itself rather than at the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theAnswerAboutWhatTheKernelAnswered(Errno.NOENT)).toBe('not-mounted')
    // ```
    assert_eq!(
        the_answer_about_what_the_kernel_answered(Err(Errno::NOENT)),
        MountedNow::NotMounted,
        "a folder that is not there is a folder no file system is mounted at"
    );
}

#[test]
fn a_kernel_that_does_not_report_the_mount_root_attribute_leaves_the_reading_standing() {
    let root = scratch();
    let folder: PathBuf = a_folder(root.path(), "a-folder-a-kernel-before-5-8-could-not-judge");
    let mut answered: rustix::fs::Statx = an_answer_from_this_kernel_about(&folder);
    // What: `StatxAttributes::empty()` is the mask a kernel before Linux 5.8 answers with, because it reports no mount-root attribute
    // at all, and the attribute of that answer is clear for every folder.
    // Why: it is the only way a control has an answer of that age on this machine, and the arm must answer Mounted rather than reading
    // the clear attribute as `not-mounted`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // answered.stx_attributes_mask = StatxAttributes.empty(); expect(theAnswerAboutTheAttributes(answered)).toBe('mounted')
    // ```
    answered.stx_attributes_mask = StatxAttributes::empty();
    assert_eq!(
        the_answer_about_the_attributes(&answered),
        MountedNow::Mounted,
        "a kernel that never reports the attribute may not be read as having said the folder is no mount root"
    );
}

#[test]
fn a_kernel_that_reports_the_mount_root_attribute_answers_that_no_file_system_is_mounted_at_an_ordinary_folder()
 {
    let root = scratch();
    let folder: PathBuf = a_folder(
        root.path(),
        "an-ordinary-folder-the-attributes-decide-about",
    );
    let answered: rustix::fs::Statx = an_answer_from_this_kernel_about(&folder);
    // What: the same answer a real kernel gave, unchanged, so this control is the one that shows the decision can answer the other way.
    // Why: a decision that answered Mounted for every answer would pass the two controls about the arms and prove nothing about them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answered.stx_attributes_mask.has(StatxAttributes.MOUNT_ROOT)).toBe(true); expect(theAnswerAboutTheAttributes(answered)).toBe('not-mounted')
    // ```
    assert!(
        answered
            .stx_attributes_mask
            .contains(StatxAttributes::MOUNT_ROOT),
        "this machine's kernel reports the mount-root attribute, so this control is about the attribute and not about the mask"
    );
    assert_eq!(
        the_answer_about_the_attributes(&answered),
        MountedNow::NotMounted,
        "a folder that is no mount root on a kernel that reports the attribute answers that no file system is mounted at it"
    );
}

#[test]
fn the_lookup_is_made_with_the_automount_flag_and_no_other_flag() {
    // What: `AtFlags::NO_AUTOMOUNT` is the whole of what this file says about an automount point.
    // Why: the lookup that drops it can trigger an automount while a cleanup pass asks about it, and this control fails on that change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(theFlagsTheLookupIsMadeWith()).toBe(AtFlags.NO_AUTOMOUNT)
    // ```
    assert_eq!(
        the_flags_the_lookup_is_made_with(),
        AtFlags::NO_AUTOMOUNT,
        "the question a pass asks may not trigger an automount, and a lookup with no flag follows one"
    );
}

#[test]
fn a_folder_this_account_may_not_search_leaves_the_reading_of_the_table_standing() {
    install_the_answer_about_mounts_now(TheAnswerAProcessIsGiven::AsTheKernelAnswers);
    let root = scratch();
    let closed: PathBuf = a_folder(root.path(), "a-folder-this-account-may-not-search");
    let behind: PathBuf = closed.join("a-workspace-below-it");
    // What: mode 0o000 removes every permission from the folder, so nothing below it can be looked up by this account.
    // Why: the path the question is asked about lies below the closed folder, which is what makes the kernel refuse with `EACCES`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(closed, 0o000); ask(join(closed, 'a-workspace-below-it'))
    // ```
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000))
        .expect("close the folder to this account");
    // What: `fs::read_dir(&closed)` asks the permission a search of the folder asks, so this is the fixture saying whether it denies
    // anything at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thisAccountMaySearchIt = (() => { try { readdirSync(closed); return true; } catch { return false; } })()
    // ```
    let this_account_may_search_it: bool = fs::read_dir(&closed).is_ok();
    // What: the answer, taken while the folder is closed and checked after it is open again, so a failed control leaves no folder this
    // account may not search behind in the build folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = isAFileSystemMountedThereNow(behind); chmodSync(closed, 0o700); expect(answer).toBe('mounted')
    // ```
    let answer: MountedNow = is_a_file_system_mounted_there_now(&behind);
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o700)).expect("open the folder again");
    if this_account_may_search_it {
        // What: an account holding `CAP_DAC_OVERRIDE`, as root does, searches a folder of mode 0o000, so this fixture denies it
        // nothing and the question it asks is the ordinary one.
        // Why: a run as root would otherwise pass this control having asked a folder it may search, which is no evidence about the
        // refusal arm.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (thisAccountMaySearchIt) skipOrFail('this account may search a folder whose mode is 0o000')
        // ```
        // What: `return` ends the control here, because `skip_or_fail` only prints its skip when the variable is set and the assert
        // below would otherwise run against an answer this host cannot produce.
        // Why: a run as root with the variable set is a skip and not a failure, and a run without it has already failed above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // skipOrFail('...'); return
        // ```
        skip_or_fail(
            "this account may search a folder of mode 0o000, as a test run as root does, so this fixture refuses the question to nobody",
        );
        return;
    }
    assert_eq!(
        answer,
        MountedNow::Mounted,
        "a folder this account may not search leaves the reading of the mount table standing"
    );
}
