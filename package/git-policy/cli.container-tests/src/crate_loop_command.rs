//! What:
//!  The `split:loops` command line:
//!  `--repository <path>`,
//!  `--json <file>`,
//!  clap option parsing,
//!  refusal messages and the printed lines or JSON output.
//! Why:
//!  A refusal must name the refused input rather than become a positional word,
//!  and the command exits one when any loop of any kind stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-from-the-tree.ts
//! ```

/// Import clap's parser derive.
use clap::Parser;
/// Import clap's error classification for refusals.
use clap::error::{ContextKind, ContextValue, ErrorKind};
/// Import the printed-line builder.
use crate::crate_loop_printed::lines_of;
/// Import the whole reading.
use crate::crate_loop_reading::read_loops;
/// Import path types.
use std::path::{Path, PathBuf};

// The usage sentence a refusal prints.
const USAGE: &str = "usage: split:loops [--repository <path>] [--json <file>]";
// The options the command knows, in the order a refusal names them.
const KNOWN_OPTIONS: [&str; 2] = ["--repository", "--json"];

/// The options of the loops command as clap reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions: ['--repository', '--json'] });
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(name = "split:loops", disable_help_flag = true, disable_version_flag = true)]
pub struct LoopsOptions {
    // The tree the reading points at.
    #[arg(long = "repository", value_name = "value")]
    pub repository: Option<String>,
    // The file the whole reading is written to as JSON.
    #[arg(long = "json", value_name = "value")]
    pub json: Option<String>,
}

/// The kind of refusal a rejected command line names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusalKind = 'positional' | 'repeated' | 'unknown-option' | 'missing-value' | 'validation';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalKind {
    // A positional word was given.
    Positional,
    // A known option was given more than once.
    Repeated,
    // An option outside the known list was given.
    UnknownOption,
    // A value-taking option had no value.
    MissingValue,
    // Clap rejected the command line for another reason.
    Validation,
}

/// One refusal of the command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeGateError('...');
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandRefusal {
    // The branch this refusal belongs to.
    pub kind: RefusalKind,
    // The sentence printed to standard error.
    pub message: String,
    // The offending option, when the refusal names one.
    pub option: Option<String>,
}

/// What one command run wrote and the status it earned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { status: number; stdout: string; stderr: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutcome {
    // The exit status the command returns.
    pub status: i32,
    // Everything printed to standard output.
    pub stdout: String,
    // Everything printed to standard error.
    pub stderr: String,
}

// The flags of known options given more than once before a separator.
fn repeated_flags(argv: &[String]) -> Vec<String> {
    let separator: Option<usize> = argv
        .iter()
        .position(|argument| return argument == "--");
    let considered: &[String] = match separator {
        Some(index) => &argv[..index],
        None => argv,
    };
    let mut counts: Vec<(String, usize)> = Vec::new();
    for argument in considered {
        let flag: &str = match argument.find('=') {
            Some(index) => &argument[..index],
            None => argument.as_str(),
        };
        if !KNOWN_OPTIONS.contains(&flag) {
            continue;
        }
        let mut found: bool = false;
        for (name, count) in counts.iter_mut() {
            if name == flag {
                *count += 1;
                found = true;
                break;
            }
        }
        if !found {
            counts.push((flag.to_string(), 1));
        }
    }
    let mut repeated: Vec<String> = Vec::new();
    for option in KNOWN_OPTIONS {
        for (name, count) in &counts {
            if name == option && *count > 1 {
                repeated.push(option.to_string());
            }
        }
    }
    return repeated;
}

// The context string clap attached to an error, when one is present.
fn context_text(error: &clap::Error, kind: ContextKind) -> Option<String> {
    return match error.get(kind) {
        Some(ContextValue::String(text)) => Some(text.clone()),
        Some(ContextValue::Strings(texts)) => Some(texts.join(", ")),
        _ => None,
    };
}

// Turn one clap error into the command's refusal record.
fn refusal_of_clap(error: &clap::Error) -> CommandRefusal {
    let invalid: String = context_text(error, ContextKind::InvalidArg).unwrap_or_default();
    let rendered: String = error.to_string();
    match error.kind() {
        ErrorKind::UnknownArgument => {
            if invalid.starts_with('-') {
                return CommandRefusal {
                    kind: RefusalKind::UnknownOption,
                    message: format!(
                        "Unknown option '{invalid}'. To specify a positional argument starting with a '-', place it at the end of the command after '--', as in '-- \"{invalid}\" This command takes --repository, --json, and everything after -- is a positional argument."
                    ),
                    option: Some(invalid),
                };
            }
            return CommandRefusal {
                kind: RefusalKind::Positional,
                message: format!("split:loops takes no positional words. {USAGE}"),
                option: None,
            };
        }
        ErrorKind::InvalidValue | ErrorKind::MissingRequiredArgument
            if rendered.contains("a value is required") || rendered.contains("missing") =>
        {
            let option: String = invalid
                .split_whitespace()
                .next()
                .unwrap_or("")
                .to_string();
            return CommandRefusal {
                kind: RefusalKind::MissingValue,
                message: format!(
                    "Option '{invalid}' argument missing This command takes --repository, --json, and everything after -- is a positional argument."
                ),
                option: Some(option),
            };
        }
        _ => {
            return CommandRefusal {
                kind: RefusalKind::Validation,
                message: rendered,
                option: if invalid.is_empty() { None } else { Some(invalid) },
            };
        }
    }
}

/// Parse the command line of the loops command,
/// refusing what the TS command
/// refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions: ['--repository', '--json'] });
/// ```
pub fn parse_loops_options(argv: &[String]) -> Result<LoopsOptions, CommandRefusal> {
    let repeated: Vec<String> = repeated_flags(argv);
    if !repeated.is_empty() {
        return Err(CommandRefusal {
            kind: RefusalKind::Repeated,
            message: format!(
                "{} is given twice, so which of the two values names the gate is unknown.",
                repeated.join(", ")
            ),
            option: repeated.first().cloned(),
        });
    }
    let mut with_program: Vec<String> = vec!["split:loops".to_string()];
    with_program.extend(argv.iter().cloned());
    return match LoopsOptions::try_parse_from(with_program) {
        Ok(options) => Ok(options),
        Err(error) => {
            let mut refusal: CommandRefusal = refusal_of_clap(&error);
            if refusal.kind == RefusalKind::UnknownOption
                && let Some(option) = &refusal.option
                && let Some(separator) = argv
                    .iter()
                    .position(|item| return item == "--")
            {
                let after_separator: bool = argv[separator + 1..]
                    .iter()
                    .any(|item| return item == option);
                if after_separator {
                    refusal = CommandRefusal {
                        kind: RefusalKind::Positional,
                        message: format!("split:loops takes no positional words. {USAGE}"),
                        option: None,
                    };
                }
            }
            Err(refusal)
        }
    };
}

// Resolve a path option against the working directory, as Node's `resolve` does.
fn resolve_path(working_directory: &Path, text: &str) -> PathBuf {
    let candidate: PathBuf = PathBuf::from(text);
    if candidate.is_absolute() {
        return candidate;
    }
    return working_directory.join(candidate);
}

/// Run the loops command with one argument list and answer its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runGateMain({ main });
/// ```
pub fn run_command(
    argv: &[String],
    default_repository: &Path,
    working_directory: &Path,
) -> CommandOutcome {
    let options: LoopsOptions = match parse_loops_options(argv) {
        Ok(parsed) => parsed,
        Err(refusal) => {
            return CommandOutcome {
                status: 1,
                stdout: String::new(),
                stderr: format!("{}\n", refusal.message),
            };
        }
    };
    let root: PathBuf = match &options.repository {
        Some(text) => resolve_path(working_directory, text),
        None => default_repository.to_path_buf(),
    };
    let reading = match read_loops(&root) {
        Ok(found) => found,
        Err(message) => {
            return CommandOutcome {
                status: 1,
                stdout: String::new(),
                stderr: format!("split:loops: {message}\n"),
            };
        }
    };
    let mut stdout: String = String::new();
    for line in lines_of(&reading) {
        stdout.push_str(&line);
        stdout.push('\n');
    }
    if let Some(json_text) = &options.json {
        let written: PathBuf = resolve_path(working_directory, json_text);
        let pretty: String = match serde_json::to_string_pretty(&reading) {
            Ok(text) => text,
            Err(error) => {
                return CommandOutcome {
                    status: 1,
                    stdout,
                    stderr: format!("split:loops: {error}\n"),
                };
            }
        };
        let mut body: String = pretty;
        body.push('\n');
        if let Err(error) = std::fs::write(&written, body) {
            return CommandOutcome {
                status: 1,
                stdout,
                stderr: format!("split:loops: {}: {error}\n", written.display()),
            };
        }
        stdout.push_str(&format!(
            "the whole reading as data: {}\n",
            written.display()
        ));
    }
    return CommandOutcome {
        status: if reading.any_loop { 1 } else { 0 },
        stdout,
        stderr: String::new(),
    };
}
