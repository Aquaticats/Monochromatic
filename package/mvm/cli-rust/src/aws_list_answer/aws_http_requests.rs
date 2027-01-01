//! What:
//!     Sends signed Amazon EC2 Query requests over HTTPS with today's deadline,
//!     retries and refusal mapping.
//! Why:
//!     The listing asks Amazon without starting the AWS CLI or Node,
//!     repeating a read that got no answer or a retryable refusal up to today's bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/aws-request.ts
//! ```

/// Import the ureq client and redirect rule.
/// What:
///     `Agent` keeps the connection pool and `RedirectAuthHeaders::SameHost` keeps Authorization on same-host redirects.
///     Their sibling `RequestBuilder` builds one request.
/// Why:
///     Every page and region request shares one TLS connection pool and today's redirect behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fetch.
/// ```
use ureq::{
    Agent,
    config::RedirectAuthHeaders,
};

/// Import the environment reader.
/// What:
///     `std::env::var` reads one UTF-8 variable.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     The local API address and retry override come from today's variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the span type the deadline and retry pause use.
/// What:
///     `Duration` is a span and `Duration::from_millis` names one in milliseconds.
///     Its sibling `Instant` is a moment on the monotonic clock.
/// Why:
///     Each attempt gets its remaining time as its timeout and each retry pause sleeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout.
/// ```
use std::time::Duration;

/// Import the sleep function each retry pause calls.
/// What:
///     `thread::sleep` stops the calling thread for one span.
///     Its sibling `thread::spawn` runs a worker thread.
/// Why:
///     A retry waits before asking Amazon again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: await new Promise(resolve => setTimeout(resolve, ms)).
/// ```
use std::thread;

/// Import the timestamp formatter for the request moment.
/// What:
///     `Timestamp` parses and formats one instant and `strftime` lays it out by a pattern.
///     Its sibling `Date.now()` gives raw milliseconds.
/// Why:
///     SigV4 needs the current moment in `YYYYMMDDTHHMMSSZ` form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Date().toISOString().replace(/[:-]|\.\d{3}/g, '').
/// ```
use jiff::Timestamp;

/// Import the credential type the requests sign with.
use crate::aws_list_answer::aws_credentials::AwsCredentials;
/// Import the failure shapes and wording.
use crate::aws_list_answer::aws_http_failures::{
    AwsQueryFailure,
    configured_deadline_ms,
    deadline_error,
    is_retryable_answer,
    no_answer_error,
    refusal_error,
};
/// Import the signer and its sent headers.
use crate::aws_list_answer::aws_signature::{
    SigningInput,
    headers_to_send,
    sign_request,
};
/// Import the XML refusal reader.
use crate::aws_list_answer::aws_xml_reading::refusal_words;
/// Import the system clock.
use crate::gcloud_sizes_folders::system_clock_ms;

/// Environment variable naming a local stand-in address for Amazon's API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_API_URL_ENV = 'MVM_AWS_API_URL';
/// ```
const AWS_API_URL_ENV: &str = "MVM_AWS_API_URL";

/// Environment variable overriding the first retry pause in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_RETRY_MS_ENV = 'MVM_AWS_RETRY_MS';
/// ```
const AWS_RETRY_MS_ENV: &str = "MVM_AWS_RETRY_MS";

/// The request's content type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUERY_CONTENT_TYPE = 'application/x-www-form-urlencoded; charset=utf-8';
/// ```
const QUERY_CONTENT_TYPE: &str = "application/x-www-form-urlencoded; charset=utf-8";

/// Attempts one read gets before its last refusal is the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_CALL_ATTEMPTS = 10;
/// ```
const MAX_ATTEMPTS: u32 = 10;

/// First retry pause when the environment names none,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETRY_FIRST_PAUSE_MS = 1_000;
/// ```
const DEFAULT_RETRY_FIRST_MS: u64 = 1_000;

/// Longest pause between two attempts,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RETRY_MAX_PAUSE_MS = 20_000;
/// ```
const RETRY_MAX_PAUSE_MS: u64 = 20_000;

/// The request moment's format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATETIME_FORMAT = "%Y%m%dT%H%M%SZ";
/// ```
const DATETIME_FORMAT: &str = "%Y%m%dT%H%M%SZ";

/// One listing's shared Amazon request setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AwsRequestContext = { agent: Agent; credentials: AwsCredentials; profile: string; deadlineMs: number; retryFirstMs: number; localRoot?: [string, string] };
/// ```
#[derive(Clone)]
pub(crate) struct AwsHttpContext {
    /// The connection pool every request shares.
    agent: Agent,
    /// Credentials every request signs with.
    credentials: AwsCredentials,
    /// Profile name errors name.
    profile: String,
    /// Milliseconds one call may take.
    deadline_ms: u64,
    /// First pause between two attempts.
    retry_first_ms: u64,
    /// Local root and its authority when a stand-in serves the reads.
    local_root: Option<(String, String)>,
}

/// Check that a trimmed local root names loopback HTTP with a port and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function localRootOf(value: string): [string, string] | undefined { ... }
/// ```
fn local_root_of(value: &str) -> Option<(String, String)> {
    let trimmed: &str = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    let without_slash: &str = match trimmed.strip_suffix('/') {
        Some(found) => found,
        None => trimmed,
    };
    let rest = without_slash.strip_prefix("http://")?;
    if rest.is_empty()
        || rest.contains('/')
        || rest.contains('?')
        || rest.contains('#')
        || rest.contains('@')
    {
        return None;
    }
    let (host, port_text) = rest.split_once(':')?;
    if host != "127.0.0.1" && host != "localhost" {
        return None;
    }
    if port_text.is_empty()
        || !port_text.chars().all(|character| {
            return character.is_ascii_digit();
        })
    {
        return None;
    }
    let Ok(port) = port_text.parse::<u16>() else {
        return None;
    };
    if port == 0 {
        return None;
    }
    return Some((without_slash.to_owned(), rest.to_owned()));
}

/// Read the first retry pause from the environment or today's default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function awsRetryPauseMs(attempt: number): number { ... }
/// ```
fn configured_retry_first_ms() -> u64 {
    let raw: String = env::var(AWS_RETRY_MS_ENV).unwrap_or_default();
    let trimmed: &str = raw.trim();
    if !trimmed.is_empty()
        && let Ok(value) = trimmed.parse::<u64>()
    {
        return value;
    }
    return DEFAULT_RETRY_FIRST_MS;
}

/// Build the one HTTP agent every request shares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const httpAgent = () => new Agent({ proxy: undefined, redirectAuth: 'same-host' });
/// ```
fn http_agent() -> Agent {
    return Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .redirect_auth_headers(RedirectAuthHeaders::SameHost)
        .build()
        .into();
}

/// Build one listing's request context,
/// or nothing when the local address is not today's loopback root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function httpContext(credentials, profile): AwsHttpContext | undefined { ... }
/// ```
pub(crate) fn build_context(
    credentials: AwsCredentials,
    profile: String,
) -> Option<AwsHttpContext> {
    let api_url: String = env::var(AWS_API_URL_ENV).unwrap_or_default();
    let local_root: Option<(String, String)> = if api_url.trim().is_empty() {
        None
    } else {
        Some(local_root_of(api_url.as_str())?)
    };
    return Some(AwsHttpContext {
        agent: http_agent(),
        credentials,
        profile,
        deadline_ms: configured_deadline_ms(),
        retry_first_ms: configured_retry_first_ms(),
        local_root,
    });
}

/// The current moment in Amazon's request format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const requestDatetime = () => new Date().toISOString().replace(/[:-]|\.\d{3}/g, '');
/// ```
fn request_datetime() -> String {
    let now_ms: i64 = system_clock_ms();
    let instant: Timestamp = match Timestamp::from_millisecond(now_ms) {
        Ok(found) => found,
        Err(_) => Timestamp::UNIX_EPOCH,
    };
    return instant.strftime(DATETIME_FORMAT).to_string();
}

/// Requests,
/// retries and endpoints of one listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AwsRequestContext { endpointOf(region) { ... } async sendQuery(...) { ... } }
/// ```
impl AwsHttpContext {
    /// The URL,
    /// host and path one region's EC2 endpoint answers at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const endpointOf = (context, region) => context.localRoot ? { url: `${root}/ec2/${region}`, host: authority, path: `/ec2/${region}` } : { url: `https://ec2.${region}.amazonaws.com/`, host: `ec2.${region}.amazonaws.com`, path: '/' };
    /// ```
    fn endpoint_of(
        &self,
        region: &str,
    ) -> (String, String, String) {
        if let Some((root, authority)) = self.local_root.as_ref() {
            let path: String = format!("/ec2/{region}");
            return (format!("{root}{path}"), authority.clone(), path);
        }
        let host: String = format!("ec2.{region}.amazonaws.com");
        return (format!("https://{host}/"), host, String::from("/"));
    }

    /// Wait before asking another attempt,
    /// or fail when the deadline would pass.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function pauseBeforeAnother({ attempt, deadlineAt, what }) { ... }
    /// ```
    fn pause_before_another(
        &self,
        attempt: u32,
        deadline_at: i64,
        what: &str,
    ) -> Result<(), String> {
        let shift: u32 = attempt.saturating_sub(1);
        let factor: u64 = 1u64.checked_shl(shift).unwrap_or(u64::MAX);
        let pause_ms: u64 = self
            .retry_first_ms
            .saturating_mul(factor)
            .min(RETRY_MAX_PAUSE_MS);
        let now_ms: i64 = system_clock_ms();
        let pause_i64: i64 = i64::try_from(pause_ms).unwrap_or(i64::MAX);
        if now_ms.saturating_add(pause_i64) >= deadline_at {
            return Err(deadline_error(self.deadline_ms, what));
        }
        thread::sleep(Duration::from_millis(pause_ms));
        return Ok(());
    }

    /// Send one signed EC2 Query read and answer its 2xx body.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function sendQuery({ body, operation, region, what }): Promise<string> { ... }
    /// ```
    pub(crate) fn send_query(
        &self,
        region: &str,
        operation: &str,
        body: &str,
        what: &str,
    ) -> Result<String, AwsQueryFailure> {
        let deadline_i64: i64 = i64::try_from(self.deadline_ms).unwrap_or(i64::MAX);
        let deadline_at: i64 = system_clock_ms().saturating_add(deadline_i64);
        let mut attempt: u32 = 1;
        loop {
            if system_clock_ms() >= deadline_at {
                return Err(AwsQueryFailure {
                    message: deadline_error(self.deadline_ms, what),
                    fallback: true,
                });
            }
            let datetime: String = request_datetime();
            let (url, host, path) = self.endpoint_of(region);
            let headers: Vec<(String, String)> = vec![
                (String::from("host"), host),
                (
                    String::from("x-amz-security-token"),
                    self.credentials.session_token.clone(),
                ),
            ];
            let signed = sign_request(&SigningInput {
                method: "POST",
                path: path.as_str(),
                query: "",
                headers: headers.as_slice(),
                body,
                datetime: datetime.as_str(),
                region,
                service: "ec2",
                access_key_id: self.credentials.access_key_id.as_str(),
                secret_access_key: self.credentials.secret_access_key.as_str(),
            });
            let remaining: i64 = deadline_at - system_clock_ms();
            let timeout_ms: u64 = u64::try_from(remaining.max(1)).unwrap_or(u64::MAX);
            let mut request = self
                .agent
                .post(url.as_str())
                .header("content-type", QUERY_CONTENT_TYPE);
            for (name, value) in headers_to_send(signed.signed_headers.as_slice()) {
                request = request.header(name.as_str(), value.as_str());
            }
            request = request.header("authorization", signed.authorization.as_str());
            let built = request
                .config()
                .timeout_global(Some(Duration::from_millis(timeout_ms)))
                .build();
            let mut response = match built.send(body.as_bytes()) {
                Ok(found) => found,
                Err(error) => {
                    if matches!(error, ureq::Error::Timeout(_)) {
                        return Err(AwsQueryFailure {
                            message: deadline_error(self.deadline_ms, what),
                            fallback: true,
                        });
                    }
                    if attempt < MAX_ATTEMPTS {
                        if let Err(message) = self.pause_before_another(attempt, deadline_at, what)
                        {
                            return Err(AwsQueryFailure {
                                message,
                                fallback: true,
                            });
                        }
                        attempt += 1;
                        continue;
                    }
                    return Err(AwsQueryFailure {
                        message: no_answer_error(self.profile.as_str(), "fetch failed", what),
                        fallback: true,
                    });
                }
            };
            let status: u16 = response.status().as_u16();
            let text: String = match response
                .body_mut()
                .with_config()
                .limit(u64::MAX)
                .read_to_string()
            {
                Ok(found) => found,
                Err(error) => {
                    if matches!(error, ureq::Error::Timeout(_)) {
                        return Err(AwsQueryFailure {
                            message: deadline_error(self.deadline_ms, what),
                            fallback: true,
                        });
                    }
                    if attempt < MAX_ATTEMPTS {
                        if let Err(message) = self.pause_before_another(attempt, deadline_at, what)
                        {
                            return Err(AwsQueryFailure {
                                message,
                                fallback: true,
                            });
                        }
                        attempt += 1;
                        continue;
                    }
                    return Err(AwsQueryFailure {
                        message: no_answer_error(self.profile.as_str(), "fetch failed", what),
                        fallback: true,
                    });
                }
            };
            if (200..=299).contains(&status) {
                return Ok(text);
            }
            let (code, message) = refusal_words(text.as_str());
            if attempt < MAX_ATTEMPTS && is_retryable_answer(status, code.as_str()) {
                if let Err(pause_failure) = self.pause_before_another(attempt, deadline_at, what) {
                    return Err(AwsQueryFailure {
                        message: pause_failure,
                        fallback: true,
                    });
                }
                attempt += 1;
                continue;
            }
            return Err(refusal_error(
                self.profile.as_str(),
                operation,
                code.as_str(),
                message.as_str(),
                what,
            ));
        }
    }
}
