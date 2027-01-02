//! What:
//!     Sends one Compute Engine instance delete over HTTPS,
//!     waits for its operation and asks an unanswered delete again with the same request id.
//! Why:
//!     A destroy ends its machine through Google's own operations and retry rules,
//!     retries only where today's program retries and never makes a second delete.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/{gcloud-https-writes,gcloud-https-write-steps,gcloud-https-write-wait,gcloud-write-until-it-answers,gcloud-https-write-requests}.ts
//! ```

/// Import the JSON value type an operation or error answer holds.
use serde_json::Value;

/// Import the operating system random bytes for one request id.
/// What:
///     `sixteen_random_bytes` fills sixteen bytes from the kernel's random source.
///     Its sibling is today's `randomUUID`.
/// Why:
///     Compute Engine requires a non-zero UUID request id,
/// unique per wish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomUUID } from 'node:crypto';
/// ```
use crate::files_and_records_of_this_computer::os_random_bytes::sixteen_random_bytes;

/// Import the span type the operation poll sleeps for.
use std::time::Duration;

/// Import the HTTPS client answer,
/// method and request call.
/// What:
///     `GcloudAnswer` is one command answer,
///     `HttpMethod` names the request method,
///     `timed_out_answer` builds the deadline answer,
///     and `request_with_method` sends the authenticated request.
///     Their sibling is `request_url`,
/// the read-only call.
/// Why:
///     A delete and an operation wait share the read's client,
/// sign-in and deadlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requestUrl } from './gcloud-https-request-url.ts';
/// ```
use crate::gcloud::gcloud_answer::GcloudAnswer;
/// Import more names from the shared module.
use crate::gcloud::gcloud_https_client::{
    HttpMethod,
    HttpOutcome,
    request_with_method,
    timed_out_answer,
};

/// Import the read context of the write.
use crate::gcloud::gcloud_https_token::GcloudReadContext;

/// Import the refusal builder for operation errors and unusable answers.
use crate::gcloud::gcloud_https_refusal::refusal_answer;

/// Import the path segment encoder the operation wait path shares with the listing.
/// What:
///     `encode_component` encodes one path segment as JavaScript's `encodeURIComponent` does.
///     Its sibling is the page reader,
/// which this module does not call.
/// Why:
///     The operation wait path names the project,
/// zone and operation name in its URL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: encodeURIComponent(value).
/// ```
use crate::reading_words_and_printing::encoding_a_url_path_segment::encode_component;

/// Import the clock that reads the current moment.
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;

/// Import the thread sleep between two operation polls.
use std::thread;

/// How long the wait between two polls of one running operation is,
/// copied from `OPERATION_POLL_MS` in `package/mvm/cli/src/backend/gcloud/gcloud-https-write-wait.ts:32`.
const OPERATION_POLL_MS: u64 = 500;

/// Goal status of an operation Google Cloud finished.
const DONE_STATUS: &str = "DONE";

/// HTTP status a failed operation's error names when it carries no numeric code.
const BAD_REQUEST_STATUS: u16 = 400;

/// Status a failed operation's error names when its own words are missing.
const INTERNAL_ERROR_STATUS: u16 = 500;

/// Operation name the HTTPS write path uses for an instance delete.
const INSTANCE_DELETE_LABEL: &str = "compute.instances.delete";

/// Operation name the HTTPS write path uses for a disk delete,
/// copied from the translate of a `gcloud compute disks delete` in
/// `package/mvm/cli/src/backend/gcloud/gcloud-https-write-translator.ts:180`.
const DISK_DELETE_LABEL: &str = "compute.disks.delete";

/// Lowercase hexadecimal digits of a request id.
const HEX_DIGITS: [u8; 16] = *b"0123456789abcdef";

/// Make one fresh request id for one wish to delete a resource.
/// What:
///     `pub(crate) fn new_request_id() -> String` reads sixteen random bytes
///     and formats them as a version 4 UUID.
///     Its sibling is today's `newWriteRequestId` with `randomUUID`.
/// Why:
///     A retry of the same wish sends the same id,
/// so Google makes nothing twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newRequestId(): string { return randomUUID(); }
/// ```
pub(crate) fn new_request_id() -> String {
    // What: sixteen random bytes, changed to version 4 and the RFC variant.
    // Why:  Compute Engine accepts only a UUID and refuses the zero UUID.
    let mut raw: [u8; 16] = sixteen_random_bytes();
    raw[6] = (raw[6] & 0x0f) | 0x40;
    raw[8] = (raw[8] & 0x3f) | 0x80;
    // What: the UUID text, with hyphens after bytes four, six, eight and ten.
    // Why:  the API and today's stand-ins check the hyphenated shape.
    let mut text: String = String::with_capacity(36);
    for (index, byte) in raw.iter().enumerate() {
        if index == 4 || index == 6 || index == 8 || index == 10 {
            text.push('-');
        }
        text.push(char::from(HEX_DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(HEX_DIGITS[usize::from(byte & 0x0f)]));
    }
    return text;
}

/// What one write request answered.
/// What:
///     `WriteReply` holds the parsed JSON value,
///     or the command answer that ends the write.
///     Its sibling is today's `{ answer } | { kind: 'json', value }` union.
/// Why:
///     A refusal ends the write at once,
/// while a JSON answer continues to the operation wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WriteReply = { answer: GcloudAnswer } | { kind: 'json'; value: unknown };
/// ```
enum WriteReply {
    /// The answer that ends the write.
    Answer {
        /// The answer that ends the write.
        answer: GcloudAnswer,
    },
    /// The parsed JSON body of a successful request.
    Json {
        /// The parsed JSON value of the answer.
        value: Value,
    },
}

/// Send one write request with its request id.
/// What:
///     `fn send_write(context, label, method, path, query) -> WriteReply` sends one authenticated request
///     and turns its refusal into today's refused answer.
///     Its sibling is today's `sendWrite`.
/// Why:
///     A delete and an operation wait share the same request handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sendWrite({ context, label, method, path, requestId }): Promise<WriteReply> { ... }
/// ```
fn send_write(
    context: &GcloudReadContext,
    label: &str,
    method: HttpMethod,
    path: &str,
    query: &[(&str, &str)],
) -> WriteReply {
    let outcome: HttpOutcome = request_with_method(context, label, method, path, query);
    return match outcome {
        HttpOutcome::Stop {
            answer,
        } => WriteReply::Answer {
            answer,
        },
        HttpOutcome::Refusal {
            stderr,
            status: _status,
        } => WriteReply::Answer {
            answer: GcloudAnswer {
                status: Some(1),
                stdout: String::new(),
                stderr,
                timed_out: false,
                deadline_ms: None,
                api_unanswered: false,
            },
        },
        HttpOutcome::Json {
            value,
        } => WriteReply::Json {
            value,
        },
    };
}

/// Build the refused answer for one operation error object.
/// What:
///     `fn operation_error_answer(context, error, label) -> GcloudAnswer` builds today's refusal
///     from the error's own status and fields.
///     Its sibling is today's `operationErrorAnswer`.
/// Why:
///     A DONE operation carrying an error becomes the refusal gcloud would have printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function operationErrorAnswer({ context, error, label }): GcloudAnswer { const status = typeof error.code === 'number' ? error.code : 400; return { status: 1, stderr: refusalAnswer({ inBody: JSON.stringify({ error }), label, provider: context.provider, status }).stderr, stdout: '', timedOut: false }; }
/// ```
fn operation_error_answer(
    context: &GcloudReadContext,
    label: &str,
    error: &Value,
) -> GcloudAnswer {
    let status: u16 = match error.get("code").and_then(Value::as_f64) {
        Some(code) if code.is_finite() && code >= 0.0 && code <= f64::from(u16::MAX) => code as u16,
        _ => BAD_REQUEST_STATUS,
    };
    let mut root = serde_json::Map::new();
    root.insert("error".to_owned(), error.clone());
    let in_body: String = Value::Object(root).to_string();
    return refusal_answer(context, label, status, in_body.as_str());
}

/// Build the refused answer that says the provider answered no usable record.
/// What:
///     `fn unusable_answer(context, label, said) -> GcloudAnswer` wraps one sentence in today's
///     500 error body and builds its refusal.
///     Its sibling is today's `unusableAnswer`.
/// Why:
///     An operation without a record or a name ends the write in today's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unusableAnswer({ context, label, said }): GcloudAnswer { return operationErrorAnswer({ context, error: { code: 500, errors: [{ code: 'INTERNAL_ERROR', message: said, reason: 'INTERNAL_ERROR' }], message: said }, label }); }
/// ```
fn unusable_answer(
    context: &GcloudReadContext,
    label: &str,
    said: &str,
) -> GcloudAnswer {
    let mut entry = serde_json::Map::new();
    entry.insert("code".to_owned(), Value::from("INTERNAL_ERROR"));
    entry.insert("message".to_owned(), Value::from(said));
    entry.insert("reason".to_owned(), Value::from("INTERNAL_ERROR"));
    let mut error = serde_json::Map::new();
    error.insert("code".to_owned(), Value::from(INTERNAL_ERROR_STATUS));
    error.insert(
        "errors".to_owned(),
        Value::Array(vec![Value::Object(entry)]),
    );
    error.insert("message".to_owned(), Value::from(said));
    return operation_error_answer(context, label, &Value::Object(error));
}

/// Turn a finished operation into either its record or the refusal its error names.
/// What:
///     `fn operation_result(context, label, operation) -> Result<Value, GcloudAnswer>` checks the error field
///     and answers the finished operation when there is none.
///     Its sibling is today's `resultOf` inside `waitForOperation`.
/// Why:
///     A finished operation carrying an error is refused in the provider's own words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resultOf(context, label, current) { if (isRecord(current.error)) return { answer: operationErrorAnswer({ context, error: current.error, label }) }; return { kind: 'done', operation: current }; }
/// ```
fn operation_result(
    context: &GcloudReadContext,
    label: &str,
    operation: Value,
) -> Result<Value, GcloudAnswer> {
    let error: Option<&Value> = operation.get("error").filter(|value| {
        return value.is_object();
    });
    if let Some(error_value) = error {
        return Err(operation_error_answer(context, label, error_value));
    }
    return Ok(operation);
}

/// Wait for one operation by its own name through the zone's wait call.
/// What:
///     `fn wait_for_operation(context, label, operation, project, zone) -> Result<Value, GcloudAnswer>`
///     polls the zone's operation wait until its status is DONE or the deadline passes.
///     Its sibling is today's `waitForOperation`.
/// Why:
///     A delete answers an operation whose completion must be seen before the destroy prints its lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function waitForOperation({ context, label, operation, project, zone }): Promise<{ answer: GcloudAnswer } | { kind: 'done'; operation: unknown }> { ... }
/// ```
fn wait_for_operation(
    context: &GcloudReadContext,
    label: &str,
    operation: &Value,
    project: &str,
    zone: &str,
) -> Result<Value, GcloudAnswer> {
    let Some(operation_object) = operation.as_object() else {
        return Err(unusable_answer(
            context,
            label,
            "the Google Cloud write answered no operation record",
        ));
    };
    let operation_name: String = operation_object
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    if operation_name.is_empty() {
        return Err(unusable_answer(
            context,
            label,
            "the Google Cloud write answer carried an operation with no name",
        ));
    }
    let wait_path: String = format!(
        "/projects/{}/zones/{}/operations/{}/wait",
        encode_component(project),
        encode_component(zone),
        encode_component(operation_name.as_str())
    );
    let mut current: Value = operation.clone();
    let mut waited: bool = false;
    loop {
        if waited && current.get("status").and_then(Value::as_str) == Some(DONE_STATUS) {
            return operation_result(context, label, current);
        }
        if system_clock_ms() >= context.deadline_at_ms {
            return Err(timed_out_answer(context, true));
        }
        let outcome: HttpOutcome =
            request_with_method(context, label, HttpMethod::Post, wait_path.as_str(), &[]);
        let next: Value = match outcome {
            HttpOutcome::Stop {
                answer,
            } => return Err(answer),
            HttpOutcome::Refusal {
                stderr,
                status: _status,
            } => {
                return Err(GcloudAnswer {
                    status: Some(1),
                    stdout: String::new(),
                    stderr,
                    timed_out: false,
                    deadline_ms: None,
                    api_unanswered: false,
                });
            }
            HttpOutcome::Json {
                value,
            } => value,
        };
        let next_record: Value = if next.is_object() {
            next
        } else {
            current.clone()
        };
        if next_record.get("status").and_then(Value::as_str) == Some(DONE_STATUS) {
            return operation_result(context, label, next_record);
        }
        thread::sleep(Duration::from_millis(OPERATION_POLL_MS));
        current = next_record;
        waited = true;
    }
}

/// Send one delete of a zonal resource and wait for its operation.
/// What:
///     `fn delete_zoned_step(context, label, resource_word, project, zone, name, request_id) -> GcloudAnswer`
///     sends the DELETE of one resource under `resource_word` with its request id,
///     waits for the answered operation,
///     and answers today's successful or refused answer.
///     Its sibling is today's `sendDeleteOrPatch` for a plain delete.
/// Why:
///     Instance and disk deletes differ only in their resource word and operation label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function deleteZonedStep({ context, label, resourceWord, project, zone, name, requestId }): Promise<GcloudAnswer> { ... }
/// ```
fn delete_zoned_step(
    context: &GcloudReadContext,
    label: &str,
    resource_word: &str,
    project: &str,
    zone: &str,
    name: &str,
    request_id: &str,
) -> GcloudAnswer {
    let path: String = format!(
        "/projects/{}/zones/{}/{resource_word}/{}",
        encode_component(project),
        encode_component(zone),
        encode_component(name)
    );
    let sent: WriteReply = send_write(
        context,
        label,
        HttpMethod::Delete,
        path.as_str(),
        &[("requestId", request_id)],
    );
    let operation: Value = match sent {
        WriteReply::Answer {
            answer,
        } => return answer,
        WriteReply::Json {
            value,
        } => value,
    };
    let finished: Value = match wait_for_operation(context, label, &operation, project, zone) {
        Ok(done_value) => done_value,
        Err(answer) => return answer,
    };
    return GcloudAnswer {
        status: Some(0),
        stdout: serde_json::to_string(&finished).unwrap_or_default(),
        stderr: String::new(),
        timed_out: false,
        deadline_ms: None,
        api_unanswered: false,
    };
}

/// Send one instance delete step and wait for its operation.
/// What:
///     `pub(crate) fn delete_instance_step(context, project, zone, full_name, request_id) -> GcloudAnswer`
///     sends the DELETE with its request id,
///     waits for the answered operation,
///     and answers today's successful or refused answer.
///     Its sibling is today's `sendDeleteOrPatch` for a plain instance delete.
/// Why:
///     This is the only changing request a plain destroy sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function deleteInstanceStep({ context, project, zone, fullName, requestId }): Promise<GcloudAnswer> { ... }
/// ```
pub(crate) fn delete_instance_step(
    context: &GcloudReadContext,
    project: &str,
    zone: &str,
    full_name: &str,
    request_id: &str,
) -> GcloudAnswer {
    return delete_zoned_step(
        context,
        INSTANCE_DELETE_LABEL,
        "instances",
        project,
        zone,
        full_name,
        request_id,
    );
}

/// Send one disk delete step and wait for its operation.
/// What:
///     `pub(crate) fn delete_disk_step(context, project, zone, disk_name, request_id) -> GcloudAnswer`
///     sends the DELETE of one disk with its request id,
///     waits for the answered operation,
///     and answers today's successful or refused answer.
///     Its sibling is today's `sendDeleteOrPatch` for a plain disk delete.
/// Why:
///     Removing a kept template disk sends this one changing request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function deleteDiskStep({ context, project, zone, diskName, requestId }): Promise<GcloudAnswer> { ... }
/// ```
pub(crate) fn delete_disk_step(
    context: &GcloudReadContext,
    project: &str,
    zone: &str,
    disk_name: &str,
    request_id: &str,
) -> GcloudAnswer {
    return delete_zoned_step(
        context,
        DISK_DELETE_LABEL,
        "disks",
        project,
        zone,
        disk_name,
        request_id,
    );
}
