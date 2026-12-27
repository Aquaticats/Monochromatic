//! What:
//! Decides from the words of a Podman call which paths of Podman 6.2.1 touch its pause process,
//! its `pause.pid`,
//! or print help and the version before rootless setup.
//! Why:
//! Podman's C shortcut (`can_use_shortcut` in `pkg/rootless/rootless_linux.c`) runs before main for most calls,
//! while the Go side skips rootless setup for commands carrying `ParentNSRequired`;
//! both kinds of call have to be told apart to leave the pause note alone.

/// Import the option table,
/// its arities and the command family of `run` and `create`.
use crate::options::{
    CommandFamily,
    OptionArity,
    OptionSpec,
    global_option,
};
/// Import the `run`,
/// `create` and `build` option scans that find a help or version request.
use crate::podman_option_scans::{
    scan_build,
    scan_run_like,
};
/// Import the command reader and its command kinds.
use crate::podman_words::{
    CommandKind,
    ScannedCommand,
    read_command,
};

/// What:
/// `fn is_help_or_version(spec: OptionSpec) -> bool` says whether one global option prints help or the version.
/// Why:
/// The two options exit before rootless setup and are the calls that only touch the pause note through Podman's C
/// shortcut.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHelpOrVersion = (spec: OptionSpec): boolean =>
///   spec.canonical === '--help' || spec.canonical === '--version'
/// ```
fn is_help_or_version(spec: OptionSpec) -> bool {
    return spec.canonical == "--help" || spec.canonical == "--version";
}

/// What:
/// `fn global_options_ask_for_help_or_version(words: &[&str]) -> bool` says whether the global options before a command
/// include `--help`,
/// `-h`,
/// `--version` or `-v`.
/// Why:
/// Podman's command line library answers these and exits before it sets up rootless mode;
/// only Podman's C shortcut can touch the pause note for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const globalAsk = (words: string[]): boolean => { /* walk global options */ }
/// ```
fn global_options_ask_for_help_or_version(words: &[&str]) -> bool {
    let mut index: usize = 0;
    while index < words.len() {
        let word: &str = words[index];
        if word == "--" || !word.starts_with('-') || word == "-" {
            return false;
        }
        if word.starts_with("--") {
            let equals: Option<usize> = word.find('=');
            let name: &str = match equals {
                Some(at) => &word[..at],
                None => word,
            };
            let Some(spec) = global_option(name) else {
                return false;
            };
            if is_help_or_version(spec) {
                return true;
            }
            if spec.arity == OptionArity::Value && equals.is_none() {
                if index + 1 >= words.len() {
                    return false;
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
                return false;
            }
            let spelling: String = format!("-{}", char::from(bytes[position]));
            let Some(spec) = global_option(&spelling) else {
                return false;
            };
            if is_help_or_version(spec) {
                return true;
            }
            if spec.arity == OptionArity::None || spec.arity == OptionArity::OptionalValue {
                position += 1;
                continue;
            }
            if position + 1 < bytes.len() {
                position = bytes.len();
            } else {
                if next >= words.len() {
                    return false;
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
/// `pub(super) fn call_asks_for_help_or_version(words: &[&str]) -> bool` says whether the call asks Podman to print
/// help or its version before any rootless setup.
/// Why:
/// These calls go on from a foreign namespace with `XDG_RUNTIME_DIR` removed;
/// reading the option table keeps an option value from being mistaken for a help flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asksHelpOrVersion = (words: string[]): boolean => { /* global and command option scans */ }
/// ```
pub(super) fn call_asks_for_help_or_version(words: &[&str]) -> bool {
    if global_options_ask_for_help_or_version(words) {
        return true;
    }
    let Some(found) = read_command(words) else {
        return false;
    };
    return match found.kind {
        CommandKind::Build => {
            scan_build(words, found.options_start).is_some_and(|scan| return scan.saw_help)
        }
        CommandKind::Run => scan_run_like(words, found.options_start, CommandFamily::Run)
            .is_some_and(|scan| return scan.saw_help),
        CommandKind::Create => scan_run_like(words, found.options_start, CommandFamily::Create)
            .is_some_and(|scan| return scan.saw_help),
        CommandKind::Other => matches!(words.get(found.command_word_indices[0]), Some(&"help")),
        CommandKind::SystemMigrate | CommandKind::SystemReset => false,
    };
}

/// What:
/// `pub(super) fn can_use_shortcut(words: &[&str]) -> bool` copies Podman 6.2.1's `can_use_shortcut` for the words
/// after `podman`.
/// Why:
/// That C function decides whether Podman's constructor opens `pause.pid` before main;
/// reproducing its command list tells the shadow which calls the shortcut touches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const canUseShortcut = (words: string[]): boolean => { /* excluded command words */ }
/// ```
pub(super) fn can_use_shortcut(words: &[&str]) -> bool {
    for (index, word) in words.iter().enumerate() {
        if word.starts_with('-') {
            continue;
        }
        if matches!(
            *word,
            "mount" | "machine" | "version" | "context" | "search" | "compose"
        ) {
            return false;
        }
        if matches!(*word, "container" | "image")
            && let Some(next) = words.get(index + 1)
            && matches!(*next, "mount" | "scp")
        {
            return false;
        }
    }
    return true;
}

/// What:
/// `pub(super) fn call_needs_a_pause_process(words: &[&str]) -> bool` says whether the words after `podman` name a
/// call that Podman sends through its rootless setup.
/// Why:
/// `mount`,
/// `machine`,
/// `version`,
/// `context`,
/// `compose`,
/// `container` and `image` mount or scp,
/// and `volume mount` need no pause process
/// (the `ParentNSRequired` annotations of Podman 6.2.1,
/// and commands without a setup of their own).
/// `search` is left out by `can_use_shortcut` and has no such annotation,
/// so it does need one.
/// a call the shadow cannot read answers false so the real program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const needsPause = (words: string[]): boolean => { /* command checks */ }
/// ```
pub(super) fn call_needs_a_pause_process(words: &[&str]) -> bool {
    let Some(found) = read_command(words) else {
        return false;
    };
    if matches!(
        found.kind,
        CommandKind::SystemMigrate | CommandKind::SystemReset
    ) {
        return true;
    }
    return command_path_needs_a_pause_process(words, &found);
}

/// What:
/// `fn command_path_needs_a_pause_process(words: &[&str], found: &ScannedCommand) -> bool` checks the command words
/// of a call the scanner only calls `other`.
/// Why:
/// Only these commands pass Podman without a pause process;
/// every other command the scanner can read needs one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const otherNeedsPause = (words: string[], found: ScannedCommand): boolean => {
///   const first = words[found.command_word_indices[0]];
///   if (NO_PAUSE_COMMANDS.has(first)) return false;
///   ...
/// }
/// ```
fn command_path_needs_a_pause_process(
    words: &[&str],
    found: &ScannedCommand,
) -> bool {
    let first_index: usize = found.command_word_indices[0];
    let first: &str = words[first_index];
    if matches!(
        first,
        "mount" | "machine" | "version" | "context" | "compose" | "help" | "completion"
    ) {
        return false;
    }
    if let Some(second_index) = found.command_word_indices.get(1) {
        let second: &str = words[*second_index];
        if matches!(first, "container" | "image") && matches!(second, "mount" | "scp") {
            return false;
        }
    }
    if first == "volume"
        && let Some(second) = words.get(first_index + 1)
        && *second == "mount"
    {
        return false;
    }
    return true;
}
