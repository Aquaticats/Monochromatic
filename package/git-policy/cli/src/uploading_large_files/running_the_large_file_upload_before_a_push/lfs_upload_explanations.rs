//! What:
//!  The words a person reads about a Git LFS upload:
//!  the explanation after a failure,
//! a stop,
//! a refusal that kept the upload from starting,
//! and the reading that says a failure was a login nobody could be asked for.
//! Why:
//!  Both faces of the upload print them (the typed push's child with the caller's streams and the
//! bounded one the auto-push records),
//! so one file owns every sentence a person may act on,
//! and the two cannot explain the same end differently.
//! It stands beside `lfs_upload.rs` because the two together pass the package's length limit
//! (`rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lfs-upload-explanations.ts: failedMessage, stoppedWords, loginNeeded, captureFailed, guardFailed, explained
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::hiding_passwords_in_urls::mask_url_secrets_text;
/// The masks and the hosts a destination or a failure names.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::lfs_output_mask_url_parts::{
    host_of,
    hosts_in,
};
/// The texts of a failed or refused upload,
/// and the reading that says a login was needed.
use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push::{
    LFS_PROGRAM,
    failed_message,
    login_needed_message,
    reads_as_a_key_failure,
    reads_as_a_login_failure,
    start_failed_message,
};
use crate::uploading_large_files::deciding_when_a_push_uploads_and_reading_a_host_key_refusal::lfs_pre_push_host_key_refusal::{
    host_key_not_known_sentence,
    reads_as_unknown_host_key,
};
/// The folders searched and the refusal that names them.
use crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_program_search::{
    ProgramSearch,
    missing_program_message,
};
/// The failure record of a push the wrapper ran.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::PushAttempt;
/// The limit a stopped child was ended by,
/// which window it was,
/// and the status the wrapper's own stop carries.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::PUSH_DEADLINE_VARIABLE;
/// The variable that sets the floor,
/// which is how a person on a slower line gets through.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_minimum_rate::PUSH_MINIMUM_RATE_VARIABLE;
/// What a stop says the connection carried.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::traffic_clause;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::{
    STOPPED_EXIT_CODE,
    StopCause,
    StopReport,
    StopWindow,
};

/// The most standard error text one run keeps and relays;
/// the rest is dropped,
/// so a flood cannot fill memory.
pub const MAX_RELAYED_BYTES: u64 = 4 * 1024 * 1024;

/// What:
///  The ways forward a connected stop names,
///  and only those its reader can act on.
/// Why:
///   The floor is a setting only where the connection carried something:
///  a server that sent nothing has no line speed to lower,
///  and telling its reader to lower the floor would remove the only bound there is,
///  because a connection whose bytes count by themselves is what the floor lets through.
///  The window itself is not a setting,
///  so the ways forward are the floor (when it applied),
///  the upload by hand with no window at all,
///  and another try.
fn connected_ways_forward(report: &StopReport) -> String {
    let floor: String = if report.carried == 0 {
        String::from("nothing moved, so no rate setting changes this stop")
    } else {
        format!(
            "set {PUSH_MINIMUM_RATE_VARIABLE} to a smaller number to let a line slower than this one through"
        )
    };
    return format!(
        "Ways forward: {floor}; or run the upload by hand with `git lfs push --all <remote>`, which has no such window, \
         and push again, because objects the server already has are not sent twice; or push again in case the remote \
         answers this time"
    );
}

/// What:
///  The words a run the wrapper stopped is explained with.
/// Why:
///  The program chose no status of its own,
/// so the explanation says which limit came first and what the person can do about a slow line,
/// as the auto-push's upload does.
///  The stall window and the least traffic a connection must carry are settings,
/// and the connected window is not,
/// so a stop by the stall window names the deadline
/// and a stop by the connected window says that window is fixed,
/// says what the connection carried,
/// and names every way a person can act on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cause.kind === 'stalled' ? `made no progress for ${limit} seconds and was stopped` : `...`
/// ```
pub fn stopped_upload_words(
    cause: &StopCause,
    server: Option<&str>,
) -> String {
    let other_end: String = match server {
        Some(host) => format!("the server `{host}`"),
        None => String::from("the remote"),
    };
    let stopped: String = match cause {
        StopCause::Deadline => String::from("did not finish in time and was stopped"),
        StopCause::Stalled(report) => match report.window {
            StopWindow::Stall => format!(
                "made no progress for {} seconds and was stopped (bytes_moved={}); {}",
                report.limit.as_secs(),
                report.moved,
                crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_deadline_advice::extend_clause()
            ),
            StopWindow::Connected => format!(
                "held its connection to {other_end} open for {} seconds {} and was stopped (carried_bytes={}, \
                 minimum_bytes_per_window={}); {} does not change this window, which is fixed at {} seconds. {}",
                report.limit.as_secs(),
                traffic_clause(report),
                report.carried,
                report.minimum,
                PUSH_DEADLINE_VARIABLE,
                report.limit.as_secs(),
                connected_ways_forward(report)
            ),
        },
        StopCause::Flood => {
            format!("wrote more than {MAX_RELAYED_BYTES} bytes of output and was stopped")
        }
        // A typed upload carries no arm for the service's stop, so this ending cannot be reached here.
        StopCause::ServiceStopped => String::from("was ended because the service was stopped"),
    };
    return format!(
        "monochromatic-git-policy-cli: `{} push` {stopped}.",
        LFS_PROGRAM
    );
}

/// What:
///  The words that name the program and version that showed no progress,
///  what happened,
///  and that 3.8.0 or later ends the refused-login case by itself.
/// Why:
///  `git-lfs` before 3.8.0 never ends after a server refuses the login,
///  and another cause can leave it showing no progress too,
///  so the message must name the version,
///  both causes and the repair
///  (`doc/troubleshooting/git-lfs-3-7-1-never-ends-after-a-server-refuses-the-login.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `The program is \`git-lfs\` version ${version}. It was stopped for showing no progress: ${refusedLogin ? 'the server refused the login' : 'nothing came back from the server'}. ...`
/// ```
pub(crate) fn stopped_git_lfs_note(
    version: Option<&str>,
    refused_login: bool,
) -> String {
    let named: String = match version {
        Some(found) => format!("`{LFS_PROGRAM}` version {found}"),
        None => format!("`{LFS_PROGRAM}`, whose version could not be read"),
    };
    let cause: &str = if refused_login {
        "the server refused the login"
    } else {
        "nothing came back from the server"
    };
    // A version that ends by itself needs no upgrade,
    // so only an older or unreadable one is told about it.
    let upgrade: String = if version.is_some_and(ends_by_itself_after_a_refused_login) {
        String::new()
    } else {
        format!(
            " `{LFS_PROGRAM}` 3.8.0 or later ends by itself after a server refuses the login (git-lfs pull request 6018); before 3.8.0 it can never end there, so upgrade `{LFS_PROGRAM}` to 3.8.0 or later."
        )
    };
    return format!(
        "The program is {named}. It was stopped for showing no progress: {cause}.{upgrade} The commits stay saved for the next push, and no work is lost."
    );
}

/// What:
///  Whether the attempt's own words say the wrapper stopped the upload for showing no progress.
/// Why:
///  Only such a stop gets the `git-lfs` version and repair note,
///  and the bounded attempt carries its message as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stoppedForNoProgress = (attempt) => attempt.exitCode === 124 && /made no progress for |held its connection to /.test(attempt.output);
/// ```
pub(crate) fn stopped_for_no_progress(attempt: &PushAttempt) -> bool {
    return attempt.exit_code == STOPPED_EXIT_CODE
        && (attempt.output.contains("made no progress for ")
            || attempt.output.contains("held its connection to "));
}

/// The note for an attempt the wrapper stopped for showing no progress,
/// with the cause its own output names.
pub(crate) fn note_of_a_stopped_attempt(
    attempt: &PushAttempt,
    version: Option<&str>,
) -> String {
    return stopped_git_lfs_note(version, reads_as_a_login_failure(attempt.output.as_str()));
}

/// The first major and minor version of `git-lfs` that ends by itself after a server refuses the login.
const FIRST_VERSION_THAT_ENDS_BY_ITSELF: (u64, u64) = (3, 8);

/// The number a part of a version holds,
/// or zero when it holds none.
fn number_or_zero(part: &str) -> u64 {
    return part.parse::<u64>().unwrap_or(0);
}

/// What:
///  Whether this version of `git-lfs` ends by itself after a server refuses the login.
/// Why:
///  Advice to upgrade is wrong for a person who already has such a version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [major = 0, minor = 0] = version.split('.').map(Number); return major > 3 || (major === 3 && minor >= 8);
/// ```
fn ends_by_itself_after_a_refused_login(version: &str) -> bool {
    let mut numbers = version.split('.').map(number_or_zero);
    let major: u64 = numbers.next().unwrap_or(0);
    let minor: u64 = numbers.next().unwrap_or(0);
    return (major, minor) >= FIRST_VERSION_THAT_ENDS_BY_ITSELF;
}

/// What:
///  What a stopped upload means for the push,
///  in the words that follow the stop's own sentence.
/// Why:
///   The stop already names every way forward,
///  so the list a failed status carries would repeat it,
///  and its "so this push was not started" would arrive after the stop's last way forward,
///  reading as advice about the wrong sentence.
///  Both faces print this one tail,
///  so the two cannot say different things about the same stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'This push was not started and nothing was published; ...'
/// ```
pub fn stopped_upload_tail() -> String {
    return String::from(
        "This push was not started and nothing was published; a partial upload is harmless, because objects the server \
         already has are not sent twice.",
    );
}

/// What:
///  The host this refusal can name to a person who is about to run `ssh`:
///  the one the program's own words name,
///  or the one the destination names,
///  or nothing when neither does.
/// Why:
///   The program's words name the host that asked,
/// which for a repository whose `lfs.url` is another host is not the push's
///  destination at all (the incident's push went to GitHub and its login question came from the Worker);
/// and a person told to connect once with plain `ssh` must be told which machine to name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hostsIn(output)[0] ?? hostOf(String(destination))
/// ```
fn ssh_host(
    destination: &std::ffi::OsStr,
    output: &str,
) -> Option<String> {
    let from_program: Option<String> = hosts_in(output).into_iter().next();
    // `to_string_lossy` reads a destination that is not UTF-8 without failing; a remote name or URL is text in practice.
    let text: String = destination.to_string_lossy().into_owned();
    return match from_program {
        Some(host) => Some(host),
        None => host_of(text.as_str()),
    };
}

/// What:
///  How a refusal names the server whose upload needed a login:
///  the one the program's own words name,
/// the one the destination names,
/// or,
/// when neither does,
/// the destination as typed with any userinfo hidden.
/// Why:
///   The program's words name the server that asked,
/// which for a repository whose `lfs.url` is another host is not the push's
///  destination at all (the incident's push went to GitHub and its login question came from the Worker);
/// and no form of this may repeat a token that an `lfs.url` carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const host = sshHost(destination, output);
/// host ? `the server \`${host}\`` : `the destination \`${maskUserinfoText(destination)}\``
/// ```
fn login_subject(
    destination: &std::ffi::OsStr,
    output: &str,
) -> String {
    // `to_string_lossy` reads a destination that is not UTF-8 without failing; a remote name or URL is text in practice.
    let text: String = destination.to_string_lossy().into_owned();
    return match ssh_host(destination, output) {
        Some(host) => format!("the server `{host}`"),
        None => format!("the destination `{}`", mask_url_secrets_text(text.as_str())),
    };
}

/// What:
///  The explanation printed after a failed upload:
/// the general one,
/// and,
/// when the program's own words say it needed a login,
/// the one that names the server and every way to give it one.
/// Why:
///   The wrapper is what refused to ask a person,
/// so that failure is the one whose way forward only the wrapper can explain
///  (`doc/troubleshooting/lfs-credential-in-url.md`).
///  The no-prompt rule is the same for every command the wrapper runs,
/// so nothing here depends on a terminal,
/// and the one thing read from the program's words is whether an SSH key's passphrase was the missing credential.
///  A host key this machine does not know is the other refusal the wrapper's own words must explain,
/// because the rule turns OpenSSH's yes/no question into an empty answer,
/// and no retry adds the key (the project's answer of 2026-11-20).
///  The sentence names the host where the wrapper can say which one it is,
/// which is `ssh_host`'s answer and the same host the login sentence names,
/// because an LFS server may live on another host than the Git remote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// failedMessage(status) + (readsAsALoginFailure(output) ? loginNeededMessage(...) : '') + (readsAsUnknownHostKey(output) ? hostKeyNotKnownSentence(sshHost(destination, output)) : '')
/// ```
pub fn explanation_after_failure(
    status: &str,
    destination: &std::ffi::OsStr,
    output: &[u8],
) -> String {
    let mut text: String = failed_message(status);
    // `from_utf8_lossy` reads the program's words whatever their encoding; only the search matters here.
    let shown: String = String::from_utf8_lossy(output).into_owned();
    if reads_as_unknown_host_key(shown.as_str()) {
        let host: Option<String> = ssh_host(destination, shown.as_str());
        text.push_str(host_key_not_known_sentence(host.as_deref()).as_str());
        text.push('\n');
    }
    if reads_as_a_login_failure(shown.as_str()) {
        let key_not_unlocked: bool = reads_as_a_key_failure(shown.as_str());
        text.push_str(
            login_needed_message(
                login_subject(destination, shown.as_str()).as_str(),
                key_not_unlocked,
            )
            .as_str(),
        );
    }
    return text;
}

/// The refusal printed when the standard error of the upload cannot be captured.
pub fn capture_failed_message(why: &str) -> String {
    return format!(
        "monochromatic-git-policy-cli: this push was stopped before it sent anything. The wrapper reads the output of `git-lfs push` through \
         a private temporary file, to hide the credentials in the URLs it names, and that file could not be made ({why}). Ways forward: fix the cause named in the parentheses (the \
         wrapper needs a writable `XDG_STATE_HOME`, or a `HOME`, for its private scratch directory) and push again; or \
         skip the upload for this push with `GIT_LFS_SKIP_PUSH=1` or `git push --no-verify`, which publishes pointer \
         files without their objects.\n"
    );
}

/// What:
///  The refusal printed when no signal handler could be installed for the upload's wait.
/// Why:
///  Without a guard the wait would have no bound and no relay,
/// so the push is stopped before it sends anything rather than left to wait
///  where nothing bounds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `monochromatic-git-policy-cli: this push was stopped before it sent anything. ... (${why}) ...`
/// ```
pub fn guard_failed_message(why: &str) -> String {
    return format!(
        "monochromatic-git-policy-cli: this push was stopped before it sent anything. The wrapper bounds the run of `git-lfs push` \
         and relays a signal sent to it to that program, and it could not begin that wait ({why}). Ways forward: push again, because \
         the cause may be transient; or upload by hand with `git lfs push --all <remote>` and push with `git push --no-verify`.\n"
    );
}

/// What:
///  What a person is told when no `git-lfs` is in the folders the push searches.
/// Why:
///   Both faces refuse the upload with the same words,
/// and the push that would have followed it is never started;
/// the words name the folders searched and where that list came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ exitCode: 1, output: missingProgramMessage(search).trimEnd() })
/// ```
pub fn missing_program_attempt(search: &ProgramSearch) -> PushAttempt {
    return PushAttempt {
        exit_code: 1,
        signal: None,
        output: missing_program_message(search).trim_end().to_owned(),
    };
}

/// What:
///  What a person is told when `git-lfs` was found and could not be started,
///  naming the file and the operating system's error.
/// Why:
///   Both faces refuse the upload with the same words,
///  and the lookup already proved the program is there,
///  so the refusal must not claim it is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ exitCode: 1, output: startFailedMessage(program, why).trimEnd() })
/// ```
pub fn start_failed_attempt(
    program: &str,
    why: &str,
) -> PushAttempt {
    return PushAttempt {
        exit_code: 1,
        signal: None,
        output: start_failed_message(program, why).trim_end().to_owned(),
    };
}

/// What:
///  The failed attempt of one finished upload,
/// with the credentials in its output hidden,
/// or nothing when it succeeded.
/// Why:
///  A server error is not run again here,
/// for the reason given in `run_upload_interactive`:
/// the service's push retry plan tries the push again by itself.
/// Both faces read one finished attempt here,
/// so the two cannot report a failure differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// attempt.exitCode === 0 ? undefined : explained({ exitCode, output: maskUserinfoText(attempt.output) }, destination);
/// ```
pub fn failed_upload(
    attempt: &PushAttempt,
    destination: &std::ffi::OsStr,
    note: Option<String>,
) -> Option<PushAttempt> {
    if attempt.exit_code == 0 {
        return None;
    }
    let shown: String = mask_url_secrets_text(attempt.output.as_str());
    return Some(explained(
        PushAttempt {
            exit_code: attempt.exit_code,
            signal: attempt.signal,
            output: shown,
        },
        destination,
        note,
    ));
}

/// The failed attempt with the explanation after the program's own output;
/// a stop says what a stop means,
/// and a login the program needed says how to give it one.
pub fn explained(
    attempt: PushAttempt,
    destination: &std::ffi::OsStr,
    note: Option<String>,
) -> PushAttempt {
    let explanation: String = if attempt.exit_code == STOPPED_EXIT_CODE {
        match note {
            Some(sentence) => format!("{sentence} {}", stopped_upload_tail()),
            None => stopped_upload_tail(),
        }
    } else {
        // A signal is not a status the program chose: the code `128 + N` is also a status a program can choose itself, so the
        //  words come from the signal the attempt keeps beside it.
        let ending: String = match attempt.signal {
            Some(signal) => format!("was ended by signal {signal}"),
            None => format!("exited with status {}", attempt.exit_code),
        };
        explanation_after_failure(ending.as_str(), destination, attempt.output.as_bytes())
    };
    let shown: &str = explanation.trim_end();
    let output: String = if attempt.output.is_empty() {
        shown.to_owned()
    } else if attempt.output.ends_with('\n') {
        format!("{}{shown}", attempt.output)
    } else {
        format!("{}\n{shown}", attempt.output)
    };
    return PushAttempt {
        exit_code: attempt.exit_code,
        signal: attempt.signal,
        output,
    };
}

/// Controls for the words a stopped upload is explained in stay out of the release executable.
#[cfg(test)]
#[cfg(unix)]
#[path = "lfs_upload_explanations_tests.rs"]
mod tests;
