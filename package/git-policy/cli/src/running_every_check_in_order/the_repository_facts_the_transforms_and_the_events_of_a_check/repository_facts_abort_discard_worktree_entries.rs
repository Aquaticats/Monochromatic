//! What:
//!  Whether the worktree still holds an entry at a path a listing named.
//! Why:
//!  A path the listing names because the worktree file is gone holds nothing of the person's:
//!  the reset writes the tree back over that path and puts the file there again,
//!  so an abort undoes such a removal and loses no content.
//!  Moving a file out of the way is the way out a refusal of this family gives,
//!  and a reading that counted the removal as work would refuse the command that advice promised.
//!  It lives beside the reading that asks for it,
//!  so the provider's own file stays within its line bound.

use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::path_from_git_bytes;
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Whether the worktree holds any entry at a repository-relative path.
///  `Option<&Path>` is the top of the worktree,
/// when Git named one.
/// Why:
///   A path the listing names because the worktree file is gone holds nothing of the person's:
///  the reset writes the tree back over that path and puts the file there again,
///  so an abort undoes such a removal and loses no content.
///  Moving a file out of the way is exactly the way out this refusal's own advice names,
///  and a refusal that read the removal as work would refuse the command the advice promised.
///  A directory,
/// a link or a pipe standing there does hold something the reset would replace,
///  so only a path with no entry at all is left out.
///  A worktree Git did not name,
/// and a path that is not one path below it,
/// are read as holding an entry:
///  a reading that cannot tell refuses rather than lets a loss through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsAnEntry({ root, relative: 'a.txt' }); // false when nothing stands there
/// ```
pub(super) fn holds_an_entry(
    root: Option<&Path>,
    relative: &[u8],
) -> bool {
    let Some(top) = root else {
        return true;
    };
    let Some(native) = path_from_git_bytes(relative) else {
        return true;
    };
    if native.is_absolute() {
        return true;
    }
    return std::fs::symlink_metadata(top.join(native)).is_ok();
}

/// What:
///  The top of the worktree this command runs in,
///  when Git named one.
/// Why:
///   The presence of the worktree's own entries is read from the filesystem,
///  and the answer Git gave for the repository location is already remembered by the provider,
///  so asking for it again costs no start of Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const top = worktreeTop(facts); // '/repo' | undefined
/// ```
pub(super) fn worktree_top(facts: &mut GitFacts) -> Option<PathBuf> {
    let location = facts.location().ok()?;
    return worktree_root(&location.identity).map(Path::to_path_buf);
}

/// What:
///  The asked paths that can themselves stand as an entry a write would replace,
///  leaving out a directory the tree only needs as a directory.
///  `&[Vec<u8>]` borrows the asked paths and the paths the tree writes.
/// Why:
///  A pathspec naming a directory makes `git ls-files --others --ignored` walk every folder below it,
///  including an ignored build folder no tree names;
///  such a directory cannot itself be a file standing in the way,
///  because every tree path inside it is asked in its own right and its own file is what loses.
///  A path that is absent holds nothing, a symlink or file is kept, and a directory the tree writes as a file is
///  kept so its existing answer still names what it replaces.
///  A worktree Git did not name keeps every asked path, so a reading that cannot tell refuses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathsAWriteCouldReplace(facts, asked, treePaths); // ['a.txt', 'one/two'] without 'one' or 'one/two/three'
/// ```
pub(super) fn paths_a_write_could_replace(
    facts: &mut GitFacts,
    asked: &[Vec<u8>],
    tree_paths: &[Vec<u8>],
) -> Vec<Vec<u8>> {
    let Some(root) = worktree_top(facts) else {
        return asked.to_vec();
    };
    let mut kept: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    for path in asked {
        let Some(native) = path_from_git_bytes(path.as_slice()) else {
            kept.push(path.clone());
            continue;
        };
        if native.is_absolute() {
            kept.push(path.clone());
            continue;
        }
        match std::fs::symlink_metadata(root.join(native)) {
            // Nothing stands at the path, so no ignored or untracked file can be written over or deleted there.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            // A path this account cannot judge is kept, so Git answers for it instead of the guard skipping it.
            Err(_) => kept.push(path.clone()),
            // A directory the tree needs as a directory cannot itself be a file in the way; its own tree paths ask for
            //  the files below it, and its own path is not one the tree writes as a file.
            Ok(metadata) if metadata.file_type().is_dir() => {
                if tree_paths.iter().any(|known| return known == path) {
                    kept.push(path.clone());
                }
            }
            // A file, link or other entry is exactly what an ignored or untracked answer can name.
            Ok(_) => kept.push(path.clone()),
        }
    }
    return kept;
}
