//! Canonical source hashing for the shared code that turns decoded audio into a level.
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

/// Compute the measuring-code identity for a copy of the crate sources rooted at `root`.
/// What:
///     Reads every file in `MEASURING_SOURCES` below `root`,
///     canonicalizes each one,
///     and folds a domain tag plus each relative path and canonical content into one FNV-1a hash.
/// Why:
///     The build script and the source-copy tests call this exact function,
///     so the identity is reproducible across machines,
/// folders,
/// line endings,
///     and checkouts without Git metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measuringCodeId(root: string): bigint { ... }
/// ```
pub fn measuring_code_id(root: &Path) -> u64 {
    let mut hash = fold_bytes(FNV_OFFSET, b"truepeak.measuring-code.v1\0");
    let mut sorted: Vec<&str> = MEASURING_SOURCES.to_vec();
    sorted.sort_unstable();
    for relative in sorted {
        let path = root.join(relative);
        let source = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => panic!("cannot read measuring source {}: {error}", path.display()),
        };
        let canonical = canonicalize_rust_source(&source);
        hash = fold_part(hash, relative.as_bytes());
        hash = fold_part(hash, canonical.as_bytes());
    }
    return hash;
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
