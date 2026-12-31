//! Decoder-stack identity read from a Cargo.lock file at build time.
//!
//! Measured levels depend on Symphonia,
//! the shared audio decoder and its AAC and Opus implementations.
//! Their exact versions and source lines,
//! which include each git repository and its revision,
//! come from the app's own Cargo.lock,
//! so updating a decoder changes the identity without anyone editing a sentence,
//! and every cached level is measured anew (D196),
//! and two apps with the same relevant packages hash identically regardless of unrelated packages in their lock files.

/// The package-name prefixes that identify families of decoding crates.
/// What:
///     Include every Symphonia codec,
/// format,
/// core,
/// and metadata crate.
/// Why:
///     Only these packages changing should invalidate a measured level;
///     unrelated crates such as the UI or logging must not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DECODER_PACKAGE_PREFIXES = ["symphonia-"];
/// ```
pub const DECODER_PACKAGE_PREFIXES: &[&str] = &["symphonia-"];

/// One package entry read from a lock file.
/// What:
///     `DecoderPackage` holds the name,
///     version,
///     source string,
///     and checksum of one relevant `[[package]]` block.
/// Why:
///     Keeping the raw fields makes the canonical hash and mismatch reports exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DecoderPackage = { name: string; version: string; source: string; checksum: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecoderPackage {
    /// The crate name from the lock file.
    pub name: String,
    /// The exact resolved version.
    pub version: String,
    /// The registry or Git source line (contains the revision for Git dependencies).
    pub source: String,
    /// The lock file's checksum for registry packages,
    /// or the empty string.
    pub checksum: String,
}

/// The 64-bit FNV-1a offset basis.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// The 64-bit FNV-1a prime multiplier.
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Fold one byte into a running FNV-1a hash.
fn fold_byte(
    hash: u64,
    byte: u8,
) -> u64 {
    return (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
}

/// Fold bytes into a running FNV-1a hash.
fn fold_bytes(
    mut hash: u64,
    bytes: &[u8],
) -> u64 {
    for &byte in bytes {
        hash = fold_byte(hash, byte);
    }
    return hash;
}

/// Fold a length-prefixed field into a running hash.
fn fold_field(
    hash: u64,
    value: &str,
) -> u64 {
    let mut next = fold_bytes(hash, &(value.len() as u64).to_le_bytes());
    next = fold_bytes(next, value.as_bytes());
    return next;
}

/// Parse one quoted TOML string value from a lock-file line.
fn parse_quoted(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.len() < 2 || !trimmed.starts_with('"') || !trimmed.ends_with('"') {
        return None;
    }
    let inner = &trimmed[1..trimmed.len() - 1];
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    return Some(out);
}

/// What:
/// Recognize the actual decoder packages and Symphonia's component crates.
/// Why:
/// A similarly named auxiliary crate must not trigger a fresh measurement.
/// The path dependency has no source revision in Cargo.lock.
/// Its production source also enters the meter identity in `measuring_code.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return decoderNames.has(name) || name.startsWith("symphonia-");
/// ```
fn is_a_decoder(package: &DecoderPackage) -> bool {
    // The vertical bars list alternative complete names.
    if matches!(
        package.name.as_str(),
        "symphonia"
            | "monochromatic-audio-decode"
            | "oxideav-opus"
            | "opus1"
            | "aac-decoder"
            | "rusty-aac-decoder"
            | "rusty_mp3"
            | "rusty_vorbis"
    ) {
        return true;
    }
    for prefix in DECODER_PACKAGE_PREFIXES {
        if package.name.starts_with(prefix) {
            return true;
        }
    }
    return false;
}

/// The order of two packages:
/// by name,
/// then version,
/// then source.
fn by_name_version_and_source(
    left: &DecoderPackage,
    right: &DecoderPackage,
) -> std::cmp::Ordering {
    // Tuples compare part by part, the first difference deciding.
    return (&left.name, &left.version, &left.source).cmp(&(
        &right.name,
        &right.version,
        &right.source,
    ));
}

/// Read every `[[package]]` block in a Cargo.lock and keep decoder packages.
/// What:
///     Parses the line-oriented lock format for `name`,
/// `version`,
/// `source`,
/// and `checksum` keys inside `[[package]]` sections,
///     then filters by `is_a_decoder` and sorts by name and version.
/// Why:
///     The lock file already holds the exact resolved versions and Git revisions,
///     and filtering keeps unrelated crates out of the identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decoderPackages(lockText: string): DecoderPackage[] { ... }
/// ```
pub fn decoder_packages(lock_text: &str) -> Vec<DecoderPackage> {
    let mut packages: Vec<DecoderPackage> = Vec::new();
    let mut current: Option<DecoderPackage> = None;
    let mut in_package = false;
    for raw_line in lock_text.lines() {
        let line = raw_line.trim();
        if line == "[[package]]" {
            if let Some(package) = current.take() {
                packages.push(package);
            }
            current = Some(DecoderPackage {
                name: String::new(),
                version: String::new(),
                source: String::new(),
                checksum: String::new(),
            });
            in_package = true;
            continue;
        }
        if line.starts_with('[') {
            if let Some(package) = current.take() {
                packages.push(package);
            }
            in_package = false;
            continue;
        }
        if !in_package {
            continue;
        }
        let Some(equals) = line.find('=') else {
            continue;
        };
        let key = line[..equals].trim();
        let value = &line[equals + 1..];
        let Some(package) = current.as_mut() else {
            continue;
        };
        match key {
            "name" => {
                if let Some(parsed) = parse_quoted(value) {
                    package.name = parsed;
                }
            }
            "version" => {
                if let Some(parsed) = parse_quoted(value) {
                    package.version = parsed;
                }
            }
            "source" => {
                if let Some(parsed) = parse_quoted(value) {
                    package.source = parsed;
                }
            }
            "checksum" => {
                if let Some(parsed) = parse_quoted(value) {
                    package.checksum = parsed;
                }
            }
            _ => {}
        }
    }
    if let Some(package) = current.take() {
        packages.push(package);
    }
    // `retain` keeps the entries the function answers `true` for, like TS's `filter` done in place.
    packages.retain(is_a_decoder);
    packages.sort_by(by_name_version_and_source);
    return packages;
}

/// Hash the decoder packages of a lock file into the decoder part of the identity.
/// What:
///     Folds a domain tag and every relevant package's name,
/// version,
/// source,
/// and checksum into one FNV-1a hash.
/// Why:
///     Both apps compute this value from their own Cargo.lock at build time;
///     equal decoder versions hash equal,
/// and a changed version or revision hashes differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decoderStackIdFromLock(lockText: string): bigint {
///   let hash = FNV_OFFSET;
///   for (const p of decoderPackages(lockText)) {
///     hash = fold(hash, "truepeak.decoder-stack.v1");
///     for (const field of [p.name, p.version, p.source, p.checksum]) hash = foldField(hash, field);
///   }
///   return hash;
/// }
/// ```
pub fn decoder_stack_id_from_lock(lock_text: &str) -> u64 {
    let mut hash = fold_bytes(FNV_OFFSET, b"truepeak.decoder-stack.v1\0");
    let packages = decoder_packages(lock_text);
    for package in packages {
        hash = fold_field(hash, &package.name);
        hash = fold_field(hash, &package.version);
        hash = fold_field(hash, &package.source);
        hash = fold_field(hash, &package.checksum);
    }
    return hash;
}

/// What:
///      `#[cfg(test)]` test sidecar for decoder lock hashing.
/// Why:
///      Keep the production module free of test-only code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // decoder-lock-hash.unit.test.ts
/// ```
#[cfg(test)]
#[path = "decoder_lock_hash_tests.rs"]
mod tests;
