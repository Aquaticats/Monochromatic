//! What:
//! What the machine-wide lock's absence means,
//! and the line a person reads when the run may not rest on it.
//! Why:
//! `install`,
//! `prune --managers` and `prune --toolchain` in a checkout remove what only the machine-wide lock still names,
//! so reading that lock's absence as "it names nothing" removes something a lock asks for
//! (F1 of the second-pass read of `0.2.7-alpha.29`).
//! The lock file's own absence is the same answer three states give:
//! nobody ever ran `mpm-shadow install --global`,
//! a person removed the lock,
//! and the folder above it is a mount point whose file system is not mounted.
//! A worktree's lock needs none of this:
//! `git worktree list` reports whether the entry is locked and whether the directory is there,
//! and the three states of a worktree's slot are decided from the slot itself.
//! The machine-wide lock has no such witness,
//! so the rule here asks the three facts that can tell the states apart:
//! what is mounted at the folder above the lock now,
//! whether this tool has recorded a lock at that path before,
//! either because a run read it or because a run wrote it,
//! and whether that folder holds anything at all.
//! A file system mounted at a folder answers for a lock below it only when it is the lock's own folder that is the
//! mount point:
//! a file system mounted above that folder can hide the folder the lock was read in (L-6 of the second-pass read of
//! `0.2.7-alpha.30`),
//! so the record of read locks is asked first when the mounted folder is above the lock's own.
//! It is asked of a lock that is not there,
//! and it answers one of two things:
//! a lock this run could not read,
//! which keeps what it may name and says why,
//! or nothing,
//! which is a lock that names nothing.
//! The rule is the one `cargo-shadow` already applies to the folders its build folder sits in
//! (`package/cargo-shadow/cli/doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`),
//! with this tool's own record of the locks it has read in place of a register of mounts.
//! A caller imports from `worktrees` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type TheFolderAbove = { kind: 'folder'; folder: string } | { kind: 'link-to-nothing'; link: string; target: string } | { kind: 'not-a-folder'; path: string } | { kind: 'cannot-be-listed'; folder: string; why: string }
//! const theFolderAbove = (file: string): TheFolderAbove => ...
//! const theWordForAMachineWideLockThatIsNotThere = (file, mounts, readLocks): UnreadableLock | undefined => ...
//! ```

/// Imports the borrowed and owned path types a lock and its folder are named by.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the shape of a lock a run could not read,
/// which is the answer this rule gives.
use super::UnreadableLock;
/// Imports the lock files a run has read before,
/// which is the only witness a path this tool chose leaves.
use super::the_locks_this_tool_has_read::{
    TheLocksThisToolHasRead,
    read_apart,
    record,
    the_file_in,
};
/// Imports what is mounted now,
/// which tells a mounted folder from the mount point of a file system that is away.
use super::the_mounts_this_process_sees::{
    TheMountsThisProcessSees,
    read,
};
/// Imports the scope whose machine-wide lock this is about,
/// the scope's kind,
/// and the environment the record of read locks is found through.
use super::super::scope::{
    Scope,
    ScopeKind,
};
/// Imports `ToolchainError` from `super::super::error`,
/// which the sentence about a record this run could not write is carried in.
use super::super::error::ToolchainError;
/// Imports the answer to whether an entry is at a path,
/// which is what tells "not there" from "there and unusable".
use std::fs;

/// What:
/// What the deepest folder above a lock that is there is,
/// in the four states a path can be in on the way down to it.
/// Why:
/// The rule below asks a question of that one folder,
/// and a path whose missing part is behind a link to nothing,
/// behind a file,
/// or behind a folder this run cannot list is a path this run could not read at all,
/// whatever the folder above it holds.
/// The link state is the reader's own clause,
/// so a link above the path and a link at the path are one line a person learns once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFolderAbove = { kind: 'folder'; folder: string } | { kind: 'link-to-nothing'; link: string; target: string } | { kind: 'not-a-folder'; path: string } | { kind: 'cannot-be-listed'; folder: string; why: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::toolchain::worktrees) enum TheFolderAbove {
    /// The deepest folder above the lock that is there,
    /// and this run could list it.
    Folder(
        /// The folder itself.
        PathBuf,
    ),
    /// A folder above the lock is a symbolic link whose target is not there,
    /// which is the state a disk that is not mounted and a folder a person moved both leave.
    LinkToNothing {
        /// The link.
        link: PathBuf,
        /// What the link says it points at,
        /// as the link spells it.
        target: PathBuf,
    },
    /// A component above the lock is a file and not a folder,
    /// so no folder holds the lock at all.
    NotAFolder(
        /// The file standing where a folder must be.
        PathBuf,
    ),
    /// A folder above the lock is there and holds entries this run may not list,
    /// so whether a lock is in it cannot be told.
    CannotBeListed {
        /// The folder.
        folder: PathBuf,
        /// The system's own words for why.
        why: String,
    },
}

/// What:
/// The deepest component above `file` that is there,
/// as one of the four states a path can be in.
/// Why:
/// A path below a folder that is not there answers "no such file or directory",
/// and the folder that is there is the one a file system that is not mounted would have to be mounted at,
/// so it is the only thing that can be asked about.
/// A component that is there and cannot be stat'ed at all is no component this run may pass:
/// its own absence is what a folder this run cannot search reports,
/// so it is asked about as a folder that cannot be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theFolderAbove = (file: string): TheFolderAbove => {
///   for (const above of ancestors(file).slice(1)) {
///     let found; try { found = lstatSync(above); } catch { continue; }
///     if (found.isSymbolicLink()) {
///       const target = readlinkSync(above);
///       let resolved; try { resolved = statSync(above); } catch { return { kind: 'link-to-nothing', link: above, target }; }
///       if (!resolved.isDirectory()) return { kind: 'not-a-folder', path: above };
///       return listableOrNot(above);
///     }
///     if (!found.isDirectory()) return { kind: 'not-a-folder', path: above };
///     return listableOrNot(above);
///   }
///   return { kind: 'cannot-be-listed', folder: file, why: 'no folder above this path is there' };
/// }
/// ```
pub(in crate::toolchain::worktrees) fn the_folder_above(file: &Path) -> TheFolderAbove {
    for above in file.ancestors().skip(1) {
        // What: the component's own metadata, which an error says is either not there or not reachable.
        // Why: the walk goes up to the first component the file system can answer for,
        //  and a component it cannot answer for at all is one this run cannot pass through.
        let found: fs::Metadata = match fs::symlink_metadata(above) {
            Ok(found) => found,
            // What: the answer for a component the file system would not describe.
            // Why: "no such file or directory" is a component that is not there, so the walk goes on above it, while
            //  any other answer means this run may not see into that folder at all.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return TheFolderAbove::CannotBeListed {
                    folder: above.to_path_buf(),
                    why: format!("{error}"),
                };
            }
        };
        if found.file_type().is_symlink() {
            // What: what the link says it points at, which a line names so a person can put it back.
            // Why: "the link's target is not there" without the target is a sentence a person has to run `readlink` to
            //  use, and the review of `0.2.7-alpha.29` named that as a Low.
            let target: PathBuf = fs::read_link(above).unwrap_or_else(|_| return above.to_path_buf());
            // What: the answer to whether the link resolves at all, which is the question a link to nothing fails.
            // Why: a link to a folder is the folder itself, so its own contents are what a lock could be in.
            match fs::metadata(above) {
                Ok(resolved) if resolved.is_dir() => return a_folder_or_its_reason(above),
                Ok(_) => {
                    return TheFolderAbove::NotAFolder(above.to_path_buf());
                }
                Err(_) => {
                    return TheFolderAbove::LinkToNothing {
                        link: above.to_path_buf(),
                        target,
                    };
                }
            }
        }
        if !found.is_dir() {
            return TheFolderAbove::NotAFolder(above.to_path_buf());
        }
        return a_folder_or_its_reason(above);
    }
    return TheFolderAbove::CannotBeListed {
        folder: file.to_path_buf(),
        why: "no folder above this path is there".to_string(),
    };
}

/// What:
/// A folder that is there,
/// or the reason this run may not list it.
/// Why:
/// A folder whose entries this run cannot read is a failed read and not an empty folder,
/// and a rule that took it for empty would leave every install it protects to be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aFolderOrItsReason = (folder: string): TheFolderAbove => { try { readdirSync(folder); return { kind: 'folder', folder }; } catch (error) { return { kind: 'cannot-be-listed', folder, why: `${error}` }; } }
/// ```
fn a_folder_or_its_reason(folder: &Path) -> TheFolderAbove {
    return match fs::read_dir(folder) {
        Ok(_) => TheFolderAbove::Folder(folder.to_path_buf()),
        Err(error) => TheFolderAbove::CannotBeListed {
            folder: folder.to_path_buf(),
            why: format!("{error}"),
        },
    };
}

/// What:
/// Whether `folder` holds no entry at all.
/// Why:
/// A mount point whose file system is not mounted is an empty folder,
/// and an empty folder is the one state that says nothing either way,
/// so it is asked rather than guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsNothing = (folder: string): boolean => { try { return readdirSync(folder).length === 0; } catch { return false; } }
/// ```
fn holds_nothing(folder: &Path) -> bool {
    let Ok(mut entries) = fs::read_dir(folder) else {
        return false;
    };
    return entries.next().is_none();
}

/// What:
/// The line for a machine-wide lock that is not there and that this run may not rest an absence on,
/// or nothing when the lock names nothing.
/// Why:
/// The answer decides whether what only that lock names is removed,
/// so each state is named with the one fact that leaves it open and with the thing a person does about it.
/// The link case is the one this function leaves to its reader:
/// a lock path behind a link whose target is not there is answered by
/// `the_state_of_a_lock_that_is_there_and_cannot_be_read_through`,
/// which every role of a lock goes through,
/// so that one state does not earn two lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWordFor = (file: string, mounts: TheMountsThisProcessSees, readLocks: TheLocksThisToolHasRead, recordFile: string | undefined): UnreadableLock | undefined => {
///   const above = theFolderAbove(file);
///   if (above.kind === 'link-to-nothing') return undefined;  // the reader names it
///   if (above.kind === 'cannot-be-listed') return refusal(`is behind the folder ${above.folder}, which this run cannot list (${above.why}), so whether a lock is there cannot be told`);
///   if (above.kind === 'not-a-folder') return refusal(`is in a path whose folder ${above.path} is a file and not a folder, so no lock can be read there`);
///   const folder = above.folder;
///   const inside = isInTheToolsOwnConfigArea(file, folder);
///   let mountedAbove = false;
///   if (mounts.kind === 'could-not-be-read') { if (inside) return refusal(`is not there, and whether a file system is mounted at ${folder} cannot be told (${mounts.why})`); }
///   else if (mounts.points.has(folder)) {
///     if (folder === dirname(file)) return undefined;   // a file system is there and holds no lock
///     mountedAbove = true;                              // a mount above the lock's own folder can hide it
///   }
///   if (readLocks.kind === 'could-not-be-read') return refusal(`is not there, and ... (${readLocks.why}) ...`);
///   if ([...readLocks.locks].some((lock) => lock === folder || lock.startsWith(folder + '/'))) return refusal(`is not there, and this tool has recorded a lock below ${folder} before ...`);
///   if (mountedAbove) return undefined;                  // a file system is mounted above it and no lock was read there
///   if (holdsNothing(folder) && isInTheToolsOwnConfigArea(file, folder)) return refusal(`is not there, and ${folder}, the folder that holds it, is empty ...`);
///   return undefined;
/// }
/// ```
pub(in crate::toolchain::worktrees) fn the_word_for_a_machine_wide_lock_that_is_not_there(
    file: &Path,
    mounts: &TheMountsThisProcessSees,
    read_locks: &TheLocksThisToolHasRead,
    record_file: Option<&Path>,
) -> Option<UnreadableLock> {
    // What: the deepest folder above the lock that is there, and what state it is in.
    // Why: every answer below is a statement about that one folder.
    let above: TheFolderAbove = the_folder_above(file);
    let folder: PathBuf = match above {
        // What: the link's own state, which the reader of every lock names.
        // Why: this run reaches that sentence through the read itself, so naming it here as well would print the same
        //  state twice in one report.
        TheFolderAbove::LinkToNothing {
            ..
        } => return None,
        TheFolderAbove::CannotBeListed {
            folder,
            why,
        } => {
            return Some(UnreadableLock {
                file: file.to_path_buf(),
                state: format!(
                    "is behind the folder {}, which this run cannot list ({why}), so whether a lock is there cannot \
                     be told",
                    folder.display()
                ),
                remedy: format!(
                    "check that this account may search and list {}, then run the command again",
                    folder.display()
                ),
            });
        }
        TheFolderAbove::NotAFolder(path) => {
            return Some(UnreadableLock {
                file: file.to_path_buf(),
                state: format!(
                    "is in a path whose folder {} is a file and not a folder, so no lock can be read there",
                    path.display()
                ),
                remedy: format!(
                    "move that file out of the way, so the folder the machine-wide lock lives in can be made, and \
                     run the command again"
                ),
            });
        }
        TheFolderAbove::Folder(folder) => folder,
    };
    // What: whether that folder is inside the config area this tool owns, which is where a mount point that holds the
    //  machine-wide lock can be.
    // Why: a folder above that area is one whose emptiness says the tool's own tree was never made, so no file system
    //  that holds this lock can be mounted there; without this, a system with no mountinfo to read would keep every
    //  install on an account that never ran `--global`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inside = isInsideTheToolsOwnConfigArea(file, folder);
    // ```
    let inside: bool = is_inside_the_tools_own_config_area(file, &folder);
    // What: whether the mount table names a folder above the lock's own folder, which is a file system this run reads
    //  now and whose answer does not decide the lock's absence on its own.
    // Why: a file system mounted ABOVE the lock's own folder holds a tree of its own, so the folder that held the lock
    //  can be missing from it although a lock was read there; only a mount point AT the lock's own folder holds every
    //  file of the lock's own folder, which is why the record below is asked before this answer is given.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let mountedAbove = false;
    // ```
    let mut mounted_above_the_locks_own_folder: bool = false;
    // What: what is mounted at that folder now, or the reason this run cannot ask.
    // Why: a file system that is mounted there says the lock's absence is the lock's own, which ends the question the
    //  other way, unless the mount is above the lock's own folder: a file system mounted above it can hide the folder
    //  the lock was read in, so the record below is asked before that answer is given.
    //  A table this run could not read says nothing about a folder the tool's own tree could be mounted at.
    match mounts {
        TheMountsThisProcessSees::Names(points) => {
            if points.contains(&folder) {
                // What: whether the folder the table names is the lock's own folder, which is the one folder a mount
                //  point has to be at to hold the lock's own file.
                // Why: a lock missing from the folder a file system is mounted at is a lock that is not on that file
                //  system, and the record's line for it names a lock a person removed or a disk that went away, which
                //  this answer has to stand against.
                if file.parent() == Some(folder.as_path()) {
                    return None;
                }
                mounted_above_the_locks_own_folder = true;
            }
        }
        TheMountsThisProcessSees::CouldNotBeRead(why) => {
            if inside {
                return Some(UnreadableLock {
                    file: file.to_path_buf(),
                    state: format!(
                        "is not there, and whether a file system is mounted at {} cannot be told ({why}), so this \
                         run cannot tell a lock that is not there from one on a disk that is not mounted",
                        folder.display()
                    ),
                    remedy: "mount the file system that holds it and run the command again".to_string(),
                });
            }
        }
    }
    // What: the clause that says what this run reads in place of the folder that held the lock.
    // Why: a mount point above the lock's own folder is a file system that is there now, and a keep line that called it
    //  a disk that is not mounted would tell a person to mount what is already mounted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whatHoldsItNow = mountedAbove
    //   ? 'a file system is mounted at that folder now that holds no lock, which hides the folder the lock was read in, or a person removed that folder'
    //   : 'the folder above this one is a mount point whose file system is not mounted, or it was removed';
    // ```
    let what_holds_it_now: &str = if mounted_above_the_locks_own_folder {
        "a file system is mounted at that folder now that holds no lock, which hides the folder the lock was read in, \
         or a person removed that folder"
    } else {
        "the folder above this one is a mount point whose file system is not mounted, or it was removed"
    };
    // What: the first clause of the way out of that keep, which depends on the same question.
    // Why: a file system that is mounted at that folder needs no mounting, so the command that writes the lock there
    //  again is the way out a person in that state has, and the record's own line is the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theWayOut = mountedAbove
    //   ? 'run `mpm-shadow install --global` to write the machine-wide lock there again'
    //   : 'mount the file system that holds it and run the command again';
    // ```
    let the_way_out: &str = if mounted_above_the_locks_own_folder {
        "run `mpm-shadow install --global` to write the machine-wide lock there again"
    } else {
        "mount the file system that holds it and run the command again"
    };
    // What: whether this tool has recorded a lock behind that folder before, by reading it or by writing it, or the
    //  reason it cannot say.
    // Why: a lock a run read or wrote there is a lock that existed, so the absence now is a folder this run cannot
    //  reach.
    match read_locks {
        TheLocksThisToolHasRead::CouldNotBeRead(why) => {
            return Some(UnreadableLock {
                file: file.to_path_buf(),
                state: format!(
                    "is not there, and the record of the locks this tool has read cannot be read ({why}), so this \
                     run cannot tell a lock that was never there from one behind {}, which it cannot reach",
                    folder.display()
                ),
                remedy: match record_file {
                    Some(record) => format!(
                        "make {} readable, or delete it if no lock was ever read on this account, then run the \
                         command again",
                        record.display()
                    ),
                    None => String::from(
                        "make the record of the locks this tool has read readable, then run the command again",
                    ),
                },
            });
        }
        TheLocksThisToolHasRead::Names(locks) => {
            // What: whether any lock this tool recorded before is that folder or below it.
            // Why: the folder above a lock is the deepest one that was there when the lock was read or written, so a
            //  recorded lock under this folder is one whose own folder was at or below it.
            let recorded_behind_it: bool = locks.iter().any(|lock| return lock.starts_with(&folder));
            if recorded_behind_it {
                return Some(UnreadableLock {
                    file: file.to_path_buf(),
                    // What: the keep line's own clause about the record, whose words hold for a lock a run read and
                    //  for one a run wrote.
                    // Why: `install --global` records the machine-wide lock without ever reading it, so a line that
                    //  said the tool "has read" one would tell a person about a read no run made, and a person who
                    //  knew that would distrust the line that keeps their installs.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const why = `is not there, and this tool has recorded a lock below ${folder} before, which its record of the locks it has read or written names, so ${whatHoldsItNow}`;
                    // ```
                    state: format!(
                        "is not there, and this tool has recorded a lock below {} before, which its record of the \
                         locks it has read or written names, so {what_holds_it_now}",
                        folder.display()
                    ),
                    remedy: match record_file {
                        Some(record) => format!(
                            "{the_way_out}, or delete its line from {} if no machine-wide lock will be at that path \
                             again",
                            record.display()
                        ),
                        None => String::from(the_way_out),
                    },
                });
            }
        }
    }
    // What: whether the mount table named a folder above the lock's own folder that the record above kept nothing for.
    // Why: a file system is mounted there now and the record names no lock below it, so nothing says that folder ever
    //  held the lock, which is the answer the state before anyone ran `--global` gives too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mountedAbove) return undefined;
    // ```
    if mounted_above_the_locks_own_folder {
        return None;
    }
    // What: whether the folder is empty, which is what a mount point whose file system is away leaves.
    // Why: an empty folder cannot be told from that mount point, but only inside this tool's own config area:
    //  above it, the tool's folder tree was never made, and an empty home folder is a state every fresh account is in.
    if inside && holds_nothing(&folder) {
        return Some(UnreadableLock {
            file: file.to_path_buf(),
            state: format!(
                "is not there, and {}, the folder that holds it, is empty, which is what a mount point whose file \
                 system is not mounted leaves and what a folder a person made leaves",
                folder.display()
            ),
            remedy: format!(
                "mount the file system that holds it and run the command again, or run `mpm-shadow install \
                 --global` to write the machine-wide lock there, or remove that empty folder if nothing will be \
                 mounted there"
            ),
        });
    }
    return None;
}

/// What:
/// Whether `folder` is inside the config area this tool owns,
/// which is the folder two levels above the machine-wide lock file.
/// Why:
/// The empty-folder keep is about the mount point this tool's own folder tree sits on,
/// and a folder above that tree is one whose emptiness says the tree was never made:
/// reading a fresh account's empty home folder as an unmounted disk would keep every install for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isInsideTheToolsOwnConfigArea = (file: string, folder: string): boolean => { const area = dirname(dirname(file)); return folder === area || folder.startsWith(area + '/'); }
/// ```
fn is_inside_the_tools_own_config_area(
    file: &Path,
    folder: &Path,
) -> bool {
    let Some(area) = file.parent().and_then(Path::parent) else {
        return false;
    };
    return folder.starts_with(area);
}

/// What:
/// The line for the scope's machine-wide lock,
/// when the lock is not there and this run may not rest on that,
/// or nothing when it names nothing.
/// Why:
/// The two facts the rule reads are files of the account,
/// so the caller that knows the scope is the one that reads them,
/// and the rule itself stays a function of facts a control can plant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theWordForTheScope = (scope: Scope): UnreadableLock | undefined => { const lock = scope.otherScopeLock; if (!lock) return undefined; const record = theFileIn(scope.stateDir); return theWordForAMachineWideLockThatIsNotThere(lock, read(), readApart(record), record); }
/// ```
pub(in crate::toolchain::worktrees) fn the_word_for_the_scope(scope: &Scope) -> Option<UnreadableLock> {
    let lock: &PathBuf = scope.other_scope_lock.as_ref()?;
    let record: PathBuf = the_file_in(&scope.state_dir);
    return the_word_for_a_machine_wide_lock_that_is_not_there(
        lock,
        &read(),
        &read_apart(Some(&record)),
        Some(&record),
    );
}

/// What:
/// Records that this run read the scope's machine-wide lock,
/// and answers the line a person needs when it could not.
/// Why:
/// Only a run that read the lock can say a lock was there,
/// and the run that removes is the run that reads it,
/// so the record is written where the read happens.
/// A dry run and a read-only verb write nothing,
/// and the caller that knows which of those it is passes the answer in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordTheRead = (scope: Scope, writing: boolean): string | undefined => { const lock = scope.otherScopeLock; if (!lock || !writing) return undefined; if (!symlinkMetadataOk(lock)) return undefined; try { readFileSync(lock) } catch { return undefined; } return record(scope.stateDir, lock, 'read'); }
/// ```
pub fn record_that_this_run_read_the_machine_wide_lock(
    scope: &Scope,
    writing: bool,
) -> Option<String> {
    let lock: &PathBuf = scope.other_scope_lock.as_ref()?;
    if !writing {
        return None;
    }
    // What: whether the path is there at all, without following a link.
    // Why: a lock that is not there is the state the rule above judges, and a link is the reader's to name.
    if fs::symlink_metadata(lock).is_err() {
        return None;
    }
    // What: whether this run can read the lock's bytes now, which is what "read" means for a record of reads.
    // Why: a record that said "a lock was read here" about a path this run could not read would keep every install for
    //  ever on evidence no run ever had.
    if fs::read(lock).is_err() {
        return None;
    }
    return record(&scope.state_dir, lock);
}

/// What:
/// Records that this run wrote the scope's own machine-wide lock,
/// and answers the line a person needs when it could not.
/// Why:
/// `mpm-shadow install --global` publishes the machine-wide lock,
/// and it is the one run that learns where the lock is before the folder that holds it stops being reachable.
/// A later run in a checkout reads a lock that is not there as a lock that names nothing,
/// and removes what only that lock asks for,
/// unless the record names a lock at or below the folder the lock's absence left;
/// so without this line an account whose config folder stands on a file system that is away keeps nothing.
/// Only the machine-wide scope's own lock is this lock:
/// a checkout's own lock is its own file,
/// and the machine-wide lock a checkout reads is the `other_scope_lock` that
/// `record_that_this_run_read_the_machine_wide_lock` records when the removal step reads it.
/// A dry run and a read-only verb call none of this,
/// because the caller that knows whether its run wrote the lock asks here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordTheWrite = (scope: Scope): string | undefined => { if (scope.kind !== 'global') return undefined; if (!canRead(scope.lockFile)) return undefined; return record(scope.stateDir, scope.lockFile, 'written'); }
/// ```
pub fn record_that_this_run_wrote_the_machine_wide_lock(scope: &Scope) -> Option<String> {
    // What: whether this scope's own lock is the machine-wide one, which only the machine-wide scope's is.
    // Why: a checkout's own lock is a file git vouches for, and the machine-wide lock that checkout reads is named by
    //  `other_scope_lock`, so recording this scope's own lock there would name a checkout's lock in the account's
    //  record of machine-wide ones.
    if scope.kind != ScopeKind::Global {
        return None;
    }
    // What: whether the lock is there and this run can read its bytes now.
    // Why: a run that published the lock left it whole, and a path this run cannot read is one the record must not
    //  claim a lock is at; the rule above reads the record as evidence that a lock existed at a path, so evidence
    //  weaker than a readable lock must not be written.
    if fs::read(&scope.lock_file).is_err() {
        return None;
    }
    // What: the record's own answer, which is the line a person acts on when the record could not be written.
    // Why: a record this run could not write is what leaves a later run in the out-of-reach state reading that lock as
    //  one that names nothing.
    return record(&scope.state_dir, &scope.lock_file);
}

/// What:
/// Records the machine-wide lock a writing run has left,
/// and answers the failure a run reports when the record does not name it.
/// Why:
/// A lock a run wrote and a lock a run found current are the same lock to a later run,
/// and a record that names neither leaves a checkout reading that lock's absence as a lock that names nothing;
/// so every place a writing run finishes its lock step asks here,
/// and a record this run could not write is a failure of its own work and not a notice:
/// an ordinary notice left the person free to read the run as one that did everything it said,
/// with the installs of that lock unprotected.
/// A run that does not write,
/// a dry run and a read-only verb call none of this,
/// and a checkout's lock is not recorded at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordTheLockLeft = (scope: Scope): void => {
///   const line = recordThatThisRunWroteTheMachineWideLock(scope);
///   if (!line) return;
///   throw new ToolchainError('failure', `the record of the locks this tool has read or written does not name the machine-wide lock ${scope.lockFile}: ${line}`);
/// };
/// ```
pub fn record_the_machine_wide_lock_a_writing_run_left(scope: &Scope) -> Result<(), ToolchainError> {
    // What: the record's own sentence about the lock it could not name, or nothing when it names the lock.
    // Why: the sentence carries the file, the reason and what a person does about it, and this function adds only the
    //  fact that the lock the run left is the one the record does not name.
    let Some(line) = record_that_this_run_wrote_the_machine_wide_lock(scope) else {
        return Ok(());
    };
    return Err(ToolchainError::failure(format!(
        "the record of the locks this tool has read or written does not name the machine-wide lock {}: {line}",
        scope.lock_file.display()
    )));
}

/// The tests of the rule,
/// the record of read locks and the mount table reader.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "the_machine_wide_lock_that_is_not_there_tests.rs"]
mod the_machine_wide_lock_that_is_not_there_tests;
