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
/// Import the answer type and error type shared with the host call.
use super::host_call::{
    HostCommandAnswer,
    HostError,
};
/// Import the OpenSSH option builders.
use super::settings::direct_options;
/// Import the host caller and its reach probe.
use super::{
    HostReach,
    HostSsh,
    host_reach,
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
    return run_ssh(&host.settings, args.as_slice(), deadline_ms, folder, input);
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
    let direct: HostSshAnswer =
        run_ssh(&host.settings, args.as_slice(), remaining_ms, folder, input);
    if direct.timed_out {
        return Err(HostError {
            message: no_answer_message(alias, answered.as_deref(), deadline_ms),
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
