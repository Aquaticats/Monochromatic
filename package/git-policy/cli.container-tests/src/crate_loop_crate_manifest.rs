//! What:
//!  The two facts a crate manifest gives the loop reading:
//!  the files its targets start from and the name of its library.
//! Why:
//!  A target's `path` under `src` is a compilation root and a test,
//!  bench or example target is built only when testing,
//!  while a use in an executable target reaches the library by its own name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-crate-manifest.ts
//! ```

// The prefix a manifest writes before a path under `src`.
const SOURCE_PREFIX: &str = "src/";
// The section that starts the library target.
const LIBRARY_SECTION: &str = "[lib]";
// The section that starts one executable target.
const BINARY_SECTION: &str = "[[bin]]";
// The section that starts one test target.
const TEST_SECTION: &str = "[[test]]";
// The section that starts one benchmark target.
const BENCH_SECTION: &str = "[[bench]]";
// The section that starts one example target.
const EXAMPLE_SECTION: &str = "[[example]]";

/// One file the compiler starts a target from,
/// relative to `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateRoot = { path: string; testOnly: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CrateRoot {
    // The root file, relative to the crate's source folder.
    pub path: String,
    // Whether the target is built only when testing.
    pub test_only: bool,
}

// The quoted text of one `name = "value"` line, when the line writes it.
pub(crate) fn value_of(line: &str, name: &str) -> Option<String> {
    let prefix: String = format!("{name} = ");
    let rest: &str = line.strip_prefix(&prefix)?;
    if !(rest.starts_with('"') && rest.ends_with('"')) {
        return None;
    }
    if rest.len() < 2 {
        return Some(String::new());
    }
    return Some(rest[1..rest.len() - 1].to_string());
}

/// Read the crate roots a manifest names,
/// in manifest order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// crateRootsOf({ manifestText });
/// ```
pub fn crate_roots_of(manifest_text: &str) -> Vec<CrateRoot> {
    let mut roots: Vec<CrateRoot> = Vec::new();
    let mut section: String = String::new();
    for line in manifest_text.split('\n') {
        let trimmed: &str = line.trim();
        if trimmed.starts_with('[') {
            section = trimmed.to_string();
            continue;
        }
        if !trimmed.starts_with("path") {
            continue;
        }
        let written: String = match value_of(trimmed, "path") {
            Some(value) => value,
            None => continue,
        };
        let under_source: &str = match written.strip_prefix(SOURCE_PREFIX) {
            Some(rest) => rest,
            None => continue,
        };
        let test_only: bool = section == TEST_SECTION
            || section == BENCH_SECTION
            || section == EXAMPLE_SECTION;
        if !test_only && (section != LIBRARY_SECTION) && (section != BINARY_SECTION) {
            continue;
        }
        roots.push(CrateRoot {
            path: under_source.to_string(),
            test_only,
        });
    }
    return roots;
}

/// The name the crate's library target is written with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// libraryNameOf({ manifestText });
/// ```
pub fn library_name_of(manifest_text: &str) -> Option<String> {
    let mut section: String = String::new();
    for line in manifest_text.split('\n') {
        let trimmed: &str = line.trim();
        if trimmed.starts_with('[') {
            section = trimmed.to_string();
            continue;
        }
        if section != LIBRARY_SECTION {
            continue;
        }
        if let Some(value) = value_of(trimmed, "name") {
            return Some(value);
        }
    }
    return None;
}
