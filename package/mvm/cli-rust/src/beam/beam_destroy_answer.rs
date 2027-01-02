//! What:
//!     Answers `mvm --backend beam destroy <name>` from one Beam listing,
//!     one `beam vm rm` call,
//!     the gone reads,
//!     and the provider record today's wrapper removes afterwards,
//!     printing today's lines and exit status without starting Node.
//! Why:
//!     The plain case is a valid Beam name with no host folder,
//!     whose listing answer is complete,
//!     and whose delete answers within its own deadline.
//!     Every other case,
//!     such as `--all`,
//!     `--by`,
//!     a host folder,
//!     a verbose call or a name that another program would read differently,
//!     is handed over before anything changes on Beam or in a record.
//!
//! The order is today's TypeScript order:
//! `beamDestroy` lists Beam and matches the exact full name
//! (`package/mvm/cli/src/backend/beam/destroy-and-list.ts:178-185`),
//! asks for the templates when none matches (`:195`),
//! removes with `beam vm rm` and waits for two gone reads when one matches
//! (`:220-243`),
//! throws the no-machine sentence when neither a machine nor a folder stood
//! (`:255-260`),
//! and `processOwnedBackend.destroy` then removes a valid Beam record
//! (`package/mvm/cli/src/backend/end-with-process.ts:295-305`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/destroy-and-list.ts, machine-presence.ts,
//! // backend/end-with-process.ts and backend/provider-records.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The destroy's info lines,
/// logger checks,
/// records folder and deadlines come from the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import clap's parsed option values of the `destroy` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The optional name word and the `--all` and `--by` options were validated by clap and are read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import the JSON value type read from a template listing.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which refuses every unknown shape.
/// Why:
///     Today's template listing reader checks each row by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the Beam runner helpers shared with the listing command.
/// What:
///     `names_host` and `names_verbose` spot calls today's program handles differently,
///     `parse_beam_command` reads the configured command once,
///     `run_with` runs one call with a chosen deadline,
///     and `list_timeout_ms()` is today's listing bound.
///     Their sibling is the template listing and the delete call this module makes.
/// Why:
///     Every Beam call of a destroy uses the same configured command and today's words and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBeam } from './backend/beam/runner.ts';
/// ```
use crate::beam::beam_list_command::{
    list_timeout_ms,
    parse_beam_command,
    run_with,
};
/// Import more names from the shared module.
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import one Beam call's streams and status.
/// What:
///     `ProgramAnswer` carries a call's exit status,
/// streams and deadline flag.
///     Its sibling is the template listing and the delete answer this module reads.
/// Why:
///     Every Beam answer of a destroy is parsed or quoted by the same reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the machine listing reader shared with the listing command.
/// What:
///     `machines_from_list_answer` parses a machine listing answer into readable owned rows,
///     `beam_json` parses one Beam answer with today's failure sentences,
///     `ListFailure` says why a listing failed,
///     `Machine` is one readable row,
///     and `VM_PREFIX` is the prefix mvm adds to every name.
///     Their sibling is the display printer used only by `list`.
/// Why:
///     A destroy matches the exact full name and asks the same listing again until the machine is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machinesFromListAnswer } from './backend/beam/records.ts';
/// ```
use crate::beam::beam_list_reading::{
    ListFailure,
    beam_json,
    machines_from_list_answer,
};
/// Import more names from the shared module.
use crate::reading_words_and_printing::machine_listing_record::{
    Machine,
    VM_PREFIX,
};

/// Import the checks that decide whether the call is the plain case.
/// What:
///     `folder_stands` answers whether a host folder stands at the machine's path,
///     `home_folder` finds HOME,
///     `logging_differs_from_plain` spots another logger level or destination,
///     `machine_folder` builds the host folder path,
///     and `valid_beam_name` and `valid_record_name` check both name rules.
///     Their sibling is the answer flow that hands over on any unusual result.
/// Why:
///     Every such case is handed over before any Beam call or record change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateBeamName } from './backend/beam/config.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::{
    folder_stands,
    home_folder_for,
    logging_differs_from_plain_for,
    machine_folder,
    valid_beam_name,
    valid_record_name,
};

/// Import the provider-record removal today's wrapper runs after a confirmed destroy.
/// What:
///     `record_wants_removal` reads a valid Beam record,
///     and `remove_record` unlinks it and its temporary files.
///     Their sibling is the record writer that stays in TypeScript.
/// Why:
///     The destroy removes a standing Beam record only after the machine is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::files_and_records_of_this_computer::provider_record_removal::{
    record_wants_removal,
    remove_record,
};

/// Import the lines,
/// refusals and sentences today's destroy prints.
/// What:
///     `destroy_not_confirmed` names a destroy that could not confirm the machine gone,
///     `say_info_line` writes one logged line with its timestamp and flushes it,
///     `refused` builds a failure answer,
///     and `rm_failure_reason` words a failed or unanswered delete.
///     Their sibling is the answer itself,
/// which chooses which one to print.
/// Why:
///     Every printed byte outside the clock reading matches today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { destroyNotConfirmedMessage } from './backend/beam/machine-presence.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::{
    destroy_not_confirmed,
    refused,
    rm_failure_reason,
    say_info_line_for,
};

/// Import the gone wait that confirms the machine left Beam's listing.
/// What:
///     `wait_until_gone` reads the listing until two reads in a row find the full name absent
///     or today's deadline passes.
///     Its sibling is the single listing read the destroy makes before its delete.
/// Why:
///     The destroy returns and says the machine is destroyed only after that confirmation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitUntilBeamGone } from './backend/beam/machine-presence.ts';
/// ```
use crate::beam::beam_destroy_waiting::wait_until_gone;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
/// which this one becomes when destroy answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the provider-record folder finder shared with the listing command.
/// What:
///     `provider_records_dir_for` answers the trimmed `MVM_PROVIDER_RECORDS_DIR` override
///     or the folder under HOME,
/// and nothing when HOME names none.
///     Its sibling is the record reader that uses the folder.
/// Why:
///     An unresolvable folder is handed over before anything changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { providerRecordsDir } from './backend/provider-record-types.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records::provider_records_dir_for;

/// Import the borrowed path type of the host folder sentence.
/// What:
///     `PathBuf` owns a filesystem path.
///     Its sibling `Path` borrows one and `String` cannot join path segments.
/// Why:
///     The folder path is built once and named in today's no-machine sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PathBuf } from 'node:path';
/// ```
use std::path::PathBuf;

/// Longest one `beam vm rm` may take before mvm treats the delete as unconfirmed,
/// copied from `RM_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/machine-presence.ts:54`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RM_TIMEOUT_MS = 120_000;
/// ```
pub(crate) const RM_TIMEOUT_MS: u64 = 120_000;

/// Environment variable overriding `RM_TIMEOUT_MS`.
/// Holds milliseconds,
/// mirroring today's `RM_TIMEOUT_ENV` in `package/mvm/cli/src/backend/beam/machine-presence.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RM_TIMEOUT_ENV = 'MVM_BEAM_RM_TIMEOUT_MS';
/// ```
const RM_TIMEOUT_ENV: &str = "MVM_BEAM_RM_TIMEOUT_MS";

/// Read one delete's deadline from the environment or today's default.
/// What:
///     `pub(crate) fn rm_timeout_ms() -> u64`.
///     It answers the positive whole number `MVM_BEAM_RM_TIMEOUT_MS` holds,
///     or `RM_TIMEOUT_MS`.
///     Its sibling is today's `beamRmTimeoutMs`.
/// Why:
///     A test that cannot wait a real two minutes sets the bound to two seconds for both programs.
///     An invalid or missing value keeps today's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamRmTimeoutMs(): number { const configured = Math.trunc(Number(process.env.MVM_BEAM_RM_TIMEOUT_MS ?? '')); return Number.isFinite(configured) && configured > 0 ? configured : 120_000; }
/// ```
pub(crate) fn rm_timeout_ms(who: &WhoAsked) -> u64 {
    return crate::reading_words_and_printing::positive_milliseconds_from_the_environment::positive_milliseconds_for(who, RM_TIMEOUT_ENV, RM_TIMEOUT_MS);
}

/// Prefix of a Beam dev-tools template name,
/// copied from `BEAM_DEVTOOLS_TEMPLATE_PREFIX` in `package/mvm/cli/src/backend/beam/stored-image-names.ts:30`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_DEVTOOLS_TEMPLATE_PREFIX = 'mvm-dt-';
/// ```
const BEAM_DEVTOOLS_TEMPLATE_PREFIX: &str = "mvm-dt-";

/// Answer a `destroy` or `rm` call on the Beam backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String], who: &WhoAsked) -> SizesAnswer` reads the one name word,
///     hands over every form outside the plain case before any Beam call or output,
///     lists Beam to find the exact full name,
///     asks the template listing when no machine matches,
///     deletes with today's words and deadline,
///     waits for two gone reads,
///     removes a Beam provider record after a confirmed destroy,
///     and prints today's info lines,
/// refusal and status.
///     Its sibling is today's `runDestroy` with `beamDestroy` and `processOwnedBackend`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerBeamDestroy(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the one name word, or nothing for the `--all` form.
    // Why:  a sweep over every machine is not this module's plain case.
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: whether `--all` was written beside no name word.
    // Why:  today's destroyAll sweeps folders and names every failure differently.
    if matches.get_flag("all") {
        return SizesAnswer::HandOver;
    }
    // What: the `--by` reading, when one was written.
    // Why:  `--by id` refuses and `--by name` keeps today's option handling, which a hand-over gives.
    if matches.get_one::<String>("by").is_some() {
        return SizesAnswer::HandOver;
    }
    // What: whether the raw call names `--verbose` or `--host` before `--`.
    // Why:  today's verbose report and host-alias refusal are handed over before Beam starts.
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: whether today's logger would print debug lines or another destination.
    // Why:  this module prints only the plain stdout info lines.
    if logging_differs_from_plain_for(who) {
        return SizesAnswer::HandOver;
    }
    // What: whether the name is valid for Beam's machine rules and for the record path.
    // Why:  an invalid name changes nothing, and the record path is validated only after the destroy.
    if !valid_beam_name(name.as_str()) || !valid_record_name(name.as_str()) {
        return SizesAnswer::HandOver;
    }
    // What: the provider-record folder both today's wrapper and this module read.
    // Why:  an unresolvable folder is handed over before anything changes.
    let Some(records_dir) = provider_records_dir_for(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the home folder holding the host's `vms` directory.
    // Why:  the folder under the machine's name decides between the plain case and a hand-over.
    let Some(home) = home_folder_for(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the host folder this machine's name has.
    // Why:  a folder that stands there is today's folder-removal or local-machine case.
    let folder: PathBuf = machine_folder(home.as_path(), name.as_str());
    // What: whether a folder confidently stands at that path, or the probe cannot tell.
    // Why:  only a confidently absent folder is the plain case.
    if folder_stands(folder.as_path()) != Some(false) {
        return SizesAnswer::HandOver;
    }
    // What: the parsed Beam command words, or nothing when the variable is malformed.
    // Why:  a malformed variable is today's config refusal, printed after a hand-over before any output.
    let Some(command) = parse_beam_command(who) else {
        return SizesAnswer::HandOver;
    };
    // What: Beam's machine listing answer.
    // Why:  the exact full name decides whether anything is removed.
    let list_answer: ProgramAnswer =
        match run_with(who, &command, &["vm", "list"], list_timeout_ms(who)) {
            Ok(found) => found,
            Err(sentence) => return refused(sentence),
        };
    // What: the readable owned machines, or today's listing failure.
    // Why:  a failed or incomplete listing never decides that a name is free.
    let machines: Vec<Machine> = match machines_from_list_answer(&list_answer) {
        Ok(found) => found,
        Err(ListFailure::Failed {
            message,
        }) => return refused(message),
        Err(ListFailure::Incomplete {
            summary,
            ..
        }) => return refused(summary),
    };
    // What: the full name Beam knows this machine by.
    // Why:  today's matcher compares the full name exactly.
    let full_name: String = format!("{VM_PREFIX}{name}");
    // What: whether the listing holds any machine under that exact full name.
    // Why:  zero matches asks the templates, while one or more takes the delete path.
    let mut machine_found: bool = false;
    for machine in machines.iter() {
        if machine.full_name == full_name {
            machine_found = true;
            break;
        }
    }
    if !machine_found {
        // What: Beam's template listing answer.
        // Why:  a template name must be refused as a template, not as a missing machine.
        let template_answer: ProgramAnswer = match run_with(
            who,
            &command,
            &["vm", "template", "list"],
            list_timeout_ms(who),
        ) {
            Ok(found) => found,
            Err(sentence) => return refused(sentence),
        };
        // What: the parsed template listing value, or today's failure sentence.
        // Why:  today's parse names the operation `vm template list`.
        let parsed: Value = match beam_json(&template_answer, "vm template list") {
            Ok(value) => value,
            Err(message) => return refused(message),
        };
        // What: the template rows, or today's not-a-list refusal.
        // Why:  only a JSON list is a template listing.
        let rows = match parsed.as_array() {
            Some(found) => found,
            None => {
                return refused(String::from(
                    "the beam command for vm template list answered no list",
                ));
            }
        };
        // What: every template name the answer carries, in order.
        // Why:  today's reader checks every row before the name is looked up.
        let mut template_names: Vec<String> = Vec::with_capacity(rows.len());
        for row in rows {
            // What: the row's object fields, or today's malformed-row refusal.
            // Why:  a row that is not an object has no readable name.
            let Some(object) = row.as_object() else {
                return refused(String::from(
                    "the beam command for vm template list answered a record with no name",
                ));
            };
            // What: the row's name text, or today's malformed-row refusal.
            // Why:  every template row must carry a text name.
            let Some(text) = object.get("name").and_then(Value::as_str) else {
                return refused(String::from(
                    "the beam command for vm template list answered a record with no name",
                ));
            };
            template_names.push(text.to_owned());
        }
        if template_names.contains(name) {
            // What: the kind and the removal command today's sentence names for this template name.
            // Why:  dev-tools templates are removed by remove-image, every other template by remove-template.
            let (kind, remove_command): (&str, String) =
                if name.starts_with(BEAM_DEVTOOLS_TEMPLATE_PREFIX) {
                    (
                        "kept Beam dev-tools template",
                        format!("mvm --backend beam remove-image {name}"),
                    )
                } else {
                    (
                        "kept Beam run-commit template",
                        format!("mvm --backend beam remove-template {name}"),
                    )
                };
            return refused(format!(
                "the name {name} is a {kind}, not a machine: remove it with `{remove_command}`"
            ));
        }
        // What: today's info line saying the full name is no longer listed.
        // Why:  today's program logs it before the no-machine refusal.
        say_info_line_for(
            who,
            "beamDestroy",
            format!("no Beam machine is named {full_name} any more"),
        );
        // What: today's refusal when no machine matched and no folder stood.
        // Why:  the sentence names the exact folder path this host would keep.
        return refused(format!(
            "no mvm-managed Beam machine named {name}, and this host keeps no folder for it either: {} does not exist",
            folder.display()
        ));
    }
    // What: today's info line saying which full name is being destroyed.
    // Why:  today's program logs it before asking Beam to delete.
    say_info_line_for(who, "beamDestroy", format!("destroying {full_name}"));
    // What: what `beam vm rm` answered, or the missing-program sentence.
    // Why:  a failed or unanswered delete is reported with today's not-confirmed sentence.
    let remove_answer: ProgramAnswer = match run_with(
        who,
        &command,
        &["vm", "rm", full_name.as_str()],
        rm_timeout_ms(who),
    ) {
        Ok(found) => found,
        Err(sentence) => return refused(sentence),
    };
    if remove_answer.timed_out || remove_answer.status != Some(0) {
        return refused(destroy_not_confirmed(
            name.as_str(),
            rm_failure_reason(&remove_answer).as_str(),
        ));
    }
    // What: whether two reads in a row saw the machine gone before the wait ran out.
    // Why:  the destroy returns only after this confirmation.
    let waited: Result<(), String> =
        wait_until_gone(who, &command, name.as_str(), full_name.as_str());
    if let Err(message) = waited {
        return refused(message);
    }
    // What: today's info line saying the machine is destroyed.
    // Why:  today's program logs it just after the confirmation.
    say_info_line_for(
        who,
        "beamDestroy",
        format!("VM {name} destroyed: Beam's listing no longer names {full_name}"),
    );
    // What: whether a valid provider record of this backend stands under the name.
    // Why:  today's wrapper reads the record after the destroy and removes only a Beam record.
    if record_wants_removal(records_dir.as_path(), name.as_str(), "beam") {
        match remove_record(records_dir.as_path(), name.as_str()) {
            Ok(()) => {}
            Err(error) => return refused(format!("{error}")),
        }
    }
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: String::new(),
        status: 0,
    };
}
