//! What:
//!     Builds the lines,
//!     failure sentences,
//!     template choices and answer readers a Beam create uses.
//! Why:
//!     Every printed byte and every failure words match today's TypeScript program,
//!     the kept price list is read in one place,
//!     and the template listing,
//!     sweep and choice stand apart from the quota wait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/create*.ts, records.ts, beam-size.ts and stored-image-choice.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's program trims command words,
/// environment values and timestamps with JavaScript's trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the JSON value type read from Beam's answers and the kept price list.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
///which refuses every unknown shape.
/// Why:
///     Today's create readers check each answer and record field by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import one Beam command answer.
/// What:
///     `ProgramAnswer` holds a call's exit status,
/// streams and deadline flag.
///     Its sibling is the create run outcome that also names an interruption.
/// Why:
///     Every failure sentence,
/// answer parse and template command reads this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the wall clock for the current moment.
/// What:
///     `system_clock_ms` reads milliseconds since 1970.
///     Its sibling `std::time::Instant` is monotonic.
/// Why:
///     Request moments read the current wall-clock moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now();
/// ```
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;

/// Import the Beam answer parser and its machine reader.
/// What:
///     `beam_json` parses one Beam answer with today's failure sentences,
///     `machines_from_list_answer` reads a machine listing,
///     `ListFailure` says why a listing failed,
///     `Machine` is one readable row,
///     and `VM_PREFIX` is `mvm-`.
///     Their sibling is the create answer reader this module adds.
/// Why:
///     Cleanup and quota reading use the same listing reader as the listing command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseBeamJson } from './backend/beam/records.ts';
/// ```
use crate::beam::beam_list_reading::{
    ListFailure,
    beam_json,
    machines_from_list_answer,
};
/// Import the listing row type and its `mvm-` prefix.
/// What:
///     `Machine` is one readable listing row and `VM_PREFIX` is `mvm-`.
///     Their sibling is the create answer reader this module adds.
/// Why:
///     Cleanup,
/// quota reading and create checks read the same rows and prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamMachine } from './backend/beam/records.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::{
    Machine,
    VM_PREFIX,
};

/// Import the masking of provider identifiers and addresses.
/// What:
///     `mask_beam_text` replaces address-shaped and identifier-shaped tokens and bounds long output.
///     Its sibling is the unmasked text.
/// Why:
///     Every Beam failure sentence quotes its words masked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskBeamText } from './backend/beam-command-runner.ts';
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::mask_beam_text;

/// Longest one Beam template listing may take,
/// copied from `BEAM_TEMPLATE_LIST_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/stored-image-store.ts:55`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_TEMPLATE_LIST_TIMEOUT_MS = 60_000;
/// ```
pub(crate) const TEMPLATE_LIST_TIMEOUT_MS: u64 = 60_000;

/// Longest one Beam template removal may take,
/// copied from `BEAM_TEMPLATE_TIMEOUT_MS` in `package/mvm/cli/src/backend/beam/stored-image-store.ts:62`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEAM_TEMPLATE_TIMEOUT_MS = 300_000;
/// ```
pub(crate) const TEMPLATE_TIMEOUT_MS: u64 = 300_000;

/// One machine as a create answer names it.
/// What:
///     `CreatedMachine` holds the lower-cased state,
///     memory and vCPUs with zero for absent numbers,
///     and the tier word when Beam named one.
///     Its sibling is the listing's `Machine`,
/// which carries display fields instead.
/// Why:
///     The size line and ready line read the machine Beam answered with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BeamMachine = { fullName: string; status: string; memoryGiB: number; vcpus: number; tier?: 'spot' | 'shared' | 'performance' };
/// ```
pub(crate) struct CreatedMachine {
    /// State Beam reports,
    /// lower-cased.
    pub(crate) status: String,
    /// Memory Beam reports in gibibytes,
    /// zero when the record carries no number.
    pub(crate) memory_gib: f64,
    /// Virtual CPUs Beam reports,
    /// zero when the record carries no number.
    pub(crate) vcpus: f64,
    /// Capacity tier Beam reports,
    /// absent when the record names none of the three.
    pub(crate) tier: Option<String>,
}

/// Format a number as JavaScript's `String(number)` prints a machine count.
/// What:
///     `pub(crate) fn js_number` writes whole numbers without a decimal point
///     and keeps fraction digits otherwise.
///     Its sibling is Rust's own `Display`,
/// which prints the same for these finite numbers.
/// Why:
///     Today's lines interpolate numbers with `String(...)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const jsNumber = (value: number) => String(value);
/// ```
pub(crate) fn js_number(value: f64) -> String {
    return format!("{value}");
}

/// Whether a `beam vm new` refusal says the tier had no capacity.
/// What:
///     `pub(crate) fn is_capacity_refusal` lower-cases both streams and checks today's fragments.
///     Its sibling is the shared-size refusal check that moves only a shared refusal.
/// Why:
///     Capacity on spot or shared moves the create to the next tier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isCapacityRefusal(answer) { const text = (answer.stderr + answer.stdout).toLowerCase(); return WORDS.some((w) => text.includes(w)) || (text.includes('spot') && CAPACITY_WORDS.some((w) => text.includes(w))); }
/// ```
pub(crate) fn is_capacity_refusal(answer: &ProgramAnswer) -> bool {
    // What: both streams lower-cased, read and never quoted.
    // Why:  the refusal fragments are matched case-insensitively.
    let text: String = format!("{}{}", answer.stderr, answer.stdout).to_lowercase();
    // What: fragments Beam's capacity refusals carry.
    // Why:  any one of them proves the refusal was about room.
    let words: [&str; 13] = [
        "no capacity",
        "out of capacity",
        "capacity exhausted",
        "no spare capacity",
        "no_spare_capacity",
        "insufficient capacity",
        "resource exhausted",
        "resource_exhausted",
        "no spot",
        "spot unavailable",
        "spot tier is unavailable",
        "status\": \"capacity",
        "code=\"capacity\"",
    ];
    for word in words {
        if text.contains(word) {
            return true;
        }
    }
    if text.contains("spot") {
        // What: words that make a refusal mentioning spot a capacity refusal.
        // Why:  Beam may say only that spot is sold out.
        let capacity_words: [&str; 6] = [
            "capacity",
            "unavailable",
            "exhausted",
            "no spare",
            "sold out",
            "out of stock",
        ];
        for word in capacity_words {
            if text.contains(word) {
                return true;
            }
        }
    }
    return false;
}

/// Whether a refusal says a machine of this name already exists.
/// What:
///     `pub(crate) fn is_name_taken_refusal` checks both streams for `already exists`.
///     Its sibling is the capacity check.
/// Why:
///     A standing machine under the name belongs to another caller and is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNameTakenRefusal = (answer) => (answer.stderr + answer.stdout).toLowerCase().includes('already exists');
/// ```
pub(crate) fn is_name_taken_refusal(answer: &ProgramAnswer) -> bool {
    let text: String = format!("{}{}", answer.stderr, answer.stdout).to_lowercase();
    return text.contains("already exists");
}

/// Whether a refusal says the account processor quota is full.
/// What:
///     `pub(crate) fn is_account_quota_refusal` checks both streams for today's two fragments.
///     Its sibling is the quota waiting flow that retries the same tier.
/// Why:
///     An account quota refusal waits for room instead of trying a dearer tier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isAccountQuotaRefusal = (answer) => { const t = (answer.stderr + answer.stdout).toLowerCase(); return t.includes('concurrency_limit_reached') || t.includes('cpu quota exceeded'); };
/// ```
pub(crate) fn is_account_quota_refusal(answer: &ProgramAnswer) -> bool {
    let text: String = format!("{}{}", answer.stderr, answer.stdout).to_lowercase();
    return text.contains("concurrency_limit_reached") || text.contains("cpu quota exceeded");
}

/// Whether a shared-tier refusal says the shared tier cannot take this size.
/// What:
///     `pub(crate) fn is_shared_size_refusal` requires both `shared tier` and `supports at most`.
///     Its sibling is the capacity check that moves on for lack of room.
/// Why:
///     A shared size refusal moves a create to performance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSharedSizeRefusal = (answer) => { const t = (answer.stderr + answer.stdout).toLowerCase(); return t.includes('shared tier') && t.includes('supports at most'); };
/// ```
pub(crate) fn is_shared_size_refusal(answer: &ProgramAnswer) -> bool {
    let text: String = format!("{}{}", answer.stderr, answer.stdout).to_lowercase();
    return text.contains("shared tier") && text.contains("supports at most");
}

/// Whether a failed create refused the stored template it booted.
/// What:
///     `pub(crate) fn is_template_refusal` answers false for a timeout or zero status,
///     true when the text names the template or a template failure,
///     and false otherwise.
///     Its sibling is today's `isBeamTemplateRefusal`.
/// Why:
///     A refused stored template falls back to Beam's plain image instead of failing the create.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isBeamTemplateRefusal({ answer, templateName }) { ... }
/// ```
pub(crate) fn is_template_refusal(
    answer: &ProgramAnswer,
    template_name: &str,
) -> bool {
    if answer.timed_out {
        return false;
    }
    if answer.status == Some(0) {
        return false;
    }
    // What: both streams lower-cased, read only here and never quoted.
    // Why:  the checks are case-insensitive.
    let text: String = format!("{}{}", answer.stderr, answer.stdout).to_lowercase();
    if text.contains(template_name.to_lowercase().as_str()) {
        return true;
    }
    // What: whether the words name a template failure rather than capacity or quota.
    // Why:  only a template refusal may fall back to the plain image.
    let mut names_refusal: bool = false;
    for phrase in [
        "not found",
        "invalid",
        "unknown",
        "no such",
        "does not exist",
        "missing",
        "failed",
        "error",
    ] {
        if text.contains(phrase) {
            names_refusal = true;
            break;
        }
    }
    return text.contains("template") && names_refusal;
}

/// Build the masked failure words one Beam answer carries.
/// What:
///     `pub(crate) fn beam_failure_text` masks both streams trimmed,
///     names the deadline that ended a silent command,
///     and otherwise names its exit status.
///     Its sibling is today's `beamFailureText`.
/// Why:
///     Every create refusal quotes Beam's words through this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamFailureText(answer) { ... }
/// ```
pub(crate) fn beam_failure_text(answer: &ProgramAnswer) -> String {
    // What: both streams masked so no provider address or identifier travels in a message.
    // Why:  a refusal line may quote any part of them.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    let said: String = mask_beam_text(trim_javascript(combined.as_str()));
    // What: how the command ended before it finished, or empty text when it exited by itself.
    // Why:  the sentence names a deadline first when one ended the command.
    let ended: String = if answer.timed_out {
        String::from("the command was stopped at its deadline")
    } else {
        String::new()
    };
    if !said.is_empty() {
        if ended.is_empty() {
            return said;
        }
        return format!("{ended} before it finished; it wrote: {said}");
    }
    if !ended.is_empty() {
        return format!("{ended} and wrote nothing");
    }
    return match answer.status {
        Some(status) => format!("the command exited {status} and wrote nothing"),
        None => String::from("the command ended by a signal and wrote nothing"),
    };
}

/// Translate Beam's own name-limit refusal into the part a person supplies.
/// What:
///     `pub(crate) fn beam_create_reason` appends today's name-limit sentence
///     when Beam's refusal states a usable limit.
///     Its sibling is today's `beamCreateReason`.
/// Why:
///     The refusal names how many characters remain after mvm's prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamCreateReason(reason) { ... }
/// ```
pub(crate) fn beam_create_reason(reason: &str) -> String {
    let before: &str = "name must begin with a letter and contain at most ";
    let after: &str = " lowercase letters, digits or hyphens";
    let Some(marker) = reason.find(before) else {
        return reason.to_owned();
    };
    let start: usize = marker + before.len();
    let Some(relative_end) = reason[start..].find(after) else {
        return reason.to_owned();
    };
    let end: usize = start + relative_end;
    // What: the decimal limit text Beam stated.
    // Why:  only text that survives a round trip as a number is trusted.
    let stated: &str = &reason[start..end];
    let Ok(limit) = stated.parse::<i64>() else {
        return reason.to_owned();
    };
    if format!("{limit}") != stated || limit <= i64::try_from(VM_PREFIX.len()).unwrap_or(0) {
        return reason.to_owned();
    }
    return format!("{reason} {}", beam_name_limit_sentence(limit));
}

/// Say how Beam's name limit counts mvm's prefix and how many characters remain.
/// What:
///     `fn beam_name_limit_sentence` prints the full limit and the remaining characters.
///     Its sibling is today's `beamNameLimitSentence`.
/// Why:
///     Beam's own refusal states its limit and this appends what a person can type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamNameLimitSentence(limit) { ... }
/// ```
fn beam_name_limit_sentence(limit: i64) -> String {
    let available: i64 = limit - i64::try_from(VM_PREFIX.len()).unwrap_or(0);
    return format!(
        "Beam allows at most {limit} characters for the full machine name including mvm's {VM_PREFIX} prefix; mvm adds the {VM_PREFIX} prefix before asking Beam. Use at most {available} characters for the name you give mvm, using lowercase letters, digits or hyphens with no leading or trailing hyphen"
    );
}

/// Build the sentence of a create no tier could take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function beamNoTierMessage({ memoryGiB, name, refusals, vcpus }) { return `creating ${name} failed: no Beam tier could take a machine of ${vcpus} vCPUs and ${memoryGiB} GiB of memory: ${refusals.length === 0 ? 'no tier answered' : refusals.join('; ')}`; }
/// ```
pub(crate) fn beam_no_tier_message(
    name: &str,
    vcpus: f64,
    memory_gib: f64,
    refusals: &[String],
) -> String {
    let listed: String = if refusals.is_empty() {
        String::from("no tier answered")
    } else {
        refusals.join("; ")
    };
    return format!(
        "creating {name} failed: no Beam tier could take a machine of {} vCPUs and {} GiB of memory: {listed}",
        js_number(vcpus),
        js_number(memory_gib),
    );
}

/// Build the sentence for a create whose name another caller already holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const createMayStandSentence = ({ name }) => `This create removed no machine because it cannot know whether a machine of that name is its own: run \`mvm --backend beam list\` to see the machines this backend holds, and \`mvm --backend beam destroy ${name}\` to end it if it is yours.`;
/// ```
pub(crate) fn create_may_stand_sentence(name: &str) -> String {
    return format!(
        "This create removed no machine because it cannot know whether a machine of that name is its own: run `mvm --backend beam list` to see the machines this backend holds, and `mvm --backend beam destroy {name}` to end it if it is yours."
    );
}

/// Build the sentence refusing `--delete-after` on Beam before anything is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseDeleteAfterOnBackend({ deleteAfter, kind }) { ... }
/// ```
pub(crate) fn delete_after_refusal(delete_after: &str) -> String {
    return format!(
        "--delete-after asks the provider to delete the machine after {delete_after} whatever happens here, and the beam backend's provider has no such setting, so nothing was created: drop --delete-after, or use --backend gcloud, whose Google Cloud Compute Engine machines carry --max-run-duration with --instance-termination-action=DELETE"
    );
}

/// Read one machine out of a successful `beam vm new` answer.
/// What:
///     `pub(crate) fn machine_from_create_answer` parses the JSON record,
///     reads its name,
/// state,
/// spec numbers and tier,
///     and refuses an answer naming another machine.
///     Its sibling is today's `machineFromCreateAnswer` with `machineOfRecord`.
/// Why:
///     The create prints the size and ready lines from the machine Beam answered with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineFromCreateAnswer({ answer, fullName }) { ... }
/// ```
pub(crate) fn machine_from_create_answer(
    answer: &ProgramAnswer,
    full_name: &str,
) -> Result<CreatedMachine, String> {
    // What: the parsed JSON answer, or today's failure sentence for vm new.
    // Why:  a status, deadline or JSON failure is named before any field is read.
    let parsed: Value = beam_json(answer, "vm new")?;
    // What: the answer's object fields, or today's not-an-object refusal.
    // Why:  a successful answer is one machine record.
    let Some(object) = parsed.as_object() else {
        return Err(String::from(
            "the beam command for vm new answered a record that is not an object",
        ));
    };
    // What: the name text, or today's refusal naming a missing name.
    // Why:  the answer must name the machine this create asked for.
    let Some(name) = object.get("name").and_then(Value::as_str) else {
        return Err(String::from(
            "the beam command for vm new answered a record with no name",
        ));
    };
    // What: the spec block, empty when the record carries no object there.
    // Why:  a record without numbers falls back to the requested allocation later.
    let empty_map = serde_json::Map::new();
    let spec = match object.get("spec") {
        Some(Value::Object(found)) => found,
        _ => &empty_map,
    };
    // What: the tier word Beam reported, when it names one of the three.
    // Why:  the size and ready lines name the tier Beam made the machine on.
    let tier: Option<String> = match spec.get("cpu_tier").and_then(Value::as_str) {
        Some("spot") => Some(String::from("spot")),
        Some("shared") => Some(String::from("shared")),
        Some("performance") => Some(String::from("performance")),
        _ => None,
    };
    // What: memory in gibibytes, zero when the spec carries no number.
    // Why:  zero falls back to the requested memory.
    let memory_gib: f64 = spec.get("memory").and_then(Value::as_f64).unwrap_or(0.0) / 1024.0;
    // What: virtual CPUs, zero when the spec carries no number.
    // Why:  zero falls back to the requested processors.
    let vcpus: f64 = spec.get("cpu").and_then(Value::as_f64).unwrap_or(0.0) / 1000.0;
    // What: the state lower-cased, empty when the record carries no text.
    // Why:  an error-state machine is removed and refused.
    let status: String = match object.get("status").and_then(Value::as_str) {
        Some(text) => text.to_lowercase(),
        None => String::new(),
    };
    if name != full_name {
        return Err(format!(
            "the beam command for vm new answered for {name} instead of {full_name}"
        ));
    }
    return Ok(CreatedMachine {
        status,
        memory_gib,
        vcpus,
        tier,
    });
}

/// Answer the machines in a listing read for quota or cleanup.
/// What:
///     `pub(crate) fn listing_machines` turns a failed or incomplete listing into today's caught error text.
///     Its sibling is today's `caughtValueText` on a thrown listing error.
/// Why:
///     A cleanup or quota line quotes why the listing could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function machinesOrFailure() { try { return { machines: await listBeamMachines() }; } catch (error) { return { failure: caughtValueText(error) }; } }
/// ```
pub(crate) fn listing_machines(answer: &ProgramAnswer) -> Result<Vec<Machine>, String> {
    return match machines_from_list_answer(answer) {
        Ok(machines) => Ok(machines),
        Err(ListFailure::Failed {
            message,
        }) => Err(message),
        Err(ListFailure::Incomplete {
            summary,
            ..
        }) => Err(summary),
    };
}

/// Tell whether one listing row runs and holds processors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isRunning = (machine) => machine.status === 'running';
/// ```
pub(crate) fn machine_is_running(machine: &Machine) -> bool {
    return machine.status == "running";
}

/// The full machine name of one listing row with mvm's prefix removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// machine.fullName.slice('mvm-'.length);
/// ```
pub(crate) fn unprefixed_name(machine: &Machine) -> &str {
    return machine
        .full_name
        .strip_prefix(VM_PREFIX)
        .unwrap_or(machine.full_name.as_str());
}

/// The current moment in milliseconds since 1970.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Date.now();
/// ```
pub(crate) fn now_ms() -> i64 {
    return system_clock_ms();
}

/// Read the size of one machine row in vCPUs,
/// zero when the listing names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// machine.vcpus;
/// ```
pub(crate) fn machine_vcpus(machine: &Machine) -> f64 {
    return machine.vcpus.unwrap_or(0.0);
}
