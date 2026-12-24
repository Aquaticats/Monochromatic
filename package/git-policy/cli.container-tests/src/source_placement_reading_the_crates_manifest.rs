//! What:
//!  Reading the `[[test]]` path roots out of a crate's `Cargo.toml`.
//! Why:
//!  A test target root ends in `_tests.rs` like a sidecar and follows no subject,
//!  and the manifest is the only place that names where it stands.
//!  A crate with no manifest is a fixture with no target of its own and answers an empty set.
//!  Captured from `native-source-folder-placement-reading-the-crates-manifest.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { testTargetRootsOf } from './native-source-folder-placement-reading-the-crates-manifest.ts';
//! ```

/// Import line scanning for the manifest and helper text.
use crate::source_placement_text_lines::lines_of;
/// Import sorted set for test target roots.
use std::collections::BTreeSet;
/// Import filesystem reading for the injected crate root.
use std::io;
/// Import paths for the crate root and manifest.
use std::path::Path;

/// The text one manifest line assigns to a key,
/// when the line writes `key = "..."`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathValueIn({ line, key }: { line: string; key: string }): { text?: string }
/// ```
fn path_value_in(
    line: &str,
    key: &str,
) -> Option<String> {
    let prefix_with_space: String = format!("{key} ");
    let prefix_equals: String = format!("{key}=");
    if !line.starts_with(&prefix_with_space) && !line.starts_with(&prefix_equals) {
        return None;
    }
    // What follows the key, with spaces before its `=` taken off.
    let after: &str = line[key.len()..].trim_start();
    if !after.starts_with('=') {
        return None;
    }
    // The value's text, beginning at the quote after the `=`.
    let written: &str = after[1..].trim_start();
    if !written.starts_with('"') {
        return None;
    }
    // Where the value's closing quote stands.
    let close: usize = written[1..].find('"')?;
    return Some(written[1..1 + close].to_string());
}

/// The crate manifest's text,
/// or empty when the crate holds no manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function theCratesManifest({ crateRoot }: { crateRoot: string }): Promise<string>
/// ```
pub fn the_crates_manifest(crate_root: &Path) -> Result<String, String> {
    match std::fs::read_to_string(crate_root.join("Cargo.toml")) {
        Ok(text) => return Ok(text),
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(String::new());
            }
            return Err(format!(
                "The crate manifest '{}' could not be read: {error}",
                crate_root.join("Cargo.toml").to_string_lossy()
            ));
        }
    }
}

/// The test target roots the crate's manifest names,
/// as paths under `src/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function testTargetRootsOf({ crateRoot }: { crateRoot: string }): Promise<Set<string>>
/// ```
pub fn test_target_roots_of(crate_root: &Path) -> Result<BTreeSet<String>, String> {
    // The manifest's whole text.
    let text: String = the_crates_manifest(crate_root)?;
    // The test target paths found so far.
    let mut targets: BTreeSet<String> = BTreeSet::new();
    // Whether the lines being read stand in a `[[test]]` section.
    let mut in_a_test_section: bool = false;
    for line in lines_of(&text) {
        // The line without indentation.
        let trimmed: &str = line.trim();
        if trimmed.starts_with('[') {
            in_a_test_section = trimmed == "[[test]]";
            continue;
        }
        if !in_a_test_section {
            continue;
        }
        // The path this line assigns, when it assigns one.
        if let Some(path) = path_value_in(trimmed, "path")
            && let Some(rest) = path.strip_prefix("src/")
        {
            targets.insert(rest.to_string());
        }
    }
    return Ok(targets);
}
