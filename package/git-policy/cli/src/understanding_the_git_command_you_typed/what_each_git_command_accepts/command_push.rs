//! What:
//!  The complete `git push` option table of Git 2.56.0 and the facts read from it.
//! Why:
//!  The atomic-push transform must know whether the caller already chose atomicity,
//!      and the manual-push gate whether the push is a dry run;
//!  both in every spelling Git accepts (`--at`,
//!  `--no-at`,
//!  `-nf`),
//!  which a list of exact tokens misses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parsePushRegion(postSubcommandArgs): PushRegion  (throws OptionError)
//! ```

use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::reading_a_command_line_option_by_option::parse_options;
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::questions_about_typed_options::{
    is_enabled,
    is_stated,
    last_occurrence,
    positional_tokens,
    value_bytes,
};
/// What:
///  Bring the tokenizer,
///  its table builder and its questions into this file.
/// Why:
///   This module only declares Git's table and interprets what the tokenizer found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Arity, DEFAULT_MODE, OptionError, OptionSpec, ParsedOptions, UNREAD, WrapperOccurrence, row } from './command_options_types.ts';
/// import { parseOptions } from './command_options.ts';
/// ```
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::{
    Arity,
    DEFAULT_MODE,
    OptionError,
    OptionSpec,
    ParsedOptions,
    UNREAD,
    WrapperOccurrence,
    row,
};
/// `OsString` is owned operating-system text of raw bytes (sibling `String` must be UTF-8).
use std::ffi::OsString;

/// `--atomic`:
///  request an atomic transaction on the remote side.
pub const ATOMIC: u16 = 1;
/// `-n`,
///  `--dry-run`:
///  do everything except send the updates.
pub const DRY_RUN: u16 = 2;
/// `-f`,
///  `--force`:
///  update a ref that is not a descendant.
pub const FORCE: u16 = 4;
/// `--force-with-lease`:
///  force when the remote ref is still what the caller expected.
pub const FORCE_WITH_LEASE: u16 = 8;
/// `--force-if-includes`:
///  a safety check that only means something with a forced push.
pub const FORCE_IF_INCLUDES: u16 = 16;
/// `--mirror`:
///  make the remote's refs equal the local ones.
pub const MIRROR: u16 = 32;
/// `-d`,
///  `--delete`:
///  remove remote refs.
pub const DELETE: u16 = 64;
/// `--all` and its alias `--branches`:
///  every local branch.
pub const ALL: u16 = 128;
/// `--tags`:
///  every local tag.
pub const TAGS: u16 = 256;
/// `--prune`:
///  remove remote refs that have no local counterpart.
pub const PRUNE: u16 = 512;
/// `--follow-tags`:
///  add the annotated tags that point into the pushed history.
pub const FOLLOW_TAGS: u16 = 1024;
/// `--repo`:
///  the destination is an option and not the first positional argument.
pub const REPO: u16 = 2048;
/// `--porcelain`:
///  machine-readable output that a script parses.
pub const PORCELAIN: u16 = 4096;
/// `-u`,
///  `--set-upstream`:
///  record the pushed branch as the local branch's upstream.
pub const SET_UPSTREAM: u16 = 8192;
/// `--no-verify`:
///  bypass the `pre-push` hooks,
/// the Git LFS upload included.
pub const NO_VERIFY: u16 = 16384;
/// `--recurse-submodules`:
///  also push the submodules' commits.
pub const RECURSE_SUBMODULES: u16 = 32768;
/// `-o`,
///  `--push-option`:
///  words the server is asked to act on.
///  Ids are compared for equality and every bit of a `u16` is taken,
///  so this one and `SIGNED` are plain numbers no other option has.
pub(crate) const PUSH_OPTION: u16 = 3;
/// `--signed`:
///  the server is asked to record a signed certificate of the push.
pub(crate) const SIGNED: u16 = 5;

/// What:
///  Rows of `options[]` in `cmd_push` (builtin/push.c:707-743),
///  in source order.
///       `&[OptionSpec]` is a borrowed table baked into the program.
/// Why:
///   `--branches` is an `OPT_ALIAS` of `--all`;
///  the two names share no prefix,
///  so the alias needs no special ambiguity handling and is a row of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PUSH_TABLE = [row(UNREAD, 'v', 'verbose', 'none', true), /* ... */] as const;
/// ```
pub const PUSH_TABLE: &[OptionSpec] = &[
    row(UNREAD, Some(b'v'), Some("verbose"), Arity::None, true),
    row(UNREAD, Some(b'q'), Some("quiet"), Arity::None, true),
    row(REPO, None, Some("repo"), Arity::Required, true),
    row(ALL, None, Some("all"), Arity::None, true),
    row(ALL, None, Some("branches"), Arity::None, true),
    row(MIRROR, None, Some("mirror"), Arity::None, true),
    row(DELETE, Some(b'd'), Some("delete"), Arity::None, true),
    row(TAGS, None, Some("tags"), Arity::None, true),
    row(DRY_RUN, Some(b'n'), Some("dry-run"), Arity::None, true),
    row(PORCELAIN, None, Some("porcelain"), Arity::None, true),
    row(FORCE, Some(b'f'), Some("force"), Arity::None, true),
    // `PARSE_OPT_OPTARG`: only `--force-with-lease=<refname>:<expect>` carries a value.
    row(
        FORCE_WITH_LEASE,
        None,
        Some("force-with-lease"),
        Arity::Optional,
        true,
    ),
    row(
        FORCE_IF_INCLUDES,
        None,
        Some("force-if-includes"),
        Arity::None,
        true,
    ),
    row(
        RECURSE_SUBMODULES,
        None,
        Some("recurse-submodules"),
        Arity::Required,
        true,
    ),
    row(UNREAD, None, Some("thin"), Arity::None, true),
    row(UNREAD, None, Some("receive-pack"), Arity::Required, true),
    row(UNREAD, None, Some("exec"), Arity::Required, true),
    row(
        SET_UPSTREAM,
        Some(b'u'),
        Some("set-upstream"),
        Arity::None,
        true,
    ),
    row(UNREAD, None, Some("progress"), Arity::None, true),
    row(PRUNE, None, Some("prune"), Arity::None, true),
    row(NO_VERIFY, None, Some("no-verify"), Arity::None, true),
    row(FOLLOW_TAGS, None, Some("follow-tags"), Arity::None, true),
    // `PARSE_OPT_OPTARG`: only `--signed=<mode>` carries a value.
    row(SIGNED, None, Some("signed"), Arity::Optional, true),
    row(ATOMIC, None, Some("atomic"), Arity::None, true),
    row(
        PUSH_OPTION,
        Some(b'o'),
        Some("push-option"),
        Arity::Required,
        true,
    ),
    // `OPT_IPVERSION` rows are `PARSE_OPT_NONEG` (parse-options.h:636-640).
    row(UNREAD, Some(b'4'), Some("ipv4"), Arity::None, false),
    row(UNREAD, Some(b'6'), Some("ipv6"), Arity::None, false),
];

/// What:
///  Final-state facts of one `git push` region.
///  `bool` is true or false;
///       `Vec<WrapperOccurrence>` is an owned list of wrapper-flag positions.
/// Why:
///   `atomic_stated` is "the caller chose",
///  in either direction;
///  `dry_run` is the state
///       after the last `-n`,
///  `--dry-run` or `--no-dry-run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushRegion = { hasAtomicChoice: boolean; isDryRun: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushRegion {
    /// `--atomic` or `--no-atomic` was written,
    ///  in any accepted abbreviation.
    pub atomic_stated: bool,
    /// The push sends no updates.
    pub dry_run: bool,
    /// The `pre-push` hooks are bypassed (`--no-verify`,
    /// in any accepted abbreviation).
    pub no_verify: bool,
    /// `-f` or `--force` is on after every use was applied.
    pub(crate) force: bool,
    /// `--force-with-lease` is on after every use was applied.
    pub(crate) force_with_lease: bool,
    /// `--mirror` is on.
    pub(crate) mirror: bool,
    /// Wrapper-only flags in option position;
    ///  `flag` indexes the caller's list.
    pub wrapper: Vec<WrapperOccurrence>,
}

/// What:
///  Parse the region after `push`.
///  `Result<A, B>` is "either success `A` or failure `B`".
/// Why:
///   A region Git itself would refuse yields the refusal,
///  never a guessed fact set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsePushRegion(region: string[], wrapperFlags: string[]): PushRegion; // throws
/// ```
pub fn parse_push_region(
    region: &[OsString],
    wrapper_flags: &[&[u8]],
) -> Result<PushRegion, OptionError> {
    // `?` returns Git's refusal to our caller, or unwraps the tokenized region.
    let parsed: ParsedOptions = parse_options(region, PUSH_TABLE, DEFAULT_MODE, wrapper_flags)?;
    // `Ok(x)` is the success case of `Result`.
    return Ok(PushRegion {
        atomic_stated: is_stated(&parsed, ATOMIC),
        dry_run: is_enabled(&parsed, DRY_RUN),
        no_verify: is_enabled(&parsed, NO_VERIFY),
        force: is_enabled(&parsed, FORCE),
        force_with_lease: is_enabled(&parsed, FORCE_WITH_LEASE),
        mirror: is_enabled(&parsed, MIRROR),
        wrapper: parsed.wrapper,
    });
}

/// What:
///  Where a push goes and what it names,
/// read from its option region.
/// Why:
///   The Git LFS upload that runs before a push needs the destination remote and the refs the push will send;
/// an explicit repository and explicit refspecs name them,
/// and the options that send more than the named refs
///  (`--all`,
/// `--tags`,
/// `--mirror`) say which kinds of ref are sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushShape = { repository?: string; refspecs: string[]; everything: boolean; deleteOnly: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushShape {
    /// The repository the caller named (the first positional,
    /// or the value of `--repo`),
    /// if any.
    pub repository: Option<OsString>,
    /// The refspecs the caller named,
    /// in order,
    /// with `tag <name>` already joined into `refs/tags/<name>`.
    pub refspecs: Vec<OsString>,
    /// `--all` or `--branches`:
    /// every local branch.
    pub branches: bool,
    /// `--tags`:
    /// every local tag.
    pub tags: bool,
    /// `--mirror`:
    /// every ref,
    /// and the remote is made to match.
    pub mirror: bool,
    /// The push only deletes remote refs,
    /// so it sends no objects.
    pub deletes: bool,
    /// The value of `--recurse-submodules`,
    /// when one was written.
    pub recurse_submodules: Option<OsString>,
    /// `--follow-tags`,
    /// `--no-follow-tags` or neither:
    /// whether the caller decided that annotated tags follow the push.
    pub follow_tags_stated: bool,
    /// Whether annotated tags follow the push,
    /// as the last `--follow-tags` or `--no-follow-tags` left it.
    pub follow_tags: bool,
}

/// What:
///  The text written after the last occurrence of one option of a push,
/// or `None` when the option is absent or was written without a value.
///  `Option<OsString>` is "the text,
/// or no answer".
/// Why:
///   `push_shape` reads several valued options (`--repo`,
/// `--recurse-submodules`) the same way,
///  and a named function takes the place of a closure that would only borrow `parsed` and `region`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionValue(parsed: ParsedOptions, region: string[], id: number): string | undefined;
/// ```
fn option_value(
    parsed: &ParsedOptions,
    region: &[OsString],
    id: u16,
) -> Option<OsString> {
    let occurrence = last_occurrence(parsed, id)?;
    let value = occurrence.value?;
    return Some(<OsString as std::os::unix::ffi::OsStringExt>::from_vec(
        value_bytes(region, value).to_vec(),
    ));
}

/// What:
///  Read the destination and the named refs of a push.
///  `None` when the region is one Git itself would refuse.
/// Why:
///   One reading of the arguments serves the upload plan,
/// so the remote and the refs it names are the ones Git reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushShape(region: string[]): PushShape | undefined;
/// ```
pub fn push_shape(region: &[OsString]) -> Option<PushShape> {
    let parsed: ParsedOptions = parse_options(region, PUSH_TABLE, DEFAULT_MODE, &[]).ok()?;
    let mut positionals: Vec<OsString> = Vec::new();
    for index in positional_tokens(&parsed, region.len()) {
        positionals.push(region[index].clone());
    }
    // Git takes the first positional as the repository whatever `--repo` says; the option only fills in when none is typed.
    let repository: Option<OsString> = if positionals.is_empty() {
        option_value(&parsed, region, REPO)
    } else {
        Some(positionals.remove(0))
    };
    let mut refspecs: Vec<OsString> = Vec::new();
    let mut words = positionals.into_iter();
    while let Some(word) = words.next() {
        if word.as_encoded_bytes() == b"tag"
            && let Some(name) = words.next()
        {
            let mut joined: OsString = OsString::from("refs/tags/");
            joined.push(name);
            refspecs.push(joined);
        } else {
            refspecs.push(word);
        }
    }
    return Some(PushShape {
        repository,
        refspecs,
        branches: is_enabled(&parsed, ALL),
        tags: is_enabled(&parsed, TAGS),
        mirror: is_enabled(&parsed, MIRROR),
        deletes: is_enabled(&parsed, DELETE),
        recurse_submodules: option_value(&parsed, region, RECURSE_SUBMODULES),
        follow_tags_stated: is_stated(&parsed, FOLLOW_TAGS),
        follow_tags: is_enabled(&parsed, FOLLOW_TAGS),
    });
}

/// Options after which a rejected push is never integrated:
///  each either rewrites or removes remote history,
/// sends more than one kind of ref,
/// changes what the caller reads back,
/// or names its destination in a way the stacked push does not reproduce.
const NOT_STACKABLE: &[u16] = &[
    DRY_RUN,
    FORCE,
    FORCE_WITH_LEASE,
    FORCE_IF_INCLUDES,
    MIRROR,
    DELETE,
    ALL,
    TAGS,
    PRUNE,
    FOLLOW_TAGS,
    REPO,
    PORCELAIN,
];

/// What:
///  The option tokens of a push that may be integrated after a rejection,
/// or nothing when it may not.
///  `Option<Vec<OsString>>` is "the tokens,
/// or no answer".
/// Why:
///   Only a plain update of branches keeps its meaning when the wrapper merges what landed on the remote and pushes the
///  merge;
/// the stacked push repeats these tokens and replaces the remote and refspec arguments,
///  so the caller's `--no-verify`,
/// `--push-option` and the like still apply.
///  `--set-upstream` stays among the tokens because the branch records its upstream once the branch and destination
///  agree.
///   A region the table refuses,
/// a forced refspec (`+src:dst`) and every option in `NOT_STACKABLE` give nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stackableOptionTokens(region: string[]): string[] | undefined;
/// ```
pub fn stackable_option_tokens(region: &[OsString]) -> Option<Vec<OsString>> {
    let parsed: ParsedOptions = parse_options(region, PUSH_TABLE, DEFAULT_MODE, &[]).ok()?;
    for id in NOT_STACKABLE {
        if is_enabled(&parsed, *id) {
            return None;
        }
    }
    let positionals: Vec<usize> = positional_tokens(&parsed, region.len());
    for index in &positionals {
        if region[*index].as_encoded_bytes().first() == Some(&b'+') {
            return None;
        }
    }
    let mut tokens: Vec<OsString> = Vec::new();
    for (index, token) in region.iter().enumerate() {
        if !positionals.contains(&index) {
            tokens.push(token.clone());
        }
    }
    return Some(tokens);
}

/// What:
///  What the configuration says about a push,
///  as far as judging a failed push needs it.
/// Why:
///   Settings can make a push do more than its words say:
///  push submodules,
///  send push options,
///  sign,
///  and record an upstream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConfiguredPush = { asksForSubmodules: boolean; sendsPushOptions: boolean; signs: boolean; setsUpUpstream: boolean };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ConfiguredPush {
    /// `push.recurseSubmodules` or `submodule.recurse` asks the push to see to submodules.
    pub(crate) asks_for_submodules: bool,
    /// `push.pushOption` sends the server words to act on with every push.
    pub(crate) sends_push_options: bool,
    /// `push.gpgSign` asks the server to record a signed certificate.
    pub(crate) signs: bool,
    /// `push.autoSetupRemote` makes a push record an upstream without `--set-upstream`.
    pub(crate) sets_up_upstream: bool,
}

/// What:
///  How a failed push is judged by what its destinations now hold.
///  An `enum` is a TS union of names.
/// Why:
///   The destinations show which objects their references name and nothing else,
///  so a push that asked for more is left to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldJudgement = 'leftToGit' | 'judged' | 'judgedThenPushedAgain';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HeldJudgement {
    /// Git's own report and status stand.
    LeftToGit,
    /// A push whose destinations hold everything it sends ends well.
    Judged,
    /// The same,
    /// after the same push ran once more:
    /// Git records no upstream for a refused reference,
    /// and does for one it finds up to date.
    JudgedThenPushedAgain,
}

/// What:
///  Whether the value written after `--recurse-submodules` asks for anything.
///  `OsString` is text as the operating system holds it,
///  not necessarily UTF-8.
/// Why:
///   `no` is the one value that asks for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesSubmoduleWork = (value: string) => value !== 'no';
/// ```
fn names_submodule_work(value: OsString) -> bool {
    return value != "no";
}

/// What:
///  Say how a failed push with these words and settings is judged.
/// Why:
///   `--dry-run` publishes nothing;
///  the reader of `--porcelain` was told of a refused reference;
///  no destination of this repository shows what became of a submodule,
///  and no reference shows whether the server acted on a push option or recorded a signature;
///  and a push that forces or removes is never run a second time to record an upstream,
///  because the second run could overwrite what arrived in between.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldJudgement(region: string[], configured: ConfiguredPush): HeldJudgement;
/// ```
pub(crate) fn held_judgement(
    region: &[OsString],
    configured: ConfiguredPush,
) -> HeldJudgement {
    // What: `let ... else` takes the parsed options out of a `Result`, or leaves early.
    // Why:  A region the table refuses says nothing about what was asked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parsed === undefined) return 'leftToGit';
    // ```
    let Ok(parsed) = parse_options(region, PUSH_TABLE, DEFAULT_MODE, &[]) else {
        return HeldJudgement::LeftToGit;
    };
    if is_enabled(&parsed, DRY_RUN) || is_enabled(&parsed, PORCELAIN) {
        return HeldJudgement::LeftToGit;
    }
    // A typed `--recurse-submodules` overrides the settings; only `no` and `--no-recurse-submodules` ask for nothing.
    let asks_for_submodules: bool = if is_stated(&parsed, RECURSE_SUBMODULES) {
        option_value(&parsed, region, RECURSE_SUBMODULES).is_some_and(names_submodule_work)
    } else {
        configured.asks_for_submodules
    };
    if asks_for_submodules {
        return HeldJudgement::LeftToGit;
    }
    // A typed option overrides its setting.
    for (id, configured_to) in [
        (PUSH_OPTION, configured.sends_push_options),
        (SIGNED, configured.signs),
    ] {
        let asked: bool = if is_stated(&parsed, id) {
            is_enabled(&parsed, id)
        } else {
            configured_to
        };
        if asked {
            return HeldJudgement::LeftToGit;
        }
    }
    if !is_enabled(&parsed, SET_UPSTREAM) && !configured.sets_up_upstream {
        return HeldJudgement::Judged;
    }
    for id in [FORCE, FORCE_WITH_LEASE, MIRROR, DELETE, PRUNE] {
        if is_enabled(&parsed, id) {
            return HeldJudgement::LeftToGit;
        }
    }
    for index in positional_tokens(&parsed, region.len()) {
        // `+src:dst` forces one reference, and `:dst` removes one.
        let first: Option<&u8> = region[index].as_encoded_bytes().first();
        if first == Some(&b'+') || (first == Some(&b':') && region[index].len() > 1) {
            return HeldJudgement::LeftToGit;
        }
    }
    return HeldJudgement::JudgedThenPushedAgain;
}

/// Facts in every accepted spelling,
///  and real-Git controls of the table and its abbreviations.
#[cfg(test)]
#[path = "command_push_tests.rs"]
mod tests;
