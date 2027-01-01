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
use crate::gcloud_sizes_settings::SizesAnswer;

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
use crate::podman_command::{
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
use crate::running_a_program_with_a_deadline::ProgramAnswer;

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
use crate::beam_list_command::{
    names_host,
    names_verbose,
};
use crate::destroy_checks::{
    gcloud_name_error,
    logging_differs_from_plain,
};
use crate::destroy_text::{
    refused,
    write_info_line,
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
use crate::podman_list_reading::{
    VM_PREFIX,
    listed_container_names,
    podman_output_excerpt,
};

/// Import the provider-record readers the sweep check uses.
/// What:
///     `provider_records_dir` finds the record folder,
///     `sweep_line_waits_for` spots a pending sweep line,
///     `records_in` reads the plain records,
///     `computer_mark` names this computer,
///     and `owner_is_alive` checks a recorded owner.
///     Their sibling is the listing's shared record reader.
/// Why:
///     Today's create runs the sweep before the backend create,
///     so any sweep work or uncertain record is handed over before Podman is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sweepEndedRunMachines } from './backend/run-owned-machines.ts';
/// ```
use crate::reading_provider_records::{
    computer_mark,
    owner_is_alive,
    provider_records_dir,
    records_in,
    sweep_line_waits_for,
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
use crate::hyper_v_exec_answer::signals_asking_a_hyper_v_exec_to_end::{
    asked_to_end,
    ending_signal,
    watch_ending_signals,
};

/// Import the cgroup disk-weight probe shared with the container-limit rules.
/// What:
///     `disk_weight_arguments` builds the two weight options or none when the machine lacks io.weight.
///     Its sibling is the TypeScript `diskWeightArguments` in `package/container-limit/core`.
/// Why:
///     Every started container of ours carries the shared bounds and both programs pass the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { diskWeightArguments } from '@monochromatic-dev/container-limit-core/ts';
/// ```
use crate::podman_create_disk_weight::disk_weight_arguments;

/// Import the operating-system path and filesystem reads.
/// What:
///     `Path` and `PathBuf` name folders and `fs::metadata` probes whether a lock file stands.
///     Their sibling is `env::current_dir`,
/// which names the starting folder.
/// Why:
///     The default image checks for the lock file above the working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { access } from 'node:fs/promises';
/// ```
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::{
    Path,
    PathBuf,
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

/// Environment variable overriding the folder the lock search starts from,
/// copied from `DEV_TOOLS_LOCK_ROOT_ENV` in `package/mvm/cli/src/dev-tools-image.ts:35`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_LOCK_ROOT_ENV = 'MVM_DEV_TOOLS_LOCK_ROOT';
/// ```
const DEV_TOOLS_LOCK_ROOT_ENV: &str = "MVM_DEV_TOOLS_LOCK_ROOT";

/// The lock file whose presence sends the default image choice to today's program,
/// copied from `TOOLCHAIN_LOCK_FILE_NAME` in `package/mvm/cli/src/backend/run-commit/run-commit-work-needs.ts`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_LOCK_FILE_NAME = 'chromapm.lock.json';
/// ```
const TOOLCHAIN_LOCK_FILE_NAME: &str = "chromapm.lock.json";

/// Plain Ubuntu image a container is created from when no dev-tools image is chosen,
/// copied from `PODMAN_BASE_IMAGE` in `package/mvm/cli/src/backend/podman/config.ts:55`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_BASE_IMAGE = 'docker.io/library/ubuntu:26.04';
/// ```
const PODMAN_BASE_IMAGE: &str = "docker.io/library/ubuntu:26.04";

/// The line today's program logs when no lock file is found,
/// copied from `NO_LOCK_PODMAN_IMAGE_NOTE` in `package/mvm/cli/src/backend/podman/default-image.ts:38`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_LOCK_PODMAN_IMAGE_NOTE = 'mvm: no chromapm.lock.json was found, so the plain ubuntu container image is used without the repository dev tools';
/// ```
const NO_LOCK_PODMAN_IMAGE_NOTE: &str = "mvm: no chromapm.lock.json was found, so the plain ubuntu container image is used without the repository dev tools";

/// Provider word whose records the sweep check reads,
/// copied from `podman` in `package/mvm/cli/src/background-sweeps-for-a-command.ts:117`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PODMAN_PROVIDER = 'podman';
/// ```
const PODMAN_PROVIDER: &str = "podman";

/// Container allocation floor for vCPUs when the caller wrote none,
/// copied from `DEFAULT_FLOOR_VCPUS` in `package/mvm/cli/src/backend/size-request.ts:198`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_CONTAINER_VCPUS = 4;
/// ```
const DEFAULT_CONTAINER_VCPUS: u64 = 4;

/// Container allocation floor for memory in GiB when the caller wrote none,
/// copied from `DEFAULT_FLOOR_MEMORY_GIB` in `package/mvm/cli/src/backend/size-request.ts:214`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_CONTAINER_MEMORY_GIB = 8;
/// ```
const DEFAULT_CONTAINER_MEMORY_GIB: u64 = 8;

/// Smallest memory a Podman container gets in MiB,
/// copied from `MINIMUM_PODMAN_MEMORY_MIB` in `package/mvm/cli/src/backend/podman/create.ts:42`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_PODMAN_MEMORY_MIB = 128;
/// ```
const MINIMUM_PODMAN_MEMORY_MIB: f64 = 128.0;

/// Mebibytes in one gibibyte,
/// copied from `MEBIBYTES_PER_GIBIBYTE` in `package/mvm/cli/src/backend/podman/create.ts:38`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEBIBYTES_PER_GIBIBYTE = 1024;
/// ```
const MEBIBYTES_PER_GIBIBYTE: f64 = 1024.0;

/// Format a Podman memory size in MiB as today's program writes it,
/// including the `m` suffix.
/// What:
///     `fn memory_word(memory_gib: u64) -> String` multiplies the GiB by 1024,
///     rounds as JavaScript's `Math.round` does,
///     keeps at least the minimum MiB,
///     and appends `m`.
///     Its sibling is `podmanAllocation` in today's program.
/// Why:
///     Podman is given exactly the memory word today's program gives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const memoryWord = (gib) => `${String(Math.max(128, Math.round(gib * 1024)))}m`;
/// ```
fn memory_word(memory_gib: u64) -> String {
    let raw_mib: f64 = (memory_gib as f64 * MEBIBYTES_PER_GIBIBYTE).round();
    let chosen_mib: f64 = raw_mib.max(MINIMUM_PODMAN_MEMORY_MIB);
    return format!("{chosen_mib:.0}m");
}

/// Word today's program prints for a command status,
/// or `without a status` when the program died by a signal.
/// What:
///     `fn status_word(answer: &ProgramAnswer) -> String` reads the status or substitutes today's phrase.
///     Its sibling is `ProgramAnswer.timed_out` for the deadline phrase.
/// Why:
///     Both failed create and failed start messages print the same status phrase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const statusWord = (answer) => String(answer.status ?? 'without a status');
/// ```
fn status_word(answer: &ProgramAnswer) -> String {
    return match answer.status {
        Some(code) => format!("{code}"),
        None => String::from("without a status"),
    };
}

/// Whether no `chromapm.lock.json` stands at or above the lock root.
/// What:
///     `fn no_lock_root() -> Option<bool>` resolves `MVM_DEV_TOOLS_LOCK_ROOT` or the working folder,
///     walks its ancestors checking for the lock file,
///     and answers whether none stands or nothing when the probe cannot tell.
///     Its sibling is today's `devToolsLockRoot` and `lockRootOf`.
/// Why:
///     A lock above the folder chooses a dev-tools image by another question,
///     so this step hands over;
///     a proved absence prints today's note and uses the plain image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function noLockRoot() { const override = process.env.MVM_DEV_TOOLS_LOCK_ROOT ?? ''; const start = resolve(override === '' ? process.cwd() : override); for (let current = start; ; current = dirname(current)) { if (await pathExists(join(current, 'chromapm.lock.json'))) return false; if (dirname(current) === current) return true; } }
/// ```
fn no_lock_root() -> Option<bool> {
    let override_text: String = env::var(DEV_TOOLS_LOCK_ROOT_ENV).unwrap_or_default();
    let start: PathBuf = if override_text.is_empty() {
        match env::current_dir() {
            Ok(found) => found,
            Err(_) => return Option::None,
        }
    } else {
        match std::path::absolute(Path::new(override_text.as_str())) {
            Ok(found) => found,
            Err(_) => return Option::None,
        }
    };
    let mut current: PathBuf = start;
    loop {
        let candidate: PathBuf = current.join(TOOLCHAIN_LOCK_FILE_NAME);
        match fs::metadata(candidate.as_path()) {
            Ok(_) => return Some(false),
            Err(error)
                if error.kind() == ErrorKind::NotFound
                    || error.kind() == ErrorKind::NotADirectory => {}
            Err(_) => return Option::None,
        }
        let Some(parent) = current.parent() else {
            return Some(true);
        };
        if parent == current.as_path() {
            return Some(true);
        }
        current = parent.to_path_buf();
    }
}

/// Whether today's provider-record sweep would do nothing for this create.
/// What:
///     `fn sweep_is_plain() -> bool` checks the record folder and pending lines,
///     reads plain records and this computer's mark,
///     and answers false when a waiting line,
///     an ended owner,
///     or an uncertain read would make today's program print or start a worker.
///     Its sibling is `worktrees_for_listing` plus today's `sweepEndedRunMachines`.
/// Why:
///     A hand-over before Podman keeps the sweep's lines and worker the same as today's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sweepIsPlain() { const dir = providerRecordsDir(); if (!dir) return false; if (await sweepLineWaitsFor(dir, 'podman') !== false) return false; const records = await recordsIn(dir); if (!records) return false; const mark = await computerMark(); if (!mark) return false; for (const r of records) if (r.provider === 'podman' && r.runOwned && (r.computer ?? '') === mark && !(await ownerIsAlive(r))) return false; return true; }
/// ```
fn sweep_is_plain() -> bool {
    let Some(records_dir) = provider_records_dir() else {
        return false;
    };
    if sweep_line_waits_for(records_dir.as_path(), PODMAN_PROVIDER) != Some(false) {
        return false;
    }
    let Some(records) = records_in(records_dir.as_path()) else {
        return false;
    };
    let Some(mark) = computer_mark() else {
        return false;
    };
    for record in records.iter() {
        if record.provider != PODMAN_PROVIDER || !record.run_owned {
            continue;
        }
        if record.computer.as_deref().unwrap_or("") != mark.as_str() {
            continue;
        }
        if owner_is_alive(record) != Some(true) {
            return false;
        }
    }
    return true;
}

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

/// Read the plain image choice or ask for a hand-over.
/// What:
///     `fn plain_image_of(image: Option<&str>) -> Option<&'static str>` answers the plain base image
///     for no image name,
///     `ubuntu`,
///     empty text and `ubuntu-plain`,
///     and nothing when another image name is given or a lock file decides the default image.
///     Its sibling is today's `podmanImageNamed` and `ensureDefaultPodmanImage`.
/// Why:
///     Images other than the plain one and a lock's dev-tools choice are handed over before Podman starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function plainImageOf(image) { if (image === undefined || image === '' || image === 'ubuntu') { if (!await noLockRoot()) return undefined; info(NO_LOCK_NOTE); return PODMAN_BASE_IMAGE; } if (image === 'ubuntu-plain') return PODMAN_BASE_IMAGE; return undefined; }
/// ```
fn plain_image_of(image: Option<&str>) -> Option<&'static str> {
    match image {
        Option::None | Some("") | Some("ubuntu") => {
            match no_lock_root() {
                Some(true) => {}
                _ => return Option::None,
            }
            write_info_line(
                "[ensureDefaultPodmanImage]",
                String::from(NO_LOCK_PODMAN_IMAGE_NOTE),
            );
            // What: the plain Ubuntu base image reference.
            // Why:  today's no-lock choice uses this exact reference.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return PODMAN_BASE_IMAGE;
            // ```
            return Some(PODMAN_BASE_IMAGE);
        }
        Some("ubuntu-plain") => return Some(PODMAN_BASE_IMAGE),
        _ => return Option::None,
    }
}

/// Build the `podman create` words today's program asks for.
/// What:
///     `fn create_words(...) -> Vec<String>` builds the labels,
///     sizes,
///     shared disk-weight arguments,
///     image and idle command in today's order.
///     Its sibling is today's `args` array inside `podmanCreate`.
/// Why:
///     Podman receives the same words word for word from both programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = ['create', '--name', fullName, '--label', 'mvm=true', '--label', `mvm-name=${name}`, '--cpus', String(processors), '--memory', `${memoryMiB}m`, ...diskWeightArguments(), image, 'sleep', 'infinity'];
/// ```
fn create_words(
    name: &str,
    full_name: &str,
    vcpus: u64,
    memory_gib: u64,
    image: &str,
) -> Vec<String> {
    let mut words: Vec<String> = vec![
        String::from("create"),
        String::from("--name"),
        String::from(full_name),
        String::from("--label"),
        String::from("mvm=true"),
        String::from("--label"),
        format!("mvm-name={name}"),
        String::from("--cpus"),
        format!("{vcpus}"),
        String::from("--memory"),
        memory_word(memory_gib),
    ];
    let weight_arguments: Vec<String> = disk_weight_arguments();
    for argument in weight_arguments {
        words.push(argument);
    }
    words.push(String::from(image));
    words.push(String::from("sleep"));
    words.push(String::from("infinity"));
    return words;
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
        return end_by_signal();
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
        return end_by_signal();
    }
    if created.status != Some(0) {
        return refused(format!(
            "podman create {full_name} exited {}: {}",
            status_word(&created),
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
        return end_by_signal();
    }
    if started.status != Some(0) {
        let _ = run_with(
            &command_words,
            &["rm", "--force", full_name.as_str()],
            CREATE_TIMEOUT_MS,
        );
        return refused(format!(
            "podman start {full_name} exited {}: {}",
            status_word(&started),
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
