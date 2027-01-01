//! What:
//!  The runnable install proof command:
//!  starts one disposable machine,
//!  installs the candidate over the older release and prints whether no wrapper
//!  unit failed and two concurrent commits each landed once.
//! Why:
//!  This is the Rust port of `bin/service-manager-install-proof.ts`;
//!  its flags,
//!  command words and verdict sentences are preserved with clap collecting the
//!  command arguments and the captured pair rules deciding their values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const running = await startMachine(...); const problems = await prove(...); if (problems.length > 0) throw ...;
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the command-line collector of the proof programs.
///
/// What:
///     `raw_command_arguments` turns the process's words after the program name into the
///     one collection of flag names and values the captured TypeScript command used.
/// Why:
///     `main` reads the flags through that same collection,
///     so a repeated or unknown flag is refused with the captured spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2);
/// ```
use git_policy_cli_container_tests::service_manager_proof_cli::raw_command_arguments;
/// Import the command runner of the production proof.
///
/// What:
///     `RealCommandRunner` starts each external command the proof asks for and answers its streams and status.
/// Why:
///     `main` boxes one into the proof context,
///     so the install proof runs the real container commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RealCommandRunner } from './service-manager-proof-command-runner.ts';
/// ```
use git_policy_cli_container_tests::service_manager_proof_command_runner::RealCommandRunner;
/// Import the proof context and its four setup parts.
///
/// What:
///     `ProofContext` is the scratch folder,
///     identity and injected program seams one proof run owns,
///     `ProofContextSetup` holds the scratch base,
///     identity and keep flag it is built from,
///     `StandardPrinter` prints a proof line to the process streams,
///     and `SystemSleeper` waits on the real clock;
///     their siblings are the scripted printer and sleeper the controls use.
/// Why:
///     `main` builds one real context to hand to `run_install_proof`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProofContext, StandardPrinter, SystemSleeper } from './service-manager-proof-context.ts';
/// ```
use git_policy_cli_container_tests::service_manager_proof_context::{
    ProofContext,
    ProofContextSetup,
    StandardPrinter,
    SystemSleeper,
};
/// Import the tested install proof run.
///
/// What:
///     `run_install_proof` starts one disposable machine,
///     installs the candidate over the older release,
///     and answers the verdict on whether no wrapper unit failed and two concurrent commits each landed once.
/// Why:
///     `main` calls it with the real context and options,
///     and prints its refusal when the proof fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runInstallProof } from './service-manager-proof-install-proof.ts';
/// ```
use git_policy_cli_container_tests::service_manager_proof_install_proof::run_install_proof;
/// Import the install proof's option reader.
///
/// What:
///     `install_proof_options` reads the install proof's flags (image,
///     older wrapper,
///     units) from the command arguments,
///     or refuses with the usage sentence.
/// Why:
///     `main` reads the options once and hands them to the run,
///     and prints the refusal's sentence when a flag is missing or unusable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installProofOptions } from './service-manager-proof-options.ts';
/// ```
use git_policy_cli_container_tests::service_manager_proof_options::install_proof_options;
/// Import the argument and environment readers.
///
/// What:
///     `env` reads the process arguments,
///     `env::var` one text variable and `env::var_os` one variable that may not be UTF-8;
///     its sibling `std::env::args_os` returns arguments as bytes.
/// Why:
///     `main` gathers the raw arguments and reads the `GPC_CANDIDATE_WRAPPER`,
///     `GPC_PROOF_SCRATCH` and `GPC_KEEP_CONTAINER` switches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2); process.env.GPC_PROOF_SCRATCH;
/// ```
use std::env;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` is an owned growable one;
///     their sibling `String` cannot join or split path components.
/// Why:
///     the default candidate wrapper and the scratch base are joined from this crate's manifest directory,
///     and `default_scratch_base` answers a `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` answers success for a passed proof and status one for any refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// Build the default candidate wrapper path beside this package's CLI sibling.
fn default_candidate_wrapper() -> String {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/target/debug/monochromatic-git-policy-cli");
    return path.to_string_lossy().into_owned();
}

/// Build the default disposable scratch base under this crate's target folder.
fn default_scratch_base() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("target/service-manager-proof-scratch");
}

/// Run the install proof command and print a refusal to standard error.
fn main() -> ExitCode {
    let raw: Vec<String> = env::args().skip(1).collect();
    let arguments: Vec<String> = match raw_command_arguments("service-manager-install-proof", &raw)
    {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{}", error.message());
            return ExitCode::from(1);
        }
    };
    let options = match install_proof_options(&arguments) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{}", error.message());
            return ExitCode::from(1);
        }
    };
    let candidate: String = match options.candidate_wrapper.as_deref() {
        Some(value) => value.to_owned(),
        None => {
            env::var("GPC_CANDIDATE_WRAPPER").unwrap_or_else(|_| return default_candidate_wrapper())
        }
    };
    let scratch_base: PathBuf = match env::var_os("GPC_PROOF_SCRATCH") {
        Some(value) => PathBuf::from(value),
        None => default_scratch_base(),
    };
    let keep_containers: bool = env::var_os("GPC_KEEP_CONTAINER").is_some();
    let setup = ProofContextSetup {
        scratch_base,
        identity: ProofContext::production_identity(),
        keep_containers,
        disk_weight_environment: None,
    };
    let mut context = ProofContext::new(
        Box::new(RealCommandRunner),
        Box::new(StandardPrinter),
        Box::new(SystemSleeper),
        setup,
    );
    return match run_install_proof(&mut context, &options, candidate.as_str()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", error.message());
            ExitCode::from(1)
        }
    };
}
