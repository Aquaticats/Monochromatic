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

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and standard output.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The delete's retry waits,
/// listings and info line belong to who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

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

/// Import the delete requests and wait step.
use crate::gcloud::gcloud_https_write_requests::{
    delete_disk_step,
    delete_instance_step,
    new_request_id,
};

/// Import the instance listing that settles an unanswered delete at its bound.
use crate::gcloud::gcloud_list_requests::read_instances;

/// Import the disk listing that settles an unanswered disk delete at its bound.
/// What:
///     `read_disks` lists every disk in the named zones over HTTPS.
///     Its sibling is `read_instances` for machines.
/// Why:
///     An unanswered disk delete is settled by one read of the disks listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listGcloudDisks } from './machine-presence.ts';
/// ```
use crate::gcloud::gcloud_disk_reading::read_disks;

/// Import the info line writer for the HTTPS write's success line.
use crate::checking_and_wording_a_destroy::destroy_text::say_mvm_info_line_for;

/// Longest one `gcloud compute instances delete` may take before mvm treats it as unconfirmed,
/// copied from `DELETE_TIMEOUT_MS` in `package/mvm/cli/src/backend/gcloud/config.ts:558`.
const DELETE_TIMEOUT_MS: u64 = 180_000;

/// Longest one `gcloud compute disks delete` may take before mvm treats it as unconfirmed,
/// copied from `LIST_TIMEOUT_MS` in `package/mvm/cli/src/backend/gcloud-command-config.ts:94`,
/// which `deleteGcloudRunCommitDisk` passes as its deadline.
const DISK_DELETE_TIMEOUT_MS: u64 = 60_000;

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
    who: &WhoAsked,
    project: &str,
    zone: &str,
    full_name: &str,
    base: &GcloudReadContext,
) -> bool {
    let zones: [String; 1] = [zone.to_owned()];
    let read = match read_instances(who, project, zones.as_slice(), base) {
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

/// Whether one disk listing shows a deleted disk gone.
/// What:
///     `fn disk_is_gone(project, zone, name, base) -> bool` reads the zone's disks
///     and answers whether the listing names no such disk.
///     Its sibling is today's `writeResourceIsGone` for disks.
/// Why:
///     One listing read settles a disk delete that stayed unanswered until the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function diskIsGone(project, zone, name, base): Promise<boolean> { try { const disks = await listGcloudDisks({ project, zones: [zone] }); return !disks.some(d => d.name === name); } catch { return false; } }
/// ```
fn disk_is_gone(
    who: &WhoAsked,
    project: &str,
    zone: &str,
    name: &str,
    base: &GcloudReadContext,
) -> bool {
    let zones: [String; 1] = [zone.to_owned()];
    let disks = match read_disks(who, project, zones.as_slice(), base) {
        Ok(found) => found,
        Err(_) => return false,
    };
    return !disks.iter().any(|disk| return disk.name == name);
}

/// Send one zonal resource delete until it answers.
/// What:
///     `fn delete_until_answers` asks one delete step again after growing pauses with one request id,
///     treats not-found on a repeat as done,
///     and settles an unanswered bound by one listing read.
///     Its sibling is today's `sendGcloudWriteUntilItAnswers`.
/// Why:
///     Instance and disk deletes retry the same way and differ only in their step,
/// bound and text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function deleteUntilAnswers({ base, project, zone, name, step, timeoutMs, infoMessage, what, isGone }): Promise<GcloudAnswer> { ... }
/// ```
fn delete_until_answers(
    who: &WhoAsked,
    base: &GcloudReadContext,
    project: &str,
    zone: &str,
    name: &str,
    timeout_ms: u64,
    info_message: &str,
    what: &str,
    step: impl Fn(&GcloudReadContext, &str, &str, &str, &str) -> GcloudAnswer,
    is_gone: impl Fn(&WhoAsked, &str, &str, &str, &GcloudReadContext) -> bool,
) -> GcloudAnswer {
    let request_id: String = new_request_id();
    let mut last: Option<GcloudAnswer> = None;
    let mut attempt: u64 = 0;
    let result = ask_until_answers(who, what, || {
        let context: GcloudReadContext = base.for_deadline(timeout_ms);
        let current_attempt: u64 = attempt;
        attempt += 1;
        let answer: GcloudAnswer = step(&context, project, zone, name, request_id.as_str());
        say_mvm_info_line_for(who, String::from(info_message));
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
    if is_gone(who, project, zone, name, base) {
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
    who: &WhoAsked,
    base: &GcloudReadContext,
    project: &str,
    zone: &str,
    full_name: &str,
) -> GcloudAnswer {
    let what: String = format!("deleting Google Cloud instance {full_name} in {zone}");
    return delete_until_answers(
        who,
        base,
        project,
        zone,
        full_name,
        DELETE_TIMEOUT_MS,
        "the Google Cloud write compute instances delete went over HTTPS",
        what.as_str(),
        |context, project_id, zone_id, name, request_id| {
            return delete_instance_step(context, project_id, zone_id, name, request_id);
        },
        |gone_who, project_id, zone_id, name, context| {
            return instance_is_gone(gone_who, project_id, zone_id, name, context);
        },
    );
}

/// Send one disk delete until it answers,
/// asking an unanswered call again with the same request id.
/// What:
///     `pub(crate) fn delete_disk(base, project, zone, disk_name) -> GcloudAnswer`
///     asks the delete again after growing pauses with one request id,
///     treats not-found on a repeat as done,
///     and settles an unanswered bound by one listing read.
///     Its sibling is today's `deleteGcloudRunCommitDisk` with `sendGcloudWriteUntilItAnswers`.
/// Why:
///     A template removal retries exactly where today's program retries and never makes a second delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function deleteDisk(base, project, zone, diskName): Promise<GcloudAnswer> { ... }
/// ```
pub(crate) fn delete_disk(
    who: &WhoAsked,
    base: &GcloudReadContext,
    project: &str,
    zone: &str,
    disk_name: &str,
) -> GcloudAnswer {
    let what: String = format!("deleting Google Cloud disk {disk_name} in {zone}");
    return delete_until_answers(
        who,
        base,
        project,
        zone,
        disk_name,
        DISK_DELETE_TIMEOUT_MS,
        "the Google Cloud write compute disks delete went over HTTPS",
        what.as_str(),
        |context, project_id, zone_id, name, request_id| {
            return delete_disk_step(context, project_id, zone_id, name, request_id);
        },
        |gone_who, project_id, zone_id, name, context| {
            return disk_is_gone(gone_who, project_id, zone_id, name, context);
        },
    );
}
