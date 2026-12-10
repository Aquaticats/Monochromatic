//! What:
//!  Which registration of the invoking repository a worktree directory belongs to,
//! and whether Git would pick that same
//!  worktree for the name the person typed.
//! Why:
//!  Git removes only a worktree that its own list for the repository it runs in contains,
//! found first by the last
//!  components of every registered path and only then by the resolved path (`find_worktree` in Git's `worktree.c`).
//! The
//!  `.git` file of a worktree and the `gitdir` file of an administrative directory that name each other prove only that
//!  the pair is consistent,
//! not that the repository the command runs in registered it,
//! and a directory that exists under
//!  the typed name proves nothing about the worktree Git would remove for that name.
//! Anything but a registration of the
//!  invoking repository that Git would also pick is left to Git,
//! which words its own answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const registration = registrationOf({ commonDir, target, operand }); // throws the reason Git must decide
//! ```

use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};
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
///  Where `operand` starts inside `candidate` when the two meet at a directory boundary,
/// or nothing when the operand is empty or longer than the path.
/// Why:
///   Git's match by last components (`find_worktree_by_suffix` in `worktree.c`) asks every candidate those same two
/// questions,
/// and the two comparisons below differ only in the answer they take from the bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastComponentsStart(candidate: Uint8Array, operand: Uint8Array): number | undefined;
/// ```
fn last_components_start(
    candidate: &[u8],
    operand: &[u8],
) -> Option<usize> {
    if operand.is_empty() || operand.len() > candidate.len() {
        return None;
    }
    let start: usize = candidate.len() - operand.len();
    let at_boundary: bool = start == 0 || candidate[start - 1] == b'/';
    return at_boundary.then_some(start);
}

/// What:
///  Whether Git's match by last components finds `candidate` for `operand` by the operand's own bytes.
/// Why:
///   Git compares that suffix with `fspathcmp`,
/// which folds ASCII case only when `core.ignorecase` says so
/// (Git's `dir.c`),
/// so a byte match is one Git picks under either setting.
/// This is the comparison that picks the worktree to remove:
/// a name Git would refuse never removes another worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endsWithName(candidate: string, operand: string): boolean;
/// ```
fn ends_with_name(
    candidate: &[u8],
    operand: &[u8],
) -> bool {
    let Some(start) = last_components_start(candidate, operand) else {
        return false;
    };
    return candidate[start..].eq(operand);
}

/// What:
///  Whether Git's match by last components could find `candidate` for `operand` under any `core.ignorecase`
/// setting:
/// the same directory boundary,
/// with ASCII case ignored.
/// Why:
///   The guard that declines a removal must not miss a name Git's suffix match could take for another worktree,
/// and a looser match only sends more removals to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endsWithNameIgnoringCase(candidate: string, operand: string): boolean;
/// ```
fn ends_with_name_ignoring_case(
    candidate: &[u8],
    operand: &[u8],
) -> bool {
    let Some(start) = last_components_start(candidate, operand) else {
        return false;
    };
    return candidate[start..].eq_ignore_ascii_case(operand);
}

/// What:
///  One worktree path of Git's list,
/// with the name of the `worktrees/<id>` directory that records it.
/// Why:
///   Git's suffix match counts registrations,
/// so two registrations whose paths name one directory through a symbolic link are still two answers to it;
/// the registration a removal deletes is therefore known by its id,
/// never by the file its path names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RegisteredPath = { id: string | undefined; path: Uint8Array };
/// ```
struct RegisteredPath {
    /// The name of the administrative directory below `worktrees`,
    /// or nothing for the main checkout.
    id: Option<OsString>,
    /// The worktree path as Git's list holds it,
    /// bytes and all.
    path: Vec<u8>,
}

/// What:
///  Every worktree path the repository lists:
/// the main one,
/// and each `gitdir` of `worktrees/*`,
/// as Git reads them,
/// each with the registration that records it.
/// Why:
///   The list Git matches the typed name against.
/// A `gitdir` file Git skips (unreadable or empty) is skipped;
/// a
///  `worktrees` directory that cannot be listed leaves the list unknown,
/// which is an error.
/// A record is read the way the target's own records are read:
/// without following a link,
/// up to the bytes Git writes,
/// and without waiting for a writer,
/// so a `gitdir` that is a named pipe is skipped as one Git would skip
/// instead of holding the removal inside `open(2)` for ever
/// (`SPEC.md`,
/// "Every wait has a bound").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registeredPaths(commonDir: string): RegisteredPath[];
/// ```
fn registered_paths(
    common_dir: &Path,
    worktrees: &Path,
) -> Result<Vec<RegisteredPath>, String> {
    let mut paths: Vec<RegisteredPath> = Vec::new();
    let main: &[u8] = common_dir.as_os_str().as_bytes();
    paths.push(RegisteredPath {
        id: None,
        path: main.strip_suffix(b"/.git").unwrap_or(main).to_vec(),
    });
    let listing = match std::fs::read_dir(worktrees) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(paths),
        Err(error) => {
            return Err(format!(
                "the registrations in {} cannot be listed ({error})",
                worktrees.display()
            ));
        }
    };
    for found in listing {
        let entry: std::fs::DirEntry = match found {
            Ok(listed) => listed,
            Err(error) => {
                return Err(format!(
                    "the registrations in {} cannot be listed ({error})",
                    worktrees.display()
                ));
            }
        };
        // A registration Git would skip is skipped here too: one whose record is missing, unreadable, no regular file Git writes,
        //  or larger than a record. A named pipe at the name would wait inside `open(2)` for a writer that may never come.
        let Ok(text) = crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_registration_proof::read_record_here(
            entry.path().join("gitdir").as_path(),
            "a registration's back-link",
        ) else {
            continue;
        };
        let trimmed: &[u8] = text.trim_ascii_end();
        if trimmed.is_empty() {
            continue;
        }
        let path: &[u8] = trimmed.strip_suffix(b"/.git").unwrap_or(trimmed);
        let spelled: Vec<u8> = if path.starts_with(b"/") {
            path.to_vec()
        } else {
            // A relative record is relative to the administrative directory.
            let joined: PathBuf = entry.path().join(OsStr::from_bytes(path));
            std::fs::canonicalize(joined.as_path())
                .unwrap_or(joined)
                .into_os_string()
                .into_vec()
        };
        paths.push(RegisteredPath {
            id: Some(entry.file_name()),
            path: spelled,
        });
    }
    return Ok(paths);
}

/// What:
///  The worktree path Git's own list holds for `operand`,
///  whether or not a folder stands there,
///  or nothing when Git's suffix match picks none or more than one.
/// Why:
///   Git matches the typed name against the end of every registered worktree path at a directory boundary before it
///  resolves a real path (`find_worktree_by_suffix` in `worktree.c`),
///  and its list holds that path after the folder is gone too,
///  so the worktree the command names is read from the list alone.
///  The registered bytes are Git's own resolved path,
///  because the add wrote them from `strbuf_realpath`,
///  so a name whose folder and folder above are both gone is still the path the
///  record names.
///  A name two registered paths end in is Git's ambiguous case,
///  which falls back to the resolved path,
///  and the answer here is nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registeredPathGitPicks(commonDir: string, operand: string): string | undefined;
/// ```
fn registered_path_git_picks(
    common_dir: &Path,
    operand: &OsStr,
) -> Option<PathBuf> {
    let worktrees: PathBuf = common_dir.join("worktrees");
    let registered: Vec<RegisteredPath> = registered_paths(common_dir, worktrees.as_path()).ok()?;
    let mut picked: Option<&[u8]> = None;
    for listed in &registered {
        if !ends_with_name(listed.path.as_slice(), operand.as_bytes()) {
            continue;
        }
        if picked.is_some() {
            return None;
        }
        picked = Some(listed.path.as_slice());
    }
    let only: PathBuf = PathBuf::from(OsStr::from_bytes(picked?));
    return Some(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::path_git_resolves_an_operand_to::path_git_resolves_an_operand_to(
            only.as_path(),
        )
        .unwrap_or(only),
    );
}

/// What:
///  Whether Git's own list holds `target` as one of its worktrees.
/// Why:
///  Git removes only a worktree its list holds,
///  and a path whose folder is gone is only the worktree registered at it:
///  a mistyped path or a case variant is Git's own refusal,
///  and a wrapper that answered for it would read records and mounts over a
///  command Git refuses itself.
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
    let worktrees: PathBuf = common_dir.join("worktrees");
    let registered: Vec<RegisteredPath> = registered_paths(common_dir, worktrees.as_path())?;
    for listed in &registered {
        let spelled: PathBuf = PathBuf::from(OsStr::from_bytes(listed.path.as_slice()));
        let resolved: PathBuf =
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::path_git_resolves_an_operand_to::path_git_resolves_an_operand_to(
                spelled.as_path(),
            )
            .unwrap_or(spelled);
        if resolved == target {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
///  The worktree `git worktree remove` names,
///  read the way Git reads it,
///  whether or not a folder stands at the slot.
/// Why:
///  Git's own list holds a registration's path after the slot's folder is moved
///  aside or deleted,
///  and Git's removal would then delete that registration while the binding
///  record and the clone it names stand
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
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::path_git_resolves_an_operand_to::path_git_resolves_an_operand_to(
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
    let pointer: Vec<u8> = match crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_registration_proof::read_record_here(
        pointer_path.as_path(),
        "the worktree's pointer",
    ) {
        Ok(bytes) => bytes,
        Err(refusal) => {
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
    let gitdir_text: Vec<u8> = match crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_registration_proof::read_record_here(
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
///  The registration of `target` in the repository whose common Git directory is `common_dir`,
/// when it is a linked
///  worktree of that repository that Git would also pick for `operand`.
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
