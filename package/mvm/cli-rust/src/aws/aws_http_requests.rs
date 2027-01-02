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

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// home,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     The local API address and retry override come from who asked's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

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

/// Import one request's method,
/// protocol and body shape.
use crate::aws::aws_http_request_shape::{
    RequestProtocol,
    RequestSpec,
};
/// Import the credential type the requests sign with.
use crate::aws::aws_requests::aws_credentials::AwsCredentials;
/// Import the failure shapes and wording.
use crate::aws::aws_requests::aws_http_failures::{
    AwsHttpFailure,
    AwsQueryFailure,
    configured_deadline_ms,
};
/// Import the system clock.
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;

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
pub(crate) const QUERY_CONTENT_TYPE: &str = "application/x-www-form-urlencoded; charset=utf-8";

/// The REST-JSON request's content type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const JSON_CONTENT_TYPE = 'application/json';
/// ```
pub(crate) const JSON_CONTENT_TYPE: &str = "application/json";

/// Attempts one read gets before its last refusal is the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_CALL_ATTEMPTS = 10;
/// ```
pub(crate) const MAX_ATTEMPTS: u32 = 10;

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
pub(crate) const RETRY_MAX_PAUSE_MS: u64 = 20_000;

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
    pub(crate) agent: Agent,
    /// Credentials every request signs with.
    pub(crate) credentials: AwsCredentials,
    /// Profile name errors name.
    pub(crate) profile: String,
    /// Milliseconds one call may take.
    pub(crate) deadline_ms: u64,
    /// First pause between two attempts.
    pub(crate) retry_first_ms: u64,
    /// Local root and its authority when a stand-in serves the reads.
    pub(crate) local_root: Option<(String, String)>,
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
fn configured_retry_first_ms(who: &WhoAsked) -> u64 {
    let raw: &str = who.environment_text(AWS_RETRY_MS_ENV).unwrap_or_default();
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
    who: &WhoAsked,
    credentials: AwsCredentials,
    profile: String,
) -> Option<AwsHttpContext> {
    let api_url: &str = who.environment_text(AWS_API_URL_ENV).unwrap_or_default();
    let local_root: Option<(String, String)> = if api_url.trim().is_empty() {
        None
    } else {
        Some(local_root_of(api_url)?)
    };
    return Some(AwsHttpContext {
        agent: http_agent(),
        credentials,
        profile,
        deadline_ms: configured_deadline_ms(who),
        retry_first_ms: configured_retry_first_ms(who),
        local_root,
    });
}

/// The current moment in Amazon's request format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const requestDatetime = () => new Date().toISOString().replace(/[:-]|\.\d{3}/g, '');
/// ```
pub(crate) fn request_datetime() -> String {
    let now_ms: i64 = system_clock_ms();
    let instant: Timestamp = match Timestamp::from_millisecond(now_ms) {
        Ok(found) => found,
        Err(_) => Timestamp::UNIX_EPOCH,
    };
    return instant.strftime(DATETIME_FORMAT).to_string();
}

/// Requests,
/// retries and endpoints of the Amazon clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AwsRequestContext { endpointOf(service, region, path, query) { ... } async sendRequest(spec) { ... } }
/// ```
impl AwsHttpContext {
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
        let spec: RequestSpec<'_> = RequestSpec {
            method: "POST",
            service: "ec2",
            protocol: RequestProtocol::Query,
            operation,
            region,
            path_suffix: "",
            query: "",
            body,
            read: true,
            retry_write: false,
            what,
        };
        return match self.send_request(&spec) {
            Ok(text) => Ok(text),
            Err(failure) => Err(AwsQueryFailure {
                message: failure.message,
                fallback: failure.fallback,
            }),
        };
    }

    /// Send one signed EC2 Query change and answer its accepted body.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function sendQueryWrite({ body, operation, region, what }): Promise<string> { ... }
    /// ```
    pub(crate) fn send_query_write(
        &self,
        region: &str,
        operation: &str,
        body: &str,
        what: &str,
    ) -> Result<String, AwsHttpFailure> {
        let spec: RequestSpec<'_> = RequestSpec {
            method: "POST",
            service: "ec2",
            protocol: RequestProtocol::Query,
            operation,
            region,
            path_suffix: "",
            query: "",
            body,
            read: false,
            retry_write: true,
            what,
        };
        return self.send_request(&spec);
    }

    /// Send one signed scheduler GET read and answer its body.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function sendRestJsonGet({ operation, path, query, region, what }): Promise<string> { ... }
    /// ```
    pub(crate) fn send_rest_json_get(
        &self,
        region: &str,
        operation: &str,
        path_suffix: &str,
        query: &str,
        what: &str,
    ) -> Result<String, AwsHttpFailure> {
        let spec: RequestSpec<'_> = RequestSpec {
            method: "GET",
            service: "scheduler",
            protocol: RequestProtocol::RestJson,
            operation,
            region,
            path_suffix,
            query,
            body: "",
            read: true,
            retry_write: false,
            what,
        };
        return self.send_request(&spec);
    }

    /// Send one signed scheduler DELETE change and answer its accepted body.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function sendRestJsonDelete({ operation, path, query, region, what }): Promise<string> { ... }
    /// ```
    pub(crate) fn send_rest_json_delete(
        &self,
        region: &str,
        operation: &str,
        path_suffix: &str,
        query: &str,
        what: &str,
    ) -> Result<String, AwsHttpFailure> {
        let spec: RequestSpec<'_> = RequestSpec {
            method: "DELETE",
            service: "scheduler",
            protocol: RequestProtocol::RestJson,
            operation,
            region,
            path_suffix,
            query,
            body: "",
            read: false,
            retry_write: true,
            what,
        };
        return self.send_request(&spec);
    }
}
