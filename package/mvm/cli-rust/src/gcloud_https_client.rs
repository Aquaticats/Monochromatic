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

/// Import the bounded HTTP transport that sends one GET request.
/// What:
///     `get` sends one request with a deadline and answers its status and body,
///     its timeout or its connection failure.
///     Its sibling `FetchOutcome` separates those three cases.
/// Why:
///     Each request carries the listing's own deadline over HTTP or HTTPS.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fetch(url, { headers, signal }).
/// ```
use crate::gcloud_http_transport::{
    FetchOutcome,
    get,
};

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

/// Import the read context and its token helpers.
/// What:
///     `GcloudReadContext` holds the API root and deadline,
///     `redact` masks tokens and `renewed_token` obtains a token after a 401.
///     Their sibling is today's token provider.
/// Why:
///     Every request shares one context and never prints a token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createGcloudAccessTokenProvider } from './gcloud-access-token.ts';
/// ```
use crate::gcloud_https_token::{
    GcloudReadContext,
    redact,
    renewed_token,
};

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

/// The answer for a request whose deadline passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function timedOutAnswer({ deadlineEnded, deadlineMs }): GcloudAnswer { ... }
/// ```
fn timed_out_answer(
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

/// Send one GET request with one token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sendRequest({ context, label, token, url }): Promise<Attempt> { ... }
/// ```
fn send_request(
    context: &GcloudReadContext,
    label: &str,
    url: &str,
    token: &str,
) -> Attempt {
    // What: milliseconds left before this read's deadline, at least one.
    // Why:  every request of the read shares the same deadline.
    let remaining: i64 = context.deadline_at_ms - crate::gcloud_sizes_folders::system_clock_ms();
    let timeout_ms: u64 = u64::try_from(remaining.max(1)).unwrap_or(u64::MAX);
    // What: the bearer authorization header value.
    // Why:  the request builder borrows it as one header value.
    let authorization: String = format!("Bearer {token}");
    // What: the two headers today's request sends.
    // Why:  Compute Engine answers JSON and expects the bearer token.
    let headers: [(&str, &str); 2] = [
        ("Accept", "application/json"),
        ("Authorization", authorization.as_str()),
    ];
    // What: the HTTP call's status and body, timeout, or failure.
    // Why:  statuses, timeouts and connection failures are told apart below.
    let (status, text) = match get(url, &headers, timeout_ms) {
        FetchOutcome::Timeout => {
            return Attempt::Outcome {
                outcome: HttpOutcome::Stop {
                    answer: timed_out_answer(context, true),
                },
            };
        }
        FetchOutcome::Failure {
            message,
        } => {
            // What: safe words of the connection failure.
            // Why:  a token in the error text is masked before it reaches a message.
            let safe: String = redact(context, message.as_str());
            return Attempt::Outcome {
                outcome: HttpOutcome::Stop {
                    answer: GcloudAnswer {
                        status: None,
                        stdout: String::new(),
                        stderr: format!(
                            "the request to the Google Cloud API got no answer: {safe}"
                        ),
                        timed_out: false,
                        deadline_ms: None,
                        api_unanswered: true,
                    },
                },
            };
        }
        FetchOutcome::Response {
            status,
            body,
        } => (status, body),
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
                    stderr: redact(
                        context,
                        format!("the Google Cloud API answered HTTP {status}").as_str(),
                    ),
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
                    stdout: redact(context, text.as_str()),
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
///     `pub(crate) fn request_url(context: &mut GcloudReadContext, label: &str, url: &str) -> HttpOutcome`
///     sends one request,
///     renews the token on 401 and tries once more,
///     and words a second 401 as today's refusal.
///     Its sibling is today's `requestUrl`.
/// Why:
///     Every listing page and zone request goes through this one authenticated call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function requestUrl({ context, label, url }): Promise<HttpOutcome> { ... }
/// ```
pub(crate) fn request_url(
    context: &mut GcloudReadContext,
    label: &str,
    url: &str,
) -> HttpOutcome {
    // What: the token the first attempt sends.
    // Why:  a missing token was already handed over in `read_context`.
    let first_token: String = match context.token.clone() {
        Some(token) => token,
        None => {
            return HttpOutcome::Refusal {
                stderr: String::from("no token"),
                status: 401,
            };
        }
    };
    let first: Attempt = send_request(context, label, url, first_token.as_str());
    // What: the renewed token after a 401, or the answer of a completed first attempt.
    // Why:  only a 401 asks gcloud for a new token.
    let renewed: String = match first {
        Attempt::Outcome {
            outcome,
        } => return outcome,
        Attempt::Unauthorized => {
            let Some(token) = renewed_token(context) else {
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
            context.token = Some(token.clone());
            token
        }
    };
    return match send_request(context, label, url, renewed.as_str()) {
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
