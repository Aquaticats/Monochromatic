//! What:
//! One listing each of `pnpm`,
//! `uv` and `bin` per install or list run,
//! kept for every row that asks the same manager the same question.
//! Why:
//! A lock can hold a dozen pnpm rows and dozens of bin-sourced rows,
//! and the manager's listing is the same answer for every row of that manager;
//! so asking it once answers all of them.
//! starting it once per row multiplied the program starts by the row count.
//! The cache belongs to one run and is cleared when that run ends,
//! so a test or a later command reads the manager again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-manager-listings-cached-for-one-run.ts
//! export function cacheTheManagerListingsForThisRun(): { [Symbol.dispose](): void }
//! export function listingOrAsk(key: string, ask: () => Map<string, string>): Map<string, string>
//! ```

/// Imports the interior mutability the one-thread cache needs.
use std::cell::RefCell;
/// Imports the sorted map one listing is held in.
use std::collections::BTreeMap;
/// Imports the path types the key holds.
use std::path::PathBuf;

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;

/// What this run's cached listings are keyed by:
/// the manager,
/// its scope's toolchain root,
/// the account's home,
/// and the bin configuration path,
/// which names the scope's own bin folder.
type ListingKey = (String, PathBuf, PathBuf, PathBuf);

/// What one manager's listing answers:
/// the program name to version map it parsed.
type Listing = BTreeMap<String, String>;

std::thread_local! {
    /// The listings of the run active on this thread,
    /// or nothing outside a run.
    static THE_LISTINGS: RefCell<Option<BTreeMap<ListingKey, Listing>>> =
        const { RefCell::new(None) };
}

/// What:
/// Arms the listing cache for this test thread until the guard drops.
/// Why:
/// One install or list run clears every listing it kept when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cacheTheManagerListingsForThisRun(): ListingsCacheGuard
/// ```
pub(crate) fn cache_the_manager_listings_for_this_run() -> ListingsCacheGuard {
    THE_LISTINGS.with(|listings| {
        *listings.borrow_mut() = Some(BTreeMap::new());
    });
    return ListingsCacheGuard;
}

/// The guard that clears this thread's listing cache when its run ends.
pub(crate) struct ListingsCacheGuard;

/// Clears the listing cache when the run's guard drops.
impl Drop for ListingsCacheGuard {
    /// Puts this thread's listing cache back to none.
    fn drop(&mut self) {
        THE_LISTINGS.with(|listings| {
            *listings.borrow_mut() = None;
        });
    }
}

/// What:
/// The key one manager question is cached under in `ctx`.
/// Why:
/// Two scopes (a checkout and the account's default roots) have different toolchain roots
/// and must never share a manager listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listingKey(ctx: Context, manager: string): [string, string, string, string]
/// ```
pub(super) fn listing_key(
    ctx: &Context,
    manager: &str,
) -> ListingKey {
    return (
        manager.to_string(),
        ctx.scope.toolchain_root.clone(),
        ctx.scope.home.clone(),
        ctx.scope.bin_config_file.clone(),
    );
}

/// What:
/// Drops this run's cached listing of `manager`,
/// so a question asked after its install reads the manager again.
/// Why:
/// An install changes what its manager lists,
/// and the read-back after the install must see the new answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function forgetTheManagerListingOfThisRun(manager: string): void
/// ```
pub(crate) fn forget_the_manager_listing_of_this_run(manager: &str) {
    THE_LISTINGS.with(|listings| {
        if let Some(kept) = listings.borrow_mut().as_mut() {
            kept.retain(|key, _| return key.0 != manager);
        }
    });
}

/// What:
/// The listing this run already asked for under `key`,
/// or the answer of `ask` stored under `key` when it has not been asked.
/// Why:
/// A second row of the same manager in one run reuses the answer
/// instead of starting the manager again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listingOrAsk(key: ListingKey, ask: () => Listing): Listing
/// ```
pub(super) fn listing_or_ask(
    key: ListingKey,
    ask: impl FnOnce() -> Listing,
) -> Listing {
    let cached: Option<Listing> = THE_LISTINGS.with(|listings| {
        return listings
            .borrow()
            .as_ref()
            .and_then(|kept| return kept.get(&key).cloned());
    });
    if let Some(answer) = cached {
        return answer;
    }
    let answer: Listing = ask();
    THE_LISTINGS.with(|listings| {
        if let Some(kept) = listings.borrow_mut().as_mut() {
            kept.insert(key, answer.clone());
        }
    });
    return answer;
}
