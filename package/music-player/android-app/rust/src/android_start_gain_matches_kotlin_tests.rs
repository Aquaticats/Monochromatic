//! Checks that Kotlin's unknown-level start gain equals the shared Rust one.
//!
//! What:
//! The test reads `UNMEASURED_START_GAIN` from `core/Normalization.kt`
//! and compares its linear value with `truepeak_core::UNMEASURED_START_GAIN`.
//! Why:
//! Kotlin keeps a compile-time copy of the constant,
//! and a drift between the two apps would start an Android song at another level.

/// Import the folder and file reading functions.
use std::fs;
/// Import the path type for the crate's folder.
use std::path::Path;

/// The Kotlin declaration that holds the unknown-level start gain.
const KOTLIN_DECLARATION: &str = "internal const val UNMEASURED_START_GAIN: Float =";

/// Return the Kotlin literal after the declaration,
/// without its `f` suffix or digit separators.
fn kotlin_literal(source: &str) -> Option<String> {
    let mut found: Option<String> = None;
    for line in source.lines() {
        let trimmed: &str = line.trim();
        let Some(after) = trimmed.strip_prefix(KOTLIN_DECLARATION) else {
            continue;
        };
        let value: &str = after.trim().trim_end_matches('f');
        let literal: String = value.replace('_', "");
        assert!(
            found.is_none(),
            "Normalization.kt declares UNMEASURED_START_GAIN more than once"
        );
        found = Some(literal);
    }
    return found;
}

/// The Kotlin and Rust unknown-level start gains agree bit for bit.
#[test]
fn the_kotlin_and_rust_unknown_level_start_gains_are_equal() {
    let crate_folder: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source: String = fs::read_to_string(
        crate_folder
            .join("../app/src/main/kotlin/dev/monochromatic/musicplayer/core/Normalization.kt"),
    )
    .expect("Normalization.kt is readable");
    let literal: String =
        kotlin_literal(&source).expect("Normalization.kt declares UNMEASURED_START_GAIN");
    let kotlin_gain: f32 = literal
        .parse()
        .expect("the Kotlin gain literal parses as a float");
    assert_eq!(
        kotlin_gain.to_bits(),
        truepeak_core::UNMEASURED_START_GAIN.to_bits(),
        "Kotlin's {literal} and Rust's {} must be the same start gain",
        truepeak_core::UNMEASURED_START_GAIN
    );
}
