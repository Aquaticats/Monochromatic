//! What:
//! The rewrite of an `fd` or `fdfind` command line that follows links:
//! it removes `-L`/`--follow`,
//! prepends `--no-follow`,
//! turns each positional search path into a `--search-path` option,
//! and appends each outside directory link path as another `--search-path`.
//! Why:
//! `fd` refuses a positional path beside `--search-path` and refuses a file as a search path;
//! turning every path into `--search-path` lets the rewrite add the directory links outside the walked folders while
//! a file link stays listed as the symlink entry it already is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fd-writer.ts
//! export function rewriteFd(name: string, args: string[], cwd: string): FollowingRewrite | undefined;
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
/// and build the notice.
use super::{
    lossy,
    non_following_notice,
    rewrite_short_follow,
    short_cluster_has_letter,
    short_cluster_uses_next_word,
};
/// Imports the reader that cuts a long flag name from its `=value`.
use crate::rg_flags::long_flag_name;

/// What:
/// `const FD_VALUE_SHORT: &str` lists the fd short options that take a value.
/// Why:
/// A letter after one of these is that value,
/// not a flag,
/// and the next word may be the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FD_VALUE_SHORT = 'dEteSoXxjCc';
/// ```
const FD_VALUE_SHORT: &str = "dEteSoXxjCc";

/// What:
/// `const FD_VALUE_LONG: &[&str]` lists the fd long options that take a value.
/// Why:
/// The walk must skip each value rather than read it as a search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FD_VALUE_LONG = ['--and', '--max-depth', /* ... */];
/// ```
const FD_VALUE_LONG: &[&str] = &[
    "--and",
    "--max-depth",
    "--min-depth",
    "--exact-depth",
    "--exclude",
    "--prune",
    "--type",
    "--extension",
    "--size",
    "--owner",
    "--mode",
    "--exec",
    "--exec-batch",
    "--color",
    "--threads",
    "--base-directory",
    "--search-path",
    "--ignore-file",
    "--max-results",
    "--changed-within",
    "--changed-before",
    "--path-separator",
];

/// What:
/// `fn is_a_directory(working_directory: &Path, display: &OsString) -> bool` answers whether an added link path
/// reaches a directory.
/// Why:
/// `fd` accepts only directories as search paths,
/// so a file link is not added as one.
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
/// `pub(super) fn rewrite_fd(name, arguments, working_directory) -> Option<FollowingRewrite>` rewrites one fd run.
/// Why:
/// A run without a follow flag returns `None` before any folder is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rewriteFd(name, args, cwd): FollowingRewrite | undefined { ... }
/// ```
pub(super) fn rewrite_fd(
    name: &str,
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
            if flag_name == "--follow" {
                follows = true;
            } else if flag_name == "--no-follow" {
                follows = false;
            }
            if FD_VALUE_LONG.contains(&flag_name) && !has_inline && index + 1 < readable.len() {
                index += 1;
            }
            index += 1;
            continue;
        }
        if text.starts_with('-') && text.len() > 1 {
            if short_cluster_has_letter(&text, 'L', FD_VALUE_SHORT) {
                follows = true;
            }
            if short_cluster_uses_next_word(&text, FD_VALUE_SHORT) && index + 1 < readable.len() {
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
    let mut rewritten: Vec<OsString> = vec![OsString::from("--no-follow")];
    let mut roots: Vec<OsString> = Vec::new();
    let mut path_positionals: Vec<OsString> = Vec::new();
    let mut pattern_seen: bool = false;
    let mut after_double_dash: bool = false;
    let mut rewrite_index: usize = 0;
    while rewrite_index < readable.len() {
        let text: String = readable[rewrite_index].clone();
        let original: OsString = arguments[rewrite_index].clone();
        if after_double_dash {
            if !pattern_seen {
                // What:     The first word after `--` is fd's pattern.
                // Why:      It is not a search path and stays positional.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // rewritten.push(original); patternSeen = true;
                // ```
                pattern_seen = true;
                rewritten.push(original);
            } else {
                // What:     A path after `--` is kept for a moment and turned into a `--search-path` option.
                // Why:      fd refuses a positional path beside `--search-path`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pathPositionals.push(original);
                // ```
                path_positionals.push(original.clone());
                roots.push(original);
            }
            rewrite_index += 1;
            continue;
        }
        if text == "--" {
            after_double_dash = true;
            rewrite_index += 1;
            continue;
        }
        if text.starts_with("--") {
            let flag_name: &str = long_flag_name(&text);
            let has_inline: bool = text.contains('=');
            if flag_name == "--follow" {
                rewrite_index += 1;
                continue;
            }
            rewritten.push(original);
            if flag_name == "--search-path" {
                if has_inline {
                    if let Some((_, value)) = text.split_once('=') {
                        // What:             A path given inline is a root the walk reads.
                        // Why:              The walk must find links inside every folder the real tool will walk.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // roots.push(value);
                        // ```
                        roots.push(OsString::from(value));
                    }
                } else if rewrite_index + 1 < arguments.len() {
                    rewrite_index += 1;
                    rewritten.push(arguments[rewrite_index].clone());
                    // What:             A path given as the next word is a root of the walk too.
                    // Why:              Without it a link inside that root would be missed.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // roots.push(arguments[rewrite_index]);
                    // ```
                    roots.push(arguments[rewrite_index].clone());
                }
                rewrite_index += 1;
                continue;
            }
            if FD_VALUE_LONG.contains(&flag_name)
                && !has_inline
                && rewrite_index + 1 < arguments.len()
            {
                rewrite_index += 1;
                rewritten.push(arguments[rewrite_index].clone());
            }
            rewrite_index += 1;
            continue;
        }
        if text.starts_with('-') && text.len() > 1 {
            if short_cluster_has_letter(&text, 'L', FD_VALUE_SHORT) {
                if let Some(token) = rewrite_short_follow(&text, 'L', None, FD_VALUE_SHORT) {
                    // What:     The rewritten short cluster keeps every other letter and any glued value.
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
            if short_cluster_uses_next_word(&text, FD_VALUE_SHORT)
                && rewrite_index + 1 < arguments.len()
            {
                rewrite_index += 1;
                rewritten.push(arguments[rewrite_index].clone());
            }
            rewrite_index += 1;
            continue;
        }
        if !pattern_seen {
            // What:     The first positional word is fd's pattern.
            // Why:      It stays in place and is not a search path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // patternSeen = true; rewritten.push(original);
            // ```
            pattern_seen = true;
            rewritten.push(original);
        } else {
            // What:     A later positional word is a search path and is kept to become `--search-path`.
            // Why:      The rewrite moves paths out of positional words so it can add more search paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pathPositionals.push(original); roots.push(original);
            // ```
            path_positionals.push(original.clone());
            roots.push(original);
        }
        rewrite_index += 1;
    }
    let had_roots: bool = !roots.is_empty();
    if !had_roots {
        // What:     With no path fd searches `.`, so the walk reads `.` and the rewritten command names it explicitly
        // if a path is added.
        // Why:      Adding only another `--search-path` would otherwise stop fd searching the working directory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // roots.push('.');
        // ```
        roots.push(OsString::from("."));
    }
    let walk = walk_extra_link_paths(working_directory, &roots);
    let mut added: usize = 0;
    if !had_roots {
        // What:     The default `.` becomes an explicit `--search-path .`.
        // Why:      fd refuses a positional path beside `--search-path`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pathPositionals.push('.');
        // ```
        path_positionals.push(OsString::from("."));
    }
    for path in path_positionals {
        rewritten.push(OsString::from("--search-path"));
        rewritten.push(path);
    }
    for path in walk.paths {
        if is_a_directory(working_directory, &path) {
            // What:     Only a directory link path is added, because fd refuses a file as a search path.
            // Why:      A file link is already listed by fd as the symlink entry it is.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rewritten.push('--search-path', path);
            // ```
            rewritten.push(OsString::from("--search-path"));
            rewritten.push(path);
            // What:     This added path is counted for the notice line.
            // Why:      Only a path the rewrite really added is named in the count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // added += 1;
            // ```
            added += 1;
        }
    }
    return Some(FollowingRewrite {
        arguments: rewritten,
        notice: non_following_notice(name, added, walk.skipped_links),
    });
}
