//! What:
//!     Holds one HTTPS read context,
//!     obtains its bearer token from gcloud's database or command,
//!     and keeps every token out of messages.
//! Why:
//!     The Google Cloud listing signs in with the same cached token today's program uses,
//!     renews it once on 401 and masks it in every failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud/gcloud-access-token.ts and gcloud-configuration.ts
//! ```

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The local API address,
/// token database folder and the gcloud command come from who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the shared synchronous mutex and reference-counted pointer for the token pool.
/// What:
///     `Arc` lets every request share one token record and `Mutex` lets one 401 renew it while the others wait.
///     Their sibling `Rc` is single-threaded and cannot cross the zone threads.
/// Why:
///     Zones and pages request side by side and share one sign-in and one token history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a shared object in the single event loop.
/// ```
use std::sync::{
    Arc,
    Mutex,
};

/// Import the map that maps one sign-in identity to its shared token record.
/// What:
///     `HashMap` looks up a token record by its sign-in identity in constant expected time.
///     Its sibling `BTreeMap` keeps identities sorted instead of hashed.
/// Why:
///     The server finds one caller's token record by account and credential files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tokenPool = new Map<string, TokenState>();
/// ```

/// Import the owned path type of a gcloud configuration folder.
/// What:
///     `PathBuf` owns a filesystem path that may be joined with a file name.
///     Its sibling `Path` borrows a path and cannot outlive its source.
/// Why:
///     A sign-in identity keeps the credential folder past the request that read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```

/// Import the zero length used as SQLite's busy timeout.
/// What:
///     `Duration::ZERO` is a span of zero milliseconds.
///     Its sibling `Duration::from_millis` names another span.
/// Why:
///     Today's token reader refuses to wait on a locked database and renews through gcloud at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new DatabaseSync(path, { readOnly: true, timeout: 0 });
/// ```
use std::time::Duration;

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

/// Import the read-only SQLite connection and its value types.
/// What:
///     `Connection` opens gcloud's token database,
/// `OpenFlags` chooses read-only mode and `ValueRef` reads a column.
///     Their sibling is a read-write connection,
/// which could create a journal in gcloud's folder.
/// Why:
///     The listing reads gcloud's cached token without changing its database.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DatabaseSync } from 'node:sqlite';
/// ```
use rusqlite::{
    Connection,
    OpenFlags,
    types::ValueRef,
};

/// Import the ureq agent that keeps connections alive between requests.
/// What:
///     `Agent` holds the connection pool,
/// proxy and redirect settings of ureq's HTTP client.
///     Its siblings are `RequestBuilder` (one request) and `Response` (one answer).
/// Why:
///     One agent serves every page and zone of the listing so connections are reused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fetch, whose connection pool is shared by the runtime.
/// ```
use ureq::Agent;

/// Import the process-wide HTTP agent this listing shares.
/// What:
///     `shared_http_agent` builds one agent or clones the one already made.
///     Its sibling `http_agent` builds a fresh agent.
/// Why:
///     A server answers many listings in one process and reuses its kept connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sharedHttpAgent } from './gcloud-http-agent.js';
/// ```
use crate::gcloud::gcloud_http_agent::shared_http_agent;

/// Import the gcloud configuration readers.
/// What:
///     `read_gcloud_core_configuration` answers the active account and project and `gcloud_configuration_folder` names gcloud's folder.
///     Their sibling is today's token database reader,
/// which takes the account and folder.
/// Why:
///     The cached token is looked up by the configured account in gcloud's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGcloudCoreConfiguration } from './gcloud-configuration.ts';
/// ```
use crate::gcloud::gcloud_configuration::{
    GcloudCoreConfiguration,
    gcloud_configuration_folder,
    read_gcloud_core_configuration,
};

/// Import the shared token pool and gcloud token command.
use crate::gcloud::gcloud_shared_sign_ins::{
    TokenState,
    gcloud_print_access_token,
    shared_token_state,
};

/// Import the shared bounded program runner for who asked.
/// What:
///     `run_program_for` starts a program with who asked's environment and folder,
/// its words and optional deadline,
/// and answers its streams and status.
///     Its sibling is today's `spawn`,
/// which trims and raises typed errors.
/// Why:
///     Renewing a token starts `gcloud auth print-access-token` with today's sixty-second deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runProviderCommand } from '../run-provider-command.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::run_program_for;

/// Import the RFC 3339 moment parser for a stored token expiry.
/// What:
///     `parse_moment` turns RFC 3339 text into milliseconds since 1970.
///     Its sibling `format_iso_millis` writes moments back as text.
/// Why:
///     gcloud's token database stores the expiry as a UTC timestamp without a zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.parse(iso).
/// ```
use crate::files_and_records_of_this_computer::spot_machine_log::parse_moment;

/// Import the clock that reads the current moment.
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;

/// Environment variable naming a local test API address.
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

/// The HTTPS read setup shared by every request of one listing.
/// What:
///     `GcloudReadContext` holds the API root,
///     the ureq agent,
///     the deadline and its wall-clock end,
///     whether the API is a local test server,
///     and the shared token state.
///     Its sibling is today's `ReadContext` with its token provider.
/// Why:
///     Every page,
/// zone and machine-types request of one listing shares one agent,
/// deadline and sign-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadContext = { baseUrl: string; deadlineAt?: number; deadlineMs?: number; provider: GcloudAccessTokenProvider };
/// ```
#[derive(Clone)]
pub(crate) struct GcloudReadContext {
    /// Root of every request URL,
    /// without a trailing slash.
    pub(crate) base_url: String,
    /// The ureq client whose connection pool every request shares.
    pub(crate) agent: Agent,
    /// Milliseconds the whole read may take.
    pub(crate) deadline_ms: u64,
    /// Wall-clock milliseconds when the read's deadline passes.
    pub(crate) deadline_at_ms: i64,
    /// The asker whose environment and folder the token command runs with.
    who: WhoAsked,
    /// The current token and every token used by this read.
    state: Arc<Mutex<TokenState>>,
}

/// Adds the per-call deadline view and token operations over the shared context.
impl GcloudReadContext {
    /// Build another context for the same API and token with its own deadline.
    /// What:
    ///     `fn for_deadline(&self, deadline_ms: u64) -> GcloudReadContext` copies the API root,
    ///     agent,
    ///     local-server mark and token state,
    ///     and starts a fresh deadline now.
    ///     Its sibling is `read_context`,
    /// which also obtains the token.
    /// Why:
    ///     Each listing call has its own deadline while one sign-in and connection pool serve every call.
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
            agent: self.agent.clone(),
            deadline_ms,
            deadline_at_ms: system_clock_ms() + i64::try_from(deadline_ms).unwrap_or(i64::MAX),
            who: self.who.clone(),
            state: Arc::clone(&self.state),
        };
    }

    /// Read the current bearer token.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const tokenOf = (context) => context.provider.token;
    /// ```
    pub(crate) fn current_token(&self) -> Option<String> {
        let state = self
            .state
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        return state.token.clone();
    }

    /// Replace every token this read used in one text with `<masked>`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function redact(context, text) { for (const token of context.tokens) text = text.split(token).join('<masked>'); return text; }
    /// ```
    pub(crate) fn redact(
        &self,
        text: &str,
    ) -> String {
        let state = self
            .state
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        // What: the text with tokens replaced so far.
        // Why:  every token this read held is masked wherever it appears.
        let mut redacted: String = text.to_owned();
        for token in state.used.as_slice() {
            if token.is_empty() {
                continue;
            }
            redacted = redacted.replace(token.as_str(), "<masked>");
        }
        return redacted;
    }

    /// Renew the token after a 401,
    /// once even when several requests saw the same rejected token.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function refreshAfterUnauthorized(context, rejected) { if (context.token !== rejected) return context.token; return renew(context); }
    /// ```
    pub(crate) fn refresh_after_unauthorized(
        &self,
        rejected: &str,
    ) -> Option<String> {
        // What: the shared token state held while the renewal runs.
        // Why:  one renewal serves every request that saw the same rejected token.
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        if let Some(current) = state.token.as_ref()
            && current != rejected
        {
            return Some(current.clone());
        }
        // What: the new token, or nothing when gcloud printed none.
        // Why:  today's provider starts gcloud once for a rejected token,
        // and a local test server keeps its made-up token.
        let token: String = if state.local_test {
            GCLOUD_LOCAL_TEST_TOKEN.to_owned()
        } else {
            gcloud_print_access_token(&self.who)?
        };
        state.token = Some(token.clone());
        state.expires_at_ms = Option::None;
        if !state.used.iter().any(|used| return used == &token) {
            state.used.push(token.clone());
        }
        return Some(token);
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
    who: &WhoAsked,
    variable: &str,
    fallback: u64,
) -> u64 {
    let raw: &str = who.environment_text(variable).unwrap_or_default();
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
///     `pub(crate) fn read_context(deadline_ms: u64) -> Option<GcloudReadContext>` reads `MVM_GCLOUD_COMPUTE_API_URL`,
///     uses a local test token for a valid local address,
///     and otherwise obtains a token from gcloud's token database or `gcloud auth print-access-token`.
///     Its sibling is today's `readGcloudOverHttps` context construction.
/// Why:
///     A malformed local address or a token this program cannot get is handed over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readContext(deadlineMs: number): ReadContext | undefined { ... }
/// ```
/// Read the context of one listing,
/// or ask for a hand-over when the address or token cannot be read.
/// What:
///     `pub(crate) fn read_context(deadline_ms: u64, who) -> Option<GcloudReadContext>` reads `MVM_GCLOUD_COMPUTE_API_URL`,
///     uses a local test token when no configured account stands,
///     uses a shared sign-in token when one does,
///     and otherwise obtains a token from gcloud's token database or `gcloud auth print-access-token`.
///     Its sibling is today's `readGcloudOverHttps` context construction.
/// Why:
///     A malformed local address or a token this program cannot get is handed over before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readContext(deadlineMs, who): ReadContext | undefined { ... }
/// ```
pub(crate) fn read_context(
    deadline_ms: u64,
    who: &WhoAsked,
) -> Option<GcloudReadContext> {
    // What: the trimmed local API address, empty when unset.
    // Why:  an empty address names Google's real API.
    let api_url: String = who
        .environment_text(GCLOUD_COMPUTE_API_URL_ENV)
        .unwrap_or_default()
        .trim()
        .to_owned();
    // What: the caller's gcloud configuration when it can be read.
    // Why:  a configured account names the sign-in whose token is shared.
    let configuration: Option<GcloudCoreConfiguration> = read_gcloud_core_configuration(who);
    // What: the API root and token record of this read.
    // Why:  both the real and local addresses fill these two values.
    let (base_url, state): (String, Arc<Mutex<TokenState>>) = if !api_url.is_empty() {
        if !is_local_compute_api_url(api_url.as_str()) {
            return None;
        }
        // What: whether the caller has a configured account beside its local test server.
        // Why:  a configured caller keeps its sign-in, while an empty one keeps the local test token.
        let configured_account: bool = match configuration.as_ref() {
            Some(settings) => !settings.account.is_empty(),
            None => false,
        };
        if configured_account {
            (api_url, shared_token_state(who, configuration.as_ref())?)
        } else {
            // What: the made-up token of a local test server.
            // Why:  a test server asks no gcloud for a token unless its caller configures one.
            let token: String = GCLOUD_LOCAL_TEST_TOKEN.to_owned();
            let local_state: Arc<Mutex<TokenState>> = Arc::new(Mutex::new(TokenState {
                token: Some(token.clone()),
                expires_at_ms: Option::None,
                used: vec![token],
                local_test: true,
            }));
            (api_url, local_state)
        }
    } else {
        (
            String::from(COMPUTE_API_URL),
            shared_token_state(who, configuration.as_ref())?,
        )
    };
    return Some(GcloudReadContext {
        base_url,
        agent: shared_http_agent(),
        deadline_ms,
        deadline_at_ms: system_clock_ms() + i64::try_from(deadline_ms).unwrap_or(i64::MAX),
        who: who.clone(),
        state,
    });
}
