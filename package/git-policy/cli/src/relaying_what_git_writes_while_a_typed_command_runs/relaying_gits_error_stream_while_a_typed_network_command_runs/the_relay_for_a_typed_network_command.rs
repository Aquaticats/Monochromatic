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
///  Whether a character ends a progress or output line.
/// Why:
///  Progress lines end with a carriage return and other lines with a line feed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isLineEnd = (ch: string) => ch === '\n' || ch === '\r';
/// ```
fn is_line_end(ch: char) -> bool {
    return ch == '\n' || ch == '\r';
}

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
    for line in text.split(is_line_end) {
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
///  Whether the words after `fetch` ask for its porcelain report.
/// Why:
///  Git writes that report to standard output and a fetch asking for it is not asked again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fetchAsksForPorcelain(region: string[]): boolean;
/// ```
fn fetch_asks_for_porcelain(region: &[OsString]) -> bool {
    let mut porcelain: bool = false;
    for word in region {
        match word.as_encoded_bytes() {
            b"--porcelain" => porcelain = true,
            b"--no-porcelain" => porcelain = false,
            _ => {}
        }
    }
    return porcelain;
}

/// What:
///  The line starts whose line and every later byte are held back until a fetch attempt is judged.
/// Why:
///  Progress lines pass through as they arrive,
///  and a failed attempt's refusal is discarded if it is asked again.
const HELD_LINE_STARTS: &[&[u8]] = &[b"error: ", b"fatal: ", b" ! "];

/// What:
///  A writer that passes bytes through at once until a line starts with a failure marker,
///  then holds that line and every byte after it.
/// Why:
///  An ordinary fetch keeps its progress on screen as Git writes it,
///  and a retried attempt's refusal is thrown away instead of printed.
struct HeldBack {
    /// The bytes held from the first failure line to the end of the attempt.
    held: Vec<u8>,
    /// The bytes of a line start still being matched against `HELD_LINE_STARTS`.
    pending: Vec<u8>,
    /// Whether no byte of the current line has been read,
    /// after the stream start or a line end.
    at_line_start: bool,
    /// Whether the first failure line has been met and everything after it is held.
    holding: bool,
}

impl HeldBack {
    /// A writer about to pass the first attempt through.
    fn new() -> Self {
        return Self {
            held: Vec::new(),
            pending: Vec::new(),
            at_line_start: true,
            holding: false,
        };
    }

    /// Write the line start still undecided and flush,
    /// answering the held bytes.
    fn finish_attempt(&mut self) -> Vec<u8> {
        let mut stderr = std::io::stderr();
        if !self.pending.is_empty() {
            let _written = std::io::Write::write_all(&mut stderr, self.pending.as_slice());
            self.pending.clear();
        }
        let _flushed = std::io::Write::flush(&mut stderr);
        return std::mem::take(&mut self.held);
    }
}

impl std::io::Write for HeldBack {
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        let mut live: Vec<u8> = Vec::new();
        for &byte in bytes {
            if self.holding {
                self.held.push(byte);
                continue;
            }
            if self.pending.is_empty() && !self.at_line_start {
                live.push(byte);
                if byte == b'\n' || byte == b'\r' {
                    self.at_line_start = true;
                }
                continue;
            }
            self.at_line_start = false;
            self.pending.push(byte);
            let mut matched: bool = false;
            let mut prefix: bool = false;
            for start in HELD_LINE_STARTS {
                if *start == self.pending.as_slice() {
                    matched = true;
                }
                if start.starts_with(self.pending.as_slice()) {
                    prefix = true;
                }
            }
            if matched {
                self.held.extend(self.pending.drain(..));
                self.holding = true;
            } else if byte == b'\n' || byte == b'\r' {
                live.extend(self.pending.drain(..));
                self.at_line_start = true;
            } else if !prefix {
                live.extend(self.pending.drain(..));
            }
        }
        if !live.is_empty() {
            let mut stderr = std::io::stderr();
            let _written = std::io::Write::write_all(&mut stderr, live.as_slice());
        }
        return Ok(bytes.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return std::io::Write::flush(&mut std::io::stderr());
    }
}

/// What:
///  The relay for a typed network command whose remote ssh or HTTP(S) carries,
///  or nothing when this command keeps its process replacement.
/// Why:
///  Every caller asks this before it replaces the process or starts a child,
///  so one decision serves the plain forward,
///  the coordinated run,
///  the settled copy and the wrapper's own steps:
///  a command neither ssh nor HTTP(S) carries,
///  an `ls-remote` or `remote update` over ssh,
///  a remote Git cannot name,
///  or a URL this wrapper cannot word all keep today's behaviour.
///  A typed fetch over ssh or HTTP(S) whose every held failure is a reference race asks again up to the automatic push's bound.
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
    // What: `retry_fetch` is true for a typed fetch the relay runs and whose porcelain report is not asked for.
    // Why:  Only that fetch asks again after a reference race, and a porcelain fetch keeps today's way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const retryFetch = command === 'fetch' && !fetchAsksForPorcelain(region);
    // ```
    let retry_fetch: bool =
        command == TypedNetworkCommand::Fetch && !fetch_asks_for_porcelain(region);
    // What: `RemoteRead` says where the URL comes from: a clone's own word, or a remote the repository knows.
    // Why:   The two need different questions to Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = remoteReadFor(command, region); if (!read) return undefined;
    // ```
    let read: RemoteRead<'_> = match remote_read_for(command, region) {
        Some(named) => named,
        None => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "typedNetworkCommandRelay",
                "the command's remote could not be read from its words, so the process replacement it has stays",
            );
            return None;
        }
    };
    // What: `String` is the URL Git answers with; `None` means Git refused the question.
    // Why:   An unknown remote keeps today's behaviour instead of a relay over a transport nobody read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const url = remoteUrl(command, read, git, overlay); if (!url) return undefined;
    // ```
    let url: String = match remote_url(command, &read, prefix, real_git, overlay) {
        Some(read_url) => read_url,
        None => {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "typedNetworkCommandRelay",
                "Git answered no URL for this command's remote, so the process replacement it has stays",
            );
            return None;
        }
    };
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
        "typedNetworkCommandRelay",
        format!("the remote is {url}").as_str(),
    );
    let ssh: bool = ssh_carries(url.as_str());
    let http: bool = super::the_remote_a_typed_command_names::http_carries(url.as_str());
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
    if !ssh_relays && !http {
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
    // Why:   The sentence cannot name a next step without a host it may print.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = targetOf(url); if (!target) return undefined;
    // ```
    let target: Target = match target_of(url.as_str()) {
        Some(named) => named,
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
        let git_to_run: std::process::Command = git_command(real_git, arguments, overlay, owner);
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
        let mut held: Vec<u8> = Vec::new();
        let relayed: RelayedErrorStream = if retry_fetch {
            let mut held_back: HeldBack = HeldBack::new();
            let finished = match read_to_the_child_s_end(started, &mut held_back) {
                Ok(finished) => finished,
                Err(error) => return Some(Err(GitRunFailure::AfterStart(error))),
            };
            held = held_back.finish_attempt();
            finished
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
        if retry_fetch {
            // The automatic push's reconcile bound (`MAX_RECONCILE_ATTEMPTS`) bounds the attempts.
            let retry: bool = ended_with != 0
                && !matches!(ending, TypedNetworkCommandEnding::Signalled(_))
                && reference_attempt < MAX_RECONCILE_ATTEMPTS
                && only_a_reference_race_refusal(held.as_slice());
            if retry {
                reference_attempt = reference_attempt.saturating_add(1);
                continue;
            }
            if !held.is_empty() {
                let mut stderr = std::io::stderr();
                let _written = std::io::Write::write_all(&mut stderr, held.as_slice());
                let _flushed = std::io::Write::flush(&mut stderr);
            }
        }
        if ssh_relays {
            print_after_a_refusal(relayed.kept.as_slice(), ended_with, &target);
            return Some(Ok(ending));
        }
        if ended_with == 0 || matches!(ending, TypedNetworkCommandEnding::Signalled(_)) {
            return Some(Ok(ending));
        }
        let said: std::borrow::Cow<'_, str> = String::from_utf8_lossy(relayed.kept.as_slice());
        if !crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_connection_git_lost_before_data_moved::connection_lost_before_data_moved(said.as_ref()) {
            return Some(Ok(ending));
        }
        if !super::the_retry_of_a_lost_connection::wait_and_say_after_a_lost_connection(
            target.host.as_str(),
            failed_try,
        ) {
            return Some(Ok(ending));
        }
        failed_try = failed_try.saturating_add(1);
    }
}
