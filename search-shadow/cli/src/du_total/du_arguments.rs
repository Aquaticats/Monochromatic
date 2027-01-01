//! What:
//! Reads a `du` argument list just far enough to answer a summarized total:
//! the `-s` / `--summarize` request,
//! the size presentation (`-h` / `--si` / `-k` / `-m` / `-B` / `--block-size`),
//! whether `-x` / `--one-file-system` was asked for,
//! and the folder operands.
//! Any other option answers nothing,
//! so the real tool runs unchanged.
//! Why:
//! The shortcut must never answer a command whose output shape it cannot reproduce;
//! the project prefers letting a useful command walk to refusing it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // du-arguments.ts
//! export function parseDuArguments(args: Buffer[], defaultBlockSize: number): DuOptions | undefined { ... }
//! ```

/// Imports the owned operating-system text type,
/// because an operand's path may hold bytes that are not valid UTF-8.
use std::ffi::OsString;

/// Imports the size presentation enum this parser records.
use crate::du_total::size_text::OutputMode;

/// Re-exports the block-size expression reader so the parser and its tests reach it through this module.
pub(crate) use crate::du_total::block_size::parse_block_size;

/// What:
/// `pub(crate) struct DuOptions` holds the part of a `du` command line this shortcut understands.
/// Why:
/// The caller needs the operands and how to print their totals,
/// and nothing else from the command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DuOptions = { output: OutputMode; oneFileSystem: boolean; operands: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DuOptions {
    /// How each total is printed:
    /// human-scaled or a count of blocks.
    pub output: OutputMode,
    /// Whether `-x` / `--one-file-system` asked the walk to stay on each operand's own file system.
    pub one_file_system: bool,
    /// The folder operands,
    /// as the caller spelled them.
    pub operands: Vec<OsString>,
}

/// What:
/// `pub(crate) fn parse_du_arguments(arguments, default_block_size) -> Option<DuOptions>` answers the understood
/// options,
/// or `None` when the command is not a summarized total or holds any option this shortcut does not reproduce.
/// Why:
/// One parser decision keeps every unsupported `du` on the real tool's own walk and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseDuArguments(args: Buffer[], defaultBlockSize: number): DuOptions | undefined { ... }
/// ```
pub(crate) fn parse_du_arguments(
    arguments: &[OsString],
    default_block_size: u64,
) -> Option<DuOptions> {
    let mut summarize: bool = false;
    let mut output: OutputMode = OutputMode::Blocks {
        bytes_per_block: default_block_size,
    };
    let mut one_file_system: bool = false;
    let mut operands: Vec<OsString> = Vec::new();
    let mut after_double_dash: bool = false;
    let mut index: usize = 0;

    while index < arguments.len() {
        let original: &OsString = &arguments[index];
        // What:     A lossy text copy lets the option parser read flag letters while the operand list keeps the
        //           original bytes.
        // Why:      Flags are ASCII, so a path with invalid UTF-8 as an operand still passes through untouched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = original.toString();
        // ```
        let text: String = original.to_string_lossy().to_string();
        index += 1;

        if after_double_dash {
            operands.push(original.clone());
            continue;
        }
        if text == "--" {
            after_double_dash = true;
            continue;
        }
        if text.starts_with("--") {
            let split: Option<(&str, &str)> = text.split_once('=');
            let name: &str = match split {
                Some((before, _)) => before,
                None => text.as_str(),
            };
            if name == "--summarize" && split.is_none() {
                summarize = true;
                continue;
            }
            if name == "--human-readable" && split.is_none() {
                output = OutputMode::Human {
                    base: 1024,
                };
                continue;
            }
            if name == "--si" && split.is_none() {
                output = OutputMode::Human {
                    base: 1000,
                };
                continue;
            }
            if name == "--one-file-system" && split.is_none() {
                one_file_system = true;
                continue;
            }
            if name == "--no-dereference" && split.is_none() {
                continue;
            }
            if name == "--block-size" {
                let value_text: String = match split {
                    Some((_, after)) if !after.is_empty() => after.to_string(),
                    _ if split.is_none() && index < arguments.len() => {
                        let next: String = arguments[index].to_string_lossy().to_string();
                        index += 1;
                        next
                    }
                    _ => return None,
                };
                let size: u64 = parse_block_size(&value_text)?;
                output = OutputMode::Blocks {
                    bytes_per_block: size,
                };
                continue;
            }
            return None;
        }
        if text.starts_with('-') && text.len() > 1 {
            let letters: Vec<char> = text.chars().skip(1).collect();
            let mut letter_index: usize = 0;
            while letter_index < letters.len() {
                let letter: char = letters[letter_index];
                letter_index += 1;
                if letter == 's' {
                    summarize = true;
                    continue;
                }
                if letter == 'h' {
                    output = OutputMode::Human {
                        base: 1024,
                    };
                    continue;
                }
                if letter == 'k' {
                    output = OutputMode::Blocks {
                        bytes_per_block: 1024,
                    };
                    continue;
                }
                if letter == 'm' {
                    output = OutputMode::Blocks {
                        bytes_per_block: 1_048_576,
                    };
                    continue;
                }
                if letter == 'x' {
                    one_file_system = true;
                    continue;
                }
                if letter == 'P' {
                    continue;
                }
                if letter == 'B' {
                    let remaining: String = letters[letter_index..].iter().collect();
                    let value_text: String = if !remaining.is_empty() {
                        remaining
                    } else if index < arguments.len() {
                        let next: String = arguments[index].to_string_lossy().to_string();
                        index += 1;
                        next
                    } else {
                        return None;
                    };
                    let size: u64 = parse_block_size(&value_text)?;
                    output = OutputMode::Blocks {
                        bytes_per_block: size,
                    };
                    letter_index = letters.len();
                    continue;
                }
                return None;
            }
            continue;
        }
        operands.push(original.clone());
    }

    if !summarize {
        return None;
    }
    if operands.is_empty() {
        operands.push(OsString::from("."));
    }
    return Some(DuOptions {
        output,
        one_file_system,
        operands,
    });
}

/// What:
/// The unit tests of the `du` argument parser.
/// Why:
/// Which commands the shortcut answers and which it leaves to the real tool is the rule that keeps every other
/// `du`'s output unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './du-arguments.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "du_arguments_tests.rs"]
mod tests;
