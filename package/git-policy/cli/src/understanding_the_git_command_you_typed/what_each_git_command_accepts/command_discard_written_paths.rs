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
//!  A word either form names is read from the worktree's top in the sibling that holds that reading:
//!  `command_discard_written_paths_from_the_top.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkoutIndexWrittenPaths(['--prefix=out/', '--all'], ['a.txt']) === ['out/a.txt']
//! ```

/// The word reading from the worktree's top and the name a destination directory keeps.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard_written_paths_from_the_top::{
    last_component,
    word_below_the_top,
};
/// The two sentences this file answers with when it has no paths to give.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard_written_paths_refusals::{
    option_words_unreadable,
    stdin_paths_unreadable,
};
/// The parse switches and the row builder this file's table is data for.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option::parse_options;
/// The final-state and position questions over a tokenized region.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::questions_about_typed_options::{
    is_enabled,
    positional_tokens,
    value_bytes,
};
/// The shapes the tokenizer answers with.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::{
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
/// `git checkout-index -q`/`--quiet`:
/// the person asked for no lines beyond Git's own answer.
const QUIET: u16 = 6;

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
    row(QUIET, Some(b'q'), Some("quiet"), Arity::None, true),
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
///  Whether a `git checkout-index` region names a `--prefix`.
/// Why:
///  Only a prefix can put a written path outside the worktree,
///  and only then does the guard look at what stands there before Git runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkoutIndexHasPrefix(['-f', '--prefix=../outside/', '-a']) === true;
/// ```
pub(crate) fn checkout_index_has_prefix(region: &[OsString]) -> bool {
    let Ok(parsed) = parse_options(region, CHECKOUT_INDEX_TABLE, DEFAULT_MODE, &[]) else {
        return false;
    };
    for occurrence in &parsed.occurrences {
        if occurrence.id == PREFIX && occurrence.value.is_some() {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a `git checkout-index` region asks for quiet.
/// Why:
///  The wrapper's other notices follow `--quiet`,
///  so a quiet command prints no line of the wrapper's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkoutIndexIsQuiet(['-q', '-f', '-a']) === true;
/// ```
pub(crate) fn checkout_index_is_quiet(region: &[OsString]) -> bool {
    let Ok(parsed) = parse_options(region, CHECKOUT_INDEX_TABLE, DEFAULT_MODE, &[]) else {
        return false;
    };
    return is_enabled(&parsed, QUIET);
}

/// What:
///  Every path a forced `git checkout-index` region writes,
///  each under the `--prefix` it carries,
///  or the sentence saying why this reading has no answer:
///  a word that names no path below the worktree's top,
///  or a `--stdin` region whose paths the guard never reads.
///  `index_paths` borrows the paths the index holds,
///  which `--all` writes,
///  `caller_prefix` borrows the directory the command runs in,
///  from the top of the worktree and with a trailing `/`,
///  and `worktree_top` borrows that top itself,
///  which an absolute word is judged against.
/// Why:
///   A prefix makes the command write beside the checkout
///  (`--prefix=out/ --all` writes `out/a.txt`),
///  where a file Git did not put there is exactly as lost as one in the worktree,
///  and the names are the ones the command writes only when the prefix is applied to them.
///  Git joins `--prefix` to the top of the worktree,
///  and reads a positional path from the caller's directory,
///  so a positional name is resolved there first and the prefix is applied to that answer:
///  `--prefix=out/ -- ../a.txt` typed in `sub/` writes `out/a.txt`,
///  and `--prefix=out/ -- <the absolute path of a.txt>` writes `out/a.txt` too.
///  The index's own paths are already read from the top (`--full-name`),
///  and `--all` writes the entries below the caller's directory,
///  so they are written as they came.
///  `--stdin` names its paths on the standard input,
///  which the guard never reads,
///  so that region is a failure and never "nothing is in the way".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutIndexWrittenPaths(region: string[], indexPaths: Buffer[], callerPrefix: Buffer, worktreeTop: Buffer): Buffer[];
/// // throws when an absolute word names no path below worktreeTop, or when the region is --stdin
/// ```
pub(crate) fn checkout_index_written_paths(
    region: &[OsString],
    index_paths: &[Vec<u8>],
    caller_prefix: &[u8],
    worktree_top: &[u8],
) -> Result<Vec<Vec<u8>>, String> {
    // What: `match` reads the two cases of the parser's answer, and `Ok(parsed)` binds the parsed options.
    // Why:  a region Git refuses is a reading that says nothing, and that must not read as clean.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parseOptions(region, CHECKOUT_INDEX_TABLE) ?? cannotReadTheOptionWords();
    // ```
    let parsed: ParsedOptions = match parse_options(region, CHECKOUT_INDEX_TABLE, DEFAULT_MODE, &[])
    {
        Ok(parsed) => parsed,
        Err(_) => return Err(option_words_unreadable()),
    };
    if is_enabled(&parsed, STDIN) {
        // `--stdin` reads its paths from the standard input, so nothing here knows them, and a reading that
        //  says nothing must not read as "nothing is in the way".
        return Err(stdin_paths_unreadable());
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
        // What: `word_below_the_top(..)?` asks the sibling reading for this word's path, and a trailing `?`
        //       returns its refusal to our caller instead of pushing anything.
        // Why:  an absolute word outside the worktree is refused before any question reaches the index.
        names.push(word_below_the_top(
            worktree_top,
            caller_prefix,
            region[index].as_encoded_bytes(),
        )?);
    }
    let mut written: Vec<Vec<u8>> = Vec::<Vec<u8>>::with_capacity(names.len());
    for name in names {
        let mut path: Vec<u8> = prefix.clone();
        path.extend_from_slice(name.as_slice());
        written.push(path);
    }
    // What: `Ok(written)` is the success variant of `Result`, holding the paths this region writes.
    // Why:  the caller asks Git about these paths, and a refusal never reaches this line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return written;
    // ```
    return Ok(written);
}

/// What:
///  Every path a forced `git mv` region writes,
///  which is its destination for one source,
///  and the destination joined with each source's own name for several,
///  or the sentence refusing a destination that names no path below the worktree's top.
///  `region` borrows the tokens after `mv`,
///  `caller_prefix` borrows the directory the command runs in,
///  from the top of the worktree and with a trailing `/`,
///  and `worktree_top` borrows that top itself,
///  which an absolute word is judged against.
/// Why:
///   `git mv a b` writes `b`,
///  and `git mv a c dir` writes `dir/a` and `dir/c`;
///  Git replaces an existing entry at any of those paths when it is forced,
///  and no copy of it exists anywhere.
///  Git reads a path word from the directory the command runs in,
///  and every question this guard asks is anchored at the top of the worktree,
///  so `../outside.txt` typed in `sub/` is `outside.txt` there,
///  and an absolute destination is the path it names below that top.
///  `mv` has no option that takes a separate value,
///  so a token after `--` is a path and the last path is the destination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveWrittenPaths(region: string[], callerPrefix: Buffer, worktreeTop: Buffer): Buffer[];
/// // throws when the destination names no path below worktreeTop
/// ```
pub(crate) fn move_written_paths(
    region: &[OsString],
    caller_prefix: &[u8],
    worktree_top: &[u8],
) -> Result<Vec<Vec<u8>>, String> {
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
        // What: `Ok(Vec::<Vec<u8>>::new())` is "no failure, and no path": `Ok` is the success variant and
        //       `Vec::new()` an empty owned list.
        // Why:  a region with no path writes nothing, which is not a refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [];
        // ```
        return Ok(Vec::<Vec<u8>>::new());
    };
    let resolved: Vec<u8> =
        word_below_the_top(worktree_top, caller_prefix, destination.as_slice())?;
    if sources.len() <= 1 {
        // What: `vec![resolved]` is one owned list holding the destination's path.
        // Why:  one source writes the destination itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [resolved];
        // ```
        return Ok(vec![resolved]);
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
    // What: `Ok(written)` is the success variant holding one path per source.
    // Why:  several sources write each one's own name below the destination directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return written;
    // ```
    return Ok(written);
}
