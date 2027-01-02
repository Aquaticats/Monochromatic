//! What:
//!     Lists Beam's machines for a create's cleanup and removes what a failed create left.
//! Why:
//!     A create that fails or is stopped removes any machine of its name and words what became of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/machine-presence.ts: discardBeamMachine
//! // package/mvm/cli/src/backend/beam/create-failure.ts: discardFailedCreate, accountQuotaRefusalText
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and output streams.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     Cleanup reads the caller's environment and logs to its output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the Beam command and its listing call.
/// What:
///     `BeamCommand` holds the configured command,
///     `run_with` runs one call with a deadline,
///     and `list_timeout_ms()` is today's listing bound.
///     Their sibling is the delete call that uses its own deadline.
/// Why:
///     Cleanup reads the listing and deletes a machine with today's words and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBeam } from './backend/beam/runner.ts';
/// ```
use crate::beam::beam_destroy_answer::rm_timeout_ms;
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
    BeamCommand,
    list_timeout_ms,
    run_with,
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
    beam_failure_text,
    listing_machines,
    machine_is_running,
    unprefixed_name,
};
/// Import the Beam listing reader and its row type.
/// What:
///     `Machine` is one readable listing row,
///     and these helpers read a listing answer or one row's fields.
///     Their sibling is the create answer reader.
/// Why:
///     Cleanup counts running machines and looks for the exact full name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listBeamMachines } from './backend/beam/machine-presence.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::Machine;

/// Import the quota refusal wording.
/// What:
///     `account_quota_refusal_message` and `caller_prefix_of` build the processor-count sentence.
///     Their sibling is the quota wait that calls this cleanup.
/// Why:
///     A quota refusal names how many running machines stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { accountQuotaRefusalMessage } from './backend/beam-failure.ts';
/// ```
use crate::beam::beam_create_quota::{
    account_quota_refusal_message,
    caller_prefix_of,
};

/// Import the JavaScript trim and Beam masking helpers.
/// What:
///     `trim_javascript` trims as JavaScript does,
///     and `mask_beam_text` masks provider identifiers and addresses.
///     Their sibling is the combined failure words.
/// Why:
///     A failed delete quotes its words trimmed and masked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim());
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::mask_beam_text;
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
use monochromatic_javascript_text::trim_javascript;

/// Import the gone wait and the info-line writer.
/// What:
///     `wait_until_gone` waits for two listing reads to omit the machine,
///     and `say_info_line` prints today's logger line.
///     Their sibling is today's destroy.
/// Why:
///     Cleanup confirms a removal gone and logs the removal line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitUntilBeamGone } from './backend/beam/machine-presence.ts';
/// ```
use crate::beam::beam_destroy_waiting::wait_until_gone;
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

/// Import one Beam command answer.
/// What:
///     `ProgramAnswer` holds a call's exit status,
/// both streams and deadline flag.
///     Its sibling is the machine listing it is parsed into.
/// Why:
///     The delete's status and words decide whether the removal was confirmed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Read Beam's machine listing through the configured command.
/// What:
///     `fn read_listing_machines` runs one `beam vm list` call and answers its readable rows or failure text.
///     Its sibling is today's `listBeamMachines` caught into text.
/// Why:
///     Cleanup,
/// quota counting and quota refusal sentences all read the same listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function listBeamMachines() { return machinesFromListAnswer({ answer: await runBeam({ args: ['vm', 'list'], deadlineMs: 60_000 }) }); }
/// ```
fn read_listing_machines(
    who: &WhoAsked,
    command: &BeamCommand,
) -> Result<Vec<Machine>, String> {
    // What: Beam's listing answer, or the missing-program sentence.
    // Why:  both failures become today's caught error text.
    let answer: ProgramAnswer = run_with(who, command, &["vm", "list"], list_timeout_ms(who))?;
    return listing_machines(&answer);
}

/// Remove one Beam machine a failed create left,
/// if the listing holds it.
/// What:
///     `fn discard_beam_machine` lists Beam,
///     deletes the exact full name when listed,
///     waits for two gone reads and answers whether it removed one and why not when it failed.
///     Its sibling is today's `discardBeamMachine`.
/// Why:
///     Every failed or interrupted create calls this before it reports what it left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function discardBeamMachine({ fullName, rl }) { ... }
/// ```
fn discard_beam_machine(
    who: &WhoAsked,
    command: &BeamCommand,
    full_name: &str,
) -> (bool, String) {
    // What: the name without mvm's prefix, which the gone wait uses.
    // Why:  today's gone-wait sentence and destroy command name the short name.
    let name: &str = full_name.strip_prefix("mvm-").unwrap_or(full_name);
    // What: Beam's machines now, or the failure that kept them from being read.
    // Why:  an unread listing cannot say the name is absent.
    let machines: Vec<Machine> = match read_listing_machines(who, command) {
        Ok(found) => found,
        Err(detail) => {
            return (false, format!("the listing could not be read ({detail})"));
        }
    };
    // What: whether the listing holds the exact full name this create asked for.
    // Why:  only a listed machine is deleted.
    let mut present: bool = false;
    for machine in machines.iter() {
        if machine.full_name == full_name {
            present = true;
            break;
        }
    }
    if !present {
        return (false, String::new());
    }
    say_info_line_for(
        who,
        "beamCreate",
        format!("removing {full_name}, which the failed create left"),
    );
    // What: what `beam vm rm` answered, or the missing-program sentence.
    // Why:  a failed or unanswered delete is reported as an unconfirmed removal.
    let answer: ProgramAnswer =
        match run_with(who, command, &["vm", "rm", full_name], rm_timeout_ms(who)) {
            Ok(found) => found,
            Err(sentence) => return (false, sentence),
        };
    if answer.timed_out || answer.status != Some(0) {
        // What: both streams trimmed as JavaScript trims and masked.
        // Why:  no provider identifier or address may reach the sentence.
        let combined: String = format!("{}{}", answer.stderr, answer.stdout);
        let said: String = mask_beam_text(trim_javascript(combined.as_str()));
        let failure: String = if said.is_empty() {
            String::from("beam vm rm did not finish")
        } else {
            format!("beam vm rm did not finish: {said}")
        };
        return (false, failure);
    }
    // What: whether the gone wait confirmed the machine left Beam's listing.
    // Why:  a removal is not reported done until two reads omit it.
    return match wait_until_gone(who, command, name, full_name) {
        Ok(()) => (true, String::new()),
        Err(failure) => (false, failure),
    };
}

/// Build the clause a create appends about what became of its failed machine.
/// What:
///     `fn discard_failed_create(who, command, full_name, name)` removes any left machine and answers today's clause beginning with a space,
///     or empty text when the listing held none.
///     Its sibling is today's `discardFailedCreate`.
/// Why:
///     Every refusal sentence and interruption line names whether a machine was removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function discardFailedCreate({ fullName, name, rl }) { ... }
/// ```
pub(crate) fn discard_failed_create(
    who: &WhoAsked,
    command: &BeamCommand,
    full_name: &str,
    name: &str,
) -> String {
    let (removed, failure) = discard_beam_machine(who, command, full_name);
    if failure.is_empty() {
        if removed {
            return format!(" {full_name} was removed, so nothing is left billed.");
        }
        return String::new();
    }
    return format!(
        " Removing {full_name} also failed: {failure}. The machine may still stand and bill; run `mvm --backend beam list` to see the machines this backend holds, and `mvm --backend beam destroy {name}` to end it."
    );
}

/// Build the sentence of an account quota refusal with both processor counts.
/// What:
///     `fn account_quota_refusal_text(who, command, answer, full_name, name)` removes what the refusal left,
///     reads the listing for running counts and builds the full sentence.
///     Its sibling is today's `accountQuotaRefusalText`.
/// Why:
///     Both the immediate and deadline quota refusals name the account usage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function accountQuotaRefusalText({ answer, fullName, name, rl }) { ... }
/// ```
pub(crate) fn account_quota_refusal_text(
    who: &WhoAsked,
    command: &BeamCommand,
    answer: &ProgramAnswer,
    full_name: &str,
    name: &str,
) -> String {
    // What: Beam's masked refusal words.
    // Why:  the sentence quotes them as its reason.
    let reason: String = beam_failure_text(answer);
    // What: the caller's machine-name prefix.
    // Why:  the count under it is the caller's share.
    let prefix: String = caller_prefix_of(name);
    // What: what removing any machine this refusal left came to.
    // Why:  the sentence names it after the counts.
    let removed: String = discard_failed_create(who, command, full_name, name);
    // What: Beam's machine listing, or why it could not be counted.
    // Why:  an unread listing is named in the reason clause.
    let (machines, listing_failure) = match read_listing_machines(who, command) {
        Ok(found) => (found, String::new()),
        Err(detail) => (
            Vec::new(),
            format!("the machines could not be counted: {detail}"),
        ),
    };
    // What: running mvm machines in the account.
    // Why:  they are the ones holding processors.
    let mut running: usize = 0;
    // What: running machines whose unprefixed name begins the caller's prefix.
    // Why:  the sentence names the caller's own share.
    let mut under_caller_prefix: usize = 0;
    for machine in machines.iter() {
        if !machine_is_running(machine) {
            continue;
        }
        running += 1;
        let unprefixed: &str = unprefixed_name(machine);
        if unprefixed.starts_with(prefix.as_str()) {
            under_caller_prefix += 1;
        }
    }
    // What: the reason clause, with the listing failure appended when one stood.
    // Why:  today's sentence still quotes Beam's words first.
    let reason_clause: String = if listing_failure.is_empty() {
        reason
    } else {
        format!("{reason}; {listing_failure}")
    };
    return format!(
        "{}{removed}",
        account_quota_refusal_message(
            under_caller_prefix,
            name,
            prefix.as_str(),
            reason_clause.as_str(),
            running
        )
    );
}
