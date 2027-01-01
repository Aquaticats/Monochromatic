//! What:
//!     Holds one HTTPS read context and obtains its bearer token.
//! Why:
//!     The Google Cloud listing finds the sign-in and keeps every token out of messages.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/gcloud-access-token.ts
//! ```

/// Import the environment readers for the API address and stand-in token variable.
/// What:
///     `std::env::var` reads one variable's text value.
///     Its sibling `var_os` reads a value that need not be UTF-8 text.
/// Why:
///     The API address and token come from the same variables today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// Import the JavaScript whitespace trim the token check uses.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes.
///     Its sibling `str::trim` follows Unicode White_Space and differs at two code points.
/// Why:
///     Today's token command trims its printed newline before checking the token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: text.trim().
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the time span type the token deadline uses.
/// What:
///     `Duration` is a length of time.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     The token command runs at most today's sixty seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: AbortSignal.timeout(60_000).
/// ```
use std::time::Duration;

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
    pub(crate) deadline_ms: u64,
    /// Wall-clock milliseconds when the read's deadline passes.
    pub(crate) deadline_at_ms: i64,
    /// Whether requests go to a local test server.
    pub(crate) local: bool,
    /// Token sent with each request,
    /// absent until one is obtained.
    pub(crate) token: Option<String>,
    /// Every token this read has used.
    pub(crate) tokens: Vec<String>,
}

/// Adds the per-call deadline view over the shared API and token.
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
pub(crate) fn renewed_token(context: &mut GcloudReadContext) -> Option<String> {
    if context.local {
        return Some(GCLOUD_LOCAL_TEST_TOKEN.to_owned());
    }
    let token: String = gcloud_print_access_token()?;
    context.tokens.push(token.clone());
    return Some(token);
}
