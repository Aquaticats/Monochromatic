//! What:
//!     Answers `mvm --backend podman exec <name> -- <command…>` from one streaming `podman exec` call,
//!     keeping today's shell quoting,
//!     deadline sentence and exit status without starting Node.
//! Why:
//!     The ordinary exec runs the command inside the container,
//!     passes its bytes through while it runs,
//!     and every other form is handed over before Podman is asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/cli.ts, run-exec-command.ts, backend/podman/exec.ts and exec-shell.ts
//! ```

/// Import clap's parsed option values of the `exec` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word,
///     `--stdin` and the guest's words were validated by clap and are read here.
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
///     Today's deadline sentence quotes the command's output after JavaScript trimmed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = `${answer.stderr}${answer.stdout}`.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the answer type shared with the command line dispatcher.
/// What:
///     `SizesAnswer` says whether the call was answered or is handed over.
///     Its sibling is the general answer type of every command,
///     which this one becomes when exec answers.
/// Why:
///     The dispatcher prints its status and streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { SizesAnswer } from './gcloud-sizes-settings.ts';
/// ```
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     A Podman exec reads its command and logger settings from who asked and streams to who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the checks that decide whether the call is the plain case.
/// What:
///     `gcloud_name_error` words today's refusal of an invalid Podman machine name,
///     and `logging_differs_from_plain` spots another logger level or destination.
///     Their sibling is the name validator today's exec throws.
/// Why:
///     An invalid name and a logger that would speak differently are handed over before Podman starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { validatePodmanName } from './backend/podman/config.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_checks::{
    gcloud_name_error,
    logging_differs_from_plain_for,
};

/// Import the refusal answer builder.
/// What:
///     `refused` answers exit status one with one `mvm: ` line on standard error and nothing on standard output.
///     Its sibling is the answered exec whose bytes were already written.
/// Why:
///     Today's command line prints a thrown failure exactly this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::refused;

/// Import the prefix mvm gives every container name.
/// What:
///     `VM_PREFIX` is the text `mvm-` placed before the caller's name.
///     Its sibling is the caller's unprefixed word.
/// Why:
///     Podman is the command that sees the full container name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { podmanContainerName } from './backend/podman/config.ts';
/// ```
use crate::reading_words_and_printing::machine_listing_record::VM_PREFIX;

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

/// Import the shared command-output excerpt builder.
/// What:
///     `excerpt_of_command_output` keeps a short text whole or quotes a long text's first and last thousand UTF-16 units.
///     Its sibling is today's `excerptOfCommandOutput`.
/// Why:
///     A command stopped at its deadline quotes its output by today's rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { excerptOfCommandOutput } from './command-output-excerpt.ts';
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::excerpt_of_command_output;

/// Import the Podman command reader and streaming runner.
/// What:
///     `parse_podman_command` reads the configured command once,
///     and `run_streaming_with` runs one call with streamed output and a chosen deadline.
///     Their sibling is `run_with`,
///     which captures both streams to their end.
/// Why:
///     The ordinary exec uses the same configured Podman command with today's deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPodman } from './backend/podman/runner.ts';
/// ```
use crate::podman::podman_command::{
    parse_podman_command,
    run_streaming_with,
};

/// Import the streaming answer type.
/// What:
///     `StreamingAnswer` holds the exit status,
///     the deadline flag and the bounded tails of both streams.
///     Its sibling is the capture answer `ProgramAnswer`.
/// Why:
///     The status and tails word the exit code and the deadline sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PodmanAnswer } from './backend/podman/runner.ts';
/// ```
use crate::starting_programs_and_ssh::streaming_a_programs_output::{
    StreamingAnswer,
    standard_output_write_message,
};

/// Import the shell-line builder shared with Beam's exec.
/// What:
///     `typed_exec_shell_line_from_words` turns the caller's words into one line a POSIX shell reads.
///     Its sibling is the Podman `exec` call that hands that line to the container's shell.
/// Why:
///     Both backends quote their words the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellLineFromWords } from './exec-shell.ts';
/// ```
use crate::reading_words_and_printing::shell_line_from_exec_words::typed_exec_shell_line_from_words;

/// Longest one `podman exec` may take before mvm kills it,
/// copied from `EXEC_TIMEOUT_MS` in `package/mvm/cli/src/backend/podman/exec.ts:35`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXEC_TIMEOUT_MS = 3_600_000;
/// ```
const EXEC_TIMEOUT_MS: u64 = 3_600_000;

/// Quote a killed command's output the way today's deadline sentence does.
/// What:
///     `fn timeout_excerpt(answer: &StreamingAnswer) -> String` joins standard error and standard output in today's order,
///     trims with JavaScript's trim and passes the text to the shared excerpt builder.
///     Its sibling is today's `podmanOutputExcerpt`.
/// Why:
///     The sentence names both ends of a long output and never megabytes of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const timeoutExcerpt = (answer) => excerptOfCommandOutput(`${answer.stderr}${answer.stdout}`.trim());
/// ```
fn timeout_excerpt(answer: &StreamingAnswer) -> String {
    // What: the bounded tails of both streams joined in today's order.
    // Why:  today's sentence quotes standard error before standard output.
    let combined: String = format!("{}{}", answer.stderr_tail, answer.stdout_tail);
    // What: the joined text trimmed as JavaScript trims.
    // Why:  today's excerpt reads exactly these words.
    let trimmed: &str = trim_javascript(combined.as_str());
    // What: the freshly built excerpt for this answer.
    // Why:  it is the text the deadline sentence quotes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return excerptOfCommandOutput(trimmed);
    // ```
    return excerpt_of_command_output(trimmed);
}

/// Answer an `exec` call on the Podman backend,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` reads the name,
///     `--stdin` and the container's words,
///     hands over every form today's program handles differently before Podman starts,
///     runs `podman exec <full name> /bin/sh -c <line>` with today's deadline while streaming both streams,
///     and answers the command's status or today's failure.
///     Its sibling is today's `runExecCommand` with `podmanExec`.
/// Why:
///     `command_line_answer` prints its status and exits with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerPodmanExec(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    // What: the one name word clap required.
    // Why:  today's exec names one machine to run its command in.
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: whether the caller asked to hand this process's standard input to the command.
    // Why:  today's program forwards input only for `--stdin`, and that form is handed over here.
    if matches.get_flag("stdin") {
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
    // What: whether today's name rule refuses this name.
    // Why:  today's exec throws its refusal before Podman runs, so the call is handed over.
    if gcloud_name_error(name.as_str()).is_some() {
        return SizesAnswer::HandOver;
    }
    // What: the words the caller gave after `--`.
    // Why:  one word is the whole shell line and several are quoted into one.
    let words: Vec<String> = match matches.get_many::<String>("command") {
        Some(values) => values.cloned().collect(),
        None => Vec::new(),
    };
    if words.is_empty() {
        return SizesAnswer::HandOver;
    }
    // What: the parsed Podman command words, or nothing when the variable is malformed.
    // Why:  a malformed variable is today's config refusal, handed over before Podman starts.
    let Some(command) = parse_podman_command(who) else {
        return SizesAnswer::HandOver;
    };
    // What: the one line the container's shell reads.
    // Why:  Podman's `exec` hands it to `/bin/sh -c`.
    let line: String = typed_exec_shell_line_from_words(words.as_slice());
    // What: the full container name Podman knows this machine by.
    // Why:  today's exec names this exact container.
    let full_name: String = format!("{VM_PREFIX}{name}");
    // What: today's Podman words: `exec`, the container, the shell and the one line.
    // Why:  no user or folder flag is passed, so the container's own user and folder apply.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['exec', podmanContainerName(name), '/bin/sh', '-c', line];
    // ```
    let args: Vec<String> = vec![
        String::from("exec"),
        full_name,
        String::from("/bin/sh"),
        String::from("-c"),
        line,
    ];
    // What: what Podman answered, or today's missing-program sentence.
    // Why:  the refusal below words whichever failure ended the call.
    let answer: StreamingAnswer =
        match run_streaming_with(who, &command, args.as_slice(), EXEC_TIMEOUT_MS) {
            // Podman ended; its status and tails are ready for today's answer.
            Ok(found) => found,
            // Podman could not start.
            Err(message) => return refused(message),
        };
    // What: the standard-output write failure reason, when writing the caller's output failed.
    // Why:  today's program ends one with a one-line refusal and status one.
    if let Some(reason) = answer.stdout_write_error.as_deref() {
        return refused(standard_output_write_message(reason));
    }
    // What: whether this call's deadline ended Podman.
    // Why:  today's program prints its deadline sentence and exits one instead of the command's status.
    if answer.timed_out {
        return refused(format!(
            "podman exec did not finish before its deadline: {}",
            timeout_excerpt(&answer)
        ));
    }
    // What: Podman's exit status, or one when a signal ended it.
    // Why:  today's `execResultOf` answers `answer.status ?? 1`,
    //       so a container that is gone keeps Podman's own status and error words.
    let status: i32 = answer.status.unwrap_or(1);
    // What: the answered exec with no further lines, since its bytes were streamed already.
    // Why:  today's program ends with the command's own status.
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: String::new(),
        status,
    };
}
