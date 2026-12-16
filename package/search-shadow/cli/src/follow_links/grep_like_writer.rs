//! What:
//! The rewrite of the grep-like searchers:
//! `grep`,
//! `egrep`,
//! `fgrep`,
//! `ugrep`,
//! `ug`,
//! `ag` and `ack`.
//! It removes the flag that follows links,
//! adds the link paths whose targets lie outside the walked folders,
//! and keeps every other word of the command line byte for byte.
//! Why:
//! All seven read a pattern and path words in the same broad grammar,
//! so one parser parameterised by each tool's own follow and value flags keeps their rules from drifting apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // grep-like-writer.ts
//! export function rewriteGrepLike(name: string, args: string[], cwd: string): FollowingRewrite | undefined;
//! ```

/// Imports the owned operating-system text type,
/// because each untouched word keeps its original bytes.
use std::ffi::OsString;

/// Imports the borrowed path type of the working directory.
use std::path::Path;

/// Imports the record the rewrite answers with.
use super::FollowingRewrite;

/// Imports the walk that finds the link paths to add.
use super::link_walk::walk_extra_link_paths;

/// Imports the helpers that copy arguments as text,
/// rewrite a short cluster,
/// test a short cluster,
/// default the roots,
/// build the notice,
/// and reach ripgrep's long-flag name cutter.
use super::{
    lossy,
    non_following_notice,
    rewrite_short_follow,
    roots_or_current_directory,
    short_cluster_has_letter,
    short_cluster_uses_next_word,
};
/// Imports the reader that cuts a long flag name from its `=value`.
use crate::rg_flags::long_flag_name;

/// What:
/// `struct GrepLikeSpec` holds the flags of one grep-like tool that decide how a following command line is rewritten.
/// Why:
/// The seven tools share a grammar but spell their follow flag and value flags differently,
/// and one table per tool is easier to check than seven copies of the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GrepLikeSpec = {
///   followShort?: string; nonFollowShort?: string;
///   followLong: string[]; nonFollowLong?: string;
///   offShortAnywhere: string[]; offLongAnywhere: string[];
///   offLong: string[]; overrideFlag?: string;
///   valueShort: string; valueLong: string[];
///   patternShort: string; patternLong: string[];
///   patternIsFirst: boolean;
/// };
/// ```
struct GrepLikeSpec {
    /// The short letter that turns link following on.
    follow_short: Option<char>,
    /// The short letter that replaces the follow letter,
    /// or nothing to drop it.
    non_follow_short: Option<char>,
    /// The long flags that turn link following on.
    follow_long: &'static [&'static str],
    /// The long flag that replaces a follow long flag,
    /// or nothing to drop it.
    non_follow_long: Option<&'static str>,
    /// Short letters that turn following off wherever they appear,
    /// such as ugrep's `-p`.
    off_short_anywhere: &'static [char],
    /// Long flags that turn following off wherever they appear.
    off_long_anywhere: &'static [&'static str],
    /// Long flags that turn following off as the last of them wins.
    off_long: &'static [&'static str],
    /// A flag prepended to the command line so a configuration file cannot turn following back on.
    override_flag: Option<&'static str>,
    /// Short letters that take a value.
    value_short: &'static str,
    /// Long flags that take a value.
    value_long: &'static [&'static str],
    /// Short letters that make a later word a pattern rather than a search path.
    pattern_short: &'static str,
    /// Long flags that make a later word a pattern rather than a search path.
    pattern_long: &'static [&'static str],
    /// Whether the first positional word is the pattern.
    pattern_is_first: bool,
}

/// The grep,
/// egrep and fgrep flags:
/// `-R` and `--dereference-recursive` follow links,
/// and `-r` recurses without.
const GREP_SPEC: GrepLikeSpec = GrepLikeSpec {
    follow_short: Some('R'),
    non_follow_short: Some('r'),
    follow_long: &["--dereference-recursive"],
    non_follow_long: Some("--recursive"),
    off_short_anywhere: &[],
    off_long_anywhere: &[],
    off_long: &[],
    override_flag: None,
    value_short: "ABCDdefm",
    value_long: &[
        "--after-context",
        "--before-context",
        "--context",
        "--binary-files",
        "--devices",
        "--directories",
        "--exclude",
        "--exclude-from",
        "--exclude-dir",
        "--file",
        "--group-separator",
        "--include",
        "--label",
        "--max-count",
        "--regexp",
    ],
    pattern_short: "ef",
    pattern_long: &["--regexp", "--file"],
    pattern_is_first: true,
};

/// The ugrep and ug flags:
/// the grep flags plus `-p`/`--no-dereference` turning following off anywhere.
const UGREP_SPEC: GrepLikeSpec = GrepLikeSpec {
    follow_short: Some('R'),
    non_follow_short: Some('r'),
    follow_long: &["--dereference-recursive"],
    non_follow_long: Some("--recursive"),
    off_short_anywhere: &['p'],
    off_long_anywhere: &["--no-dereference"],
    off_long: &[],
    override_flag: Some("--no-dereference"),
    value_short: "ABCDdefm",
    value_long: &[
        "--after-context",
        "--before-context",
        "--context",
        "--binary-files",
        "--devices",
        "--directories",
        "--exclude",
        "--exclude-from",
        "--exclude-dir",
        "--file",
        "--group-separator",
        "--include",
        "--label",
        "--max-count",
        "--regexp",
    ],
    pattern_short: "ef",
    pattern_long: &["--regexp", "--file"],
    pattern_is_first: true,
};

/// The ag flags:
/// `-f` and `--follow` follow links,
/// and `--follow` has no replacement.
const AG_SPEC: GrepLikeSpec = GrepLikeSpec {
    follow_short: Some('f'),
    non_follow_short: None,
    follow_long: &["--follow"],
    non_follow_long: None,
    off_short_anywhere: &[],
    off_long_anywhere: &[],
    off_long: &[],
    override_flag: None,
    value_short: "ABCGmpWX",
    value_long: &[
        "--max-count",
        "--depth",
        "--filename-pattern",
        "--file-search-regex",
    ],
    pattern_short: "",
    pattern_long: &[],
    pattern_is_first: true,
};

/// The ack flags:
/// `--follow` follows links and `--nofollow` turns it off.
const ACK_SPEC: GrepLikeSpec = GrepLikeSpec {
    follow_short: None,
    non_follow_short: None,
    follow_long: &["--follow"],
    non_follow_long: None,
    off_short_anywhere: &[],
    off_long_anywhere: &[],
    off_long: &["--nofollow"],
    override_flag: Some("--nofollow"),
    value_short: "ABCpPtmM",
    value_long: &[
        "--range-start",
        "--range-end",
        "--match",
        "--and",
        "--or",
        "--not",
        "--output",
        "--max-count",
        "--after-context",
        "--before-context",
        "--context",
        "--proximate",
        "--type",
    ],
    pattern_short: "",
    pattern_long: &["--match", "--and", "--or", "--not"],
    pattern_is_first: true,
};

/// What:
/// `fn spec_for(name) -> Option<&'static GrepLikeSpec>` picks the flag table of one tool name.
/// Why:
/// The entry point is handed the name the shadow ran under,
/// and the same rewrite serves every name of a group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const specFor = (name: string): GrepLikeSpec | undefined => { ... };
/// ```
fn spec_for(name: &str) -> Option<&'static GrepLikeSpec> {
    return match name {
        "grep" | "egrep" | "fgrep" => Some(&GREP_SPEC),
        "ugrep" | "ug" => Some(&UGREP_SPEC),
        "ag" => Some(&AG_SPEC),
        "ack" => Some(&ACK_SPEC),
        _ => None,
    };
}

/// What:
/// `pub(super) fn rewrite_grep_like(name, arguments, working_directory) -> Option<FollowingRewrite>` rewrites one
/// grep-like command line.
/// Why:
/// A command line without a follow flag must return `None` before any directory is read,
/// which keeps the normal search's start cost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rewriteGrepLike(name, args, cwd): FollowingRewrite | undefined { ... }
/// ```
pub(super) fn rewrite_grep_like(
    name: &str,
    arguments: &[OsString],
    working_directory: &Path,
) -> Option<FollowingRewrite> {
    let spec: &GrepLikeSpec = spec_for(name)?;
    let readable: Vec<String> = lossy(arguments);
    let mut rewritten: Vec<OsString> = Vec::new();
    let mut follows: bool = false;
    let mut roots: Vec<OsString> = Vec::new();
    let mut pattern_from_flag: bool = false;
    let mut pattern_positional_seen: bool = false;
    let mut after_double_dash: bool = false;
    let mut index: usize = 0;
    while index < arguments.len() {
        let text: String = readable[index].clone();
        let original: OsString = arguments[index].clone();
        if after_double_dash {
            if spec.pattern_is_first && !pattern_from_flag && !pattern_positional_seen {
                // What:     The first word after `--` is the pattern when no flag supplied one.
                // Why:      It is not a search path and must not be walked as one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // patternPositionalSeen = true;
                // ```
                pattern_positional_seen = true;
            } else {
                // What:     Every other word after `--` is a search path.
                // Why:      The rewrite walks those paths to find links.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // roots.push(original);
                // ```
                roots.push(original.clone());
            }
            rewritten.push(original);
            index += 1;
            continue;
        }
        if text == "--" {
            // What:     `--` ends the options; every later word is positional.
            // Why:      A later word that starts with a dash is a path or pattern.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // afterDoubleDash = true;
            // ```
            after_double_dash = true;
            rewritten.push(original);
            index += 1;
            continue;
        }
        if text.starts_with("--") {
            let flag_name: &str = long_flag_name(&text);
            let has_inline: bool = text.contains('=');
            if spec.off_long_anywhere.contains(&flag_name) {
                // What:     This option turns following off wherever it appears, so there is nothing to rewrite.
                // Why:      Leaving the command untouched costs nothing and keeps the tool's own behavior.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return undefined;
                // ```
                return None;
            }
            if spec.follow_long.contains(&flag_name) {
                follows = true;
                if let Some(replacement) = spec.non_follow_long {
                    // What:     A non-following long flag with the same recursion is put in its place.
                    // Why:      The walk must still recurse through the folders, just not through links inside them.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // rewritten.push(replacement);
                    // ```
                    rewritten.push(OsString::from(replacement));
                }
                index += 1;
                continue;
            }
            if spec.off_long.contains(&flag_name) {
                follows = false;
                rewritten.push(original);
                index += 1;
                continue;
            }
            if spec.pattern_long.contains(&flag_name) {
                // What:     This option supplies a pattern, so the first positional is already a search path.
                // Why:      Misreading a pattern as a path would walk a string that names no folder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // patternFromFlag = true;
                // ```
                pattern_from_flag = true;
            }
            rewritten.push(original);
            if spec.value_long.contains(&flag_name) && !has_inline && index + 1 < arguments.len() {
                index += 1;
                rewritten.push(arguments[index].clone());
            }
            index += 1;
            continue;
        }
        if text.starts_with('-') && text.len() > 1 {
            for letter in text.chars().skip(1) {
                if spec.value_short.contains(letter) {
                    break;
                }
                if spec.off_short_anywhere.contains(&letter) {
                    // What:     A short letter that turns following off everywhere leaves nothing to rewrite.
                    // Why:      The real tool already walks without links inside folders.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return undefined;
                    // ```
                    return None;
                }
            }
            for letter in text.chars().skip(1) {
                if spec.pattern_short.contains(letter) {
                    // What:     This short letter supplies a pattern from its value.
                    // Why:      The next word is that value and not a pattern or path.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // patternFromFlag = true;
                    // ```
                    pattern_from_flag = true;
                }
                if spec.value_short.contains(letter) {
                    break;
                }
            }
            let has_follow: bool = spec.follow_short.is_some_and(|letter| {
                return short_cluster_has_letter(&text, letter, spec.value_short);
            });
            if has_follow {
                follows = true;
                let follow_letter: char = spec.follow_short.unwrap_or('R');
                if let Some(token) = rewrite_short_follow(
                    &text,
                    follow_letter,
                    spec.non_follow_short,
                    spec.value_short,
                ) {
                    // What:     The rewritten cluster keeps every other letter and any glued value.
                    // Why:      Only the follow letter changes.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // rewritten.push(token);
                    // ```
                    rewritten.push(token);
                }
            } else {
                rewritten.push(original);
            }
            if short_cluster_uses_next_word(&text, spec.value_short) && index + 1 < arguments.len()
            {
                index += 1;
                rewritten.push(arguments[index].clone());
            }
            index += 1;
            continue;
        }
        if spec.pattern_is_first && !pattern_from_flag && !pattern_positional_seen {
            // What:     The first positional word is the pattern.
            // Why:      It is not a folder to walk.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // patternPositionalSeen = true;
            // ```
            pattern_positional_seen = true;
        } else {
            // What:     Every other positional word is a search path.
            // Why:      The walk starts from it to find links.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // roots.push(original);
            // ```
            roots.push(original.clone());
        }
        rewritten.push(original);
        index += 1;
    }
    if !follows {
        return None;
    }
    if spec.pattern_is_first && !pattern_from_flag && !pattern_positional_seen {
        // What:     An invalid command with neither pattern nor flag is left unchanged for the real tool to refuse.
        // Why:      Adding `.` and link paths would turn its error into a search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    if let Some(flag) = spec.override_flag {
        // What:     The override flag stands first on the rewritten command line so a configuration file cannot turn
        // following back on.
        // Why:      The user asked to follow links, and the shadow's walk must not follow them back into a circle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rewritten.unshift(flag);
        // ```
        rewritten.insert(0, OsString::from(flag));
    }
    let had_roots: bool = !roots.is_empty();
    let roots_for_walk: Vec<OsString> = roots_or_current_directory(roots);
    let walk = walk_extra_link_paths(working_directory, &roots_for_walk);
    let added: usize = walk.paths.len();
    if !had_roots && added > 0 {
        // What:     `.` is added explicitly when the caller named no path and link paths are appended.
        // Why:      Appending paths would otherwise replace the default working directory as the only operand.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rewritten.push('.');
        // ```
        rewritten.push(OsString::from("."));
    }
    for path in walk.paths {
        rewritten.push(path);
    }
    return Some(FollowingRewrite {
        arguments: rewritten,
        notice: non_following_notice(name, added, walk.skipped_links),
    });
}
