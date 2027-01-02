//! What:
//!     Answers `mvm --backend podman destroy <name>` from one `podman rm --force`,
//!     the gone confirmation reads,
//!     and the provider record today's wrapper removes afterwards,
//!     printing today's words and exit status without starting Node.
//! Why:
//!     The plain case is a valid name whose command variable parses and whose record folder is known.
//!     Every other case,
//!     such as `--all`,
//!     an identifier reading,
//!     an invalid name,
//!     `--verbose`,
//!     `--host`,
//!     another logger destination or a malformed Podman command variable,
//!     is handed over or refused before Podman is asked to remove anything.
//!
//! The order is today's TypeScript order:
//! `runDestroy` hands the word and its reading to `podmanDestroy`
//! (`package/mvm/cli/src/destroy-command.ts:42-58`),
//! which refuses `--by id` (`package/mvm/cli/src/backend/podman/lifecycle.ts:222-230`),
//! validates the name (`:232`),
//! runs `podman rm --force` with a sixty-second deadline (`:236-252`),
//! waits for two confirmation reads in a row to omit the container (`:250-257`),
//! and `processOwnedBackend.destroy` removes a valid Podman record
//! (`package/mvm/cli/src/backend/end-with-process.ts:295-305`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/destroy-command.ts, backend/podman/lifecycle.ts,
//! // backend/end-with-process.ts and backend/provider-records.ts
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at U+FEFF and U+0085.
/// Why:
///     Today's timeout override is read after JavaScript trimmed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(process.env.MVM_PODMAN_DESTROY_TIMEOUT_MS ?? '');
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import clap's parsed option values of the `destroy` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word and the `--all` and `--by` options were validated by clap and are read here by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed `args` object returned by runSync(parser, ...).
/// ```
use clap::ArgMatches;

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

/// Import the Podman command reader and runner.
/// What:
///     `PodmanCommand` holds the executable and leading words,
///     `parse_podman_command` reads the configured command once,
///     `run_with` runs one call with a chosen deadline,
///     and `list_timeout_ms()` is today's listing bound.
///     Their sibling is the delete deadline this module keeps beside them.
/// Why:
///     Every Podman call of a destroy uses the same configured command and today's words and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPodman } from './backend/podman/runner.ts';
/// ```
use crate::podman::podman_command::{
    list_timeout_ms,
    parse_podman_command,
    run_with,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     A Podman destroy reads settings and records from who asked and prints failures to who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import one Podman call's streams and status.
/// What:
///     `ProgramAnswer` carries a call's exit status,
/// streams and deadline flag.
///     Its sibling is the delete and confirmation answer this module reads.
/// Why:
///     Every Podman answer of a destroy is parsed or quoted by the same reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PodmanAnswer } from './backend/podman/runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the shared destroy checks.
/// What:
///     `gcloud_name_error` words today's refusal of an invalid Podman machine name,
///     and `logging_differs_from_plain` spots another logger level or destination.
///     Their sibling is the answer flow that refuses or hands over on any unusual result.
/// Why:
///     An invalid name changes nothing,
///     and a logger that would speak differently belongs to today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validateGcloudName } from './backend/machine-name-rules.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::{
    gcloud_name_error,
    logging_differs_from_plain_for,
};

/// Import the two hand-over checks shared with every backend's listing and destroy.
/// What:
///     `names_verbose` and `names_host` tell whether today's program would print a verbose failure or refuse a host alias.
///     Their sibling is the Podman command runner.
/// Why:
///     Those calls hand over before anything starts or prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostAliasForKind } from './backend/host-backend-kind.ts';
/// ```
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the provider-record removal today's wrapper runs after a confirmed destroy.
/// What:
///     `record_wants_removal` reads a valid Podman record,
///     and `remove_record` unlinks it and its temporary files.
///     Their sibling is the record writer that stays in TypeScript.
/// Why:
///     The destroy removes a standing Podman record only after the container is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::files_and_records_of_this_computer::provider_record_removal::{
    record_wants_removal,
    remove_record,
};

/// Import the refusal answer builder.
/// What:
///     `refused` answers exit status one with one `mvm: ` line on standard error.
///     Its sibling is the answered destroy with status zero.
/// Why:
///     Today's command line prints a thrown failure exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(message: string): SizesAnswer { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::refused;

/// Import Podman's answer reader and output excerpt builder.
/// What:
///     `VM_PREFIX` is the prefix every container name mvm owns carries,
///     `listed_container_names` reads the container names out of a confirmation listing,
///     and `podman_output_excerpt` quotes a failed command's output by its ends.
///     Their sibling is the machine-row reader used only by `list`.
/// Why:
///     A destroy names the full container,
///     parses every confirmation listing and quotes failed answers the same way today's program does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanContainerName } from './backend/podman/config.ts';
/// ```
use crate::podman::podman_list_reading::{
    VM_PREFIX,
    listed_container_names,
    podman_output_excerpt,
};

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

/// Import the deliberate pause between two confirmation reads.
/// What:
///     `std::thread::sleep` stops this thread for a span of time.
///     Its sibling `tokio::time::sleep` awaits inside an async task,
/// which this synchronous command is not.
/// Why:
///     Today's gone wait reads the listing an interval apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wait(intervalMs);
/// ```
use std::thread;

/// Import the span type that names the confirmation pause and wait bound.
/// What:
///     `Duration` is a length of time and `Instant` is a monotonic moment on the clock.
///     Their sibling `SystemTime` is wall-clock time and can step.
/// Why:
///     Today's wait sleeps one fixed interval between reads and gives up at its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = Date.now() + timeoutMs;
/// ```
use std::time::{
    Duration,
    Instant,
};

/// Longest one `podman rm --force` may take before mvm treats the removal as failed,
/// copied from `RM_TIMEOUT_MS` in `package/mvm/cli/src/backend/podman/lifecycle.ts:60`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RM_TIMEOUT_MS = 60_000;
/// ```
const RM_TIMEOUT_MS: u64 = 60_000;

/// Milliseconds between two confirmation reads while a destroy waits,
/// copied from `DESTROY_POLL_MS` in `package/mvm/cli/src/backend/podman/lifecycle.ts:65`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESTROY_POLL_MS = 1_000;
/// ```
const DESTROY_POLL_MS: u64 = 1_000;

/// How many confirmation reads in a row must omit the container,
/// copied from `SETTLED_GONE_READS` in `package/mvm/cli/src/backend/podman/lifecycle.ts:70`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SETTLED_GONE_READS = 2;
/// ```
const SETTLED_GONE_READS: u32 = 2;

/// Longest a destroy keeps reading the listing for a container its delete was accepted for,
/// copied from `DESTROY_TIMEOUT_MS` in `package/mvm/cli/src/backend/podman/lifecycle.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESTROY_TIMEOUT_MS = 120_000;
/// ```
const DESTROY_TIMEOUT_MS: u64 = 120_000;

/// Environment variable overriding the gone wait bound in milliseconds,
/// copying today's `DESTROY_TIMEOUT_ENV`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DESTROY_TIMEOUT_ENV = 'MVM_PODMAN_DESTROY_TIMEOUT_MS';
/// ```
const DESTROY_TIMEOUT_ENV: &str = "MVM_PODMAN_DESTROY_TIMEOUT_MS";

/// Read the gone wait bound from the environment as today's `podmanDestroyTimeoutMs` does.
/// What:
///     `fn destroy_timeout_ms() -> u64` reads `MVM_PODMAN_DESTROY_TIMEOUT_MS`,
///     truncates its numeric value toward zero as JavaScript's `Math.trunc` does
///     and answers it when finite and positive,
///     else today's 120000 ms.
/// Why:
///     A test overrides the bound,
/// while an invalid or missing value keeps today's default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function destroyTimeoutMs(): number { const configured = Math.trunc(Number(process.env.MVM_PODMAN_DESTROY_TIMEOUT_MS ?? '')); return Number.isFinite(configured) && configured > 0 ? configured : 120_000; }
/// ```
fn destroy_timeout_ms(who: &WhoAsked) -> u64 {
    // What: the variable's value as text, empty when unset.
    // Why:  an empty value parses to zero and keeps the default.
    let raw: &str = who
        .environment_text(DESTROY_TIMEOUT_ENV)
        .unwrap_or_default();
    // What: the value with JavaScript's whitespace trimmed.
    // Why:  Number ignores that same whitespace around a number.
    let trimmed: &str = trim_javascript(raw);
    // What: the parsed number, or NaN when the text is not one.
    // Why:  a non-number keeps today's default.
    let parsed: f64 = if trimmed.is_empty() {
        0.0
    } else {
        trimmed.parse::<f64>().unwrap_or(f64::NAN)
    };
    // What: the number cut toward zero as `Math.trunc` does.
    // Why:  today's function truncates before testing positivity.
    let truncated: f64 = parsed.trunc();
    if truncated.is_finite() && truncated > 0.0 {
        return truncated as u64;
    }
    return DESTROY_TIMEOUT_MS;
}

/// Provider word whose record today's wrapper removes after a Podman destroy,
/// matching `processOwnedBackend({ kind: 'podman' })` in `package/mvm/cli/src/backend/registry.ts:436`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_PROVIDER = 'podman';
/// ```
const PODMAN_PROVIDER: &str = "podman";

/// Answer a `destroy` or `rm` call on the Podman backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String]) -> SizesAnswer` reads the one name word,
///     refuses an identifier reading or an invalid name before Podman starts,
///     hands over every other unusual form before Podman starts,
///     removes the container with today's words and deadline,
///     waits for two confirmation reads in a row to omit it,
///     removes a Podman provider record after the container is gone,
///     and answers today's streams and status.
///     Its sibling is today's `runDestroy` with `podmanDestroy` and `processOwnedBackend`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerPodmanDestroy(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the one name word, or nothing for the `--all` form.
    // Why:  a sweep over every container is not this module's plain case.
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: whether `--all` was written beside no name word.
    // Why:  today's destroyAll lists and removes every labelled container with its own messages.
    if matches.get_flag("all") {
        return SizesAnswer::HandOver;
    }
    // What: whether the raw call names `--verbose` or `--host` before `--`.
    // Why:  today's verbose report and host-alias refusal are handed over before Podman starts.
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: whether today's logger would print debug lines or route lines elsewhere.
    // Why:  that logger belongs to today's program rather than this module.
    if logging_differs_from_plain_for(who) {
        return SizesAnswer::HandOver;
    }
    // What: the `--by` reading, when one was written.
    // Why:  only `--by id` is refused here and `--by name` runs the plain name reading.
    let by: Option<String> = matches.get_one::<String>("by").cloned();
    if let Some(reading) = by.as_deref() {
        if reading == "id" {
            return refused(String::from(
                "the podman backend looks no container up by an identifier: name the container instead, as mvm --backend podman destroy <name>, and list the names with mvm --backend podman list",
            ));
        }
        if reading != "name" {
            return SizesAnswer::HandOver;
        }
    }
    // What: the refusal sentence of today's name rule, or nothing when the name is valid.
    // Why:  an invalid name changes nothing, and today's program refuses it before Podman runs.
    if let Some(message) = gcloud_name_error(name.as_str()) {
        return refused(message);
    }
    // What: the parsed Podman command words, or nothing when the variable is malformed.
    // Why:  a malformed variable is today's config refusal, handed over before Podman starts.
    let Some(command) = parse_podman_command(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the provider-record folder today's wrapper reads after the destroy.
    // Why:  an unresolvable folder is handed over before anything changes.
    let Some(records_dir) = provider_records_dir_for(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the full container name Podman knows this machine by.
    // Why:  today's delete and confirmation compare this exact name.
    let full_name: String = format!("{VM_PREFIX}{name}");
    // What: what `podman rm --force` answered, or the missing-program sentence.
    // Why:  a failed removal is reported with today's sentence and status one.
    let removed: ProgramAnswer = match run_with(
        who,
        &command,
        // What: a stop time of zero seconds.
        // Why:  nothing in a machine answers the stop signal Podman would wait ten seconds for.
        &["rm", "--force", "--time", "0", full_name.as_str()],
        RM_TIMEOUT_MS,
    ) {
        Ok(found) => found,
        Err(sentence) => return refused(sentence),
    };
    if removed.status != Some(0) {
        // What: both streams joined in today's order and lowercased.
        // Why:  today's program tolerates a Podman that says the container is already absent.
        let combined: String = format!("{}{}", removed.stderr, removed.stdout).to_lowercase();
        if !combined.contains("no such container") {
            // What: what the failed removal's status is printed as, `none` when a signal or deadline ended it.
            // Why:  today's template interpolates `String(answer.status ?? 'none')`.
            let status_text: String = match removed.status {
                Some(code) => code.to_string(),
                None => String::from("none"),
            };
            return refused(format!(
                "podman rm --force {full_name} failed with status {status_text}: {}",
                podman_output_excerpt(&removed)
            ));
        }
    }
    // What: how long this confirmation wait may keep reading the listing.
    // Why:  today's bound ends a wait that never sees the container gone.
    let timeout_ms: u64 = destroy_timeout_ms(who);
    // What: when this wait gives up.
    // Why:  the bound is monotonic so a clock step neither shortens nor lengthens it.
    let deadline: Instant = Instant::now() + Duration::from_millis(timeout_ms);
    // What: confirmation reads in a row that found the container absent.
    // Why:  two in a row are today's confirmation that the container is gone.
    let mut gone_reads: u32 = 0;
    // What: whether the last read still found the container.
    // Why:  the timeout sentence says whether the listing still showed it.
    let mut last_standing: bool = false;
    // What: whether the two gone reads confirmed the removal.
    // Why:  only a confirmed removal removes the provider record.
    let mut confirmed: bool = false;
    while Instant::now() < deadline {
        // What: what this confirmation `podman ps` answered, or the missing-program sentence.
        // Why:  a failure or timeout of the listing is today's refusal.
        let standing_answer: ProgramAnswer = match run_with(
            who,
            &command,
            &["ps", "--all", "--format", "json"],
            list_timeout_ms(),
        ) {
            Ok(found) => found,
            Err(sentence) => return refused(sentence),
        };
        if standing_answer.status != Some(0) {
            return refused(format!(
                "podman ps failed while confirming {full_name} gone: {}",
                podman_output_excerpt(&standing_answer)
            ));
        }
        // What: the container names this listing answer carries, or today's unreadable-answer refusal.
        // Why:  the exact full name decides whether the container still stands.
        let names: Vec<String> = match listed_container_names(standing_answer.stdout.as_str()) {
            Ok(found) => found,
            Err(message) => return refused(message),
        };
        // What: whether this listing still names the container.
        // Why:  a standing container resets the count while an absent one advances it.
        let mut standing: bool = false;
        for listed in names {
            if listed == full_name {
                standing = true;
                break;
            }
        }
        last_standing = standing;
        if standing {
            gone_reads = 0;
        } else {
            gone_reads += 1;
            if gone_reads >= SETTLED_GONE_READS {
                confirmed = true;
                break;
            }
        }
        // What: the deliberate pause before the next confirmation read.
        // Why:  today's wait reads the listing one second apart.
        thread::sleep(Duration::from_millis(DESTROY_POLL_MS));
    }
    if !confirmed {
        // What: what the bound ended on, in today's words.
        // Why:  a still-listed container and an unconfirmed absence have their own reason.
        let reason: String = if last_standing {
            format!("the listing still showed it after {timeout_ms}ms")
        } else {
            format!("the listing gave no confirming answer within {timeout_ms}ms")
        };
        return refused(format!(
            "the destroy of {full_name} did not confirm it gone: {reason}. The container may still stand; check with `mvm --backend podman list` and end it with `mvm --backend podman destroy {name}`."
        ));
    }
    // What: whether a valid provider record of this backend stands under the name.
    // Why:  today's wrapper reads the record after the destroy and removes only a Podman record.
    if record_wants_removal(records_dir.as_path(), name.as_str(), PODMAN_PROVIDER) {
        match remove_record(records_dir.as_path(), name.as_str()) {
            Ok(()) => {}
            Err(error) => return refused(format!("{error}")),
        }
    }
    // What: the answered destroy with no output and status zero.
    // Why:  today's program prints no progress line and exits zero after confirmation.
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: String::new(),
        status: 0,
    };
}
