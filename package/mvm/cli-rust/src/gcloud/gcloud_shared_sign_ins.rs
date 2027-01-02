//! What:
//!     Keeps each sign-in's token shared across listings of one server,
//!     reads gcloud's cached token and asks gcloud for a new one.
//! Why:
//!     Two callers with different accounts or credential files never share one token,
//!     and a token still valid or refused once behaves the same for every listing.

/// Import the clock that reads the current moment.
/// What:
///     `system_clock_ms` answers wall-clock milliseconds since 1970.
///     Its sibling `Instant` measures elapsed time and does not follow wall-clock changes.
/// Why:
///     A cached token's expiry is a wall-clock moment compared with now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now().
/// ```
use crate::files_and_records_of_this_computer::clock_and_cache_folders::system_clock_ms;

/// Import the RFC 3339 moment parser for a stored token expiry.
/// What:
///     `parse_moment` turns RFC 3339 text into milliseconds since 1970.
///     Its sibling `format_iso_millis` writes moments back as text.
/// Why:
///     gcloud's token database stores the expiry as a timestamp without a zone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.parse(iso).
/// ```
use crate::files_and_records_of_this_computer::spot_machine_log::parse_moment;

/// Import the gcloud configuration readers.
/// What:
///     `GcloudCoreConfiguration` holds one caller's account and auth setting,
///     `active_configuration_name` reads its active configuration name and
///     `gcloud_configuration_folder` names its configuration folder.
///     Their sibling is today's token database reader,
/// which takes the account and folder.
/// Why:
///     A token record is shared only by callers with the same folder,
/// configuration and account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGcloudCoreConfiguration } from './gcloud-configuration.ts';
/// ```
use crate::gcloud::gcloud_configuration::{
    GcloudCoreConfiguration,
    active_configuration_name,
    gcloud_configuration_folder,
};

/// Import the shared bounded program runner for who asked.
/// What:
///     `run_program_for` starts a program with who asked's environment and folder,
/// its words and optional deadline,
/// and answers its streams and status.
///     Its sibling is today's `spawn`,
/// which trims and raises typed errors.
/// Why:
///     Asking gcloud for a new token starts `gcloud auth print-access-token` with a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runProviderCommand } from '../run-provider-command.ts';
/// ```
use crate::starting_programs_and_ssh::running_a_program_with_a_deadline::run_program_for;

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

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment,
///     home folder and output width.
///     Its sibling is this process's own value for commands not moved yet.
/// Why:
///     The token command runs with who asked's environment and home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WhoAsked } from '@monochromatic-dev/who-asked-for-a-command';
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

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

/// Import the hash map that maps one sign-in identity to its token record.
/// What:
///     `HashMap` looks up a token record by its sign-in identity in expected constant time.
///     Its sibling `BTreeMap` keeps identities sorted instead of hashed.
/// Why:
///     The server finds one caller's token record by account and credential files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tokenPool = new Map<SignInIdentity, TokenState>();
/// ```
use std::collections::HashMap;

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
use std::path::PathBuf;

/// Import the shared pointer,
/// lock and one-time initializer of the token pool.
/// What:
///     `Arc` shares one token record across listings,
///     `Mutex` guards its token and `OnceLock` builds the pool once.
///     Their sibling `Rc` is single-threaded and cannot cross connection threads.
/// Why:
///     Every listing of one sign-in uses the same token record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a shared object with one lock and a module-level Map.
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

/// Longest the token command may run,
/// in milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIST_TIMEOUT_MS = 60_000;
/// ```
const LIST_TIMEOUT_MS: u64 = 60_000;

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
pub(crate) struct TokenState {
    /// Token sent with each request.
    pub(crate) token: Option<String>,
    /// Wall-clock milliseconds when the token stops being valid,
    /// or nothing when its provider did not state one.
    pub(crate) expires_at_ms: Option<i64>,
    /// Every token this read has used.
    pub(crate) used: Vec<String>,
    /// Whether this is the made-up token of a local test server.
    pub(crate) local_test: bool,
}

/// One caller's sign-in identity for a shared token record.
/// What:
///     `SignInIdentity` holds the gcloud configuration folder,
///     the active configuration name and the account.
///     Its sibling is each `TokenState` the identity finds in the pool.
/// Why:
///     Two callers with different accounts or credential files never share one token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SignInIdentity = { folder?: string; activeConfiguration: string; account: string };
/// ```
#[derive(Clone, Eq, PartialEq, Hash)]
pub(crate) struct SignInIdentity {
    /// Folder holding gcloud's configuration and token database.
    folder: Option<PathBuf>,
    /// Name of the active gcloud configuration.
    active_configuration: String,
    /// Configured account whose token row is kept.
    account: String,
}

/// The process-wide token records keyed by one sign-in identity.
/// What:
///     `TokenPool` guards a map from each sign-in identity to its shared token record.
///     Its sibling is `TOKEN_POOL`,
/// which holds the one pool of this process.
/// Why:
///     A server answers many listings in one process and keeps each sign-in's token apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tokenPool: Map<SignInIdentity, TokenState> = new Map();
/// ```
type TokenPool = Mutex<HashMap<SignInIdentity, Arc<Mutex<TokenState>>>>;

/// The one token pool this process keeps.
/// What:
///     `TOKEN_POOL` holds the pool built on first use.
///     Its sibling `token_pool` hands it out.
/// Why:
///     Every listing of this process shares tokens by sign-in without a global initializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let tokenPool: Map<SignInIdentity, TokenState> | undefined;
/// ```
static TOKEN_POOL: OnceLock<TokenPool> = OnceLock::new();

/// Read the one token pool of this process.
/// What:
///     `token_pool` builds the empty pool on first use and lends it.
///     Its sibling is `shared_token_state`,
/// which finds one sign-in's token record.
/// Why:
///     A server's listings find the same token by account and credential files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tokenPool = () => (pool ??= new Map());
/// ```
fn token_pool() -> &'static TokenPool {
    return TOKEN_POOL.get_or_init(|| return Mutex::new(HashMap::new()));
}

/// Build one caller's sign-in identity from its configuration.
/// What:
///     `sign_in_identity_of` reads the configuration folder,
///     active configuration name and account of who asked.
///     Its sibling `shared_token_state` uses this identity as the pool key.
/// Why:
///     Different accounts and credential files get different token records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signInIdentityOf = (who, configuration) => ({ folder: gcloudConfigurationFolder(who), activeConfiguration: activeConfigurationName(...) ?? '', account: configuration?.account ?? '' });
/// ```
pub(crate) fn sign_in_identity_of(
    who: &WhoAsked,
    configuration: Option<&GcloudCoreConfiguration>,
) -> SignInIdentity {
    // What: the folder holding this caller's gcloud configuration.
    // Why:  credential files of two callers never share one identity.
    let folder: Option<PathBuf> = gcloud_configuration_folder(who);
    // What: the active configuration name under that folder, or nothing when unreadable.
    // Why:  two configurations in one folder may carry different credential files.
    let active: Option<String> = match folder.as_ref() {
        Some(path) => active_configuration_name(path.as_path(), who),
        None => Option::None,
    };
    // What: the configured account, empty when none was read.
    // Why:  gcloud's token row is keyed by this account.
    let account: String = match configuration {
        Some(settings) => settings.account.clone(),
        None => String::new(),
    };
    return SignInIdentity {
        folder,
        active_configuration: active.unwrap_or_default(),
        account,
    };
}

/// Find or build one sign-in's shared token record.
/// What:
///     `shared_token_state` looks the identity up in `token_pool`,
///     builds an empty record when none stands,
///     and fills it from gcloud's database or command when its token is absent or stale.
///     Its sibling is `initial_access_token`,
/// which reads one fresh token.
/// Why:
///     Concurrent listings of one sign-in ask for one token,
///     while another account or credential file gets its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sharedTokenState = (who, configuration) => { const id = signInIdentityOf(who, configuration); let state = pool.get(id) ?? pool.set(id, {}).get(id); if (!fresh(state)) state.token = initialAccessToken(who, configuration); return state; };
/// ```
pub(crate) fn shared_token_state(
    who: &WhoAsked,
    configuration: Option<&GcloudCoreConfiguration>,
) -> Option<Arc<Mutex<TokenState>>> {
    // What: this sign-in's identity.
    // Why:  the pool keeps one token record for each sign-in.
    let identity: SignInIdentity = sign_in_identity_of(who, configuration);
    // What: the shared token record of this sign-in.
    // Why:  every listing of this sign-in sends the same token.
    let state: Arc<Mutex<TokenState>> = {
        let mut pool = token_pool()
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        match pool.get(&identity) {
            Some(existing) => Arc::clone(existing),
            None => {
                // What: a new empty record whose token the first caller fills.
                // Why:  a later listing of this sign-in finds the filled record.
                let created: Arc<Mutex<TokenState>> = Arc::new(Mutex::new(TokenState {
                    token: Option::None,
                    expires_at_ms: Option::None,
                    used: Vec::new(),
                    local_test: false,
                }));
                pool.insert(identity, Arc::clone(&created));
                created
            }
        }
    };
    {
        let mut held = state
            .lock()
            .unwrap_or_else(|error| return error.into_inner());
        // What: the current moment in milliseconds.
        // Why:  a cached token is renewed before it nears its stored expiry.
        let now: i64 = system_clock_ms();
        // What: whether the record already holds a usable token.
        // Why:  a fresh token asks gcloud for nothing.
        let fresh: bool = match held.token.as_ref() {
            Option::None => false,
            Option::Some(_token) => match held.expires_at_ms {
                Option::Some(expiry) => expiry - now >= GCLOUD_TOKEN_MIN_VALID_MS,
                Option::None => true,
            },
        };
        if !fresh {
            // What: the first token with its stored expiry when one was cached.
            // Why:  every new listing of this sign-in reuses this token.
            let (token, expiry): (String, Option<i64>) = initial_access_token(who, configuration)?;
            held.token = Some(token.clone());
            held.expires_at_ms = expiry;
            if !held.used.iter().any(|used| return used == &token) {
                held.used.push(token);
            }
        }
    }
    return Some(state);
}

/// Obtain the first token from gcloud's database or command.
/// What:
///     `pub(crate) fn initial_access_token() -> Option<(String, Option<i64>)>` reads the configured account's cached token from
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
fn initial_access_token(
    who: &WhoAsked,
    configuration: Option<&GcloudCoreConfiguration>,
) -> Option<(String, Option<i64>)> {
    // What: the account gcloud is configured with, empty when config cannot be read.
    // Why:  today's cached token row is keyed by that account.
    let account: &str = match configuration {
        Some(settings) => settings.account.as_str(),
        None => "",
    };
    if let Some((token, expiry_ms)) = cached_access_token(account, system_clock_ms(), who) {
        return Some((token, Some(expiry_ms)));
    }
    // What: a token printed by the gcloud command with no stored expiry.
    // Why:  the provider's refusal asks for a new one when this one stops working.
    return gcloud_print_access_token(who).map(|token| return (token, Option::None));
}

/// Read gcloud's cached access token from its read-only token database.
/// What:
///     `pub(crate) fn cached_access_token(account: &str, now_ms: i64) -> Option<(String, i64)>` opens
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
) -> Option<(String, i64)> {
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
    return Some((token, expiry_ms));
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
///     `pub(crate) fn gcloud_print_access_token() -> Option<String>` runs the command through the shared runner with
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
pub(crate) fn gcloud_print_access_token(who: &WhoAsked) -> Option<String> {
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
