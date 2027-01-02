//! What:
//!     Reads the wall clock and finds this account's mvm cache and price-list folders.
//! Why:
//!     Every kept-file age and every timed request uses the same clock and cache folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const now = Date.now(); const cache = join(homedir(), '.cache', 'mvm');
//! ```

/// Import the environment reader for the cache and price-list variables.
use std::env;

/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the wall clock.
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Read the current wall clock as milliseconds since 1970.
/// What:
///     `fn system_clock_ms() -> i64` subtracts `UNIX_EPOCH` from `SystemTime::now()`,
///     answering negative milliseconds for a moment before it.
///     Its sibling is the test clock the spot-machine log reads.
/// Why:
///     Both kept files' ages are judged against the real current moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemClockMs(): number { return Date.now(); }
/// ```
pub(crate) fn system_clock_ms() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        // `Ok(span)` is the time since 1970; its whole milliseconds become the count.
        Ok(span) => return i64::try_from(span.as_millis()).unwrap_or(i64::MAX),
        // Before 1970 the span is how far before, answered as a negative count.
        Err(error) => {
            return -i64::try_from(error.duration().as_millis()).unwrap_or(i64::MAX);
        }
    }
}

/// Read the account's mvm cache folder.
/// What:
///     `fn cache_dir() -> Option<PathBuf>` answers `$XDG_CACHE_HOME/mvm` when that variable holds an absolute path,
///     else `$HOME/.cache/mvm`,
///     and nothing when HOME is unset.
///     Its sibling `price_lists_dir` joins the dated copies onto it.
/// Why:
///     Both kept folders live under it and the kept line prints its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cacheDir() {
///   const home = homedir();
///   const xdg = process.env.XDG_CACHE_HOME ?? '';
///   return join(isAbsolute(xdg) ? xdg : join(home, '.cache'), 'mvm');
/// }
/// ```
pub(crate) fn cache_dir() -> Option<PathBuf> {
    let home_text: String = env::var("HOME").ok()?;
    // What: the XDG cache folder when it is an absolute path.
    // Why:  the XDG rules ignore a relative value and fall back to the home folder.
    //
    // In TS you'd write (pseudocode):
    // const xdg = process.env.XDG_CACHE_HOME ?? '';
    let xdg_cache: String = env::var("XDG_CACHE_HOME").unwrap_or_default();
    let base: PathBuf = if xdg_cache.starts_with('/') {
        PathBuf::from(xdg_cache)
    } else {
        PathBuf::from(home_text).join(".cache")
    };
    return Some(base.join("mvm"));
}

/// Read the folder holding dated price copies.
/// What:
///     `fn price_lists_dir(cache: &Path) -> PathBuf` answers `MVM_PRICE_LISTS_DIR` when it names
///     a non-empty trimmed folder,
///     else `price-lists` under the cache folder.
///     Its sibling `cache_dir` holds the cache folder it falls back to.
/// Why:
///     Today's program moves the dated copies with that variable for tests and throwaway homes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function priceListsDir() {
///   const override = (process.env.MVM_PRICE_LISTS_DIR ?? '').trim();
///   return override !== '' ? override : join(CACHE_DIR, 'price-lists');
/// }
/// ```
pub(crate) fn price_lists_dir(cache: &Path) -> PathBuf {
    let override_text: String = env::var(PRICE_LISTS_DIR_ENV).unwrap_or_default();
    let trimmed: &str = override_text.trim();
    if !trimmed.is_empty() {
        return PathBuf::from(trimmed);
    }
    return cache.join(PRICE_LISTS_DIR_NAME);
}

/// Environment variable moving the dated price-list folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRICE_LISTS_DIR_ENV = 'MVM_PRICE_LISTS_DIR';
/// ```
pub(crate) const PRICE_LISTS_DIR_ENV: &str = "MVM_PRICE_LISTS_DIR";

/// Folder under the cache folder that holds dated price copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRICE_LISTS_DIR_NAME = 'price-lists';
/// ```
pub(crate) const PRICE_LISTS_DIR_NAME: &str = "price-lists";
