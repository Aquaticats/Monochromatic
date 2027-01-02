//! What:
//!     Sends one host call over the kept connection or directly without one.
//! Why:
//!     A missing socket or a broken kept connection makes the call connect directly within the same bound.
//!
//! In TS you would write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hosts/ssh-command-run.ts: sendOverKept and sendDirectly
//! ```

/// Import one ssh run and its answer type.
use super::client::{
    HostSshAnswer,
    run_ssh,
};
/// Import the failure words and broke marker.
use super::connection_failures::{
    broke_message,
    host_connection_broke,
    no_answer_message,
};
/// Import the OpenSSH option builders.
use super::settings::direct_options;
/// Import the host caller and its reach outcome.
use super::host_ssh_caller::{
    HostReach,
    HostSsh,
};
/// Import the reach probe.
use super::reach::host_reach;
/// Import the answer type and error type shared with the host call.
use crate::starting_programs_and_ssh::ssh_host_command_types::{
    HostCommandAnswer,
    HostError,
};
/// Import the borrowed path type.
use std::path::Path;
/// Import the clock span for the remaining bound.
use std::time::Instant;

/// Send one call over the kept connection.
/// What:
///     `fn send_over_kept` runs ssh with the kept-only options and the remote words.
///     Its sibling is today's `sendOverKept`.
/// Why:
///     The call names the socket and never opens a connection by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sendOverKept() { return await runSsh({ args: [...options, '-T', alias, ...words], deadlineMs, folder, input }); }
/// ```
pub(super) fn send_over_kept(
    host: &HostSsh,
    alias: &str,
    words: &[String],
    input: Option<&str>,
    deadline_ms: u64,
    folder: &Path,
    options: &[String],
) -> HostSshAnswer {
    let mut args: Vec<String> = Vec::new();
    args.extend_from_slice(options);
    args.push(String::from("-T"));
    args.push(alias.to_owned());
    args.extend_from_slice(words);
    return run_ssh(
        &host.who,
        &host.settings,
        args.as_slice(),
        deadline_ms,
        folder,
        input,
    );
}

/// The words and bounds one direct call uses after the reach probe.
pub(super) struct DirectCallParts {
    /// Address that answered during reach,
    /// when one did.
    pub(super) answered: Option<String>,
    /// Milliseconds left of the bound after reaching the host.
    pub(super) remaining_ms: u64,
    /// Complete ssh arguments for the direct call.
    pub(super) args: Vec<String>,
}

/// Probe the host and build the direct call's words and remaining bound.
/// What:
///     `pub(super) fn direct_call_parts` reaches the host,
///     answers today's no-answer sentence when none answered or no time is left,
///     and otherwise returns the answering address,
///     the remaining bound and the direct ssh words.
///     Its sibling is today's `sendDirectly`,
/// which uses the same pieces.
/// Why:
///     Both the capturing and line-streaming callers reach the host directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function directCallParts({ alias, words, deadlineMs }) { ... }
/// ```
pub(super) fn direct_call_parts(
    host: &mut HostSsh,
    alias: &str,
    words: &[String],
    deadline_ms: u64,
) -> Result<DirectCallParts, HostError> {
    let reach_started_at: Instant = Instant::now();
    let reach: HostReach = host_reach(host, alias, deadline_ms);
    if matches!(reach, HostReach::NoneAnswered) {
        return Err(HostError {
            message: no_answer_message(alias, Option::None, deadline_ms),
        });
    }
    let answered: Option<String> = match &reach {
        HostReach::Answered {
            address,
            options: _options,
        } => Some(address.clone()),
        _other => Option::None,
    };
    let remaining_ms: u64 = deadline_ms.saturating_sub(
        reach_started_at
            .elapsed()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX),
    );
    if remaining_ms == 0 {
        return Err(HostError {
            message: no_answer_message(alias, answered.as_deref(), deadline_ms),
        });
    }
    let mut args: Vec<String> = direct_options();
    if let HostReach::Answered {
        address: _address,
        options,
    } = &reach
    {
        args.extend_from_slice(options);
    }
    args.push(String::from("-T"));
    args.push(alias.to_owned());
    args.extend_from_slice(words);
    return Ok(DirectCallParts {
        answered,
        remaining_ms,
        args,
    });
}

/// Run one direct call without a kept connection.
/// What:
///     `fn send_directly` reaches the host,
///     runs ssh with the direct options and the remaining bound,
///     and answers the remote call or today's no-answer or broke sentence.
///     Its sibling is today's `sendDirectly`.
/// Why:
///     When no kept connection can stand,
/// the call still reaches the host with today's limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sendDirectly() { ... }
/// ```
pub(super) fn send_directly(
    host: &mut HostSsh,
    alias: &str,
    words: &[String],
    input: Option<&str>,
    deadline_ms: u64,
    folder: &Path,
) -> Result<HostCommandAnswer, HostError> {
    let parts: DirectCallParts = direct_call_parts(host, alias, words, deadline_ms)?;
    let direct: HostSshAnswer = run_ssh(
        &host.who,
        &host.settings,
        parts.args.as_slice(),
        parts.remaining_ms,
        folder,
        input,
    );
    if direct.timed_out {
        return Err(HostError {
            message: no_answer_message(alias, parts.answered.as_deref(), deadline_ms),
        });
    }
    if direct.status.is_none() || host_connection_broke(direct.messages.as_str()) {
        return Err(HostError {
            message: broke_message(alias),
        });
    }
    let status: i32 = direct.status.unwrap_or(1);
    return Ok(HostCommandAnswer {
        status,
        stdout: direct.stdout,
        stderr: direct.stderr,
    });
}
