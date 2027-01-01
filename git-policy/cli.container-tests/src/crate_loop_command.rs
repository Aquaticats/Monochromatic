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

/// Import the printed-line builder.
use crate::crate_loop_printed::lines_of;
/// Import the whole reading.
use crate::crate_loop_reading::read_loops;
/// Import clap's parser derive.
use clap::Parser;
/// Import clap's error classification for refusals.
use clap::error::{
    ContextKind,
    ContextValue,
    ErrorKind,
};
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `USAGE` is the one-line usage sentence naming `--repository` and `--json`.
/// Why:
///  a refusal that names no option ends with this sentence,
///  so the caller sees the two options the command accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const USAGE = 'usage: split:loops [--repository <path>] [--json <file>]';
/// ```
const USAGE: &str = "usage: split:loops [--repository <path>] [--json <file>]";
/// What:
///  `KNOWN_OPTIONS` is the two option flags the command accepts,
///  in the order a repeated-option refusal names them.
/// Why:
///  `repeated_flags` counts occurrences only of these flags,
///  so a word after `--` is never mistaken for a repeated option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KNOWN_OPTIONS = ['--repository', '--json'];
/// ```
const KNOWN_OPTIONS: [&str; 2] = ["--repository", "--json"];

/// The options of the loops command as clap reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateOptions({ argv, knownOptions: ['--repository', '--json'] });
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(
    name = "split:loops",
    disable_help_flag = true,
    disable_version_flag = true
)]
pub struct LoopsOptions {
    /// The tree folder the reading points at;
    /// absent means the default repository handed to `run_command`.
    #[arg(long = "repository", value_name = "value")]
    pub repository: Option<String>,
    /// The file the whole reading is also written to as pretty JSON;
    /// absent means no file is written.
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
    /// A word outside the option grammar was given,
    /// before the options or after a `--` separator.
    Positional,
    /// A known option was given more than once,
    /// so its two values would contradict each other.
    Repeated,
    /// A flag starting with `-` is neither `--repository` nor `--json`.
    UnknownOption,
    /// A value-taking option was given with no value after it.
    MissingValue,
    /// Clap rejected the command line for a reason none of the other kinds names.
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
    /// The branch this refusal belongs to,
    /// which tests compare instead of parsing the sentence.
    pub kind: RefusalKind,
    /// The sentence printed to standard error when the command refuses.
    pub message: String,
    /// The option word the refusal blames,
    /// or nothing when no single option is named.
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
    /// The exit status the command returns:
    /// one when a refusal or any loop stands,
    /// zero otherwise.
    pub status: i32,
    /// Everything the command printed to standard output,
    /// report lines and the JSON-file notice included.
    pub stdout: String,
    /// Everything the command printed to standard error,
    /// empty on a run that refused nothing.
    pub stderr: String,
}

/// What:
///  list the known option flags that appear more than once before the first `--` separator.
/// Why:
///  the command refuses a repeated `--repository` or `--json` before clap reads them,
///  because clap would keep one value and silently drop the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const known = argv.slice(0, argv.indexOf('--') < 0 ? undefined : argv.indexOf('--'));
/// return ['--repository', '--json'].filter((f) => known.filter((a) => a.split('=')[0] === f).length > 1);
/// ```
fn repeated_flags(argv: &[String]) -> Vec<String> {
    let separator: Option<usize> = argv.iter().position(|argument| return argument == "--");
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

/// What:
///  read the one string context clap attached to a parse error,
///  join a list of strings with commas,
///  and answer nothing when clap attached none of that kind.
/// Why:
///  the refusal sentence and the blamed option name come from that attached context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.context?.invalidArg ?? undefined;
/// ```
fn context_text(
    error: &clap::Error,
    kind: ContextKind,
) -> Option<String> {
    return match error.get(kind) {
        Some(ContextValue::String(text)) => Some(text.clone()),
        Some(ContextValue::Strings(texts)) => Some(texts.join(", ")),
        _ => None,
    };
}

/// What:
///  turn one clap parse error into the command's refusal record:
///  a word without a leading `-` becomes `Positional`,
///  a word with one becomes `UnknownOption`,
///  a missing option value becomes `MissingValue`,
///  and anything else becomes `Validation`.
/// Why:
///  the kind and the sentence must match the captured TypeScript command's refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { parse(argv); } catch (e) { return refusalOfClap(e); }
/// ```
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
            let option: String = invalid.split_whitespace().next().unwrap_or("").to_string();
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
                option: if invalid.is_empty() {
                    None
                } else {
                    Some(invalid)
                },
            };
        }
    }
}

/// Parse the command line of the loops command,
/// refusing what the TS command refuses.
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
                && let Some(separator) = argv.iter().position(|item| return item == "--")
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

/// What:
///  resolve a path option against the working directory,
///  answering an absolute path unchanged.
/// Why:
///  the TypeScript command resolves `--repository` and `--json` against the caller's working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.resolve(workingDirectory, text);
/// ```
fn resolve_path(
    working_directory: &Path,
    text: &str,
) -> PathBuf {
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
