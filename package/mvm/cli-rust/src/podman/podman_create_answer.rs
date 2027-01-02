//! What:
//!     Answers `mvm --backend podman create <name>` for the plain image and sizes,
//!     keeping today's Podman calls,
//!     lines,
//!     exit status and cleanup,
//!     and hands every other form over before Podman is asked.
//! Why:
//!     The plain create makes the same machine without starting Node,
//!     and a failed or stopped create leaves no machine and no record behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/cli.ts, backend/podman/create.ts, default-image.ts and runner.ts
//! ```

/// Import clap's parsed option values of the `create` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name,
///     image,
///     vcpus and memory were validated by clap and are read here by name.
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
/// which this one becomes when create answers.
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
///     `run_with` runs one call with today's deadline,
///     and `run_with_stop` runs one call that a signal may stop.
///     Their sibling is the listing runner in the same module.
/// Why:
///     A create asks Podman three ways and cleans up with the same configured command and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPodman } from './backend/podman/runner.ts';
/// ```
use crate::podman::podman_command::{
    PodmanCommand,
    parse_podman_command,
    run_with,
    run_with_stop,
};

/// Import one Podman call's streams and status.
/// What:
///     `ProgramAnswer` carries a call's exit status,
/// streams and deadline flag.
///     Its sibling is the stopped flag beside it.
/// Why:
///     Every Podman answer of a create is parsed or quoted by the same reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PodmanAnswer } from './backend/podman/runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the name and logging hand-over checks.
/// What:
///     `gcloud_name_error` words today's refusal of an invalid Podman machine name.
///     Its sibling `logging_differs_from_plain` spots another logger level or destination.
/// Why:
///     Those forms hand over or refuse with today's words before Podman starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validatePodmanName } from './backend/podman/config.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::{
    gcloud_name_error,
    logging_differs_from_plain,
};
/// Import the refusal line builder.
/// What:
///     `refused` builds exit status one with one `mvm: ` line.
///     Its sibling is today's `reportCliFailure`.
/// Why:
///     Every refusal here prints today's sentence and exits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the refusal line and exit status.
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::refused;
/// Import the shared hand-over checks and refusal words.
/// What:
///     `gcloud_name_error` words today's refusal of an invalid Podman machine name,
///     `names_verbose` and `names_host` spot a verbose failure or host alias,
///     `logging_differs_from_plain` spots another logger level or destination,
///     and `refused` builds exit status one with one `mvm: ` line.
///     Their sibling is today's `validatePodmanName` and `reportCliFailure`.
/// Why:
///     Those forms hand over or refuse with today's words before Podman starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validatePodmanName } from './backend/podman/config.ts';
/// ```
/// Import the verbose and host-alias spotters.
/// What:
///     `names_verbose` and `names_host` spot a verbose failure or host alias before `--`.
///     Their sibling is the logger destination check.
/// Why:
///     Those forms hand over before Podman starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed words before `--`.
/// ```
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import Podman's answer reader and output excerpt builder.
/// What:
///     `VM_PREFIX` is the prefix every container name mvm owns carries,
///     `listed_container_names` reads the names out of a listing answer,
///     and `podman_output_excerpt` quotes a failed command's output by its ends.
///     Their sibling is the machine-row reader used only by `list`.
/// Why:
///     A create names the full container,
///     checks the taken name from the listing,
///     and quotes failed answers the same way today's program does.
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

/// Import the ending-signal handler shared with Hyper-V exec.
/// What:
///     `watch_ending_signals` records the first ending signal,
///     `asked_to_end` tells whether one arrived,
///     and `ending_signal` names its number.
///     Their sibling is today's default signal death,
/// which this handler replaces until cleanup ends.
/// Why:
///     A stopped create must remove a container it made and then end with the same signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.on('SIGINT', ...) synchronously runs cleanup before process.exit.
/// ```
use crate::hyper_v::hyper_v_exec_answer::signals_asking_a_hyper_v_exec_to_end::{
    asked_to_end,
    ending_signal,
    watch_ending_signals,
};

/// Longest one `podman ps`,
/// `create`,
/// `start` or cleanup call may take,
/// copied from `CREATE_TIMEOUT_MS` in `package/mvm/cli/src/backend/podman/create.ts:33`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CREATE_TIMEOUT_MS = 300_000;
/// ```
const CREATE_TIMEOUT_MS: u64 = 300_000;
/// The hand-over checks and plain image choice.
/// What:
///     `handover_checks` decides which plain create forms this program answers.
///     Its sibling `words` builds the Podman create words.
/// Why:
///     The lock search and sweep check stay apart from the create steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanImageNamed } from './backend/podman/image-of-a-name.ts';
/// ```
#[path = "handover_checks.rs"]
mod handover_checks;
/// The sizes and Podman create words.
/// What:
///     `words` builds the memory word,
///     status phrase and create word list.
///     Its sibling `handover_checks` decides the plain image.
/// Why:
///     Podman receives the same words word for word from both programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli/src/backend/podman/create.ts
/// ```
#[path = "words.rs"]
mod words;

/// Import the hand-over checks this answer calls.
/// What:
///     `plain_image_of` reads the plain image choice or asks for a hand-over.
///     Its siblings `sweep_is_plain` and `no_lock_root` stay inside the checks module.
/// Why:
///     The answer hands over before Podman starts on those forms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanImageNamed } from './backend/podman/image-of-a-name.ts';
/// ```
use handover_checks::{
    plain_image_of,
    sweep_is_plain,
};
/// Import the create words and size floors this answer calls.
/// What:
///     `create_words` builds today's Podman word list.
///     Its siblings `status_word` and the size floors stay beside it.
/// Why:
///     Podman receives the same words word for word from both programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli/src/backend/podman/create.ts
/// ```
use words::{
    DEFAULT_CONTAINER_MEMORY_GIB,
    DEFAULT_CONTAINER_VCPUS,
    create_words,
    status_word,
};

/// Remove a container a stopped create made and end with the same signal.
/// What:
///     `fn end_by_signal() -> !` restores the default signal disposition and raises the recorded signal,
///     or exits with 130 when no signal was recorded.
///     Its sibling is today's default death,
/// which runs no cleanup.
/// Why:
///     The caller sees the same signal while the container is already removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endBySignal() { const signal = endingSignal(); process.kill(process.pid, signal); }
/// ```
fn end_by_signal() -> ! {
    if let Some(signal) = ending_signal() {
        // SAFETY: restoring the default disposition and raising the recorded signal ends this process.
        unsafe {
            libc::signal(signal, libc::SIG_DFL);
            libc::raise(signal);
        }
        std::process::exit(128 + signal);
    }
    std::process::exit(130);
}

/// Remove one container after a stopped create and ignore every failure.
/// What:
///     `fn remove_stopped_container(command_words: &PodmanCommand, full_name: &str)` runs today's `podman rm --force --time 0`
///     with the create deadline and discards its answer.
///     Its siblings are the failed-start cleanup and today's `rm --force` on a failed start.
/// Why:
///     A stopped create leaves no container,
/// and a removal failure must not hide the signal ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runPodman({ args: ['rm', '--force', '--time', '0', fullName], deadlineMs: CREATE_TIMEOUT_MS });
/// ```
fn remove_stopped_container(
    command_words: &PodmanCommand,
    full_name: &str,
) {
    let _ = run_with(
        command_words,
        &["rm", "--force", "--time", "0", full_name],
        CREATE_TIMEOUT_MS,
    );
}

/// Answer a `create` call on the Podman backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer(matches: &ArgMatches, raw_words: &[String]) -> SizesAnswer` refuses a broken name,
///     hands every other form over before Podman is asked,
///     runs today's listing,
///     `podman create` and `podman start`,
///     removes the container when start fails or a signal stops the create,
///     and answers today's lines and status.
///     Its sibling is today's `runCreate` with `podmanCreate`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerPodmanCreate(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
) -> SizesAnswer {
    // What: the one name word clap required.
    // Why:  every create names the machine it makes.
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: every option outside the plain sizes and plain image.
    // Why:  those forms are today's program's and hand over before Podman starts.
    if matches.get_one::<String>("from").is_some()
        || matches.get_one::<String>("server-type").is_some()
        || matches.get_one::<String>("delete-after").is_some()
        || matches.get_one::<String>("end-with-process").is_some()
        || matches.get_one::<String>("location").is_some()
        || matches.get_one::<String>("needs-vm").is_some()
        || matches.get_one::<String>("network").is_some()
        || matches.get_one::<u64>("quota-wait-seconds").is_some()
        || matches.get_one::<String>("rental").is_some()
        || matches.get_one::<String>("screen").is_some()
        || matches.get_one::<u64>("disk-gib").is_some()
    {
        return SizesAnswer::HandOver;
    }
    // What: whether the raw call names `--verbose` or `--host` before `--`.
    // Why:  today's verbose report and host-alias refusal are handed over before Podman starts.
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    // What: whether today's logger would print debug lines or route lines elsewhere.
    // Why:  that logger belongs to today's program.
    if logging_differs_from_plain() {
        return SizesAnswer::HandOver;
    }
    // What: whether today's sweep would print a line, start a worker or read an uncertain record.
    // Why:  that sweep runs before create in today's program.
    if !sweep_is_plain() {
        return SizesAnswer::HandOver;
    }
    // What: today's refusal of a broken name, or nothing when it is valid.
    // Why:  an invalid name changes nothing and today's program refuses it before Podman runs.
    if let Some(message) = gcloud_name_error(name.as_str()) {
        return refused(message);
    }
    // What: the parsed Podman command words, or nothing when the variable is malformed.
    // Why:  a malformed variable is today's config refusal, handed over before Podman starts.
    let Some(command_words) = parse_podman_command() else {
        return SizesAnswer::HandOver;
    };
    // What: the plain image reference, or nothing when the image or lock needs today's program.
    // Why:  images other than the plain one and a lock's dev-tools choice hand over before Podman starts.
    let image: Option<String> = matches.get_one::<String>("image").cloned();
    let Some(chosen_image) = plain_image_of(image.as_deref()) else {
        return SizesAnswer::HandOver;
    };
    // What: whether the ending-signal handler could be installed.
    // Why:  a stopped create must clean up, so a system refusing the handler hands the call over.
    if watch_ending_signals().is_err() {
        return SizesAnswer::HandOver;
    }
    // What: the processors and memory Podman is asked for.
    // Why:  each number defaults independently as today's container allocation does.
    let vcpus: u64 = matches
        .get_one::<u64>("vcpus")
        .copied()
        .unwrap_or(DEFAULT_CONTAINER_VCPUS);
    let memory_gib: u64 = matches
        .get_one::<u64>("memory")
        .copied()
        .unwrap_or(DEFAULT_CONTAINER_MEMORY_GIB);
    // What: the full container name Podman knows this machine by.
    // Why:  today's listing, create and start name this exact container.
    let full_name: String = format!("{VM_PREFIX}{name}");
    // What: the listing answer and whether a signal stopped it.
    // Why:  a taken name is refused before create from this answer.
    let (before, stopped_before): (ProgramAnswer, bool) = match run_with_stop(
        &command_words,
        &[
            "ps",
            "--all",
            "--filter",
            "label=mvm=true",
            "--format",
            "json",
        ],
        CREATE_TIMEOUT_MS,
        asked_to_end,
    ) {
        Ok(found) => found,
        Err(sentence) => return refused(sentence),
    };
    if stopped_before || asked_to_end() {
        end_by_signal()
    }
    if before.status != Some(0) {
        return refused(format!(
            "podman ps failed before creating {full_name}: {}",
            podman_output_excerpt(&before)
        ));
    }
    // What: every full container name this listing answer carries, or today's unreadable-answer refusal.
    // Why:  the exact full name decides whether the name is taken.
    let names: Vec<String> = match listed_container_names(before.stdout.as_str()) {
        Ok(found) => found,
        Err(message) => return refused(message),
    };
    for listed in names {
        if listed == full_name {
            return refused(format!(
                "a container named {full_name} already exists on this workstation"
            ));
        }
    }
    // What: the words `podman create` receives.
    // Why:  both programs must give Podman these exact words.
    let words: Vec<String> = create_words(
        name.as_str(),
        full_name.as_str(),
        vcpus,
        memory_gib,
        chosen_image,
    );
    let create_arguments: Vec<&str> = words.iter().map(String::as_str).collect();
    // What: what `podman create` answered, and whether a signal stopped it.
    // Why:  a stopped create must remove any container it made before ending.
    let (created, stopped_create): (ProgramAnswer, bool) = match run_with_stop(
        &command_words,
        create_arguments.as_slice(),
        CREATE_TIMEOUT_MS,
        asked_to_end,
    ) {
        Ok(found) => found,
        Err(sentence) => return refused(sentence),
    };
    if stopped_create || asked_to_end() {
        remove_stopped_container(&command_words, full_name.as_str());
        end_by_signal()
    }
    if created.status != Some(0) {
        return refused(format!(
            "podman create {full_name} exited {}: {}",
            status_word(created.status),
            podman_output_excerpt(&created)
        ));
    }
    // What: what `podman start` answered, and whether a signal stopped it.
    // Why:  a failed start removes the container just created, as today's program does.
    let (started, stopped_start): (ProgramAnswer, bool) = match run_with_stop(
        &command_words,
        &["start", full_name.as_str()],
        CREATE_TIMEOUT_MS,
        asked_to_end,
    ) {
        Ok(found) => found,
        Err(sentence) => return refused(sentence),
    };
    if stopped_start || asked_to_end() {
        remove_stopped_container(&command_words, full_name.as_str());
        end_by_signal()
    }
    if started.status != Some(0) {
        let _ = run_with(
            &command_words,
            &["rm", "--force", full_name.as_str()],
            CREATE_TIMEOUT_MS,
        );
        return refused(format!(
            "podman start {full_name} exited {}: {}",
            status_word(started.status),
            podman_output_excerpt(&started)
        ));
    }
    // What: the answered create with today's note on standard error and no further standard output.
    // Why:  today's command line prints the made machine's note and exits zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { stdout: '', stderr: `mvm: ${fullName} is a container on this workstation (podman) at 0.0000 USD per hour\n`, status: 0 };
    // ```
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!(
            "mvm: {full_name} is a container on this workstation (podman) at 0.0000 USD per hour\n"
        ),
        status: 0,
    };
}
