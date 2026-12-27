//! What:
//! Reads one call's argument words with Podman's own grammar and says whether they name an option that moves or
//! changes storage or names a remote Podman.
//! Why:
//! `-c` and `-r` are Podman's remote and connection options only before its command word;
//! after the command they can belong to the command itself or to the container's own command,
//! and `podman run IMAGE sh -c '...'` must still be remembered.
//! Long storage options may stand after the command too,
//! up to the image of `run` or `create` or until the end of the options;
//! a word of the container's own command says nothing.
//! A call this reader cannot read is answered as moving storage,
//! so in doubt nothing is remembered.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function argumentsMoveStorage(words: string[]): boolean
//! ```

/// Import the option table and the two arities it reads.
use crate::options::{
    CommandFamily,
    OptionArity,
    OptionSpec,
    command_option,
    global_option,
};

/// The long options that move or change storage or choose a remote Podman.
const STORAGE_OPTIONS: [&str; 13] = [
    "--root",
    "--runroot",
    "--imagestore",
    "--volumepath",
    "--storage-driver",
    "--storage-opt",
    "--tmpdir",
    "--transient-store",
    "--module",
    "--remote",
    "--url",
    "--connection",
    "--identity",
];

/// The first words of Podman commands that take a second command word.
const NESTED_COMMANDS: [&str; 13] = [
    "image",
    "container",
    "volume",
    "pod",
    "kube",
    "network",
    "secret",
    "artifact",
    "manifest",
    "buildx",
    "builder",
    "compose",
    "system",
];

/// What:
/// `fn long_option_name(word: &str) -> &str` is a long option's name without its `=value`.
/// Why:
/// Podman accepts `--root=/other` and `--root /other` as the same option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const longOptionName = (word: string): string => { const at = word.indexOf('='); return at < 0 ? word : word.slice(0, at); };
/// ```
fn long_option_name(word: &str) -> &str {
    return match word.find('=') {
        Some(at) => &word[..at],
        None => word,
    };
}

/// What:
/// `fn is_storage_long(name: &str) -> bool` says whether a long option's name moves storage or names a remote.
/// Why:
/// One list names every such long option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isStorageLong = (name: string): boolean => STORAGE_OPTIONS.includes(name);
/// ```
fn is_storage_long(name: &str) -> bool {
    return STORAGE_OPTIONS.iter().any(|option| return *option == name);
}

/// What:
/// `fn short_cluster_moves(word: &str) -> bool` says whether a short option word carries `-r` or `-c`.
/// Why:
/// Before the command word those are Podman's remote and connection options;
/// after it they are the command's own options or the container's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortClusterMoves(word: string): boolean { if (!word.startsWith('-') || word.startsWith('--')) return false; return /[rc]/.test(word.slice(1)); }
/// ```
fn short_cluster_moves(word: &str) -> bool {
    if !word.starts_with('-') || word.starts_with("--") || word == "-" {
        return false;
    }
    for character in word.chars().skip(1) {
        if character == 'r' || character == 'c' {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn skip_global_options(words: &[&str], start: usize, short_moves_storage: bool) -> Option<usize>` walks
/// global options from `start` and answers the position of the first word that is not one.
/// Why:
/// A command word is the first word left after options and their values;
/// `None` means a storage option was seen or the words cannot be read,
/// and either way nothing may be remembered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipGlobalOptions(words: string[], start: number, shortMovesStorage: boolean): number | undefined { /* walk options, skip values, undefined on storage or unknown */ }
/// ```
fn skip_global_options(
    words: &[&str],
    start: usize,
    short_moves_storage: bool,
) -> Option<usize> {
    let mut index: usize = start;
    while index < words.len() {
        let word: &str = words[index];
        if word == "--" {
            return None;
        }
        if !word.starts_with('-') || word == "-" {
            return Some(index);
        }
        if word.starts_with("--") {
            let equals: Option<usize> = word.find('=');
            let name: &str = long_option_name(word);
            if is_storage_long(name) {
                return None;
            }
            let spec: OptionSpec = global_option(name)?;
            if spec.canonical == "--help" || spec.canonical == "--version" {
                return None;
            }
            if spec.arity == OptionArity::Value && equals.is_none() {
                if index + 1 >= words.len() {
                    return None;
                }
                index += 2;
            } else {
                index += 1;
            }
            continue;
        }
        if short_moves_storage && short_cluster_moves(word) {
            return None;
        }
        let bytes: &[u8] = word.as_bytes();
        let mut position: usize = 1;
        let mut next: usize = index + 1;
        while position < bytes.len() {
            if !bytes[position].is_ascii() {
                return None;
            }
            let spelling: String = format!("-{}", char::from(bytes[position]));
            let spec: OptionSpec = global_option(&spelling)?;
            if spec.canonical == "--help" || spec.canonical == "--version" {
                return None;
            }
            if spec.arity == OptionArity::None || spec.arity == OptionArity::OptionalValue {
                if spec.arity == OptionArity::OptionalValue {
                    position = bytes.len();
                } else {
                    position += 1;
                }
                continue;
            }
            if position + 1 < bytes.len() {
                position = bytes.len();
            } else {
                if next >= words.len() {
                    return None;
                }
                next += 1;
                position = bytes.len();
            }
        }
        index = next;
    }
    return None;
}

/// What:
/// `fn command_family(first: &str, second: Option<&str>) -> Option<CommandFamily>` names the commands whose options
/// this crate's table reads.
/// Why:
/// `run` and `create` end their options at the image word,
/// while the other commands have no container command after a positional word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandFamily(first: string, second?: string): CommandFamily | undefined { /* run, create, build aliases */ }
/// ```
fn command_family(
    first: &str,
    second: Option<&str>,
) -> Option<CommandFamily> {
    return match (first, second) {
        ("run", _) | ("container", Some("run")) => Some(CommandFamily::Run),
        ("create", _) | ("container", Some("create")) => Some(CommandFamily::Create),
        ("build", _)
        | ("image", Some("build"))
        | ("buildx", Some("build"))
        | ("builder", Some("build")) => Some(CommandFamily::Build),
        _ => None,
    };
}

/// What:
/// `fn scan_run_like_options(words: &[&str], start: usize, family: CommandFamily) -> bool` walks the options of
/// `run` or `create` up to the image and says whether one moves storage or names a remote.
/// Why:
/// The image ends Podman's options,
/// so a `--root` or `-c` after it belongs to the container's own command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanRunLikeOptions(words: string[], start: number, family: CommandFamily): boolean { /* walk options to image or --, skipping their values */ }
/// ```
fn scan_run_like_options(
    words: &[&str],
    start: usize,
    family: CommandFamily,
) -> bool {
    let mut index: usize = start;
    while index < words.len() {
        let word: &str = words[index];
        if word == "--" {
            return false;
        }
        if !word.starts_with('-') || word == "-" {
            return false;
        }
        if word.starts_with("--") {
            let equals: Option<usize> = word.find('=');
            let name: &str = long_option_name(word);
            if is_storage_long(name) {
                return true;
            }
            let Some(spec) = command_option(family, name) else {
                return true;
            };
            if spec.arity == OptionArity::Value && equals.is_none() {
                if index + 1 >= words.len() {
                    return true;
                }
                index += 2;
            } else {
                index += 1;
            }
            continue;
        }
        let bytes: &[u8] = word.as_bytes();
        let mut position: usize = 1;
        let mut next: usize = index + 1;
        while position < bytes.len() {
            if !bytes[position].is_ascii() {
                return true;
            }
            let spelling: String = format!("-{}", char::from(bytes[position]));
            let Some(spec) = command_option(family, &spelling) else {
                return true;
            };
            if spec.arity == OptionArity::None {
                position += 1;
                continue;
            }
            if spec.arity == OptionArity::OptionalValue {
                position = bytes.len();
                continue;
            }
            if position + 1 < bytes.len() {
                position = bytes.len();
            } else {
                if next >= words.len() {
                    return true;
                }
                next += 1;
                position = bytes.len();
            }
        }
        index = next;
    }
    return false;
}

/// What:
/// `fn scan_other_options(words: &[&str], start: usize) -> bool` says whether any long storage option stands after
/// the command words before a literal `--`.
/// Why:
/// Commands other than `run` and `create` have no container command after their positional words,
/// so their options last to the end of the options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanOtherOptions(words: string[], start: number): boolean { for (const word of words.slice(start)) { if (word === '--') return false; if (word.startsWith('--') && isStorageLong(longOptionName(word))) return true; } return false; }
/// ```
fn scan_other_options(
    words: &[&str],
    start: usize,
) -> bool {
    for word in words.iter().skip(start) {
        if *word == "--" {
            break;
        }
        if word.starts_with("--") && is_storage_long(long_option_name(word)) {
            return true;
        }
    }
    return false;
}

/// What:
/// `pub fn arguments_move_storage(words: &[&str]) -> bool` says whether one call's words move or change storage
/// or name a remote Podman.
/// Why:
/// Only a call whose words move no storage may remember its checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function argumentsMoveStorage(words: string[]): boolean {
///   const first = skipGlobalOptions(words, 0, true); if (first === undefined) return true;
///   const firstWord = words[first]; let after = first + 1; let second: string | undefined;
///   if (NESTED_COMMANDS.includes(firstWord)) { const at = skipGlobalOptions(words, first + 1, false); if (at === undefined) return true; second = words[at]; after = at + 1; }
///   const family = commandFamily(firstWord, second);
///   if (family === CommandFamily.Run || family === CommandFamily.Create) return scanRunLikeOptions(words, after, family);
///   return scanOtherOptions(words, after);
/// }
/// ```
pub fn arguments_move_storage(words: &[&str]) -> bool {
    let Some(first_index) = skip_global_options(words, 0, true) else {
        return true;
    };
    let first: &str = words[first_index];
    let mut after: usize = first_index + 1;
    let mut second: Option<&str> = None;
    if NESTED_COMMANDS.contains(&first) {
        let Some(second_index) = skip_global_options(words, first_index + 1, false) else {
            return true;
        };
        second = words.get(second_index).copied();
        after = second_index + 1;
    }
    if let Some(family) = command_family(first, second) {
        return match family {
            CommandFamily::Run | CommandFamily::Create => {
                scan_run_like_options(words, after, family)
            }
            CommandFamily::Build => scan_other_options(words, after),
        };
    }
    return scan_other_options(words, after);
}

/// The tests of reading the option words.
#[cfg(test)]
#[path = "arguments_that_move_storage_tests.rs"]
mod arguments_that_move_storage_tests;
