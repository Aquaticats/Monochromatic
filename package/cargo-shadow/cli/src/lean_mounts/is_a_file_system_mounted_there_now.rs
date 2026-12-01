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
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type MountedNow = 'mounted' | 'not-mounted';
//! export const isAFileSystemMountedThereNow = (folder: string): MountedNow
//! ```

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
/// `fn ask_the_kernel(folder: &Path) -> MountedNow` is the kernel's own answer about whether the folder is the root of a mount now.
/// Why:
/// The lookup does not follow an automount (`AT_NO_AUTOMOUNT`),
/// because a question a pass asks may not mount anything:
/// a folder that is an automount point is answered about the mount that is there,
/// and a file system that appears only when something walks into it is not made to appear here.
/// The path's links are followed,
/// because the folder is one a reading of the table names and that spelling is the kernel's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const askTheKernel = (folder: string): MountedNow => {
///   try {
///     const found = statx(CWD, folder, AtFlags.NO_AUTOMOUNT, StatxFlags.empty());
///     if (!found.stx_attributes_mask.has(StatxAttributes.MOUNT_ROOT)) return 'mounted';
///     return found.stx_attributes.has(StatxAttributes.MOUNT_ROOT) ? 'mounted' : 'not-mounted';
///   } catch (error) {
///     if (error === Errno.NOENT) return 'not-mounted';
///     return 'mounted';
///   }
/// };
/// ```
fn ask_the_kernel(folder: &Path) -> MountedNow {
    // What: `found` is the kernel's answer about the folder: its attributes, the mask of the attributes this kernel reports, and the
    // rest of what `statx` fills in, which this file does not read.
    // Why: two bits of that answer decide the question, and nothing else in it is asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = statx(CWD, folder, AtFlags.NO_AUTOMOUNT, StatxFlags.empty())
    // ```
    let found: rustix::fs::Statx =
        match statx(CWD, folder, AtFlags::NO_AUTOMOUNT, StatxFlags::empty()) {
            // What: the kernel answered, and the two attributes decide below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // (answer) => answer
            // ```
            Ok(answer) => answer,
            // What: the kernel has no such folder, which is a folder no file system is mounted at.
            // Why: a mount point whose own folder went with its dataset is this answer, and the table's line for it is stale.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error === Errno.NOENT) return 'not-mounted'
            // ```
            Err(Errno::NOENT) => return MountedNow::NotMounted,
            // What: every other refusal, which includes a kernel before `statx` (`ENOSYS`) and a folder this account may not
            // search (`EACCES`), leaves the reading of the table standing.
            // Why: a question this file could not put to the kernel may not become a removal or a keep of its own.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'mounted'
            // ```
            Err(_) => return MountedNow::Mounted,
        };
    // What: `found.stx_attributes_mask` says which attributes this kernel and this file system report at all.
    // Why: `STATX_ATTR_MOUNT_ROOT` came in Linux 5.8 (`statx(2)`),
    // and a kernel that does not report it never says `no`,
    // which must not be read as `no`: an older kernel would otherwise keep every absence under every mount point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!found.stx_attributes_mask.has(StatxAttributes.MOUNT_ROOT)) return 'mounted'
    // ```
    if !found
        .stx_attributes_mask
        .contains(StatxAttributes::MOUNT_ROOT)
    {
        return MountedNow::Mounted;
    }
    // What: `found.stx_attributes` says whether the folder is the root of a mount now.
    // Why: this is the answer the question was asked for, and `statx(2)` words the attribute "The file is the root of a mount".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found.stx_attributes.has(StatxAttributes.MOUNT_ROOT) ? 'mounted' : 'not-mounted'
    // ```
    if found
        .stx_attributes
        .contains(StatxAttributes::MOUNT_ROOT)
    {
        return MountedNow::Mounted;
    }
    return MountedNow::NotMounted;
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
