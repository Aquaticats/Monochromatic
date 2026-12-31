//! Executable entry point of the ZFS doctor guest driver.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's parser derive.
///
/// What:
///     `Parser` generates the command line parser from the structure's fields;
///     its sibling a hand parser would repeat the trailing-word rule.
/// Why:
///     the executable reads its raw words through clap so a mistyped word keeps clap's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the record of the home folder and provider override a run reads.
///
/// What:
///     `CheckGuestDoctorEnvironment` holds the home folder and provider record override the run reads;
///     its sibling reading the process directly would make a fixture unable to inject them.
/// Why:
///     the executable reads the environment once and hands the record to the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CheckGuestDoctorEnvironment } from './check-guest-doctor-environment.ts';
/// ```
use git_policy_cli_e2e::check_guest_doctor_environment::CheckGuestDoctorEnvironment;
/// Import the doctor run step.
///
/// What:
///     `run_check_guest_doctor` runs one ZFS doctor driver step from argv and the inherited environment;
///     its sibling inlining the step would bloat this entry.
/// Why:
///     the executable prints what the run wrote on the standard streams it passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCheckGuestDoctor } from './check-guest-doctor-run.ts';
/// ```
use git_policy_cli_e2e::check_guest_doctor_run::run_check_guest_doctor;
/// Import the operating system's own string type for argument words.
///
/// What:
///     `OsString` is an owned string as the operating system gives it,
///     not necessarily valid UTF-8;
///     its sibling `String` would panic or refuse a word that is not valid text.
/// Why:
///     the executable reads raw argument words without trusting their encoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv;
/// ```
use std::ffi::OsString;
/// Import the standard input and output handles.
///
/// What:
///     `std::io` holds the standard output and error handles;
///     its sibling `println!` would panic on a closed standard output.
/// Why:
///     the run writes its lines to handles the executable passes in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout;
/// ```
use std::io;
/// Import the `Write` trait that gives the standard handles their writing methods.
///
/// What:
///     `Write` is the trait with a byte sink's writing methods;
///     its sibling `BufWriter` would buffer the output the run writes.
/// Why:
///     the run writes its lines to the handles this executable hands it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(line);
/// ```
use std::io::Write;
/// Import the owned filesystem path type.
///
/// What:
///     `PathBuf` is an owned,
///     growable filesystem path and `Path` its borrowed sibling;
///     its sibling a `String` would lose the platform's own path handling.
/// Why:
///     the executable resolves the wrapper package folder and repository package root as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns;
///     its sibling `std::process::exit` would end the process without unwinding.
/// Why:
///     the executable reports a refusal as a nonzero exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// The program name clap reads in its first argument word.
///
/// What:
///     the name `check_guest_doctor`,
///     which clap expects as the program word of the argument array;
///     its sibling a made-up name would make a clap refusal print another program.
/// Why:
///     the executable builds an argument array clap accepts from the raw words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parserProgramName = 'check_guest_doctor';
/// ```
const PARSER_PROGRAM_NAME: &str = "check_guest_doctor";
/// The leading word the executable inserts before the raw words.
///
/// What:
///     a made-up first word the executable puts before the caller's words to prove none was lost;
///     its sibling leaving it out would let clap eat a leading flag as its own.
/// Why:
///     after parsing,
///     the executable checks this word survives and removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const argumentSentinel = 'check-guest-doctor-first-word';
/// ```
const ARGUMENT_SENTINEL: &str = "check-guest-doctor-first-word";

/// Raw words after the executable name,
/// captured through clap.
#[derive(Debug, Parser)]
#[command(
    name = "check-guest-doctor",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct CheckGuestDoctorWords {
    /// Every word after the executable name,
    /// in order.
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "WORDS"
    )]
    words: Vec<String>,
}

/// Parse raw words through clap without changing their order or values.
fn parse_raw_words(raw_words: &[String]) -> Result<Vec<String>, String> {
    let mut argv: Vec<String> = Vec::with_capacity(raw_words.len().saturating_add(2));
    argv.push(String::from(PARSER_PROGRAM_NAME));
    argv.push(String::from(ARGUMENT_SENTINEL));
    argv.extend(raw_words.iter().cloned());
    let parsed: CheckGuestDoctorWords = match CheckGuestDoctorWords::try_parse_from(argv) {
        Ok(words) => words,
        Err(error) => return Err(error.to_string()),
    };
    let mut words: Vec<String> = parsed.words;
    if words.first().map(String::as_str) != Some(ARGUMENT_SENTINEL) {
        return Err(String::from(
            "the argument parser did not return its leading word",
        ));
    }
    let _removed_sentinel: String = words.remove(0);
    return Ok(words);
}

/// Read process words after the executable name as lossy text.
fn process_words() -> Vec<String> {
    let mut arguments: Vec<OsString> = std::env::args_os().collect();
    if !arguments.is_empty() {
        let _program: OsString = arguments.remove(0);
    }
    return arguments
        .into_iter()
        .map(|word| return word.to_string_lossy().into_owned())
        .collect();
}

/// Read the process environment as sorted lossy pairs.
fn process_environment_pairs() -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = std::env::vars_os()
        .map(|(name, value)| {
            return (
                name.to_string_lossy().into_owned(),
                value.to_string_lossy().into_owned(),
            );
        })
        .collect();
    pairs.sort_by(|left, right| return left.0.cmp(&right.0));
    return pairs;
}

/// Resolve wrapper package folder and repository package root from this crate.
fn package_folders() -> Result<(PathBuf, PathBuf), String> {
    let manifest_folder: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let git_policy_folder: PathBuf = match manifest_folder.parent() {
        Some(folder) => folder.to_path_buf(),
        None => {
            return Err(String::from(
                "the Git policy folder above this crate is missing",
            ));
        }
    };
    let cli_package_directory: PathBuf = git_policy_folder.join("cli");
    let package_root: PathBuf = match manifest_folder.ancestors().nth(2) {
        Some(folder) => folder.to_path_buf(),
        None => return Err(String::from("the package root above this crate is missing")),
    };
    return Ok((cli_package_directory, package_root));
}

/// Run the ZFS doctor driver and answer its exit status.
///
/// What:
///     reads and parses the process words,
///     resolves the package folders and environment,
///     runs the doctor step against the standard handles and answers its status;
///     its sibling `std::process::exit` would skip the flush of the run's lines.
/// Why:
///     this is the executable entry a person or test invokes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): number
/// ```
fn main() -> ExitCode {
    let raw_words: Vec<String> = process_words();
    let argv: Vec<String> = match parse_raw_words(raw_words.as_slice()) {
        Ok(words) => words,
        Err(message) => {
            eprintln!("Error: {message}");
            return ExitCode::from(1);
        }
    };
    let (cli_package_directory, package_root): (PathBuf, PathBuf) = match package_folders() {
        Ok(folders) => folders,
        Err(message) => {
            eprintln!("Error: {message}");
            return ExitCode::from(1);
        }
    };
    let env_word: Option<String> =
        std::env::var_os("MVM_BACKEND").map(|value| return value.to_string_lossy().into_owned());
    let environment: CheckGuestDoctorEnvironment =
        CheckGuestDoctorEnvironment::from_process_environment();
    let inherited_environment: Vec<(String, String)> = process_environment_pairs();
    let mut stdout = io::stdout();
    let mut stderr = io::stderr();
    let result = run_check_guest_doctor(
        argv.as_slice(),
        env_word.as_deref(),
        cli_package_directory.as_path(),
        package_root.as_path(),
        &environment,
        inherited_environment.as_slice(),
        &mut stdout,
        &mut stderr,
    );
    return match result {
        Ok(()) => {
            let _flushed: io::Result<()> = stdout.flush();
            ExitCode::SUCCESS
        }
        Err(failure) => {
            let _written: io::Result<()> = writeln!(stderr, "{failure}");
            ExitCode::from(1)
        }
    };
}
