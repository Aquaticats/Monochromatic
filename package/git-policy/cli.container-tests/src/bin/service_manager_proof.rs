//! What:
//!  The runnable reload proof command:
//!  starts one disposable machine,
//!  runs the prepared scenario and prints the verdict for a Git command that must ask a
//!  user service manager for no manager-wide reload.
//! Why:
//!  This is the Rust port of `bin/service-manager-proof.ts`;
//!  its flags,
//!  command words and verdict sentences are preserved with clap collecting the
//!  command arguments and the captured pair rules deciding their values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await main_(); // options + runArmAgain + printReport + judgement
//! ```

use git_policy_cli_container_tests::service_manager_proof_cli::raw_command_arguments;
use git_policy_cli_container_tests::service_manager_proof_command_runner::RealCommandRunner;
use git_policy_cli_container_tests::service_manager_proof_context::{
    ProofContext,
    ProofContextSetup,
    StandardPrinter,
    SystemSleeper,
};
use git_policy_cli_container_tests::service_manager_proof_options::reload_proof_options;
use git_policy_cli_container_tests::service_manager_proof_run::run_proof;
use std::env;
use std::path::{
    Path,
    PathBuf,
};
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

/// Run the reload proof command and print a refusal to standard error.
fn main() -> ExitCode {
    let raw: Vec<String> = env::args().skip(1).collect();
    let arguments: Vec<String> = match raw_command_arguments("service-manager-proof", &raw) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{}", error.message());
            return ExitCode::from(1);
        }
    };
    let options = match reload_proof_options(&arguments) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("{}", error.message());
            return ExitCode::from(1);
        }
    };
    let candidate: String = env::var("GPC_CANDIDATE_WRAPPER")
        .unwrap_or_else(|_| return default_candidate_wrapper());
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
    return match run_proof(&mut context, &options, candidate.as_str()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", error.message());
            ExitCode::from(1)
        }
    };
}
