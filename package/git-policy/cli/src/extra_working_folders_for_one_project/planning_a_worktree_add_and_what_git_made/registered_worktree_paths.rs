//! How Git resolves the last components of a worktree name against the registrations.
//! A repair and a removal must pick the same directory before either changes a pointer.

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
pub(crate) fn ends_with_name_ignoring_case(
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
pub(crate) struct RegisteredPath {
    /// The name of the administrative directory below `worktrees`,
    /// or nothing for the main checkout.
    pub(crate) id: Option<OsString>,
    /// The worktree path as Git's list holds it,
    /// bytes and all.
    pub(crate) path: Vec<u8>,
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
pub(crate) fn registered_paths(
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
pub(crate) fn registered_path_git_picks(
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
        crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::path_git_resolves_an_operand_to::path_git_resolves_an_operand_to(
            only.as_path(),
        )
        .unwrap_or(only),
    );
}

/// Check the exact and case-folded suffix rules independently.
#[cfg(test)]
#[path = "registered_worktree_paths_tests.rs"]
mod tests;
