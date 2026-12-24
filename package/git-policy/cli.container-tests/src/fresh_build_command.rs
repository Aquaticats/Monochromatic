//! What:
//!  The command-line option parser and printed outcome of the fresh-build command.
//! Why:
//!  the TypeScript command takes only `--release`,
//!  refuses every other word with one sentence and exit status one,
//!  prints the artifact path on success and prints the caught sentence on failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const profile = profileOfWords({ words: process.argv.slice(2) });
//! // const built = await buildFresh({ packageDirectory, ... });
//! // console.log(`${built.artifactPath} is the program this build compiled from the sources of ${packageDirectory}`);
//! ```

/// Import the clap parser and its count action.
///
/// What:
///     `Parser` derives the command line description from the struct fields,
///     and `ArgAction::Count` accepts repeated `--release` occurrences;
///     its sibling `ArgAction::SetTrue` keeps only presence.
/// Why:
///     the repository's command-line decision names clap,
///     and the TypeScript accepts `--release` repeated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parseArgs({ args, options: { release: { type: 'boolean' } }, strict: false })
/// ```
use clap::{
    ArgAction,
    Parser,
};

/// Import the typed refusal and its sentence builder.
///
/// What:
///     `FreshBuildError` carries the refused word or the build failure.
/// Why:
///     the command prints only the sentence and returns status one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.error(caughtValueText(caught));
/// ```
use crate::fresh_build_error::FreshBuildError;

/// Import the profile reader and the build step.
///
/// What:
///     `Profile`,
///     `NativeBuildRequest`,
///     `build_fresh` and `profile_of_words` are the step's public operations;
///     their siblings are the workspace readers that the step calls.
/// Why:
///     the command parses `--release` into a profile and runs one build request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { buildFresh, profileOfWords } from './native-build-fresh-steps.ts';
/// ```
use crate::fresh_build_steps::{
    NativeBuildRequest,
    NativeBuildResult,
    Profile,
    build_fresh,
    profile_of_words,
};

/// Import `BTreeMap` for the optional environment the command carries.
///
/// What:
///     `BTreeMap` owns an explicit environment map;
///     its sibling `HashMap` has no stable order.
/// Why:
///     the real command inherits the process environment while tests state one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // request.environment ?? process.env
/// ```
use std::collections::BTreeMap;

/// Import `Write` for writing the printed outcome to the given streams.
///
/// What:
///     `Write::write_all` writes bytes to a writer;
///     its sibling `Display` formats into a string first.
/// Why:
///     the command writes to the caller's standard output and standard error,
///     which tests replace with buffers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.log(...); console.error(...);
/// ```
use std::io::Write;

/// Import `PathBuf` for the owned package directory.
///
/// What:
///     `PathBuf` owns the directory path the command prints and passes to the step;
///     its sibling `&Path` borrows one.
/// Why:
///     the command object owns the path across parsing and the build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const packageDirectory = resolve(import.meta.dirname, '..');
/// ```
use std::path::PathBuf;

/// What:
///  `BuildFreshArguments` is the clap grammar of the command:
///  a counted `--release` option plus a trailing word list that keeps a refused word.
///  `u8` is clap's count type for `Count`;
///  `Vec<String>` keeps every trailing word in order.
/// Why:
///  clap parses the accepted flag,
///  and the post-parse check reports the first word outside `--release` with the TypeScript sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandLine = { releaseCount: number; words: string[] };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "build_fresh",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct BuildFreshArguments {
    /// Counts how many times `--release` appeared.
    #[arg(long = "release", action = ArgAction::Count)]
    release: u8,
    /// Trailing words kept for the TypeScript refusal sentence.
    #[arg(hide = true, allow_hyphen_values = true, trailing_var_arg = true)]
    words: Vec<String>,
}

/// What:
///  `BuildFreshCommand` is what the command needs besides its words:
///  the package directory,
///  the Cargo program,
///  the binary name and an optional whole environment.
///  `String` owns the program and binary names,
///  and `Option<BTreeMap>` states inheritance separately from an empty environment.
/// Why:
///  the real binary uses the crate's own directory and `cargo`,
///  while tests point at a disposable project and a native stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Command = {
///   packageDirectory: string;
///   cargoProgram: string;
///   binName: string;
///   environment?: NodeJS.ProcessEnv;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildFreshCommand {
    /// The package directory the command names in its success line and builds.
    pub package_directory: PathBuf,
    /// The Cargo program to start.
    pub cargo_program: String,
    /// The executable to build.
    pub bin_name: String,
    /// An explicit environment,
    /// or `None` to inherit this process's.
    pub environment: Option<BTreeMap<String, String>>,
}

/// What:
///  `first_word_outside_release` returns the first raw word that is not `--release`.
/// Why:
///  the TypeScript loop refuses the first such word before any lowercased or parsed form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// words.find((word) => word !== '--release')
/// ```
fn first_word_outside_release(words: &[String]) -> Option<String> {
    // `iter` visits words in command-line order.
    for word in words {
        if word != "--release" {
            return Some(word.clone());
        }
    }
    return None;
}

/// What:
///  `parse_build_fresh_words` parses the command line with clap
///  and refuses every word outside `--release` with the TypeScript sentence.
/// Why:
///  the accepted flag is parsed by clap while unknown words keep the captured wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// profileOfWords({ words: process.argv.slice(2) });
/// ```
pub fn parse_build_fresh_words(words: &[String]) -> Result<Profile, FreshBuildError> {
    // `argv` adds the synthetic program name clap expects before the caller's words.
    let mut argv: Vec<String> = Vec::with_capacity(words.len() + 1);
    argv.push(String::from("build_fresh"));
    for word in words {
        argv.push(word.clone());
    }
    // `parsed` is clap's attempt at the accepted option shape.
    let parsed: Result<BuildFreshArguments, clap::Error> =
        BuildFreshArguments::try_parse_from(argv);
    // `refused` is the first word the TypeScript loop would refuse.
    let refused: Option<String> = first_word_outside_release(words);
    if let Some(word) = refused {
        return Err(FreshBuildError::UnknownProfileWord {
            word,
        });
    }
    match parsed {
        Ok(arguments) => {
            if arguments.release > 0 {
                return Ok(Profile::Release);
            }
            return Ok(Profile::Dev);
        }
        Err(_error) => {
            return profile_of_words(words);
        }
    }
}

/// What:
///  `run_build_fresh_command` parses the command's words,
///  runs the build step and writes the TypeScript output and status.
/// Why:
///  the binary and tests share one implementation of the command's outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await main();
/// ```
pub fn run_build_fresh_command(
    words: &[String],
    command: &BuildFreshCommand,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> i32 {
    // `attempted` parses the words and then runs the build request.
    let attempted: Result<NativeBuildResult, FreshBuildError> = parse_build_fresh_words(words)
        .and_then(|profile| {
            let request = NativeBuildRequest {
                package_directory: command.package_directory.clone(),
                cargo_program: command.cargo_program.clone(),
                bin_name: command.bin_name.clone(),
                profile,
                environment: command.environment.clone(),
            };
            return build_fresh(&request);
        });
    match attempted {
        Ok(built) => {
            // `line` is the captured success sentence with its newline.
            let line: String = format!(
                "{} is the program this build compiled from the sources of {}\n",
                built.artifact_path,
                command.package_directory.display()
            );
            if stdout.write_all(line.as_bytes()).is_err() {
                return 1;
            }
            return 0;
        }
        Err(error) => {
            // `line` is the caught sentence with its newline.
            let line: String = format!("{}\n", error.message());
            if stderr.write_all(line.as_bytes()).is_err() {
                return 1;
            }
            return 1;
        }
    }
}
