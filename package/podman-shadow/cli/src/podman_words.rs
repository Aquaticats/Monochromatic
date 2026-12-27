//! What:
//! Reads the words of one `podman` call with Podman's own grammar:
//! the global options before the command take values,
//! and the command words name one of `build`,
//! `buildx build`,
//! `image build`,
//! `run`,
//! `create`,
//! `system migrate` or `system reset`.
//! Why:
//! Which quirk may change this call depends on the command it names;
//! reading an option's value as a command word would change another program's arguments.
//! A call this reader cannot read is left alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type CommandKind = 'build' | 'run' | 'create' | 'system migrate' | 'system reset' | 'other';
//! export function readCommand(words: string[]): ScannedCommand | undefined
//! ```

/// Import the option table and the spelling lookup,
/// so one rule says what takes a value.
use crate::options::{
    OptionArity,
    OptionSpec,
    global_option,
};

/// The command a Podman call names,
/// as far as this shadow acts on it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandKind {
    /// `podman build`,
    /// `podman image build` or `podman buildx build`.
    Build,
    /// `podman run` or `podman container run`.
    Run,
    /// `podman create` or `podman container create`.
    Create,
    /// `podman system migrate`.
    SystemMigrate,
    /// `podman system reset`.
    SystemReset,
    /// A command none of the quirks acts on.
    Other,
}

/// What reading the words before and including the command answered.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScannedCommand {
    /// The command the words name.
    pub kind: CommandKind,
    /// The positions of the command's own words (`build`,
    /// or `image` and `build`).
    pub command_word_indices: Vec<usize>,
    /// The position of the first word after the command words,
    /// where its options begin.
    pub options_start: usize,
    /// Whether a global `--runtime` stood before or between the command words.
    pub saw_runtime_before_command: bool,
}

/// Whether the spelling is one of the global options that prints and exits.
fn is_help_or_version(spec: OptionSpec) -> bool {
    return spec.canonical == "--help" || spec.canonical == "--version";
}

/// What:
/// `fn skip_global(words: &[&str], start: usize, saw_runtime: &mut bool) -> Option<usize>` walks the global
/// options from `start` and answers the position of the first word that is not one,
/// or `None` when the list ends,
/// an option takes a word that is not there,
/// a help or version option appears,
/// or an option is unknown.
/// Why:
/// A command word is the first word left after the options that take values have taken theirs;
/// an unreadable call must change nothing,
/// so every surprise answers `None`.
fn skip_global(
    words: &[&str],
    start: usize,
    saw_runtime: &mut bool,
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
            if is_help_or_version(spec) {
                return None;
            }
            if spec.canonical == "--runtime" {
                *saw_runtime = true;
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
            if is_help_or_version(spec) {
                return None;
            }
            if spec.canonical == "--runtime" {
                *saw_runtime = true;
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
/// `fn command_kind_of(first: &str, second: Option<&str>) -> CommandKind` turns the command words into the kind
/// this shadow acts on.
/// Why:
/// The nested forms `image build`,
/// `buildx build`,
/// `container run` and `system migrate` are one command each
/// to the person who typed them.
fn command_kind_of(
    first: &str,
    second: Option<&str>,
) -> CommandKind {
    return match (first, second) {
        ("build", None) => CommandKind::Build,
        ("run", None) => CommandKind::Run,
        ("create", None) => CommandKind::Create,
        ("image", Some("build")) | ("buildx", Some("build")) | ("builder", Some("build")) => {
            CommandKind::Build
        }
        ("container", Some("run")) => CommandKind::Run,
        ("container", Some("create")) => CommandKind::Create,
        ("system", Some("migrate")) => CommandKind::SystemMigrate,
        ("system", Some("reset")) => CommandKind::SystemReset,
        _ => CommandKind::Other,
    };
}

/// What:
/// `pub fn read_command(words: &[&str]) -> Option<ScannedCommand>` reads one call's words after `podman`.
/// Why:
/// `None` means this shadow cannot tell what the call names,
/// so it changes no argument.
pub fn read_command(words: &[&str]) -> Option<ScannedCommand> {
    let mut saw_runtime: bool = false;
    let first_index: usize = skip_global(words, 0, &mut saw_runtime)?;
    let first: &str = *words.get(first_index)?;
    let mut command_word_indices: Vec<usize> = vec![first_index];
    let mut second: Option<&str> = None;
    let nested: bool = matches!(
        first,
        "image" | "buildx" | "builder" | "container" | "system"
    );
    if nested
        && let Some(second_index) = skip_global(words, first_index + 1, &mut saw_runtime)
        && let Some(word) = words.get(second_index)
    {
        command_word_indices.push(second_index);
        second = Some(word);
    }
    let options_start: usize = match command_word_indices.last() {
        Some(last) => last + 1,
        None => first_index + 1,
    };
    return Some(ScannedCommand {
        kind: command_kind_of(first, second),
        command_word_indices,
        options_start,
        saw_runtime_before_command: saw_runtime,
    });
}
