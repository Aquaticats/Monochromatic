//! Canonical source hashing for the shared decoder and meter that turn audio into a level.
//!
//! Both the build script and tests call these functions so the identity a build embeds
//! and the identity tests compute can never use different rules.
//! Comments and whitespace are removed before hashing,
//! so editing a comment or changing CRLF line endings keeps the same identity,
//! while changing a code line changes it.

/// Import filesystem reads for the source files.
/// What:
///     `std::fs` gives `read_to_string` to load one Rust source file.
/// Why:
///     The build script and tests read the same files from the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from "node:fs";
/// ```
use std::fs;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed filesystem path (sibling `PathBuf` owns one).
/// Why:
///     Hashing takes the crate root as a path without taking ownership of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// One local decoder package whose production sources enter the measurement
/// identity.
/// What:
///     `domain` is the package name hashed before its files,
/// so identically
///     named files in two crates stay distinct;
/// `relative` is the package's
///     `src` folder relative to the truepeak-core package root.
/// Why:
///     Cargo.lock records these path packages' versions without a revision or
///     checksum,
/// so their source code must enter the identity another way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DecoderSourceTree = { domain: string; relative: string };
/// ```
pub struct DecoderSourceTree {
    /// The package name used as the hash domain.
    pub domain: &'static str,
    /// The decoder package's `src` folder,
    /// relative to truepeak-core.
    pub relative: &'static str,
}

/// The local decoder packages are path dependencies.
/// Cargo.lock records their versions
/// without a revision or checksum.
/// Both apps use these source trees:
/// the shared reader and transport,
/// the AAC decoder package,
/// and the MP3 decoder package.
pub const DECODER_SOURCE_TREES: &[DecoderSourceTree] = &[
    DecoderSourceTree {
        domain: "monochromatic-audio-decode",
        relative: "../../audio-decode/core-rust/src",
    },
    DecoderSourceTree {
        domain: "monochromatic-audio-decode-aac",
        relative: "../../audio-decode/aac/src",
    },
    DecoderSourceTree {
        domain: "monochromatic-audio-decode-mp3",
        relative: "../../audio-decode/mp3/src",
    },
];

/// The production source files whose code can change a measured level.
/// What:
///     Paths relative to the truepeak-core package root,
///     including every module the measuring code references.
/// Why:
///     Hashing this list makes a change to meter,
/// probe,
/// selection,
/// resolve,
///     gain,
/// policy constants,
/// bones,
/// or the shared PCM conversion change the identity.
///     The closure test compares this list with every module those files reference,
///     so a new measuring helper cannot be left out silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASURING_SOURCES = ["src/meter.rs", "..."];
/// ```
pub const MEASURING_SOURCES: &[&str] = &[
    "src/bones.rs",
    "src/bones/reading_the_frames.rs",
    "src/bucketpolicy.rs",
    "src/decision.rs",
    "src/error.rs",
    "src/gain.rs",
    "src/inputs.rs",
    "src/meter.rs",
    "src/meter_filter.rs",
    "src/pcm_conversion.rs",
    "src/policy.rs",
    "src/probe.rs",
    "src/probe_selection.rs",
    "src/resolve.rs",
    "src/seek_to_the_place.rs",
    "src/source.rs",
];

/// The 64-bit FNV-1a offset basis.
/// What:
///     `0xcbf2_9ce4_8422_2325` is the standard starting value of the 64-bit FNV-1a hash.
/// Why:
///     A fixed,
/// dependency-free hash gives every machine the same identity bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_OFFSET = 0xcbf29ce484222325n;
/// ```
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// The 64-bit FNV-1a prime multiplier.
/// What:
///     `0x0000_0100_0000_01b3` is the standard FNV-1a prime.
/// Why:
///     Multiplying by it after each xor spreads input bits across the 64-bit hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FNV_PRIME = 0x100000001b3n;
/// ```
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Fold one byte into a running FNV-1a hash.
fn fold_byte(
    hash: u64,
    byte: u8,
) -> u64 {
    return (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
}

/// Fold a slice of bytes into a running FNV-1a hash.
fn fold_bytes(
    mut hash: u64,
    bytes: &[u8],
) -> u64 {
    for &byte in bytes {
        hash = fold_byte(hash, byte);
    }
    return hash;
}

/// Fold a length-prefixed byte slice into a running hash.
fn fold_part(
    hash: u64,
    bytes: &[u8],
) -> u64 {
    let mut next = fold_bytes(hash, &(bytes.len() as u64).to_le_bytes());
    next = fold_bytes(next, bytes);
    return next;
}

/// Remove Rust comments and collapse whitespace outside string and character literals.
/// What:
///     Walks the source once,
/// copying literals verbatim and replacing every comment with a single space,
/// then collapsing whitespace runs to one space outside literals.
/// Why:
///     Comments and blank lines do not determine a level,
/// so a comment edit must not change the identity,
/// while any code token edit must.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function canonicalizeRustSource(source: string): string { ... }
/// ```
pub fn canonicalize_rust_source(source: &str) -> String {
    // Normalize line endings so a CRLF checkout hashes like an LF checkout.
    let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
    let chars: Vec<char> = normalized.chars().collect();
    let mut out = String::with_capacity(normalized.len());
    let mut index: usize = 0;
    let mut previous_was_ident = false;
    let mut pending_space = false;
    while index < chars.len() {
        let current = chars[index];
        // A line comment runs to the newline and contributes no token.
        if current == '/' && index + 1 < chars.len() && chars[index + 1] == '/' {
            index += 2;
            while index < chars.len() && chars[index] != '\n' {
                index += 1;
            }
            pending_space = true;
            continue;
        }
        // A block comment nests in Rust and contributes no token.
        if current == '/' && index + 1 < chars.len() && chars[index + 1] == '*' {
            let mut depth: usize = 1;
            index += 2;
            while index < chars.len() && depth > 0 {
                if chars[index] == '/' && index + 1 < chars.len() && chars[index + 1] == '*' {
                    depth += 1;
                    index += 2;
                } else if chars[index] == '*' && index + 1 < chars.len() && chars[index + 1] == '/'
                {
                    depth -= 1;
                    index += 2;
                } else {
                    index += 1;
                }
            }
            pending_space = true;
            continue;
        }
        // Detect raw strings before ordinary identifiers.
        if !previous_was_ident && current == 'r' {
            let mut cursor = index + 1;
            let mut hashes: usize = 0;
            while cursor < chars.len() && chars[cursor] == '#' {
                hashes += 1;
                cursor += 1;
            }
            if cursor < chars.len() && chars[cursor] == '"' {
                if pending_space && !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                pending_space = false;
                for &ch in &chars[index..=cursor] {
                    out.push(ch);
                }
                index = cursor + 1;
                let mut closed = false;
                while index < chars.len() && !closed {
                    if chars[index] == '"' {
                        let mut tail_hashes: usize = 0;
                        while tail_hashes < hashes
                            && index + 1 + tail_hashes < chars.len()
                            && chars[index + 1 + tail_hashes] == '#'
                        {
                            tail_hashes += 1;
                        }
                        out.push(chars[index]);
                        index += 1;
                        if tail_hashes == hashes {
                            for _ in 0..hashes {
                                out.push('#');
                            }
                            index += hashes;
                            closed = true;
                            continue;
                        }
                    } else {
                        out.push(chars[index]);
                        index += 1;
                    }
                }
                previous_was_ident = false;
                continue;
            }
        }
        // Copy ordinary string literals verbatim so their contents keep spaces and comments.
        if current == '"' {
            if pending_space && !out.is_empty() && !out.ends_with(' ') {
                out.push(' ');
            }
            pending_space = false;
            out.push(current);
            index += 1;
            while index < chars.len() {
                let ch = chars[index];
                out.push(ch);
                index += 1;
                if ch == '\\' && index < chars.len() {
                    out.push(chars[index]);
                    index += 1;
                } else if ch == '"' {
                    break;
                }
            }
            previous_was_ident = false;
            continue;
        }
        // Copy character literals so a quoted slash cannot start a comment.
        if current == '\'' {
            let mut cursor = index + 1;
            let mut is_char = false;
            if cursor < chars.len() && chars[cursor] == '\\' {
                cursor += 1;
                while cursor < chars.len() && chars[cursor] != '\'' && chars[cursor] != '\n' {
                    cursor += 1;
                }
                if cursor < chars.len() && chars[cursor] == '\'' {
                    is_char = true;
                }
            } else if cursor + 1 < chars.len() && chars[cursor + 1] == '\'' {
                is_char = true;
                cursor += 1;
            }
            if is_char {
                if pending_space && !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                pending_space = false;
                for &ch in &chars[index..=cursor] {
                    out.push(ch);
                }
                index = cursor + 1;
                previous_was_ident = false;
                continue;
            }
        }
        if current.is_whitespace() {
            pending_space = true;
            index += 1;
            continue;
        }
        if pending_space && !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
        pending_space = false;
        out.push(current);
        previous_was_ident = current.is_alphanumeric() || current == '_';
        index += 1;
    }
    return out.trim().to_string();
}

/// What:
/// Collect production Rust paths relative to the shared decoder's source folder.
/// Why:
/// Every new codec and reader must participate without a hand-maintained list.
/// Build paths use forward slashes and sorted names so Windows and Linux agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decoderSources(root: string): string[] { return productionRustFiles(root).sort(); }
/// ```
fn decoder_sources(root: &Path) -> std::io::Result<Vec<String>> {
    // What: A stack holds the unfinished subfolders with their trailing slash.
    // Why: Iteration avoids recursion and directory links cannot introduce cycles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending = [""], files: string[] = [];
    // while (pending.length) for (const item of readdirSync(pending.pop())) { /* ... */ }
    // ```
    let mut pending = vec![String::new()];
    let mut files = Vec::new();
    while let Some(prefix) = pending.pop() {
        // A failed scan must stop the build instead of silently omitting a decoder.
        for result in fs::read_dir(root.join(&prefix))? {
            let entry = result?;
            // file_type reports links as links, leaving the crate's uses/ links alone.
            let kind = entry.file_type()?;
            let name = entry
                .file_name()
                .into_string()
                .expect("Rust source names must be UTF-8");
            if kind.is_dir() && name != "tests" && name != "uses" {
                pending.push(format!("{prefix}{name}/"));
            } else if kind.is_file()
                && name.ends_with(".rs")
                && name != "tests.rs"
                && !name.ends_with("_tests.rs")
            {
                // Only production code affects previously measured levels.
                files.push(format!("{prefix}{name}"));
            }
        }
    }
    // Directory enumeration order is not stable across filesystems.
    files.sort_unstable();
    return Ok(files);
}

/// Add a path and its canonical Rust tokens with lengths so file boundaries are unambiguous.
fn add_source(
    hash: u64,
    root: &Path,
    relative: &str,
) -> u64 {
    let path = root.join(relative);
    let source = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => panic!("cannot read measuring source {}: {error}", path.display()),
    };
    let canonical = canonicalize_rust_source(&source);
    let with_name = fold_part(hash, relative.as_bytes());
    return fold_part(with_name, canonical.as_bytes());
}

/// What:
/// Fold the meter and every decoder source tree into one measurement identity.
/// Why:
/// The app's locked packages can be identical after a local decoder edit.
/// Neither the absolute checkout location nor Git metadata enters the identity.
/// Each decoder crate has its own domain,
/// so identically named files in different crates stay distinct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measuringCodeIdOfDirs(root: string, decoderSrcs: readonly [string, string][]): bigint { ... }
/// ```
pub fn measuring_code_id_of_dirs(
    root: &Path,
    decoder_srcs: &[(&str, &Path)],
) -> u64 {
    let mut hash = fold_bytes(FNV_OFFSET, b"truepeak.measuring-code.v1\0");
    let mut sorted: Vec<&str> = MEASURING_SOURCES.to_vec();
    sorted.sort_unstable();
    for relative in sorted {
        hash = add_source(hash, root, relative);
    }
    for (domain, decoder_src) in decoder_srcs {
        hash = fold_part(hash, domain.as_bytes());
        let files = decoder_sources(decoder_src).unwrap_or_else(|error| {
            panic!(
                "cannot enumerate decoder sources in {}: {error}",
                decoder_src.display()
            )
        });
        for relative in files {
            hash = add_source(hash, decoder_src, &relative);
        }
    }
    return hash;
}

/// What:
/// Fold one decoder source tree and the meter into one measurement identity.
/// Why:
/// Tests isolate one decoder tree at a time while the app build folds every
/// package the decoder stack ships.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measuringCodeId(root: string, decoderSrc: string): bigint { ... }
/// ```
#[cfg(test)]
pub fn measuring_code_id(
    root: &Path,
    decoder_src: &Path,
) -> u64 {
    return measuring_code_id_of_dirs(root, &[("monochromatic-audio-decode", decoder_src)]);
}

/// What:
///      `#[cfg(test)]` test sidecar for the measuring source hash.
/// Why:
///      Keep production code free of test-only stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // measuring-code.unit.test.ts
/// ```
#[cfg(test)]
#[path = "measuring_code_tests.rs"]
mod tests;
