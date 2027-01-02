//! What:
//!     Words Amazon refusal and no-answer failures in today's sentences,
//!     masks identifiers,
//!     and decides whether a refusal asks for another attempt.
//! Why:
//!     The listing keeps today's failure lines and retry rule apart from the HTTP call itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/aws-request-errors.ts and failure.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
/// working folder,
/// home,
/// streams and ending request.
///     Its sibling is this process's own value,
/// which a server builds once for each caller.
/// Why:
///     The deadline override comes from who asked's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the masking and profile words used in failure sentences.
/// What:
///     `mask_aws_text` masks identifiers and `profile_words` writes a profile safely in a command.
///     Their sibling is the direct request's own message formatting.
/// Why:
///     No account number,
/// ARN or token may reach a failure line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskAwsText } from './masking.ts';
/// import { profileWords } from './failure.ts';
/// ```
use crate::aws::aws_requests::aws_text_masking::{
    mask_aws_text,
    profile_words,
};

/// Environment variable overriding one call's whole deadline in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_CALL_DEADLINE_ENV = 'MVM_AWS_CALL_DEADLINE_MS';
/// ```
const AWS_CALL_DEADLINE_ENV: &str = "MVM_AWS_CALL_DEADLINE_MS";

/// Environment variable overriding the wait for a machine to end,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_WAIT_DEADLINE_ENV = 'MVM_AWS_WAIT_DEADLINE_MS';
/// ```
const AWS_WAIT_DEADLINE_ENV: &str = "MVM_AWS_WAIT_DEADLINE_MS";

/// Milliseconds one call may take when the environment names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_CALL_DEADLINE_MS = 1_800_000;
/// ```
const DEFAULT_DEADLINE_MS: u64 = 1_800_000;

/// HTTP status asking for another try later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOO_MANY_REQUESTS_STATUS = 429;
/// ```
const TOO_MANY_REQUESTS_STATUS: u16 = 429;

/// First server-error status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_SERVER_ERROR_STATUS = 500;
/// ```
const FIRST_SERVER_ERROR_STATUS: u16 = 500;

/// Last server-error status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LAST_SERVER_ERROR_STATUS = 599;
/// ```
const LAST_SERVER_ERROR_STATUS: u16 = 599;

/// Status the AWS CLI uses for a client-error answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLI_REFUSAL_STATUS = 254;
/// ```
const CLI_REFUSAL_STATUS: u32 = 254;

/// Amazon's refusal codes that prove a request was turned away before acting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THROTTLING_CODES = new Set(['RequestLimitExceeded', 'SlowDown', 'Throttling', 'ThrottlingException', 'TooManyRequestsException']);
/// ```
const THROTTLING_CODES: [&str; 5] = [
    "RequestLimitExceeded",
    "SlowDown",
    "Throttling",
    "ThrottlingException",
    "TooManyRequestsException",
];

/// What AWS says when nobody is signed in at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOBODY_SIGNED_IN = ['Unable to locate credentials', 'Error loading SSO Token', 'Error loading login session token'];
/// ```
const NOBODY_SIGNED_IN: [&str; 3] = [
    "Unable to locate credentials",
    "Error loading SSO Token",
    "Error loading login session token",
];

/// What AWS says when a sign-in has ended or no longer stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGN_IN_ENDED = ['Token has expired and refresh failed', ...];
/// ```
const SIGN_IN_ENDED: [&str; 9] = [
    "Token has expired and refresh failed",
    "The SSO session associated with this profile has expired",
    "Your session has expired",
    "(RequestExpired)",
    "(ExpiredToken)",
    "(ExpiredTokenException)",
    "(AuthFailure)",
    "(InvalidClientTokenId)",
    "(UnrecognizedClientException)",
];

/// What a failed direct request carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AwsQueryFailure = { message: string; fallback: boolean };
/// ```
pub(crate) struct AwsQueryFailure {
    /// Today's failure message for the direct path.
    pub(crate) message: String,
    /// Whether today's `readAws` would run the `aws` command instead.
    pub(crate) fallback: bool,
}

/// What one direct request failure carries for both reads and changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AwsHttpFailure = { message: string; fallback: boolean; refusedCode: string; uncertain: boolean };
/// ```
pub(crate) struct AwsHttpFailure {
    /// Today's failure message.
    pub(crate) message: String,
    /// Whether today's `readAws` would run the `aws` command instead.
    pub(crate) fallback: bool,
    /// Amazon's refusal code,
    /// empty when the answer named none.
    pub(crate) refused_code: String,
    /// Whether the change may have reached Amazon (`AwsUncertainError`).
    pub(crate) uncertain: bool,
}

/// Read the call deadline from the environment or today's default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function awsCallDeadlineMs(): number { ... }
/// ```
pub(crate) fn configured_deadline_ms(who: &WhoAsked) -> u64 {
    let raw: &str = who
        .environment_text(AWS_CALL_DEADLINE_ENV)
        .unwrap_or_default();
    let trimmed: &str = raw.trim();
    if !trimmed.is_empty()
        && let Ok(value) = trimmed.parse::<u64>()
        && value > 0
    {
        return value;
    }
    return DEFAULT_DEADLINE_MS;
}

/// Read the deadline of the wait for a machine to end,
/// or the call deadline when the environment names none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function awsWaitDeadlineMs(): number { ... }
/// ```
pub(crate) fn configured_wait_deadline_ms(who: &WhoAsked) -> u64 {
    let raw: &str = who
        .environment_text(AWS_WAIT_DEADLINE_ENV)
        .unwrap_or_default();
    let trimmed: &str = raw.trim();
    if !trimmed.is_empty()
        && let Ok(value) = trimmed.parse::<u64>()
        && value > 0
    {
        return value;
    }
    return configured_deadline_ms(who);
}

/// Build the failure for a call past its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineError = ({ deadlineMs, what }) => new AwsUncertainError(`aws ${what} did not finish before its ${deadlineMs}ms deadline; set MVM_AWS_CALL_DEADLINE_MS to give it longer`);
/// ```
pub(crate) fn deadline_error(
    deadline_ms: u64,
    what: &str,
) -> String {
    return format!(
        "aws {what} did not finish before its {deadline_ms}ms deadline; set {AWS_CALL_DEADLINE_ENV} to give it longer"
    );
}

/// Build the failure for a call whose connection or body gave no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noAnswerError = ({ profile, reason, what }) => new AwsUncertainError(`aws ${what} got no answer: ${maskAwsText(reason)}; check the sign-in with \`aws sso login${profileWords(profile)}\`, check what the account may do at package/mvm/cli/src/backend/aws/permissions/README.md, and run the command again`);
/// ```
pub(crate) fn no_answer_error(
    profile: &str,
    reason: &str,
    what: &str,
) -> String {
    return format!(
        "aws {what} got no answer: {}; check the sign-in with `aws sso login{}`, check what the account may do at package/mvm/cli/src/backend/aws/permissions/README.md, and run the command again",
        mask_aws_text(reason),
        profile_words(profile)
    );
}

/// Whether one refusal body asks for another try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isRetryableAnswer = ({ code, status }) => status === 429 || (status >= 500 && status <= 599) || THROTTLING_CODES.has(code);
/// ```
pub(crate) fn is_retryable_answer(
    status: u16,
    code: &str,
) -> bool {
    return status == TOO_MANY_REQUESTS_STATUS
        || (FIRST_SERVER_ERROR_STATUS..=LAST_SERVER_ERROR_STATUS).contains(&status)
        || THROTTLING_CODES.contains(&code);
}

/// Build today's failure for one refusal answer and say whether it is the answer itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function awsFailureOf({ profile, said, status, what }): AwsSignInError | AwsCallError { ... }
/// ```
pub(crate) fn aws_failure_of(
    profile: &str,
    said: &str,
    status: Option<i32>,
    what: &str,
    answer_if_call: bool,
) -> (String, bool) {
    let named: String = profile_words(profile);
    if NOBODY_SIGNED_IN.iter().any(|word| {
        return said.contains(word);
    }) {
        return (
            format!(
                "nobody is signed in to AWS: type `aws sso login{named}`, or first `aws configure sso{named}` if this computer was never set up for it"
            ),
            true,
        );
    }
    if said.contains("config profile") && said.contains("could not be found") {
        return (
            format!(
                "no AWS profile of the asked name is set up: type `aws configure sso{named}` (mvm uses mvm unless MVM_AWS_PROFILE names another)"
            ),
            true,
        );
    }
    if SIGN_IN_ENDED.iter().any(|word| {
        return said.contains(word);
    }) {
        return (
            format!("the AWS sign-in has ended: type `aws sso login{named}`"),
            true,
        );
    }
    let masked: String = mask_aws_text(said.replace("aws: [ERROR]: ", "").as_str());
    let said_clause: String = if masked.is_empty() {
        String::new()
    } else {
        format!(": {masked}")
    };
    let outcome: String = match status {
        Some(code) => format!("exited {code}"),
        None => String::from("was ended by a signal"),
    };
    return (
        format!(
            "aws {what} {outcome}{said_clause}; check the sign-in with `aws sso login{named}`, check what the account may do at package/mvm/cli/src/backend/aws/permissions/README.md, and run the command again"
        ),
        answer_if_call,
    );
}

/// Whether a refusal that ended a change may have acted anyway.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusalMayHaveActed = ({ code, status }) => ((status === 429) || (status >= 500 && status <= 599)) && !THROTTLING_CODES.has(code);
/// ```
pub(crate) fn refusal_may_have_acted(
    status: u16,
    code: &str,
) -> bool {
    return (status == TOO_MANY_REQUESTS_STATUS
        || (FIRST_SERVER_ERROR_STATUS..=LAST_SERVER_ERROR_STATUS).contains(&status))
        && !THROTTLING_CODES.contains(&code);
}

/// Build today's failure for one HTTP refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusalError = ({ body, operation, profile, protocol, status, what, read }) => { const { code, message } = refusalWords(...); const refusal = awsFailureOf({ profile, said: `An error occurred (${code}) when calling the ${operation} operation: ${message}`, status: 254, what }); if (!read && !(refusal instanceof AwsSignInError) && refusalMayHaveActed({ code, status })) throw new AwsUncertainError(refusal.message); return refusal; };
/// ```
pub(crate) fn refusal_failure(
    profile: &str,
    operation: &str,
    code: &str,
    message: &str,
    status: u16,
    read: bool,
    what: &str,
) -> AwsHttpFailure {
    let said: String =
        format!("An error occurred ({code}) when calling the {operation} operation: {message}");
    let cli_status: i32 = i32::try_from(CLI_REFUSAL_STATUS).unwrap_or(i32::MAX);
    let (failure, answer_itself) = aws_failure_of(
        profile,
        said.as_str(),
        Some(cli_status),
        what,
        !code.is_empty(),
    );
    let sign_in: bool = failure.starts_with("nobody is signed in to AWS:")
        || failure.starts_with("no AWS profile of the asked name is set up:")
        || failure.starts_with("the AWS sign-in has ended:");
    return AwsHttpFailure {
        message: failure,
        fallback: read && !answer_itself,
        refused_code: code.to_owned(),
        uncertain: !read && !sign_in && refusal_may_have_acted(status, code),
    };
}

/// Read Amazon's code and message out of one REST-JSON refusal body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsonRefusalWords({ body, headerCode, status }): { code: string; message: string } { ... }
/// ```
pub(crate) fn json_refusal_words(
    body: &str,
    header_code: Option<&str>,
    status: u16,
) -> (String, String) {
    let Ok(parsed) = serde_json::from_str::<serde_json::Value>(body) else {
        return (status.to_string(), String::new());
    };
    let Some(object) = parsed.as_object() else {
        return (status.to_string(), String::new());
    };
    let raw_code: Option<&str> = object
        .get("__type")
        .and_then(serde_json::Value::as_str)
        .or_else(|| return object.get("code").and_then(serde_json::Value::as_str))
        .or_else(|| return object.get("Code").and_then(serde_json::Value::as_str));
    let message: String = object
        .get("message")
        .and_then(serde_json::Value::as_str)
        .or_else(|| return object.get("Message").and_then(serde_json::Value::as_str))
        .unwrap_or("")
        .to_owned();
    let chosen: String = match header_code {
        Some(code) if !code.is_empty() => code.to_owned(),
        _ => match raw_code {
            Some(code) => code.to_owned(),
            None => status.to_string(),
        },
    };
    let before_colon: &str = match chosen.split_once(':') {
        Some((head, _rest)) => head,
        None => chosen.as_str(),
    };
    let code: String = match before_colon.rfind('#') {
        Some(index) => before_colon[index + 1..].to_owned(),
        None => before_colon.to_owned(),
    };
    return (code, message);
}
