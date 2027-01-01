//! What:
//! the start-probe driver's command line selection.
//! Why:
//! the binary resolves the backend at module load as the TypeScript entry did,
//! parses argv with clap,
//! then applies the driver defaults.

/// What:
///  `AdoptionGuestTarget` pairs one resolved backend record with the backend words the guest script helpers read.
///  Its sibling `GuestBackend` is the backend record alone,
///  without the backend words derived from it.
/// Why:
///  the command line selection below answers this record as the target the driver
///  then runs its step against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
/// What:
///  `StartProbeOptions` is one parsed start-probe command line:
///  the step,
///  the guest name,
///  the log folder and the two switches `keep_guest` and `no_build`.
///  Its sibling in the same module is `parse_options_with_defaults`,
///  the function that fills the unwritten values from the two defaults.
/// Why:
///  the selection below returns these options and the target together,
///  so the driver gets both from one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type StartProbeOptions, parseOptionsWithDefaults } from './check-guest-start-probe-options.ts';
/// ```
use crate::check_guest_start_probe_options::{
    StartProbeOptions,
    parse_options_with_defaults,
};
/// What:
///  `Parser` is the trait from the `clap` command line library that turns one word sequence into a typed value.
///  Deriving it on a struct makes each field an option or an argument;
///  `clap` is the most used Rust command line library,
///  and its sibling in that family is a hand-written `match` on `std::env::args`,
///  which gives no automatic help or error sentence.
/// Why:
///  the selection below parses `CheckGuestStartProbeCommand` from the argument words
///  just to reject malformed input with clap's own diagnostic;
///  the shared options parser then reads the step and flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::Parser;
/// What:
///  `GuestBackend` is one backend record:
///  the backend kind,
///  its `mvm` argument words,
///  its hostname form,
///  root words and shared folder.
///  Its sibling `GuestBackendKind` is the kind word alone.
/// Why:
///  the resolved backend is handed to the target below,
///  which keeps the record and its derived words together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestBackend } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-backend';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// What:
///  `guest_backend_word_of` reads the `--backend` word from the argument array,
///  and `resolve_guest_backend` turns that word,
///  or the environment's `MVM_BACKEND` when the word is empty,
///  into one backend record or a refusal.
///  Its sibling `guest_backend_of` only looks up a kind word that is already known.
/// Why:
///  the selection below needs the word the command line named and the resolved backend it selects,
///  both read from the same argv and environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBackendWordOf, resolveGuestBackend } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-backend-resolution';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
/// What:
///  `GuestScriptRefusal` is the one failure type of a guest script step:
///  the sentence it carries and which error class it stands for,
///  `GuestDriverError` or a plain `Error`.
///  Its sibling `GuestScriptRefusalKind` names those two classes alone.
/// Why:
///  a backend refusal from `resolve_guest_backend` is turned into this type and
///  carried in the `Refusal` variant below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestScriptRefusal } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-refusal';
/// ```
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
    Refusal(
        /// The backend resolution failure:
        /// the sentence it carries and the plain `Error` class name it reports,
        /// so the caller can print both.
        GuestScriptRefusal,
    ),
    /// A clap diagnostic for malformed arguments.
    Clap(
        /// The `clap` parse error for a word list that fits no step word or flag shape,
        /// carried whole so the caller can print clap's own message and usage line.
        clap::Error,
    ),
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
