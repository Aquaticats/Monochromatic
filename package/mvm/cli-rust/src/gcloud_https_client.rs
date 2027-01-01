//! What:
//!     Sends the authenticated HTTPS reads of the Google Cloud listing,
//!     obtains the bearer token,
//!     and turns HTTP answers into today's refusals and unanswered answers.
//! Why:
//!     The listing asks Compute Engine over HTTPS without starting Node,
//!     and a refused or unanswered request keeps today's words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/gcloud-access-token.ts, gcloud-https-request-url.ts and gcloud-https-refusal.ts
//! ```

/// Import the environment readers for the API address and stand-in token variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the JSON value type a successful answer parses into.
use serde_json::Value;

/// Import the JavaScript whitespace trim the token check uses.
use monochromatic_javascript_text::trim_javascript;

/// Import the time span type the request timeout and token deadline use.
use std::time::Duration;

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

/// Import the environment variable naming a local test API address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_COMPUTE_API_URL_ENV = 'MVM_GCLOUD_COMPUTE_API_URL';
/// ```
const GCLOUD_COMPUTE_API_URL_ENV: &str = "MVM_GCLOUD_COMPUTE_API_URL";

/// Root of the Compute Engine v1 REST API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMPUTE_API_URL = 'https://compute.googleapis.com/compute/v1';
/// ```
const COMPUTE_API_URL: &str = "https://compute.googleapis.com/compute/v1";

/// Made-up token sent only to a local test server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_LOCAL_TEST_TOKEN = 'made-up-token-for-the-local-test-server';
/// ```
const GCLOUD_LOCAL_TEST_TOKEN: &str = "made-up-token-for-the-local-test-server";

/// Longest the token command may run,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
const LIST_TIMEOUT_MS: u64 = 60_000;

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
    Json(Value),
    /// A refusal with its HTTP status and today's worded sentence.
    Refusal {
        /// HTTP status of the refusal.
        status: u16,
        /// Worded refusal sentence.
        stderr: String,
    },
    /// An answer that ends the whole read.
    Stop(GcloudAnswer),
}

/// The HTTPS read setup shared by every request of one listing.
/// What:
///     `GcloudReadContext` holds the API root,
///     the deadline and its wall-clock end,
///     whether the API is a local test server,
///     and the tokens this read has used so none reaches a message.
///     Its sibling is today's `ReadContext` with its token provider.
/// Why:
///     Every page,
/// zone and machine-types request of one listing shares one deadline and token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadContext = { baseUrl: string; deadlineAt?: number; deadlineMs?: number; provider: GcloudAccessTokenProvider };
/// ```
pub(crate) struct GcloudReadContext {
    /// Root of every request URL,
    /// without a trailing slash.
    pub(crate) base_url: String,
    /// Milliseconds the whole read may take.
    deadline_ms: u64,
    /// Wall-clock milliseconds when the read's deadline passes.
    deadline_at_ms: i64,
    /// Whether requests go to a local test server.
    local: bool,
    /// Token sent with each request,
    /// absent until one is obtained.
    token: Option<String>,
    /// Every token this read has used.
    tokens: Vec<String>,
}

impl GcloudReadContext {
    /// Build another context for the same API and token with its own deadline.
    /// What:
    ///     `fn for_deadline(&self, deadline_ms: u64) -> GcloudReadContext` copies the API root,
    ///     local-server mark and token history,
    ///     and starts a fresh deadline now.
    ///     Its sibling is `read_context`,
    /// which also obtains the token.
    /// Why:
    ///     Each listing call has its own deadline while one sign-in serves every call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const forDeadline = (context, deadlineMs) => ({ ...context, deadlineAt: Date.now() + deadlineMs, deadlineMs });
    /// ```
    pub(crate) fn for_deadline(
        &self,
        deadline_ms: u64,
    ) -> GcloudReadContext {
        return GcloudReadContext {
            base_url: self.base_url.clone(),
            deadline_ms,
            deadline_at_ms: crate::gcloud_sizes_folders::system_clock_ms()
                + i64::try_from(deadline_ms).unwrap_or(i64::MAX),
            local: self.local,
            token: self.token.clone(),
            tokens: self.tokens.clone(),
        };
    }
}

/// Read a positive integer variable,
/// or the given default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function positiveVariable(name: string, fallback: number): number { ... }
/// ```
pub(crate) fn positive_milliseconds(
    variable: &str,
    fallback: u64,
) -> u64 {
    let raw: String = env::var(variable).unwrap_or_default();
    let parsed: Result<u64, _> = raw.trim().parse::<u64>();
    return match parsed {
        Ok(value) if value > 0 => value,
        _ => fallback,
    };
}

/// Check whether an address names a local test server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLocalComputeApiUrl(value: string): boolean { ... }
/// ```
fn is_local_compute_api_url(value: &str) -> bool {
    let Some(rest) = value.strip_prefix("http://") else {
        return false;
    };
    if value.contains('?') || value.contains('@') {
        return false;
    }
    // What: the authority before the first slash, and the path after it.
    // Why:  only the host and explicit port decide whether the address is local.
    let (authority, _path) = match rest.find('/') {
        Some(index) => (&rest[..index], &rest[index..]),
        None => (rest, ""),
    };
    let (host, port_text) = match authority.find(':') {
        Some(index) => (&authority[..index], &authority[index + 1..]),
        None => return false,
    };
    if host != "127.0.0.1" && host != "localhost" {
        return false;
    }
    let Ok(port) = port_text.parse::<u16>() else {
        return false;
    };
    return port > 0;
}

/// Build the read context of one listing,
/// or ask for a hand-over when the address or token cannot be read.
/// What:
///     `pub(crate) fn read_context(deadline_ms: u64) -> Option<GcloudReadContext>` reads
///     `MVM_GCLOUD_COMPUTE_API_URL`,
///     uses a local test token for a valid local address,
///     and otherwise obtains a token from `gcloud auth print-access-token`.
///     Its sibling is today's `readGcloudOverHttps` context construction.
/// Why:
///     A malformed local address or a token this program cannot get is handed over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readContext(deadlineMs: number): ReadContext | undefined { ... }
/// ```
pub(crate) fn read_context(deadline_ms: u64) -> Option<GcloudReadContext> {
    // What: the trimmed local API address, empty when unset.
    // Why:  an empty address names Google's real API.
    let api_url: String = env::var(GCLOUD_COMPUTE_API_URL_ENV)
        .unwrap_or_default()
        .trim()
        .to_owned();
    // What: the read context with no token yet.
    // Why:  the token is filled below for either address.
    let mut context: GcloudReadContext = GcloudReadContext {
        base_url: String::new(),
        deadline_ms,
        deadline_at_ms: crate::gcloud_sizes_folders::system_clock_ms()
            + i64::try_from(deadline_ms).unwrap_or(i64::MAX),
        local: false,
        token: None,
        tokens: Vec::new(),
    };
    if !api_url.is_empty() {
        if !is_local_compute_api_url(api_url.as_str()) {
            return None;
        }
        context.base_url = api_url;
        context.local = true;
        context.token = Some(GCLOUD_LOCAL_TEST_TOKEN.to_owned());
        context.tokens.push(GCLOUD_LOCAL_TEST_TOKEN.to_owned());
        return Some(context);
    }
    let token: String = gcloud_print_access_token()?;
    context.base_url = String::from(COMPUTE_API_URL);
    context.tokens.push(token.clone());
    context.token = Some(token);
    return Some(context);
}

/// Read a token by running `gcloud auth print-access-token`.
/// What:
///     `fn gcloud_print_access_token() -> Option<String>` runs the command with
///     today's sixty-second deadline,
///     trims its standard output and checks it is one word.
///     Its sibling is today's `runGcloudPrintAccessToken`.
/// Why:
///     A failed or unusable token leaves today's program to fall back to gcloud.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runGcloudPrintAccessToken(): Promise<string> { ... }
/// ```
fn gcloud_print_access_token() -> Option<String> {
    // What: the command builder for `gcloud auth print-access-token`.
    // Why:  the account's sign-in is renewed through the same command today's program runs.
    let mut command: tokio::process::Command = tokio::process::Command::new("gcloud");
    command.args(["auth", "print-access-token"]);
    command.stdin(std::process::Stdio::null());
    // A command still running at its deadline is killed instead of left behind.
    command.kill_on_drop(true);
    // What: a one-thread runtime that waits for the command and its deadline.
    // Why:  the wait must be bounded the same way on every system.
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    // What: the command's result or the deadline.
    // Why:  only a complete answer inside the deadline may name a token.
    let ended = runtime.block_on(async {
        return tokio::time::timeout(Duration::from_millis(LIST_TIMEOUT_MS), command.output())
            .await;
    });
    // What: the finished output, or nothing for a failed start or deadline.
    // Why:  a token that did not arrive is handed over.
    let output = match ended {
        Ok(Ok(output)) => output,
        _ => return None,
    };
    if output.status.code() != Some(0) {
        return None;
    }
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    // What: the trimmed token text.
    // Why:  today's command trims the printed newline before checking the token.
    let printed: String = trim_javascript(stdout.as_str()).to_owned();
    if printed.is_empty() || printed.contains(' ') || printed.contains('\n') {
        return None;
    }
    return Some(printed);
}

/// Mask every token this read used in one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function redact(context, text) { for (const token of context.tokens) text = text.split(token).join('<masked>'); return text; }
/// ```
pub(crate) fn redact(
    context: &GcloudReadContext,
    text: &str,
) -> String {
    let mut redacted: String = text.to_owned();
    for token in context.tokens.as_slice() {
        if token.is_empty() {
            continue;
        }
        redacted = redacted.replace(token.as_str(), "<masked>");
    }
    return redacted;
}

/// Obtain a new token after a 401.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function renewToken(context): Promise<string | undefined> { return context.local ? GCLOUD_LOCAL_TEST_TOKEN : gcloudPrintAccessToken(); }
/// ```
fn renewed_token(context: &mut GcloudReadContext) -> Option<String> {
    if context.local {
        return Some(GCLOUD_LOCAL_TEST_TOKEN.to_owned());
    }
    let token: String = gcloud_print_access_token()?;
    context.tokens.push(token.clone());
    return Some(token);
}

/// Whether a refusal body names a rate-limit reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isRateLimitRefusal(inBody: string): boolean { ... }
/// ```
fn is_rate_limit_refusal(in_body: &str) -> bool {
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
    return redact(context, joined.as_str());
}

/// Build today's refusal sentence for a non-2xx answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalAnswer({ inBody, label, provider, status }): GcloudAnswer { ... }
/// ```
fn refusal_answer(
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
    Outcome(HttpOutcome),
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
            return Attempt::Outcome(HttpOutcome::Stop(timed_out_answer(context, true)));
        }
        FetchOutcome::Failure(message) => {
            // What: safe words of the connection failure.
            // Why:  a token in the error text is masked before it reaches a message.
            let safe: String = redact(context, message.as_str());
            return Attempt::Outcome(HttpOutcome::Stop(GcloudAnswer {
                status: None,
                stdout: String::new(),
                stderr: format!("the request to the Google Cloud API got no answer: {safe}"),
                timed_out: false,
                deadline_ms: None,
                api_unanswered: true,
            }));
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
        return Attempt::Outcome(HttpOutcome::Stop(GcloudAnswer {
            status: None,
            stdout: String::new(),
            stderr: redact(
                context,
                format!("the Google Cloud API answered HTTP {status}").as_str(),
            ),
            timed_out: false,
            deadline_ms: None,
            api_unanswered: true,
        }));
    }
    if !(200..=299).contains(&status) {
        return Attempt::Outcome(HttpOutcome::Refusal {
            stderr: refusal_answer(context, label, status, text.as_str()).stderr,
            status,
        });
    }
    if text.trim().is_empty() {
        return Attempt::Outcome(HttpOutcome::Json(Value::Null));
    }
    return match serde_json::from_str::<Value>(text.as_str()) {
        Ok(value) => Attempt::Outcome(HttpOutcome::Json(value)),
        Err(_) => Attempt::Outcome(HttpOutcome::Stop(GcloudAnswer {
            status: Some(0),
            stderr: String::new(),
            stdout: redact(context, text.as_str()),
            timed_out: false,
            deadline_ms: None,
            api_unanswered: false,
        })),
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
    let Attempt::Unauthorized = first else {
        return match first {
            Attempt::Outcome(outcome) => outcome,
            Attempt::Unauthorized => unreachable!(),
        };
    };
    // What: the renewed token, or today's refusal when gcloud gives none.
    // Why:  a renewal through gcloud that failed leaves today's program to answer it.
    let Some(renewed) = renewed_token(context) else {
        // What: the message for a failed renewal.
        // Why:  today's program falls back to gcloud with a warning line and runs it.
        //
        // In TS you'd write (pseudocode):
        // throw new GcloudTokenUnavailableError(...);
        return HttpOutcome::Stop(GcloudAnswer {
            status: None,
            stdout: String::new(),
            stderr: String::from("gcloud auth print-access-token gave no usable access token"),
            timed_out: false,
            deadline_ms: None,
            api_unanswered: false,
        });
    };
    context.token = Some(renewed.clone());
    let second: Attempt = send_request(context, label, url, renewed.as_str());
    return match second {
        Attempt::Outcome(outcome) => outcome,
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
