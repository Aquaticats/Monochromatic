//! What:
//! Which tag answers a request:
//! the range as written and with a `v` in front,
//! the same two after the `tagPrefix` of the program a plan entry names.
//! Why:
//! One repository can tag the releases of several programs,
//! and the release list is ordered by creation rather than by version,
//! so the tag is chosen by rules of its own,
//! apart from the requests that fetch a release object.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function versionAfterPrefix(tag: string, prefix: string): string | undefined
//! function releaseOfRange(ctx: Context, repo: string, range: string): Release
//! function releaseOfPrefixedRange(ctx: Context, repo: string, prefix: string, range: string): Release
//! ```
/// Imports `Value` from `serde_json`,
/// the release object as the API answers it.
use serde_json::Value;

/// Imports the bundle of seams every resolver receives.
use super::super::context::Context;
/// Imports the error returned by the GitHub API.
use super::super::update_resolve::ResolveError;
/// Imports the release of one tag.
use super::releases::release_by_tag;
/// Imports the whole-version test.
use crate::version::is_whole_version;

/// What:
/// The version in `tag` after `prefix`,
/// without a leading `v`,
/// when everything after the prefix is one whole version (`1.2.3`,
/// `1.2.3-rc.1`);
/// a `v` in front of it counts only when the prefix has not spelled the `v` out itself.
/// Why:
/// The prefix must not match a tag of a longer program name that shares it:
/// with the prefix `tool-`,
/// the tag `tool-2-v1.0.0` belongs to a program called `tool-2` and its tail is not a version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function versionAfterPrefix(tag: string, prefix: string): string | undefined
/// ```
pub(super) fn version_after_prefix<'a>(
    tag: &'a str,
    prefix: &str,
) -> Option<&'a str> {
    let rest: &str = tag.strip_prefix(prefix)?;
    let version: &str = if prefix.ends_with('v') {
        rest
    } else {
        rest.strip_prefix('v').unwrap_or(rest)
    };
    if is_whole_version(version) {
        return Some(version);
    }
    return None;
}

/// The release of a wanted version of the program a prefix names:
/// the prefix and the range as written,
/// then the prefix and `v` and the range (unless the prefix already ends in `v`).
pub(super) fn release_of_prefixed_range(
    ctx: &Context,
    repo: &str,
    prefix: &str,
    range: &str,
) -> Result<Value, ResolveError> {
    return match release_by_tag(ctx, repo, &format!("{prefix}{range}")) {
        Ok(release) => Ok(release),
        // A prefix that already ends in `v` has spelled the `v` out.
        Err(first) if prefix.ends_with('v') => Err(first),
        Err(first) => match release_by_tag(ctx, repo, &format!("{prefix}v{range}")) {
            Ok(release) => Ok(release),
            Err(_) => Err(first),
        },
    };
}

/// The release of a wanted tag:
/// the range as written,
/// then with a `v` in front (people write `0.64.3` for the tag `v0.64.3`).
pub(super) fn release_of_range(
    ctx: &Context,
    repo: &str,
    range: &str,
) -> Result<Value, ResolveError> {
    return match release_by_tag(ctx, repo, range) {
        Ok(release) => Ok(release),
        Err(first) => match release_by_tag(ctx, repo, &format!("v{range}")) {
            Ok(release) => Ok(release),
            Err(_) => Err(first),
        },
    };
}
