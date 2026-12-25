//! What:
//!  The words the route's one Git invocation is given:
//!  the person's arguments with `--no-checkout`,
//!  `--lock` and the managed sentence inserted where Git reads options,
//!  and the refusal of a person who asked for their own lock.
//! Why:
//!  The design's invocation is `git worktree add --no-checkout --lock --reason <sentence> <slot> <commit-ish>`,
//!  from one list and never through a shell
//!  (`doc/planning/cli-git-zfs-add-time-git-lock-design.md`,
//!  "The invocation").
//!  A person's own `--lock` or `--reason` would be the words the wrapper's proof reads,
//!  so the route refuses that form instead of locking the registration with words it did not write.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const words = theLockedAddWords(personArgs, insertAt, nonce); // throws for --lock/--reason
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lock_words::lock_words;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
/// Import the reader that says which option of `git worktree add` a long word names.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_option_table::resolve_long;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt as _;

/// The three options the route adds to the person's add,
/// in the order Git reads them.
pub const ROUTE_OPTIONS: &[&str] = &["--no-checkout", "--lock"];

/// The options of `git worktree add` that a person may give and the route's own invocation takes for itself,
/// by the long names of the option table,
/// each in its plain and its `--no-` form and in any unique prefix of either.
pub const PERSON_LOCK_OPTIONS: &[&str] = &["lock", "reason", "checkout"];

/// What:
///  The person's own words with the route's options inserted after `add`.
/// Why:
///  The insertion point is the plan's,
///  read from the same option table the ladder uses,
///  so a long word,
///  a bundled short word and a value cannot move it.
///
/// # Errors
/// The person names `--lock`,
/// `--reason`,
/// `--checkout` or `--no-checkout`,
/// or the insertion point is outside the argument list.
pub fn the_locked_add_words(
    arguments: &[OsString],
    insert_at: usize,
    nonce: &RequestNonce,
) -> Result<Vec<OsString>, String> {
    if insert_at == 0 || insert_at > arguments.len() {
        return Err(String::from(
            "the add's insertion point is outside the argument list, so the managed lock cannot be taken",
        ));
    }
    if let Some(word) = person_lock_word(arguments) {
        return Err(format!(
            "the add names `{}`, and the ZFS clone route takes the managed lock itself. Ways forward: run the add without `--lock`, `--reason` or `--checkout`, and release the lock you made if you want the wrapper's",
            word.to_string_lossy()
        ));
    }
    let mut words: Vec<OsString> = Vec::with_capacity(arguments.len() + ROUTE_OPTIONS.len() + 2);
    words.extend(arguments[..insert_at].iter().cloned());
    words.push(OsString::from(ROUTE_OPTIONS[0]));
    words.push(OsString::from(ROUTE_OPTIONS[1]));
    words.push(OsString::from("--reason"));
    words.push(OsString::from(lock_words(nonce)));
    words.extend(arguments[insert_at..].iter().cloned());
    return Ok(words);
}

/// What:
///  The first word that asks for a lock or a checkout the route takes itself,
///  when the person gave one.
/// Why:
///  A person's `--reason` would replace the sentence the wrapper's proof reads,
///  their `--no-lock` would undo `--lock` and their `--checkout` would undo `--no-checkout`.
pub fn person_lock_word(arguments: &[OsString]) -> Option<&OsString> {
    for word in arguments {
        let bytes: &[u8] = word.as_bytes();
        // Git reads no option behind either of these, so a path spelled like one is a path.
        if bytes == b"--" || bytes == b"--end-of-options" {
            break;
        }
        // What: `strip_prefix` answers the text behind `--`, `std::str::from_utf8` reads it as text, and
        //  `resolve_long` answers which option of `git worktree add` it names.
        // Why: `--loc`, `--no-lock` and `--reason=x` say the same as the full words, and a `--no-lock` behind the
        //  route's own `--lock` would leave the worktree unlocked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = word.startsWith('--') ? resolveLong(word.slice(2))?.option.long : undefined;
        // ```
        let Some(long) = bytes.strip_prefix(b"--") else {
            continue;
        };
        let Ok(text) = std::str::from_utf8(long) else {
            continue;
        };
        let Some(resolved) = resolve_long(text) else {
            continue;
        };
        // `Option::is_some_and` is "there is a long name and it is one of the three".
        if resolved
            .option
            .long
            .is_some_and(|name| return PERSON_LOCK_OPTIONS.contains(&name))
        {
            return Some(word);
        }
    }
    return None;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_git_words_tests.rs"]
mod tests;
