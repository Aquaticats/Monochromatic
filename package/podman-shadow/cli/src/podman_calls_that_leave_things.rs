//! What:
//! Which calls of `podman` can leave a container,
//! an image,
//! a volume or another persistent object behind.
//! Why:
//! Only such a call remembers its checkout;
//! `podman --version`,
//! `podman ps` and the like must not create a record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function leavesSomethingBehind(words: string[]): boolean
//! ```

/// Import the option table so global options and their values are skipped.
use crate::options::{
    OptionArity,
    OptionSpec,
    global_option,
};

/// What:
/// `fn skip_global_options(words: &[&str], start: usize) -> Option<usize>` walks the global options from `start`
/// and answers the position of the first word that is not one.
/// Why:
/// The command word follows the global options,
/// and an option that takes a value must not be mistaken for it.
/// `None` means the words cannot be read,
/// so nothing is remembered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipGlobalOptions(words: string[], start: number): number | undefined
/// ```
fn skip_global_options(
    words: &[&str],
    start: usize,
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
            let name: &str = match equals {
                Some(at) => &word[..at],
                None => word,
            };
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
                position += 1;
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
/// `fn asks_for_help(words: &[&str]) -> bool` says whether a literal `--help` stands before any literal `--`.
/// Why:
/// A help call starts nothing and leaves nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asksForHelp = (words: string[]): boolean => { const end = words.indexOf('--'); return words.slice(0, end < 0 ? undefined : end).includes('--help'); };
/// ```
fn asks_for_help(words: &[&str]) -> bool {
    for word in words {
        if *word == "--" {
            break;
        }
        if *word == "--help" {
            return true;
        }
    }
    return false;
}

/// What:
/// `fn pair_leaves_things_behind(first: &str, second: Option<&str>) -> bool` judges the command words of
/// one call.
/// Why:
/// Podman has aliases and nested forms,
/// and each one that makes or changes persistent local objects is listed here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pairLeavesThingsBehind(first: string, second?: string): boolean
/// ```
fn pair_leaves_things_behind(
    first: &str,
    second: Option<&str>,
) -> bool {
    return matches!(
        (first, second),
        (
            "run"
                | "create"
                | "build"
                | "pull"
                | "load"
                | "import"
                | "commit"
                | "cp"
                | "rename"
                | "tag"
                | "untag"
                | "start"
                | "restart"
                | "init"
                | "update"
                | "pause"
                | "unpause"
                | "stop"
                | "kill",
            _,
        ) | ("buildx" | "builder", Some("build"))
            | (
                "image",
                Some("build" | "pull" | "load" | "import" | "tag" | "untag")
            )
            | (
                "container",
                Some(
                    "run"
                        | "create"
                        | "clone"
                        | "commit"
                        | "cp"
                        | "init"
                        | "rename"
                        | "restart"
                        | "restore"
                        | "runlabel"
                        | "start"
                        | "update"
                        | "checkpoint",
                ),
            )
            | (
                "volume",
                Some("create" | "import" | "rename" | "reload" | "clone")
            )
            | (
                "pod",
                Some("create" | "clone" | "start" | "restart" | "pause" | "unpause")
            )
            | ("kube", Some("play"))
            | (
                "compose",
                Some(
                    "up" | "create"
                        | "build"
                        | "pull"
                        | "run"
                        | "start"
                        | "restart"
                        | "stop"
                        | "kill"
                        | "rm"
                        | "down"
                        | "pause"
                        | "unpause",
                ),
            )
            | (
                "network",
                Some("create" | "update" | "connect" | "disconnect" | "reload")
            )
            | ("secret", Some("create"))
            | ("artifact", Some("add" | "pull"))
            | ("manifest", Some("create" | "add" | "annotate" | "remove"))
    );
}

/// What:
/// `pub fn leaves_something_behind(words: &[&str]) -> bool` says whether one call of `podman` can leave a
/// persistent local object behind.
/// Why:
/// Remembering runs only for such a call,
/// so ordinary commands add no work to the shadow's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leavesSomethingBehind(words: string[]): boolean {
///   if (words.includes('--help')) return false;
///   const first = skipGlobal(words, 0);
///   if (first === undefined) return false;
///   const nested = ['image', 'container', 'volume', 'pod', 'kube', 'network', 'secret', 'artifact', 'manifest', 'buildx', 'builder', 'compose'].includes(words[first]);
///   const secondIndex = nested ? skipGlobal(words, first + 1) : undefined;
///   return pairLeavesThingsBehind(words[first], secondIndex === undefined ? undefined : words[secondIndex]);
/// }
/// ```
pub fn leaves_something_behind(words: &[&str]) -> bool {
    if asks_for_help(words) {
        return false;
    }
    let Some(first_index) = skip_global_options(words, 0) else {
        return false;
    };
    let Some(first) = words.get(first_index) else {
        return false;
    };
    let nested: bool = matches!(
        *first,
        "image"
            | "container"
            | "volume"
            | "pod"
            | "kube"
            | "network"
            | "secret"
            | "artifact"
            | "manifest"
            | "buildx"
            | "builder"
            | "compose"
    );
    let mut second: Option<&str> = None;
    if nested && let Some(second_index) = skip_global_options(words, first_index + 1) {
        second = words.get(second_index).copied();
    }
    return pair_leaves_things_behind(first, second);
}

/// The tests of the command classification.
#[cfg(test)]
#[path = "podman_calls_that_leave_things_tests.rs"]
mod podman_calls_that_leave_things_tests;
