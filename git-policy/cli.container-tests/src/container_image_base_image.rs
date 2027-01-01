//! What:
//!  Locked Rust toolchain parsing and content-addressed tags of the test base images.
//! Why:
//!  The gate base installs the nightly from `chromapm.lock.json`,
//!  and each derived base image is named after the pulled CachyOS image,
//!  the Containerfile text and the build arguments so unchanged inputs reuse one tag.
//!  Captured from `package/git-policy/cli/bin/native-test-base-the-base-image.ts`
//!  and `package/test-harness/core-matrix/src/locked-rust-toolchain.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { testBaseTag } from './native-test-base-the-base-image.ts';
//! // import { lockedRustToolchainFromText } from './locked-rust-toolchain.ts';
//! ```

/// Import the SHA-256 helper used by the image tag hash.
use crate::container_image_base_image_constants::{
    DIGEST_PREFIX,
    LOCK_FILE_NAME,
    TAG_HASH_LENGTH,
};
/// Import the SHA-256 hex digest helper.
use crate::container_image_sha256::sha256_hex;
/// Import JSON values for reading the lock file text.
use serde_json::Value;
/// Import formatting for the lock error type.
use std::fmt;

/// What went wrong while reading the locked Rust toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LockedRustToolchainError extends Error {}
/// ```
#[derive(Debug)]
pub enum LockedRustToolchainError {
    /// The lock text is not valid JSON.
    NotJson {
        /// The JSON parser's own error.
        source: serde_json::Error,
    },
    /// The parsed lock has no non-empty `tools.rust.version` string.
    MissingToolchain,
}

/// Helpers on the locked-toolchain error.
impl LockedRustToolchainError {
    /// The TypeScript error class name this enum stands for.
    pub fn name(&self) -> &'static str {
        return "LockedRustToolchainError";
    }
}

/// Render the locked-toolchain error as the TypeScript sentence.
impl fmt::Display for LockedRustToolchainError {
    /// Render the exact diagnostic sentence recorded by the fixture.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            LockedRustToolchainError::NotJson {
                source,
            } => {
                return write!(formatter, "{LOCK_FILE_NAME} is not JSON: {source}");
            }
            LockedRustToolchainError::MissingToolchain => {
                return write!(
                    formatter,
                    "{LOCK_FILE_NAME} has no tools.rust.version string"
                );
            }
        }
    }
}

/// The standard error trait for the locked-toolchain error.
impl std::error::Error for LockedRustToolchainError {
    /// Expose the JSON parser error as the source when parsing failed.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LockedRustToolchainError::NotJson {
                source,
            } => return Some(source),
            LockedRustToolchainError::MissingToolchain => return None,
        }
    }
}

/// Read the Rust toolchain name out of the lock file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockedRustToolchainFromText(lockText: string): string
/// ```
pub fn locked_rust_toolchain_from_text(
    lock_text: &str
) -> Result<String, LockedRustToolchainError> {
    // The parsed lock document;
    // a parse failure keeps serde_json's error as the source.
    let document: Value = match serde_json::from_str(lock_text) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Err(LockedRustToolchainError::NotJson {
                source: error,
            });
        }
    };
    // The tools section,
    // or the missing-toolchain refusal when absent or not an object.
    let tools: &Value = match document.get("tools") {
        Some(value) => value,
        None => return Err(LockedRustToolchainError::MissingToolchain),
    };
    // The rust section under tools.
    let rust: &Value = match tools.get("rust") {
        Some(value) => value,
        None => return Err(LockedRustToolchainError::MissingToolchain),
    };
    // The version value under tools.rust.version.
    let version: Option<&Value> = rust.get("version");
    match version {
        Some(Value::String(text)) if !text.is_empty() => return Ok(text.clone()),
        _ => return Err(LockedRustToolchainError::MissingToolchain),
    }
}

/// Inputs from which a derived base image tag is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestBaseTagInput = { repository: string; cachyosImageId: string; containerfileText: string; buildArgumentsText?: string };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct TestBaseTagInput<'text> {
    /// Image repository the tag belongs to.
    pub repository: &'text str,
    /// Pulled CachyOS image ID,
    /// with or without the `sha256:` prefix.
    pub cachyos_image_id: &'text str,
    /// Text of the derived base Containerfile.
    pub containerfile_text: &'text str,
    /// Build arguments text,
    /// empty when the build takes none.
    pub build_arguments_text: &'text str,
}

/// Keep at most the first requested characters of a text.
fn first_characters(
    text: &str,
    count: usize,
) -> String {
    let mut kept: String = String::new();
    for (index, character) in text.chars().enumerate() {
        if index >= count {
            break;
        }
        kept.push(character);
    }
    return kept;
}

/// First hexadecimal digits of SHA-256,
/// used both for tag input hashes and fixture checks.
fn short_hash(text: &str) -> String {
    let digest: String = sha256_hex(text.as_bytes());
    return first_characters(&digest, TAG_HASH_LENGTH);
}

/// Name the derived base image after its pulled image,
/// Containerfile text and build arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function testBaseTag(input: TestBaseTagInput): string {
///   const digits = input.cachyosImageId.startsWith('sha256:') ? input.cachyosImageId.slice(7) : input.cachyosImageId;
///   const inputsHash = input.buildArgumentsText === '' ? shortHash(input.containerfileText) : shortHash(input.containerfileText + '\n' + input.buildArgumentsText);
///   return `${input.repository}:${digits.slice(0, 12)}-${inputsHash}`;
/// }
/// ```
pub fn test_base_tag(input: &TestBaseTagInput<'_>) -> String {
    // Image ID digits without the client-printed digest prefix.
    let digits: &str = match input.cachyos_image_id.strip_prefix(DIGEST_PREFIX) {
        Some(stripped) => stripped,
        None => input.cachyos_image_id,
    };
    // Content hash of the Containerfile alone,
    // or of the Containerfile plus arguments after one newline.
    let inputs_hash: String = if input.build_arguments_text.is_empty() {
        short_hash(input.containerfile_text)
    } else {
        let combined: String = format!(
            "{}\n{}",
            input.containerfile_text, input.build_arguments_text
        );
        short_hash(&combined)
    };
    let short_id: String = first_characters(digits, TAG_HASH_LENGTH);
    return format!("{}:{short_id}-{inputs_hash}", input.repository);
}

/// Sidecar tests for the base image logic.
#[cfg(test)]
#[path = "container_image_base_image_tests.rs"]
mod tests;
