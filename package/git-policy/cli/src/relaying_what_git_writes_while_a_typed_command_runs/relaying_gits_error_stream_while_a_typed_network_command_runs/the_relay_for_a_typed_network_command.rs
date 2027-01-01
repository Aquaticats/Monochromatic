//! What:
//!  The relay a typed network command gets when ssh or HTTP(S) carries its remote:
//!  read the remote,
//!  install the signal relay,
//!  start Git as this process's child with its error stream on a pseudo-terminal or a pipe,
//!  read that stream to the child's end,
//!  print the sentence that names the next step after a refusal,
//!  and retry an HTTP(S) connection that was refused or reset before any data moved.
//! Why:
//!  Every caller asks this before it replaces the process or starts a child,
//!  so one decision serves the plain forward,
//!  the coordinated run,
//!  the settled copy and the wrapper's own steps:
//!  a command neither ssh nor HTTP(S) carries,
//!  an `ls-remote` or `remote update` over ssh,
//!  a remote Git cannot name,
//!  or a URL this wrapper cannot word all keep the process replacement they have.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // relayWhenSshCarries(git, argv, overlay, owner) : { outcome, code } | undefined  // undefined = keep the process replacement
//! ```

// What: `OsString` is owned operating-system text of raw bytes
//       (its sibling `String` must hold UTF-8, and `&OsStr` is the borrowed view of the same bytes).
// Why:  The person's arguments and the overlay are passed to Git without being decoded,
//       because Git compares them byte for byte.
//
// In TS you'd write (pseudocode):
// ```ts
// // process.argv entries, byte-preserving.
// ```
use std::ffi::OsString;
// What: `Path` is a borrowed filesystem path of raw bytes
//       (its owned sibling is `PathBuf`, and `&str` is text that cannot hold a non-UTF-8 name).
// Why:  The real Git and a probe's folder are read exactly as the caller found them.
//
// In TS you'd write (pseudocode):
// ```ts
// // a filesystem path, compared byte for byte.
// ```
use std::path::Path;
// What: `StartOwner` says who a real-Git start runs for, the wrapper's own work or the person's typed command.
// Why:  The owner decides the `core.fsmonitor` setting the child gets, so a relayed command is the same command.
//
// In TS you'd write (pseudocode):
// ```ts
// type StartOwner = 'wrapper' | 'person';
// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner;
// What: `git_command` builds the child exactly as the process replacement would have:
//       the arguments, the hooks-off prefix and the marker.
// Why:  A relayed command must be the same command, with one stream connected differently.
//
// In TS you'd write (pseudocode):
// ```ts
// const command = gitCommand(git, argv, overlay, owner);
// ```
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::{GitRunFailure,git_command};
// What: `ChildOutcome` is how Git ended: a code, or the signal that ended it.
// Why:  The relay answers the ending in the shape its callers end by.
//
// In TS you'd write (pseudocode):
// ```ts
// type ChildOutcome = { exited: number } | { signaled: number };
// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::ChildOutcome;
// What: `SignalGuard` owns this process's relaying handlers and puts them back when it drops.
// Why:  A signal sent to the wrapper must reach the child, or the person's Ctrl-C stops the wrapper and leaves Git.
//
// In TS you'd write (pseudocode):
// ```ts
// const guard = SignalGuard.install(); // throws when a handler cannot be installed
// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::passing_signals_to_the_child::SignalGuard;
// What: `Target` is the host the person's remote names, and `target_of` builds it from the URL's own grammar.
// Why:  The sentence printed after a refusal names the host, and a sentence without one names no next step.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type Target, targetOf } from './a-target-the-sentence-may-name';
// ```
use super::a_target_the_sentence_may_name::{
    Target,
    target_of,
};
// What: The two halves of the error-stream relay, and the shape K2 decides between.
// Why:  The child's stream is a terminal or a pipe, decided once before it starts, and the same reading serves both.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ErrorStreamShape, RelayedErrorStream, readToTheChildSEnd, shapeOfThisProcess, startRelaying } from './git-error-stream-relayed-as-it-arrives';
// ```
use super::git_error_stream_relayed_as_it_arrives::{
    ErrorStreamShape,
    RelayedErrorStream,
    read_to_the_child_s_end,
    shape_of_this_process,
    start_relaying,
};
// What: `TypedNetworkCommandEnding` says how the relayed command ended.
// Why:  A code passes through and a signal is this process's to end by, in the file that holds that answer.
//
// In TS you'd write (pseudocode):
// ```ts
// type TypedNetworkCommandEnding = { ran: number } | { signalled: number };
// ```
use super::the_ending_of_a_typed_network_command::TypedNetworkCommandEnding;
// What: `TypedNetworkCommand` is one of the six commands ssh or HTTP(S) may carry a remote for.
// Why:  HTTP(S) relays all six, ssh relays only the four the decision names, and the relay reads its words from this value.
//
// In TS you'd write (pseudocode):
// ```ts
// type TypedNetworkCommand = 'clone' | 'fetch' | 'pull' | 'push';
// ```
use super::the_options_before_the_remote::TypedNetworkCommand;
// What: The command, its remote read and the host the sentence names, plus whether ssh carries the remote.
// Why:  The relay asks Git for the URL in the repository the command names, and only an ssh remote is relayed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RemoteRead, remoteReadFor, remoteUrl, sshCarries, typedCommand } from './the-remote-a-typed-command-names';
// ```
use super::the_remote_a_typed_command_names::{
    RemoteRead,
    remote_read_for,
    remote_url,
    ssh_carries,
    typed_command,
};
// What: `print_after_a_refusal` reads Git's tail and writes the next step's sentence when it holds a refusal.
// Why:  The person reads one sentence after OpenSSH's own words, and only when the end was non-zero.
//
// In TS you'd write (pseudocode):
// ```ts
// printAfterARefusal(keptTail, endedWith, target);
// ```
use super::the_sentence_after_the_refusal::print_after_a_refusal;
// What: The one reading of Git's reference-refusal words, which the automatic push's reconcile uses too.
// Why:  A fetch that met another fetch reads the same words, and a second reading could drift from the push's.
//
// In TS you'd write (pseudocode):
// ```ts
// import { UpdateRefRefusal, updateRefRefusalKindOf } from './auto_push_reconcile_branch_move';
// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_branch_move::update_ref_refusal_kind_of;
// What: The automatic push's reconcile attempt bound.
// Why:  A typed fetch that meets the same reference race repeats up to the same number of attempts.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MAX_RECONCILE_ATTEMPTS } from './words_and_limits_of_a_reconcile';
// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::MAX_RECONCILE_ATTEMPTS;

/// What:
///  How many attempts a typed fetch makes when every failure it met is a reference race.
/// Why:
///  It is the automatic push's reconcile bound (`MAX_RECONCILE_ATTEMPTS`),
///  which repeats a branch that moved up to that many attempts,
///  so a fetch that meets the same race is bounded the same way.
const MAX_FETCH_REFERENCE_RACE_ATTEMPTS: u32 = MAX_RECONCILE_ATTEMPTS;

/// What:
///  Whether every failure Git printed on standard error was a reference that stood at another value than expected,
///  or a reference lock another writer held.
/// Why:
///  Only this race may be asked again;
///  any other failure keeps Git's own output,
///  order and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onlyAReferenceRaceRefusal(stderr: Buffer): boolean;
/// ```
fn only_a_reference_race_refusal(stderr: &[u8]) -> bool {
    let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(stderr);
    let mut saw_a_failure: bool = false;
    for line in text.lines() {
        let trimmed: &str = line.trim_start();
        if trimmed.starts_with("error: ") || trimmed.starts_with("fatal: ") {
            match update_ref_refusal_kind_of(trimmed.as_bytes()) {
                Some(_race) => saw_a_failure = true,
                None => return false,
            }
        } else if trimmed.starts_with("! ") && !line.contains("(unable to update local ref)") {
            return false;
        }
    }
    return saw_a_failure;
}

/// What:
///  The relay for a typed network command whose remote ssh or HTTP(S) carries,
///  and for every typed fetch,
///  or nothing when this command keeps its process replacement.
/// Why:
///  Every caller asks this before it replaces the process or starts a child,
///  so one decision serves the plain forward,
///  the coordinated run,
///  the settled copy and the wrapper's own steps:
///  a typed fetch is relayed whatever transports its remote,
///  a command neither ssh nor HTTP(S) carries,
///  an `ls-remote` or `remote update` over ssh,
///  a remote Git cannot name,
///  or a URL this wrapper cannot word all keep today's behaviour.
///  A typed fetch whose every failure is a reference race asks again up to the automatic push's bound.
///  An `Err` distinguishes failure to start Git from losing its result after it started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function relayWhenSshCarries(git, argv, overlay, owner): Result<TypedNetworkCommandEnding> | undefined
/// ```
pub fn relay_when_a_transport_carries(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
    owner: StartOwner,
) -> Option<Result<TypedNetworkCommandEnding, GitRunFailure>> {
    // What: `(command, region, prefix)` names the typed command, its own words, and Git's global options before it.
    // Why:   Only the six network commands are relayed, and the remote is read in the repository those options name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const typed = typedCommand(argv); if (!typed) return undefined;
    // ```
    let (command, region, prefix): (TypedNetworkCommand, &[OsString], &[OsString]) =
        match typed_command(arguments) {
            Some(named) => named,
            // What: `None` ends this function with no relay, and the line says which command word was read.
            // Why:   A decision that nothing relays must be readable when a person asks why a command named no next step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // debug('typedNetworkCommandRelay', 'not one of the six network commands'); return undefined;
            // ```
            None => {
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                    "typedNetworkCommandRelay",
                    "not one of the six typed network commands, so the process replacement it has stays",
                );
                return None;
            }
        };
    // What: `fetch` is true for a typed fetch, which asks again after a reference race whatever transport carries it.
    // Why:  A local fetch meets another fetch's write as well as a network one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fetch = command === 'fetch';
    // ```
    let fetch: bool = command == TypedNetworkCommand::Fetch;
    // What: `RemoteRead` says where the URL comes from: a clone's own word, or a remote the repository knows.
    // Why:   The two need different questions to Git, and a fetch with no named remote still asks again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = remoteReadFor(command, region); if (!read && !fetch) return undefined;
    // ```
    let read: Option<RemoteRead<'_>> = match remote_read_for(command, region) {
        Some(named) => Some(named),
        None if fetch => None,
        None => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "typedNetworkCommandRelay",
                "the command's remote could not be read from its words, so the process replacement it has stays",
            );
            return None;
        }
    };
    // What: `String` is the URL Git answers with; `None` means Git refused the question.
    // Why:   An unknown remote keeps today's behaviour instead of a relay over a transport nobody read,
    //        and a fetch keeps its retry even when Git names no URL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const url = read ? remoteUrl(command, read, git, overlay) : undefined; if (!url && !fetch) return undefined;
    // ```
    let url: Option<String> = match read {
        Some(readable) => remote_url(command, &readable, prefix, real_git, overlay),
        None => None,
    };
    if let Some(address) = url.as_deref() {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "typedNetworkCommandRelay",
            format!("the remote is {address}").as_str(),
        );
    } else if !fetch {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "typedNetworkCommandRelay",
            "Git answered no URL for this command's remote, so the process replacement it has stays",
        );
        return None;
    }
    let ssh: bool = url.as_deref().is_some_and(ssh_carries);
    let http: bool = url
        .as_deref()
        .is_some_and(super::the_remote_a_typed_command_names::http_carries);
    // What: `ssh_relays` is true only for the four commands the ssh sentence belongs to.
    // Why:  An ls-remote or remote update over ssh keeps the process replacement it had before HTTP(S) retry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sshRelays = ssh && ['clone', 'fetch', 'pull', 'push'].includes(command);
    // ```
    let ssh_relays: bool = ssh
        && matches!(
            command,
            TypedNetworkCommand::Clone
                | TypedNetworkCommand::Fetch
                | TypedNetworkCommand::Pull
                | TypedNetworkCommand::Push
        );
    if !fetch && !ssh_relays && !http {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "typedNetworkCommandRelay",
            if ssh {
                "an ls-remote or remote update over ssh keeps the process replacement it had"
            } else {
                "neither ssh nor HTTP(S) carries this remote, so the process replacement it has stays"
            },
        );
        return None;
    }
    // What: `Target` is the host as the person's remote names it, and the words an `ssh` command needs.
    // Why:   The sentence cannot name a next step without a host it may print, and a local fetch has no host.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = url ? targetOf(url) : undefined; if (!target && !fetch) return undefined;
    // ```
    let target: Option<Target> = match url.as_deref().and_then(target_of) {
        Some(named) => Some(named),
        None if fetch => None,
        None => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "typedNetworkCommandRelay",
                "the remote names no host a sentence may print, so the process replacement it has stays",
            );
            return None;
        }
    };
    // What: `Ok(guard)` owns this process's relaying handlers; the sibling answer is a system call that failed.
    // Why:   A signal sent to the wrapper must reach Git, and where no handler can be installed the command keeps the
    //        process replacement it has today, which lets the signal reach Git as it always did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let guard; try { guard = SignalGuard.install(); } catch (error) { warn(...); return undefined; }
    // ```
    let guard: SignalGuard = match SignalGuard::install() {
        Ok(installed) => installed,
        Err(error) => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
                "typedNetworkCommandRelay",
                format!("no signal relay could be installed ({error}), so this command keeps the process replacement it had").as_str(),
            );
            return None;
        }
    };
    // What: `shape` is K2's one answer, from one `isatty` call on this process's standard error.
    // Why:   The child's stream is decided before it starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shape = isatty(2) ? 'terminal' : 'pipe';
    // ```
    let shape: ErrorStreamShape = shape_of_this_process();
    // What: `git_command` builds the child exactly as the process replacement would have, so the arguments, the hooks-off
    //       prefix and the marker are the same in both shapes.
    // Why:   A relayed command must be the same command, with one stream connected differently, and the relay takes it by
    //        value so this process's own handle on that stream is closed once the child runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = gitCommand(git, argv, overlay, owner);
    // ```
    let mut failed_try: u32 = 1;
    let mut reference_attempt: u32 = 1;
    loop {
        let mut git_to_run: std::process::Command =
            git_command(real_git, arguments, overlay, owner);
        if fetch {
            git_to_run.stdout(std::process::Stdio::piped());
        }
        // What: Keep the point of failure when setting up the relay.
        // Why:  Git may already be running by the time the wrapper connects to its error stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let start; try { start = startRelaying(shape, guard, command); } catch (error) { return { error }; }
        // ```
        let started: super::git_error_stream_relayed_as_it_arrives::RelayedStart =
            match start_relaying(shape, Some(&guard), git_to_run) {
                Ok(running) => running,
                Err(error) => return Some(Err(error)),
            };
        // What: `RelayedErrorStream` is the child's end and the tail of what it wrote.
        // Why:   The sentence reads that tail, and the end is Git's answer to the person.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relayed = readToTheChildSEnd(start);
        // ```
        let mut stderr_bytes: Vec<u8> = Vec::new();
        let relayed: RelayedErrorStream = if fetch {
            match read_to_the_child_s_end(started, &mut stderr_bytes) {
                Ok(finished) => finished,
                Err(error) => return Some(Err(GitRunFailure::AfterStart(error))),
            }
        } else {
            match read_to_the_child_s_end(started, &mut std::io::stderr()) {
                Ok(finished) => finished,
                Err(error) => return Some(Err(GitRunFailure::AfterStart(error))),
            }
        };
        // The repository's record names this Git, so a lock it takes is explainable after this process is gone.
        crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::note_child_started(relayed.child_number);
        // What: `match` picks by variant: a code passes through and a signal is kept for the caller to end by.
        // Why:   The sentence is printed for every non-zero end before the caller decides how to end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const code = 'exited' in relayed.outcome ? relayed.outcome.exited : 128 + relayed.outcome.signaled;
        // printAfterARefusal(relayed.kept, code, target);
        // return 'exited' in relayed.outcome ? { ran: code } : { signalled: relayed.outcome.signaled };
        // ```
        let (ended_with, ending): (i32, TypedNetworkCommandEnding) = match relayed.outcome {
            ChildOutcome::Exited(code) => (code, TypedNetworkCommandEnding::Ran(code)),
            ChildOutcome::Signaled(signal) => (
                crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::SIGNAL_EXIT_BASE.saturating_add(signal),
                TypedNetworkCommandEnding::Signalled(signal),
            ),
        };
        if fetch {
            let retry: bool = ended_with != 0
                && !matches!(ending, TypedNetworkCommandEnding::Signalled(_))
                && reference_attempt < MAX_FETCH_REFERENCE_RACE_ATTEMPTS
                && only_a_reference_race_refusal(stderr_bytes.as_slice());
            if retry {
                reference_attempt = reference_attempt.saturating_add(1);
                continue;
            }
            let mut error_stream = std::io::stderr();
            let _stderr_written =
                std::io::Write::write_all(&mut error_stream, stderr_bytes.as_slice());
            let _stderr_flushed = std::io::Write::flush(&mut error_stream);
            let mut output_stream = std::io::stdout();
            let _stdout_written =
                std::io::Write::write_all(&mut output_stream, relayed.stdout.as_slice());
            let _stdout_flushed = std::io::Write::flush(&mut output_stream);
        }
        if ssh_relays {
            if let Some(named) = target.as_ref() {
                print_after_a_refusal(relayed.kept.as_slice(), ended_with, named);
            }
            return Some(Ok(ending));
        }
        if ended_with == 0 || matches!(ending, TypedNetworkCommandEnding::Signalled(_)) {
            return Some(Ok(ending));
        }
        let said: std::borrow::Cow<'_, str> = String::from_utf8_lossy(relayed.kept.as_slice());
        if !crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_connection_git_lost_before_data_moved::connection_lost_before_data_moved(said.as_ref()) {
            return Some(Ok(ending));
        }
        let Some(named) = target.as_ref() else {
            return Some(Ok(ending));
        };
        if !super::the_retry_of_a_lost_connection::wait_and_say_after_a_lost_connection(
            named.host.as_str(),
            failed_try,
        ) {
            return Some(Ok(ending));
        }
        failed_try = failed_try.saturating_add(1);
    }
}
