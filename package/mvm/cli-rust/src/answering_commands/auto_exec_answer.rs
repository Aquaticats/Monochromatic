//! What:
//!     Answers `mvm --backend auto exec <name> -- <command…>` from this computer's provider record of the machine,
//!     calling the exec answer of the provider the record names,
//!     and hands every other call whole to today's TypeScript program.
//! Why:
//!     A ready record names the one provider that holds the machine,
//!     so today's program asks no provider what it already knows;
//!     everything today's program does beyond that answer stays handed over.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/asks-each-place-in-turn/{chain-routing.ts,operations-followup.ts,chain-records.ts}
//! ```

/// Import clap's parsed option values of the `exec` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the caller's words.
/// Why:
///     The name word and the guest words are read from the same parse today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed arguments object returned by the parser.
/// ```
/// Import who asked for this command.
/// What:
///     `WhoAsked` holds one caller's words,
/// environment,
/// working folder,
/// home,
/// streams and wish to end.
///     Its sibling is this provider's answer,
/// which does not read it yet.
/// Why:
///     The dispatcher hands every provider the same asker,
/// and each provider moves onto it in turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import clap's parsed options of one command.
use clap::ArgMatches;

/// Import the two name checks the auto chain makes.
/// What:
///     `valid_beam_name` checks Beam's rule,
///     and `valid_record_name` checks the provider-record path's Google Cloud rule.
///     Their siblings are the type validators copied where each backend needs them.
/// Why:
///     An invalid name is refused by today's auto chain before it reads a record,
///     so such a call must be handed over rather than answered through the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateName, validateAwsName, validateBeamName, validateGcloudName } from './backend/asks-each-place-in-turn/chain-types.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::{
    valid_beam_name,
    valid_record_name,
};

/// Import the two environment names a Google Cloud record's placement sets.
/// What:
///     `GCLOUD_PROJECT_ENV` is `MVM_GCLOUD_PROJECT` and `GCLOUD_ZONES_ENV` is `MVM_GCLOUD_ZONES`.
///     Their sibling is each backend's own command variable.
/// Why:
///     Today's auto chain sets both variables from a Google Cloud record around its provider call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GCLOUD_PROJECT_ENV, GCLOUD_ZONES_ENV } from './backend/gcloud/config.ts';
/// ```
use crate::gcloud::gcloud_sizes_settings::{
    GCLOUD_PROJECT_ENV,
    GCLOUD_ZONES_ENV,
};
/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or handed over.
///     Its sibling is the general answer type of every command,
/// which this one becomes when an exec answers.
/// Why:
///     The dispatcher matches on these two variants without loading this module's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the provider-record reader and the record validation it shares with listings.
/// What:
///     `provider_records_dir` answers the folder records stand in,
///     `record_of_value` validates one parsed JSON value as today's `isProviderRecord` does,
///     and `RecordReading` names the three outcomes.
///     Their sibling is today's `createProviderRecordStore().read`.
/// Why:
///     The auto chain reads the same record today's program reads,
///     and a value today's reader refuses sends the call to today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore, NO_PROVIDER_RECORD } from './backend/provider-records.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records::{
    RecordReading,
    provider_records_dir,
    record_of_value,
};

/// Import the dispatcher that calls one backend's exec answer.
/// What:
///     `answer_of_the_backend` returns the module answer for one command and backend,
///     or nothing when no module here answers it.
///     Its sibling is today's `backend.exec` the auto chain calls.
/// Why:
///     The recorded provider's exec answer is called,
///     never copied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerOfTheBackend } from './which-backend-answers-a-command.ts';
/// ```
use crate::answering_commands::which_backend_answers_a_command::answer_of_the_backend;

/// Import the JSON value type a record file parses into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which would refuse every other shape with its own error.
/// Why:
///     Today's record reader validates the shape by hand and ignores extra fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the environment reader and writers for a Google Cloud record's placement.
/// What:
///     `var_os` reads one variable without requiring UTF-8 text,
///     `set_var` writes one and `remove_var` removes one.
///     Their sibling `var` reads only UTF-8 text.
/// Why:
///     Today's chain sets the two placement variables from the record and restores them afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env[name] = value; delete process.env[name].
/// ```
use std::env;

/// Import the filesystem call that reads one record file.
/// What:
///     `std::fs::read_to_string` reads a whole file as UTF-8 text.
///     Its sibling `read` returns raw bytes.
/// Why:
///     The record file's text is parsed as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.readFileSync(path, 'utf8').
/// ```
use std::fs;

/// Import the operating-system string type of one stored variable value.
/// What:
///     `OsString` owns one variable value exactly as the operating system gave it.
///     Its sibling `String` holds only valid UTF-8.
/// Why:
///     A value read before the placement change is put back unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string | undefined.
/// ```
use std::ffi::OsString;

/// Import the owned path type a record's folder and file name are built from.
/// What:
///     `PathBuf` owns a path that can be joined.
///     Its sibling `Path` is a borrowed view that cannot.
/// Why:
///     One machine's record path is the records folder joined with its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: path.join.
/// ```
use std::path::PathBuf;

/// Put one environment variable back to the value it had before a Google Cloud call.
/// What:
///     `fn put_back(name: &str, prior: Option<OsString>)` restores a stored value,
///     or removes the variable when it was absent.
///     Its sibling is the change it undoes.
/// Why:
///     Today's chain restores both placement variables after the provider call,
///     so a hand-over after it starts today's program with the caller's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putBack(name, prior) { if (prior === undefined) delete process.env[name]; else process.env[name] = prior; }
/// ```
fn put_back(
    name: &str,
    prior: Option<OsString>,
) {
    match prior {
        Some(stored) => unsafe {
            // SAFETY: this program answers one call on its main thread and starts no other thread.
            env::set_var(name, stored);
        },
        None => unsafe {
            // SAFETY: this program answers one call on its main thread and starts no other thread.
            env::remove_var(name);
        },
    }
}

/// Answer an `exec` call on the auto backend,
/// or ask for a hand-over.
/// What:
///     `fn answer_exec(matches: &ArgMatches, raw_words: &[String]) -> SizesAnswer`
///     reads the machine name and this computer's provider record,
///     answers only a ready record whose provider has an exec answer here,
///     calls that provider's answer,
///     and hands every other call over.
///     Its sibling is today's `execOverChain` with `routeFollowUp` and `withGcloudPlacement`.
/// Why:
///     The record names the one provider that holds the machine,
///     and a call today's program handles differently must keep today's words and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerAutoExec(matches, rawWords) { ... }
/// ```
fn answer_exec(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the one name word clap required.
    // Why:  today's exec names one machine to route through its record.
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: whether the name passes every provider rule the auto chain checks.
    // Why:  today's auto chain refuses an invalid name before it reads a record.
    if !valid_beam_name(name.as_str()) || !valid_record_name(name.as_str()) {
        return SizesAnswer::HandOver;
    }
    // What: the folder today's program keeps its provider records in, or nothing when HOME names none.
    // Why:  without that folder no record can route the call.
    let Some(records_dir) = provider_records_dir() else {
        return SizesAnswer::HandOver;
    };
    // What: the path of this machine's record file.
    // Why:  today's store keeps one `<name>.json` per machine name.
    let record_path: PathBuf = records_dir.join(format!("{name}.json"));
    // What: the record file's text, or a hand-over when it cannot be read.
    // Why:  today's `read` treats a missing or unreadable record as no record and lists providers.
    let Ok(record_text) = fs::read_to_string(record_path.as_path()) else {
        return SizesAnswer::HandOver;
    };
    // What: the parsed record value, or a hand-over when it is not JSON.
    // Why:  today's `read` parses every record file as JSON.
    let Ok(record_value) = serde_json::from_str::<Value>(record_text.as_str()) else {
        return SizesAnswer::HandOver;
    };
    // What: the validated record, or a hand-over when today's reader refuses it or cannot judge it.
    // Why:  a value that is no record sends today's program to list the providers instead.
    let RecordReading::Plain {
        record,
    } = record_of_value(&record_value)
    else {
        return SizesAnswer::HandOver;
    };
    // What: whether the record says its create finished.
    // Why:  a `creating` record is reconciled and a `refused` one removed by today's program.
    if record_value.get("state").and_then(Value::as_str) != Some("ready") {
        return SizesAnswer::HandOver;
    };
    // What: whether the record names a host alias.
    // Why:  today's auto chain passes that alias to the provider's exec, which this program does not copy.
    if record_value.get("host").is_some() {
        return SizesAnswer::HandOver;
    }
    // What: the project id a Google Cloud record carries, when its value is non-empty text.
    // Why:  today's chain sets it in the environment around the provider call.
    let mut project: Option<String> = None;
    // What: the zone words a Google Cloud record carries, when its value is non-empty text.
    // Why:  today's chain sets them in the environment around the provider call.
    let mut zone: Option<String> = None;
    if record.provider == "gcloud" {
        if let Some(found) = record_value.get("project") {
            // What: the project field's text, or a hand-over when it is not text.
            // Why:  only text sets today's project variable without guessing Node's conversion.
            let Some(text) = found.as_str() else {
                return SizesAnswer::HandOver;
            };
            if !text.is_empty() {
                project = Some(text.to_owned());
            }
        }
        if let Some(found) = record_value.get("zone") {
            // What: the zone field's text, or a hand-over when it is not text.
            // Why:  only text sets today's zone variable without guessing Node's conversion.
            let Some(text) = found.as_str() else {
                return SizesAnswer::HandOver;
            };
            if !text.is_empty() {
                zone = Some(text.to_owned());
            }
        }
    }
    // What: the project variable's value before this call, when this call changes it.
    // Why:  today's chain restores it after the provider call.
    let mut prior_project: Option<OsString> = None;
    // What: whether this call changed the project variable.
    // Why:  only a changed variable is restored.
    let mut changed_project: bool = false;
    if let Some(project_text) = project.as_deref() {
        prior_project = env::var_os(GCLOUD_PROJECT_ENV);
        changed_project = true;
        unsafe {
            // SAFETY: this program answers one call on its main thread and starts no other thread.
            env::set_var(GCLOUD_PROJECT_ENV, project_text);
        }
    }
    // What: the zone variable's value before this call, when this call changes it.
    // Why:  today's chain restores it after the provider call.
    let mut prior_zone: Option<OsString> = None;
    // What: whether this call changed the zone variable.
    // Why:  only a changed variable is restored.
    let mut changed_zone: bool = false;
    if let Some(zone_text) = zone.as_deref() {
        prior_zone = env::var_os(GCLOUD_ZONES_ENV);
        changed_zone = true;
        unsafe {
            // SAFETY: this program answers one call on its main thread and starts no other thread.
            env::set_var(GCLOUD_ZONES_ENV, zone_text);
        }
    }
    // What: the recorded provider's exec answer, or nothing when no module here answers that provider.
    // Why:  the provider's answer is called rather than copied, and an unknown provider is handed over.
    let found: Option<SizesAnswer> =
        answer_of_the_backend("exec", record.provider.as_str(), matches, raw_words, who);
    if changed_project {
        put_back(GCLOUD_PROJECT_ENV, prior_project);
    }
    if changed_zone {
        put_back(GCLOUD_ZONES_ENV, prior_zone);
    }
    return match found {
        Some(answer) => answer,
        None => SizesAnswer::HandOver,
    };
}

/// Answer the one command this provider names (`exec`),
/// or return nothing for any other command.
/// What:
///     `pub(crate) fn answer(command, matches, raw_words) -> Option<SizesAnswer>`
///     matches the command word and answers `exec` from the provider record.
/// Why:
///     The dispatcher asks every provider the same way,
///     so `auto` also decides which commands it answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function answer(command: string, matches: Matches, rawWords: string[]) {
///   return command === 'exec' ? answerAutoExec(matches, rawWords) : undefined;
/// }
/// ```
pub(crate) fn answer(
    command: &str,
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> Option<SizesAnswer> {
    return match command {
        // What: the only command the auto provider answers.
        // Why:  today's auto chain only answers an exec from a ready provider record.
        "exec" => Some(answer_exec(matches, raw_words, who)),
        // What: any other command is not answered here.
        // Why:  the dispatcher hands it over to today's program.
        _ => None,
    };
}
