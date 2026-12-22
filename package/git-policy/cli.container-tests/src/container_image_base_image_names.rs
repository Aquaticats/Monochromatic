//! What:
//!  Naming rules for resolved base image references and fuzz Containerfiles.
//! Why:
//!  A base image must use the resolver's latest CachyOS image,
//!  carry no digest or bare image ID,
//!  and a Containerfile must take its single stage base from the build argument.
//!  Captured from `package/git-policy/cli/bin/native-fuzz-base-image.ts`
//!  and the two captured Containerfiles.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { baseImageInstructions, baseImageNameProblem, containerfileBaseProblem } from './native-fuzz-base-image.ts';
//! ```

/// Import the shared CachyOS constants and instruction prefixes.
use crate::container_image_base_image_constants::{
    BASE_IMAGE_ARGUMENT_INSTRUCTION,
    CACHYOS_IMAGE_BUILD_ARGUMENT_NAME,
    CACHYOS_IMAGE_PLAIN,
    CACHYOS_IMAGES_LATEST,
    DIGEST_MARKER,
    FROM_INSTRUCTION,
    IMAGE_ID_DIGITS,
};
/// Import formatting for the verification refusal error.
use std::fmt;

/// What a pinned or malformed Containerfile was refused for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeVerificationError {
    /// A Containerfile does not take its base from the resolver's build argument.
    PinnedContainerfile {
        /// The sentence naming what the Containerfile does wrong.
        problem: String,
    },
}

/// Helpers on the verification refusal error.
impl NativeVerificationError {
    /// The TypeScript error class name this enum stands for.
    pub fn name(&self) -> &'static str {
        return "NativeVerificationError";
    }
}

/// Render the verification refusal with the appended decision reference.
impl fmt::Display for NativeVerificationError {
    /// Render the sentence with the decision reference the TypeScript appends.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            NativeVerificationError::PinnedContainerfile {
                problem,
            } => {
                return write!(
                    formatter,
                    "{problem} (doc/decision/container-base-distro.md)."
                );
            }
        }
    }
}

/// The standard error trait for the verification refusal error.
impl std::error::Error for NativeVerificationError {}

/// The two base instructions every fuzz Containerfile takes from the resolver argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function baseImageInstructions(): string[] {
///   return [`ARG CACHYOS_IMAGE=${CACHYOS_IMAGE_BY_LEVEL.plain}`, 'FROM ${CACHYOS_IMAGE}'];
/// }
/// ```
pub fn base_image_instructions() -> Vec<String> {
    let expected_argument: String =
        format!("{BASE_IMAGE_ARGUMENT_INSTRUCTION}={CACHYOS_IMAGE_PLAIN}");
    let expected_stage: String =
        format!("{FROM_INSTRUCTION}${{{CACHYOS_IMAGE_BUILD_ARGUMENT_NAME}}}");
    return vec![expected_argument, expected_stage];
}

/// Whether one lower-case ASCII letter or digit sits at a byte boundary.
fn is_lowercase_alphanumeric_byte(byte: u8) -> bool {
    return byte.is_ascii_lowercase() || byte.is_ascii_digit();
}

/// Whether one lower-case hexadecimal digit sits in a run.
fn is_hexadecimal_digit_byte(byte: u8) -> bool {
    return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
}

/// Whether a reference is exactly a bare 64-digit lower-case image ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isABareImageId(reference: string): boolean {
///   return reference.length === 64 && /^[0-9a-f]{64}$/u.test(reference);
/// }
/// ```
pub fn is_a_bare_image_id(reference: &str) -> bool {
    if reference.len() != IMAGE_ID_DIGITS {
        return false;
    }
    for byte in reference.bytes() {
        if !is_hexadecimal_digit_byte(byte) {
            return false;
        }
    }
    return true;
}

/// Whether text holds a bare image ID touching no lower-case letter or digit on either side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsABareImageId(text: string): boolean {
///   for (let start = 0; start < text.length;) {
///     if (!isHex(text[start])) { start += 1; continue; }
///     let after = start;
///     while (after < text.length && isHex(text[after])) after += 1;
///     if (after - start === 64 && !isLowerAlnum(text[start - 1]) && !isLowerAlnum(text[after])) return true;
///     start = after;
///   }
///   return false;
/// }
/// ```
pub fn holds_a_bare_image_id(text: &str) -> bool {
    let bytes: &[u8] = text.as_bytes();
    let length: usize = bytes.len();
    let mut start: usize = 0;
    while start < length {
        if !is_hexadecimal_digit_byte(bytes[start]) {
            start += 1;
            continue;
        }
        let mut after: usize = start;
        while after < length && is_hexadecimal_digit_byte(bytes[after]) {
            after += 1;
        }
        let touches_word_left: bool = start > 0 && is_lowercase_alphanumeric_byte(bytes[start - 1]);
        let touches_word_right: bool =
            after < length && is_lowercase_alphanumeric_byte(bytes[after]);
        if after - start == IMAGE_ID_DIGITS && !touches_word_left && !touches_word_right {
            return true;
        }
        start = after;
    }
    return false;
}

/// What is wrong with a resolved base image reference,
/// or nothing when it is allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function baseImageNameProblem({ base }: { base: string }): string | typeof NO_PROBLEM
/// ```
pub fn base_image_name_problem(base: &str) -> Option<String> {
    if is_a_bare_image_id(base) {
        return Some(format!(
            "{base} is a bare image ID, which names nothing a later sweep keeps and which podman refuses once the store no longer holds that image"
        ));
    }
    if base.contains(DIGEST_MARKER) {
        return Some(format!(
            "{base} carries a digest, and a base image carries no digest"
        ));
    }
    for allowed in CACHYOS_IMAGES_LATEST {
        if base == allowed {
            return None;
        }
    }
    let allowed_text: String = CACHYOS_IMAGES_LATEST.as_slice().join(", ");
    return Some(format!(
        "{base} is not one of the CachyOS images the resolver names on the latest tag ({allowed_text})"
    ));
}

/// What is wrong with a Containerfile's base instructions,
/// or nothing when it takes its base from the argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerfileBaseProblem({ containerfile, text }: { containerfile: string; text: string }): string | typeof NO_PROBLEM
/// ```
pub fn containerfile_base_problem(
    containerfile: &str,
    text: &str,
) -> Option<String> {
    let expected_instructions: Vec<String> = base_image_instructions();
    let expected_argument: &str = expected_instructions[0].as_str();
    let expected_stage: &str = expected_instructions[1].as_str();
    // Lines that start a stage or declare the base argument,
    // in file order.
    let mut base_instructions: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        if line.starts_with(FROM_INSTRUCTION) || line.starts_with(BASE_IMAGE_ARGUMENT_INSTRUCTION) {
            base_instructions.push(line);
        }
    }
    if base_instructions.is_empty() {
        return Some(format!(
            "{containerfile} names no base at all, so the resolver cannot choose its image"
        ));
    }
    if base_instructions.len() > 2 {
        let joined: String = base_instructions.join("; ");
        return Some(format!(
            "{containerfile} writes {} base instructions, and a fuzz image has one stage reading {CACHYOS_IMAGE_BUILD_ARGUMENT_NAME}: {joined}",
            base_instructions.len()
        ));
    }
    let first: &str = base_instructions[0];
    if first != expected_argument {
        return Some(format!(
            "{containerfile} does not name its base with {expected_argument}: {first}"
        ));
    }
    let second: &str = match base_instructions.get(1) {
        Some(line) => *line,
        None => "undefined",
    };
    if second != expected_stage {
        return Some(format!(
            "{containerfile} does not start from the {CACHYOS_IMAGE_BUILD_ARGUMENT_NAME} argument on its latest tag: {second}"
        ));
    }
    if text.contains(DIGEST_MARKER) {
        return Some(format!(
            "{containerfile} carries a digest, and a base image carries no digest"
        ));
    }
    if holds_a_bare_image_id(text) {
        return Some(format!(
            "{containerfile} holds a bare image ID, which names nothing a later sweep keeps"
        ));
    }
    return None;
}

/// Refuse a Containerfile that does not take its base from the resolver's build argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusePinnedContainerfile({ containerfile, text }: { containerfile: string; text: string }): void
/// ```
pub fn refuse_pinned_containerfile(
    containerfile: &str,
    text: &str,
) -> Result<(), NativeVerificationError> {
    match containerfile_base_problem(containerfile, text) {
        Some(problem) => {
            return Err(NativeVerificationError::PinnedContainerfile {
                problem,
            });
        }
        None => return Ok(()),
    }
}
