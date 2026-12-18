//! What:
//!  The words a forced `git checkout-index` and a forced `git mv` name,
//!  each read as a path from the top of the worktree,
//!  and the refusal of an absolute word that names no path below that top.
//! Why:
//!   Git reads a relative word from the directory the command runs in,
//!  and it normalises an absolute word lexically and then judges that word against the worktree's top
//!  (`setup.c:117-145` and `abspath_part_inside_repo`,
//!  Git 2.56.1),
//!  writing nothing at a word that is not below that top.
//!  Every question this guard asks is anchored at the top,
//!  so a word left exactly as Git typed it asks about a path the top does not hold,
//!  and a forced form could write over a file the guard never judged.
//!  The decisions live here so `command_discard_written_paths.rs` stays within the linter's line bound
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // wordBelowTheTop('/repo', 'sub/', '../a.txt') === 'a.txt'
//! // wordBelowTheTop('/repo', '', '/elsewhere/a.txt') throws
//! ```

/// The sentence this file answers with when an absolute word names no path below the top.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard_written_paths_refusals::names_no_path_below;
/// `Path` is the filesystem's own borrowed path type,
/// whose bytes this file reads.
use std::path::Path;

/// What:
///  Whether one byte is the slash that separates path parts.
/// Why:
///  `slice::split` and `slice::iter().rposition` ask a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function byteIsSlash(byte: number): boolean {
///   return byte === 0x2f;
/// }
/// ```
fn byte_is_slash(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
///  One path word joined to a directory and read as text with every empty part and every `.` dropped,
///  and every `..` taking back the part before it.
/// Why:
///  Git normalises a path this way before it compares the path with the worktree's top
///  (`normalize_path_copy_len`),
///  and every question this guard asks is anchored at the top,
///  so `../outside.txt` typed in `sub/` must be asked as `outside.txt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizedBelow(prefix: Buffer, word: Buffer): Buffer;
/// ```
fn normalized_below(
    prefix: &[u8],
    word: &[u8],
) -> Vec<u8> {
    // What: the two byte lists in one buffer, with room for both, which is the whole input of this reading.
    // Why:  splitting one buffer is what makes `sub/` and `../a.txt` one path: `sub/../a.txt`.
    let mut joined: Vec<u8> = Vec::<u8>::with_capacity(prefix.len() + word.len());
    joined.extend_from_slice(prefix);
    joined.extend_from_slice(word);
    // What: the parts kept so far, each borrowed from `joined`.
    // Why:  a `..` must take back the part before it, so the parts are built in order and never rebuilt.
    let mut parts: Vec<&[u8]> = Vec::<&[u8]>::new();
    // What: `joined.split(byte_is_slash)` visits every `/`-separated part;
    //       the named function borrows the byte and returns whether it is a slash.
    // Why:  each part is judged once, in order.
    for part in joined.split(byte_is_slash) {
        if part.is_empty() || part == b"." {
            continue;
        }
        if part == b".." {
            // What: `matches!(parts.last(), Some(name) if *name != b"..")` is "the part before this one is
            //       present and is not itself a `..`", so there is something for this `..` to take back.
            // Why:  a `..` that names no part is kept, which is how a word that leaves the worktree stays visible.
            let takes_back: bool = matches!(parts.last(), Some(name) if *name != b"..");
            if takes_back {
                parts.pop();
                continue;
            }
        }
        parts.push(part);
    }
    // What: `parts.join(&b'/')` makes the kept parts one list with one slash between each pair.
    // Why:  this is the path Git asks and prints, without the slashes of the empty parts it dropped.
    return parts.join(&b'/');
}

/// What:
///  One path word of a forced `checkout-index` or `mv` region,
///  read from the top of the worktree,
///  or the sentence refusing a word that names no path below that top.
///  `&[u8]` borrows a path's bytes (`u8` is one byte;
///  sibling `&str` would require UTF-8),
///  and `Vec<u8>` is the owned list answered here (sibling `String` would require UTF-8 too).
/// Why:
///  A relative word is joined to the directory the command runs in,
///  which is what Git reads;
///  an absolute word is judged against the top itself,
///  because no question anchored at that top can reach anywhere else,
///  and a word outside is refused before Git runs.
/// Gotcha:
///  The comparison is lexical,
///  so a word spelled through a symbolic link that names the top is refused here,
///  where Git's own `real_path` arm (`setup.c:80-95`) would find the top and write inside the worktree.
///  A refusal loses nothing,
///  and its sentence names the word,
///  so a person sees what was read and can write the path from the top instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordBelowTheTop(worktreeTop: Buffer, callerPrefix: Buffer, word: Buffer): Buffer;
/// // throws when the word names no path below the top
/// ```
pub(crate) fn word_below_the_top(
    worktree_top: &[u8],
    caller_prefix: &[u8],
    word: &[u8],
) -> Result<Vec<u8>, String> {
    // What: `word.first() != Some(&b'/')` is "the word does not begin with a slash": `first()` borrows the
    //       word's first byte when it has one, `Some(...)` is the present case of `Option`, and `&b'/'` borrows
    //       the byte value of `/`.
    // Why:  only an absolute word is judged against the top; a relative one is read from the caller's directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (word[0] !== 0x2f) return normalizedBelow(callerPrefix, word);
    // ```
    if word.first() != Some(&b'/') {
        return Ok(normalized_below(caller_prefix, word));
    }
    // What: the word and the top, each joined to nothing and normalised on its own,
    //       which is the same shape on both sides of the comparison below.
    // Why:  Git compares the two after `normalize_path_copy_len`,
    //       so the `/./` and `/../` a person typed are already gone.
    let named: Vec<u8> = normalized_below(b"", word);
    let top: Vec<u8> = normalized_below(b"", worktree_top);
    // What: `named.strip_prefix(top.as_slice())` asks whether the top is the start of the named path, and answers
    //       the bytes after it when it is; `let Some(rest) = ... else { ... }` binds that answer or runs the else.
    // Why:  a path that only shares the top's letters (`/repo2` against `/repo`) is not below the top.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = named.startsWith(top) ? named.subarray(top.length) : undefined;
    // if (rest === undefined) throw namesNoPathBelow(worktreeTop, word);
    // ```
    let Some(rest) = named.strip_prefix(top.as_slice()) else {
        return Err(names_no_path_below(worktree_top, word));
    };
    // What: the same question of the one slash that separates the top from a path below it: `strip_prefix(b"/")`
    //       answers the bytes after that slash, and nothing when the path is the top itself or only shares its
    //       spelling.
    // Why:  the guard asks Git about paths below the top, and these bytes are the path the word names.
    // Gotcha: a `..` component cannot reach here: `normalized_below` took every `..` back before this line.
    let Some(below) = rest.strip_prefix(b"/") else {
        return Err(names_no_path_below(worktree_top, word));
    };
    // What: `.to_vec()` copies the borrowed bytes into the owned list this answer carries.
    // Why:  the caller asks Git with these bytes, and the borrowed list ends with this function's input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(below);
    // ```
    return Ok(below.to_vec());
}

/// What:
///  The last `/`-separated component of a path,
///  which is the name a directory destination keeps,
///  borrowed from the path that was read rather than copied.
/// Why:
///   `git mv a/b dir` writes `dir/b`,
///  and a source written with a trailing slash names the same component,
///  so the name a forced `mv` writes below a destination directory is this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastComponent(path: Buffer): Buffer;
/// ```
pub(crate) fn last_component(path: &[u8]) -> &[u8] {
    // What: `match path.last() { Some(b'/') => ..., _ => ... }` reads the last byte when the path has one:
    //       `Some(b'/')` is the present case whose byte is a slash, and `_` is every other answer, including
    //       the `None` an empty path gives.
    // Why:  a trailing slash must not leave an empty last component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = path.at(-1) === 0x2f ? path.subarray(0, path.length - 1) : path;
    // ```
    let trimmed: &[u8] = match path.last() {
        Some(b'/') => &path[..path.len() - 1],
        _ => path,
    };
    // What: `match trimmed.iter().rposition(byte_is_slash) { Some(slash) => ..., None => ... }` reads the index of
    //       the last slash: `iter()` visits the bytes, the named function returns whether one is a slash, and
    //       `rposition` answers the index of the last one that did, or `None` when none did.
    // Why:  the component is what follows that index, or the whole path when there is no slash at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slash = trimmed.lastIndexOf(0x2f);
    // return slash === -1 ? trimmed : trimmed.subarray(slash + 1);
    // ```
    return match trimmed.iter().rposition(byte_is_slash) {
        Some(slash) => &trimmed[slash + 1..],
        None => trimmed,
    };
}

/// What:
///  The top level of the worktree a location answer names,
///  as the bytes Git printed,
///  or an empty list where that answer names no worktree.
///  `Option<&Path>` is "a borrowed path,
///  or nothing" and `Path` is the filesystem's own path type
///  (siblings:
///  `&str` requires UTF-8 and `Vec<u8>` cannot be handed to a filesystem call).
/// Why:
///  An absolute word is judged against the worktree's top,
///  and the top is what the identity of the location answer holds,
///  so the guard reads it once here and hands the bytes to `word_below_the_top`.
///  An answer with no worktree gives nothing,
///  and nothing refuses every absolute word rather than judging one against an invented top.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreeTopBytes(identityRoot: string | undefined): Buffer;
/// ```
pub(crate) fn worktree_top_bytes(identity_root: Option<&Path>) -> Vec<u8> {
    // What: `match` reads the two cases of `Option`: `Some(root)` borrows the path where there is one.
    // Why:  a path's bytes are the only form the word reading compares a word with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return identityRoot === undefined ? Buffer.alloc(0) : Buffer.from(identityRoot);
    // ```
    return match identity_root {
        Some(root) => root.as_os_str().as_encoded_bytes().to_vec(),
        None => Vec::<u8>::new(),
    };
}

/// The sentence of a refused word,
/// in the two states where this reading refuses a word the worktree holds.
#[cfg(test)]
#[path = "command_discard_written_paths_from_the_top_tests.rs"]
mod tests;
