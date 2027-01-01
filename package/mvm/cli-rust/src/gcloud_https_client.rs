//! What:
//!     Sends one authenticated Compute Engine HTTPS request and renews the token once on 401.
//! Why:
//!     A page,
//!     zone or machine-types request keeps today's refusal and deadline answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/gcloud-https-request-url.ts
//! ```

/// Import the JSON value type a successful answer parses into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which refuses an unknown shape.
/// Why:
///     Every page body is parsed before its fields are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import the time span the per-request deadline uses.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     Each request carries the listing's remaining time as its ureq timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: AbortSignal.timeout(ms).
/// ```
use std::time::Duration;

/// Import the request refusal helpers.
/// What:
///     `is_rate_limit_refusal` spots a rate-limit reason and `refusal_answer` words today's refusal.
///     Their sibling is the HTTP status check in this module.
/// Why:
///     Both a 403 rate-limit answer and a non-2xx refusal go through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isRateLimitRefusal, refusalAnswer } from './gcloud-https-refusal.ts';
/// ```
use crate::gcloud_https_refusal::{
    is_rate_limit_refusal,
    refusal_answer,
};

/// Import the read context whose token and redaction every request shares.
/// What:
///     `GcloudReadContext` holds the API root,
/// the ureq agent,
/// the deadline and the shared token.
///     Its sibling is today's `ReadContext`.
/// Why:
///     Every request shares one connection pool and sign-in and never prints a token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadContext } from './gcloud-https-request-context.ts';
/// ```
use crate::gcloud_https_token::GcloudReadContext;

/// What one Google Cloud command answer holds.
/// What:
///     `GcloudAnswer` holds the exit status when the call ended,
///     both streams,
///     whether the deadline ended it,
///     that deadline when known,
///     and whether the call got no answer at all.
///     Its sibling is today's `GcloudAnswer` type.
/// Why:
///     Parsers word a failure from these fields exactly as today's program does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GcloudAnswer = { status?: number; stdout: string; stderr: string; timedOut: boolean; deadlineMs?: number; apiUnanswered?: boolean };
/// ```
#[derive(Clone)]
pub(crate) struct GcloudAnswer {
    /// Exit status,
    /// or absent when no answer arrived.
    pub(crate) status: Option<i32>,
    /// Text printed on standard output.
    pub(crate) stdout: String,
    /// Text printed on standard error.
    pub(crate) stderr: String,
    /// Whether the deadline ended the request.
    pub(crate) timed_out: bool,
    /// The deadline in milliseconds when the deadline ended it.
    pub(crate) deadline_ms: Option<u64>,
    /// Whether the call got no answer from Google.
    pub(crate) api_unanswered: bool,
}

/// What one HTTP request answered.
/// What:
///     `Json` holds a parsed JSON value,
///     `Refusal` holds a non-2xx status and worded refusal,
///     and `Stop` ends the whole read with today's command answer.
///     Its sibling is today's `HttpOutcome` type.
/// Why:
///     Page reading,
/// zone failures and retries each need these three cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HttpOutcome = { kind: 'json'; value: unknown } | { kind: 'refusal'; status: number; stderr: string } | { kind: 'stop'; answer: GcloudAnswer };
/// ```
pub(crate) enum HttpOutcome {
    /// A parsed JSON answer.
    Json {
        /// Parsed JSON value of the answer.
        value: Value,
    },
    /// A refusal with its HTTP status and today's worded sentence.
    Refusal {
        /// HTTP status of the refusal.
        status: u16,
        /// Worded refusal sentence.
        stderr: String,
    },
    /// An answer that ends the whole read.
    Stop {
        /// The answer that ends the whole read.
        answer: GcloudAnswer,
    },
}

/// The HTTP method one Compute Engine request uses.
/// What:
///     `HttpMethod` names the read,
/// delete and operation wait methods this client sends.
///     Its siblings are the other methods of HTTP,
/// which mvm never sends to Compute Engine.
/// Why:
///     A write and an operation wait share the same sign-in,
/// deadline and refusal handling as a read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HttpMethod = 'GET' | 'DELETE' | 'POST';
/// ```
#[derive(Clone, Copy)]
pub(crate) enum HttpMethod {
    /// A read request.
    Get,
    /// A delete request.
    Delete,
    /// A write request whose body is empty,
    /// such as an operation wait.
    Post,
}

/// The answer for a request whose deadline passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timedOutAnswer({ deadlineEnded, deadlineMs }): GcloudAnswer { ... }
/// ```
pub(crate) fn timed_out_answer(
    context: &GcloudReadContext,
    deadline_ended: bool,
) -> GcloudAnswer {
    return GcloudAnswer {
        status: None,
        stdout: String::new(),
        stderr: String::new(),
        timed_out: true,
        deadline_ms: if deadline_ended {
            Some(context.deadline_ms)
        } else {
            None
        },
        api_unanswered: false,
    };
}

/// What one single HTTP attempt answered.
/// What:
///     `Attempt` is a parsed answer,
///     a refusal,
///     a stop answer,
///     or the 401 marker that asks for one token renewal.
///     Its sibling is the request function that wraps two attempts.
/// Why:
///     A 401 is answered once with a renewed token before it becomes a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Attempt = { kind: 'unauthorized' } | HttpOutcome;
/// ```
enum Attempt {
    /// The server answered 401 Unauthorized.
    Unauthorized,
    /// The server answered with one of the other outcomes.
    Outcome {
        /// The outcome of the attempt.
        outcome: HttpOutcome,
    },
}

/// Turn a ureq failure into today's timed-out or unanswered answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestFailure(context, error): GcloudAnswer { ... }
/// ```
fn request_failure(
    context: &GcloudReadContext,
    error: ureq::Error,
) -> GcloudAnswer {
    if matches!(error, ureq::Error::Timeout(_)) {
        return timed_out_answer(context, true);
    }
    // What: safe words of the connection failure.
    // Why:  a token in the error text is masked before it reaches a message.
    let safe: String = context.redact(error.to_string().as_str());
    return GcloudAnswer {
        status: None,
        stdout: String::new(),
        stderr: format!("the request to the Google Cloud API got no answer: {safe}"),
        timed_out: false,
        deadline_ms: None,
        api_unanswered: true,
    };
}

/// Add the headers and query a request sends with one token.
/// What:
///     `decorate_request` puts the JSON accept and bearer headers on a ureq request builder
///     and appends each query pair.
///     Its sibling is `with_timeout`,
/// which adds the deadline.
/// Why:
///     Reads,
/// deletes and operation waits share these same headers and query encoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decorate = (request, token, query) => request.header('Accept', 'application/json').header('Authorization', `Bearer ${token}`);
/// ```
fn decorate_request<Body>(
    mut request: ureq::RequestBuilder<Body>,
    query: &[(&str, &str)],
    token: &str,
) -> ureq::RequestBuilder<Body> {
    request = request
        .header("Accept", "application/json")
        .header("Authorization", format!("Bearer {token}"));
    for (key, value) in query {
        request = request.query(key, value);
    }
    return request;
}

/// Give one request the remaining deadline.
/// What:
///     `with_timeout` sets the request's global timeout to the milliseconds left.
///     Its sibling is today's per-request `AbortSignal`.
/// Why:
///     The agent has no fixed timeout because each call has its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withTimeout = (request, timeoutMs) => request.config().timeout_global(Some(timeoutMs)).build();
/// ```
fn with_timeout<Body>(
    request: ureq::RequestBuilder<Body>,
    timeout_ms: u64,
) -> ureq::RequestBuilder<Body> {
    return request
        .config()
        .timeout_global(Some(Duration::from_millis(timeout_ms)))
        .build();
}

/// Send one request with one token.
/// What:
///     `fn send_request(context, label, method, path, query, token)` sends the authenticated request through the shared agent
///     with the read's remaining time as timeout,
///     reads the whole body without ureq's ten-megabyte cap,
///     and turns the status and body into an attempt outcome.
///     Its sibling is today's `sendRequest`.
/// Why:
///     Every read,
/// delete and operation wait shares the agent and keeps today's refusal and timeout behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sendRequest({ context, label, method, token, url }): Promise<Attempt> { ... }
/// ```
fn send_request(
    context: &GcloudReadContext,
    label: &str,
    method: HttpMethod,
    path: &str,
    query: &[(&str, &str)],
    token: &str,
) -> Attempt {
    // What: milliseconds left before this read's deadline, at least one.
    // Why:  every request of the read shares the same deadline.
    let remaining: i64 = context.deadline_at_ms - crate::gcloud_sizes_folders::system_clock_ms();
    let timeout_ms: u64 = u64::try_from(remaining.max(1)).unwrap_or(u64::MAX);
    // What: the absolute URL of this request.
    // Why:  reads, deletes and waits differ only in the method and path handed here.
    let url: String = format!("{}{}", context.base_url, path);
    // What: the response of this method's request, or its transport failure.
    // Why:  each HTTP method has its own ureq builder type.
    let response_result = match method {
        HttpMethod::Get => with_timeout(
            decorate_request(context.agent.get(url.as_str()), query, token),
            timeout_ms,
        )
        .call(),
        HttpMethod::Delete => with_timeout(
            decorate_request(context.agent.delete(url.as_str()), query, token),
            timeout_ms,
        )
        .call(),
        HttpMethod::Post => with_timeout(
            decorate_request(context.agent.post(url.as_str()), query, token),
            timeout_ms,
        )
        .send_empty(),
    };
    // What: the request with this read's remaining time as its deadline.
    // Why:  the agent has no fixed timeout because each call has its own.
    let mut response = match response_result {
        Ok(response) => response,
        Err(error) => {
            return Attempt::Outcome {
                outcome: HttpOutcome::Stop {
                    answer: request_failure(context, error),
                },
            };
        }
    };
    // What: the HTTP status of the answer.
    // Why:  401 renews the token, 429 and 5xx ask again, other non-2xx refuse.
    let status: u16 = response.status().as_u16();
    // What: the whole answer body without the default ten-megabyte cap.
    // Why:  today's program reads whatever size the listing returns;
    // a large machine-types listing can pass ten megabytes.
    let text: String = match response
        .body_mut()
        .with_config()
        .limit(u64::MAX)
        .read_to_string()
    {
        Ok(text) => text,
        Err(error) => {
            return Attempt::Outcome {
                outcome: HttpOutcome::Stop {
                    answer: request_failure(context, error),
                },
            };
        }
    };
    if status == 401 {
        return Attempt::Unauthorized;
    }
    if status == 429
        || (status == 403 && is_rate_limit_refusal(text.as_str()))
        || (500..=599).contains(&status)
    {
        return Attempt::Outcome {
            outcome: HttpOutcome::Stop {
                answer: GcloudAnswer {
                    status: None,
                    stdout: String::new(),
                    stderr: context
                        .redact(format!("the Google Cloud API answered HTTP {status}").as_str()),
                    timed_out: false,
                    deadline_ms: None,
                    api_unanswered: true,
                },
            },
        };
    }
    if !(200..=299).contains(&status) {
        return Attempt::Outcome {
            outcome: HttpOutcome::Refusal {
                stderr: refusal_answer(context, label, status, text.as_str()).stderr,
                status,
            },
        };
    }
    if text.trim().is_empty() {
        return Attempt::Outcome {
            outcome: HttpOutcome::Json {
                value: Value::Null,
            },
        };
    }
    return match serde_json::from_str::<Value>(text.as_str()) {
        Ok(value) => Attempt::Outcome {
            outcome: HttpOutcome::Json {
                value,
            },
        },
        Err(_) => Attempt::Outcome {
            outcome: HttpOutcome::Stop {
                answer: GcloudAnswer {
                    status: Some(0),
                    stderr: String::new(),
                    stdout: context.redact(text.as_str()),
                    timed_out: false,
                    deadline_ms: None,
                    api_unanswered: false,
                },
            },
        },
    };
}

/// Ask one URL with the read's token,
/// renewing the token once after a 401.
/// What:
///     `pub(crate) fn request_url(context, label, path, query) -> HttpOutcome`
///     sends one GET request,
///     renews the token on 401 and tries once more,
///     and words a second 401 as today's refusal.
///     Its sibling is `request_with_method`,
/// which sends a write or an operation wait the same way.
/// Why:
///     Every listing page and zone request goes through this one authenticated call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function requestUrl({ context, label, url }): Promise<HttpOutcome> { ... }
/// ```
pub(crate) fn request_url(
    context: &GcloudReadContext,
    label: &str,
    path: &str,
    query: &[(&str, &str)],
) -> HttpOutcome {
    return request_with_method(context, label, HttpMethod::Get, path, query);
}

/// Ask one URL with the read's token and a chosen HTTP method,
/// renewing the token once after a 401.
/// What:
///     `pub(crate) fn request_with_method(context, label, method, path, query) -> HttpOutcome`
///     sends one authenticated request with the given method,
///     renews the token on 401 and tries once more,
///     and words a second 401 as today's refusal.
///     Its sibling is `request_url` for the read case.
/// Why:
///     A delete and an operation wait share the exact sign-in,
/// deadline and refusal behavior of a read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function requestWithMethod({ context, label, method, path, query }): Promise<HttpOutcome> { ... }
/// ```
pub(crate) fn request_with_method(
    context: &GcloudReadContext,
    label: &str,
    method: HttpMethod,
    path: &str,
    query: &[(&str, &str)],
) -> HttpOutcome {
    // What: the token the first attempt sends.
    // Why:  a missing token was already handed over in `read_context`.
    let Some(first_token) = context.current_token() else {
        return HttpOutcome::Refusal {
            stderr: String::from("no token"),
            status: 401,
        };
    };
    // What: the outcome of the first attempt.
    // Why:  only a 401 asks gcloud for another token.
    let first: Attempt = send_request(context, label, method, path, query, first_token.as_str());
    // What: the renewed token after a 401, or the answer of a completed first attempt.
    // Why:  only a 401 asks gcloud for a new token.
    let renewed: String = match first {
        Attempt::Outcome {
            outcome,
        } => return outcome,
        Attempt::Unauthorized => {
            let Some(token) = context.refresh_after_unauthorized(first_token.as_str()) else {
                return HttpOutcome::Stop {
                    answer: GcloudAnswer {
                        status: None,
                        stdout: String::new(),
                        stderr: String::from(
                            "gcloud auth print-access-token gave no usable access token",
                        ),
                        timed_out: false,
                        deadline_ms: None,
                        api_unanswered: false,
                    },
                };
            };
            token
        }
    };
    return match send_request(
        context,
        label,
        method,
        path,
        query,
        renewed.as_str(),
    ) {
        Attempt::Outcome {
            outcome,
        } => outcome,
        Attempt::Unauthorized => HttpOutcome::Refusal {
            stderr: refusal_answer(
                context,
                label,
                401,
                "{\"error\":{\"message\":\"invalid authentication credentials\",\"status\":\"UNAUTHENTICATED\"}}",
            )
            .stderr,
            status: 401,
        },
    };
}
