//! What:
//!  The linked worktrees a repository's common Git directory registers,
//!  with the branch each one has checked out,
//!  and the ones that were already registered at a moment the caller names.
//! Why:
//!   The registrations are the only list of worktrees a repository owns,
//!  and one file read per worktree names the branch that decides whether it is a candidate at all.
//!  This is the cheap half of the landed sweep:
//!  Git runs only for a branch a merge landed,
//!  never once per registered worktree.
//!  A sweep that reads the list after its merge commit exists would take a worktree another command added in between,
//!  which did not exist when the merge landed,
//!  so the command that runs the merge names the registrations it found before it started
//!  and the sweep removes only those.
//!  Every record of a registration is read by `worktree_registration_proof.rs`,
//!  which opens without waiting for a writer:
//!  a `gitdir` or a `HEAD` that a process names as a named pipe would otherwise hold the person's `git merge`
//!  for ever,
//!  and a registration whose record Git did not write is no registration this sweep can act on
//!  (a cross-vendor review of the landed sweep,
//!  round 208).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const registered = registrationsOf(commonDir); // throws the reason
//! const before = registeredBefore(commonDir); // the names that existed before the merge
//! ```

/// Import the question whether the environment names another store for references or objects.
/// What:
///  A function of this package;
///  it reads three variables of Git's.
/// Why:
///  The record of a worktree does not name its branch when the ref store is moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { environmentNamesAnotherStore } from './whether-the-refs-or-objects-are-kept-elsewhere';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::environment_names_another_store;
use crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::read_record_here;
use std::collections::HashSet;
// What:     `use std::os::unix::ffi::OsStrExt as _;` imports the trait that turns the bytes of a
//           path record into a path without a text conversion in between.
// Why:      A worktree path is bytes, and a text conversion loses any byte that is not UTF-8.
//
// In TS you'd write (pseudocode):
// ```ts
// import { pathFromBytes } from '../path_bytes';
// ```
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// One registration of the repository,
/// with the branch its `HEAD` names when it names one.
/// Why:
///   A registration is the only list entry a repository owns,
/// and a detached `HEAD` is a state a worktree can have:
/// the sweep has no candidate there,
/// because nothing can land on a branch it does not have,
/// while a report about the worktree still has to name it as the worktree it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RegisteredWorktree = { admin: string; worktree: string; branch?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RegisteredWorktree {
    /// The administrative directory.
    pub(crate) admin: PathBuf,
    /// The worktree root the registration names.
    pub(crate) worktree: PathBuf,
    /// The branch its `HEAD` names,
    /// as a full ref name,
    /// or nothing for a detached `HEAD`.
    pub(crate) branch: Option<String>,
}

/// What:
///  Every registration of the repository,
///  in one listing of its `worktrees` folder,
///  with the branch each one's `HEAD` names when it names one.
/// Why:
///   Every question the sweep asks is asked of this one reading,
///  and only what a caller keeps differs:
///  a candidate needs a branch,
///  because nothing can land on a branch a worktree does not have,
///  and the question whether a worktree stands inside another needs the registration itself,
///  whose `HEAD` may name no branch at all.
///  A reader that kept only branch-bearing registrations made a worktree on a detached `HEAD` invisible,
///  and a removal of the worktree around it took that worktree's edit and its own
///  record with it (issue 6428's finding 3).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const registered = registeredWorktrees(commonDir); // throws the reason
/// ```
pub(crate) fn registered_worktrees(common_dir: &Path) -> Result<Vec<RegisteredWorktree>, String> {
    let folder: PathBuf = common_dir.join("worktrees");
    let listing = match std::fs::read_dir(folder.as_path()) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "the registrations in {} cannot be listed ({error})",
                folder.display()
            ));
        }
    };
    let mut found: Vec<RegisteredWorktree> = Vec::new();
    for entry in listing.flatten() {
        let admin: PathBuf = entry.path();
        let Ok(worktree) = recorded_worktree(admin.as_path()) else {
            continue;
        };
        let branch: Option<String> = head_branch(admin.as_path());
        found.push(RegisteredWorktree {
            admin,
            worktree,
            branch,
        });
    }
    return Ok(found);
}

/// What:
///  The Git directory of a listed worktree whose folder is gone,
///  read from the registration in the common Git directory.
/// Why:
///   No Git may start in a folder that is not there,
///  yet an operation a missing worktree's registration records still refuses the branch it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitDirectoryOfMissingWorktree(commonDir, place): string | undefined;
/// ```
pub(crate) fn git_directory_of_missing_worktree(
    common_dir: &Path,
    place: &Path,
) -> Option<PathBuf> {
    let registered: Vec<RegisteredWorktree> = registered_worktrees(common_dir).ok()?;
    if let Some(found) = registered.iter().find(|one| return one.worktree == place) {
        return Some(found.admin.clone());
    }
    if common_dir.parent() == Some(place) {
        return Some(common_dir.to_path_buf());
    }
    return None;
}

/// What:
///  The worktrees this repository registers inside `target`,
///  every registration read,
///  as one list,
///  or the reason one of them cannot be read.
/// Why:
///  A removal of `target` deletes the checkouts and the own Git directories of the worktrees registered inside it,
///  so these are the worktrees whose Git work it takes.
///  The sweep's own list keeps only registrations that name a branch,
///  because only those can land,
///  because only those can land:
///  a reading that answered with that list missed a nested worktree on a detached `HEAD`,
///  whose tracked edit and whose own record then went with the outer worktree (issue 6428,
///  reproduced).
///  So this reading keeps a registration whatever its `HEAD` says.
///  A registration whose folder cannot be told is not in the answer:
///  it would keep every worktree of the repository for one leftover (issue 7294),
///  so `registrations_whose_worktree_cannot_be_told` names those,
///  and the worktree that is to go is asked about them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inside = registrationsARemovalTakes(commonDir, target); // [{ admin, worktree, branch? }], or throws
/// ```
///
/// # Errors
///
/// The words for a `worktrees` folder this cannot list,
/// which keeps the outer worktree rather than reading as "nothing inside".
pub(crate) fn registrations_a_removal_takes(
    common_dir: &Path,
    target: &Path,
) -> Result<Vec<RegisteredWorktree>, String> {
    let folder: PathBuf = common_dir.join("worktrees");
    let listing = match std::fs::read_dir(folder.as_path()) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "the registrations in {} cannot be listed ({error})",
                folder.display()
            ));
        }
    };
    let mut inside: Vec<RegisteredWorktree> = Vec::new();
    for listed in listing {
        // A `worktrees` folder this account may list but whose entries it cannot read is the reason nothing is removed:
        // an entry that cannot be read may name a worktree inside the one being removed.
        let entry = match listed {
            Ok(entry) => entry,
            Err(error) => {
                return Err(format!(
                    "the registrations in {} cannot be listed ({error})",
                    folder.display()
                ));
            }
        };
        let admin: PathBuf = entry.path();
        // What:     `let Ok(worktree) = .. else { continue; }` takes the path out of a success and goes to the next
        //           entry on a failure.
        // Why:      a registration whose folder cannot be told keeps no worktree here. Whether its folder lies below
        //           `target` is asked of `target` itself, by the `.git` files the removal's own walk meets
        //           (`worktree_removal_an_untold_registration_a_pointer_below_names.rs`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const worktree = recordedWorktreeOrUndefined(admin); if (worktree === undefined) continue;
        // ```
        let Ok(worktree) = recorded_worktree(admin.as_path()) else {
            continue;
        };
        if worktree == target || !worktree.starts_with(target) {
            continue;
        }
        let branch: Option<String> = head_branch(admin.as_path());
        inside.push(RegisteredWorktree {
            admin,
            worktree,
            branch,
        });
    }
    return Ok(inside);
}

/// One registration whose worktree cannot be told,
/// and what stops the telling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UntoldRegistration = { admin: string; cause: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct UntoldRegistration {
    /// The administrative directory.
    pub(crate) admin: PathBuf,
    /// The words for why its record names no folder.
    pub(crate) cause: String,
}

/// What:
///  The registrations whose `gitdir` record names no folder:
///  absent,
///  unreadable,
///  or naming no directory of its own.
/// Why:
///   These are what Git's `should_prune_worktree` (`worktree.c`,
///  Git `v2.56.1`) calls prunable unless they are locked,
///  and nothing but a `.git` file in the folder itself can still say where such a worktree is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// registrationsWhoseWorktreeCannotBeTold(commonDir) // UntoldRegistration[], or throws
/// ```
///
/// # Errors
///
/// The words for a `worktrees` folder that cannot be listed.
pub(crate) fn registrations_whose_worktree_cannot_be_told(
    common_dir: &Path
) -> Result<Vec<UntoldRegistration>, String> {
    let mut untold: Vec<UntoldRegistration> = Vec::new();
    // What:     `registered_before` lists the registrations' directories; `?` returns its error to our caller.
    // Why:      one listing of the folder, with one sentence for a folder that cannot be listed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { admins } = registeredBefore(commonDir);
    // ```
    for admin in registered_before(common_dir)?.admins() {
        // What:     `if let Err(cause) = ..` runs the block only for a record that names no folder.
        // Why:      a readable record is the ordinary registration, which the other reading answers for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { recordedWorktree(admin); } catch (cause) { untold.push({ admin, cause }); }
        // ```
        if let Err(cause) = recorded_worktree(admin.as_path()) {
            untold.push(UntoldRegistration {
                admin,
                cause,
            });
        }
    }
    return Ok(untold);
}

/// What:
///  The worktree root one registration's `gitdir` record names,
///  or the reason that record cannot be read.
/// Why:
///  The record is the only thing that says where the worktree is,
///  and its own bytes are the path it names:
///  one that is not text still names a worktree,
///  and the reading keeps every byte it was given rather than putting a replacement character where one stood
///  (issue 6428's finding 4).
///  A record that cannot be read at all may name a worktree inside the one being removed:
///  a reading that answered "not there" for it deletes that worktree's files and its own record with the outer one.
///  A path whose directory has gone is kept as recorded,
///  because a registration Git has not pruned yet may stand for a worktree that is still there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = recordedWorktree(admin); // a path, or throws
/// ```
fn recorded_worktree(admin: &Path) -> Result<PathBuf, String> {
    let bytes: Vec<u8> = match read_record_here(
        admin.join("gitdir").as_path(),
        "the record that names its worktree",
    ) {
        Ok(bytes) => bytes,
        Err(refusal) => {
            return Err(format!("cannot be read ({})", refusal.into_words()));
        }
    };
    // What: the record's own bytes, kept as bytes, never turned into text.
    // Why:  a reader that decoded them put a replacement character where a byte that is not UTF-8 stood,
    //       canonicalized a path that names nothing,
    //       and skipped the registration as one to read,
    //       so a removal of the worktree around it took that worktree's files and its own record
    //       (issue 6428's finding 4).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = Buffer.from(bytes.subarray(0, trimEnd)); // the bytes, never a lossy decode
    // ```
    let recorded: PathBuf = PathBuf::from(std::ffi::OsStr::from_bytes(bytes.trim_ascii_end()));
    let pointer: PathBuf = if recorded.is_absolute() {
        recorded
    } else {
        admin.join(recorded)
    };
    let Some(parent) = pointer.parent() else {
        return Err(String::from("names no directory"));
    };
    // A word that names no folder of its own is a record nothing can place: its own bytes are kept, so a path
    // that is not text resolves like any other, and one that resolves to the registration's own folder names no
    // worktree at all. Its folder is then told by nothing here.
    if parent == admin {
        return Err(String::from("names no folder of its own"));
    }
    return Ok(match std::fs::canonicalize(parent) {
        Ok(resolved) => resolved,
        Err(_) => parent.to_path_buf(),
    });
}

/// What:
///  The branch a registration's `HEAD` names,
///  as a full ref name,
///  or nothing for a detached `HEAD`.
/// Why:
///   A removal that keeps a worktree names it the way the sweep does,
///  by its path and the branch it has checked out,
///  and the registration is the only thing that still says which branch that is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// branchOfRegistration(admin) // 'refs/heads/feature' | undefined
/// ```
pub(crate) fn branch_of_registration(admin: &Path) -> Option<String> {
    return head_branch(admin);
}

/// The branch the registration's `HEAD` names,
/// as a full ref name,
/// or nothing for a detached `HEAD`.
fn head_branch(admin: &Path) -> Option<String> {
    // Under a variable that moves the ref store this record is not the `HEAD` Git reads: no branch is claimed, and a
    //  caller that gets none keeps the worktree.
    if environment_names_another_store() {
        return None;
    }
    let recorded: Vec<u8> = read_record_here(
        admin.join("HEAD").as_path(),
        "the record that names its branch",
    )
    .ok()?;
    let text: String = String::from_utf8(recorded).ok()?;
    let line: &str = text.trim_end();
    let branch: &str = line.strip_prefix("ref: ")?;
    if !branch.starts_with("refs/heads/") {
        return None;
    }
    return Some(branch.to_owned());
}

/// The administrative directories a repository registered at one moment.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct RegisteredBefore {
    /// Their names,
    /// which is what a registration's directory is called and what a removal deletes.
    admins: HashSet<PathBuf>,
}

impl RegisteredBefore {
    /// Whether this registration was already there.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// before.holds(registration) // boolean
    /// ```
    pub(crate) fn holds(
        &self,
        admin: &Path,
    ) -> bool {
        return self.admins.contains(admin);
    }

    /// The administrative directories this set holds,
    /// sorted so two writings of one set read alike.
    pub(crate) fn admins(&self) -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> = self.admins.iter().cloned().collect();
        found.sort();
        return found;
    }

    /// The set of administrative directories a saved sweep record names.
    pub(crate) fn from_admins(admins: Vec<PathBuf>) -> RegisteredBefore {
        return RegisteredBefore {
            admins: admins.into_iter().collect(),
        };
    }
}

/// What:
///  The names of the administrative directories the repository registers now,
///  for a sweep that runs after a merge that has not happened yet.
/// Why:
///   A merge that lands a branch removes the worktrees whose branches it landed,
///  and a worktree added while the merge ran,
///  or after it landed,
///  did not exist when the merge did,
///  so only the names read before it started may be removed.
///  This is one directory read and no file read:
///  the branch of each registration is read after the merge,
///  for the candidates alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// registeredBefore(commonDir) // { admins }, or the reason they cannot be listed
/// ```
///
/// # Errors
///
/// The words for a `worktrees` folder that cannot be listed.
pub(crate) fn registered_before(common_dir: &Path) -> Result<RegisteredBefore, String> {
    let folder: PathBuf = common_dir.join("worktrees");
    let listing = match std::fs::read_dir(folder.as_path()) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(RegisteredBefore::default());
        }
        Err(error) => {
            return Err(format!(
                "the registrations in {} cannot be listed ({error})",
                folder.display()
            ));
        }
    };
    let mut admins: HashSet<PathBuf> = HashSet::new();
    for entry in listing.flatten() {
        admins.insert(entry.path());
    }
    return Ok(RegisteredBefore {
        admins,
    });
}

/// Controls of the reader under the variables that name another store.
#[cfg(test)]
#[path = "worktree_landed_registrations_store_variable_tests.rs"]
mod store_variable_tests;
