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
    OnceLock,
};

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

/// Import the setting that keeps the bearer header only on a same-host redirect.
/// What:
///     `RedirectAuthHeaders::SameHost` re-sends `Authorization` only when a redirect stays on the same host over HTTPS.
///     Its siblings `Never` drop it on every redirect and `Always` send it anywhere.
/// Why:
///     Today's fetch follows redirects and keeps the token only for the same origin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fetch's redirect behavior.
/// ```
use ureq::config::RedirectAuthHeaders;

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
    gcloud_configuration_folder,
    read_gcloud_core_configuration,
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

/// Longest the token command may run,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
const LIST_TIMEOUT_MS: u64 = 60_000;

/// Number of idle connections the shared pool keeps open,
/// in all and for one host.
/// Today's listing holds at most sixteen zone requests at once,
/// so sixteen keep-alive connections cover every side-by-side request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // undici's global Agent keeps every connection its requests opened.
/// const MAX_IDLE_CONNECTIONS = 16;
/// ```
const MAX_IDLE_CONNECTIONS_PER_HOST: usize = 16;

/// How long a cached token must stay valid beyond now,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GCLOUD_TOKEN_MIN_VALID_MS = 5 * 60 * 1_000;
/// ```
const GCLOUD_TOKEN_MIN_VALID_MS: i64 = 5 * 60 * 1_000;

/// Number below which a stored expiry is in seconds rather than milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EPOCH_SECONDS_LIMIT = 1_000_000_000_000;
/// ```
const EPOCH_SECONDS_LIMIT: f64 = 1_000_000_000_000.0;

/// Milliseconds in one second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_SECOND_MS = 1_000;
/// ```
const ONE_SECOND_MS: f64 = 1_000.0;

/// The token one read holds and every token it has used.
/// What:
///     `TokenState` holds the current bearer token and every token used so none reaches a message.
///     Its sibling is today's token provider closure.
/// Why:
///     Concurrent requests share one token and one redaction list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TokenState = { token?: string; tokens: Set<string> };
/// ```
struct TokenState {
    /// Token sent with each request.
    token: Option<String>,
    /// Every token this read has used.
    used: Vec<String>,
}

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
    /// Whether requests go to a local test server.
    pub(crate) local: bool,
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
            local: self.local,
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
        // Why:  today's provider starts gcloud once for a rejected token.
        let token: String = if self.local {
            GCLOUD_LOCAL_TEST_TOKEN.to_owned()
        } else {
            gcloud_print_access_token(&self.who)?
        };
        state.token = Some(token.clone());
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

/// Build the one HTTP agent every request of the listing shares.
/// What:
///     `fn http_agent() -> Agent` builds a ureq agent whose connection pool is reused,
///     whose statuses are returned instead of raised,
///     whose proxy settings are not read from the environment,
///     and whose authorization header survives only a same-host redirect.
///     Its sibling is today's `fetch` call.
/// Why:
///     TypeScript fetch reads no proxy from the environment and keeps the bearer token only for the same origin;
///     HTTP statuses become listing refusals here.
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
        .max_idle_connections(MAX_IDLE_CONNECTIONS_PER_HOST)
        .max_idle_connections_per_host(MAX_IDLE_CONNECTIONS_PER_HOST)
        .build()
        .into();
}

/// The one HTTP agent this process shares between listings.
/// What:
///     `shared_http_agent` keeps the agent in a process-wide slot and answers a clone of it.
///     Its sibling `http_agent` builds a fresh agent for one call.
/// Why:
///     A server answers many listings in one process,
///     so its second listing reuses the kept connection instead of opening a new provider connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sharedAgent = globalThis.__mvmAgent ??= httpAgent();
/// ```
fn shared_http_agent() -> Agent {
    static AGENT: OnceLock<Agent> = OnceLock::new();
    return AGENT.get_or_init(http_agent).clone();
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
    // What: the API root, local-server mark and first token.
    // Why:  both the real and test addresses fill these three values.
    let (base_url, local, token): (String, bool, String) = if !api_url.is_empty() {
        if !is_local_compute_api_url(api_url.as_str()) {
            return None;
        }
        (api_url, true, GCLOUD_LOCAL_TEST_TOKEN.to_owned())
    } else {
        (
            String::from(COMPUTE_API_URL),
            false,
            initial_access_token(who)?,
        )
    };
    // What: the token record with its first token remembered for redaction.
    // Why:  no message may print the token this read sends.
    let state: Arc<Mutex<TokenState>> = Arc::new(Mutex::new(TokenState {
        token: Some(token.clone()),
        used: vec![token],
    }));
    return Some(GcloudReadContext {
        base_url,
        agent: shared_http_agent(),
        deadline_ms,
        deadline_at_ms: system_clock_ms() + i64::try_from(deadline_ms).unwrap_or(i64::MAX),
        local,
        who: who.clone(),
        state,
    });
}

/// Obtain the first token from gcloud's database or command.
/// What:
///     `fn initial_access_token() -> Option<String>` reads the configured account's cached token from
///     `access_tokens.db` when it stays valid for five more minutes,
///     and otherwise runs `gcloud auth print-access-token`.
///     Its sibling is today's `createGcloudAccessTokenProvider().get()`.
/// Why:
///     Reading the database first saves the second that starting gcloud costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function firstToken() { const { account } = await readGcloudCoreConfiguration(); return readGcloudCachedAccessToken({ account }).token ?? await runGcloudPrintAccessToken(); }
/// ```
fn initial_access_token(who: &WhoAsked) -> Option<String> {
    // What: the account gcloud is configured with, empty when config cannot be read.
    // Why:  today's cached token row is keyed by that account.
    let account: String = match read_gcloud_core_configuration(who) {
        Some(configuration) => configuration.account,
        None => String::new(),
    };
    if let Some(token) = cached_access_token(account.as_str(), system_clock_ms(), who) {
        return Some(token);
    }
    return gcloud_print_access_token(who);
}

/// Read gcloud's cached access token from its read-only token database.
/// What:
///     `fn cached_access_token(account: &str, now_ms: i64) -> Option<String>` opens
///     `access_tokens.db` read-only with no busy wait,
///     reads the account's token and expiry,
///     and answers it only when it is non-empty and valid for five more minutes.
///     Its sibling is today's `readGcloudCachedAccessToken`.
/// Why:
///     A missing,
///     locked or stale database row falls through to the gcloud command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readGcloudCachedAccessToken({ account, nowMs }): string | undefined { ... }
/// ```
fn cached_access_token(
    account: &str,
    now_ms: i64,
    who: &WhoAsked,
) -> Option<String> {
    if account.is_empty() {
        return None;
    }
    // What: gcloud's configuration folder, or nothing when HOME is unset.
    // Why:  the token database sits there.
    let folder: std::path::PathBuf = gcloud_configuration_folder(who)?;
    // What: the token database path.
    // Why:  SQLite opens this file without writing a journal.
    let path: std::path::PathBuf = folder.join("access_tokens.db");
    // What: the read-only connection flags.
    // Why:  SQLITE_OPEN_READ_ONLY keeps gcloud's database unchanged and NO_MUTEX fits one thread.
    let flags: OpenFlags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let connection: Connection = Connection::open_with_flags(path.as_path(), flags).ok()?;
    connection.busy_timeout(Duration::ZERO).ok()?;
    let mut statement = connection
        .prepare("SELECT access_token, token_expiry FROM access_tokens WHERE account_id = ?1")
        .ok()?;
    let mut rows = statement.query(rusqlite::params![account]).ok()?;
    let row = match rows.next() {
        Ok(Some(row)) => row,
        _ => return None,
    };
    // What: the stored token text, or nothing when the column is not text or is blank.
    // Why:  today's reader treats every other shape as no cached token.
    let token: String = match row.get_ref(0) {
        Ok(ValueRef::Text(bytes)) => String::from_utf8_lossy(bytes).trim().to_owned(),
        _ => return None,
    };
    if token.is_empty() {
        return None;
    }
    let expiry_ms: i64 = match row.get_ref(1) {
        Ok(value) => token_expiry_ms(value)?,
        Err(_) => return None,
    };
    if expiry_ms - now_ms < GCLOUD_TOKEN_MIN_VALID_MS {
        return None;
    }
    return Some(token);
}

/// Read a stored token expiry as milliseconds since 1970.
/// What:
///     `fn token_expiry_ms(value: ValueRef) -> Option<i64>` reads a number as seconds or milliseconds
///     and a text as gcloud's zone-less UTC timestamp or an ISO timestamp.
///     Its sibling is today's `tokenExpiryMsOf`.
/// Why:
///     A token nearing its expiry is refused so the next request cannot lose its sign-in mid-read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tokenExpiryMsOf(value: unknown): number { ... }
/// ```
fn token_expiry_ms(value: ValueRef<'_>) -> Option<i64> {
    return match value {
        ValueRef::Integer(integer) => {
            if (integer as f64) < EPOCH_SECONDS_LIMIT {
                Some(integer.saturating_mul(1_000))
            } else {
                Some(integer)
            }
        }
        ValueRef::Real(number) => {
            if !number.is_finite() {
                return None;
            }
            let milliseconds: f64 = if number < EPOCH_SECONDS_LIMIT {
                number * ONE_SECOND_MS
            } else {
                number
            };
            if milliseconds < 0.0 || milliseconds > (i64::MAX as f64) {
                return None;
            }
            Some(milliseconds as i64)
        }
        ValueRef::Text(bytes) => {
            let text: String = String::from_utf8_lossy(bytes).trim().to_owned();
            if text.is_empty() {
                return None;
            }
            let text_bytes: &[u8] = text.as_bytes();
            let iso: String = if text_bytes.len() >= 19
                && text_bytes[4] == b'-'
                && text_bytes[7] == b'-'
                && text_bytes[10] == b' '
            {
                format!("{}Z", text.replacen(' ', "T", 1))
            } else {
                text
            };
            return parse_moment(iso.as_str());
        }
        _ => None,
    };
}

/// Read a token by running `gcloud auth print-access-token`.
/// What:
///     `fn gcloud_print_access_token() -> Option<String>` runs the command through the shared runner with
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
fn gcloud_print_access_token(who: &WhoAsked) -> Option<String> {
    // What: the command's answer, or its start failure.
    // Why:  the shared runner bounds it and captures both streams.
    let answer = run_program_for(
        who,
        "gcloud",
        &[],
        &["auth", "print-access-token"],
        &[],
        Option::None,
        Some(LIST_TIMEOUT_MS),
    )
    .ok()?;
    if answer.timed_out || answer.status != Some(0) {
        return None;
    }
    // What: the trimmed token text.
    // Why:  today's command trims the printed newline before checking the token.
    let printed: String = trim_javascript(answer.stdout.as_str()).to_owned();
    if printed.is_empty() || printed.contains(' ') || printed.contains('\n') {
        return None;
    }
    return Some(printed);
}
