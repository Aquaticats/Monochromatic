//! What:
//! The release objects of a GitHub repository,
//! asked for at api.github.com:
//! the latest release,
//! one page of the release list,
//! the release of one tag,
//! the asset list of a release object,
//! one asset of a release by its name,
//! and the SHA-256 a lock records for that asset.
//! Why:
//! Every request that returns a release object is built here,
//! as is the one that fetches an asset's bytes,
//! beside the tag rules that choose among a repository's releases (`tag_names`)
//! and the fallback that walks past a release with no asset (`the_newest_older_release_with_assets`).
//! The resolver above all three reads release objects
//! and builds no request of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function apiHeaders(ctx: Context): [string, string][]
//! export function aPageOfTheReleaseList(ctx: Context, repo: string, page: number): Release[]
//! export function aDraftOrAPrerelease(release: Release): boolean
//! export function releaseByTag(ctx: Context, repo: string, tag: string): Release
//! export function findAsset(release: Release, name: string): Asset | undefined
//! export function assetDigest(ctx: Context, asset: Asset, url: string): string
//! ```
/// Imports `Value` from `serde_json`,
/// the release object as the API answers it.
use serde_json::Value;

/// Imports the bundle of seams every resolver receives.
use super::super::context::Context;
/// Imports the shared resolver helpers.
use super::super::update_resolve::{
    ResolveError,
    get_json,
    hash_download,
    text_at,
};

/// How many releases one page of the release list holds.
pub(in crate::toolchain) const RELEASES_PER_PAGE: usize = 100;

/// How many pages of the release list a search reads before it gives up.
pub(in crate::toolchain) const RELEASE_SEARCH_PAGES: u32 = 10;

/// The headers for api.github.com:
/// JSON,
/// the API version and the token when there is one.
pub fn api_headers(ctx: &Context) -> Vec<(String, String)> {
    let mut headers: Vec<(String, String)> = vec![
        (
            "accept".to_string(),
            "application/vnd.github+json".to_string(),
        ),
        ("x-github-api-version".to_string(), "2022-11-28".to_string()),
    ];
    if let Some(token) = ctx.github_token() {
        headers.push(("authorization".to_string(), format!("Bearer {token}")));
    }
    return headers;
}

/// The latest release object of a repository:
/// `releases/latest`,
/// or the first of `releases?per_page=1` when the repository publishes only prereleases.
pub(super) fn latest_release(
    ctx: &Context,
    repo: &str,
) -> Result<Value, ResolveError> {
    let headers: Vec<(String, String)> = api_headers(ctx);
    let latest_url: String = format!("https://api.github.com/repos/{repo}/releases/latest");
    if let Ok(release) = get_json(ctx, &latest_url, &headers) {
        return Ok(release);
    }
    let list_url: String = format!("https://api.github.com/repos/{repo}/releases?per_page=1");
    let list: Value = get_json(ctx, &list_url, &headers)?;
    let first: Option<&Value> = match list.as_array() {
        Some(releases) => releases.first(),
        None => None,
    };
    return match first {
        Some(release) => Ok(release.clone()),
        None => Err(ResolveError::Failed(format!(
            "{list_url}: the repository has no releases"
        ))),
    };
}

/// What:
/// One page of the repository's releases,
/// newest first,
/// as api.github.com answers it.
/// Why:
/// Two searches walk this list:
/// the tag rules that pick one program's highest version (`tag_names`)
/// and the fallback for a newest release that carries no asset (`the_newest_older_release_with_assets`).
/// Both stop at the same page bounds,
/// so the request and its bounds live in this one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aPageOfTheReleaseList(ctx: Context, repo: string, page: number): Release[]
/// ```
pub(super) fn a_page_of_the_release_list(
    ctx: &Context,
    repo: &str,
    page: u32,
) -> Result<Vec<Value>, ResolveError> {
    let url: String = format!(
        "https://api.github.com/repos/{repo}/releases?per_page={RELEASES_PER_PAGE}&page={page}"
    );
    // One page of release descriptions and asset records can approach a megabyte.
    // Only the list asks for compression. Archive hashes cover the original download bytes.
    let mut headers = api_headers(ctx);
    headers.push(("accept-encoding".to_string(), "gzip".to_string()));
    let list: Value = get_json(ctx, &url, &headers)?;
    return match list {
        Value::Array(releases) => Ok(releases),
        _ => Err(ResolveError::Failed(format!(
            "{url}: the answer is not a list of releases"
        ))),
    };
}

/// What:
/// The `assets` list of one release object,
/// or the failure naming a release object whose asset list this lookup cannot read.
/// Why:
/// An answer without a readable list says nothing about the files a release carries,
/// and reading it as an empty list would let the fallback walk past a release that may carry the archives asked
/// for and lock an older version as though the publisher had explicitly listed none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assetsOfRelease(repo: string, tag: string, release: Release): Asset[]  // throws when assets is missing, null or not a list
/// ```
pub(super) fn assets_of_release<'a>(
    repo: &str,
    tag: &str,
    release: &'a Value,
) -> Result<&'a [Value], ResolveError> {
    // What: the `assets` field as a list, or a failure that names the release and the field.
    // Why: the fallback is limited to a release that lists no file, and this shape is no evidence of that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const assets = release.assets;
    // if (!Array.isArray(assets)) throw new Error(`${repo} ${tag}: ...`);
    // return assets;
    // ```
    return match release.get("assets").and_then(Value::as_array) {
        Some(assets) => Ok(assets.as_slice()),
        None => Err(ResolveError::Failed(format!(
            "github.com/{repo} {tag}: the release answer's asset list could not be read (its \"assets\" field is missing, null or not a list), so this lookup cannot tell whether the release carries an archive for a platform, and it is not read as a release that lists no assets; retry when api.github.com answers a release object whose \"assets\" is a list"
        ))),
    };
}

/// What:
/// Whether `release` is a draft or a prerelease,
/// which no lookup answers with unless nothing else is left.
/// Why:
/// Both searches over the release list skip these two kinds,
/// and a rule stated twice would drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aDraftOrAPrerelease(release: Release): boolean
/// ```
pub(super) fn a_draft_or_a_prerelease(release: &Value) -> bool {
    let draft: bool = release
        .get("draft")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let prerelease: bool = release
        .get("prerelease")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    return draft || prerelease;
}

/// The asset of `release` with exactly this name,
/// or `None`.
pub fn find_asset<'a>(
    release: &'a Value,
    name: &str,
) -> Option<&'a Value> {
    let assets: &[Value] = release
        .get("assets")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    for asset in assets {
        if text_at(asset, &["name"]) == Some(name) {
            return Some(asset);
        }
    }
    return None;
}

/// One URL path segment:
/// every byte outside the unreserved set is percent-encoded.
/// Why:
/// A git tag may hold `#`,
/// `?`,
/// `%` and `+`;
/// left as they are,
/// they end the path at a fragment,
/// start a query or spell another character,
/// so the request would name a different release or none.
fn encode_path_segment(text: &str) -> String {
    let mut encoded: String = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    return encoded;
}

/// The release object of one tag of a repository.
pub fn release_by_tag(
    ctx: &Context,
    repo: &str,
    tag: &str,
) -> Result<Value, ResolveError> {
    let url: String = format!(
        "https://api.github.com/repos/{repo}/releases/tags/{}",
        encode_path_segment(tag)
    );
    return get_json(ctx, &url, &api_headers(ctx));
}

/// SHA-256 of a release asset:
/// the `sha256:` digest GitHub reports,
/// or the hash of the downloaded file.
/// Why:
/// GitHub may report a digest of another algorithm (or none),
/// and recording that text as the SHA-256 would write a lock row that can never verify.
pub fn asset_digest(
    ctx: &Context,
    asset: &Value,
    url: &str,
) -> Result<String, ResolveError> {
    if let Some(sha256) = asset
        .get("digest")
        .and_then(Value::as_str)
        .and_then(|digest| return digest.strip_prefix("sha256:"))
    {
        return Ok(sha256.to_string());
    }
    return hash_download(ctx, url);
}
