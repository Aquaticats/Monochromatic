//! What:
//!     Answers `mvm --backend gcloud exec <name> -- <command…>` over a kept SSH connection that already stands,
//!     keeping today's quoting,
//!     output,
//!     exit status and failure words without starting Node.
//! Why:
//!     A standing kept connection answers a second command as fast as today's program,
//!     and every other call is handed over whole to today's program,
//!     which opens the connection and answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{ssh,kept-ssh-connection,target}.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// home folder and streams.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The ssh command,
/// socket and verbose switch come from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import clap's parsed option values of the `exec` command.
use clap::ArgMatches;

/// Import the shared answer type and refusal builder.
use crate::checking_and_wording_a_destroy::destroy_text::refused;
/// Import the answer type shared with the command line dispatcher.
use crate::reading_words_and_printing::answer_of_a_command::SizesAnswer;

/// Import the verbose and host hand-over checks.
use crate::reading_words_and_printing::command_argument_flags::{
    names_host,
    names_verbose,
};

/// Import the kept-connection readers and callers.
use crate::gcloud::gcloud_exec_ssh::{
    SentOverKept,
    kept_connection_answers,
    kept_connection_folder,
    kept_connection_socket,
    send_over_kept,
    ssh_command,
    was_never_sent,
    write_ssh_messages,
};

/// Import the open file type of standard input that a server received.
/// What:
///     `File` owns one open file given to the ssh child as its standard input.
///     Its sibling `OwnedFd` is the bare descriptor a file is built from.
/// Why:
///     A command called with `--stdin` in the server hands its caller's open input file to ssh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;

/// Import the shared sentence for a failed write to the caller's output.
/// What:
///     `standard_output_write_message` builds the one-line reason a failed output write prints.
///     Its sibling `refused` adds the program prefix and exit status one.
/// Why:
///     A streaming exec whose caller stopped reading ends with that sentence rather than the command's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { standardOutputWriteMessage } from '../starting-programs-and-ssh/streaming-a-programs-output.ts';
/// ```
use crate::starting_programs_and_ssh::streaming_a_programs_output::standard_output_write_message;

/// Import today's masking for a deadline sentence.
use crate::reading_words_and_printing::masking_cloud_output::mask_gcloud_text;
/// Import JavaScript's own whitespace trim for the deadline sentence.
use monochromatic_javascript_text::trim_javascript;

/// Import the shell-line builder shared with Beam's and Podman's exec.
use crate::reading_words_and_printing::shell_line_from_exec_words::typed_exec_shell_line_from_words;
/// Import the socket test shared with host calls.
use crate::starting_programs_and_ssh::ssh_to_a_host::host_connection_stands;

/// Longest one `gcloud exec` command may take,
/// copied from `GCLOUD_EXEC_TIMEOUT_MS` in `package/mvm/cli/src/backend/gcloud/ssh.ts:49`.
const GCLOUD_EXEC_TIMEOUT_MS: u64 = 3_600_000;

/// Build the exec result today's `execResultOf` answers,
/// or its deadline refusal.
/// What:
///     `fn exec_result` turns one ssh answer into today's status and streams,
/// or the deadline sentence quoting masked output.
///     Its sibling is today's `execResultOf`.
/// Why:
///     `command_line_answer` prints this answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function execResultOf({ answer, name, project }): ExecResult { if (answer.timedOut) throw new Error(...); return { exitCode: answer.status ?? 255, stderr: answer.stderr, stdout: answer.stdout }; }
/// ```
fn exec_result(
    answer: SentOverKept,
    name: &str,
) -> SizesAnswer {
    if answer.timed_out {
        let combined: String = format!("{}{}", answer.stderr_tail, answer.stdout_tail);
        let trimmed: &str = trim_javascript(combined.as_str());
        let masked: String = mask_gcloud_text(None, trimmed);
        return refused(format!(
            "the command for exec on {name} did not finish before its {GCLOUD_EXEC_TIMEOUT_MS}ms deadline: {masked}"
        ));
    }
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: String::new(),
        status: answer.status.unwrap_or(255),
    };
}

/// Answer one `exec` call over a kept connection that stands,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn answer` reads the name and words,
///     hands over unusual forms,
///     names the machine's socket from what stands on this computer,
///     asks whether the kept connection answers,
///     sends the command over it and answers today's result or refusal.
///     Its sibling is today's `gcloudExec` and `runOnGcloudMachine`.
/// Why:
///     `command_line_answer` prints its answer and exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function answerGcloudExec(matches, rawWords): Promise<SizesAnswer> { ... }
/// ```
pub(crate) fn answer(
    matches: &ArgMatches,
    raw_words: &[String],
    who: &WhoAsked,
) -> SizesAnswer {
    let Some(name) = matches.get_one::<String>("name") else {
        return SizesAnswer::HandOver;
    };
    // What: the caller's open input file when the call asks for input and the server passed one.
    // Why:  a local call without a received input file is still handed over to today's program.
    let stdin_file: Option<File> = if matches.get_flag("stdin") {
        match who.standard_input_file() {
            Some(file) => Some(file),
            None => return SizesAnswer::HandOver,
        }
    } else {
        Option::None
    };
    if names_verbose(raw_words) || names_host(raw_words) {
        return SizesAnswer::HandOver;
    }
    if who.environment_text("MONOCHROMATIC_VERBOSE") == Some("true") {
        return SizesAnswer::HandOver;
    }
    let words: Vec<String> = match matches.get_many::<String>("command") {
        Some(values) => values.cloned().collect(),
        None => Vec::new(),
    };
    if words.is_empty() {
        return SizesAnswer::HandOver;
    }
    let Some(program) = ssh_command(who) else {
        return SizesAnswer::HandOver;
    };
    let Some(folder) = kept_connection_folder(who) else {
        return SizesAnswer::HandOver;
    };
    let Some(socket_file) = kept_connection_socket(who, name.as_str(), folder.as_path()) else {
        return SizesAnswer::HandOver;
    };
    if !host_connection_stands(socket_file.as_path()) {
        return SizesAnswer::HandOver;
    }
    let socket: String = socket_file.to_string_lossy().into_owned();
    if !kept_connection_answers(who, &program, socket.as_str(), folder.as_path()) {
        return SizesAnswer::HandOver;
    }
    let command: String = typed_exec_shell_line_from_words(words.as_slice());
    let sent: Result<SentOverKept, String> = send_over_kept(
        who,
        &program,
        socket.as_str(),
        command.as_str(),
        GCLOUD_EXEC_TIMEOUT_MS,
        folder.as_path(),
        stdin_file,
    );
    let answer: SentOverKept = match sent {
        Ok(answer) => answer,
        Err(message) => return refused(message),
    };
    if answer.status != Some(0) && was_never_sent(answer.messages.as_str()) {
        return SizesAnswer::HandOver;
    }
    // What: the error bytes ssh's own message file held, appended after the command's error text.
    // Why:  a broken connection keeps today's exact wording of both parts.
    write_ssh_messages(
        who,
        answer.messages.as_str(),
        !answer.stderr_tail.is_empty(),
    );
    if let Some(reason) = answer.stdout_write_error.as_deref() {
        return refused(standard_output_write_message(reason));
    }
    return exec_result(answer, name.as_str());
}
