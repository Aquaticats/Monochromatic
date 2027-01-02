//! What:
//!     Sends one Compute Engine instance delete over HTTPS
//!     and asks an unanswered delete again with the same request id.
//! Why:
//!     A destroy ends its machine through Google's own operations and retry rules,
//!     retries only where today's program retries and never makes a second delete.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{gcloud-write-until-it-answers,gcloud-https-writes}.ts
//! ```

/// Import the answer type of one Compute Engine call.
use crate::gcloud::gcloud_answer::GcloudAnswer;

/// Import the read context of the write.
use crate::gcloud::gcloud_https_token::GcloudReadContext;

/// Import the retry wait shared with the listing calls.
/// What:
///     `ask_until_answers` repeats a call that got no answer until its bound passes,
///     and `GcloudReadError` carries the retryable failure.
///     Their sibling is today's `askGcloudUntilItAnswers`.
/// Why:
///     A delete retries after growing pauses with the same request id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { askGcloudUntilItAnswers } from './a-gcloud-call-that-got-no-answer.ts';
/// ```
use crate::gcloud::gcloud_https_pages::{
    GcloudReadError,
    ask_until_answers,
};

/// Import the delete request and wait step.
use crate::gcloud::gcloud_https_write_requests::{
    delete_instance_step,
    new_request_id,
};

/// Import the instance listing that settles an unanswered delete at its bound.
use crate::gcloud::gcloud_list_requests::read_instances;

/// Import the info line writer for the HTTPS write's success line.
use crate::checking_and_wording_a_destroy::destroy_text::say_mvm_info_line;

/// Longest one `gcloud compute instances delete` may take before mvm treats it as unconfirmed,
/// copied from `DELETE_TIMEOUT_MS` in `package/mvm/cli/src/backend/gcloud/config.ts:558`.
const DELETE_TIMEOUT_MS: u64 = 180_000;

/// Why one write answer is one that got no answer,
/// or nothing when the provider answered the call.
/// What:
///     `fn write_got_no_answer(answer) -> Option<String>` answers the unanswered or timeout reason.
///     Its sibling is today's `writeGotNoAnswer`.
/// Why:
///     Only an unanswered or timed-out try is asked again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeGotNoAnswer(answer): string | undefined { if (answer.apiUnanswered === true) return answer.stderr === '' ? 'the Google Cloud API gave no answer' : answer.stderr; if (answer.timedOut) return answer.stderr === '' ? 'the command did not finish before its deadline' : answer.stderr; return undefined; }
/// ```
fn write_got_no_answer(answer: &GcloudAnswer) -> Option<String> {
    if answer.api_unanswered {
        if answer.stderr.is_empty() {
            return Some(String::from("the Google Cloud API gave no answer"));
        }
        return Some(answer.stderr.clone());
    }
    if answer.timed_out {
        if answer.stderr.is_empty() {
            return Some(String::from(
                "the command did not finish before its deadline",
            ));
        }
        return Some(answer.stderr.clone());
    }
    return None;
}

/// Whether one failed answer says Google Cloud no longer holds the deleted resource.
/// What:
///     `fn write_answer_says_not_found(answer) -> bool` checks both streams lower-cased for not-found words.
///     Its sibling is today's `writeAnswerSaysNotFound`.
/// Why:
///     A repeat that answers not-found means the lost delete already went through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAnswerSaysNotFound(answer): boolean { const text = `${answer.stderr}${answer.stdout}`.toLowerCase(); return text.includes('notfound') || text.includes('not found'); }
/// ```
fn write_answer_says_not_found(answer: &GcloudAnswer) -> bool {
    let text: String = format!("{}{}", answer.stderr, answer.stdout).to_lowercase();
    return text.contains("notfound") || text.contains("not found");
}

/// The successful answer of a write that needs no fresh operation record.
/// What:
///     `fn write_done_answer(answer) -> GcloudAnswer` keeps the answer's standard output and sets status zero.
///     Its sibling is today's `writeDoneAnswer`.
/// Why:
///     A not-found repeat and a listing that shows the resource gone both report the delete done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeDoneAnswer(answer?): GcloudAnswer { return { status: 0, stderr: '', stdout: answer?.stdout ?? '', timedOut: false }; }
/// ```
fn write_done_answer(answer: &GcloudAnswer) -> GcloudAnswer {
    return GcloudAnswer {
        status: Some(0),
        stdout: answer.stdout.clone(),
        stderr: String::new(),
        timed_out: false,
        deadline_ms: None,
        api_unanswered: false,
    };
}

/// Whether one instance listing shows a deleted machine gone.
/// What:
///     `fn instance_is_gone(project, zone, full_name, base) -> bool` reads the zone's instances
///     and answers whether the whole listing names no such machine.
///     Its sibling is today's `writeResourceIsGone` for instances.
/// Why:
///     One listing read settles a delete that stayed unanswered until the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function instanceIsGone(project, zone, fullName, base): Promise<boolean> { try { const machines = await listGcloudMachines({ project, zones: [zone] }); return !machines.some(m => m.fullName === fullName); } catch { return false; } }
/// ```
fn instance_is_gone(
    project: &str,
    zone: &str,
    full_name: &str,
    base: &GcloudReadContext,
) -> bool {
    let zones: [String; 1] = [zone.to_owned()];
    let read = match read_instances(project, zones.as_slice(), base) {
        Ok(found) => found,
        Err(_) => return false,
    };
    if !read.problems.is_empty() {
        return false;
    }
    return !read
        .machines
        .iter()
        .any(|machine| return machine.full_name == full_name);
}

/// Send one instance delete until it answers,
/// asking an unanswered call again with the same request id.
/// What:
///     `pub(crate) fn delete_instance(base, project, zone, full_name) -> GcloudAnswer`
///     asks the delete again after growing pauses with one request id,
///     treats not-found on a repeat as done,
///     and settles an unanswered bound by one listing read.
///     Its sibling is today's `deleteGcloudInstance` with `sendGcloudWriteUntilItAnswers`.
/// Why:
///     The destroy retries exactly where today's program retries and never makes a second delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function deleteInstance(base, project, zone, fullName): Promise<GcloudAnswer> { ... }
/// ```
pub(crate) fn delete_instance(
    base: &GcloudReadContext,
    project: &str,
    zone: &str,
    full_name: &str,
) -> GcloudAnswer {
    let request_id: String = new_request_id();
    let mut last: Option<GcloudAnswer> = None;
    let mut attempt: u64 = 0;
    let what: String = format!("deleting Google Cloud instance {full_name} in {zone}");
    let result = ask_until_answers(what.as_str(), || {
        let context: GcloudReadContext = base.for_deadline(DELETE_TIMEOUT_MS);
        let current_attempt: u64 = attempt;
        attempt += 1;
        let answer: GcloudAnswer =
            delete_instance_step(&context, project, zone, full_name, request_id.as_str());
        say_mvm_info_line(String::from(
            "the Google Cloud write compute instances delete went over HTTPS",
        ));
        if current_attempt > 0 && answer.status != Some(0) && write_answer_says_not_found(&answer) {
            let done: GcloudAnswer = write_done_answer(&answer);
            last = Some(done.clone());
            return Ok(done);
        }
        last = Some(answer.clone());
        return match write_got_no_answer(&answer) {
            Some(reason) => Err(GcloudReadError {
                message: reason,
                not_whole: true,
            }),
            None => Ok(answer),
        };
    });
    let bound_error: GcloudReadError = match result {
        Ok(answer) => return answer,
        Err(error) => error,
    };
    let last_answer: Option<GcloudAnswer> = last;
    if instance_is_gone(project, zone, full_name, base) {
        return match last_answer {
            Some(answer) => write_done_answer(&answer),
            None => GcloudAnswer {
                status: Some(0),
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                deadline_ms: None,
                api_unanswered: false,
            },
        };
    }
    return match last_answer {
        Some(answer) => answer,
        None => GcloudAnswer {
            status: None,
            stdout: String::new(),
            stderr: bound_error.message,
            timed_out: false,
            deadline_ms: None,
            api_unanswered: true,
        },
    };
}
