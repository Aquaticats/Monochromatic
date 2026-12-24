//! What:
//!  Which registration of the invoking repository a worktree directory belongs to,
//! and whether Git would pick that same worktree for the name the person typed.
//! Why:
//!  Git removes only a worktree that its own list for the repository it runs in contains,
//! found first by the last
//!  components of every registered path and only then by the resolved path (`find_worktree` in Git's `worktree.c`).
//! The
//!  `.git` file of a worktree and the `gitdir` file of an administrative directory that name each other prove only that
//!  the pair is consistent,
//! not that the repository the command runs in registered it,
//! and a directory that exists under the typed name proves nothing about the worktree Git would remove for that name.
//! Anything but a registration of the invoking repository that Git would also pick is left to Git,
//! which words its own answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const registration = registrationOf({ commonDir, target, operand }); // throws the reason Git must decide
//! ```

use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::registered_worktree_paths::{
    RegisteredPath,
    ends_with_name_ignoring_case,
    registered_path_git_picks,
    registered_paths,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStrExt;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The registration of one linked worktree in the repository the command runs in.
/// Why:
///   The administrative directory is where the registration lives;
/// its name is the worktree's id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Registration = { id: string; admin: string; worktrees: string; gitdirText: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Registration {
    /// The name of the administrative directory below `worktrees`.
    pub id: OsString,
    /// The canonical administrative directory,
    /// `<common>/worktrees/<id>`.
    pub admin: PathBuf,
    /// The canonical `<common>/worktrees` directory.
    pub worktrees: PathBuf,
    /// The bytes of the `gitdir` file as they were proven to name the worktree,
    /// to compare again before the removal.
    pub gitdir_text: Vec<u8>,
}

/// What:
///  Whether Git's own list holds `target` as one of its worktrees.
/// Why:
///  Git removes only a worktree its list holds,
///  and a path whose folder is gone is only the worktree registered at it:
///  a mistyped path or a case variant is Git's own refusal,
///  and a wrapper that answered for it would read records and mounts over a command Git refuses itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listed = aRegistrationNames('/repo/.git', '/repo/.claude/worktrees/gone');
/// ```
pub(crate) fn a_registration_names(
    common_dir: &Path,
    target: &Path,
) -> bool {
    return a_registration_names_exactly(common_dir, target).unwrap_or(false);
}

/// What:
///  Whether Git's own list holds `target` as one of its worktrees,
///  told apart from a list that could not be read.
/// Why:
///  A list that cannot be read is no answer about what it holds,
///  and a caller that may not act on an unknown list needs the reason;
///  `a_registration_names` answers the same question for the callers that only decide whether Git serves a removal.
///  Each listed path is resolved the way Git resolves one,
///  so a registration that spells the worktree through a symbolic link or relative to itself names the same directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listed: boolean = aRegistrationNamesExactly('/repo/.git', '/repo/.claude/worktrees/gone');
/// ```
pub(crate) fn a_registration_names_exactly(
    common_dir: &Path,
    target: &Path,
) -> Result<bool, String> {
    // What:     `!..is_empty()` is true when the list holds anything.
    // Why:      One registration naming the folder is enough.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return registrationsNaming(commonDir, target).length > 0;
    // ```
    return Ok(!the_registrations_naming(common_dir, target)?.is_empty());
}

/// What:
///     the folder of the one linked registration that names `target`,
///     or absent where none or more than one does.
/// Why:
///     A worktree whose `.git` file is gone is found by its registration's back-link alone,
///     however Git spelled it:
///     relative,
///     or through a symbolic link.
///     Nothing here reads anything below `target`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRegistrationNamingTheFolder(commonDir: string, target: string): string | undefined; // throws the reason
/// ```
pub(crate) fn the_registration_naming_the_folder(
    common_dir: &Path,
    target: &Path,
) -> Result<Option<PathBuf>, String> {
    // What:     a `match` on the whole list as a slice: `[Some(id)]` is exactly one entry, and that a linked one
    //           (`None` stands for the main worktree, which has no registration).
    // Why:      With two registrations there is no saying whose the folder is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found.length === 1 && found[0] !== undefined ? join(commonDir, 'worktrees', found[0]) : undefined;
    // ```
    return match the_registrations_naming(common_dir, target)?.as_slice() {
        [Some(id)] => Ok(Some(common_dir.join("worktrees").join(id))),
        _ => Ok(None),
    };
}

/// What:
///     the registrations whose worktree path Git resolves to `target`,
///     each by its name.
///     `Option<OsString>` is that name,
///     absent for the main worktree.
/// Why:
///     Git's list is the one answer to which folder a registration names,
///     so every question about it reads it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRegistrationsNaming(commonDir: string, target: string): (string | undefined)[]; // throws the reason
/// ```
fn the_registrations_naming(
    common_dir: &Path,
    target: &Path,
) -> Result<Vec<Option<OsString>>, String> {
    let worktrees: PathBuf = common_dir.join("worktrees");
    let registered: Vec<RegisteredPath> = registered_paths(common_dir, worktrees.as_path())?;
    let mut found: Vec<Option<OsString>> = Vec::new();
    for listed in &registered {
        let spelled: PathBuf = PathBuf::from(OsStr::from_bytes(listed.path.as_slice()));
        let resolved: PathBuf =
            crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::path_git_resolves_an_operand_to::path_git_resolves_an_operand_to(
                spelled.as_path(),
            )
            .unwrap_or(spelled);
        if resolved == target {
            found.push(listed.id.clone());
        }
    }
    return Ok(found);
}

/// What:
///  The worktree `git worktree remove` names,
///  read the way Git reads it,
///  whether or not a folder stands at the slot.
/// Why:
///  Git's own list holds a registration's path after the slot's folder is moved aside or deleted,
///  and Git's removal would then delete that registration while the binding record and the clone it names stand
///  (`SPEC.md`,
///  "Removal of a ZFS worktree clone").
///  So the suffix match over the list comes first,
///  and the operand as a path second:
///  a folder that stands answers for itself,
///  and a path whose folder is gone answers only when the list holds it,
///  so no mistyped name reaches a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const target = theWorktreePathGitWouldRemove({ commonDir, start, operand: 'one' });
/// ```
pub(crate) fn the_worktree_path_git_would_remove(
    common_dir: &Path,
    start: Option<&Path>,
    operand: &OsStr,
) -> Option<PathBuf> {
    if let Some(picked) = registered_path_git_picks(common_dir, operand) {
        return Some(picked);
    }
    let target: PathBuf =
        crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::path_git_resolves_an_operand_to::path_git_resolves_an_operand_to(
            start?.join(operand).as_path(),
        )?;
    if target.is_dir() {
        return Some(target);
    }
    return a_registration_names(common_dir, target.as_path()).then_some(target);
}

/// What:
///  The worktree path Git picks for `operand` by the last components of the registered paths,
///  or nothing when it picks none or more than one,
///  or when no folder stands there.
/// Why:
///   Git matches the typed name against the end of every registered worktree path at a directory boundary before it
///  resolves a real path (`find_worktree_by_suffix` in `worktree.c`),
///  so a person may name a worktree by its last component and the wrapper serves the same removal.
/// That comparison is byte for byte unless Git's own `core.ignorecase` setting folds the case,
/// so a name that differs from the registered path only by case picks nothing here:
/// it is Git's answer to give,
/// and a worktree Git would refuse must never be the one this removes.
/// A name two registered paths end in is Git's ambiguous case,
/// which falls back to the resolved path,
///  and no path here resolves to a directory for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathGitPicksForOperand(commonDir: string, operand: string): string | undefined;
/// ```
pub fn path_git_picks_for_operand(
    common_dir: &Path,
    operand: &OsStr,
) -> Option<PathBuf> {
    let resolved: PathBuf = registered_path_git_picks(common_dir, operand)?;
    return resolved.is_dir().then_some(resolved);
}

/// What:
///  The registration of `target` in the repository whose common Git directory is `common_dir`,
/// when it is a linked worktree of that repository.
/// Why:
///   The removal deletes this registration,
/// so its id names the worktree's commit service units,
/// and its `gitdir` text is what the removal proves again before the destroy.
/// Whether Git would also pick this worktree for the name the person typed is the separate question
/// `registration_of` answers.
/// The error is the reason,
/// for the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registeredWorktree(args: { commonDir: string; target: string }): Registration; // throws the reason
/// ```
pub fn registered_worktree(
    common_dir: &Path,
    target: &Path,
) -> Result<Registration, String> {
    let pointer_path: PathBuf = target.join(".git");
    // The pointer is read without waiting for a writer: a named pipe at its name would hold a removal for ever
    //  (`SPEC.md`, "Every wait has a bound").
    let pointer: Vec<u8> = match crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::read_record_here(
        pointer_path.as_path(),
        "the worktree's pointer",
    ) {
        Ok(bytes) => bytes,
        Err(refusal) => {
            if let Some(found) =
                registration_whose_back_link_names(common_dir, pointer_path.as_path())?
            {
                return Ok(found);
            }
            return Err(format!(
                "{}, so this is no linked worktree",
                refusal.into_words()
            ));
        }
    };
    let line: &[u8] = pointer.as_slice();
    // Git's own rule for the pointer, so the directory this reads is the one Git names: the eight bytes `gitdir: `,
    //  then everything before the last carriage return or line feed (`git_directory_of_a_pointer_file`).
    let Some(named) = crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_git_directory_a_pointer_file_names::git_directory_of_a_pointer_file::the_bytes_it_names(line)
    else {
        return Err(format!(
            "{} does not start with `gitdir: `",
            pointer_path.display()
        ));
    };
    let admin: PathBuf = match std::fs::canonicalize(target.join(OsStr::from_bytes(named))) {
        Ok(resolved) => resolved,
        Err(error) => {
            return Err(format!(
                "the administrative directory {} that {} names cannot be resolved ({error})",
                String::from_utf8_lossy(named),
                pointer_path.display()
            ));
        }
    };
    let worktrees: PathBuf = match std::fs::canonicalize(common_dir.join("worktrees")) {
        Ok(resolved) => resolved,
        Err(error) => {
            return Err(format!(
                "{} cannot be resolved ({error}), so this repository has no linked worktree",
                common_dir.join("worktrees").display()
            ));
        }
    };
    if admin.parent() != Some(worktrees.as_path()) {
        return Err(format!(
            "the administrative directory {} of {} is not one of the registrations in {}, the repository this command runs in",
            admin.display(),
            target.display(),
            worktrees.display()
        ));
    }
    let Some(admin_name) = admin.file_name() else {
        return Err(format!("{} has no name", admin.display()));
    };
    let id: OsString = admin_name.to_os_string();
    let gitdir_text: Vec<u8> = match crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::read_record_here(
        admin.join("gitdir").as_path(),
        "the registration's back-link",
    ) {
        Ok(bytes) => bytes,
        Err(refusal) => return Err(refusal.into_words()),
    };
    let recorded: PathBuf = PathBuf::from(OsStr::from_bytes(
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_git_directory_a_pointer_file_names::git_directory_of_a_pointer_file::without_the_line_ends(
            gitdir_text.as_slice(),
        ),
    ));
    // The registration may spell this worktree through a symbolic link or relative to itself; the question is which file it names.
    let recorded_pointer: PathBuf = if recorded.is_absolute() {
        recorded.clone()
    } else {
        admin.join(recorded.as_path())
    };
    if !crate::running_the_real_git_program::deciding_whether_one_path_entry_is_the_real_git::deciding_if_a_path_is_real_git::same_file(
        recorded_pointer.as_path(),
        pointer_path.as_path(),
    ) {
        return Err(format!(
            "{} records {}, not {}",
            admin.join("gitdir").display(),
            recorded_pointer.display(),
            pointer_path.display()
        ));
    }
    return Ok(Registration {
        id,
        admin,
        worktrees,
        gitdir_text,
    });
}

/// What:
///  The registration whose back-link names a worktree's `.git` folder that is a whole repository directory,
///  such as a clone taken before its pointer was exchanged left it,
///  or nothing when the `.git` entry is no directory.
/// Why:
///  An add cut off before it replaced the copied `.git` folder leaves a registered worktree whose `.git` is no
///  pointer file,
///  and the registration's own `gitdir` still names it,
///  so the removal finds the registration the way Git's list does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registrationWhoseBackLinkNames(commonDir: Path, pointerPath: Path): Registration | undefined;
/// ```
fn registration_whose_back_link_names(
    common_dir: &Path,
    pointer_path: &Path,
) -> Result<Option<Registration>, String> {
    let metadata: std::fs::Metadata = match std::fs::symlink_metadata(pointer_path) {
        Ok(found) => found,
        Err(_) => return Ok(None),
    };
    if !metadata.is_dir() {
        return Ok(None);
    }
    let worktrees: PathBuf = match std::fs::canonicalize(common_dir.join("worktrees").as_path()) {
        Ok(resolved) => resolved,
        Err(error) => {
            return Err(format!(
                "{} cannot be resolved ({error}), so this repository has no linked worktree",
                common_dir.join("worktrees").display()
            ));
        }
    };
    let listing: std::fs::ReadDir = match std::fs::read_dir(worktrees.as_path()) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "the registrations in {} cannot be listed ({error})",
                worktrees.display()
            ));
        }
    };
    let mut found: Option<Registration> = None;
    for listed in listing {
        let entry: std::fs::DirEntry = match listed {
            Ok(item) => item,
            Err(error) => {
                return Err(format!(
                    "the registrations in {} cannot be listed ({error})",
                    worktrees.display()
                ));
            }
        };
        let admin: PathBuf = match std::fs::canonicalize(entry.path().as_path()) {
            Ok(resolved) => resolved,
            Err(_) => continue,
        };
        if admin.parent() != Some(worktrees.as_path()) {
            continue;
        }
        let gitdir_text: Vec<u8> = match crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::read_record_here(
            admin.join("gitdir").as_path(),
            "the registration's back-link",
        ) {
            Ok(bytes) => bytes,
            Err(_) => continue,
        };
        let recorded: PathBuf = PathBuf::from(OsStr::from_bytes(
            crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_git_directory_a_pointer_file_names::git_directory_of_a_pointer_file::without_the_line_ends(
                gitdir_text.as_slice(),
            ),
        ));
        let recorded_pointer: PathBuf = if recorded.is_absolute() {
            recorded
        } else {
            admin.join(recorded.as_path())
        };
        if !crate::running_the_real_git_program::deciding_whether_one_path_entry_is_the_real_git::deciding_if_a_path_is_real_git::same_file(
            recorded_pointer.as_path(),
            pointer_path,
        ) {
            continue;
        }
        if found.is_some() {
            return Err(format!(
                "more than one registration in {} names {}",
                worktrees.display(),
                pointer_path.display()
            ));
        }
        found = Some(Registration {
            id: entry.file_name(),
            admin,
            worktrees: worktrees.clone(),
            gitdir_text,
        });
    }
    return Ok(found);
}

/// What:
///  The registration of `target` in the repository whose common Git directory is `common_dir`,
/// when it is a linked worktree of that repository that Git would also pick for `operand`.
/// Why:
///   See the module description.
/// The error is the reason,
/// for the log;
/// the removal is then left to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registrationOf(args: { commonDir: string; target: string; operand: string }): Registration; // throws the reason
/// ```
pub fn registration_of(
    common_dir: &Path,
    target: &Path,
    operand: &OsStr,
) -> Result<Registration, String> {
    let registration: Registration = registered_worktree(common_dir, target)?;
    let registered: Vec<RegisteredPath> =
        registered_paths(common_dir, registration.worktrees.as_path())?;
    for other in registered {
        // The registration this removal deletes is the worktree's own and the answer Git gives for it; every other one
        // that Git's suffix match could take the name for is a second worktree to Git, even when its path names the same
        // directory through a symbolic link, and then the name is Git's to answer.
        if other.id.as_deref() == Some(registration.id.as_os_str()) {
            continue;
        }
        if ends_with_name_ignoring_case(other.path.as_slice(), operand.as_bytes()) {
            return Err(format!(
                "another registration, {}, ends in the name {} at a directory boundary, ignoring ASCII case, so Git could pick it instead of {}",
                String::from_utf8_lossy(other.path.as_slice()),
                operand.to_string_lossy(),
                target.display()
            ));
        }
    }
    return Ok(registration);
}

/// Registry controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_remove_registry_tests.rs"]
mod tests;
