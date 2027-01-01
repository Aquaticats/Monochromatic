//! What:
//!     Sends one signed Amazon request with today's retries,
//!     deadline,
//!     refusal reading and uncertainty rules.
//! Why:
//!     EC2 Query and Scheduler REST-JSON reads and changes share one retry loop,
//!     so the client keeps it apart from its endpoint and wrapper calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/aws-request.ts sendAwsRequest
//! ```

/// Import the failure wording and retry classification.
use crate::aws_requests::aws_http_failures::{
    AwsHttpFailure,
    deadline_error,
    is_retryable_answer,
    json_refusal_words,
    no_answer_error,
    refusal_failure,
};
/// Import the request context and shared constants.
use crate::aws_requests::aws_http_requests::{
    AwsHttpContext,
    JSON_CONTENT_TYPE,
    MAX_ATTEMPTS,
    QUERY_CONTENT_TYPE,
    RETRY_MAX_PAUSE_MS,
    request_datetime,
};
/// Import the signer and its sent headers.
use crate::aws_requests::aws_signature::{
    SigningInput,
    headers_to_send,
    sign_request,
};
/// Import the XML refusal reader.
use crate::aws_requests::aws_xml_reading::refusal_words;
/// Import the system clock.
use crate::gcloud_sizes_folders::system_clock_ms;
/// Import the sleep call between two attempts.
use std::thread;
/// Import the clock span type for attempt timeouts.
use std::time::Duration;

/// One protocol's failure body shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AwsAnswerProtocol = 'query' | 'rest-json';
/// ```
pub(crate) enum RequestProtocol {
    /// EC2's Query XML protocol.
    Query,
    /// Scheduler's REST-JSON protocol.
    RestJson,
}

/// One signed request's method,
/// service,
/// protocol and body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RequestSpec = { method: string; service: string; protocol: AwsAnswerProtocol; operation: string; region: string; pathSuffix: string; query: string; body: string; read: boolean; retryWrite: boolean; what: string };
/// ```
pub(crate) struct RequestSpec<'a> {
    /// Upper-case HTTP method.
    pub(crate) method: &'a str,
    /// Amazon service whose credential scope and host this request uses.
    pub(crate) service: &'a str,
    /// Protocol the refusal body and content type follow.
    pub(crate) protocol: RequestProtocol,
    /// Operation name in refusal sentences.
    pub(crate) operation: &'a str,
    /// Region of the request.
    pub(crate) region: &'a str,
    /// Path after the service and region on a local stand-in,
    /// and the whole path on Amazon's host.
    pub(crate) path_suffix: &'a str,
    /// Already encoded query string without its leading `?`.
    pub(crate) query: &'a str,
    /// Request body text.
    pub(crate) body: &'a str,
    /// Whether today's program treats this request as a read.
    pub(crate) read: bool,
    /// Whether a change may safely be sent again.
    pub(crate) retry_write: bool,
    /// The call as messages name it.
    pub(crate) what: &'a str,
}

/// Sends one request and builds its failure answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AwsRequestContext { async sendRequest(spec) { ... } }
/// ```
impl AwsHttpContext {
    /// Build one failure answer with today's fallback rule for reads and uncertain rule for changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const failure = (message, read) => ({ message, fallback: read, refusedCode: '', uncertain: !read });
    /// ```
    fn failure(
        message: String,
        read: bool,
    ) -> AwsHttpFailure {
        return AwsHttpFailure {
            message,
            fallback: read,
            refused_code: String::new(),
            uncertain: !read,
        };
    }

    /// The URL,
    /// host and path one service request answers at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const endpointOf = (service, region, suffix, query) => localRoot ? { url: `${root}/${service}/${region}${suffix}${query ? '?' + query : ''}`, host: authority, path: `/${service}/${region}${suffix}` } : { url: `https://${service}.${region}.amazonaws.com${suffix || '/'}${query ? '?' + query : ''}`, host: ..., path: suffix || '/' };
    /// ```
    fn endpoint_of(
        &self,
        service: &str,
        region: &str,
        path_suffix: &str,
        query: &str,
    ) -> (String, String, String) {
        if let Some((root, authority)) = self.local_root.as_ref() {
            let path: String = format!("/{service}/{region}{path_suffix}");
            let url: String = if query.is_empty() {
                format!("{root}{path}")
            } else {
                format!("{root}{path}?{query}")
            };
            return (url, authority.clone(), path);
        }
        let host: String = format!("{service}.{region}.amazonaws.com");
        let path: String = if path_suffix.is_empty() {
            String::from("/")
        } else {
            path_suffix.to_owned()
        };
        let url: String = if query.is_empty() {
            format!("https://{host}{path}")
        } else {
            format!("https://{host}{path}?{query}")
        };
        return (url, host, path);
    }

    /// The pause before another attempt,
    /// in milliseconds,
    /// capped at today's longest pause.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const pauseMs = (attempt) => Math.min(retryFirstMs * (2 ** (attempt - 1)), RETRY_MAX_PAUSE_MS);
    /// ```
    pub(crate) fn pause_ms(
        &self,
        attempt: u32,
    ) -> u64 {
        let shift: u32 = attempt.saturating_sub(1);
        let factor: u64 = 1u64.checked_shl(shift).unwrap_or(u64::MAX);
        return self
            .retry_first_ms
            .saturating_mul(factor)
            .min(RETRY_MAX_PAUSE_MS);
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
        let pause_ms: u64 = self.pause_ms(attempt);
        let now_ms: i64 = system_clock_ms();
        let pause_i64: i64 = i64::try_from(pause_ms).unwrap_or(i64::MAX);
        if now_ms.saturating_add(pause_i64) >= deadline_at {
            return Err(deadline_error(self.deadline_ms, what));
        }
        thread::sleep(Duration::from_millis(pause_ms));
        return Ok(());
    }

    /// Send one signed request,
    /// retrying a read or a safe change as today's program does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function sendRequest(spec): Promise<string> { ... }
    /// ```
    pub(crate) fn send_request(
        &self,
        spec: &RequestSpec<'_>,
    ) -> Result<String, AwsHttpFailure> {
        let deadline_i64: i64 = i64::try_from(self.deadline_ms).unwrap_or(i64::MAX);
        let deadline_at: i64 = system_clock_ms().saturating_add(deadline_i64);
        let most_attempts: u32 = if spec.read || spec.retry_write {
            MAX_ATTEMPTS
        } else {
            1
        };
        let mut attempt: u32 = 1;
        loop {
            if system_clock_ms() >= deadline_at {
                return Err(Self::failure(
                    deadline_error(self.deadline_ms, spec.what),
                    spec.read,
                ));
            }
            let datetime: String = request_datetime();
            let (url, host, path) =
                self.endpoint_of(spec.service, spec.region, spec.path_suffix, spec.query);
            let headers: Vec<(String, String)> = vec![
                (String::from("host"), host),
                (
                    String::from("x-amz-security-token"),
                    self.credentials.session_token.clone(),
                ),
            ];
            let signed = sign_request(&SigningInput {
                method: spec.method,
                path: path.as_str(),
                query: spec.query,
                headers: headers.as_slice(),
                body: spec.body,
                datetime: datetime.as_str(),
                region: spec.region,
                service: spec.service,
                access_key_id: self.credentials.access_key_id.as_str(),
                secret_access_key: self.credentials.secret_access_key.as_str(),
            });
            let remaining: i64 = deadline_at - system_clock_ms();
            let timeout_ms: u64 = u64::try_from(remaining.max(1)).unwrap_or(u64::MAX);
            let send_headers: Vec<(String, String)> =
                headers_to_send(signed.signed_headers.as_slice());
            let sent = match spec.method {
                "DELETE" | "GET" => {
                    let mut request = if spec.method == "GET" {
                        self.agent.get(url.as_str())
                    } else {
                        self.agent.delete(url.as_str())
                    };
                    for (name, value) in send_headers.iter() {
                        request = request.header(name.as_str(), value.as_str());
                    }
                    request = request.header("authorization", signed.authorization.as_str());
                    request
                        .config()
                        .timeout_global(Some(Duration::from_millis(timeout_ms)))
                        .build()
                        .call()
                }
                _ => {
                    let content_type: &str = match spec.protocol {
                        RequestProtocol::Query => QUERY_CONTENT_TYPE,
                        RequestProtocol::RestJson => JSON_CONTENT_TYPE,
                    };
                    let mut request = self
                        .agent
                        .post(url.as_str())
                        .header("content-type", content_type);
                    for (name, value) in send_headers.iter() {
                        request = request.header(name.as_str(), value.as_str());
                    }
                    request = request.header("authorization", signed.authorization.as_str());
                    request
                        .config()
                        .timeout_global(Some(Duration::from_millis(timeout_ms)))
                        .build()
                        .send(spec.body.as_bytes())
                }
            };
            let mut response = match sent {
                Ok(found) => found,
                Err(error) => {
                    if matches!(error, ureq::Error::Timeout(_)) {
                        return Err(Self::failure(
                            deadline_error(self.deadline_ms, spec.what),
                            spec.read,
                        ));
                    }
                    if attempt < most_attempts {
                        if let Err(message) =
                            self.pause_before_another(attempt, deadline_at, spec.what)
                        {
                            return Err(Self::failure(message, spec.read));
                        }
                        attempt += 1;
                        continue;
                    }
                    return Err(Self::failure(
                        no_answer_error(self.profile.as_str(), "fetch failed", spec.what),
                        spec.read,
                    ));
                }
            };
            let status: u16 = response.status().as_u16();
            let header_code: Option<String> = response
                .headers()
                .get("x-amzn-errortype")
                .and_then(|value| {
                    return value.to_str().ok();
                })
                .map(str::to_owned);
            let text: String = match response
                .body_mut()
                .with_config()
                .limit(u64::MAX)
                .read_to_string()
            {
                Ok(found) => found,
                Err(error) => {
                    if matches!(error, ureq::Error::Timeout(_)) {
                        return Err(Self::failure(
                            deadline_error(self.deadline_ms, spec.what),
                            spec.read,
                        ));
                    }
                    if attempt < most_attempts {
                        if let Err(message) =
                            self.pause_before_another(attempt, deadline_at, spec.what)
                        {
                            return Err(Self::failure(message, spec.read));
                        }
                        attempt += 1;
                        continue;
                    }
                    return Err(Self::failure(
                        no_answer_error(self.profile.as_str(), "fetch failed", spec.what),
                        spec.read,
                    ));
                }
            };
            if (200..=299).contains(&status) {
                return Ok(text);
            }
            let (code, message) = match spec.protocol {
                RequestProtocol::Query => refusal_words(text.as_str()),
                RequestProtocol::RestJson => {
                    json_refusal_words(text.as_str(), header_code.as_deref(), status)
                }
            };
            if attempt < most_attempts && is_retryable_answer(status, code.as_str()) {
                if let Err(pause_failure) =
                    self.pause_before_another(attempt, deadline_at, spec.what)
                {
                    return Err(Self::failure(pause_failure, spec.read));
                }
                attempt += 1;
                continue;
            }
            return Err(refusal_failure(
                self.profile.as_str(),
                spec.operation,
                code.as_str(),
                message.as_str(),
                status,
                spec.read,
                spec.what,
            ));
        }
    }
}
