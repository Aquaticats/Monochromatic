//! What:
//!  The shapes a path holder of this command's own mount namespace is spoken
//!  in:
//!  which read showed a process holding the clone,
//!  the row one holder is answered as,
//!  what a pass over this account's processes came to,
//!  and the clone's mount point one path stands under.
//! Why:
//!  A process of this command's own mount namespace holds a clone through a
//!  path rather than through a copy of its mount table,
//!  so no namespace scan names it
//!  (`clone_holder_scan/holder_scan.rs` keeps the reader's own mounts apart for
//!  that reason),
//!  and the read that finds it answers rows the act can weigh without learning a
//!  second vocabulary.
//!  The design names seven reads:
//!  a working directory,
//!  a root,
//!  an open file,
//!  the program it runs,
//!  a mapped file,
//!  a thread's own working directory,
//!  and a bound socket
//!  (`doc/planning/cli-git-zfs-a-two-force-removal-ends-what-stops-the-clones-unmount-before-the-plan-design.md`,
//!  "What an answer unlocks").
//!  Four of them are the act's own words already
//!  (`the_tasks_a_holder_namespace_has.rs`,
//!  `HowItHolds`),
//!  and two are not:
//!  the enum there has no word for a running program and none for a bound
//!  socket,
//!  and this round may not write that file.
//!  So the words the read answers in are this file's,
//!  each of the act's four spelled the same,
//!  with the bridge back to the act's enum in `as_the_act_spells_it`.
//!  A read that could not be made is a blind spot and travels beside the rows,
//!  because a process this account may not look into is not a process that holds
//!  nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const seen: ThePathHoldersTheCommandSees = thePathHoldersTheCommandsNamespaceHas({ recordsRoot: '/proc', namespace: 'mnt:[…]', mountPoints: ['/srv/slot'] });
//! seen.holders[0].how; // 'working-directory' | 'root' | 'open-file' | 'running-program' | 'mapping' | 'socket'
//! ```

use crate::worktree_clone_forced_removal::holder_preflight::AHolderProvedEndable;
use crate::worktree_clone_forced_removal::the_reads_of_one_process_of_the_commands_namespace::{
    ASocketTheTableLists,
    EXECUTABLE_LINK,
    OneLink,
    OneListing,
    one_link_of_a_task,
    the_paths_the_descriptors_name,
    the_paths_the_mappings_name,
    the_paths_the_threads_have_as_their_working_directory,
};
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::{
    HowItHolds,
    ROOT_LINK,
    WORKING_DIRECTORY_LINK,
    is_under,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Which read showed one process of this command's own namespace holding the
///  clone.
/// Why:
///  A person reading the removal's line asks why that process was ended,
///  so each row names the one read that showed it,
///  and the design's seven reads are spelled here:
///  four are the act's own words
///  (`the_tasks_a_holder_namespace_has.rs`,
///  `HowItHolds`)
///  and two are this file's alone,
///  because the act's enum has no word for a running program and none for a
///  bound socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AReadThatShowsAPathHolder = 'working-directory' | 'root' | 'open-file' | 'running-program' | 'mapping' | 'socket';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AReadThatShowsAPathHolder {
    /// Its working directory,
    /// or one of its threads' working directories,
    /// is under the clone.
    WorkingDirectory,
    /// Its root is under the clone.
    Root,
    /// One of its descriptors names a file under the clone.
    OpenFile,
    /// The program it runs is a file under the clone.
    RunningProgram,
    /// One of its mappings names a file under the clone.
    Mapping,
    /// One of its descriptors is a socket whose address lies under the clone.
    Socket,
}

impl AReadThatShowsAPathHolder {
    /// What:
    ///  The word a report,
    ///  a journal entry or a control names this read by.
    /// Why:
    ///  The act's journal field is what a person searches for one kind of
    ///  holding,
    ///  so a kind a later round weighs has to have one stable spelling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const word = how; // 'working-directory'
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            AReadThatShowsAPathHolder::WorkingDirectory => "working-directory",
            AReadThatShowsAPathHolder::Root => "root",
            AReadThatShowsAPathHolder::OpenFile => "open-file",
            AReadThatShowsAPathHolder::RunningProgram => "running-program",
            AReadThatShowsAPathHolder::Mapping => "mapping",
            AReadThatShowsAPathHolder::Socket => "socket",
        };
    }

    /// What:
    ///  The words a sentence a person reads uses for this read.
    /// Why:
    ///  A sentence says "holds it in its working directory" and not
    ///  "holds it in its working-directory",
    ///  so the words of a line and of a report are not the same text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const said = { 'working-directory': 'its working directory', ... }[how];
    /// ```
    pub fn said(self) -> &'static str {
        return match self {
            AReadThatShowsAPathHolder::WorkingDirectory => "its working directory",
            AReadThatShowsAPathHolder::Root => "its root",
            AReadThatShowsAPathHolder::OpenFile => "an open file",
            AReadThatShowsAPathHolder::RunningProgram => "the program it runs",
            AReadThatShowsAPathHolder::Mapping => "a mapping",
            AReadThatShowsAPathHolder::Socket => "a bound socket",
        };
    }

    /// What:
    ///  The act's own word for this read,
    ///  where the act has one.
    /// Why:
    ///  The act's table is asked what may be done to a holder of a kind
    ///  (`holder_endings.rs`),
    ///  and a row carries the read that showed the holder,
    ///  so the four reads both vocabularies hold are translated here once and a
    ///  caller never guesses which of the two it has.
    ///  The program a process runs and the socket it bound answer nothing,
    ///  because the act's enum has no word for either yet:
    ///  the first is a word `HowItHolds` would have to grow,
    ///  and the round that prints a line for such a holder writes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const owners = { 'working-directory': 'working-directory', 'root': 'root', 'open-file': 'open-file', 'mapping': 'mapping' };
    /// return owners[how] ?? undefined;
    /// ```
    pub(crate) fn as_the_act_spells_it(self) -> Option<HowItHolds> {
        return match self {
            AReadThatShowsAPathHolder::WorkingDirectory => Some(HowItHolds::WorkingDirectory),
            AReadThatShowsAPathHolder::Root => Some(HowItHolds::Root),
            AReadThatShowsAPathHolder::OpenFile => Some(HowItHolds::OpenFile),
            AReadThatShowsAPathHolder::Mapping => Some(HowItHolds::Mapping),
            AReadThatShowsAPathHolder::RunningProgram => None,
            AReadThatShowsAPathHolder::Socket => None,
        };
    }
}

/// What:
///  One process of this command's own mount namespace that a read shows holding
///  the clone.
/// Why:
///  The act names a task by the pair of its number and its start time,
///  and a person's line names the process's number,
///  its command word,
///  the mount point it stood under and the read that found it,
///  so one value carries every fact those two readers need rather than a second
///  read that could disagree with the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type APathHolderTheCommandsNamespaceHas = { proved; command; session; mountPoint; how };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct APathHolderTheCommandsNamespaceHas {
    /// The pair and kind the act's request names the task by,
    /// which the round that ends such a holder hands the signal stage.
    pub proved: AHolderProvedEndable,
    /// The kernel's name for the process,
    /// which the line a person reads names beside its number.
    pub command: String,
    /// The session the process belongs to,
    /// which the journal line carries.
    pub session: i32,
    /// The clone's mount point the read found the process under,
    /// as this command's namespace spells it.
    pub mount_point: PathBuf,
    /// The read that showed this process holds the clone.
    pub how: AReadThatShowsAPathHolder,
}

impl APathHolderTheCommandsNamespaceHas {
    /// What:
    ///  The words a sentence a person reads uses for the read that found this
    ///  holder.
    /// Why:
    ///  The row carries the read,
    ///  and the sentence that names an ending says it,
    ///  so the words are asked of the row rather than of the enum at a call site
    ///  that would have to match seven variants to say one thing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// row.said() // 'its working directory'
    /// ```
    pub fn said(&self) -> &'static str {
        return self.how.said();
    }
}

/// What:
///  Everything one read of this account's processes came to:
///  one row per holder,
///  and one sentence per read of one process this account could not make.
/// Why:
///  A removal that ended a process on the strength of a read that could have
///  been wrong is worse than one that refused,
///  and a process this account may not read is exactly a read that could have
///  been wrong:
///  `cwd`,
///  `root`,
///  `exe`,
///  `fd` and `ns/mnt` are refused with `EACCES` for a program that hides itself
///  from every reader
///  (`PR_SET_DUMPABLE` 0,
///  measured on this host in `worktree/worktree_process_inside.rs`),
///  so such a process travels as a blind spot and never as a process that holds
///  nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThePathHoldersTheCommandSees = { holders; blind };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ThePathHoldersTheCommandSees {
    /// One row per process something shows to hold the clone,
    /// in the kernel's own order of their numbers.
    pub holders: Vec<APathHolderTheCommandsNamespaceHas>,
    /// One sentence per read of one process this read could not make,
    /// naming the process and what the kernel refused.
    pub blind: Vec<String>,
}

/// What:
///  The clone of the command's own namespace,
///  as one read of this account's processes is made of it.
/// Why:
///  A release reads `/proc` and a control reads a fixture tree,
///  so the root travels with the request rather than being a constant,
///  and the namespace and the clone's mounts travel too,
///  because one control asks about several of each and the code must not decide
///  either from the machine it runs on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCommandsOwnNamespace = { recordsRoot; namespace; mountPoints };
/// ```
pub struct TheCommandsOwnNamespace<'a> {
    /// The tree the kernel's process records are read under,
    /// which a control hands its own fixture to.
    pub records_root: &'a Path,
    /// The mount namespace's kernel identity,
    /// such as `mnt:[4026532001]`,
    /// which every process this read keeps is checked against.
    pub namespace: &'a str,
    /// The clone's mount points in that namespace,
    /// as that namespace spells them,
    /// which every path a read names is compared with.
    pub mount_points: &'a [PathBuf],
}

/// What:
///  What one pass over one process's own reads came to.
/// Why:
///  Three answers stay apart:
///  a process something shows holding the clone,
///  a process whose reads name nothing under it,
///  and a process that ended while it was read,
///  because only the first is a process a removal may end and the last is churn
///  the next pass does not meet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatOneTaskShows = { kind: 'holds'; how; mountPoint } | { kind: 'holds-nothing'; blind } | { kind: 'gone' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WhatOneTaskShows {
    /// Something under the clone names this process.
    Holds {
        /// The read that showed it.
        how: AReadThatShowsAPathHolder,
        /// The clone's mount point the read found it under.
        mount_point: PathBuf,
    },
    /// No read of this process named anything under the clone,
    /// or one of them could not be made.
    HoldsNothing {
        /// One sentence per read this process refused,
        /// empty when every read was made.
        blind: Vec<String>,
    },
    /// The process ended while it was read,
    /// which is churn and neither a holder nor a blind spot.
    Gone,
}

/// What:
///  The clone's mount point one path stands under,
///  or nothing when it stands under none of them.
/// Why:
///  A row names where the holder keeps the clone,
///  and a sentence that named a namespace's number would tell a person nothing
///  about a holder of the command's own namespace:
///  the mount point is the one path a person recognizes.
///  The first mount point that holds the path answers,
///  because a clone's nested mounts are listed from the outermost inward and
///  the slot itself is the one a removal unmounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const point = mountPoints.find((one) => isUnder(path, [one]));
/// ```
pub(crate) fn the_mount_point_above(
    path: &Path,
    mount_points: &[PathBuf],
) -> Option<PathBuf> {
    for one in mount_points {
        if is_under(path, std::slice::from_ref(one)) {
            // What: the mount point this path stands under, as that namespace spells it.
            // Why: the row names it, and the slot the removal unmounts is one of them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return point;
            // ```
            return Some(one.clone());
        }
    }
    // What: no mount point of the clone holds this path.
    // Why: a path outside every mount point is nobody's holding, and a caller must tell it from one inside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  The sentence one read of one process answers when this account may not make
///  it.
/// Why:
///  Every such sentence says which process,
///  which read,
///  and what the kernel refused,
///  and one shape for all of them is what a refusal later quotes without
///  learning five.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`${what} of ${task} could not be read: ${refusal}`);
/// ```
fn a_read_that_could_not_be_made(
    what: &str,
    task: &Path,
    refusal: &str,
) -> String {
    return format!("{what} of {} could not be read: {refusal}", task.display());
}

/// What:
///  What the reads of one process say about the clone:
///  a working directory,
///  a root,
///  the program it runs,
///  an open file,
///  a mapped file,
///  a thread's own working directory,
///  and a bound socket.
/// Why:
///  The answer is three-way on purpose:
///  a process something shows holding the clone is a row a removal may weigh,
///  a process whose reads name nothing under it is left alone,
///  and a process that ended while it was read is churn the next pass does not
///  meet,
///  and only the second may carry a blind spot beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shows = whatOneTaskShows(task, ['/srv/slot'], sockets);
/// ```
pub fn what_one_task_shows(
    task: &Path,
    mount_points: &[PathBuf],
    sockets: &[ASocketTheTableLists],
) -> WhatOneTaskShows {
    let mut blind: Vec<String> = Vec::new();
    for (link, how, named) in [
        (
            WORKING_DIRECTORY_LINK,
            AReadThatShowsAPathHolder::WorkingDirectory,
            "working directory",
        ),
        (ROOT_LINK, AReadThatShowsAPathHolder::Root, "root"),
        (
            EXECUTABLE_LINK,
            AReadThatShowsAPathHolder::RunningProgram,
            "program",
        ),
    ] {
        match one_link_of_a_task(task, link) {
            OneLink::Names(path) => {
                if let Some(mount_point) =
                    the_mount_point_above(path.as_path(), mount_points)
                {
                    return WhatOneTaskShows::Holds {
                        how,
                        mount_point,
                    };
                }
            }
            OneLink::Ended => return WhatOneTaskShows::Gone,
            OneLink::NamesNothing => {}
            OneLink::Refused(refusal) => {
                blind.push(a_read_that_could_not_be_made(named, task, refusal.as_str()));
            }
        }
    }
    match the_paths_the_descriptors_name(task) {
        OneListing::Named(paths, inodes) => {
            for path in &paths {
                if let Some(mount_point) =
                    the_mount_point_above(path.as_path(), mount_points)
                {
                    return WhatOneTaskShows::Holds {
                        how: AReadThatShowsAPathHolder::OpenFile,
                        mount_point,
                    };
                }
            }
            // What: the address of every socket this process holds, looked up by the inode its descriptor named.
            // Why:  a descriptor of a socket names no path, so the clone's mount point is found through the
            //       table's own answer for that inode rather than through the descriptor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const inode of inodes) { const socket = sockets.find((one) => one.inode === inode); ... }
            // ```
            for inode in &inodes {
                let Some(socket) = sockets.iter().find(|one| return one.inode == *inode) else {
                    continue;
                };
                if let Some(mount_point) =
                    the_mount_point_above(socket.at.as_path(), mount_points)
                {
                    return WhatOneTaskShows::Holds {
                        how: AReadThatShowsAPathHolder::Socket,
                        mount_point,
                    };
                }
            }
        }
        OneListing::Ended => return WhatOneTaskShows::Gone,
        OneListing::Refused(refusal) => {
            blind.push(a_read_that_could_not_be_made(
                "the open files",
                task,
                refusal.as_str(),
            ));
        }
    }
    match the_paths_the_mappings_name(task) {
        OneListing::Named(paths, _inodes) => {
            for path in &paths {
                if let Some(mount_point) =
                    the_mount_point_above(path.as_path(), mount_points)
                {
                    return WhatOneTaskShows::Holds {
                        how: AReadThatShowsAPathHolder::Mapping,
                        mount_point,
                    };
                }
            }
        }
        OneListing::Ended => return WhatOneTaskShows::Gone,
        OneListing::Refused(refusal) => {
            blind.push(a_read_that_could_not_be_made(
                "the mappings",
                task,
                refusal.as_str(),
            ));
        }
    }
    match the_paths_the_threads_have_as_their_working_directory(task) {
        OneListing::Named(paths, _inodes) => {
            for path in &paths {
                if let Some(mount_point) =
                    the_mount_point_above(path.as_path(), mount_points)
                {
                    return WhatOneTaskShows::Holds {
                        how: AReadThatShowsAPathHolder::WorkingDirectory,
                        mount_point,
                    };
                }
            }
        }
        OneListing::Ended => return WhatOneTaskShows::Gone,
        OneListing::Refused(refusal) => {
            blind.push(a_read_that_could_not_be_made(
                "a thread's working directory",
                task,
                refusal.as_str(),
            ));
        }
    }
    return WhatOneTaskShows::HoldsNothing {
        blind,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_path_holders_the_commands_namespace_has_tests.rs"]
mod tests;
