//! What:
//! The rewrite of a `find` or `bfs` command line that follows links:
//! it replaces `-L` (or bfs's `-follow`) with `-H`,
//! which follows only links standing on the command line,
//! and inserts the outside link paths as start points before the expression.
//! Why:
//! `-H` keeps a circle inside a folder from being followed while each added link path is still followed,
//! and the expression is untouched so the tool's own predicates and actions still run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // find-writer.ts
//! export function rewriteFind(name: string, args: string[], cwd: string): FollowingRewrite | undefined;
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

/// Imports the argument-text copier,
/// the operand conversion,
/// the roots default,
/// and the notice builder.
use super::{
    lossy,
    non_following_notice,
    operands_as_os,
    roots_or_current_directory,
};

/// Imports the start-point reader of find's refusal,
/// so both read the same start folders.
use crate::policy_find::{
    find_start_points,
    value_positions,
};

/// What:
/// `const LEADING_SWITCHES: &[&str]` lists the leading finder options that take no value.
/// Why:
/// One of them is `-L`,
/// the following switch this rewrite replaces,
/// and the others must be copied without being taken for a start point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEADING_SWITCHES = ['-H', '-L', '-P', '-E', '-X', '-d', '-s', '-x', '-follow'];
/// ```
const LEADING_SWITCHES: &[&str] = &["-H", "-L", "-P", "-E", "-X", "-d", "-s", "-x", "-follow"];

/// What:
/// `fn leading_takes_value(token: &str) -> bool` answers whether a leading finder option takes the next word.
/// Why:
/// `bfs -f PATH` makes that word a start point and `-D`/`-S` take values that are not options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leadingTakesValue = (token: string): boolean => ['-D', '-S', '-f'].includes(token);
/// ```
fn leading_takes_value(token: &str) -> bool {
    return ["-D", "-S", "-f"].contains(&token);
}

/// What:
/// `fn leading_glued(token: &str) -> bool` answers whether a leading finder option carries its value in its word.
/// Why:
/// `-j2` and `-O3` are whole options and not start points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leadingGlued = (token: string): boolean => token.length > 2 && (token.startsWith('-j') || token.startsWith('-O'));
/// ```
fn leading_glued(token: &str) -> bool {
    return token.len() > 2 && (token.starts_with("-j") || token.starts_with("-O"));
}

/// What:
/// `pub(super) fn rewrite_find(name, arguments, working_directory) -> Option<FollowingRewrite>` rewrites one finder
/// run.
/// Why:
/// The shim calls it for `find` and `bfs`,
/// and a run without `-L` returns `None` before any folder is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rewriteFind(name, args, cwd): FollowingRewrite | undefined { ... }
/// ```
pub(super) fn rewrite_find(
    name: &str,
    arguments: &[OsString],
    working_directory: &Path,
) -> Option<FollowingRewrite> {
    let readable: Vec<String> = lossy(arguments);
    let values: Vec<bool> = value_positions(&readable);
    let mut follows: bool = false;
    let mut index: usize = 0;
    while index < readable.len() {
        let token: &str = readable[index].as_str();
        if !values[index] {
            if token == "-L" || token == "-follow" {
                // What:     This switch asks the finder to follow every link while walking.
                // Why:      That is the walk that goes round a circle.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // follows = true;
                // ```
                follows = true;
            } else if token == "-H" || token == "-P" {
                // What:     A later switch that follows at most command-line links turns following off.
                // Why:      The last of these switches decides, as the real finder reads them.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // follows = false;
                // ```
                follows = false;
            }
        }
        if LEADING_SWITCHES.contains(&token) || leading_takes_value(token) {
            index += 1;
            continue;
        }
        if leading_glued(token) {
            index += 1;
            continue;
        }
        index += 1;
    }
    if !follows {
        return None;
    }
    let starts: Vec<OsString> =
        roots_or_current_directory(operands_as_os(&find_start_points(&readable)));
    let walk = walk_extra_link_paths(working_directory, &starts);
    let added: usize = walk.paths.len();
    let mut rewritten: Vec<OsString> = Vec::new();
    let mut rewrite_index: usize = 0;
    let mut had_start: bool = false;
    while rewrite_index < readable.len() {
        let token: &str = readable[rewrite_index].as_str();
        if LEADING_SWITCHES.contains(&token) || token == "-follow" {
            if token == "-L" || token == "-follow" {
                // What:     The following switch is dropped; one `-H` is added after the leading switches.
                // Why:      `-H` follows a link only when it stands on the command line.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // drop the switch
                // ```
            } else {
                rewritten.push(arguments[rewrite_index].clone());
            }
            rewrite_index += 1;
            continue;
        }
        if leading_takes_value(token) {
            rewritten.push(arguments[rewrite_index].clone());
            if rewrite_index + 1 < arguments.len() {
                rewritten.push(arguments[rewrite_index + 1].clone());
            }
            if token == "-f" {
                // What:         `-f PATH` gives a start point in the leading options.
                // Why:          The rewrite then needs no default `.` before the added paths.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // hadStart = true;
                // ```
                had_start = true;
            }
            rewrite_index += 2;
            continue;
        }
        if leading_glued(token) {
            rewritten.push(arguments[rewrite_index].clone());
            rewrite_index += 1;
            continue;
        }
        break;
    }
    // What:     `-H` stands after every leading switch so it wins over an earlier `-P`.
    // Why:      The real finder follows each added link path on the command line and never a link inside a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rewritten.push('-H');
    // ```
    rewritten.push(OsString::from("-H"));
    while rewrite_index < readable.len() {
        let token: &str = readable[rewrite_index].as_str();
        if token.starts_with('-') || token == "(" || token == "!" || token == "," {
            // What:     This is the first word of the expression, where start points end.
            // Why:      Added paths must stand before the expression so find reads them as start points.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // break;
            // ```
            break;
        }
        rewritten.push(arguments[rewrite_index].clone());
        had_start = true;
        rewrite_index += 1;
    }
    if !had_start {
        // What:     With no start point finder walks the working directory, and so must the rewritten command.
        // Why:      Appending added paths would otherwise replace that default.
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
    while rewrite_index < arguments.len() {
        if readable[rewrite_index] == "-follow" && !values[rewrite_index] {
            // What:     A `-follow` expression option is dropped after `-H` replaced what it asked for.
            // Why:      Leaving it would turn full following back on inside folders.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (word === '-follow') { rewrite_index += 1; continue; }
            // ```
            rewrite_index += 1;
            continue;
        }
        rewritten.push(arguments[rewrite_index].clone());
        rewrite_index += 1;
    }
    return Some(FollowingRewrite {
        arguments: rewritten,
        notice: non_following_notice(name, added, walk.skipped_links),
    });
}
