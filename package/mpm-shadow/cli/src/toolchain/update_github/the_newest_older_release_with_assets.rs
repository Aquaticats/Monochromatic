//! What:
//! The fallback that answers with the newest older release which carries an asset for the platforms this resolver
//! records,
//! when the newest release carries no asset at all.
//! Why:
//! A publisher that creates its GitHub release before its binaries leaves `releases/latest` naming a release with no
//! file and every lookup of the tool failing until it attaches them,
//! which watchexec `v2.9.0` did after its macOS job was cancelled
//! (`doc/troubleshooting/watchexec-2.9.0-release-carries-no-assets.md`).
//! The owner chose the fallback on 2026-12-11
//! (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`),
//! with three limits this file keeps:
//! a request that names a version never reaches it,
//! because a pin names the release the caller asked for;
//! only a release that carries no asset at all is walked past,
//! because a release whose names this resolver cannot read is another defect and its own error says so,
//! and a release whose asset list could not be read fails the lookup instead of being counted as empty,
//! because nothing in that answer says it carries no file;
//! and every release the scan walks past is named in the warning it answers with,
//! because a publisher that renamed its assets looks exactly like one that published before them.
//! The list,
//! its page bounds and the rule that skips a draft or a prerelease live in `releases`;
//! the version a prefixed tag carries lives in `tag_names`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function newestOlderReleaseWithAssets(ctx, declaration, repo, tagPrefix, releaseWithNoAsset): { release: Release; skipped: string[] }
//! export function warningAboutTheFallback(repo: string, skipped: string[], tag: string, version: string): string
//! ```

/// Imports `Value` from `serde_json`,
/// the release object as the API answers it.
use serde_json::Value;

/// Imports the bundle of seams every resolver receives.
use super::super::context::Context;
/// Imports the model types the resolution is built from.
use super::super::model::Declaration;
/// Imports the asset chooser,
/// which says whether a release names a program for a platform.
use super::super::update_github_assets::pick_asset;
/// Imports the platforms a resolution records,
/// the error type and the field reader.
use super::super::update_resolve::{
    LINUX_PLATFORMS,
    ResolveError,
    text_at,
};
/// Imports the release list,
/// its bounds,
/// the rule that skips a draft or a prerelease,
/// and the reader that fails on an asset list it cannot read.
use super::releases::{
    RELEASE_SEARCH_PAGES,
    RELEASES_PER_PAGE,
    a_draft_or_a_prerelease,
    a_page_of_the_release_list,
    assets_of_release,
};
/// Imports the version a tag carries after a program's prefix.
use super::tag_names::version_after_prefix;
/// Imports the version comparison,
/// because a repository that tags several programs orders its releases by creation and not by version.
use crate::version::compare_versions;

/// What:
/// A release published with no file at all says this,
/// where one whose names this resolver cannot read says the other sentence
/// and one whose asset list cannot be read fails the lookup instead.
/// Why:
/// The three are different defects:
/// the first is a release published before its binaries,
/// the second one whose assets this resolver cannot read,
/// and the third an answer that says nothing about the files a release carries.
const LISTS_NO_RELEASE_ASSET_AT_ALL: &str = "lists no release asset at all";

/// What:
/// A release that carries files but none for a platform this resolver records says this.
/// Why:
/// It is the reason the scan walks past such a release,
/// and a warning that named the tag alone would say nothing about why it is not the answer.
const NO_ASSET_FOR_THE_PLATFORMS: &str = "carries no asset for the platforms looked for";

/// What:
/// The release the fallback found,
/// and the sentence about every release it walked past on the way.
/// Why:
/// The caller builds one warning from the skips and the version it resolved,
/// so both travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AFallback = { release: Release; skipped: string[] };
/// ```
pub(super) struct AFallback {
    /// What:
    /// the newest older release that carries an asset for a platform this resolver records.
    /// Why:
    /// The resolution above is built from it exactly as it would be from `releases/latest`.
    pub(super) release: Value,
    /// What:
    /// what the scan found wrong with each release it walked past,
    /// the release the caller started from first.
    /// Why:
    /// The warning names them,
    /// so a person can see that the newest release was skipped and why.
    pub(super) skipped: Vec<String>,
}

/// What:
/// The newest older release of `repo` that carries an asset for at least one platform this resolver records,
/// together with the sentence about every release older than `release_with_no_asset` that carries none.
/// Why:
/// `release_with_no_asset` is the release `releases/latest` answered with (or the highest version of one program,
/// for a plan entry that names a `tagPrefix`),
/// and the answer is the newest release older than it,
/// so the tool moves to the newest version a publisher did publish files for rather than stay where it is.
/// A release that is a draft or a prerelease is not a release a lookup answers with at all,
/// and a release of another program is passed over by the `tagPrefix` rule;
/// neither is named in the warning,
/// because neither was skipped for want of a file.
/// A release whose asset list cannot be read fails the lookup naming that release,
/// because the scan cannot tell it from one that carries files and an older version chosen past it would be a guess.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function newestOlderReleaseWithAssets(ctx, declaration, repo, tagPrefix, releaseWithNoAsset) {
///   let skipped = [`${releaseWithNoAsset} lists no release asset at all`];
///   const ceiling = tagPrefix === undefined ? undefined : versionAfterPrefix(releaseWithNoAsset, tagPrefix);
///   let reachedSelectedTag = false;
///   let best;
///   for (const page of pages()) {
///     for (const release of page) {
///       if (isDraftOrPrerelease(release)) continue;
///       if (release.tag === releaseWithNoAsset) { reachedSelectedTag = true; continue; }
///       if (tagPrefix === undefined && !reachedSelectedTag) continue;
///       const version = tagPrefix === undefined ? undefined : versionAfterPrefix(release.tag, tagPrefix);
///       if (tagPrefix !== undefined && (version === undefined || compareVersions(version, ceiling) >= 0)) continue;
///       const reason = reasonItCannotAnswer(release);
///       if (reason !== undefined) { skipped.push(`${release.tag} ${reason}`); continue; }
///       if (tagPrefix === undefined) return { release, skipped };
///       if (best === undefined || compareVersions(version, best.version) > 0) best = { release, version };
///     }
///   }
///   if (best !== undefined) return { release: best.release, skipped };
///   if (tagPrefix === undefined && !reachedSelectedTag) throw new ResolveError("could not establish release order");
///   throw new ResolveError(`github.com/${repo} has no release that carries an asset for the platforms looked for: ${list(skipped)}`);
/// }
/// ```
pub(super) fn newest_older_release_with_assets(
    ctx: &Context,
    declaration: &Declaration,
    repo: &str,
    tag_prefix: Option<&str>,
    release_with_no_asset: &str,
) -> Result<AFallback, ResolveError> {
    // What: the release the caller started from, already known to carry no file.
    // Why: its tag opens the list of skips, so the warning names the release a person has to read about first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const skipped = [`${releaseWithNoAsset} lists no release asset at all`];
    // ```
    let mut skipped: Vec<String> = vec![format!(
        "{release_with_no_asset} {LISTS_NO_RELEASE_ASSET_AT_ALL}"
    )];
    // What: the highest version that can answer, and the release it belongs to, for a plan entry that names a prefix.
    // Why: such a repository orders its releases by creation, so the first release that can answer is not
    //  necessarily the newest version; every page is read and the highest version kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let best: { version: string; release: Release } | undefined = undefined;
    // ```
    let mut best: Option<(String, Value)> = None;
    // What: whether the search ended at its page cap rather than at a short page.
    // Why: the error says so, because a release with files may sit on a page nobody read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stoppedAtCap = false;
    // ```
    let mut stopped_at_cap: bool = false;
    // The two requests can see different lists. The selected tag fixes the starting position for an ordinary
    // lookup. A prefixed lookup orders releases by version instead, so even a backport listed first can answer.
    let mut reached_selected_tag = false;
    let ceiling = match tag_prefix {
        Some(prefix) => version_after_prefix(release_with_no_asset, prefix),
        None => None,
    };
    for page in 1..=RELEASE_SEARCH_PAGES {
        let releases: Vec<Value> = a_page_of_the_release_list(ctx, repo, page)?;
        for release in &releases {
            if a_draft_or_a_prerelease(release) {
                continue;
            }
            let Some(tag) = text_at(release, &["tag_name"]) else {
                continue;
            };
            if tag == release_with_no_asset {
                reached_selected_tag = true;
                continue;
            }
            // What: the version below the selected program's version, or `None` for an unprefixed lookup.
            // Why: the prefix rule is the same one the latest-release search uses, so a fallback never answers with
            //  a release the plan entry did not ask for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const version = tagPrefix === undefined ? undefined : versionAfterPrefix(release.tag, tagPrefix);
            // if (tagPrefix === undefined && !reachedSelectedTag) continue;
            // if (tagPrefix !== undefined && (version === undefined || compareVersions(version, ceiling) >= 0)) continue;
            // ```
            let version_of_the_program: Option<&str> = match (tag_prefix, ceiling) {
                (Some(prefix), Some(limit)) => {
                    let Some(version) = version_after_prefix(tag, prefix) else {
                        continue;
                    };
                    if !compare_versions(version, limit).is_lt() {
                        continue;
                    }
                    Some(version)
                }
                (None, _) if reached_selected_tag => None,
                _ => continue,
            };
            // What: the reason this release cannot answer, when it has one; a failure when its asset list could not be read.
            // Why: a list that cannot be read is no evidence that the release carries nothing, so the scan stops rather
            //  than walk to a still older version.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reason = reasonItCannotAnswer(release);  // throws when the answer's asset list cannot be read
            // ```
            if let Some(reason) = reason_it_cannot_answer(declaration, repo, tag, release)? {
                skipped.push(format!("{tag} {reason}"));
                continue;
            }
            let Some(version) = version_of_the_program else {
                // What: the answer for a plan entry that names no prefix.
                // Why: after reaching the selected tag, the first matching release is the next one in list order.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { release, skipped };
                // ```
                return Ok(AFallback {
                    release: release.clone(),
                    skipped,
                });
            };
            let is_higher: bool = match &best {
                Some((kept, _)) => compare_versions(version, kept).is_gt(),
                None => true,
            };
            if is_higher {
                best = Some((version.to_string(), release.clone()));
            }
        }
        if releases.len() < RELEASES_PER_PAGE {
            break;
        }
        stopped_at_cap = page == RELEASE_SEARCH_PAGES;
    }
    if let Some((_, release)) = best {
        return Ok(AFallback {
            release,
            skipped,
        });
    }
    // What: the failure, naming every release that was walked past and, when it applies, the page cap that ended the
    //  search.
    // Why: a person has to be able to tell a publisher that published no files at all from a search that stopped too
    //  early, and only the second is worth re-running.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new ResolveError(`github.com/${repo} has no release that carries an asset for the platforms looked for: ${list(skipped)}${cap}`);
    // ```
    let mut message = if tag_prefix.is_none() && !reached_selected_tag {
        format!(
            "github.com/{repo} {release_with_no_asset} {LISTS_NO_RELEASE_ASSET_AT_ALL} and was absent from the non-draft, non-prerelease list searched, so the lookup could not establish which releases were older. Retry after the publisher finishes updating the releases"
        )
    } else {
        format!(
            "github.com/{repo} has no release that carries an asset for the platforms looked for: {}",
            joined_as_a_list(&skipped)
        )
    };
    if stopped_at_cap {
        message.push_str(&format!(
            "; the search stopped at its cap of {RELEASE_SEARCH_PAGES} pages ({} releases), so older releases were not looked at",
            RELEASE_SEARCH_PAGES as usize * RELEASES_PER_PAGE
        ));
    }
    return Err(ResolveError::Failed(message));
}

/// What:
/// `Some(reason)` when `release` carries no asset this resolver could record for any platform,
/// `None` when it carries one,
/// or the failure naming a release whose asset list could not be read.
/// Why:
/// The scan has to tell four shapes apart:
/// a release with no asset at all (a release published before its binaries),
/// one whose assets name no platform this resolver records (names it cannot read),
/// one that can answer,
/// and an answer that carries no readable list (the lookup cannot tell what the release has).
/// A tie between two equally good assets counts as an answer:
/// the release does carry a program for the platform,
/// and the resolution built from it then fails naming both candidates,
/// which is the defect to read rather than a reason to walk on to an older version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reasonItCannotAnswer(release): string | undefined  // throws when assetsOfRelease cannot read the list
/// ```
fn reason_it_cannot_answer(
    declaration: &Declaration,
    repo: &str,
    tag: &str,
    release: &Value,
) -> Result<Option<String>, ResolveError> {
    // What: the release's asset list, or the failure that ends the lookup when it could not be read.
    // Why: an absent, null or non-list field is not the empty list a release published before its binaries carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const assets = assetsOfRelease(repo, tag, release);
    // ```
    let assets: &[Value] = assets_of_release(repo, tag, release)?;
    if assets.is_empty() {
        return Ok(Some(LISTS_NO_RELEASE_ASSET_AT_ALL.to_string()));
    }
    for platform in LINUX_PLATFORMS {
        if !matches!(
            pick_asset(
                assets,
                platform,
                declaration.options.asset.as_deref(),
                repo,
                tag
            ),
            Ok(None)
        ) {
            return Ok(None);
        }
    }
    return Ok(Some(NO_ASSET_FOR_THE_PLATFORMS.to_string()));
}

/// What:
/// The one warning the fallback answers with:
/// the line the crate's notice writer puts on standard error,
/// naming every release the scan walked past and the release it answers with.
/// Why:
/// A fallback is not a failure and must not read as one,
/// but a run that locks an older version than the newest release has to say so:
/// the publisher may have renamed its assets,
/// and then the answer silently stops moving.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function warningAboutTheFallback(repo, skipped, tag, version): string
/// ```
pub(super) fn warning_about_the_fallback(
    repo: &str,
    skipped: &[String],
    tag: &str,
    version: &str,
) -> String {
    return format!(
        "mpm-shadow: warning: github.com/{repo} {}; the newest older release that carries an asset for the platforms looked for is {tag}, so that is the release this lookup answers with (version {version})",
        joined_as_a_list(skipped)
    );
}

/// What:
/// The items as one English list:
/// `a`,
/// `a and b`,
/// `a, b and c`.
/// Why:
/// The warning and the failure both name a run of skipped releases,
/// and a list with a comma before every `and` reads as a different sentence from the one this crate writes elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinedAsAList(items: string[]): string { return items.length < 2 ? (items[0] ?? '') : `${items.slice(0, -1).join(', ')} and ${items.at(-1)}`; }
/// ```
fn joined_as_a_list(items: &[String]) -> String {
    let Some((last, rest)) = items.split_last() else {
        return String::new();
    };
    if rest.is_empty() {
        return last.clone();
    }
    return format!("{} and {last}", rest.join(", "));
}
