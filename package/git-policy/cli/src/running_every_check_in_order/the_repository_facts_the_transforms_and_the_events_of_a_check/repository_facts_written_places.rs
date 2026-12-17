//! What:
//!  The place one written path names,
//!  inside the worktree as Git's listings spell it,
//!  or outside it as the operating system reads it,
//!  and the entries standing outside that a form would overwrite.
//! Why:
//!  `git checkout-index --prefix=../outside/` and `git read-tree -u --prefix=<link>/`
//!  write a person's file outside the worktree,
//!  and no listing of the worktree can see a file outside it.
//!  A link on the way to a written path turns a name inside the worktree into its target outside,
//!  so the path is resolved the way the kernel reads it.
//!  A path this reading cannot place is an error the caller refuses on,
//!  never a place it guessed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // placesOfWrittenPaths(facts, ['../outside/a.txt']) === [{ kind: 'outside', path: '/tmp/outside/a.txt' }]
//! ```

/// The provider whose Git,
///  global options and environment answer the questions.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// The path resolution that follows every link as far as it exists.
use crate::rules_about_what_a_command_may_do::checking_the_repository_link::repository_link_paths::resolve_as_far_as_it_exists;
/// The location answer that names the worktree's top.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// The worktree root an identity holds.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// The facts interface whose location question the provider answers.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// `OsString` is owned operating-system text of raw bytes.
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One file a guarded form writes,
///  at the place Git will write it.
///  An `enum` is a closed set of named alternatives.
/// Why:
///  Git writes both kinds:
///  an entry of this worktree,
///  spelled as its own listings spell it,
///  and a path anywhere else on the machine,
///  which a `..` that leaves the worktree reaches,
///  or a link on the way turns one into.
///  A file the form writes outside the worktree is a person's file as much as one inside it,
///  so the guard looks at it where it lies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenPlace = { kind: 'inside'; path: Buffer } | { kind: 'outside'; path: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum WrittenPlace {
    /// Below the worktree root,
    ///  as Git's listings spell it:
    ///  relative,
    ///  no `.` or `..` component,
    ///  no doubled or trailing separator.
    Inside(Vec<u8>),
    /// A path that leaves the worktree,
    /// resolved as the operating system reads it.
    Outside(PathBuf),
}

/// What:
///  Whether one byte of a path is the separator between its names.
/// Why:
///  A named function passes to `rposition` where a closure that captures nothing would
///  (`rust/avoidable-closure`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isSlash(0x2f) === true;
/// ```
fn is_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
///  Each path a form writes as the place Git will write it,
///  inside the worktree or outside it,
///  or why the reading could not place one.
///  `Vec<Vec<u8>>` borrows the paths as the form's own words and tree names print them.
/// Why:
///  Every path a form writes is joined to the worktree's top,
///  and every directory on the way to it is resolved as the kernel reads it,
///  so `../outside/a.txt` is outside the worktree,
///  `link-out/a.txt` through a tracked link is the file its target holds,
///  and `out/a.txt` is the entry inside the worktree.
///  The last component is kept as spelled,
///  because Git replaces the entry at a written name rather than what a link there points at.
///  A repository with no worktree of its own has no place to answer,
///  and no path can be placed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placesOfWrittenPaths(facts, ['out/a.txt', '../outside/a.txt']): Promise<WrittenPlace[]>;
/// ```
pub(crate) fn places_of_written_paths(
    facts: &mut GitFacts,
    words: Vec<Vec<u8>>,
) -> Result<Vec<WrittenPlace>, String> {
    // What: the location answer, which names the worktree's top.
    // Why:  every relative word a form writes is read from that top.
    let location: RepositoryLocation = facts.location()?;
    let Some(root) = worktree_root(&location.identity) else {
        return Err(String::from(
            "the guard could not place the paths this command writes: the repository has no worktree of its own, so no directory reads them",
        ));
    };
    // What: the worktree top with every link on the way resolved.
    // Why:  every written path is compared with the same resolved top.
    let resolved_root: PathBuf = resolve_as_far_as_it_exists(root);
    let mut places: Vec<WrittenPlace> = Vec::<WrittenPlace>::with_capacity(words.len());
    for word in words {
        // What: the word without trailing separators, and the last name it writes.
        // Why:  Git replaces the entry at the last component and resolves every earlier one.
        let trimmed: &[u8] = without_trailing_separators(word.as_slice());
        let (way_bytes, kept_last): (&[u8], &[u8]) = match trimmed.iter().rposition(is_slash) {
            Some(slash) => (&trimmed[..slash], &trimmed[slash + 1..]),
            None => (&[], trimmed),
        };
        if kept_last.is_empty() || kept_last == b"." || kept_last == b".." {
            return Err(format!(
                "the guard could not place the path `{}` this command writes: it names a directory, which is no file",
                String::from_utf8_lossy(word.as_slice())
            ));
        }
        // What: the directory the last name is written in.
        // Why:  an absolute way is its own path, and a relative one starts at the worktree's top.
        let way: PathBuf = if way_bytes.is_empty() {
            root.to_path_buf()
        } else {
            let spelled: PathBuf = PathBuf::from(os_string_of(way_bytes));
            if spelled.is_absolute() {
                spelled
            } else {
                root.join(spelled)
            }
        };
        let resolved_way: PathBuf = resolve_as_far_as_it_exists(way.as_path());
        places.push(place_of(
            resolved_root.as_path(),
            resolved_way,
            kept_last,
            word.as_slice(),
        )?);
    }
    return Ok(places);
}

/// What:
///  One resolved way joined to the last name the form writes,
///  read as a place below the worktree root or outside it.
///  `&[u8]` borrows the last name and the word it came from,
///  for the sentence of a refusal.
/// Why:
///  The comparison is between two resolved paths,
///  so a word that reaches an entry of the worktree by any route is that entry,
///  and everything else is a path outside it.
///  A word whose way resolves to the worktree's own top writes the name below that top.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placeOf('/abs/w', '/abs/w/out', 'a.txt', 'out/a.txt') === { kind: 'inside', path: 'out/a.txt' };
/// placeOf('/abs/w', '/abs/outside', 'a.txt', '../outside/a.txt') === { kind: 'outside', path: '/abs/outside/a.txt' };
/// ```
fn place_of(
    resolved_root: &Path,
    resolved_way: PathBuf,
    kept_last: &[u8],
    word: &[u8],
) -> Result<WrittenPlace, String> {
    let written: PathBuf = resolved_way.join(os_string_of(kept_last));
    let Ok(relative) = written.strip_prefix(resolved_root) else {
        return Ok(WrittenPlace::Outside(written));
    };
    let spelled: &[u8] = relative.as_os_str().as_encoded_bytes();
    if spelled.is_empty() {
        return Err(format!(
            "the guard could not place the path `{}` this command writes: it names the worktree's own top, which is no file",
            String::from_utf8_lossy(word)
        ));
    }
    return Ok(WrittenPlace::Inside(spelled.to_vec()));
}

/// What:
///  The files or links standing at each place outside the worktree or on the way to it,
///  each as its absolute path,
///  or why the look gave no answer.
///  `&[PathBuf]` borrows the places outside the worktree.
/// Why:
///  The repository holds nothing outside its worktree,
///  so an entry standing at one of those places,
///  or anywhere on the way to it,
///  is a person's file the form replaces:
///  `git checkout-index -f --prefix=../outside/ -a` wrote over a file outside the worktree with no refusal.
///  Git creates the directories a place needs,
///  and a file standing where one must go is removed to make it,
///  which is why every component is asked about and not only the place.
///  A place that is missing,
///  and a directory where a file must go,
///  answer nothing:
///  Git creates the one and its own error answers the other.
///  A lookup that fails for any other reason is a failure,
///  never "nothing stands there".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entriesOutsideTheWorktree(['/abs/outside/a.txt']) === ['/abs/outside/a.txt'];
/// ```
pub(crate) fn entries_outside_the_worktree(places: &[PathBuf]) -> Result<Vec<String>, String> {
    let mut found: Vec<String> = Vec::<String>::new();
    for place in places {
        let mut current: Option<&Path> = Some(place.as_path());
        while let Some(named) = current {
            match std::fs::symlink_metadata(named) {
                Ok(metadata) if metadata.file_type().is_dir() => break,
                Ok(_) => {
                    found.push(named.display().to_string());
                    break;
                }
                Err(error)
                    if error.kind() == std::io::ErrorKind::NotFound
                        || error.kind() == std::io::ErrorKind::NotADirectory =>
                {
                    current = named.parent();
                }
                Err(error) => {
                    return Err(format!(
                        "Git would write `{}`, and the guard could not read what stands there: {error}",
                        named.display()
                    ));
                }
            }
        }
    }
    found.sort();
    found.dedup();
    return Ok(found);
}

/// What:
///  One name with the trailing separators Git ignores dropped.
///  `&[u8]` borrows the name and answers the same bytes without them.
/// Why:
///  A prefix or word may end with a separator,
///  which names the same file or directory as the name without it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withoutTrailingSeparators(Buffer.from('out//')) === Buffer.from('out');
/// ```
fn without_trailing_separators(name: &[u8]) -> &[u8] {
    let mut trimmed: &[u8] = name;
    while let Some(shorter) = trimmed.strip_suffix(b"/") {
        trimmed = shorter;
    }
    return trimmed;
}

/// What:
///  One path name as the operating system takes it,
///  from the bytes a person typed or Git printed.
///  `OsString` is owned operating-system text of raw bytes.
/// Why:
///  Git holds any bytes in a name,
///  and a conversion through `String` replaces every byte that is not UTF-8
///  and then names another file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const osStringOf = (bytes) => Buffer.from(bytes); // already the name
/// ```
fn os_string_of(bytes: &[u8]) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        return OsString::from_vec(bytes.to_vec());
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        return OsString::from(String::from_utf8_lossy(bytes).into_owned());
    }
}

/// The places and outside entries the reading answers against real Git.
#[cfg(test)]
#[path = "repository_facts_written_places_tests.rs"]
mod tests;
