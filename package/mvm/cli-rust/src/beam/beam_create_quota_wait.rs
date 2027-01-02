//! What:
//!     Waits for room under Beam's account processor quota and retries the same tier.
//! Why:
//!     A full account waits and prints today's waiting,
//!     accepted and deadline lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/beam/quota-wait.ts: handleAccountQuotaRefusal and waitForQuotaRetry
//! ```

/// Import the Beam command and its listing call.
/// What:
///     `BeamCommand` holds the configured command,
///     `run_with` runs one call with a deadline,
///     and `list_timeout_ms()` is today's listing bound.
///     Their sibling is the cleanup module that deletes failed machines.
/// Why:
///     The wait reads the listing to name the processors held now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runBeam } from './backend/beam/runner.ts';
/// ```
use crate::beam::beam_list_command::{
    BeamCommand,
    list_timeout_ms,
    run_with,
};

/// Import one Beam command answer.
/// What:
///     `ProgramAnswer` holds the refusal's status and streams.
///     Its sibling is the masked words the waiting description quotes.
/// Why:
///     The wait words its description from this refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BeamAnswer } from './backend/beam-command-runner.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::ProgramAnswer;

/// Import the failure words and info-line writer.
/// What:
///     `beam_failure_text` masks one answer's refusal words,
///     and `say_info_line` prints today's logger line.
///     Their sibling is the quota wording module.
/// Why:
///     Each waiting line names the refusal words and prints as today's logger does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamFailureText } from './backend/beam/failure.ts';
/// ```
use crate::beam::beam_create_text::beam_failure_text;
/// Import names this module uses below.
/// What:
///     The line below brings the named items of one module into this file.
/// Why:
///     The code below calls them under their own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: import { name } from './module.ts';
/// ```
use crate::checking_and_wording_a_destroy::destroy_text::say_info_line_for;

/// Import the cleanup calls a quota refusal runs.
/// What:
///     `discard_failed_create` removes what the refusal left,
///     and `account_quota_refusal_text` builds the deadline sentence.
///     Their sibling is the wait that calls them.
/// Why:
///     A quota refusal removes any error-state machine and names the counts on deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { accountQuotaRefusalText, discardFailedCreate } from './backend/beam/create-failure.ts';
/// ```
use crate::beam::beam_create_cleanup::{
    account_quota_refusal_text,
    discard_failed_create,
};

/// Import the quota texts and state.
/// What:
///     `QuotaWaitState` holds the wait so far,
///     and these functions read retry intervals,
///     build descriptions,
///     due checks and lines,
///     and count holders.
///     Their sibling is the waiting flow this module runs.
/// Why:
///     The waiting lines and retry pause match today's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handleAccountQuotaRefusal } from './backend/beam/quota-wait.ts';
/// ```
use crate::beam::beam_create_quota::{
    QuotaWaitState,
    quota_wait_description,
    quota_wait_first_line,
    quota_wait_has_reported,
    quota_wait_key,
    quota_wait_repeated_line,
    quota_wait_report_due,
    record_quota_line,
    wait_now_ms,
};

/// Import the signal check and the quota holder reader.
/// What:
///     `asked_to_end` answers whether an ending signal arrived,
///     and `read_quota_holders` counts processors with the holder module.
///     Their sibling is the wait that checks and reads them.
/// Why:
///     An ending signal ends the wait and each line names the processors held now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { beamQuotaWaitHolders } from './backend/beam/quota-wait.ts';
/// ```
use crate::beam::beam_create_quota_holders::read_quota_holders;
/// Import who asked for this command and its ending request.
/// What:
///     `WhoAsked` holds the caller's ending request and answers whether a signal asked to end.
///     Its sibling is the library's `AskedToEnd`,
/// which holds the ending request alone.
/// Why:
///     The quota wait checks the caller's asker between lines and while it sleeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heard.signal !== undefined;
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// What follows the quota refusal when its deadline has passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const waitedText = (seconds) => ` It waited ${seconds} seconds for room before the deadline passed.`;
/// ```
fn waited_text(seconds: u64) -> String {
    return format!(" It waited {seconds} seconds for room before the deadline passed.");
}

/// Print one due waiting line of a quota wait.
/// What:
///     `fn report_quota_wait` checks whether a line is due,
///     reads the processor holders and prints the first or repeated line.
///     Its sibling is today's `reportQuotaWait`.
/// Why:
///     A waiting create names why it waits,
/// who holds processors and how to end the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function reportQuotaWait({ description, forced, now, state }) { ... }
/// ```
fn report_quota_wait(
    who: &WhoAsked,
    command: &BeamCommand,
    name: &str,
    description: &crate::beam::beam_create_quota::QuotaWaitDescription,
    now: i64,
    forced: bool,
    deadline_seconds: Option<u64>,
    state: &mut QuotaWaitState,
) {
    // What: the key of this line's place, quota and refusal words.
    // Why:  a changed key prints at once.
    let key: String = quota_wait_key(description);
    if !forced && !quota_wait_report_due(key.as_str(), now, state) {
        return;
    }
    // What: processors held now, or why the listing could not be read.
    // Why:  the line names who holds processors now.
    let holders = read_quota_holders(name, &|| {
        return run_with(who, command, &["vm", "list"], list_timeout_ms(who));
    });
    // What: the line this report prints, full the first time and short later.
    // Why:  today's first line carries the full facts and later ones only changes.
    let line: String = if quota_wait_has_reported(state) {
        quota_wait_repeated_line(description, &holders, now, state)
    } else {
        quota_wait_first_line(description, &holders, now, state, deadline_seconds)
    };
    say_info_line_for(who, "beamCreate", line);
    record_quota_line(state, description, now);
}

/// What one quota refusal asks the create loop to do next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Next = 'retry' | 'interrupted';
/// ```
pub(crate) enum QuotaNext {
    /// Try the same request on the same tier again.
    Retry,
    /// A signal ended the wait and the create.
    Interrupted,
}

/// Wait for room after one account quota refusal and answer whether to retry.
/// What:
///     `fn handle_account_quota_refusal` sets the wait's start and deadline,
///     removes any machine the refusal left,
///     prints the first line once,
///     sleeps up to the retry interval or the deadline,
///     refuses when the deadline passed,
///     and answers retry or interrupted.
///     Its sibling is today's `handleAccountQuotaRefusal`.
/// Why:
///     A full account waits for room in the same tier instead of asking a dearer one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function handleAccountQuotaRefusal({ ... }) { ... }
/// ```
pub(crate) fn handle_account_quota_refusal(
    who: &WhoAsked,
    command: &BeamCommand,
    answer: &ProgramAnswer,
    full_name: &str,
    name: &str,
    request_vcpus: f64,
    tier: &str,
    quota_wait_seconds: Option<u64>,
    quota_retry_delay_ms: u64,
    state: &mut QuotaWaitState,
) -> Result<QuotaNext, String> {
    // What: the current moment of this refusal.
    // Why:  the wait's start, deadline and elapsed text read it.
    let mut now: i64 = wait_now_ms();
    // What: the place, quota and refusal words of this wait.
    // Why:  every waiting line reads them.
    let description = quota_wait_description(
        full_name,
        tier,
        beam_failure_text(answer).as_str(),
        request_vcpus,
    );
    if state.started_at_ms.is_none() {
        // What: the moment this wait began.
        // Why:  elapsed time and the caller's deadline count from it.
        let started_at: i64 = now;
        // What: when the caller's longest wait passes, absent when none was given.
        // Why:  a deadline ends the wait with today's sentence.
        let deadline_at: Option<i64> = quota_wait_seconds.map(|seconds| {
            return started_at
                + i64::try_from(seconds)
                    .unwrap_or(i64::MAX)
                    .saturating_mul(1_000);
        });
        if let Some(deadline) = deadline_at
            && started_at >= deadline
        {
            return Err(account_quota_refusal_text(
                who, command, answer, full_name, name,
            ));
        }
        // What: what removing any machine this refusal left came to.
        // Why:  a failed removal ends the wait with today's account quota sentence.
        let removed: String = discard_failed_create(who, command, full_name, name);
        if removed.contains("also failed") {
            return Err(account_quota_refusal_text(
                who, command, answer, full_name, name,
            ));
        }
        state.started_at_ms = Some(started_at);
        state.deadline_at_ms = deadline_at;
        state.told = true;
        state.tries = 1;
        report_quota_wait(
            who,
            command,
            name,
            &description,
            now,
            true,
            quota_wait_seconds,
            state,
        );
    } else {
        state.tries += 1;
        now = wait_now_ms();
        if let Some(deadline) = state.deadline_at_ms
            && now >= deadline
        {
            let message: String = account_quota_refusal_text(who, command, answer, full_name, name);
            return Err(format!(
                "{message}{}",
                waited_text(quota_wait_seconds.unwrap_or(0))
            ));
        }
        let removed: String = discard_failed_create(who, command, full_name, name);
        if removed.contains("also failed") {
            return Err(account_quota_refusal_text(
                who, command, answer, full_name, name,
            ));
        }
        report_quota_wait(
            who,
            command,
            name,
            &description,
            now,
            false,
            quota_wait_seconds,
            state,
        );
    }
    if who.asked_to_end() {
        return Ok(QuotaNext::Interrupted);
    }
    // What: milliseconds left before this wait's deadline, or one retry interval when none.
    // Why:  the sleep never passes the deadline.
    let remaining: u64 = match state.deadline_at_ms {
        Some(deadline) => {
            let left: i64 = deadline - wait_now_ms();
            if left > 0 { left as u64 } else { 0 }
        }
        None => quota_retry_delay_ms,
    };
    // What: the pause before trying the same request again.
    // Why:  the shorter of the retry interval and the time left.
    let delay_ms: u64 = quota_retry_delay_ms.min(remaining);
    if delay_ms > 0 {
        // What: the started moment of this sleep.
        // Why:  the sleep ends early when an ending signal arrives.
        let started_sleep: i64 = wait_now_ms();
        loop {
            if who.asked_to_end() {
                return Ok(QuotaNext::Interrupted);
            }
            let slept: i64 = wait_now_ms() - started_sleep;
            if slept >= i64::try_from(delay_ms).unwrap_or(i64::MAX) {
                break;
            }
            let left: u64 = delay_ms - u64::try_from(slept.max(0)).unwrap_or(0);
            std::thread::sleep(std::time::Duration::from_millis(left.min(5)));
        }
    }
    if who.asked_to_end() {
        return Ok(QuotaNext::Interrupted);
    }
    if let Some(deadline) = state.deadline_at_ms
        && wait_now_ms() >= deadline
    {
        let message: String = account_quota_refusal_text(who, command, answer, full_name, name);
        return Err(format!(
            "{message}{}",
            waited_text(quota_wait_seconds.unwrap_or(0))
        ));
    }
    return Ok(QuotaNext::Retry);
}
