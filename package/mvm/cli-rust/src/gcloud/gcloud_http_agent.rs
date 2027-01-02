//! What:
//!     Builds the one ureq HTTP agent this process keeps and hands each living a clone of it.
//! Why:
//!     A server answers many listings in one process,
//!     so its second listing reuses the kept connection instead of opening a new provider connection.

/// Import the ureq agent that keeps connections alive between requests.
/// What:
///     `Agent` holds the connection pool,
///     proxy and redirect settings of ureq's HTTP client.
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

/// Import the shared slot that builds one value on first use.
/// What:
///     `OnceLock` holds one value and lets the first caller fill it.
///     Its sibling `Mutex` guards a value that many threads change.
/// Why:
///     The server's agent is built once and cloned by every listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sharedAgent = globalThis.__mvmAgent ??= httpAgent();
/// ```
use std::sync::OnceLock;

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

/// Build one HTTP agent whose connection pool is reused.
/// What:
///     `http_agent` builds a ureq agent whose connection pool is reused,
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
pub(crate) fn http_agent() -> Agent {
    return Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .redirect_auth_headers(RedirectAuthHeaders::SameHost)
        .max_idle_connections(MAX_IDLE_CONNECTIONS_PER_HOST)
        .max_idle_connections_per_host(MAX_IDLE_CONNECTIONS_PER_HOST)
        .build()
        .into();
}

/// What:
///     `AGENT` is the one agent first use builds and every later call clones.
/// Why:
///     Every listing in this process shares the same connection pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let agent: Agent | undefined;
/// ```
static AGENT: OnceLock<Agent> = OnceLock::new();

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
pub(crate) fn shared_http_agent() -> Agent {
    return AGENT.get_or_init(http_agent).clone();
}
