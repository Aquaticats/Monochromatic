//! What:
//! The rewrite of a `tree` command line that follows links:
//! it removes `-l` and appends the outside link paths as extra tree roots.
//! Why:
//! `tree` has no option that follows only command-line links,
//! so the rewrite lists each folder without following links and prints the added link paths as extra trees,
//! and the notice tells the caller that its output shape may differ.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tree-writer.ts
//! export function rewriteTree(args: string[], cwd: string): FollowingRewrite | undefined;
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
/// rewrite and test a short cluster,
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
/// `const TREE_VALUE_SHORT: &str` lists the tree short options that take a value.
/// Why:
/// A letter after one of these is that value and the next word may be the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TREE_VALUE_SHORT = 'LPIHTo';
/// ```
const TREE_VALUE_SHORT: &str = "LPIHTo";

/// What:
/// `const TREE_VALUE_LONG: &[&str]` lists the tree long options that take a value.
/// Why:
/// The walk must skip each value rather than read it as a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TREE_VALUE_LONG = ['--filelimit', '--timefmt', /* ... */];
/// ```
const TREE_VALUE_LONG: &[&str] = &[
    "--filelimit",
    "--timefmt",
    "--charset",
    "--sort",
    "--hintro",
    "--houtro",
    "--gitfile",
    "--scheme",
    "--authority",
    "--compress",
    "--fromfile",
    "--fromtabfile",
];

/// What:
/// `fn is_a_directory(working_directory: &Path, display: &OsString) -> bool` answers whether an added link path reaches
/// a directory.
/// Why:
/// `tree` already lists a symlink to a file as the link it is,
/// and an extra root that is a file makes tree report an error opening a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isADirectory = (cwd: string, display: string): boolean => statSync(join(cwd, display)).isDirectory();
/// ```
fn is_a_directory(
    working_directory: &Path,
    display: &OsString,
) -> bool {
    let path: &Path = Path::new(display);
    let actual = if path.is_absolute() {
        path.to_path_buf()
    } else {
        working_directory.join(path)
    };
    return std::fs::metadata(actual).is_ok_and(|metadata| {
        return metadata.is_dir();
    });
}

/// What:
/// `pub(super) fn rewrite_tree(arguments, working_directory) -> Option<FollowingRewrite>` rewrites one tree run.
/// Why:
/// A run without `-l` returns `None` before any folder is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rewriteTree(args, cwd): FollowingRewrite | undefined { ... }
/// ```
pub(super) fn rewrite_tree(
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
            if TREE_VALUE_LONG.contains(&flag_name)
                && !text.contains('=')
                && index + 1 < readable.len()
            {
                index += 1;
            }
            index += 1;
            continue;
        }
        if text.starts_with('-') && text.len() > 1 {
            if short_cluster_has_letter(&text, 'l', TREE_VALUE_SHORT) {
                // What:     `-l` asks tree to follow symbolic links like directories.
                // Why:      That is the walk that goes round a circle.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // follows = true;
                // ```
                follows = true;
            }
            if short_cluster_uses_next_word(&text, TREE_VALUE_SHORT) && index + 1 < readable.len() {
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
        simple_operands(&readable, TREE_VALUE_SHORT, TREE_VALUE_LONG, "", &[], false);
    let had_operands: bool = !operands.is_empty();
    let roots: Vec<OsString> = if had_operands {
        operands_as_os(&operands)
    } else {
        vec![OsString::from(".")]
    };
    let walk = walk_extra_link_paths(working_directory, &roots);
    let mut added: usize = 0;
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
            rewritten.push(arguments[rewrite_index].clone());
            if TREE_VALUE_LONG.contains(&flag_name)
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
            if short_cluster_has_letter(&text, 'l', TREE_VALUE_SHORT) {
                if let Some(token) = rewrite_short_follow(&text, 'l', None, TREE_VALUE_SHORT) {
                    // What:     The rewritten cluster keeps every other letter and any glued value.
                    // Why:      `-la` becomes `-a`, while `-L2` keeps its value.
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
            if short_cluster_uses_next_word(&text, TREE_VALUE_SHORT)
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
        // What:     `.` is added explicitly when the caller named no directory and link paths are appended.
        // Why:      Appending paths would otherwise replace the default working directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rewritten.push('.');
        // ```
        rewritten.push(OsString::from("."));
    }
    for path in walk.paths {
        if is_a_directory(working_directory, &path) {
            // What:     Only a directory link path is added, because tree lists a file link as the link it is.
            // Why:      An extra root that is a file makes tree report an error opening a directory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rewritten.push(path); added += 1;
            // ```
            rewritten.push(path);
            added += 1;
        }
    }
    return Some(FollowingRewrite {
        arguments: rewritten,
        notice: non_following_notice("tree", added, walk.skipped_links),
    });
}
