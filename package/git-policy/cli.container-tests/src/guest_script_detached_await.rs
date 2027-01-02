//! What:
//!  Waiting for a detached guest script's status line,
//!  pulling its log and refusing empty,
//!  timed-out or nonzero endings.
//! Why:
//!  A log the guest never wrote must be told apart from a slow step,
//!  and the pulled log is kept on the host before either judgment is made.
//!  Captured from `package/git-policy/cli/bin/mvm-guest-detached-script.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { awaitDetachedGuestScript } from './mvm-guest-detached-script.ts';
//! ```

/// Import the check that turns an empty pulled log into a refusal naming the guest's log.
use crate::guest_script_arm_log::require_a_pulled_log_holds_text;
/// Import the chosen guest record naming the guest and log folder the status line and pull address.
use crate::guest_script_chosen_run::GuestChosen;
/// Import the guest driver refusal type the wait answers on timeout or an empty log.
use git_policy_rented_try::guest_script_refusal::GuestScriptRefusal;
/// Import the parsed status-line answer that tells a found status from a missing one.
use git_policy_rented_try::guest_script_script_text::DoneStatus;
/// Import the reader that finds the status digits after the first valid `DONE=` line in the log text.
use git_policy_rented_try::guest_script_script_text::done_status_of;
/// Import the predicate that tells whether a log line carries the detached script's `ENDED` marker.
use git_policy_rented_try::guest_script_script_text::ended_line_holds;
/// Import the poll interval the default wait sleeps between two last-line reads.
use git_policy_rented_try::guest_script_time_bounds::POLL_INTERVAL_MS;

/// Wait for one detached script's status line and pull its log.
///
/// The clock and the wait are injected so a test can observe the poll sequence without sleeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function awaitDetachedGuestScript({ chosen, log, finishTimeoutMilliseconds, lastLine, pull }): Promise<string>
/// ```
pub fn await_detached_guest_script<LastLine, Pull, Now, Wait>(
    chosen: &GuestChosen,
    log: &str,
    finish_timeout_milliseconds: i64,
    mut last_line: LastLine,
    mut pull: Pull,
    mut now: Now,
    mut wait: Wait,
) -> Result<String, GuestScriptRefusal>
where
    LastLine: FnMut(&GuestChosen, &str) -> Result<String, GuestScriptRefusal>,
    Pull: FnMut(&GuestChosen, &str, &str) -> Result<String, GuestScriptRefusal>,
    Now: FnMut() -> i64,
    Wait: FnMut(i64),
{
    let deadline: i64 = now() + finish_timeout_milliseconds;
    let finished: bool = ended_within(chosen, log, deadline, &mut last_line, &mut now, &mut wait)?;
    let pull_log: String = format!("host-pull-{log}");
    let pulled: String = pull(chosen, log, pull_log.as_str())?;
    require_a_pulled_log_holds_text(
        pulled.as_str(),
        format!("the pulled log {log}").as_str(),
        "the guest wrote nothing to it, so no step of this run has anything to report and a slow step is not the explanation",
    )?;
    if !finished {
        return Err(GuestScriptRefusal::guest_driver(format!(
            "{log}: the guest script did not finish inside {finish_timeout_milliseconds} ms; see {log}"
        )));
    }
    match done_status_of(pulled.as_str()) {
        DoneStatus::Ended(status) => {
            if status == "0" {
                return Ok(pulled);
            }
            return Err(GuestScriptRefusal::guest_driver(format!(
                "{log}: the guest script ended {status}; see {log}"
            )));
        }
        DoneStatus::WithoutStatus => {
            return Err(GuestScriptRefusal::guest_driver(format!(
                "{log}: the guest script ended without a status; see {log}"
            )));
        }
    }
}

/// Ask for the log's last line until it reports an end or the deadline passes.
fn ended_within<LastLine, Now, Wait>(
    chosen: &GuestChosen,
    file: &str,
    deadline: i64,
    last_line: &mut LastLine,
    now: &mut Now,
    wait: &mut Wait,
) -> Result<bool, GuestScriptRefusal>
where
    LastLine: FnMut(&GuestChosen, &str) -> Result<String, GuestScriptRefusal>,
    Now: FnMut() -> i64,
    Wait: FnMut(i64),
{
    loop {
        if now() >= deadline {
            return Ok(false);
        }
        let line: String = last_line(chosen, file)?;
        if ended_line_holds(line.as_str()) {
            return Ok(true);
        }
        wait(POLL_INTERVAL_MS);
    }
}
