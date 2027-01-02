//! What:
//!     Answers `mvm --backend beam remove-template <name>` from Beam's template
//!     and machine listings,
//!     one `beam vm template rm` call with today's deadline,
//!     and a second template listing that confirms the template went,
//!     printing today's lines and exit status without starting Node.
//! Why:
//!     The command removes a kept Beam run-commit template only when Beam lists the name,
//!     the name is not an mvm dev-tools template,
//!     and no listed mvm machine names it as the template it booted from.
//!     Every other form is refused in today's words or handed over before Beam is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/remove-template.ts and run-commit-template.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and output streams.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The removal reads its logger setting,
/// Beam command and limits from the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import clap's parsed option values of the `remove-template` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The one name word was validated by clap and is read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's failure sentences quote the command's words after JavaScript trimmed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim());
/// ```
use monochromatic_javascript_text::trim_javascript;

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

/// Import the configured Beam command and its listing deadline.
/// What:
///     `parse_beam_command` reads the variable once,
///     `run_with` runs one call with a chosen deadline,
///     and `list_timeout_ms()` bounds one listing call.
///     Their sibling is the machine listing parser this module also uses.
/// Why:
///     Every Beam call of a removal uses the same words and limits as today's program.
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
/// Import the Beam runner helpers shared with the listing and destroy commands.
/// What:
///     `names_host` and `names_verbose` spot calls today's program handles differently,
///     `parse_beam_command` reads the configured command once,
///     and `run_with` runs one call with a chosen deadline.
///     Their sibling is the machine listing parser this module also uses.
/// Why:
///     Every Beam call of a removal uses the same configured command,
///     words and limits as today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBeam } from './backend/beam/runner.ts';
/// ```
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the Beam machine listing reader.
/// What:
///     `machines_from_list_answer` parses a machine listing answer into owned rows,
///     `beam_json` parses one Beam answer with today's failure sentences,
///     and `ListFailure` says why a listing failed.
///     Their sibling is the display printer used only by `list`.
/// Why:
///     A removal refuses while a listed machine names the template or stands under the typed name.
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
/// Import the machine listing reader shared with the listing command.
/// What:
///     `machines_from_list_answer` parses a machine listing answer into owned rows,
///     `beam_json` parses one Beam answer with today's failure sentences,
///     `ListFailure` says why a listing failed,
///     `Machine` is one readable row,
///     and `VM_PREFIX` is the prefix mvm adds to every name.
///     Their sibling is the display printer used only by `list`.
/// Why:
///     A removal refuses while a listed machine names the template or stands under the typed name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { machinesFromListAnswer } from './backend/beam/records.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::{
    Machine,
    VM_PREFIX,
};

/// Import the checks that decide whether today's logger would speak differently.
/// What:
///     `logging_differs_from_plain` spots another logger level or destination.
///     Its sibling is the host alias check in the Beam runner.
/// Why:
///     Debug lines and another destination belong to today's logger,
/// so such a call is handed over before Beam is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.env.MONOCHROMATIC_VERBOSE === 'true' || ['off', 'stderr'].includes(process.env.MONOCHROMATIC_LOG_CONSOLE ?? '');
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::logging_differs_from_plain_for;

/// Import the lines and refusals today's program prints.
/// What:
///     `say_info_line` writes one logged line with its timestamp and flushes it,
///     and `refused` builds a failure answer.
///     Their sibling is the answer itself,
/// which chooses which one to print.
/// Why:
///     Every printed byte outside the clock reading matches today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // console.log(`[info] [${new Date().toISOString()}] [mvm] [tag] message`); console.error(`mvm: ${message}`);
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::{
    refused,
    say_info_line_for,
};

/// Import one Beam call's streams and status.
/// What:
///     `ProgramAnswer` carries a call's exit status,
/// streams and deadline flag.
///     Its sibling is the parsed listing or removal answer this module reads.
/// Why:
///     Every Beam answer of a removal is parsed or quoted by the same reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the masking of provider identifiers and addresses.
/// What:
///     `mask_beam_text` replaces address-shaped and identifier-shaped tokens and bounds long output.
///     Its sibling is the parser that quotes its result in failure sentences.
/// Why:
///     No identifier or address may reach today's error line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskBeamText } from './backend/beam-command-runner.ts';
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::mask_beam_text;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
/// which this one becomes when remove-template answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Longest one template removal may take before mvm stops it,
/// copied from `TEMPLATE_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/run-commit-template.ts:44`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEMPLATE_TIMEOUT_MS = 300_000;
/// ```
const TEMPLATE_TIMEOUT_MS: u64 = 300_000;

/// Prefix of a Beam dev-tools template name,
/// copied from `BEAM_DEVTOOLS_TEMPLATE_PREFIX` in `package/mvm/cli/src/backend/beam/stored-image-names.ts:30`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_DEVTOOLS_TEMPLATE_PREFIX = 'mvm-dt-';
/// ```
const BEAM_DEVTOOLS_TEMPLATE_PREFIX: &str = "mvm-dt-";

/// Longest Beam template name mvm may pass,
/// copied from `BEAM_FULL_NAME_MAX_CHARS` in `package/mvm/cli/src/backend/machine-name-rules.ts:16`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_FULL_NAME_MAX_CHARS = 24;
/// ```
const BEAM_TEMPLATE_NAME_MAX_CHARS: usize = 24;

/// Whether every character is allowed in a Beam template name.
/// What:
///     `fn is_template_name_char` checks ASCII letters,
///     digits and hyphens.
///     Its sibling is the whole-name validator that calls it.
/// Why:
///     Today's template-name rule allows exactly those characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHostnameChar = (c) => /[A-Za-z0-9-]/.test(c);
/// ```
fn is_template_name_char(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '-';
}

/// Answer today's refusal for one Beam template name,
/// or nothing when it is valid.
/// What:
///     `fn template_name_error` checks a non-empty name of at most 24 UTF-16 code units,
///     no leading or trailing hyphen,
///     and only letters,
///     digits and hyphens.
///     Its sibling is the listing check that decides a template exists.
/// Why:
///     An invalid name is refused in today's words before any Beam call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateBeamTemplateName(name) { if (name.length === 0) throw new Error('invalid template name: must not be empty'); if (name.length > 24) throw new Error(`invalid template name "${name}": template name exceeds 24 characters`); if (name.startsWith('-') || name.endsWith('-')) throw new Error(`invalid template name "${name}": must not start or end with a hyphen`); for (const c of name) if (!isHostnameChar(c)) throw new Error(`invalid template name "${name}": only letters, digits, and hyphens are allowed for Beam template names`); }
/// ```
fn template_name_error(name: &str) -> Option<String> {
    if name.is_empty() {
        return Some(String::from("invalid template name: must not be empty"));
    }
    if name.encode_utf16().count() > BEAM_TEMPLATE_NAME_MAX_CHARS {
        return Some(format!(
            "invalid template name \"{name}\": template name exceeds {BEAM_TEMPLATE_NAME_MAX_CHARS} characters"
        ));
    }
    if name.starts_with('-') || name.ends_with('-') {
        return Some(format!(
            "invalid template name \"{name}\": must not start or end with a hyphen"
        ));
    }
    for character in name.chars() {
        if !is_template_name_char(character) {
            return Some(format!(
                "invalid template name \"{name}\": only letters, digits, and hyphens are allowed for Beam template names"
            ));
        }
    }
    return None;
}

/// Read every template name a `beam vm template list` answer carries.
/// What:
///     `fn template_names_from_answer` parses today's JSON answer,
///     requires a list,
///     and reads each row's text name.
///     Its sibling is today's `listBeamTemplates` and `listBeamTemplateRecords` pair.
/// Why:
///     The here-listed check and the after-removal check share this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listBeamTemplates(answer) { const parsed = parseBeamJson({ answer, what: 'vm template list' }); if (!Array.isArray(parsed)) throw new Error('the beam command for vm template list answered no list'); return parsed.map((row) => { if (!isRecord(row) || typeof row.name !== 'string') throw new Error('the beam command for vm template list answered a record with no name'); return row.name; }); }
/// ```
fn template_names_from_answer(answer: &ProgramAnswer) -> Result<Vec<String>, String> {
    // What: the parsed JSON template listing, or today's failure sentence.
    // Why:  today's parse names the operation `vm template list`.
    let parsed: Value = beam_json(answer, "vm template list")?;
    // What: the template rows, or today's not-a-list refusal.
    // Why:  only a JSON list is a template listing.
    let rows = match parsed.as_array() {
        Some(found) => found,
        None => {
            return Err(String::from(
                "the beam command for vm template list answered no list",
            ));
        }
    };
    // What: every template name the answer carries, in order.
    // Why:  today's reader checks every row before the name is looked up.
    let mut names: Vec<String> = Vec::with_capacity(rows.len());
    for row in rows {
        // What: the row's object fields, or today's malformed-row refusal.
        // Why:  a row that is not an object has no readable name.
        let Some(object) = row.as_object() else {
            return Err(String::from(
                "the beam command for vm template list answered a record with no name",
            ));
        };
        // What: the row's name text, or today's malformed-row refusal.
        // Why:  every template row must carry a text name.
        let Some(text) = object.get("name").and_then(Value::as_str) else {
            return Err(String::from(
                "the beam command for vm template list answered a record with no name",
            ));
        };
        names.push(text.to_owned());
    }
    return Ok(names);
}

/// Build today's refusal when `beam vm template rm` fails or never answers.
/// What:
///     `fn removal_failure` masks both streams,
///     names the template operation and words a timeout or exit status.
///     Its sibling is today's `templateFailureText` in `run-commit-template.ts:51-66`.
/// Why:
///     A refused or stuck removal prints today's exact sentence and keeps the template.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function templateFailureText({ answer, what }) { const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim()); if (answer.timedOut) return `the beam command for ${what} did not finish before its deadline${said === '' ? '' : `; it said: ${said}`}`; return `the beam command for ${what} exited ${String(answer.status)}${said === '' ? '' : `: ${said}`}`; }
/// ```
fn removal_failure(
    name: &str,
    answer: &ProgramAnswer,
) -> String {
    // What: both streams joined in today's order and JavaScript-trimmed.
    // Why:  the sentence quotes the command's words from the two streams masked.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    // What: the masked words, empty when the command said nothing.
    // Why:  no identifier or address may reach the sentence.
    let said: String = mask_beam_text(trim_javascript(combined.as_str()));
    // What: the operation named inside today's sentence.
    // Why:  today's error says which template's removal failed.
    let what: String = format!("removing template {name}");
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

/// The name without mvm's prefix,
/// as destroy's refusal names it.
/// What:
///     `fn unprefixed_name` strips `mvm-` when present and keeps another name whole.
///     Its sibling is today's `unprefixedMachineName` in `remove-template.ts:37-43`.
/// Why:
///     The destroy command a refusal points at takes the unprefixed name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unprefixedMachineName = (fullName) => fullName.startsWith('mvm-') ? fullName.slice(4) : fullName;
/// ```
fn unprefixed_name(full_name: &str) -> String {
    return match full_name.strip_prefix(VM_PREFIX) {
        Some(stripped) => stripped.to_owned(),
        None => full_name.to_owned(),
    };
}

/// Answer a `remove-template` call on the Beam backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches, raw_words, who)` reads the one name word,
///     hands over a verbose or unusual logger call before Beam is asked,
///     refuses an invalid template name in today's words,
///     asks Beam for its templates and machines,
///     refuses a missing,
///     dev-tools,
///     machine-named or still-used template,
///     removes the template with today's deadline,
///     asks Beam for its templates again,
///     and prints today's info lines and status.
///     Its sibling is today's `beamRemoveCommitTemplate` and `removeBeamTemplate`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerBeamRemoveTemplate(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the one name word clap parsed for remove-template.
    // Why:  a call without it is refused by clap before this module runs.
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: whether the raw call names `--verbose` or `--host` before `--`.
    // Why:  today's verbose failure report and host-alias refusal are handed over before Beam starts.
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: whether today's logger would print debug lines or another destination.
    // Why:  this module prints only the plain stdout info lines.
    if logging_differs_from_plain_for(who) {
        return SizesAnswer::HandOver;
    }
    // What: today's worded refusal for an invalid template name, or nothing when it is valid.
    // Why:  an invalid name changes nothing and asks Beam nothing.
    if let Some(message) = template_name_error(name.as_str()) {
        return refused(message);
    }
    // What: the parsed Beam command words, or nothing when the variable is malformed.
    // Why:  a malformed variable is today's config refusal, printed after a hand-over before any output.
    let Some(command) = parse_beam_command(who) else {
        return SizesAnswer::HandOver;
    };
    // What: Beam's machine listing answer.
    // Why:  a listed machine using the template or standing under the typed name stops the removal.
    let machine_answer: ProgramAnswer =
        match run_with(who, &command, &["vm", "list"], list_timeout_ms(who)) {
            Ok(found) => found,
            Err(sentence) => return refused(sentence),
        };
    // What: Beam's template listing answer.
    // Why:  only a name Beam lists is a template this account holds.
    let template_answer: ProgramAnswer = match run_with(
        who,
        &command,
        &["vm", "template", "list"],
        list_timeout_ms(who),
    ) {
        Ok(found) => found,
        Err(sentence) => return refused(sentence),
    };
    // What: the readable owned machines, or today's listing failure.
    // Why:  a failed or incomplete listing never decides that a template is unused or free.
    let machines: Vec<Machine> = match machines_from_list_answer(&machine_answer) {
        Ok(found) => found,
        Err(ListFailure::Failed {
            message,
        }) => return refused(message),
        Err(ListFailure::Incomplete {
            summary,
            ..
        }) => return refused(summary),
    };
    // What: every template name Beam listed, or today's failure sentence.
    // Why:  today's parser checks every row before the typed name is looked up.
    let templates: Vec<String> = match template_names_from_answer(&template_answer) {
        Ok(found) => found,
        Err(message) => return refused(message),
    };
    // What: the full machine name a machine under the typed name would carry.
    // Why:  today's missing-template branch matches either the prefixed or the exact name.
    let prefixed_name: String = format!("{VM_PREFIX}{name}");
    // What: whether this typed name is an mvm dev-tools template name.
    // Why:  dev-tools templates are refused and removed by remove-image instead.
    let is_devtools: bool = name.starts_with(BEAM_DEVTOOLS_TEMPLATE_PREFIX);
    // What: whether Beam's template listing names the typed template.
    // Why:  only a template this account holds may be removed.
    let mut listed: bool = false;
    for template in templates.iter() {
        if template.as_str() == name.as_str() {
            listed = true;
            break;
        }
    }
    if !listed {
        if is_devtools {
            return refused(format!(
                "no kept run-commit template named {name} exists on Beam: the name is an mvm dev-tools template, so nothing was removed; remove it with `mvm --backend beam remove-image {name}`"
            ));
        }
        // What: the machine standing under the typed name, if any.
        // Why:  a machine name is refused as not a template and its ending command named.
        let mut standing: Option<&Machine> = None;
        for machine in machines.iter() {
            if machine.full_name.as_str() == prefixed_name.as_str()
                || machine.full_name.as_str() == name.as_str()
            {
                standing = Some(machine);
                break;
            }
        }
        if let Some(machine) = standing {
            return refused(format!(
                "no kept run-commit template named {name} exists on Beam: a machine named {} stands instead, not a run-commit template, so nothing was removed; end that machine with `mvm --backend beam destroy {}`",
                machine.full_name,
                unprefixed_name(machine.full_name.as_str())
            ));
        }
        return refused(format!(
            "no kept run-commit template named {name} exists on Beam; nothing was removed"
        ));
    }
    if is_devtools {
        return refused(format!(
            "the Beam template {name} is an mvm dev-tools template, not a run-commit template: nothing was removed; remove it with `mvm --backend beam remove-image {name}`"
        ));
    }
    // What: the machines that booted from this template.
    // Why:  today's program refuses to remove a template a standing machine still names.
    let mut users: Vec<&Machine> = Vec::new();
    for machine in machines.iter() {
        if machine.template_name.as_deref() == Some(name.as_str())
            || machine.template_name.as_deref() == Some(prefixed_name.as_str())
        {
            users.push(machine);
        }
    }
    if !users.is_empty() {
        // What: full names of the using machines, joined for the refusal.
        // Why:  today's sentence names every machine still using the template.
        let mut full_names: Vec<String> = Vec::with_capacity(users.len());
        for machine in users.iter() {
            full_names.push(machine.full_name.clone());
        }
        // What: the singular or plural word today's sentence ends with.
        // Why:  one machine reads `that machine`, several read `those machines`.
        let machines_word: &str = if users.len() == 1 {
            "that machine"
        } else {
            "those machines"
        };
        return refused(format!(
            "the run-commit template {name} is still used by Beam machine(s) {}: nothing was removed; end {machines_word} with `mvm --backend beam destroy <name>` first",
            full_names.join(", ")
        ));
    }
    // What: today's info line saying which template is about to be removed.
    // Why:  today's `removeBeamTemplate` logs it before asking Beam to remove.
    say_info_line_for(
        who,
        "removeBeamTemplate",
        format!("removing the Beam template {name}"),
    );
    // What: what `beam vm template rm` answered, or the missing-program sentence.
    // Why:  a refused or unanswered removal prints today's failure and keeps the template.
    let remove_answer: ProgramAnswer = match run_with(
        who,
        &command,
        &["vm", "template", "rm", name.as_str()],
        TEMPLATE_TIMEOUT_MS,
    ) {
        Ok(found) => found,
        Err(sentence) => return refused(sentence),
    };
    if remove_answer.timed_out || remove_answer.status != Some(0) {
        return refused(removal_failure(name.as_str(), &remove_answer));
    }
    // What: Beam's template listing answer after the removal.
    // Why:  today's program confirms the template left before saying it removed it.
    let after_answer: ProgramAnswer = match run_with(
        who,
        &command,
        &["vm", "template", "list"],
        list_timeout_ms(who),
    ) {
        Ok(found) => found,
        Err(sentence) => return refused(sentence),
    };
    // What: every template name Beam lists after the removal, or today's failure sentence.
    // Why:  a failed second listing must not be reported as a successful removal.
    let after: Vec<String> = match template_names_from_answer(&after_answer) {
        Ok(found) => found,
        Err(message) => return refused(message),
    };
    // What: whether Beam still lists the template after the removal call.
    // Why:  a template Beam leaves listed was not removed.
    let mut left_listed: bool = false;
    for template in after.iter() {
        if template.as_str() == name.as_str() {
            left_listed = true;
            break;
        }
    }
    if left_listed {
        return refused(format!(
            "removing the Beam run-commit template {name} left it listed by Beam"
        ));
    }
    // What: today's info line saying the template is removed.
    // Why:  today's `beamRemoveCommitTemplate` logs it after the confirming listing.
    say_info_line_for(
        who,
        "beamRemoveCommitTemplate",
        format!("removed the Beam run-commit template {name}"),
    );
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: String::new(),
        status: 0,
    };
}

/// Controls for the sentence a removal leaves when Beam never answers.
#[cfg(test)]
#[path = "beam_remove_template_answer_tests.rs"]
mod tests;
