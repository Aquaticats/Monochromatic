//! What:
//! Whether a file system is mounted at a folder now,
//! as the kernel answers it at the moment the question is asked.
//! Why:
//! The three readings of `src/lean_mounts.rs` are taken once when a pass starts,
//! and a pass may last five hours (`RUN_DEADLINE_SECONDS` in `src/lean_policy.rs`),
//! so a file system unmounted while the pass runs is still named by the table it read:
//! a workspace that is missing below such a folder answered `Gone` before the record of mount points was asked,
//! and the tree whose ledger named it was removed at its seven idle days
//! (H-1 of the second-pass read of `0.1.5-alpha.30`,
//! issue 6842).
//! The kernel can be asked that one question again about one folder,
//! and this file is that question,
//! so an answer that rests on a folder being a mount point of a file system mounted now
//! rests on the kernel's answer at that moment rather than on the reading the pass began with.
//! Only the answer "no file system is mounted at this folder now" overturns a reading:
//! a kernel that does not report the attribute,
//! a folder it refuses to answer about,
//! and every other refusal leave the reading standing,
//! so a state this file cannot read is the state the pass had before it and never a removal of its own.
//! Each of those three arms is held by a control of this file's own tests,
//! which hand the decision one whole return value of `statx`:
//! the two that no kernel of an ordinary age gives,
//! and the real folder this account may not search.
//! The lookup's `AT_NO_AUTOMOUNT` is held by a control too,
//! because it is the whole of what this file says about an automount point.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type MountedNow = 'mounted' | 'not-mounted';
//! export const isAFileSystemMountedThereNow = (folder: string): MountedNow
//! ```

/// What:
/// `use rustix::fs::{AtFlags, CWD, StatxAttributes, StatxFlags, statx};` imports the extended `stat` call and the four pieces it is
/// asked with:
/// the flags of the lookup,
/// the folder a relative path starts at,
/// the attributes an answer carries,
/// and the fields to ask for.
/// Why:
/// `statx` is the one call that says whether a path is the root of a mount,
/// as the attribute `STATX_ATTR_MOUNT_ROOT` (`statx(2)`),
/// and it says it without mounting anything and without asking a program.
/// The siblings a reader might expect are `std::fs::metadata`,
/// which cannot say it (nothing in `std::fs` names a mount root),
/// and `statfs`,
/// which names the file system a path holds rather than whether the path is where a file system is mounted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statx, StatxFlags, StatxAttributes, AtFlags, CWD } from 'rustix/fs';
/// ```
use rustix::fs::{
    AtFlags,
    CWD,
    StatxAttributes,
    StatxFlags,
    statx,
};
/// What:
/// `use rustix::io::Errno;` imports the operating system's error codes.
/// Why:
/// One of them (`ENOENT`) is the kernel's own answer that the folder is not there,
/// which is a folder no file system is mounted at,
/// and every other one is a question this file could not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Errno } from 'rustix/io';
/// ```
use rustix::io::Errno;
/// What:
/// `use std::path::Path;` imports the borrowed path type a folder is.
/// Why:
/// The question is asked about one folder the caller already holds,
/// and nothing here owns a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;

/// What:
/// `pub(super) enum MountedNow` is the kernel's answer about one folder:
/// a file system is mounted at it now,
/// or none is.
/// Why:
/// The rule asks this about a folder a reading names,
/// and the two answers send it two ways:
/// a folder a file system is mounted at is passed over,
/// and a folder whose file system is not mounted there now leaves the absence under it unconfirmed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountedNow = 'mounted' | 'not-mounted';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum MountedNow {
    /// A file system is mounted at the folder now,
    /// or the question could not be answered and the reading stands.
    Mounted,
    /// The kernel answered that the folder is not the root of any mount now.
    NotMounted,
}

/// What:
/// `pub(super) fn is_a_file_system_mounted_there_now(folder: &Path) -> MountedNow` asks the kernel whether a file system is mounted
/// at the folder now.
/// Why:
/// It is the one fact that tells a reading of the mount table taken five hours ago from the file systems this pass can see now,
/// and it costs one `statx` of one path rather than a second read of the whole table.
/// A build of the tests is given its answer by the control that built the state,
/// because no control may mount anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAFileSystemMountedThereNow = (folder: string): MountedNow => {
///   if (anAnswerWasInstalled) return theInstalledAnswer(folder);
///   return askTheKernel(folder);
/// };
/// ```
pub(super) fn is_a_file_system_mounted_there_now(folder: &Path) -> MountedNow {
    // What: a build of the tests is given its answer by the control that built the state, and a build of the binary asks the kernel.
    // Why: the tests run one per process under nextest, so one installed answer is one test's state, and no control may mount
    // anything to build it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof theInstalledAnswer !== 'undefined') return theInstalledAnswer(folder);
    // ```
    #[cfg(test)]
    {
        // What: `has_left` is whether a control made the file system its answer names leave at the moment the removal of a
        // qualified tree begins.
        // Why: the state this question's window is about is a file system that goes between the rule's question and the removal's
        // last look, and no control can time an unmount into that window, so a build of the tests is told that it went.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (theFileSystemHasLeft) return 'not-mounted'
        // ```
        if THE_FILE_SYSTEM_HAS_LEFT.load(std::sync::atomic::Ordering::SeqCst) {
            return MountedNow::NotMounted;
        }
        // What: `installed` is the answer this process was given, and `None` when no control installed one.
        // Why: a control that hands in a table and nothing else means the state a table describes, which is what every control
        // written before this question existed means.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const installed = installedAnswer()
        // ```
        let installed: Option<&TheAnswerAProcessIsGiven> = INSTALLED_ANSWER.get();
        return match installed {
            // What: the answer this process was given, asked about this folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // (found) => found.answer(folder)
            // ```
            Some(answer) => answer.answer(folder),
            // What: the reading of the table stands when no control installed an answer.
            // Why: an answer that asked the kernel here would make every older control depend on this machine's mounts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // 'mounted'
            // ```
            None => MountedNow::Mounted,
        };
    }
    // What: `answer` is the kernel's own answer about the folder, which is what a pass asks.
    // Why: this is the shipped path, and it is the same call a control that asks as the kernel does makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return askTheKernel(folder)
    // ```
    #[cfg(not(test))]
    {
        return ask_the_kernel(folder);
    }
}

/// What:
/// `pub(crate) fn a_mount_begins_at(folder: &Path) -> bool` is whether the deletion walk must leave a folder and everything
/// below it,
/// which it must when the kernel says a file system is mounted at the folder now.
/// Why:
/// The walk's own boundary is the device number of each entry,
/// and a mount of the same file system below a claimed tree (a bind mount) has the tree's own device number,
/// so the device alone would let the walk delete a person's folder through the mount point
/// (M-1 of the second-pass read of `0.1.5-alpha.32`,
/// issue 6891).
/// This is the same question as `is_a_file_system_mounted_there_now` asked for a caller that has no reading to fall back on:
/// the walk would rather leave a folder than enter it,
/// so a kernel that cannot answer counts as a mount here and the tree stays.
/// Only the arm where the kernel answers "not a mount root" lets the walk in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aMountBeginsAt = (folder: string): boolean => isAFileSystemMountedThereNow(folder) === 'mounted';
/// ```
pub(crate) fn a_mount_begins_at(folder: &Path) -> bool {
    // What: a build of the tests answers from the answer its own control installed, and from nothing else.
    // Why: a control's fixture is a tree with no mount anywhere below it,
    // which is what every control of the walk builds and what no mount stands in,
    // so the answer a control gets without installing one is that no file system is mounted at the folder.
    // A control that builds a real mount re-executes itself inside a private mount namespace and installs
    // `AsTheKernelAnswers` there, which is the answer this arm hands to the kernel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (installedAnswer() === undefined) return false;
    // ```
    #[cfg(test)]
    {
        let installed: Option<&TheAnswerAProcessIsGiven> = INSTALLED_ANSWER.get();
        return match installed {
            Some(answer) => answer.answer(folder) == MountedNow::Mounted,
            None => false,
        };
    }
    // What: `ask_the_kernel(folder)` is the kernel's own answer about the folder, which is what a pass asks.
    // Why: this is the shipped path, and a refusal leaves the tree where it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return askTheKernel(folder) === 'mounted'
    // ```
    #[cfg(not(test))]
    {
        return ask_the_kernel(folder) == MountedNow::Mounted;
    }
}

/// What:
/// `fn the_answer_about_the_attributes(answered: &rustix::fs::Statx) -> MountedNow` is the decision this whole file exists for,
/// made over the two attributes one answer from `statx` carries.
/// Why:
/// The decision reads two bits of one answer and nothing else,
/// so it is a function of those bits rather than of the call that fetched them,
/// and a control hands it answers this machine's kernel never gives:
/// a mask that does not report `STATX_ATTR_MOUNT_ROOT` is what a kernel before Linux 5.8 reports,
/// and a mask that reports it with the attribute clear is what a later kernel reports about an ordinary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theAnswerAboutTheAttributes = (answered: Statx): MountedNow => { if (!answered.stx_attributes_mask.has(StatxAttributes.MOUNT_ROOT)) return 'mounted'; return answered.stx_attributes.has(StatxAttributes.MOUNT_ROOT) ? 'mounted' : 'not-mounted'; };
/// ```
fn the_answer_about_the_attributes(answered: &rustix::fs::Statx) -> MountedNow {
    // What: `answered.stx_attributes_mask` says which attributes this kernel and this file system report at all.
    // Why: `STATX_ATTR_MOUNT_ROOT` came in Linux 5.8 (`statx(2)`),
    // and a kernel that does not report it never says `no`,
    // which must not be read as `no`: an older kernel would otherwise keep every absence under every mount point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!answered.stx_attributes_mask.has(StatxAttributes.MOUNT_ROOT)) return 'mounted'
    // ```
    if !answered
        .stx_attributes_mask
        .contains(StatxAttributes::MOUNT_ROOT)
    {
        return MountedNow::Mounted;
    }
    // What: `answered.stx_attributes` says whether the folder is the root of a mount now.
    // Why: this is the answer the question was asked for, and `statx(2)` words the attribute "The file is the root of a mount".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return answered.stx_attributes.has(StatxAttributes.MOUNT_ROOT) ? 'mounted' : 'not-mounted'
    // ```
    if answered
        .stx_attributes
        .contains(StatxAttributes::MOUNT_ROOT)
    {
        return MountedNow::Mounted;
    }
    return MountedNow::NotMounted;
}

/// What:
/// `fn the_answer_about_what_the_kernel_answered(what_the_kernel_answered: Result<rustix::fs::Statx, Errno>) -> MountedNow` turns one
/// whole return value of `statx` into the answer.
/// Why:
/// The two attributes decide when the kernel answered,
/// a folder that is not there is a folder no file system is mounted at,
/// and every other refusal leaves the reading of the table standing.
/// A control hands this function a refusal rather than a folder it may not search,
/// and that is what holds the refusal arm without a kernel or an account of another kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theAnswerAboutWhatTheKernelAnswered = (whatTheKernelAnswered: Statx | Errno): MountedNow => { if (whatTheKernelAnswered === Errno.NOENT) return 'not-mounted'; if (whatTheKernelAnswered instanceof Errno) return 'mounted'; return theAnswerAboutTheAttributes(whatTheKernelAnswered); };
/// ```
fn the_answer_about_what_the_kernel_answered(
    what_the_kernel_answered: Result<rustix::fs::Statx, Errno>
) -> MountedNow {
    // What: `answered` is the kernel's answer with the `Result` taken off it, which is what the two attributes are read from.
    // Why: every refusal is decided in this statement, so nothing below it reads an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answered: Statx = unwrapOrReturn(whatTheKernelAnswered)
    // ```
    let answered: rustix::fs::Statx = match what_the_kernel_answered {
        // What: the kernel answered, and the two attributes decide in the function above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // (theAnswer) => theAnswer
        // ```
        Ok(the_answer) => the_answer,
        // What: the kernel has no such folder, which is a folder no file system is mounted at.
        // Why: a mount point whose own folder went with its dataset is this answer, and the table's line for it is stale.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error === Errno.NOENT) return 'not-mounted'
        // ```
        Err(Errno::NOENT) => return MountedNow::NotMounted,
        // What: every other refusal leaves the reading of the table standing,
        // and the two this comment names are a kernel before `statx` (`ENOSYS`) and a folder this account may not search (`EACCES`).
        // Why: a question this file could not put to the kernel may not become a removal or a keep of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'mounted'
        // ```
        Err(_) => return MountedNow::Mounted,
    };
    // What: `the_answer_about_the_attributes(&answered)` is the decision over the two attributes of that answer.
    // Why: it stands in a function of its own so a control reaches the mask arm too, and `&answered` lends the answer to it, which reads
    // the answer and keeps nothing of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theAnswerAboutTheAttributes(answered)
    // ```
    return the_answer_about_the_attributes(&answered);
}

/// What:
/// `fn the_flags_the_lookup_is_made_with() -> AtFlags` is the flags the one `statx` of this file is asked with.
/// Why:
/// `AT_NO_AUTOMOUNT` is the whole of what this file says about an automount point:
/// the lookup neither triggers one nor answers about the file system a trigger would mount,
/// because a question a pass asks may not mount anything.
/// The flags stand in a function so a control holds that word and fails when a later hand drops it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theFlagsTheLookupIsMadeWith = (): AtFlags => AtFlags.NO_AUTOMOUNT;
/// ```
fn the_flags_the_lookup_is_made_with() -> AtFlags {
    // What: `AtFlags::NO_AUTOMOUNT` is one flag of a lookup, out of `rustix`'s set of them, whose sibling a reader might expect here is
    // `AT_SYMLINK_NOFOLLOW`.
    // Why: it is the only flag a question about one folder carries, so nothing else of the lookup is decided in this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return AtFlags.NO_AUTOMOUNT;
    // ```
    return AtFlags::NO_AUTOMOUNT;
}

/// What:
/// `fn ask_the_kernel(folder: &Path) -> MountedNow` puts one question about one folder to the kernel and hands the whole return value
/// to the decision.
/// Why:
/// This is the only call into the kernel this file makes:
/// the answer,
/// the folder that is not there and the refusals are all decided in `the_answer_about_what_the_kernel_answered`,
/// which a control reaches without a kernel of another age.
/// The path's links are followed,
/// because the folder is one a reading of the table names and that spelling is the kernel's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const askTheKernel = (folder: string): MountedNow => theAnswerAboutWhatTheKernelAnswered(statx(CWD, folder, theFlagsTheLookupIsMadeWith(), StatxFlags.empty()));
/// ```
fn ask_the_kernel(folder: &Path) -> MountedNow {
    // What: `what_the_kernel_answered` is `statx`'s own return value, the answer or the refusal, and nothing of it is read here.
    // Why: this is the one call into the kernel, and nothing of what it returned is decided here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whatTheKernelAnswered = statx(CWD, folder, theFlagsTheLookupIsMadeWith(), StatxFlags.empty())
    // ```
    let what_the_kernel_answered: Result<rustix::fs::Statx, Errno> = statx(
        CWD,
        folder,
        the_flags_the_lookup_is_made_with(),
        StatxFlags::empty(),
    );
    // What: `the_answer_about_what_the_kernel_answered(what_the_kernel_answered)` is the answer this file gives the rule.
    // Why: handing the whole return value over is what lets a control put an answer and a refusal to the same decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theAnswerAboutWhatTheKernelAnswered(whatTheKernelAnswered)
    // ```
    return the_answer_about_what_the_kernel_answered(what_the_kernel_answered);
}

/// What:
/// `static INSTALLED_ANSWER: OnceLock<TheAnswerAProcessIsGiven>` is the answer about mounts now that a control of this crate handed
/// in,
/// and it exists only in a build of the tests.
/// Why:
/// A control may not mount anything and may not write this machine's mounts,
/// so the one state this question is about has to be handed in the way `crate::lean_mounts::install` hands in a table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let installedAnswer: TheAnswerAProcessIsGiven | undefined
/// ```
#[cfg(test)]
static INSTALLED_ANSWER: std::sync::OnceLock<TheAnswerAProcessIsGiven> = std::sync::OnceLock::new();

/// What:
/// `static THE_FILE_SYSTEM_HAS_LEFT: AtomicBool` says whether the file system a control's answer names has gone since the rule asked
/// about it,
/// and it exists only in a build of the tests.
/// Why:
/// The window between the rule's question and the removal's last look is too short to time an unmount into,
/// and the removal asks this same question again just before its rename,
/// so a control that builds that state tells this file that the file system went
/// instead of mounting and unmounting one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let theFileSystemHasLeft = false
/// ```
#[cfg(test)]
static THE_FILE_SYSTEM_HAS_LEFT: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// What:
/// `pub fn the_file_system_leaves_now()` makes every answer of this process from now on read `NotMounted`,
/// for a control that builds the state of a file system that leaves between the rule's question and the removal's last look.
/// Why:
/// A control may not mount or unmount anything (`AGENTS.md` rule `THR`),
/// and the state is the one moment those two questions read differently,
/// so the control flips this value between them rather than handing in a second answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theFileSystemLeavesNow = (): void => { theFileSystemHasLeft = true; };
/// ```
#[cfg(test)]
pub fn the_file_system_leaves_now() {
    THE_FILE_SYSTEM_HAS_LEFT.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// What:
/// `pub enum TheAnswerAProcessIsGiven` is what a control of this crate says about mounts now:
/// the kernel's own answer,
/// or the folders a control names.
/// Why:
/// The two are the states the controls need,
/// and the words of the enum are what a reader of a control meets first.
/// A control that installs no answer says the state a handed-in table describes,
/// which is every folder a reading names mounted now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheAnswerAProcessIsGiven = 'as-the-kernel-answers' | { kind: 'only-these'; mounted: string[] };
/// ```
#[cfg(test)]
pub enum TheAnswerAProcessIsGiven {
    /// The kernel's own answer for every folder,
    /// which is what a pass asks.
    AsTheKernelAnswers,
    /// The folders named here,
    /// and no other folder,
    /// have a file system mounted at them now.
    OnlyThese(
        /// Each folder a file system is mounted at now.
        Vec<std::path::PathBuf>,
    ),
}

/// What:
/// `impl TheAnswerAProcessIsGiven` turns one handed-in answer into the answer for one folder.
/// Why:
/// The rule asks about a folder and has no business knowing which of the three answers a control installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = (a: TheAnswerAProcessIsGiven, folder: string): MountedNow => a === 'as-the-kernel-answers' ? askTheKernel(folder) : a === 'as-the-table-says' ? 'mounted' : a.mounted.includes(folder) ? 'mounted' : 'not-mounted';
/// ```
#[cfg(test)]
impl TheAnswerAProcessIsGiven {
    /// What:
    /// `fn answer(&self, folder: &Path) -> MountedNow` is this answer about the folder.
    /// Why:
    /// One place turns the three words into the one of two answers the rule reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const answer = (folder: string): MountedNow => ...
    /// ```
    fn answer(
        &self,
        folder: &Path,
    ) -> MountedNow {
        return match self {
            // What: the kernel's own answer, which is the same call the binary makes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // askTheKernel(folder)
            // ```
            TheAnswerAProcessIsGiven::AsTheKernelAnswers => ask_the_kernel(folder),
            // What: the folders the control named are the ones a file system is mounted at now.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // mounted.includes(folder) ? 'mounted' : 'not-mounted'
            // ```
            TheAnswerAProcessIsGiven::OnlyThese(mounted) => {
                if mounted.iter().any(|named| {
                    return named.as_path() == folder;
                }) {
                    return MountedNow::Mounted;
                }
                return MountedNow::NotMounted;
            }
        };
    }
}

/// What:
/// `pub fn install_the_answer_about_mounts_now(answer: TheAnswerAProcessIsGiven)` makes `answer` the answer this process is given,
/// for a control that builds a state a host cannot build without mounting something.
/// Why:
/// It is the control of the one question this round adds,
/// and it is installed once per process,
/// like the table itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const installTheAnswerAboutMountsNow = (answer: TheAnswerAProcessIsGiven): void => { if (!installedAnswer.set(answer)) throw new Error('...'); };
/// ```
#[cfg(test)]
pub fn install_the_answer_about_mounts_now(answer: TheAnswerAProcessIsGiven) {
    assert!(
        INSTALLED_ANSWER.set(answer).is_ok(),
        "the answer about mounts now is already set for this process"
    );
}

/// The tests of this question.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "is_a_file_system_mounted_there_now_tests.rs"]
mod is_a_file_system_mounted_there_now_tests;
