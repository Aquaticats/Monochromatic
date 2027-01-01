//! What:
//!     Reads every page of one Compute Engine list,
//!     parses Google Cloud JSON answers,
//!     and repeats an unanswered read until its wait ends.
//! Why:
//!     A listing spans pages and zones,
//!     and a cut-off or unanswered answer keeps today's retry and failure words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/gcloud-https-listings.ts, gcloud-answer-json.ts and a-gcloud-call-that-got-no-answer.ts
//! ```

/// Import the percent encoder for one path segment.
/// What:
///     `utf8_percent_encode` encodes bytes outside an ASCII set as `%XX`;
///     `AsciiSet` and `NON_ALPHANUMERIC` describe the characters kept and encoded.
///     Their sibling is the hand-written encoder this replaces.
/// Why:
///     A zone or page token in a path segment is encoded as JavaScript's encodeURIComponent does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: encodeURIComponent(value).
/// ```
use percent_encoding::{
    AsciiSet,
    NON_ALPHANUMERIC,
    utf8_percent_encode,
};

/// Import the JSON value type the answers parse into.
use serde_json::Value;

/// Import the answer and request types and call of the HTTPS client.
use crate::gcloud_https_client::{
    GcloudAnswer,
    HttpOutcome,
    request_url,
};

/// Import the read context of one HTTPS read.
/// What:
///     `GcloudReadContext` holds the API root,
/// deadline and token.
///     Its sibling is today's `ReadContext`.
/// Why:
///     Every page request of one read shares its context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadContext } from './gcloud-https-request-context.ts';
/// ```
use crate::gcloud_https_token::GcloudReadContext;

/// Import the text masking and trimming helpers a failure quotes.
use crate::gcloud_text_masking::mask_gcloud_text;
/// Import the JavaScript whitespace trim the failure quoting uses.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes.
///     Its sibling `str::trim` differs at U+FEFF and U+0085.
/// Why:
///     Today's failure sentence quotes the command's streams after JavaScript trimmed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: text.trim().
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the clock and sleep used by the retry wait.
use std::thread;
/// Import the time span type the retry pause uses.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     The pause between two tries is a span of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout(resolve, delayMs).
/// ```
use std::time::Duration;

/// Largest page Compute Engine accepts for a list request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_RESULTS_PER_PAGE = '500';
/// ```
pub(crate) const MAX_RESULTS_PER_PAGE: &str = "500";

/// Longest the tries of one unanswered call take together,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_ANSWER_WAIT_MS = 120_000;
/// ```
const GCLOUD_ANSWER_WAIT_MS: u64 = 120_000;

/// Pause between two tries of one unanswered call,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_ANSWER_PAUSE_MS = 2_000;
/// ```
const GCLOUD_ANSWER_PAUSE_MS: u64 = 2_000;

/// Longest pause between two tries,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_ANSWER_MAX_PAUSE_MS = 15_000;
/// ```
const GCLOUD_ANSWER_MAX_PAUSE_MS: u64 = 15_000;

/// Environment variable overriding the wait for an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_ANSWER_WAIT_ENV = 'MVM_GCLOUD_ANSWER_WAIT_MS';
/// ```
const GCLOUD_ANSWER_WAIT_ENV: &str = "MVM_GCLOUD_ANSWER_WAIT_MS";

/// Environment variable overriding the pause between tries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_ANSWER_PAUSE_ENV = 'MVM_GCLOUD_ANSWER_PAUSE_MS';
/// ```
const GCLOUD_ANSWER_PAUSE_ENV: &str = "MVM_GCLOUD_ANSWER_PAUSE_MS";

/// Environment variable overriding one listing request's deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_ENV = 'MVM_GCLOUD_LIST_TIMEOUT_MS';
/// ```
const LIST_TIMEOUT_ENV: &str = "MVM_GCLOUD_LIST_TIMEOUT_MS";

/// Longest one instances listing request may take,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
const LIST_TIMEOUT_MS: u64 = 60_000;

/// Longest one machine-types listing request may take,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINE_TYPES_LIST_TIMEOUT_MS = 180_000;
/// ```
pub(crate) const MACHINE_TYPES_LIST_TIMEOUT_MS: u64 = 180_000;

/// Why a Google Cloud answer could not be read.
/// What:
///     `GcloudReadError` holds the message today's program prints and whether asking again may bring a whole answer.
///     Its sibling is the answer value a successful read returns.
/// Why:
///     Only a cut-off,
/// ended or unanswered call is asked again;
/// a refusal is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class GcloudAnswerNotWholeError extends Error {}
/// ```
pub(crate) struct GcloudReadError {
    /// Message today's program prints for this failure.
    pub(crate) message: String,
    /// Whether asking again may bring a whole answer.
    pub(crate) not_whole: bool,
}

/// Read the instances listing deadline from the environment or today's default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gcloudListTimeoutMs(): number { ... }
/// ```
pub(crate) fn list_timeout_ms() -> u64 {
    return crate::gcloud_https_token::positive_milliseconds(LIST_TIMEOUT_ENV, LIST_TIMEOUT_MS);
}

/// Characters kept unencoded in one path segment as JavaScript's `encodeURIComponent` keeps them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEGMENT = NON_ALPHANUMERIC.delete('-_.!~*\'()');
/// ```
const PATH_SEGMENT: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'_')
    .remove(b'.')
    .remove(b'!')
    .remove(b'~')
    .remove(b'*')
    .remove(b'\'')
    .remove(b'(')
    .remove(b')');

/// Percent-encode one path segment as JavaScript's `encodeURIComponent` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encode = (value: string) => encodeURIComponent(value);
/// ```
pub(crate) fn encode_component(value: &str) -> String {
    return utf8_percent_encode(value, PATH_SEGMENT).to_string();
}

/// What reading all pages of one list answered.
/// What:
///     `Pages` holds every item in page order,
///     and `Stop` carries the command answer that ends the read.
///     Its sibling is today's `readAllPages` answer union.
/// Why:
///     A page read either collects more records or ends the whole read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pages = { items: unknown[] } | { kind: 'stop'; answer: GcloudAnswer };
/// ```
pub(crate) enum Pages {
    /// Every item read from the pages.
    Items {
        /// Items read from every page in page order.
        items: Vec<Value>,
    },
    /// The answer that ends the whole read.
    Stop {
        /// The command answer that ends the read.
        answer: GcloudAnswer,
    },
}

/// Read every page of one Compute Engine list.
/// What:
///     `pub(crate) fn read_all_pages(context, label, path) -> Pages` asks `maxResults=500` pages,
///     follows `nextPageToken` once per token,
///     and returns every item in page order or the answer that ends the read.
///     Its sibling is today's `readAllPages`.
/// Why:
///     Compute Engine pages long lists and a repeated token must not loop the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readAllPages({ context, label, path }): Promise<Pages> { ... }
/// ```
pub(crate) fn read_all_pages(
    context: &GcloudReadContext,
    label: &str,
    path: &str,
) -> Pages {
    // What: every item read so far, in page order.
    // Why:  the caller receives them in the order the provider listed them.
    let mut items: Vec<Value> = Vec::new();
    // What: the token of the next page, empty for the first.
    // Why:  an empty token names the first page.
    let mut page_token: String = String::new();
    // What: tokens already followed.
    // Why:  a token the server repeats ends the read instead of looping it.
    let mut seen_tokens: Vec<String> = Vec::new();
    loop {
        // What: the query of this page.
        // Why:  today's request carries the page size and any page token, encoded by ureq.
        let mut query: Vec<(&str, &str)> = vec![("maxResults", MAX_RESULTS_PER_PAGE)];
        if !page_token.is_empty() {
            query.push(("pageToken", page_token.as_str()));
        }
        // What: this page request's outcome.
        // Why:  a refusal, stop answer or JSON value each take their own path below.
        let outcome: HttpOutcome = request_url(context, label, path, query.as_slice());
        let value: Value = match outcome {
            HttpOutcome::Stop {
                answer,
            } => {
                return Pages::Stop {
                    answer,
                };
            }
            HttpOutcome::Refusal {
                stderr,
                status: _status,
            } => {
                return Pages::Stop {
                    answer: GcloudAnswer {
                        status: Some(1),
                        stdout: String::new(),
                        stderr,
                        timed_out: false,
                        deadline_ms: None,
                        api_unanswered: false,
                    },
                };
            }
            HttpOutcome::Json {
                value,
            } => value,
        };
        let Some(object) = value.as_object() else {
            // What: a non-object page body as the command's printed answer.
            // Why:  today's parser turns it into JSON text and fails the list parse.
            return Pages::Stop {
                answer: GcloudAnswer {
                    status: Some(0),
                    stdout: serde_json::to_string(&value).unwrap_or_default(),
                    stderr: String::new(),
                    timed_out: false,
                    deadline_ms: None,
                    api_unanswered: false,
                },
            };
        };
        if let Some(page_items) = object.get("items").and_then(Value::as_array) {
            for item in page_items {
                items.push(item.clone());
            }
        }
        // What: the next page's token, empty when this was the last.
        // Why:  a string token continues the read.
        let next: String = object
            .get("nextPageToken")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if next.is_empty() || seen_tokens.contains(&next) {
            return Pages::Items {
                items,
            };
        }
        seen_tokens.push(next.clone());
        page_token = next;
    }
}

/// Quote the command's words for a failure message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const quoted = (answer, project, lead) => { const said = maskGcloudText({ project, text: `${answer.stderr}${answer.stdout}`.trim() }); return said === '' ? '' : lead + said; };
/// ```
fn quoted_words(
    answer: &GcloudAnswer,
    project: Option<&str>,
    lead: &str,
) -> String {
    // What: both streams joined as today's message quotes them.
    // Why:  the project id and provider identifiers are masked before quoting.
    let combined: String = format!("{}{}", answer.stderr, answer.stdout);
    let trimmed: String = trim_javascript(combined.as_str()).to_owned();
    let said: String = mask_gcloud_text(project, trimmed.as_str());
    if said.is_empty() {
        return String::new();
    }
    return format!("{lead}{said}");
}

/// Whether text that did not parse begins as a JSON list or object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const beginsAsJson = (text: string) => { const t = text.trimStart(); return t.startsWith('[') || t.startsWith('{'); };
/// ```
fn begins_as_json(text: &str) -> bool {
    let trimmed: &str = text.trim_start();
    return trimmed.starts_with('[') || trimmed.starts_with('{');
}

/// Parse the JSON one command answer printed,
/// or word why it could not be read.
/// What:
///     `pub(crate) fn parse_gcloud_json(answer, project, what) -> Result<Value, GcloudReadError>`
///     checks the unanswered,
/// deadline and status fields first,
///     then parses the standard output,
///     keeping today's cut-off or damaged classification.
///     Its sibling is today's `parseGcloudJson`.
/// Why:
///     Retry decisions and failure sentences both read this result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseGcloudJson({ answer, project, what }): unknown { ... }
/// ```
pub(crate) fn parse_gcloud_json(
    answer: &GcloudAnswer,
    project: Option<&str>,
    what: &str,
) -> Result<Value, GcloudReadError> {
    if answer.api_unanswered {
        return Err(GcloudReadError {
            message: format!(
                "the gcloud command for {what} got no answer{}",
                quoted_words(answer, project, "; it said: ")
            ),
            not_whole: true,
        });
    }
    if answer.timed_out {
        let deadline_clause: String = match answer.deadline_ms {
            Some(milliseconds) => format!("; that deadline was {milliseconds}ms"),
            None => String::new(),
        };
        return Err(GcloudReadError {
            message: format!(
                "the gcloud command for {what} did not finish before its deadline and was ended{deadline_clause}{}",
                quoted_words(answer, project, "; it said: ")
            ),
            not_whole: true,
        });
    }
    if let Some(status) = answer.status
        && status != 0
    {
        return Err(GcloudReadError {
            message: format!(
                "the gcloud command for {what} exited {status}{}",
                quoted_words(answer, project, ": ")
            ),
            not_whole: false,
        });
    }
    return match serde_json::from_str::<Value>(answer.stdout.as_str()) {
        Ok(value) => Ok(value),
        Err(_) => {
            if begins_as_json(answer.stdout.as_str()) {
                Err(GcloudReadError {
                    message: format!(
                        "the gcloud command for {what} printed JSON that is cut off or damaged{}",
                        quoted_words(answer, project, "; it said: ")
                    ),
                    not_whole: true,
                })
            } else {
                Err(GcloudReadError {
                    message: format!(
                        "the gcloud command for {what} printed no JSON{}",
                        quoted_words(answer, project, "; it said: ")
                    ),
                    not_whole: false,
                })
            }
        }
    };
}

/// Ask one call until it answers or the bounded wait passes.
/// What:
///     `pub(crate) fn ask_until_answers(what, ask)` calls `ask` repeatedly while its failure is one
///     asking again may mend,
///     pausing with doubled pauses capped at today's limit,
///     and answers today's no-answer sentence when the wait passes.
///     Its sibling is today's `askGcloudUntilItAnswers`.
/// Why:
///     A path that went unanswered says nothing about the machine,
/// and a refusal must not be asked again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askGcloudUntilItAnswers({ ask, what }) { ... }
/// ```
pub(crate) fn ask_until_answers<ValueRead, F>(
    what: &str,
    mut ask: F,
) -> Result<ValueRead, GcloudReadError>
where
    F: FnMut() -> Result<ValueRead, GcloudReadError>,
{
    // What: milliseconds the tries are given together.
    // Why:  the wait ends at this bound even when every try fails.
    let wait_ms: u64 = crate::gcloud_https_token::positive_milliseconds(
        GCLOUD_ANSWER_WAIT_ENV,
        GCLOUD_ANSWER_WAIT_MS,
    );
    // What: wall-clock milliseconds when this wait gives up.
    // Why:  a pause never runs past it.
    let deadline: i64 =
        crate::gcloud_sizes_folders::system_clock_ms() + i64::try_from(wait_ms).unwrap_or(i64::MAX);
    // What: pause between two tries, doubled after each one up to the cap.
    // Why:  early recovery is noticed sooner than spending the whole wait in one pause.
    let mut pause_ms: u64 = crate::gcloud_https_token::positive_milliseconds(
        GCLOUD_ANSWER_PAUSE_ENV,
        GCLOUD_ANSWER_PAUSE_MS,
    );
    // What: last failure that kept the call from answering.
    // Why:  the final sentence names it.
    let mut last_failure: String = String::new();
    let mut attempt: u64 = 0;
    loop {
        if attempt > 0 && crate::gcloud_sizes_folders::system_clock_ms() >= deadline {
            break;
        }
        match ask() {
            Ok(value) => return Ok(value),
            Err(error) => {
                if !error.not_whole {
                    return Err(error);
                }
                last_failure = error.message;
            }
        }
        // What: the current wall-clock moment.
        // Why:  the deadline and remaining wait are judged against it.
        let now: i64 = crate::gcloud_sizes_folders::system_clock_ms();
        if now >= deadline {
            break;
        }
        let remaining_ms: u64 = u64::try_from(deadline - now).unwrap_or(0);
        let delay_ms: u64 = pause_ms.min(remaining_ms);
        if delay_ms > 0 {
            thread::sleep(Duration::from_millis(delay_ms));
        }
        pause_ms = pause_ms.saturating_mul(2).min(GCLOUD_ANSWER_MAX_PAUSE_MS);
        attempt += 1;
    }
    return Err(GcloudReadError {
        message: format!(
            "this computer got no answer from gcloud for {what} within {wait_ms}ms (the last try failed with: {last_failure})"
        ),
        not_whole: false,
    });
}
