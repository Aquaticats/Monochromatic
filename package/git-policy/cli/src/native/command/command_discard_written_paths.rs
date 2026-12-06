//! What:
//!  The paths a forced `git checkout-index` writes and the paths a forced `git mv` writes,
//!  which are the entries those two forms can replace.
//! Why:
//!   Neither form writes a tree,
//!  so the entries standing in their way are the paths their own command line and index name:
//!  `checkout-index --all --prefix=out/` writes `out/<path>` for every path of the index,
//!  and `mv a b` writes `b`.
//!  The decisions here are the ones a guard needs before Git runs,
//!  and this file holds them beside `command_discard.rs` so that file stays within its line bound
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkoutIndexWrittenPaths(['--prefix=out/', '--all'], ['a.txt']) === ['out/a.txt']
//! ```

/// The parse switches and the row builder this file's table is data for.
use crate::command_options::parse_options;
/// The final-state and position questions over a tokenized region.
use crate::command_options_query::{
    is_enabled,
    positional_tokens,
    value_bytes,
};
/// The shapes the tokenizer answers with.
use crate::command_options_types::{
    Arity,
    DEFAULT_MODE,
    OptionSpec,
    ParsedOptions,
    UNREAD,
    row,
};
use std::ffi::OsString;

/// `git checkout-index -a`/`--all`:
/// every path the index holds is written.
const ALL: u16 = 1;
/// `git checkout-index --prefix=<string>`:
/// each written path is that string followed by the path in the index.
pub(crate) const PREFIX: u16 = 2;
/// `git checkout-index --stdin`:
/// the paths it writes are the ones its standard input names.
const STDIN: u16 = 4;
/// `git checkout-index --ignore-skip-worktree-bits`:
/// the one spelling that also writes the entries the index marks skip-worktree.
pub(crate) const IGNORE_SKIP_WORKTREE_BITS: u16 = 5;

/// What:
///  One argument's exact bytes,
/// as the system reads them.
/// Why:
///   A name on a command line is bytes and not text,
/// so a name that is not UTF-8 reaches Git unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argument = Buffer.from(bytes);
/// ```
pub(crate) fn argument_from(value: &[u8]) -> OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        return OsString::from_vec(value.to_vec());
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(unix))]
    {
        return OsString::from(String::from_utf8_lossy(value).into_owned());
    }
}

/// Rows of `options[]` in `cmd_checkout_index` (`builtin/checkout-index.c`),
/// in the order `git checkout-index -h` prints them (measured with Git 2.56.1).
/// `-a`/`--all` selects every path of the index,
/// `-n` has no `--no-` form,
/// and `--prefix` and `--stage` take values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CHECKOUT_INDEX_TABLE = [row(ALL, 'a', 'all', 'none', true), /* ... */] as const;
/// ```
pub(crate) const CHECKOUT_INDEX_TABLE: &[OptionSpec] = &[
    row(ALL, Some(b'a'), Some("all"), Arity::None, true),
    row(
        IGNORE_SKIP_WORKTREE_BITS,
        None,
        Some("ignore-skip-worktree-bits"),
        Arity::None,
        true,
    ),
    row(UNREAD, Some(b'f'), Some("force"), Arity::None, true),
    row(UNREAD, Some(b'q'), Some("quiet"), Arity::None, true),
    row(UNREAD, Some(b'n'), Some("no-create"), Arity::None, false),
    row(UNREAD, None, Some("create"), Arity::None, true),
    row(UNREAD, Some(b'u'), Some("index"), Arity::None, true),
    row(UNREAD, Some(b'z'), None, Arity::None, true),
    row(STDIN, None, Some("stdin"), Arity::None, true),
    row(UNREAD, None, Some("temp"), Arity::None, true),
    row(PREFIX, None, Some("prefix"), Arity::Required, true),
    row(UNREAD, None, Some("stage"), Arity::Required, false),
];

/// What:
///  Every path a forced `git checkout-index` region writes,
///  each under the `--prefix` it carries,
///  or nothing when its paths come from its standard input.
///  `index_paths` borrows the paths the index holds,
///  which `--all` writes,
///  and `caller_prefix` borrows the directory the command runs in,
///  from the top of the worktree and with a trailing `/`.
/// Why:
///   A prefix makes the command write beside the checkout
///  (`--prefix=out/ --all` writes `out/a.txt`),
///  where a file Git did not put there is exactly as lost as one in the worktree,
///  and the names are the ones the command writes only when the prefix is applied to them.
///  Git joins `--prefix` to the top of the worktree,
///  and reads a positional path from the caller's directory,
///  so a positional name is resolved there first and the prefix is applied to that answer:
///  `--prefix=out/ -- ../a.txt` typed in `sub/` writes `out/a.txt`.
///  The index's own paths are already read from the top (`--full-name`),
///  and `--all` writes the entries below the caller's directory,
///  so they are written as they came.
///  `--stdin` names its paths on the standard input,
///  which the guard never reads,
///  so the answer says nothing rather than guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutIndexWrittenPaths(region: string[], indexPaths: Buffer[], callerPrefix: Buffer): Buffer[] | undefined;
/// ```
pub(crate) fn checkout_index_written_paths(
    region: &[OsString],
    index_paths: &[Vec<u8>],
    caller_prefix: &[u8],
) -> Option<Vec<Vec<u8>>> {
    let parsed: ParsedOptions =
        parse_options(region, CHECKOUT_INDEX_TABLE, DEFAULT_MODE, &[]).ok()?;
    if is_enabled(&parsed, STDIN) {
        // `--stdin` reads its paths from the standard input, so nothing here knows them.
        return None;
    }
    let mut prefix: Vec<u8> = Vec::<u8>::new();
    for occurrence in &parsed.occurrences {
        if occurrence.id == PREFIX
            && let Some(value) = occurrence.value
        {
            prefix = value_bytes(region, value).to_vec();
        }
    }
    let mut names: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    if is_enabled(&parsed, ALL) {
        names.extend(index_paths.iter().cloned());
    }
    for index in positional_tokens(&parsed, region.len()) {
        names.push(resolved_below(
            caller_prefix,
            region[index].as_encoded_bytes(),
        ));
    }
    let mut written: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(names.len());
    for name in names {
        let mut path: Vec<u8> = prefix.clone();
        path.extend_from_slice(name.as_slice());
        written.push(path);
    }
    return Some(written);
}

/// What:
///  Every path a forced `git mv` region writes,
///  which is its destination for one source,
///  and the destination joined with each source's own name for several.
///  `region` borrows the tokens after `mv`,
///  and `caller_prefix` borrows the directory the command runs in,
///  from the top of the worktree and with a trailing `/`.
/// Why:
///   `git mv a b` writes `b`,
///  and `git mv a c dir` writes `dir/a` and `dir/c`;
///  Git replaces an existing entry at any of those paths when it is forced,
///  and no copy of it exists anywhere.
///  Git reads a path word from the directory the command runs in,
///  and every question this guard asks is anchored at the top of the worktree,
///  so `../outside.txt` typed in `sub/` is `outside.txt` there.
///  `mv` has no option that takes a separate value,
///  so a token after `--` is a path and the last path is the destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveWrittenPaths(region: string[], callerPrefix: Buffer): Buffer[];
/// ```
pub(crate) fn move_written_paths(
    region: &[OsString],
    caller_prefix: &[u8],
) -> Vec<Vec<u8>> {
    let mut paths: Vec<Vec<u8>> = Vec::<Vec<u8>>::new();
    let mut positional: bool = false;
    for token in region {
        let bytes: &[u8] = token.as_encoded_bytes();
        if !positional {
            if bytes == b"--" {
                positional = true;
                continue;
            }
            if bytes.len() > 1 && bytes[0] == b'-' {
                continue;
            }
        }
        paths.push(bytes.to_vec());
    }
    let Some((destination, sources)) = paths.split_last() else {
        return Vec::<Vec<u8>>::new();
    };
    let resolved: Vec<u8> = resolved_below(caller_prefix, destination.as_slice());
    if sources.len() <= 1 {
        return vec![resolved];
    }
    let mut written: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(sources.len());
    for source in sources {
        let mut path: Vec<u8> = resolved.clone();
        if path.last() != Some(&b'/') {
            path.push(b'/');
        }
        path.extend_from_slice(last_component(source));
        written.push(path);
    }
    return written;
}

/// What:
///  One path word the command names,
///  read from the top of the worktree:
///  the directory the command runs in followed by the word,
///  with every `.` dropped and every `..` taken back.
/// Why:
///   Git reads a path word from the directory the command runs in,
///  and every question this guard asks is anchored at the top of the worktree
///  (`:(top,literal)`,
///  `rule_worktree_dirty.rs`),
///  so `../outside.txt` typed in `sub/` must be asked as `outside.txt`.
///  An absolute word names a place outside the worktree,
///  which no top-anchored question reaches,
///  and a word that leaves the worktree is Git's own refusal,
///  so both are kept as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvedBelow(prefix: Buffer, word: Buffer): Buffer;
/// ```
fn resolved_below(
    prefix: &[u8],
    word: &[u8],
) -> Vec<u8> {
    if word.first() == Some(&b'/') {
        return word.to_vec();
    }
    let mut joined: Vec<u8> = Vec::<u8>::with_capacity(prefix.len() + word.len());
    joined.extend_from_slice(prefix);
    joined.extend_from_slice(word);
    let mut parts: Vec<&[u8]> = Vec::<&[u8]>::new();
    for part in joined.split(|byte| return *byte == b'/') {
        if part.is_empty() || part == b"." {
            continue;
        }
        if part == b".." {
            // `parts.last()` is the component this one takes back, and a `..` before it is none to take back.
            let takes_back: bool = matches!(parts.last(), Some(name) if *name != b"..");
            if takes_back {
                parts.pop();
                continue;
            }
        }
        parts.push(part);
    }
    return parts.join(&b'/');
}

/// What:
///  The last `/`-separated component of a path,
///  which is the name a directory destination keeps.
/// Why:
///   `git mv a/b dir` writes `dir/b`,
///  and a source written with a trailing slash names the same component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastComponent(path: Buffer): Buffer;
/// ```
fn last_component(path: &[u8]) -> &[u8] {
    let trimmed: &[u8] = match path.last() {
        Some(b'/') => &path[..path.len() - 1],
        _ => path,
    };
    return match trimmed.iter().rposition(|byte| return *byte == b'/') {
        Some(slash) => &trimmed[slash + 1..],
        None => trimmed,
    };
}
