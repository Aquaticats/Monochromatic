//! What:
//! The rewrite of a ripgrep command line that follows links:
//! it removes `-L`/`--follow`,
//! prepends `--no-follow` so a configuration file cannot turn it back on,
//! and appends the link paths whose targets lie outside the walked folders.
//! Why:
//! Ripgrep follows links only when asked,
//! so removing its follow flag stops the circle while the added paths still search a file that only a link reaches.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rg-writer.ts
//! export function rewriteRg(args: string[], cwd: string): FollowingRewrite | undefined;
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
/// the roots default,
/// and the notice builder.
use super::{
    lossy,
    non_following_notice,
    roots_or_current_directory,
};

/// Imports the record of ripgrep's configuration file,
/// whose words can ask for link following.
use crate::rg_config::RipgrepConfig;
/// Imports ripgrep's complete flag vocabulary,
/// so an unknown flag makes this rewrite decline rather than guess what word is a path.
use crate::rg_flags::{
    is_known_long_flag,
    is_known_short_letter,
    long_flag_name,
    long_flag_takes_value,
    short_letter_takes_value,
};

/// What:
/// `pub(crate) fn configuration_follows_links(configuration: &RipgrepConfig) -> bool` answers whether the ripgrep
/// configuration file's words leave link following on.
/// Why:
/// ripgrep prepends those words to the command line,
/// so a `--follow` there makes a run follow links without the flag on the command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function configurationFollowsLinks(configuration: RipgrepConfig): boolean { ... }
/// ```
pub(crate) fn configuration_follows_links(configuration: &RipgrepConfig) -> bool {
    let words: &[String] = match configuration {
        RipgrepConfig::Words {
            words,
            ..
        } => words,
        _ => return false,
    };
    let mut follows: bool = false;
    for word in words {
        let text: String = word.clone();
        if text == "--follow" {
            follows = true;
        } else if text == "--no-follow" {
            follows = false;
        } else if text.starts_with('-') && !text.starts_with("--") && text.len() > 1 {
            // What:     A short cluster is read up to its first value letter, and `L` is follow.
            // Why:      `-L` is ripgrep's short spelling of the same switch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const letter of [...text].slice(1)) { if (letter === 'L') follows = true; if (takesValue(letter)) break; }
            // ```
            for letter in text.chars().skip(1) {
                if letter == 'L' {
                    follows = true;
                }
                if short_letter_takes_value(letter) {
                    break;
                }
            }
        }
    }
    return follows;
}

/// What:
/// `pub(super) fn rewrite_rg(arguments, working_directory) -> Option<FollowingRewrite>` rewrites one ripgrep run.
/// Why:
/// The shim calls it only for the name `rg`,
/// and a run without a follow flag returns `None` before any folder is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rewriteRg(args, cwd): FollowingRewrite | undefined { ... }
/// ```
pub(super) fn rewrite_rg(
    arguments: &[OsString],
    working_directory: &Path,
    configuration_follows: bool,
) -> Option<FollowingRewrite> {
    let readable: Vec<String> = lossy(arguments);
    let mut rewritten: Vec<OsString> = Vec::new();
    let mut positionals: Vec<OsString> = Vec::new();
    let mut follows: bool = configuration_follows;
    let mut pattern_from_flag: bool = false;
    let mut files_mode: bool = false;
    let mut after_double_dash: bool = false;
    let mut index: usize = 0;
    while index < arguments.len() {
        let text: String = readable[index].clone();
        let original: OsString = arguments[index].clone();
        if after_double_dash {
            // What:     Every word after `--` is a positional word.
            // Why:      The rewrite keeps it and later reads it as the pattern or a search path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // positionals.push(original); rewritten.push(original);
            // ```
            positionals.push(original.clone());
            rewritten.push(original);
            index += 1;
            continue;
        }
        if text == "--" {
            // What:     `--` ends ripgrep's options.
            // Why:      A later word starting with a dash is a pattern or path.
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
            if flag_name == "--in" || flag_name == "--in0" {
                // What:     Path lists read from a file are not read here, so the rewrite declines.
                // Why:      Guessing the roots would walk a wrong folder and could miss a link path.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return undefined;
                // ```
                return None;
            }
            if !is_known_long_flag(flag_name) {
                // What:     An unknown flag may take the next word as its value, so this rewrite declines.
                // Why:      A wrong guess could turn a value into a path or lose a search path.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return undefined;
                // ```
                return None;
            }
            if flag_name == "--follow" {
                follows = true;
                index += 1;
                continue;
            }
            if flag_name == "--no-follow" {
                follows = false;
                rewritten.push(original);
                index += 1;
                continue;
            }
            if flag_name == "--regexp" || flag_name == "--file" {
                pattern_from_flag = true;
            }
            if flag_name == "--files" {
                files_mode = true;
            }
            rewritten.push(original);
            if long_flag_takes_value(flag_name) && !has_inline && index + 1 < arguments.len() {
                index += 1;
                rewritten.push(arguments[index].clone());
            }
            index += 1;
            continue;
        }
        if text.starts_with('-') && text.len() > 1 {
            let letters: Vec<char> = text.chars().skip(1).collect();
            let mut rebuilt: String = String::from("-");
            let mut consumes_next: bool = false;
            let mut position: usize = 0;
            while position < letters.len() {
                let letter: char = letters[position];
                if !is_known_short_letter(letter) {
                    // What:     An unknown short letter may take a value, so this rewrite declines.
                    // Why:      A wrong guess could lose a search path.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return undefined;
                    // ```
                    return None;
                }
                if letter == 'L' {
                    follows = true;
                    position += 1;
                    continue;
                }
                rebuilt.push(letter);
                if letter == 'e' || letter == 'f' {
                    pattern_from_flag = true;
                }
                if short_letter_takes_value(letter) {
                    let rest: String = letters[(position + 1)..].iter().collect();
                    if rest.is_empty() {
                        consumes_next = true;
                    } else {
                        // What:     A glued value stays glued to its flag in the rebuilt word.
                        // Why:      Changing the flag cluster must not change the option's value.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // rebuilt += rest;
                        // ```
                        rebuilt.push_str(&rest);
                    }
                    break;
                }
                position += 1;
            }
            if rebuilt != "-" {
                rewritten.push(OsString::from(rebuilt));
            }
            if consumes_next && index + 1 < arguments.len() {
                index += 1;
                rewritten.push(arguments[index].clone());
            }
            index += 1;
            continue;
        }
        // What:     A non-option word is a pattern or a search path.
        // Why:      The rewrite keeps it and later walks it when it is a path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // positionals.push(original); rewritten.push(original);
        // ```
        positionals.push(original.clone());
        rewritten.push(original);
        index += 1;
    }
    if !follows {
        return None;
    }
    let original_positionals: Vec<OsString> = positionals.clone();
    if !pattern_from_flag && !files_mode && original_positionals.is_empty() {
        // What:     A run with no pattern word and no `--files` is left to ripgrep's own error.
        // Why:      Appending `.` or a link path would turn the error into a search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    let path_positionals: Vec<OsString> = if pattern_from_flag || files_mode {
        original_positionals.clone()
    } else {
        original_positionals[1..].to_vec()
    };
    let mut roots: Vec<OsString> = Vec::new();
    for word in &path_positionals {
        if word.to_string_lossy() == "-" {
            continue;
        }
        // What:     The remaining positional words are the folders or files to search.
        // Why:      The walk reads them to find links; `-` is standard input and is not walked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // roots.push(word);
        // ```
        roots.push(word.clone());
    }
    // What:     `--no-follow` stands first on the command line so it comes after any configuration-file words and
    // wins.
    // Why:      The walk must not follow links inside folders even when the configuration file asked for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rewritten.unshift('--no-follow');
    // ```
    rewritten.insert(0, OsString::from("--no-follow"));
    let had_roots: bool = !roots.is_empty();
    let roots_for_walk: Vec<OsString> = roots_or_current_directory(roots);
    let walk = walk_extra_link_paths(working_directory, &roots_for_walk);
    let added: usize = walk.paths.len();
    if !had_roots && added > 0 {
        // What:     The pattern words and then `.` are added when the caller named no path and link paths are
        // appended.
        // Why:      Appending paths would otherwise replace the default working directory as the only operand.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rewritten.push(...(pattern ? [pattern] : []), '.');
        // ```
        if !pattern_from_flag && !files_mode {
            rewritten.push(original_positionals[0].clone());
        }
        rewritten.push(OsString::from("."));
    }
    for path in walk.paths {
        rewritten.push(path);
    }
    return Some(FollowingRewrite {
        arguments: rewritten,
        notice: non_following_notice("rg", added, walk.skipped_links),
    });
}
