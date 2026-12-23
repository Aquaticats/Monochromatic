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

/// What:
///  `SOURCE_PREFIX` is the `src/` prefix a manifest writes before a target path under the source folder.
/// Why:
///  `crate_roots_of` strips exactly this prefix to turn a manifest `path` into a file relative to `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_PREFIX = 'src/';
/// ```
const SOURCE_PREFIX: &str = "src/";
/// What:
///  `LIBRARY_SECTION` is the manifest section header that starts the crate's library target.
/// Why:
///  `crate_roots_of` and `library_name_of` accept a `path` or `name` line only under this section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIBRARY_SECTION = '[lib]';
/// ```
const LIBRARY_SECTION: &str = "[lib]";
/// What:
///  `BINARY_SECTION` is the manifest section header that starts one executable target.
/// Why:
///  a `path` under this section is a compilation root that is always built,
///  unlike a test root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BINARY_SECTION = '[[bin]]';
/// ```
const BINARY_SECTION: &str = "[[bin]]";
/// What:
///  `TEST_SECTION` is the manifest section header that starts one integration-test target.
/// Why:
///  a root under this section counts as built only when testing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_SECTION = '[[test]]';
/// ```
const TEST_SECTION: &str = "[[test]]";
/// What:
///  `BENCH_SECTION` is the manifest section header that starts one benchmark target.
/// Why:
///  a root under this section counts as built only when testing,
///  like a test root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BENCH_SECTION = '[[bench]]';
/// ```
const BENCH_SECTION: &str = "[[bench]]";
/// What:
///  `EXAMPLE_SECTION` is the manifest section header that starts one example target.
/// Why:
///  a root under this section counts as built only when testing,
///  like a test root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXAMPLE_SECTION = '[[example]]';
/// ```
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
    /// The root file of the target,
    /// relative to the crate's `src` folder,
    /// so a use path inside it starts at the same place.
    pub path: String,
    /// Whether the target is built only when testing (test,
    /// bench or example),
    /// so a loop through it counts differently from one through the library.
    pub test_only: bool,
}

/// What:
///  read the quoted value of one `name = "value"` manifest line,
///  or nothing when the line is another line or writes no quoted text.
/// Why:
///  `crate_roots_of` and `library_name_of` need the `path` and `name` texts without a TOML parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.match(new RegExp(`^${name} = "(.*)"$`))?.[1];
/// ```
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
