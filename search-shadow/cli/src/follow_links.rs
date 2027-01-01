//! What:
//! The rewrite that lets a shadowed tool follow links without walking any file twice or going round a link circle.
//! When the caller asks a tool to follow links,
//! the shadow walks the requested folders itself without following a symlink,
//! keeps every directory and file once by its device and inode,
//! and hands the real tool a walk that does not follow links plus the link paths whose targets lie outside the
//! folders the real tool walks anyway.
//! Why:
//! On 2026-12-16 two agents stood still in `grep -R` and `du`:
//! the `uses/` folders of the Git wrapper and `node_modules` hold links in circles,
//! and a walk that follows them reaches one file over more and more paths until it never ends (issue 6999).
//! The owner answered the same day:
//! "We control search shadow,
//! so this is a our problem."
//! A walk that follows no link (most searches) must not pay for this,
//! so nothing here runs unless the argument list asks to follow links.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // follow-links.ts
//! export function rewriteFollowingWalk(name: string, args: string[], cwd: string): { arguments: string[]; notice?: string } | undefined
//! ```

/// Imports the owned operating-system text type,
/// because arguments and paths may hold bytes that are not valid UTF-8.
use std::ffi::OsString;

/// Imports `Path` and `PathBuf` for the folders the walk reads and the paths it names.
use std::path::Path;

/// Imports the long-flag name reader of ripgrep's vocabulary,
/// which the operands reader uses to cut `--flag=value`.
use crate::rg_flags::long_flag_name;

/// The walk that finds the link paths to add when links are not followed.
pub mod link_walk;

/// The rewrite of the grep-like searchers.
mod grep_like_writer;

/// The rewrite of ripgrep's follow flag.
pub(crate) mod rg_writer;

/// The rewrite of fd's follow flag.
mod fd_writer;

/// The rewrite of find's and bfs's follow flag.
mod find_writer;

/// The rewrite of du's follow flag.
mod du_writer;

/// The rewrite of tree's follow flag.
mod tree_writer;

/// What:
/// `pub struct FollowingRewrite` is what this rewrite hands the shim:
/// the argument list to run the real tool with,
/// and the line to print when the shadow's walk differs from the real tool's own link-following walk.
/// Why:
/// The shim launches one real tool with this list and prints this line once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FollowingRewrite = { arguments: string[]; notice?: string };
/// ```
#[derive(Debug)]
pub struct FollowingRewrite {
    /// The argument list the real tool is started with.
    pub arguments: Vec<OsString>,
    /// The sentence printed on standard error when links were seen and the shadow did something other than the real
    /// tool's own link-following walk,
    /// or nothing when the command follows no link.
    pub notice: Option<String>,
}

/// What:
/// `fn lossy(arguments: &[OsString]) -> Vec<String>` copies the arguments as text for the flag readers.
/// Why:
/// The existing argument readers take `String`,
/// while the launch keeps the original bytes;
/// flags are ASCII,
/// so a lossy copy reads them without changing what is launched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lossy = (args: string[]): string[] => args.map((a) => a.toString());
/// ```
pub(crate) fn lossy(arguments: &[OsString]) -> Vec<String> {
    // What:     `Vec::new()` makes an empty growable list of owned texts.
    // Why:      The readers need a whole list and we build it one argument at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned: string[] = [];
    // ```
    let mut owned: Vec<String> = Vec::new();
    for argument in arguments {
        // What:     `.to_string_lossy().to_string()` makes an owned text copy, replacing invalid bytes with a marker.
        // Why:      Only flags and option names are read from this copy; path bytes are kept separately.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // owned.push(argument.toString());
        // ```
        owned.push(argument.to_string_lossy().to_string());
    }
    // What:     This tail returns the owned text list.
    // Why:      Every caller below reads flags and operands from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return owned;
    // ```
    return owned;
}

/// What:
/// `pub(crate) fn roots_or_current_directory(mut roots: Vec<OsString>) -> Vec<OsString>` adds `.` when no path word was
/// typed.
/// Why:
/// `grep`,
/// `find`,
/// `du` and `tree` search the working directory when no path word is given,
/// and the rewrite must walk that same folder to find links inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rootsOrCwd = (roots: string[]): string[] => roots.length === 0 ? ['.'] : roots;
/// ```
pub(crate) fn roots_or_current_directory(mut roots: Vec<OsString>) -> Vec<OsString> {
    if roots.is_empty() {
        // What:     `.` is the directory a tool walks when no path word is given.
        // Why:      The rewrite has to walk that same folder to find links inside it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // roots.push('.');
        // ```
        roots.push(OsString::from("."));
    }
    // What:     This tail returns the roots, with `.` when the caller named none.
    // Why:      The walk and the added paths are built from them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return roots;
    // ```
    return roots;
}

/// What:
/// `pub(crate) fn operands_as_os(words: &[String]) -> Vec<OsString>` turns parsed text operands into owned
/// operating-system texts.
/// Why:
/// The shared walk takes `OsString` roots just as the argument list holds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const operandsAsOs = (words: string[]): string[] => [...words];
/// ```
pub(crate) fn operands_as_os(words: &[String]) -> Vec<OsString> {
    // What:     `Vec::new()` starts the result list.
    // Why:      Each word becomes one owned operating-system text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owned: string[] = [];
    // ```
    let mut owned: Vec<OsString> = Vec::new();
    for word in words {
        // What:     `OsString::from(word)` makes an owned operating-system text from the parsed word.
        // Why:      This is the type the walk's root list takes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // owned.push(word);
        // ```
        owned.push(OsString::from(word));
    }
    // What:     This tail hands the owned roots back.
    // Why:      The caller either walks them or defaults to `.`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return owned;
    // ```
    return owned;
}

/// What:
/// `pub(crate) fn short_cluster_has_letter(token, wanted, value_letters) -> bool` answers whether a short-flag cluster
/// holds `wanted` before any value-taking letter.
/// Why:
/// A letter after a value-taking letter is part of that option's value and not a flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clusterHasLetter = (token: string, wanted: string, valueLetters: string): boolean => ...;
/// ```
pub(crate) fn short_cluster_has_letter(
    token: &str,
    wanted: char,
    value_letters: &str,
) -> bool {
    let letters: Vec<char> = token.chars().skip(1).collect();
    for letter in letters {
        if value_letters.contains(letter) {
            // What:     A value-taking letter ends the cluster's flag letters.
            // Why:      The rest of the word is that option's value, not an option.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            return false;
        }
        if letter == wanted {
            // What:     The wanted flag letter is found before any value letter.
            // Why:      This is the answer the caller asks for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return true;
            // ```
            return true;
        }
    }
    // What:     No value letter and no wanted letter means a false answer.
    // Why:      The caller then keeps the token unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
/// `pub(crate) fn short_cluster_uses_next_word(token, value_letters) -> bool` answers whether the last letter of a
/// short-flag cluster takes the next argument as its value.
/// Why:
/// That next argument is a pattern or path value and must be copied without being read as an option or search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clusterUsesNextWord = (token: string, valueLetters: string): boolean => { ... };
/// ```
pub(crate) fn short_cluster_uses_next_word(
    token: &str,
    value_letters: &str,
) -> bool {
    let letters: Vec<char> = token.chars().skip(1).collect();
    let mut position: usize = 0;
    while position < letters.len() {
        let letter: char = letters[position];
        if value_letters.contains(letter) {
            // What:     The value letter uses the next word only when nothing follows it in this token.
            // Why:      `-m5` carries its value in the word while `-m 5` uses the next word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return position + 1 === letters.length;
            // ```
            return position + 1 == letters.len();
        }
        position += 1;
    }
    // What:     A cluster with no value letter never uses the next word.
    // Why:      Every letter was a plain switch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
/// `pub(crate) fn rewrite_short_follow(token, follow_letter, replacement, value_letters) -> Option<OsString>`
/// rewrites one short-flag cluster,
/// replacing or removing the follow letter and keeping any glued value.
/// `None` answers a cluster that held only the follow letter,
/// which is dropped entirely.
/// Why:
/// A short flag can stand alone (`-R`),
/// in a cluster (`-Rn`) or before a glued value (`-m5`),
/// and all three spellings have to lose only the follow letter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteShortFollow(token: string, followLetter: string, replacement: string | undefined, valueLetters: string): string | undefined { ... }
/// ```
pub(crate) fn rewrite_short_follow(
    token: &str,
    follow_letter: char,
    replacement: Option<char>,
    value_letters: &str,
) -> Option<OsString> {
    // What:     `let mut result = String::from("-")` begins the rewritten cluster with its leading dash.
    // Why:      Every token reaching this function starts with `-`, and we rebuild the rest letter by letter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let result = '-';
    // ```
    let mut result: String = String::from("-");
    // What:     `let mut changed = false` records whether this token held the follow letter at all.
    // Why:      A token without the follow letter is returned unchanged, keeping its original bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let changed = false;
    // ```
    let mut changed: bool = false;
    // What:     `let mut replacement_written = false` keeps the replacement letter from being written twice.
    // Why:      `-Rr` and `-rR` both become one `-r`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let replacementWritten = false;
    // ```
    let mut replacement_written: bool = false;
    let chars: Vec<char> = token.chars().skip(1).collect();
    let mut index: usize = 0;
    while index < chars.len() {
        let letter: char = chars[index];
        if value_letters.contains(letter) {
            // What:     This letter takes a value, so the rest of the word belongs to the value and is copied as it is.
            // Why:      Rewriting a letter inside a pattern or a path would corrupt the argument.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // result += chars.slice(index).join('');
            // ```
            result.push(letter);
            let rest: String = chars[(index + 1)..].iter().collect();
            result.push_str(&rest);
            break;
        }
        if letter == follow_letter {
            // What:     The follow letter was found; it is replaced by the given letter or dropped.
            // Why:      Removing it turns a following walk into a non-following one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // changed = true;
            // ```
            changed = true;
            if let Some(given) = replacement
                && !replacement_written
                && !result.contains(given)
            {
                // What:         `result.push(given)` writes the non-following replacement letter into the cluster.
                // Why:          The rewritten flag must still ask for recursion where that is the replacement.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // result += given;
                // ```
                result.push(given);
                replacement_written = true;
            }
            index += 1;
            continue;
        }
        if let Some(given) = replacement
            && letter == given
            && changed
            && replacement_written
        {
            // What:     A second copy of the replacement letter is skipped once the follow letter supplied one.
            // Why:      `-Rr` must become `-r` rather than `-rr`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // index += 1; continue;
            // ```
            index += 1;
            continue;
        }
        // What:     Every other letter is copied into the result unchanged.
        // Why:      Only the follow letter changes, so every other option stays as the caller typed it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // result += letter;
        // ```
        result.push(letter);
        index += 1;
    }
    if !changed {
        // What:     This answer returns the original operating-system text when no follow letter was in the cluster.
        // Why:      A token that had no follow letter must keep its exact bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return token;
        // ```
        return Some(OsString::from(token));
    }
    if result == "-" {
        // What:     This answer drops a cluster that held only the follow flag.
        // Why:      Passing a lone `-` would ask the tool to read standard input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     This tail returns the rewritten cluster as operating-system text.
    // Why:      The caller puts it back in the argument list in place of the original token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return Some(OsString::from(result));
}

/// What:
/// `pub(crate) fn simple_operands(...)` reads the non-option words of a tool's command line,
/// skipping each option's value.
/// Why:
/// `du`,
/// `tree`,
/// `fd`,
/// `ag` and `ack` each name their search paths as ordinary words,
/// and a value that happens to look like a path must not be taken for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function simpleOperands(args: string[], shortValue: string, longValue: string[], patternShort: string, patternLong: string[], patternFirst: boolean): string[] { ... }
/// ```
pub(crate) fn simple_operands(
    arguments: &[String],
    short_value_letters: &str,
    long_value_flags: &[&str],
    pattern_from_short: &str,
    pattern_from_long: &[&str],
    pattern_is_first: bool,
) -> Vec<String> {
    // What:     `let mut positionals: Vec<String> = Vec::new()` collects the words that are neither flags nor values.
    // Why:      The search paths are the positionals after any pattern word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const positionals: string[] = [];
    // ```
    let mut positionals: Vec<String> = Vec::new();
    // What:     `let mut pattern_from_flag = false` records that a flag already supplied the pattern.
    // Why:      In that case the first positional is already a path and must not be removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let patternFromFlag = false;
    // ```
    let mut pattern_from_flag: bool = false;
    // What:     `let mut after_double_dash = false` records that `--` ended the options.
    // Why:      Every word after `--` is a positional even when it starts with a dash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let afterDoubleDash = false;
    // ```
    let mut after_double_dash: bool = false;
    // What:     `let mut index: usize = 0` walks the argument list with a manual index so a value can be skipped.
    // Why:      Each loop either reads one word or a flag and its value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0;
    // ```
    let mut index: usize = 0;
    while index < arguments.len() {
        let token: &str = arguments[index].as_str();
        index += 1;
        if after_double_dash {
            positionals.push(token.to_string());
            continue;
        }
        if token == "--" {
            after_double_dash = true;
            continue;
        }
        if token.starts_with("--") {
            // What:         `long_flag_name(token)` cuts the name before any `=` value.
            // Why:          A long flag with an inline value takes no next word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const name = token.split('=')[0];
            // ```
            let name: &str = long_flag_name(token);
            let has_inline_value: bool = token.contains('=');
            if pattern_from_long.contains(&name) {
                pattern_from_flag = true;
            }
            if long_value_flags.contains(&name) && !has_inline_value {
                index += 1;
            }
            continue;
        }
        if token.starts_with('-') && token.len() > 1 {
            // What:         `letters` is the word's short letters after the dash.
            // Why:          A value letter may end the cluster, with its value glued or in the next word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const letters = [...token].slice(1);
            // ```
            let letters: Vec<char> = token.chars().skip(1).collect();
            let mut position: usize = 0;
            while position < letters.len() {
                let letter: char = letters[position];
                if pattern_from_short.contains(letter) {
                    pattern_from_flag = true;
                }
                if short_value_letters.contains(letter) {
                    if position + 1 == letters.len() {
                        index += 1;
                    }
                    break;
                }
                position += 1;
            }
            continue;
        }
        positionals.push(token.to_string());
    }
    if pattern_is_first && !pattern_from_flag && !positionals.is_empty() {
        // What:     `positionals.remove(0)` drops the pattern word, which is not a search path.
        // Why:      The remaining positionals are the paths the walk starts from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // positionals.shift();
        // ```
        positionals.remove(0);
    }
    // What:     This tail returns the path operands the caller will walk.
    // Why:      The caller converts each text into the path the file system is asked about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return positionals;
    // ```
    return positionals;
}

/// What:
/// `pub(crate) fn non_following_notice(name, added, skipped) -> Option<String>` builds the line printed when links
/// were reached and the shadow replaced the real tool's link-following walk.
/// Why:
/// A person who asked for `-R`,
/// `-L` or `--follow` should learn that links whose targets the walked folders already hold were not followed,
/// which link paths were added,
/// and that a tree-shaped tool's output may differ.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nonFollowingNotice = (name: string, added: number, skipped: number): string | undefined => { ... };
/// ```
pub(crate) fn non_following_notice(
    name: &str,
    added: usize,
    skipped: usize,
) -> Option<String> {
    if added == 0 && skipped == 0 {
        // What:     No link was seen, so the command gave the same answer without a line.
        // Why:      A clean tree needs no explanation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    if ["find", "bfs", "du", "tree"].contains(&name) {
        // What:     These tools print a tree or a total whose shape changes under the rewrite, so the line says so.
        // Why:      A reader of `du -L` or `find -L` sees fewer or differently named entries and has to know why.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `search-shadow: \`${name}\` ... may differ ...`;
        // ```
        return Some(format!(
            "search-shadow: `{name}` was asked to follow links; the shadow ran it without following links inside the walked folders, added {added} link path(s) whose targets lie outside them, and left {skipped} link(s) unfollowed whose targets those folders already hold, so each file is read once and the walk ends instead of going round a link circle. The output's paths and totals may differ from the real tool's own link-following walk."
        ));
    }
    // What:     A searcher's matched lines stay the same while a duplicate link path or an outside path may be named
    // by a different spelling, so the line names the counts without claiming a changed total.
    // Why:      The line is honest about what the shadow did and what stayed the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `search-shadow: \`${name}\` ...`;
    // ```
    return Some(format!(
        "search-shadow: `{name}` was asked to follow links; the shadow ran it without following links inside the walked folders, added {added} link path(s) whose targets lie outside them, and left {skipped} link(s) unfollowed whose targets those folders already hold, so each file is read once and the walk ends instead of going round a link circle."
    ));
}

/// What:
/// `pub(crate) fn is_a_tool_this_module_knows(name) -> bool` lists the tools whose follow flags this module rewrites.
/// Why:
/// A name outside the list has no follow flag this module knows,
/// so the fast path answers at once without touching the file system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const known = (name: string): boolean => [...].includes(name);
/// ```
pub(crate) fn is_a_tool_this_module_knows(name: &str) -> bool {
    // What:     This list names every shadowed tool that can follow links with a flag this module rewrites.
    // Why:      A name that is not here returns immediately, which is the cost the README promises for searches
    //           that follow no link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ['rg', 'grep', ...].includes(name);
    // ```
    return [
        "rg", "grep", "egrep", "fgrep", "ugrep", "ug", "ag", "ack", "fd", "fdfind", "find", "bfs",
        "du", "tree",
    ]
    .contains(&name);
}

/// What:
/// `pub fn rewrite_following_walk(name, arguments, working_directory) -> Option<FollowingRewrite>` is the one entry
/// the shim calls before launching the real tool.
/// `None` answers a run that follows no link;
/// that answer comes from the flags alone and touches no directory.
/// Why:
/// Most searches follow no link and must keep their two-millisecond start,
/// while a walk that follows links must end,
/// read each file once and still search a file only a link reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rewriteFollowingWalk(name, args, cwd): FollowingRewrite | undefined {
///   if (!knownTool(name)) return undefined;
///   switch (name) { ... }
/// }
/// ```
pub fn rewrite_following_walk(
    name: &str,
    arguments: &[OsString],
    working_directory: &Path,
) -> Option<FollowingRewrite> {
    return rewrite_following_walk_with_configuration(name, arguments, working_directory, false);
}

/// What:
/// `pub fn rewrite_following_walk_with_configuration(name, arguments, working_directory, configuration_follows) -> Option<FollowingRewrite>`
/// is the same entry with whether ripgrep's configuration file turned link following on.
/// Why:
/// A `--follow` line in `RIPGREP_CONFIG_PATH` makes a ripgrep run follow links even when its command line does not
/// name the flag,
/// and the rewrite has to stop that walk too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function rewriteFollowingWalkWithConfiguration(name, args, cwd, configurationFollows): FollowingRewrite | undefined { ... }
/// ```
pub fn rewrite_following_walk_with_configuration(
    name: &str,
    arguments: &[OsString],
    working_directory: &Path,
    configuration_follows: bool,
) -> Option<FollowingRewrite> {
    if !is_a_tool_this_module_knows(name) {
        return None;
    }
    return match name {
        "grep" | "egrep" | "fgrep" | "ugrep" | "ug" | "ag" | "ack" => {
            grep_like_writer::rewrite_grep_like(name, arguments, working_directory)
        }
        "rg" => rg_writer::rewrite_rg(arguments, working_directory, configuration_follows),
        "fd" | "fdfind" => fd_writer::rewrite_fd(name, arguments, working_directory),
        "find" | "bfs" => find_writer::rewrite_find(name, arguments, working_directory),
        "du" => du_writer::rewrite_du(arguments, working_directory),
        "tree" => tree_writer::rewrite_tree(arguments, working_directory),
        _ => None,
    };
}

/// The unit tests of the rewrite.
#[cfg(test)]
#[path = "follow_links_tests.rs"]
mod tests;
