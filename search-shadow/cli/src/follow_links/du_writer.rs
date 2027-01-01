//! What:
//! The rewrite of a `du` command line that follows links:
//! it replaces `-L`/`--dereference` with `-D`/`--dereference-args`,
//! which follows links only on the command line,
//! and appends the outside link paths as operands.
//! Why:
//! GNU `du` has an option that follows command-line links only,
//! so a circle inside a folder is not followed while each added link path is counted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // du-writer.ts
//! export function rewriteDu(args: string[], cwd: string): FollowingRewrite | undefined;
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
/// cut a long flag's name,
/// read simple operands,
/// turn operands into operating-system texts,
/// and build the notice.
use super::{
    lossy,
    non_following_notice,
    operands_as_os,
    rewrite_short_follow,
    short_cluster_has_letter,
    short_cluster_uses_next_word,
    simple_operands,
};
/// Imports the reader that cuts a long flag name from its `=value`.
use crate::rg_flags::long_flag_name;

/// What:
/// `const DU_VALUE_SHORT: &str` lists the du short options that take a value.
/// Why:
/// A letter after one of these is that value and the next word may be the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DU_VALUE_SHORT = 'BdXt';
/// ```
const DU_VALUE_SHORT: &str = "BdXt";

/// What:
/// `const DU_VALUE_LONG: &[&str]` lists the du long options that take a value.
/// Why:
/// The walk must skip each value rather than read it as a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DU_VALUE_LONG = ['--block-size', '--max-depth', /* ... */];
/// ```
const DU_VALUE_LONG: &[&str] = &[
    "--block-size",
    "--max-depth",
    "--exclude",
    "--exclude-from",
    "--threshold",
    "--files0-from",
    "--time-style",
    "--time",
];

/// What:
/// `pub(super) fn rewrite_du(arguments, working_directory) -> Option<FollowingRewrite>` rewrites one du run.
/// Why:
/// A run without `-L`/`--dereference` returns `None` before any folder is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rewriteDu(args, cwd): FollowingRewrite | undefined { ... }
/// ```
pub(super) fn rewrite_du(
    arguments: &[OsString],
    working_directory: &Path,
) -> Option<FollowingRewrite> {
    let readable: Vec<String> = lossy(arguments);
    let mut follows: bool = false;
    let mut index: usize = 0;
    while index < readable.len() {
        let text: String = readable[index].clone();
        if text == "--" {
            break;
        }
        if text.starts_with("--") {
            let flag_name: &str = long_flag_name(&text);
            let has_inline: bool = text.contains('=');
            if flag_name == "--files0-from" {
                // What:     Paths read from a file are not known here, so this rewrite declines.
                // Why:      Guessing the operands could miss a link path or walk a wrong folder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return undefined;
                // ```
                return None;
            }
            if flag_name == "--dereference" {
                follows = true;
            } else if flag_name == "--dereference-args" || flag_name == "--no-dereference" {
                follows = false;
            }
            if DU_VALUE_LONG.contains(&flag_name) && !has_inline && index + 1 < readable.len() {
                index += 1;
            }
            index += 1;
            continue;
        }
        if text.starts_with('-') && text.len() > 1 {
            for letter in text.chars().skip(1) {
                if DU_VALUE_SHORT.contains(letter) {
                    break;
                }
                if letter == 'L' {
                    follows = true;
                }
                if letter == 'D' || letter == 'H' || letter == 'P' {
                    follows = false;
                }
            }
            if short_cluster_uses_next_word(&text, DU_VALUE_SHORT) && index + 1 < readable.len() {
                index += 1;
            }
            index += 1;
            continue;
        }
        index += 1;
    }
    if !follows {
        return None;
    }
    let operands: Vec<String> =
        simple_operands(&readable, DU_VALUE_SHORT, DU_VALUE_LONG, "", &[], false);
    let had_operands: bool = !operands.is_empty();
    let roots: Vec<OsString> = if had_operands {
        operands_as_os(&operands)
    } else {
        vec![OsString::from(".")]
    };
    let walk = walk_extra_link_paths(working_directory, &roots);
    let added: usize = walk.paths.len();
    let mut rewritten: Vec<OsString> = Vec::new();
    let mut rewrite_index: usize = 0;
    let mut after_double_dash: bool = false;
    while rewrite_index < arguments.len() {
        let text: String = readable[rewrite_index].clone();
        if after_double_dash {
            rewritten.push(arguments[rewrite_index].clone());
            rewrite_index += 1;
            continue;
        }
        if text == "--" {
            after_double_dash = true;
            rewritten.push(arguments[rewrite_index].clone());
            rewrite_index += 1;
            continue;
        }
        if text.starts_with("--") {
            let flag_name: &str = long_flag_name(&text);
            if flag_name == "--dereference" {
                // What:     The non-following long option follows command-line links only.
                // Why:      The real tool still follows each added link path and never a link inside a folder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // rewritten.push('--dereference-args');
                // ```
                rewritten.push(OsString::from("--dereference-args"));
                rewrite_index += 1;
                continue;
            }
            rewritten.push(arguments[rewrite_index].clone());
            if DU_VALUE_LONG.contains(&flag_name)
                && !text.contains('=')
                && rewrite_index + 1 < arguments.len()
            {
                rewrite_index += 1;
                rewritten.push(arguments[rewrite_index].clone());
            }
            rewrite_index += 1;
            continue;
        }
        if text.starts_with('-') && text.len() > 1 {
            if short_cluster_has_letter(&text, 'L', DU_VALUE_SHORT) {
                if let Some(token) = rewrite_short_follow(&text, 'L', Some('D'), DU_VALUE_SHORT) {
                    // What:     The rewritten cluster keeps every other letter and any glued value.
                    // Why:      `-sL` becomes `-sD` while `-L` becomes `-D`.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // rewritten.push(token);
                    // ```
                    rewritten.push(token);
                }
            } else {
                rewritten.push(arguments[rewrite_index].clone());
            }
            if short_cluster_uses_next_word(&text, DU_VALUE_SHORT)
                && rewrite_index + 1 < arguments.len()
            {
                rewrite_index += 1;
                rewritten.push(arguments[rewrite_index].clone());
            }
            rewrite_index += 1;
            continue;
        }
        rewritten.push(arguments[rewrite_index].clone());
        rewrite_index += 1;
    }
    if !had_operands && added > 0 {
        // What:     `.` is added explicitly when the caller named no operand and link paths are appended.
        // Why:      Appending operands would otherwise replace the default working directory.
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
        notice: non_following_notice("du", added, walk.skipped_links),
    });
}
