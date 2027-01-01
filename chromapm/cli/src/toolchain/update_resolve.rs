//! What:
//! Finding a tool's version and artifacts:
//! the shared types and fetch helpers,
//! and the one switch from a tool's id,
//! request and route to the resolver that answers it.
//! Why:
//! Every npm and PyPI version,
//! first or later,
//! comes from `registry.npmjs.org` and `pypi.org` directly.
//! Crates come from `crates.io`,
//! Rust channels and rustup from `static.rust-lang.org`,
//! Node from `nodejs.org`,
//! Go from `go.dev` and `proxy.golang.org`,
//! Zig from `ziglang.org`,
//! Java from `api.adoptium.net`,
//! the Android command-line tools from `dl.google.com`,
//! conda packages from `api.anaconda.org`,
//! and GitHub-hosted tools from the GitHub API.
//! Every resolver takes an optional wanted version:
//! `None` asks for the newest,
//! `Some` resolves exactly that version (a newly pinned one).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // update-resolve.ts
//! export type Resolution = { version: string; artifacts: [string, Artifact][] };
//! export type ResolveError = { kind: 'notImplemented' | 'failed'; message: string };
//! export function resolveTool(ctx: Context, declaration: Declaration, current?: LockedTool): Resolution
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports `PathBuf` from `std::path`.
use std::path::PathBuf;

/// Imports `Value` from `serde_json`.
use serde_json::Value;

/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports the download size bound from `super::http`.
use super::http::{
    DEFAULT_MAX_DOWNLOAD_BYTES,
    DEFAULT_MAX_GET_BYTES,
    HttpGet,
};
/// Imports the model types the resolvers build.
use super::model::{
    Artifact,
    Declaration,
    LockedTool,
    Origin,
};
/// Imports the check that a version is one plain directory name.
use super::segment::check_version;
/// Imports the prefix selections of this update.
use super::update_github::ReleaseLists;

/// What a resolver found:
/// the version to lock and the artifact rows (empty for tools installed by name and version).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Resolution {
    /// The resolved version.
    pub version: String,
    /// Platform id to artifact,
    /// in the order they are written.
    pub artifacts: Vec<(String, Artifact)>,
}

/// What:
/// Why a resolver gave no answer:
/// the lookup was made and went wrong.
/// Why:
/// A failed lookup stops the whole update before anything is written,
/// and its text names the URL or the field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResolveError = { message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ResolveError {
    /// The lookup failed;
    /// the text names the URL or the field.
    Failed(
        /// What went wrong,
        /// naming the URL or the field.
        String,
    ),
}

/// The methods of `ResolveError`.
impl ResolveError {
    /// The message to show.
    pub fn message(&self) -> &str {
        match self {
            ResolveError::Failed(text) => return text,
        }
    }
}

/// GETs `url` and returns the body text,
/// or a `Failed` error naming the URL (and the status for a non-2xx answer).
pub fn get_text(
    ctx: &Context,
    url: &str,
    headers: &[(String, String)],
) -> Result<String, ResolveError> {
    return read_text(ctx.http, url, headers);
}

/// The registry clients need only the network seam.
/// They use the same status checks and byte limit as the other resolvers.
fn read_text(
    http: &dyn HttpGet,
    url: &str,
    headers: &[(String, String)],
) -> Result<String, ResolveError> {
    let response = match http.get(url, headers, DEFAULT_MAX_GET_BYTES) {
        Ok(answered) => answered,
        Err(error) => return Err(ResolveError::Failed(error.to_string())),
    };
    if !(200..300).contains(&response.status) {
        return Err(ResolveError::Failed(format!(
            "{url}: HTTP {}",
            response.status
        )));
    }
    return Ok(String::from_utf8_lossy_owned(response.body));
}

/// GETs `url` and parses the body as JSON,
/// or a `Failed` error naming the URL.
pub fn get_json(
    ctx: &Context,
    url: &str,
    headers: &[(String, String)],
) -> Result<Value, ResolveError> {
    return registry_json(ctx.http, url, headers);
}

/// Parses a response without borrowing any of the installer's mutable host state.
pub(super) fn registry_json(
    http: &dyn HttpGet,
    url: &str,
    headers: &[(String, String)],
) -> Result<Value, ResolveError> {
    let text: String = read_text(http, url, headers)?;
    return match serde_json::from_str(&text) {
        Ok(value) => Ok(value),
        Err(error) => Err(ResolveError::Failed(format!(
            "{url}: the answer is not JSON: {error}"
        ))),
    };
}

/// The string at `path` inside `value` (`["dist-tags", "latest"]`),
/// or `None`.
pub fn text_at<'a>(
    value: &'a Value,
    path: &[&str],
) -> Option<&'a str> {
    let mut cursor: &Value = value;
    for key in path {
        cursor = cursor.get(*key)?;
    }
    return match cursor.as_str() {
        Some(text) if !text.is_empty() => Some(text),
        _ => None,
    };
}

/// What:
/// The SHA-256 of the file behind `url`,
/// by downloading it to a scratch file and deleting the file afterwards.
/// Why:
/// Some sources (the Android archive,
/// the AWS CLI installer) publish no checksum the update can read,
/// so the lock records the hash of what the update itself downloaded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function hashDownload(ctx: Context, url: string): string
/// ```
pub fn hash_download(
    ctx: &Context,
    url: &str,
) -> Result<String, ResolveError> {
    let scratch: PathBuf = ctx
        .scope
        .toolchain_root
        .join("downloads")
        .join(format!(".update-hash-{}", std::process::id()));
    let result = ctx.http.download(url, &scratch, DEFAULT_MAX_DOWNLOAD_BYTES);
    // Best effort: the file only existed to be hashed.
    let _ = fs::remove_file(&scratch);
    return match result {
        Ok(hash) => Ok(hash),
        Err(error) => Err(ResolveError::Failed(format!(
            "cannot download {url} to hash it: {error}"
        ))),
    };
}

/// What:
/// The four Linux platforms every downloaded Linux tool is recorded for:
/// x64 and arm64,
/// glibc and musl.
/// Why:
/// Resolvers whose source publishes only Linux files loop over this table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINUX_PLATFORMS = ['linux-arm64', 'linux-arm64-musl', 'linux-x64', 'linux-x64-musl'];
/// ```
pub const LINUX_PLATFORMS: [&str; 4] = [
    "linux-arm64",
    "linux-arm64-musl",
    "linux-x64",
    "linux-x64-musl",
];

/// What:
/// The platform id macOS Apple silicon tools are recorded for.
/// Why:
/// Apple targets are arm64 only;
/// an Intel Mac has no platform id here
/// (`AGENTS.md` rule `IMB`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACOS_ARM64_PLATFORM = 'macos-arm64';
/// ```
pub const MACOS_ARM64_PLATFORM: &str = "macos-arm64";

/// What:
/// The platforms a downloaded tool may be recorded for:
/// the four Linux targets and macOS arm64.
/// Why:
/// One table holds the keys a lock artifact map accepts,
/// in the order each resolver writes them,
/// so no resolver writes a platform the decoder refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLATFORMS = [...LINUX_PLATFORMS, MACOS_ARM64_PLATFORM];
/// ```
pub const PLATFORMS: [&str; 5] = [
    "linux-arm64",
    "linux-arm64-musl",
    "linux-x64",
    "linux-x64-musl",
    MACOS_ARM64_PLATFORM,
];

/// Whether a platform id names an ARM 64-bit machine.
pub fn is_arm64(platform: &str) -> bool {
    return platform.contains("arm64");
}

/// Whether a platform id names a musl libc machine.
pub fn is_musl(platform: &str) -> bool {
    return platform.ends_with("-musl");
}

/// Whether a platform id names a macOS machine.
pub fn is_macos(platform: &str) -> bool {
    return platform.starts_with("macos-");
}

/// A resolution that keeps what the lock already holds.
pub fn keep(locked: &LockedTool) -> Resolution {
    return Resolution {
        version: locked.version.clone(),
        artifacts: locked.artifacts.clone(),
    };
}

/// A resolution for a tool installed by name and version,
/// with no artifact rows.
pub fn by_name(version: &str) -> Resolution {
    return Resolution {
        version: version.to_string(),
        artifacts: Vec::new(),
    };
}

/// What:
/// Resolves one tool from its request alone.
/// Why:
/// The lock is derived from the plan,
/// so nothing here reads a previous lock row to learn a repository,
/// a tag shape,
/// an asset or a platform list.
/// The one exception is the shortcut for an exact version:
/// when the lock already holds that very request,
/// its entry is kept without a lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function resolveTool(ctx: Context, declaration: Declaration, current?: LockedTool): Resolution
/// ```
#[cfg(test)]
pub fn resolve_tool(
    ctx: &Context,
    declaration: &Declaration,
    current: Option<&LockedTool>,
) -> Result<Resolution, ResolveError> {
    return resolve_tool_for_update(ctx, declaration, current, &mut ReleaseLists::default());
}

/// Validates the version from every origin,
/// including a shared GitHub release,
/// before it can name a directory.
pub(in crate::toolchain) fn resolve_tool_for_update(
    ctx: &Context,
    declaration: &Declaration,
    current: Option<&LockedTool>,
    lists: &mut ReleaseLists,
) -> Result<Resolution, ResolveError> {
    let resolution: Resolution = resolve_origin(ctx, declaration, current, lists)?;
    return checked_version(declaration, resolution);
}

/// Every first pass and retry must apply the same check before forming an install path.
pub(super) fn checked_version(
    declaration: &Declaration,
    resolution: Resolution,
) -> Result<Resolution, ResolveError> {
    // The version becomes the name of the install directory, and a release tag may hold separators (`release/1.2`).
    if let Err(message) = check_version(&resolution.version) {
        return Err(ResolveError::Failed(format!(
            "{}: {message}",
            declaration.id
        )));
    }
    return Ok(resolution);
}

/// The same exact request already in the lock needs no registry call on either route.
pub(super) fn matching_pin<'a>(
    declaration: &Declaration,
    current: Option<&'a LockedTool>,
) -> Option<&'a LockedTool> {
    if declaration.request.is_exact()
        && let Some(locked) = current
        && locked.declaration.request == declaration.request
    {
        return Some(locked);
    }
    return None;
}

/// What:
/// Puts the rows an exact pin's lock already held back beside the rows its release now gives,
/// in `PLATFORMS` order,
/// keeping the newly resolved digest where both name one platform.
/// Why:
/// A pinned `github:` request resolves its release once so a platform this resolver added later can gain a row,
/// while the rows the lock held before (such as pre-guard `musl` keys) stay,
/// which is what `README.md` promises an exact request keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepOldRowsBesideNewOnes(newRows, oldRows) { return PLATFORMS.flatMap((p) => newRows.find(...p) ?? oldRows.find(...p) ?? []); }
/// ```
fn keep_old_rows_beside_new_ones(
    resolution: Resolution,
    locked: &LockedTool,
) -> Resolution {
    let mut merged: Vec<(String, Artifact)> = Vec::new();
    for platform in PLATFORMS {
        let mut found: Option<Artifact> = None;
        for (candidate, artifact) in &resolution.artifacts {
            if candidate == platform {
                found = Some(artifact.clone());
                break;
            }
        }
        if found.is_none() {
            for (candidate, artifact) in &locked.artifacts {
                if candidate == platform {
                    found = Some(artifact.clone());
                    break;
                }
            }
        }
        if let Some(artifact) = found {
            merged.push((platform.to_string(), artifact));
        }
    }
    return Resolution {
        version: resolution.version,
        artifacts: merged,
    };
}

/// Whether two declarations ask the same version and artifact rows,
/// ignoring the fields that only shape installs and links.
fn same_resolution_fields(
    plan: &Declaration,
    locked: &Declaration,
) -> bool {
    return plan.request == locked.request
        && plan.route == locked.route
        && plan.manager == locked.manager
        && plan.package_id == locked.package_id
        && plan.os == locked.os
        && plan.options.asset == locked.options.asset
        && plan.options.tag_prefix == locked.options.tag_prefix
        && plan.options.bootstrap == locked.options.bootstrap;
}

/// Asks the resolver of the request's origin,
/// without checking the version it answers.
fn resolve_origin(
    ctx: &Context,
    declaration: &Declaration,
    current: Option<&LockedTool>,
    lists: &mut ReleaseLists,
) -> Result<Resolution, ResolveError> {
    let range: &str = &declaration.request.range;
    let wanted: Option<&str> = if range == "latest" { None } else { Some(range) };
    if let Some(locked) = matching_pin(declaration, current) {
        if let Origin::Github(repo) = declaration.request.origin()
            && !same_resolution_fields(declaration, &locked.declaration)
        {
            let resolution = super::update_github::resolve_github_for_update(
                ctx,
                declaration,
                &repo,
                wanted,
                lists,
            )?;
            return Ok(keep_old_rows_beside_new_ones(resolution, locked));
        }
        return Ok(keep(locked));
    }
    match declaration.request.origin() {
        Origin::Github(repo) => {
            return super::update_github::resolve_github_for_update(
                ctx,
                declaration,
                &repo,
                wanted,
                lists,
            );
        }
        Origin::Npm(name) => return super::update_registry::resolve_npm(ctx.http, &name, wanted),
        Origin::Cargo(name) => {
            return super::update_registry::resolve_crate(ctx.http, &name, wanted);
        }
        Origin::Pipx(name) => {
            return super::update_registry::resolve_pypi(ctx.http, declaration, &name, wanted);
        }
        Origin::Conda(name) => {
            return super::update_android_conda::resolve_conda(ctx, &name, wanted);
        }
        Origin::GoModule(module) => {
            return super::update_go_zig::resolve_go_module(ctx, &module, wanted);
        }
        Origin::Git(_) => return Ok(by_name(range)),
        Origin::Named(name) => match name.as_str() {
            "node" => return super::update_rust_node::resolve_node(ctx, wanted),
            "rustup" => return super::update_rust_node::resolve_rustup(ctx, wanted),
            "rust" => return super::update_rust_node::resolve_rust(ctx, range),
            "go" => return super::update_go_zig::resolve_go_runtime(ctx, wanted),
            "zig" => return super::update_go_zig::resolve_zig(ctx, wanted),
            "java:temurin" => return super::update_java_aws::resolve_java(ctx, range),
            "aws" => return super::update_java_aws::resolve_aws(ctx, wanted),
            "session-manager-plugin" => {
                return super::update_java_aws::resolve_session_manager_plugin(ctx, wanted);
            }
            "android-sdk" => return super::update_android_conda::resolve_android(ctx, wanted),
            other => {
                return Err(ResolveError::Failed(format!(
                    "{other:?} is not an origin with a resolver"
                )));
            }
        },
    }
}
