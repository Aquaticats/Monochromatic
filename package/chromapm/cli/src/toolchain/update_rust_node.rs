//! What:
//! Three native lookups:
//! the Rust channel manifests on `static.rust-lang.org` (the nightly date,
//! or a stable channel's version),
//! the rustup release and its `rustup-init` downloads,
//! and the Node.js release index and checksum files on `nodejs.org`.
//! Why:
//! None goes through a package manager.
//! Rust channels install by their dated name.
//! Node's and rustup's archives are locked by the SHA-256 the publisher lists.
//! Every row is built from the platform and the version alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // update-rust-node.ts
//! export function resolveRust(ctx: Context, range: string): Resolution
//! export function resolveRustup(ctx: Context, wanted?: string): Resolution
//! export function resolveNode(ctx: Context, wanted?: string): Resolution
//! export function parseShasums(text: string): Map<string, string>
//! ```

/// Imports `Value` from `serde_json`.
use serde_json::Value;
/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;

/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports the checksum file size bound from `super::http`.
use super::http::DEFAULT_MAX_GET_BYTES;
/// Imports the model types the resolvers build.
use super::model::{
    Artifact,
    is_sha256_hex,
};
/// Imports the shared resolver helpers.
use super::update_resolve::{
    PLATFORMS,
    Resolution,
    ResolveError,
    by_name,
    get_json,
    get_text,
    is_arm64,
    is_macos,
    is_musl,
    text_at,
};
/// Imports the shared named helpers.
use super::util::all_ascii_digits;

/// The value of the first `key = "value"` (or `'value'`) line in a TOML text,
/// or `None`.
fn first_assignment(
    text: &str,
    key: &str,
) -> Option<String> {
    for line in text.lines() {
        let trimmed: &str = line.trim();
        let Some(rest) = trimmed.strip_prefix(key) else {
            continue;
        };
        let Some(after_equals) = rest.trim_start().strip_prefix('=') else {
            continue;
        };
        let value: &str = after_equals.trim();
        for quote in ['"', '\''] {
            if let Some(quoted) = value.strip_prefix(quote)
                && let Some(inner) = quoted.split(quote).next()
                && !inner.is_empty()
            {
                return Some(inner.to_string());
            }
        }
    }
    return None;
}

/// The `version` assigned on the line after the `[pkg.rust]` header,
/// or `None`.
fn pkg_rust_version(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    for (index, line) in lines.iter().enumerate() {
        if line.trim() == "[pkg.rust]"
            && let Some(next) = lines.get(index + 1)
            && let Some(version) = first_assignment(next, "version")
        {
            return Some(version);
        }
    }
    return None;
}

/// What:
/// The Rust channel's current release:
/// `nightly-<date>` for the nightly channel,
/// the version's first word (`1.90.0`) for `stable` or `beta`;
/// any other range is already an exact release name (`nightly-2026-10-29`,
/// `1.99.0`) and needs no lookup.
/// Why:
/// Nightlies install by their dated name,
/// so the lock holds the date,
/// not a version number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function resolveRust(ctx: Context, range: string): Resolution
/// ```
pub fn resolve_rust(
    ctx: &Context,
    range: &str,
) -> Result<Resolution, ResolveError> {
    if !matches!(range, "nightly" | "beta" | "stable") {
        return Ok(by_name(range));
    }
    let url: String = format!("https://static.rust-lang.org/dist/channel-rust-{range}.toml");
    let text: String = get_text(ctx, &url, &[])?;
    if range == "nightly" {
        return match first_assignment(&text, "date") {
            Some(date) => Ok(by_name(&format!("nightly-{date}"))),
            None => Err(ResolveError::Failed(format!(
                "{url}: the nightly manifest carries no date"
            ))),
        };
    }
    return match pkg_rust_version(&text) {
        Some(version) => Ok(by_name(version.split_whitespace().next().unwrap_or(""))),
        None => Err(ResolveError::Failed(format!(
            "{url}: the {range} manifest carries no [pkg.rust] version"
        ))),
    };
}

/// What:
/// Reads a `SHASUMS256.txt`:
/// lines of `<64 hex>  <file name>` (a `*` before the name marks binary mode) into file name to digest.
/// Why:
/// Lines that are not a digest followed by a name are ignored rather than trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseShasums(text: string): Map<string, string>
/// ```
pub fn parse_shasums(text: &str) -> BTreeMap<String, String> {
    let mut sums: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        if line.len() <= 64 || !line.is_char_boundary(64) {
            continue;
        }
        let (digest, rest) = line.split_at(64);
        let named: &str = rest.trim_start();
        if named.len() == rest.len() || !is_sha256_hex(digest) {
            continue;
        }
        let name: &str = named.strip_prefix('*').unwrap_or(named).trim_end();
        if !name.is_empty() {
            sums.insert(name.to_string(), digest.to_string());
        }
    }
    return sums;
}

/// Whether a tag is `v<number>.<number>.<number>`.
fn is_stable_tag(tag: &str) -> bool {
    let Some(numbers) = tag.strip_prefix('v') else {
        return false;
    };
    let parts: Vec<&str> = numbers.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    for part in parts {
        if part.is_empty() || !all_ascii_digits(part) {
            return false;
        }
    }
    return true;
}

/// What:
/// The host of the official Node.js builds,
/// which serves the two glibc archives and the `x64` musl archive.
/// Why:
/// The owner assigned each musl platform one publisher
/// (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`),
/// and this host is `linux-x64-musl`'s.
const NODE_OFFICIAL_HOST: &str = "https://nodejs.org/dist";
/// What:
/// The host of the unofficial Node.js builds,
/// which serves the `arm64` musl archive.
/// Why:
/// The official host publishes no `arm64` musl build,
/// so this host is `linux-arm64-musl`'s only publisher.
const NODE_UNOFFICIAL_MUSL_HOST: &str = "https://unofficial-builds.nodejs.org/download/release";

/// What:
/// Whether the unofficial host is the one publisher of `platform`'s Node.js archive.
/// Why:
/// `linux-arm64-musl` is the only platform the official host does not serve,
/// so a row the official file lacks is never taken from the unofficial one or the reverse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeArchiveIsUnofficial(platform: string): boolean
/// ```
fn node_archive_is_unofficial(platform: &str) -> bool {
    return is_musl(platform) && is_arm64(platform);
}

/// What:
/// One publisher's `SHASUMS256.txt` for one Node.js release:
/// the host its archives sit on,
/// the URL the file was read from,
/// and the file's rows,
/// or why the fetch gave no file.
/// Why:
/// Two hosts publish this file for one release and they list other bytes under one file name,
/// so a row's digest is only true of the archive served by the host that file belongs to.
struct ChecksumFile {
    /// The host whose archives the file's rows describe.
    host: &'static str,
    /// The URL the file was read from.
    url: String,
    /// The file's rows,
    /// or why it could not be read.
    rows: Result<BTreeMap<String, String>, String>,
}

/// The methods of `ChecksumFile`.
impl ChecksumFile {
    /// Reads `host`'s checksum file for `version`.
    fn read(
        ctx: &Context,
        host: &'static str,
        version: &str,
    ) -> ChecksumFile {
        let url: String = format!("{host}/v{version}/SHASUMS256.txt");
        let rows: Result<BTreeMap<String, String>, String> =
            match ctx.http.get(&url, &[], DEFAULT_MAX_GET_BYTES) {
                Ok(response) if (200..300).contains(&response.status) => {
                    Ok(parse_shasums(&String::from_utf8_lossy(&response.body)))
                }
                Ok(response) => Err(format!("HTTP {}", response.status)),
                Err(error) => Err(error.message),
            };
        return ChecksumFile {
            host,
            url,
            rows,
        };
    }
}

/// The newest stable Node.js version listed in `https://nodejs.org/dist/index.json`.
fn newest_node_version(ctx: &Context) -> Result<String, ResolveError> {
    let url: &str = "https://nodejs.org/dist/index.json";
    let index: Value = get_json(ctx, url, &[])?;
    let Some(releases) = index.as_array() else {
        return Err(ResolveError::Failed(format!(
            "{url}: the index is not a list"
        )));
    };
    for release in releases {
        if let Some(tag) = text_at(release, &["version"])
            && is_stable_tag(tag)
        {
            return Ok(tag.trim_start_matches('v').to_string());
        }
    }
    return Err(ResolveError::Failed(format!(
        "{url}: no stable release is listed"
    )));
}

/// What:
/// The newest stable Node.js release (or the wanted one) and its archives for the recorded platforms:
/// the official host's builds for Linux glibc,
/// `x64` musl and macOS arm64,
/// the unofficial host's build for Linux `arm64` musl,
/// each row carrying the digest from the checksum file of the host its URL names.
/// Why:
/// Nothing is guessed:
/// an archive the checksum file of its platform's publisher does not list fails the lookup,
/// naming that file and the archive,
/// and a checksum file that could not be read fails it saying whether the archive is listed is unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function resolveNode(ctx: Context, wanted?: string): Resolution
/// ```
pub fn resolve_node(
    ctx: &Context,
    wanted: Option<&str>,
) -> Result<Resolution, ResolveError> {
    let version: String = match wanted {
        Some(exact) => exact.to_string(),
        None => newest_node_version(ctx)?,
    };
    let files: [ChecksumFile; 2] = [
        ChecksumFile::read(ctx, NODE_OFFICIAL_HOST, &version),
        ChecksumFile::read(ctx, NODE_UNOFFICIAL_MUSL_HOST, &version),
    ];
    let mut artifacts: Vec<(String, Artifact)> = Vec::new();
    for platform in PLATFORMS {
        let name: String = if is_macos(platform) {
            format!("node-v{version}-darwin-arm64.tar.gz")
        } else {
            let arch: &str = if is_arm64(platform) { "arm64" } else { "x64" };
            let suffix: &str = if is_musl(platform) { "-musl" } else { "" };
            format!("node-v{version}-linux-{arch}{suffix}.tar.gz")
        };
        let index: usize = if node_archive_is_unofficial(platform) {
            1
        } else {
            0
        };
        let file: &ChecksumFile = &files[index];
        let other: &ChecksumFile = &files[1 - index];
        let digest: &String = match &file.rows {
            Ok(rows) => match rows.get(&name) {
                Some(digest) => digest,
                None => {
                    return Err(ResolveError::Failed(format!(
                        "the SHASUMS256.txt of Node.js {version} at {} has no row for {name}",
                        file.url
                    )));
                }
            },
            Err(cause) => {
                // A fetch that failed is the likely cause, so it is named as the reason the row is
                // unknown instead of being reported as a checksum file that lacks the archive.
                let also: String = match &other.rows {
                    Err(other_cause) => format!(
                        "; the other checksum file could not be read either ({}: {other_cause})",
                        other.url
                    ),
                    Ok(_) => String::new(),
                };
                return Err(ResolveError::Failed(format!(
                    "the SHASUMS256.txt of Node.js {version} at {} could not be read ({cause}), so whether it lists {name} is unknown{also}",
                    file.url
                )));
            }
        };
        artifacts.push((
            platform.to_string(),
            Artifact {
                url: format!("{}/v{version}/{name}", file.host),
                sha256: digest.clone(),
            },
        ));
    }
    return Ok(Resolution {
        version,
        artifacts,
    });
}

/// The rustup target triple of a platform id.
fn rustup_triple(platform: &str) -> String {
    if is_macos(platform) {
        return "aarch64-apple-darwin".to_string();
    }
    let arch: &str = if is_arm64(platform) {
        "aarch64"
    } else {
        "x86_64"
    };
    let libc: &str = if is_musl(platform) { "musl" } else { "gnu" };
    return format!("{arch}-unknown-linux-{libc}");
}

/// What:
/// Resolves rustup itself:
/// the version in `release-stable.toml` (or the wanted one),
/// and for each recorded platform the `rustup-init` URL with the hash from the `.sha256` file beside it.
/// Why:
/// The `rustup` tool of the machine-global lock is an archive of `rustup-init` per target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function resolveRustup(ctx: Context, wanted?: string): Resolution
/// ```
pub fn resolve_rustup(
    ctx: &Context,
    wanted: Option<&str>,
) -> Result<Resolution, ResolveError> {
    let version: String = match wanted {
        Some(exact) => exact.to_string(),
        None => {
            let url: &str = "https://static.rust-lang.org/rustup/release-stable.toml";
            let text: String = get_text(ctx, url, &[])?;
            match first_assignment(&text, "version") {
                Some(newest) => newest,
                None => {
                    return Err(ResolveError::Failed(format!(
                        "{url}: the rustup release manifest carries no version"
                    )));
                }
            }
        }
    };
    let mut artifacts: Vec<(String, Artifact)> = Vec::new();
    for platform in PLATFORMS {
        let triple: String = rustup_triple(platform);
        let url: String =
            format!("https://static.rust-lang.org/rustup/archive/{version}/{triple}/rustup-init");
        let checksum: String = get_text(ctx, &format!("{url}.sha256"), &[])?;
        let digest: &str = checksum.split_whitespace().next().unwrap_or("");
        if !is_sha256_hex(digest) {
            return Err(ResolveError::Failed(format!(
                "{url}.sha256: the checksum for {triple} is not a SHA-256 line"
            )));
        }
        artifacts.push((
            platform.to_string(),
            Artifact {
                url,
                sha256: digest.to_string(),
            },
        ));
    }
    return Ok(Resolution {
        version,
        artifacts,
    });
}
