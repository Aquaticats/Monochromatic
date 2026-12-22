//! What:
//! the start-probe driver's command line selection.
//! Why:
//! the binary resolves the backend at module load as the TypeScript
//! entry did,
//! parses argv with clap,
//! then applies the driver defaults.

use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_start_probe_options::{
    StartProbeOptions,
    parse_options_with_defaults,
};
use clap::Parser;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// The clap grammar:
/// one step word and every word after it.
#[derive(Debug, Parser)]
#[command(
    name = "check-guest-start-probe",
    about = "Drive one start-probe guest run step.",
    disable_help_flag = true,
    disable_version_flag = true,
    args_override_self = true
)]
struct CheckGuestStartProbeCommand {
    /// The step word and every word after it.
    #[arg(
        value_name = "WORDS",
        num_args = 0..,
        allow_hyphen_values = true,
        trailing_var_arg = true
    )]
    words: Vec<String>,
}

/// Why command selection refused.
#[derive(Debug)]
pub enum StartProbeCliError {
    /// A backend refusal with its plain Error sentence.
    Refusal(GuestScriptRefusal),
    /// A clap diagnostic for malformed arguments.
    Clap(clap::Error),
}

/// Select the options and resolved target from argv and the environment backend.
pub fn select_start_probe_command(
    argv: &[String],
    env_backend: Option<&str>,
    default_name: &str,
    default_log_dir: &str,
) -> Result<(StartProbeOptions, AdoptionGuestTarget), StartProbeCliError> {
    let mut with_program: Vec<String> = vec![String::from("check-guest-start-probe")];
    with_program.extend(argv.iter().cloned());
    if let Err(error) = CheckGuestStartProbeCommand::try_parse_from(with_program) {
        return Err(StartProbeCliError::Clap(error));
    }
    let backend_word: String = guest_backend_word_of(argv);
    let raw: Option<&str> = if backend_word.is_empty() {
        None
    } else {
        Some(backend_word.as_str())
    };
    let backend: GuestBackend = match resolve_guest_backend(raw, env_backend) {
        Ok(found) => found,
        Err(error) => {
            return Err(StartProbeCliError::Refusal(GuestScriptRefusal::plain(
                error.message().to_owned(),
            )));
        }
    };
    let options: StartProbeOptions =
        parse_options_with_defaults(argv, default_name, default_log_dir);
    let target: AdoptionGuestTarget =
        AdoptionGuestTarget::for_process(backend, options.name.as_str());
    return Ok((options, target));
}
