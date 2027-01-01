//! What:
//!     Shared Voyage refusal and retry-wait rules:
//!     reading a provider error message,
//!     recognizing a too-large refusal and computing the doubling waits.
//! Why:
//!     Both embedding and reranking requests use these same rules;
//!     they live in their own file so the transport stays under the line budget.

/// What:
///     The largest response body the tool will read,
///     in bytes.
/// Why:
///     A ceiling above one full embedding answer keeps a provider error from dumping unbounded text.
const MAX_ERROR_MESSAGE_CHARS: usize = 500;

/// Import the retry wait constant and duration type.
/// What:
///     `VOYAGE_FIRST_RETRY_WAIT` is the first wait and `Duration` is a span of time.
/// Why:
///     `retry_wait_after` doubles the named first wait.
use crate::voyage_api::VOYAGE_FIRST_RETRY_WAIT;
/// Import the JSON value reader for provider error bodies.
/// What:
///     `serde_json::Value` reads a generic JSON object when fields vary.
/// Why:
///     Provider error bodies vary by status and vendor.
use serde_json::Value;
/// Import the span type of retry waits.
/// What:
///     `Duration` is a length of time;
///     its sibling `Instant` is a point on the clock.
/// Why:
///     `retry_wait_after` multiplies the named first wait and returns this type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     Extracts a short message from a provider error body when one can be read.
/// Why:
///     A non-auth refusal such as HTTP 400 should tell the reader what Voyage objected to,
///     while 401 and 403 never reach this function because their bodies may repeat the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function providerMessage(body: string): string {
///   try {
///     const value = JSON.parse(body);
///     const text = value.detail ?? value.message ?? value.error;
///     if (typeof text === 'string') return text.slice(0, MAX_ERROR_MESSAGE_CHARS);
///   } catch {}
///   return body.trim().slice(0, MAX_ERROR_MESSAGE_CHARS);
/// }
/// ```
pub(crate) fn provider_message(body: &str) -> String {
    // `serde_json::from_str` tries to read the body as JSON, ignoring a plain-text error body.
    if let Ok(value) = serde_json::from_str::<Value>(body)
        && let Some(object) = value.as_object()
    {
        for field in ["detail", "message", "error"] {
            if let Some(text) = object.get(field).and_then(Value::as_str) {
                return text
                    .chars()
                    .take(MAX_ERROR_MESSAGE_CHARS)
                    .collect::<String>();
            }
        }
        if let Some(nested) = object.get("error").and_then(Value::as_object)
            && let Some(text) = nested.get("message").and_then(Value::as_str)
        {
            return text
                .chars()
                .take(MAX_ERROR_MESSAGE_CHARS)
                .collect::<String>();
        }
    }
    // `split_whitespace().collect::<Vec<&str>>().join(" ")` turns newlines into single spaces.
    let flattened: String = body.split_whitespace().collect::<Vec<&str>>().join(" ");
    return flattened.chars().take(MAX_ERROR_MESSAGE_CHARS).collect();
}

/// What:
///     Says whether an HTTP refusal means the batch was too large.
/// Why:
///     Only a too-large refusal is retried as two smaller halves;
///     every other refusal stops with its status and the action to take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTooLargeRefusal(status: number, body: string): boolean {
///   if (status === 413) return true;
///   if (status !== 400) return false;
///   const lower = body.toLowerCase();
///   const namesSize = ['max allowed', 'too large', 'too many', 'exceed', 'maximum', 'limit', 'context length'].some((w) => lower.includes(w));
///   const namesBatch = ['batch', 'token', 'text', 'input', 'size', 'context'].some((w) => lower.includes(w));
///   return namesSize && namesBatch;
/// }
/// ```
pub(crate) fn is_too_large_refusal(
    status: u16,
    body: &str,
) -> bool {
    // Status 413 is the HTTP "Content Too Large" answer.
    if status == 413 {
        return true;
    }
    // Only HTTP 400 carries Voyage's batch-size and token-limit explanations.
    if status != 400 {
        return false;
    }
    // `to_lowercase` makes the word checks independent of the provider's capitalization.
    let lower: String = body.to_lowercase();
    let names_size: bool = [
        "max allowed",
        "too large",
        "too many",
        "exceed",
        "maximum",
        "limit",
        "context length",
    ]
    .iter()
    .any(|word| return lower.contains(word));
    let names_batch: bool = ["batch", "token", "text", "input", "size", "context"]
        .iter()
        .any(|word| return lower.contains(word));
    return names_size && names_batch;
}

/// What:
///     The longest wait between two tries while Voyage answers 429 without naming a wait.
/// Why:
///     Voyage counts tokens and requests per minute
///     (<https://docs.voyageai.com/docs/rate-limits>,
///     read on 2026-12-26),
///     so four tries in each minute find the moment the limit clears without asking all the time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RATE_LIMIT_LONGEST_WAIT = 15_000; // milliseconds
/// ```
pub(crate) const RATE_LIMIT_LONGEST_WAIT: Duration = Duration::from_secs(15);

/// What:
///     How long one request waits in all while Voyage answers 429.
/// Why:
///     A limit counted per minute clears within one minute,
///     and five of them leave room for the other requests of the same run.
///     The first version gave up after three seconds,
///     which ended a run over the whole repository on 2026-12-26.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RATE_LIMIT_PATIENCE = 300_000; // milliseconds
/// ```
pub(crate) const RATE_LIMIT_PATIENCE: Duration = Duration::from_secs(300);

/// What:
///     The wait after a 429,
///     or `None` when the request has waited long enough in all.
/// Why:
///     A rate limit needs only time,
///     so a run slows down for it and does not end.
///     A wait that Voyage asks for is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitAfterRateLimit(refusals: number, askedWait: number | undefined, waitedSoFar: number): number | undefined
/// ```
pub(crate) fn wait_after_rate_limit(
    refusals: usize,
    asked_wait: Option<Duration>,
    waited_so_far: Duration,
) -> Option<Duration> {
    let wait: Duration = match asked_wait {
        // `max` keeps a wait of zero seconds from asking again without any pause.
        Some(asked) => asked.max(VOYAGE_FIRST_RETRY_WAIT),
        None => {
            let mut doubled: Duration = VOYAGE_FIRST_RETRY_WAIT;
            for _ in 0..refusals {
                // Stopping at the longest wait keeps the number from growing without end.
                if doubled >= RATE_LIMIT_LONGEST_WAIT {
                    break;
                }
                doubled *= 2;
            }
            doubled.min(RATE_LIMIT_LONGEST_WAIT)
        }
    };
    if waited_so_far + wait > RATE_LIMIT_PATIENCE {
        return None;
    }
    return Some(wait);
}

/// What:
///     The wait before retry number `retries_done` after a 5xx or lost connection.
/// Why:
///     The waits double on each retry so a busy provider gets more room,
///     and one named function keeps the growth rule in one place for the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retryWaitAfter(retriesDone: number): Duration {
///   return VOYAGE_FIRST_RETRY_WAIT * (2 ** retriesDone);
/// }
/// ```
pub(crate) fn retry_wait_after(retries_done: usize) -> Duration {
    // `1u32 << retries_done` doubles on each retry; the attempt bound keeps the shift small.
    let factor: u32 = 1u32 << u32::try_from(retries_done).unwrap_or(u32::MAX);
    return VOYAGE_FIRST_RETRY_WAIT * factor;
}
