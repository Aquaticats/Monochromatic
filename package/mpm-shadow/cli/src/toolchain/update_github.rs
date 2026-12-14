//! What:
//! The generic GitHub release resolver for `github:<owner>/<repo>` requests:
//! the newest release (or the release of the wanted tag),
//! for every Linux platform the asset chosen by the usual OS and architecture naming convention,
//! and,
//! when the newest release carries no file at all,
//! the newest older release that does.
//! Why:
//! The request names the repository,
//! so nothing is learned from a previous lock row.
//! A repository whose asset names are ambiguous (two programs in one release) gets an `asset` hint in its plan entry,
//! and the resolver fails naming the candidates rather than guess.
//! The release and tag lookups are one file each,
//! named for what each holds:
//! the release objects asked for at api.github.com (`releases`),
//! the tags a request names (`tag_names`),
//! the selected prefixes that share one list walk (`the_release_lists_for_one_update`)
//! and the fallback for a release published before its binaries (`the_newest_older_release_with_assets`).
//! This file holds the resolver itself and the `asset` pattern it honours.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // update-github.ts
//! export function resolveGithub(ctx: Context, declaration: Declaration, repo: string, wanted?: string): Resolution
//! export function globMatches(pattern: string, name: string): boolean
//! export * from './update_github/releases.ts';
//! export * from './update_github/tag_names.ts';
//! export * from './update_github/the_release_lists_for_one_update.ts';
//! export * from './update_github/the_newest_older_release_with_assets.ts';
//! ```
/// Imports `Value` from `serde_json`.
use serde_json::Value;

/// Imports the bundle of seams every resolver receives.
use super::context::Context;
/// Imports the model types the resolver builds.
use super::model::{
    Artifact,
    Declaration,
};
/// Imports the version normalizer shared with `list`.
use super::parse_output::normalize_version;
/// Imports the asset chooser.
use super::update_github_assets::pick_asset;
/// Imports the shared resolver helpers.
use super::update_resolve::{
    LINUX_PLATFORMS,
    Resolution,
    ResolveError,
    text_at,
};

/// The release objects,
/// asked for at api.github.com.
mod releases;
/// The tags a request names.
mod tag_names;
/// The fallback for a newest release that carries no file.
mod the_newest_older_release_with_assets;
/// The shared list walks of a single first pass.
mod the_release_lists_for_one_update;

/// Imports the asset list reader,
/// which fails on an answer whose list could not be read.
use self::releases::assets_of_release;
/// Imports the release lookups this file chooses between.
use self::releases::latest_release;
/// Re-exports the bounds of the release-list searches,
/// which their tests state alone.
#[cfg(test)]
pub(in crate::toolchain) use self::releases::{
    RELEASE_SEARCH_PAGES,
    RELEASES_PER_PAGE,
};
/// Re-exports the requests for a repository's latest release,
/// one page of its release list,
/// the release of one tag,
/// one release's asset list,
/// one asset of a release and that asset's SHA-256.
pub use self::releases::{
    api_headers,
    asset_digest,
    find_asset,
    release_by_tag,
};
/// Imports the tag rules this file chooses between.
use self::tag_names::{
    release_of_prefixed_range,
    release_of_range,
    version_after_prefix,
};
/// Imports the fallback a newest release with no file is answered by.
use self::the_newest_older_release_with_assets::{
    newest_older_release_with_assets,
    warning_about_the_fallback,
};
/// Shares the selection only with the update that owns the lookups.
pub(in crate::toolchain) use self::the_release_lists_for_one_update::ReleaseLists;

/// What:
/// Whether `name` matches `pattern`,
/// where `*` matches any run of characters (including none) and every other character matches itself.
/// Why:
/// The `asset` option selects among several assets of one release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function globMatches(pattern: string, name: string): boolean
/// ```
pub fn glob_matches(
    pattern: &str,
    name: &str,
) -> bool {
    let parts: Vec<&str> = pattern.split('*').collect();
    if parts.len() == 1 {
        return name == pattern;
    }
    let first: &str = parts[0];
    let last: &str = parts[parts.len() - 1];
    if name.len() < first.len() + last.len() || !name.starts_with(first) || !name.ends_with(last) {
        return false;
    }
    let mut cursor: usize = first.len();
    for middle in &parts[1..parts.len() - 1] {
        match name[cursor..].find(middle) {
            Some(at) => cursor += at + middle.len(),
            None => return false,
        }
    }
    return cursor <= name.len() - last.len();
}

/// What:
/// Resolves a GitHub-hosted tool from its repository alone.
/// Why:
/// The version is the release tag without its `v` or `name-v` prefix;
/// each Linux platform's asset is chosen by name;
/// a platform with no matching asset is left out (and fails at `install` with a message naming it),
/// and a release that matches no platform at all is an error,
/// which says whether the release lists no asset at all
/// or lists assets none of which names a platform:
/// a release published before its binaries and one that renames them are different defects.
/// An answer whose asset list could not be read is an invalid answer and fails the lookup naming the release,
/// because it is no evidence that the release lists no assets.
/// A release that carries no asset at all and a request that names no version are answered by the newest older release
/// that carries one,
/// and the warning naming every release the fallback walked past goes to standard error
/// (`the_newest_older_release_with_assets`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function resolveGithub(ctx: Context, declaration: Declaration, repo: string, wanted?: string): Resolution
/// ```
#[cfg(test)]
pub fn resolve_github(
    ctx: &Context,
    declaration: &Declaration,
    repo: &str,
    wanted: Option<&str>,
) -> Result<Resolution, ResolveError> {
    return resolve_github_for_update(ctx, declaration, repo, wanted, &mut ReleaseLists::default());
}

/// Writes the warnings for this tool in plan order even when its release came from a shared page.
pub(in crate::toolchain) fn resolve_github_for_update(
    ctx: &Context,
    declaration: &Declaration,
    repo: &str,
    wanted: Option<&str>,
    lists: &mut ReleaseLists,
) -> Result<Resolution, ResolveError> {
    let (resolution, warnings): (Resolution, Vec<String>) =
        resolution_and_warnings(ctx, declaration, repo, wanted, lists)?;
    // What: every warning the resolution owes a person, through the crate's notice writer.
    // Why: a fallback answers with a version older than the newest release, and a run that does that silently would stop
    //  moving for good once a publisher renames its assets; the writer drops a refused write rather than ending a run
    //  that resolved every tool.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const warning of warnings) say(warning);
    // ```
    for warning in &warnings {
        crate::notices::say(warning);
    }
    return Ok(resolution);
}

/// What:
/// The resolution and the warning lines it owes a person.
/// Why:
/// The resolver is the only place that knows which release it walked past,
/// and the verb that prints the warning is not;
/// answering with both keeps the text in a value a control reads,
/// where `resolve_github` hands it to the notice writer and returns the resolution alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function resolveGithubWithItsWarnings(ctx, declaration, repo, wanted): { resolution: Resolution; warnings: string[] }
/// ```
#[cfg(test)]
pub(in crate::toolchain) fn resolve_github_with_its_warnings(
    ctx: &Context,
    declaration: &Declaration,
    repo: &str,
    wanted: Option<&str>,
) -> Result<(Resolution, Vec<String>), ResolveError> {
    return resolution_and_warnings(ctx, declaration, repo, wanted, &mut ReleaseLists::default());
}

/// Checks the repository before any shared lookup.
/// Only a latest request with a prefix reads the shared list.
fn resolution_and_warnings(
    ctx: &Context,
    declaration: &Declaration,
    repo: &str,
    wanted: Option<&str>,
    lists: &mut ReleaseLists,
) -> Result<(Resolution, Vec<String>), ResolveError> {
    if repo.split('/').count() != 2 || repo.contains(char::is_whitespace) || repo.contains("..") {
        return Err(ResolveError::Failed(format!(
            "{repo:?} is not a GitHub repository (write github:<owner>/<repo>)"
        )));
    }
    let tag_prefix: Option<&str> = declaration.options.tag_prefix.as_deref();
    let mut release: Value = match (tag_prefix, wanted) {
        (Some(start), Some(range)) => release_of_prefixed_range(ctx, repo, start, range)?,
        (Some(start), None) => lists.latest(ctx, repo, start)?,
        (None, Some(range)) => release_of_range(ctx, repo, range)?,
        (None, None) => latest_release(ctx, repo)?,
    };
    // What: the sentences about the releases the fallback walked past, empty when it did not run.
    // Why: the warning is built once the version is known, because it names that version too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let skipped: string[] = [];
    // ```
    let mut skipped: Vec<String> = Vec::new();
    // What: whether the request may fall back, which its own version pin already answers.
    // Why: the asset list of the selected release is read here, before the fallback runs, because a release object
    //  whose list could not be read must fail the lookup rather than be walked past as an empty one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (wanted === undefined) {
    //   const latestTag = tagOf(repo, release);
    //   const latestAssets = assetsOfRelease(repo, latestTag, release);
    //   if (latestAssets.length === 0) { ...fallback... }
    // }
    // ```
    if wanted.is_none() {
        // The tag is copied out of the release before the fallback replaces it, which the borrow checker sees.
        let selected_tag: &str = tag_of(repo, &release)?;
        let selected_assets: &[Value] = assets_of_release(repo, selected_tag, &release)?;
        // What: the one shape the fallback answers: a real empty asset list on a floating request.
        // Why: a pin that fell back would answer with a version the caller did not ask for, and a list that could not
        //  be read already failed above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (selectedAssets.length === 0) { const fallback = newestOlderReleaseWithAssets(...); release = fallback.release; skipped = fallback.skipped; }
        // ```
        if selected_assets.is_empty() {
            let skipped_tag: String = selected_tag.to_string();
            let fallback =
                newest_older_release_with_assets(ctx, declaration, repo, tag_prefix, &skipped_tag)?;
            release = fallback.release;
            skipped = fallback.skipped;
        }
    }
    let tag: &str = tag_of(repo, &release)?;
    let assets: &[Value] = assets_of_release(repo, tag, &release)?;
    let mut artifacts: Vec<(String, Artifact)> = Vec::new();
    let mut missing: Vec<String> = Vec::new();
    for platform in LINUX_PLATFORMS {
        match pick_asset(
            assets,
            platform,
            declaration.options.asset.as_deref(),
            repo,
            tag,
        )? {
            Some(asset) => {
                let Some(url) = text_at(asset, &["browser_download_url"]) else {
                    return Err(ResolveError::Failed(format!(
                        "a release asset of github.com/{repo} {tag} carries no download URL"
                    )));
                };
                artifacts.push((
                    platform.to_string(),
                    Artifact {
                        url: url.to_string(),
                        sha256: asset_digest(ctx, asset, url)?,
                    },
                ));
            }
            None => missing.push(platform.to_string()),
        }
    }
    if artifacts.is_empty() {
        let platforms: String = missing.join(", ");
        let reason: String = match assets.is_empty() {
            true => format!(
                "github.com/{repo} {tag} lists no release asset at all, so no platform can have one (platforms looked for: {platforms})"
            ),
            false => format!(
                "github.com/{repo} {tag} has no Linux asset (platforms looked for: {platforms})"
            ),
        };
        return Err(ResolveError::Failed(reason));
    }
    let version: String = match tag_prefix {
        Some(start) => match version_after_prefix(tag, start) {
            Some(rest) => normalize_version(rest),
            None => {
                return Err(ResolveError::Failed(format!(
                    "the tag {tag:?} of github.com/{repo} does not continue the tagPrefix {start:?} with a version (such as 1.2.3)"
                )));
            }
        },
        None => normalize_version(tag),
    };
    let warnings: Vec<String> = match skipped.is_empty() {
        true => Vec::new(),
        false => vec![warning_about_the_fallback(repo, &skipped, tag, &version)],
    };
    return Ok((
        Resolution {
            version,
            artifacts,
        },
        warnings,
    ));
}

/// What:
/// The tag a release object carries,
/// or the failure naming a repository that reports none.
/// Why:
/// The resolver reads the tag before and after the fallback replaces the release,
/// and both reads owe the same sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tagOf(repo: string, release: Release): string  // throws on no tag
/// ```
fn tag_of<'a>(
    repo: &str,
    release: &'a Value,
) -> Result<&'a str, ResolveError> {
    return match text_at(release, &["tag_name"]) {
        Some(tag) => Ok(tag),
        None => Err(ResolveError::Failed(format!(
            "github.com/{repo} reports no release tag"
        ))),
    };
}
