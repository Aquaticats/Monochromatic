//! What:
//!     Turns a Compute Engine refusal into the answer gcloud would have given.
//! Why:
//!     A refused request keeps today's words and masks the project and every token.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/gcloud-https-refusal.ts
//! ```

/// Import the JSON value type the refusal body parses into.
use serde_json::Value;

/// Import the command answer type the refusal produces.
use crate::gcloud::gcloud_answer::GcloudAnswer;

/// Import the read context whose tokens messages mask.
/// What:
///     `GcloudReadContext` carries the API root,
/// deadline and token redaction.
///     Its sibling is today's token provider.
/// Why:
///     Provider words are masked with every token the read used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadContext } from './gcloud-https-request-context.ts';
/// ```
use crate::gcloud::gcloud_https_token::GcloudReadContext;

/// Whether a refusal body names a rate-limit reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRateLimitRefusal(inBody: string): boolean { ... }
/// ```
pub(crate) fn is_rate_limit_refusal(in_body: &str) -> bool {
    let Ok(parsed) = serde_json::from_str::<Value>(in_body) else {
        return false;
    };
    let Some(errors) = parsed
        .get("error")
        .and_then(|error| {
            return error.get("errors");
        })
        .and_then(Value::as_array)
    else {
        return false;
    };
    for entry in errors {
        let Some(reason) = entry.get("reason").and_then(Value::as_str) else {
            continue;
        };
        if reason == "rateLimitExceeded" || reason == "userRateLimitExceeded" {
            return true;
        }
    }
    return false;
}

/// Extract safe provider words from a refusal body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function providerWords({ inBody, provider }): string { ... }
/// ```
fn provider_words(
    context: &GcloudReadContext,
    in_body: &str,
) -> String {
    // What: the safe lines collected from a parsed error body.
    // Why:  today's message joins a provider's message, status and reasons.
    let mut lines: Vec<String> = Vec::new();
    if let Ok(parsed) = serde_json::from_str::<Value>(in_body)
        && let Some(error) = parsed.get("error").and_then(Value::as_object)
    {
        if let Some(message) = error.get("message").and_then(Value::as_str)
            && !message.is_empty()
        {
            lines.push(message.to_owned());
        }
        let status_text: String = error
            .get("status")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if !status_text.is_empty() {
            lines.push(format!("status: {status_text}"));
        }
        if let Some(entries) = error.get("errors").and_then(Value::as_array) {
            for entry in entries {
                let Some(object) = entry.as_object() else {
                    continue;
                };
                let entry_reason: String = object
                    .get("reason")
                    .and_then(Value::as_str)
                    .or_else(|| {
                        return object.get("code").and_then(Value::as_str);
                    })
                    .unwrap_or("")
                    .to_owned();
                let entry_message: String = object
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                if !entry_reason.is_empty()
                    && !entry_message.is_empty()
                    && !lines.contains(&entry_message)
                {
                    lines.push(format!("{entry_reason}: {entry_message}"));
                } else if !entry_reason.is_empty()
                    && !lines.iter().any(|line| {
                        return line.contains(entry_reason.as_str());
                    })
                {
                    lines.push(entry_reason);
                }
            }
        }
        if status_text == "UNAUTHENTICATED" {
            lines.push(String::from("run `gcloud auth login` to sign in again"));
        }
    }
    if lines.is_empty() {
        lines.push(in_body.trim().to_owned());
    }
    // What: the safe lines joined with `; ` and redacted.
    // Why:  no token this read used may reach the message.
    let joined: String = lines
        .into_iter()
        .filter(|line| {
            return !line.is_empty();
        })
        .collect::<Vec<String>>()
        .join("; ");
    return context.redact(joined.as_str());
}

/// Build today's refusal sentence for a non-2xx answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalAnswer({ inBody, label, provider, status }): GcloudAnswer { ... }
/// ```
pub(crate) fn refusal_answer(
    context: &GcloudReadContext,
    label: &str,
    status: u16,
    in_body: &str,
) -> GcloudAnswer {
    let words: String = provider_words(context, in_body);
    let sign_in: &str = if status == 401 && !words.contains("gcloud auth login") {
        "; run `gcloud auth login` to sign in again"
    } else {
        ""
    };
    return GcloudAnswer {
        status: Some(1),
        stdout: String::new(),
        stderr: format!("ERROR: (gcloud.{label}) HTTP {status}: {words}{sign_in}"),
        timed_out: false,
        deadline_ms: None,
        api_unanswered: false,
    };
}
