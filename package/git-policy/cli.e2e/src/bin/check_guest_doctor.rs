//! Executable entry point of the ZFS doctor guest driver.

use clap::Parser;
use git_policy_cli_e2e::check_guest_doctor_environment::CheckGuestDoctorEnvironment;
use git_policy_cli_e2e::check_guest_doctor_run::run_check_guest_doctor;
use std::ffi::OsString;
use std::io;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

const PARSER_PROGRAM_NAME: &str = "check_guest_doctor";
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
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, value_name = "WORDS")]
    words: Vec<String>,
}

/// Parse raw words through clap without changing their order or values.
fn parse_raw_words(raw_words: &[String]) -> Result<Vec<String>, String> {
    let mut argv: Vec<String> = Vec::with_capacity(raw_words.len().saturating_add(2));
    argv.push(String::from(PARSER_PROGRAM_NAME));
    argv.push(String::from(ARGUMENT_SENTINEL));
    argv.extend(raw_words.iter().cloned());
    let parsed: CheckGuestDoctorWords =
        match CheckGuestDoctorWords::try_parse_from(argv) {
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
        None => return Err(String::from("the Git policy folder above this crate is missing")),
    };
    let cli_package_directory: PathBuf = git_policy_folder.join("cli");
    let package_root: PathBuf = match manifest_folder.ancestors().nth(2) {
        Some(folder) => folder.to_path_buf(),
        None => return Err(String::from("the package root above this crate is missing")),
    };
    return Ok((cli_package_directory, package_root));
}

fn main() -> ExitCode {
    let raw_words: Vec<String> = process_words();
    let argv: Vec<String> = match parse_raw_words(raw_words.as_slice()) {
        Ok(words) => words,
        Err(message) => {
            eprintln!("Error: {message}");
            return ExitCode::from(1);
        }
    };
    let (cli_package_directory, package_root): (PathBuf, PathBuf) =
        match package_folders() {
            Ok(folders) => folders,
            Err(message) => {
                eprintln!("Error: {message}");
                return ExitCode::from(1);
            }
        };
    let env_word: Option<String> = std::env::var_os("MVM_BACKEND")
        .map(|value| return value.to_string_lossy().into_owned());
    let environment: CheckGuestDoctorEnvironment =
        CheckGuestDoctorEnvironment::from_process_environment();
    let inherited_environment: Vec<(String, String)> =
        process_environment_pairs();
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
