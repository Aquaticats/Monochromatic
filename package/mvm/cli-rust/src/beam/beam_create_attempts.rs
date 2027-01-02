//! What:
//!     Tries Beam's tiers for one create,
//!     waits for quota room and removes what failed attempts left.
//! Why:
//!     The tier order,
//!     fallback sentences,
//!     quota wait and cleanup match today's program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/create.ts: the tier loop
//! ```

/// Longest one `beam vm new` may take before mvm stops it and removes what it may have made,
/// copied from `CREATE_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/create.ts:97`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CREATE_TIMEOUT_MS = 300_000;
/// ```
const CREATE_TIMEOUT_MS: u64 = 300_000;

/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::beam::beam_list_command::{
    BEAM_REMEDY,
    BeamCommand,
};
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::say_info_line_for;
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;
/// Import clap-free program types.
/// What:
///     `ErrorKind::NotFound` names a missing program,
///     `BeamCommand` holds the configured command,
///     `ProgramAnswer` holds one answer,
///     `BEAM_REMEDY` and `missing_program_sentence` word a missing Beam command,
///     and `say_info_line` prints today's logger lines.
///     Their sibling is the create flow that called this loop.
/// Why:
///     Each attempt starts Beam,
/// judges its answer and prints every progress line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBeam } from './backend/beam/runner.ts';
/// ```
use std::io::ErrorKind;

/// Import the cleanup,
/// quota and text helpers the loop calls.
/// What:
///     These build lines,
/// read answers,
/// remove failed machines and run the quota wait.
///     Their sibling is the signals module that runs each create call.
/// Why:
///     The loop stays one readable sequence of today's steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { discardFailedCreate } from './backend/beam/create-failure.ts';
/// ```
use crate::beam::beam_create_cleanup::discard_failed_create;
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::beam::beam_create_quota::{
    QuotaWaitState,
    account_quota_accepted_line,
    quota_retry_interval_ms,
};
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::beam::beam_create_quota_wait::{
    QuotaNext,
    handle_account_quota_refusal,
};
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::beam::beam_create_setup::{
    beam_new_args,
    beam_ttl_seconds,
};
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::beam::beam_create_text::{
    CreatedMachine,
    beam_create_reason,
    beam_failure_text,
    create_may_stand_sentence,
    is_account_quota_refusal,
    is_capacity_refusal,
    is_name_taken_refusal,
    is_shared_size_refusal,
    is_template_refusal,
    js_number,
    machine_from_create_answer,
};
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::beam::beam_new_call::run_beam_new;
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::beam::beam_sizes_answer::beam_tiers_for_rental;
/// Import who asked for this command and its ending request.
/// What:
///     `WhoAsked` holds the caller's ending request and answers whether a signal asked to end.
///     Its sibling is the library's `AskedToEnd`,
/// which holds the ending request alone.
/// Why:
///     An attempt loop checks the caller's asker between steps and between tiers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heard.signal !== undefined;
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// The facts one create's attempt loop needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CreateAttempts = { command; name; fullName; rental?; allocationVcpus; allocationMemory; bootTemplate?; quotaWaitSeconds? };
/// ```
pub(crate) struct CreateAttempts<'a> {
    /// Who asked for this create.
    pub(crate) who: &'a WhoAsked,
    /// The configured Beam command.
    pub(crate) command: &'a BeamCommand,
    /// The requested machine name without mvm's prefix.
    pub(crate) name: &'a str,
    /// The full machine name with mvm's prefix.
    pub(crate) full_name: &'a str,
    /// The rental kind asked for,
    /// when one was named.
    pub(crate) rental: Option<&'a str>,
    /// Virtual CPUs the machine is asked for.
    pub(crate) allocation_vcpus: f64,
    /// Memory in gibibytes the machine is asked for.
    pub(crate) allocation_memory: f64,
    /// Stored template the first attempt boots,
    /// when one was chosen.
    pub(crate) boot_template: Option<String>,
    /// Longest this create waits for quota room,
    /// when a deadline was named.
    pub(crate) quota_wait_seconds: Option<u64>,
}

/// Run one create through Beam's tiers and answer what it made or refused.
/// What:
///     `pub(crate) fn run_attempts` prints each tier line,
///     runs `beam vm new`,
///     handles template fallback,
/// quota wait,
/// capacity and shared-size fallbacks,
///     and answers the made machine,
/// its tier and each tier refusal or the final failure.
///     Its sibling is today's tier loop in `beamCreate`.
/// Why:
///     The answer module stays short and only prints the final size and ready lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runAttempts(input): { made?; madeTier?; refusals: string[] } | Error { ... }
/// ```
pub(crate) fn run_attempts(
    input: CreateAttempts<'_>
) -> Result<(Option<CreatedMachine>, Option<String>, Vec<String>), String> {
    let rental: Option<&str> = input.rental;
    let tiers: &[&str] = beam_tiers_for_rental(rental);
    let name: &str = input.name;
    let full_name: &str = input.full_name;
    let command: &BeamCommand = input.command;
    let allocation_vcpus: f64 = input.allocation_vcpus;
    let allocation_memory: f64 = input.allocation_memory;
    let quota_wait_seconds: Option<u64> = input.quota_wait_seconds;
    let who: &WhoAsked = input.who;
    let mut made: Option<CreatedMachine> = None;
    let mut made_tier: Option<String> = None;
    let mut state_level_refusals: Vec<String> = Vec::new();
    let mut template: String = input.boot_template.unwrap_or_default();
    let mut fell_back_from_template: bool = false;
    let mut quota_wait: QuotaWaitState = QuotaWaitState::default();
    let quota_retry_delay: u64 = quota_retry_interval_ms(who);
    for &tier in tiers {
        if who.asked_to_end() {
            break;
        }
        say_info_line_for(
            who,
            "beamCreate",
            format!(
                "creating {full_name} on Beam's {tier} tier ({} vCPUs, {} GiB of memory)",
                js_number(allocation_vcpus),
                js_number(allocation_memory),
            ),
        );
        let mut try_next_tier: bool = false;
        loop {
            if who.asked_to_end() {
                break;
            }
            // What: how many idle seconds Beam may wait before pausing this machine.
            // Why:  today's program reads it inside each attempt after its creating line.
            let ttl_seconds: u64 = beam_ttl_seconds(who)?;
            let template_word: Option<&str> = if template.is_empty() {
                None
            } else {
                Some(template.as_str())
            };
            let args: Vec<String> = beam_new_args(
                allocation_vcpus,
                allocation_memory,
                full_name,
                tier,
                template_word,
                ttl_seconds,
            );
            // What: what this attempt came to, or the operating system's start error.
            // Why:  a missing program and an interruption each end this create differently.
            let outcome: Option<ProgramAnswer> = match run_beam_new(
                who,
                command.executable.as_str(),
                command.leading.as_slice(),
                args.as_slice(),
                CREATE_TIMEOUT_MS,
            ) {
                Ok(found) => found,
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    return Err(
                        crate::starting_programs_and_ssh::running_a_program_with_a_deadline::missing_program_sentence(
                            command.executable.as_str(),
                            BEAM_REMEDY,
                        ),
                    );
                }
                Err(error) => return Err(error.to_string()),
            };
            // What: the attempt's answer, or the inner loop ended when a signal stopped it.
            // Why:  a stopped create leaves the attempt loop and cleans up what was made.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const answer = outcome; if (answer === undefined) break;
            // ```
            let Some(answer) = outcome else {
                break;
            };
            if who.asked_to_end() {
                break;
            }
            if !answer.timed_out && answer.status == Some(0) {
                match machine_from_create_answer(&answer, full_name) {
                    Ok(machine) => {
                        if machine.status == "error" {
                            let removed: String =
                                discard_failed_create(who, command, full_name, name);
                            return Err(format!(
                                "creating {name} failed: Beam answered with a machine in state error.{removed}"
                            ));
                        }
                        if quota_wait.told {
                            say_info_line_for(
                                who,
                                "beamCreate",
                                account_quota_accepted_line(full_name, tier),
                            );
                        }
                        made = Some(machine);
                        made_tier = Some(tier.to_owned());
                        break;
                    }
                    Err(parse_error) => {
                        let reason: String = beam_failure_text(&answer);
                        let removed: String = discard_failed_create(who, command, full_name, name);
                        return Err(format!(
                            "creating {name} failed after Beam answered with an answer this code could not read: {parse_error} ({reason}).{removed}"
                        ));
                    }
                }
            }
            if !template.is_empty()
                && !fell_back_from_template
                && is_template_refusal(&answer, template.as_str())
            {
                let reason: String = beam_failure_text(&answer);
                say_info_line_for(
                    who,
                    "beamCreate",
                    format!(
                        "the stored Beam dev-tools template {template} was refused ({reason}); booting Beam's plain Ubuntu image instead"
                    ),
                );
                let removed: String = discard_failed_create(who, command, full_name, name);
                template.clear();
                fell_back_from_template = true;
                let removed_clause: String = if removed.is_empty() {
                    String::new()
                } else {
                    format!(";{removed}")
                };
                say_info_line_for(
                    who,
                    "beamCreate",
                    format!("the plain Beam image is retried for {full_name}{removed_clause}"),
                );
                continue;
            }
            if !answer.timed_out && is_account_quota_refusal(&answer) {
                let next: Result<QuotaNext, String> = handle_account_quota_refusal(
                    who,
                    command,
                    &answer,
                    full_name,
                    name,
                    allocation_vcpus,
                    tier,
                    quota_wait_seconds,
                    quota_retry_delay,
                    &mut quota_wait,
                );
                match next {
                    Ok(QuotaNext::Retry) => continue,
                    Ok(QuotaNext::Interrupted) => break,
                    Err(message) => return Err(message),
                }
            }
            if !answer.timed_out && is_capacity_refusal(&answer) {
                let removed: String = discard_failed_create(who, command, full_name, name);
                state_level_refusals
                    .push(format!("{tier}: {}{removed}", beam_failure_text(&answer)));
                say_info_line_for(
                    who,
                    "beamCreate",
                    format!(
                        "{tier} is unavailable for {full_name}; trying the next tier that cannot be interrupted"
                    ),
                );
                try_next_tier = true;
                break;
            }
            if !answer.timed_out && tier == "shared" && is_shared_size_refusal(&answer) {
                let removed: String = discard_failed_create(who, command, full_name, name);
                state_level_refusals
                    .push(format!("{tier}: {}{removed}", beam_failure_text(&answer)));
                say_info_line_for(
                    who,
                    "beamCreate",
                    format!("shared cannot take {full_name} at this size; trying performance"),
                );
                try_next_tier = true;
                break;
            }
            let failure_words: String = beam_failure_text(&answer);
            let reason: String = beam_create_reason(failure_words.as_str());
            let name_taken: bool = !answer.timed_out && is_name_taken_refusal(&answer);
            let removed: String = if name_taken {
                format!(" {}", create_may_stand_sentence(name))
            } else {
                discard_failed_create(who, command, full_name, name)
            };
            return Err(format!(
                "creating {name} failed on Beam's {tier} tier: {reason}.{removed}"
            ));
        }
        if try_next_tier {
            continue;
        }
        if who.asked_to_end() || made_tier.is_some() {
            break;
        }
    }
    return Ok((made, made_tier, state_level_refusals));
}
