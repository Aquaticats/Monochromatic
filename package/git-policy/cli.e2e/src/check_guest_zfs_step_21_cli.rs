//! The step 21 driver's command line selection over the shared clap grammar and backend lookup.
//! Why:
//!  The Rust driver accepts the same shared guest flags as every ported guest driver,
//!  validates the backend with the captured Error sentences first,
//!  and resolves defaults without reading process state inside the pure selection helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chosen = options({ argumentsRead: runArguments({ argv }) });
//! guestBackend();
//! ```

/// Import the chosen guest conversion and type.
/// What:
///  `guest_cli_chosen_of` projects options onto the smaller chosen guest;
///  `GuestChosen` is that record.
/// Why:
///  The driver steps read one guest name and log folder pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = { name: options.name, logDir: options.logDir };
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::guest_cli_chosen_of;
/// Import the shared backend lookup and backend record.
/// What:
///  `guest_backend_word_of` reads the line's backend word;
///  `resolve_guest_backend` applies `MVM_BACKEND` and its refusal sentences;
///  `GuestBackend` is the selected record.
/// Why:
///  A run that names no backend or an unknown one refuses before any guest step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBackendWordOf, resolveGuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
/// What:
///  `guest_backend_word_of` reads the `--backend` word from the command line,
///  and `resolve_guest_backend` turns that word,
///  or `MVM_BACKEND` when the word is empty,
///  into one backend record or a refusal.
///  Its sibling `GuestBackend` is the record it answers.
/// Why:
///  `select_step21_command` below needs both the word the line named and the resolved backend,
///  and refuses a missing or unknown backend the way the TypeScript driver did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBackendWordOf, resolveGuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
/// Import the shared clap command parser and option conversion.
/// What:
///  `parse_guest_driver_command` turns argv into typed flags (sibling hand scanning would drift from the shared parser);
///  `guest_driver_options_from_command` applies the caller's defaults.
/// Why:
///  The driver's flags and clap validation stay one shared grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runArguments } from './mvm-guest-options.ts';
/// ```
use git_policy_cli_container_tests::guest_options_clap::{
    guest_driver_options_from_command,
    parse_guest_driver_command,
};
/// What:
///  `GuestDriverOptions` is the parsed step and shared flags every guest driver reads:
///  the step word,
///  the guest name,
///  the log folder and the keep-guest flag.
///  Its sibling `Step21CommandSelection` below wraps it with the chosen guest and the backend.
/// Why:
///  the selection below builds this record from the parsed clap command and returns it beside the other two values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestDriverOptions } from '@monochromatic-dev/git-policy-cli-container-tests/guest-options-options';
/// ```
use git_policy_cli_container_tests::guest_options_options::GuestDriverOptions;
/// What:
///  `GuestChosen` is the host-side identity of one guest run:
///  the guest name it drives and the folder its host logs land in.
///  Its sibling `GuestFacts` is the same pair under a narrower name.
/// Why:
///  `guest_cli_chosen_of` above projects the parsed options onto this record,
///  which the selection below returns to the step runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuestChosen } from '@monochromatic-dev/git-policy-cli-container-tests/guest-script-chosen-run';
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
/// Import the shared refusal value.
/// What:
///  `GuestScriptRefusal` carries the plain Error sentence (sibling `GuestBackendChoiceError` is converted to it).
/// Why:
///  Both backend resolution and step execution report one refusal type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// One selected step 21 driver command.
/// What:
///  `Step21CommandSelection` holds the shared options,
///  the chosen guest and the resolved backend.
/// Why:
///  The binary and the fixture tests run the same selected record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Selected = { options: GuestDriverOptions; chosen: GuestChosen; backend: GuestBackend };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Step21CommandSelection {
    /// The parsed step,
    /// name,
    /// log folder and keep-guest flag.
    pub options: GuestDriverOptions,
    /// The name and log folder pair the steps use.
    pub chosen: GuestChosen,
    /// The backend every `mvm` call and recipe step names.
    pub backend: GuestBackend,
}

/// Why command selection refused.
/// What:
///  `CliSelectionError` has one variant for a captured backend refusal (sibling clap's own error would change its sentence) and one for a clap parse error.
/// Why:
///  A caller prints the shared refusal sentence or clap's diagnostic accordingly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SelectionError = Error;
/// ```
#[derive(Debug)]
pub enum CliSelectionError {
    /// A missing or unknown backend word,
    /// carrying the shared plain Error refusal.
    Refusal(
        /// The backend resolution failure:
        /// the sentence it carries and the plain `Error` class name it reports.
        GuestScriptRefusal,
    ),
    /// A malformed shared command line,
    /// carrying clap's own error.
    Clap(
        /// The `clap` parse error for a word list that fits no shared flag shape,
        /// carried whole so the caller can print clap's own message and usage line.
        clap::Error,
    ),
}

/// Select the step,
/// options,
/// chosen guest and backend from one command line.
/// What:
///  `select_step21_command` resolves the backend first,
///  parses the shared clap command next,
///  applies defaults and projects the chosen guest.
///  All text inputs are borrowed;
/// the selection owns its words and records.
/// Why:
///  The TypeScript driver reads its backend before running any step,
///  and the Rust binary keeps that refusal sentence and order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// const backend = guestBackend();
/// ```
pub fn select_step21_command(
    argv: &[String],
    env_word: Option<&str>,
    default_name: &str,
    default_log_dir: &str,
) -> Result<Step21CommandSelection, CliSelectionError> {
    // Read the backend word the line names after its step.
    // Why: The same first-occurrence flag scan the TypeScript driver uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backendWord = guestBackendWordOf({ argv });
    // ```
    let backend_word: String = guest_backend_word_of(argv);
    // Pass a present non-empty backend word or fall through to the environment.
    // Why: Resolution treats an absent or empty word the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = backendWord === '' ? undefined : backendWord;
    // ```
    let raw_word: Option<&str> = if backend_word.is_empty() {
        None
    } else {
        Some(backend_word.as_str())
    };
    // Resolve the backend and convert its refusal to the shared refusal type.
    // Why: Missing and unknown backend sentences are the captured plain Error text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = resolveGuestBackend({ raw, env: process.env });
    // ```
    let backend: GuestBackend = match resolve_guest_backend(raw_word, env_word) {
        // A known backend is the run's backend.
        // Why: Every later command names its words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return GUEST_BACKENDS[word];
        // ```
        Ok(resolved) => resolved,
        // A refused word keeps its class name and sentence in a shared refusal.
        // Why: The binary prints `Error: ...` as the TypeScript uncaught error did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(message);
        // ```
        Err(error) => {
            // Build the plain refusal from the backend error's sentence.
            // Why: `GuestBackendChoiceError` is a plain JavaScript Error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new GuestScriptRefusal('Error', error.message);
            // ```
            return Err(CliSelectionError::Refusal(GuestScriptRefusal::plain(
                error.message().to_owned(),
            )));
        }
    };
    // Parse the shared clap grammar into its typed command record.
    // Why: Flags,
    // unknown words and missing values use the shared clap behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = parseGuestDriverCommand(argv);
    // ```
    let command = match parse_guest_driver_command(argv) {
        // A parsed command supplies the step and flags.
        // Why: Defaults and chosen guest are projected from it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = program.parse(argv, { from: 'user' });
        // ```
        Ok(parsed) => parsed,
        // A malformed line reports clap's diagnostic separately.
        // Why: The caller prints clap's own error text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw error;
        // ```
        Err(error) => return Err(CliSelectionError::Clap(error)),
    };
    // Apply the driver's default guest name and log folder.
    // Why: A line that names neither uses the captured fixed defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = guestDriverOptionsFromCommand(command, defaultName, defaultLogDir);
    // ```
    let options: GuestDriverOptions =
        guest_driver_options_from_command(&command, default_name, default_log_dir);
    // Project the options onto the chosen guest pair.
    // Why: The step helpers take the smaller name and log folder record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = { name: options.name, logDir: options.logDir };
    // ```
    let chosen: GuestChosen = guest_cli_chosen_of(&options);
    // Return the complete selection.
    // Why: The caller runs the validated step with these three values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { options, chosen, backend };
    // ```
    return Ok(Step21CommandSelection {
        options,
        chosen,
        backend,
    });
}
