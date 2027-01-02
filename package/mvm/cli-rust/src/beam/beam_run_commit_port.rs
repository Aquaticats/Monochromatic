//! What:
//!     Answers the run-commit core's template and machine questions through Beam.
//! Why:
//!     A run lists the templates it may start from,
//!     saves its running machine under the run's template name after setup,
//!     replaces a kept template by removing it,
//!     and asks whether its machine still stands after a pull fails.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/run-commit-port.ts (listTemplates, createTemplate, removeTemplate, machineGoneAfterPull)
//! // package/mvm/cli/src/backend/beam/run-commit-template.ts (listBeamTemplates, createBeamTemplate, removeBeamTemplate)
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and output streams.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     Every port call starts Beam with the caller's environment and logs to its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Failure words and a machine's reason are trimmed as today's program trims them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim());
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the Beam runner and its listing bound.
/// What:
///     `BeamCommand` carries the configured executable and leading words,
///     `run_with` runs one call with a chosen deadline,
///     and `LIST_TIMEOUT_MS` is today's sixty-second listing bound.
///     Their sibling is the template deadlines in the create text module.
/// Why:
///     Every port call asks Beam with the same configured command and words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBeam } from './backend/beam/runner.ts';
/// ```
use crate::beam::beam_list_command::{
    BeamCommand,
    LIST_TIMEOUT_MS,
    run_with,
};

/// Import today's template deadlines.
/// What:
///     `TEMPLATE_LIST_TIMEOUT_MS` bounds one template listing and `TEMPLATE_TIMEOUT_MS` one template save or removal.
///     Their sibling is the machine listing bound above.
/// Why:
///     A listing,
/// save and removal each keep their own time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEMPLATE_TIMEOUT_MS = 300_000;
/// ```
use crate::beam::beam_create_text::{
    TEMPLATE_LIST_TIMEOUT_MS,
    TEMPLATE_TIMEOUT_MS,
};

/// Import the template listing reader.
/// What:
///     `parse_template_list` reads one listing answer into its rows,
///     refusing a non-list or a row without a text name.
///     Its sibling is the machine listing reader below.
/// Why:
///     The names this port lists are read from these rows in listing order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listBeamTemplateRecords } from './backend/beam/stored-image-store.ts';
/// ```
use crate::beam::beam_create_template_reading::parse_template_list;

/// Import the machine listing reader.
/// What:
///     `machines_from_list_answer` reads owned machines or a failure,
///     and `Machine` is one readable row with its reason.
///     Their sibling is the template reader above.
/// Why:
///     The gone answer reads the same listing today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listBeamMachines } from './backend/beam/machine-presence.ts';
/// ```
use crate::beam::beam_list_reading::machines_from_list_answer;

/// Import one Beam answer.
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the displayed machine record and its name prefix.
/// What:
///     `Machine` is one readable row from a listing and `VM_PREFIX` is `mvm-`.
///     Their sibling is the listing reader above.
/// Why:
///     The gone answer matches a listed machine by its full name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listBeamMachines } from './backend/beam/machine-presence.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::{
    Machine,
    VM_PREFIX,
};

/// Import the masking of provider identifiers and addresses.
/// What:
///     `mask_beam_text` replaces address-shaped and identifier-shaped tokens.
///     Its sibling is the formatter that quotes its result.
/// Why:
///     No identifier or address reaches a failure sentence or gone reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskBeamText } from './backend/beam-command-runner.ts';
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::mask_beam_text;

/// Import the info line writer.
/// What:
///     `say_info_line` writes one logged line with its tag and moment.
///     Its sibling is the refusal answer builders in the same module.
/// Why:
///     A save and a removal say what they are about to do before Beam is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // rl.info(`saving the Beam template ${templateName}`);
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::say_info_line_for;

/// Why a provider's machine is gone,
/// in the words the gone sentence uses,
/// or that it still stands.
/// What:
///     `MachineGoneReason` is `Because` with its words,
///     `SpotTakenBack`,
/// or `Unknown`;
///     `MachinePresence` adds `StillStands`.
///     Their sibling is today's `RunCommitMachineGoneReason` plus its sentinel.
/// Why:
///     The core answers a failed pull with a reason,
/// or keeps the machine's failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MachineGone = RunCommitMachineGoneReason | typeof MACHINE_STILL_STANDS;
/// ```
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the Rust run-commit core will ask this port piece; its tests call it until then"
    )
)]
pub(crate) enum MachinePresence {
    /// Today's program asked and the machine still exists.
    StillStands,
    /// The machine is gone,
    /// for the reason inside.
    Gone {
        /// Why Beam says the machine is gone.
        reason: MachineGoneReason,
    },
}

/// Why a machine Beam no longer runs was ended.
/// What:
///     `Because` carries the words today's sentence uses,
///     `SpotTakenBack` says the provider took it back,
///     and `Unknown` says no reason is known.
///     Their sibling is `MachinePresence` above.
/// Why:
///     The gone sentence names the reason in these shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunCommitMachineGoneReason = { kind: 'because'; words: string } | { kind: 'spot-taken-back' } | { kind: 'unknown' };
/// ```
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the Rust run-commit core will ask this port piece; its tests call it until then"
    )
)]
pub(crate) enum MachineGoneReason {
    /// Beam reported a reason,
    /// already masked.
    Because {
        /// The words the gone sentence uses after `is gone because`.
        words: String,
    },
    /// Beam took the spot machine back itself.
    SpotTakenBack,
    /// Beam gave no reason worth naming.
    Unknown,
}

/// Format one failed template command's masked words.
/// What:
///     `fn template_failure_text` joins both streams trimmed and masked,
///     naming the operation and a deadline or exit status.
///     Its sibling is today's `templateFailureText`.
/// Why:
///     A refused or stuck save or removal prints today's exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function templateFailureText({ answer, what }) { ... }
/// ```
fn template_failure_text(
    what: &str,
    answer: &ProgramAnswer,
) -> String {
    // What: both streams joined in today's order and JavaScript-trimmed.
    // Why:  the sentence quotes the command's words trimmed as today.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    // What: the masked words, empty when the command said nothing.
    // Why:  no identifier or address may reach the sentence.
    let said: String = mask_beam_text(trim_javascript(combined.as_str()));
    if answer.timed_out {
        if said.is_empty() {
            return format!("the beam command for {what} did not finish before its deadline");
        }
        return format!(
            "the beam command for {what} did not finish before its deadline; it said: {said}"
        );
    }
    // What: the status as JavaScript prints it, `undefined` when a signal ended the command.
    // Why:  today's template interpolates `String(undefined)` in that case.
    let status_text: String = match answer.status {
        Some(code) => format!("{code}"),
        None => String::from("undefined"),
    };
    if said.is_empty() {
        return format!("the beam command for {what} exited {status_text}");
    }
    return format!("the beam command for {what} exited {status_text}: {said}");
}

/// List the template names this account holds,
/// in the order Beam lists them.
/// What:
///     `pub(crate) fn list_templates(who: &WhoAsked, command: &BeamCommand)` runs one `beam vm template list` call
///     with the listing deadline and reads each row's name,
/// removing nothing.
///     Its sibling is today's `listTemplates` port member.
/// Why:
///     The core chooses the run's template from this list and today applies
///     no age rule to a kept run-commit template when listing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listTemplates() { return (await listBeamTemplateRecords()).map((r) => r.name); }
/// ```
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the Rust run-commit core will ask this port piece; its tests call it until then"
    )
)]
pub(crate) fn list_templates(
    who: &WhoAsked,
    command: &BeamCommand,
) -> Result<Vec<String>, String> {
    // What: the template listing answer, or the missing-program sentence.
    // Why:  a listing that cannot start is today's failure sentence.
    let answer: ProgramAnswer = run_with(
        who,
        command,
        &["vm", "template", "list"],
        TEMPLATE_LIST_TIMEOUT_MS,
    )?;
    // What: every template row the answer carries.
    // Why:  the core reads the names in listing order.
    let records = parse_template_list(&answer)?;
    // What: the row names, in order.
    // Why:  a kept template of any age is listed here, as today.
    let mut names: Vec<String> = Vec::with_capacity(records.len());
    for record in records.iter() {
        names.push(record.name.clone());
    }
    return Ok(names);
}

/// Save one running machine as the named template.
/// What:
///     `pub(crate) fn create_template(who: &WhoAsked, command: &BeamCommand)` runs one `beam vm template create` call with the full machine name,
/// the template name and,
/// when worktree words are given,
/// the description `mvm worktree <words>`.
///     Its sibling is today's `createTemplate` port member.
/// Why:
///     After setup the core saves the machine so the next run boots from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function createTemplate({ machineName, templateName, worktree }) { await createBeamTemplate({ ...(worktree === undefined ? {} : { description: `mvm worktree ${worktree}` }), machineName, templateName }); }
/// ```
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the Rust run-commit core will ask this port piece; its tests call it until then"
    )
)]
pub(crate) fn create_template(
    who: &WhoAsked,
    command: &BeamCommand,
    machine_name: &str,
    template_name: &str,
    worktree: Option<&str>,
) -> Result<(), String> {
    say_info_line_for(
        who,
        "createBeamTemplate",
        format!("saving the Beam template {template_name}"),
    );
    // What: the full machine name Beam knows the machine by.
    // Why:  Beam saves the machine under its own name with the prefix.
    let full_name: String = format!("{VM_PREFIX}{machine_name}");
    // What: the call's own words, owned so the description can join them.
    // Why:  the save asks for the machine, the template and the description.
    let mut words: Vec<String> = vec![
        String::from("vm"),
        String::from("template"),
        String::from("create"),
        full_name.clone(),
        template_name.to_owned(),
    ];
    if let Some(worktree_words) = worktree {
        words.push(String::from("--description"));
        words.push(format!("mvm worktree {worktree_words}"));
    }
    // What: the same words borrowed for the runner.
    // Why:  the runner takes borrowed words as today's call passes them.
    let mut borrowed: Vec<&str> = Vec::with_capacity(words.len());
    for word in words.iter() {
        borrowed.push(word.as_str());
    }
    let answer: ProgramAnswer = run_with(who, command, borrowed.as_slice(), TEMPLATE_TIMEOUT_MS)?;
    if answer.timed_out || answer.status != Some(0) {
        return Err(template_failure_text(
            format!("saving template {template_name} from {full_name}").as_str(),
            &answer,
        ));
    }
    return Ok(());
}

/// Remove one template this account holds.
/// What:
///     `pub(crate) fn remove_template(who: &WhoAsked, command: &BeamCommand)` runs one `beam vm template rm` call with the template deadline.
///     Its sibling is today's `removeTemplate` port member.
/// Why:
///     The core removes the old template before saving its replacement,
///     and discards a template saved from a run without a finished command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function removeTemplate({ templateName }) { await removeBeamTemplate({ name: templateName }); }
/// ```
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the Rust run-commit core will ask this port piece; its tests call it until then"
    )
)]
pub(crate) fn remove_template(
    who: &WhoAsked,
    command: &BeamCommand,
    template_name: &str,
) -> Result<(), String> {
    say_info_line_for(
        who,
        "removeBeamTemplate",
        format!("removing the Beam template {template_name}"),
    );
    let answer: ProgramAnswer = run_with(
        who,
        command,
        &["vm", "template", "rm", template_name],
        TEMPLATE_TIMEOUT_MS,
    )?;
    if answer.timed_out || answer.status != Some(0) {
        return Err(template_failure_text(
            format!("removing template {template_name}").as_str(),
            &answer,
        ));
    }
    return Ok(());
}

/// Turn one listed machine's reason into the gone reason today's port answers.
/// What:
///     `fn gone_reason_of` trims the reason as JavaScript trims it,
///     answers `Unknown` for none,
/// `SpotTakenBack` for `preempted`,
///     and `Because` with the masked reason otherwise.
///     Its sibling is today's `beamMachineGoneReason`.
/// Why:
///     A machine Beam stopped is gone for the run,
/// for the reason Beam gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function goneReasonOf(machine) { ... }
/// ```
fn gone_reason_of(machine: &Machine) -> MachineGoneReason {
    // What: the reason text trimmed as JavaScript trims it.
    // Why:  a whitespace-only reason is no reason, as today.
    let trimmed: &str = trim_javascript(machine.reason.as_deref().unwrap_or(""));
    if trimmed.is_empty() {
        return MachineGoneReason::Unknown;
    }
    if trimmed == "preempted" {
        return MachineGoneReason::SpotTakenBack;
    }
    return MachineGoneReason::Because {
        words: format!("Beam reported {}", mask_beam_text(trimmed)),
    };
}

/// Ask once whether a machine still stands after a pull from it failed.
/// What:
///     `pub(crate) fn machine_gone_after_pull(who: &WhoAsked, command: &BeamCommand)` reads Beam's listing once:
///     a machine named running or starting still stands,
///     an absent machine is gone for no known reason,
///     another named state is gone for its reason,
///     and a listing that cannot be read still stands.
///     Its sibling is today's `machineGoneAfterPull` port member.
/// Why:
///     The core keeps a failed pull's failures while the machine stands,
///     and answers the gone reason when Beam says it is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function machineGoneAfterPull(name) { const r = await resolveBeamMachineAfterClientGone({ fullName: fullBeamNameOf(name) }); return r.machineGone ? (r.reason ?? { kind: 'unknown' }) : MACHINE_STILL_STANDS; }
/// ```
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the Rust run-commit core will ask this port piece; its tests call it until then"
    )
)]
pub(crate) fn machine_gone_after_pull(
    who: &WhoAsked,
    command: &BeamCommand,
    name: &str,
) -> MachinePresence {
    // What: the full machine name Beam lists the machine under.
    // Why:  the listing is matched by that exact name.
    let full_name: String = format!("{VM_PREFIX}{name}");
    // What: the listing answer, or still stands when it cannot be read.
    // Why:  today's port answers still stands for an unread listing.
    let Ok(answer) = run_with(who, command, &["vm", "list"], LIST_TIMEOUT_MS) else {
        return MachinePresence::StillStands;
    };
    // What: the readable machines, or still stands when the answer cannot be read.
    // Why:  a failed or incomplete listing says neither gone nor standing.
    let Ok(machines) = machines_from_list_answer(&answer) else {
        return MachinePresence::StillStands;
    };
    // What: the machine this run asked about, when the listing holds it.
    // Why:  only running or starting keep the command alive.
    let mut listed: Option<&Machine> = None;
    for machine in machines.iter() {
        if machine.full_name == full_name {
            listed = Some(machine);
            break;
        }
    }
    return match listed {
        Some(machine) if machine.status == "running" || machine.status == "starting" => {
            MachinePresence::StillStands
        }
        Some(machine) => MachinePresence::Gone {
            reason: gone_reason_of(machine),
        },
        None => MachinePresence::Gone {
            reason: MachineGoneReason::Unknown,
        },
    };
}

/// Controls for the port piece against today's TypeScript port.
#[cfg(test)]
#[path = "beam_run_commit_port_tests.rs"]
mod tests;
