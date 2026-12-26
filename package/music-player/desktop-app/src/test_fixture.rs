//! Committed fixture files under the package,
//! found from `CARGO_MANIFEST_DIR` so a test finds them from any working directory.

/// Imports the owned path type.
/// What:
///     `PathBuf` is a heap-owned filesystem path;
///     its sibling `Path` is a borrowed view that cannot outlive the string it borrows from.
/// Why:
///     the helper builds a fresh path from the manifest directory and returns it,
///     so the path must own its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
/// `fixture_folder` is the path of the package's `fixture` folder.
/// Why:
/// every fixture reader starts there whatever directory the test process runs in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixtureFolder = () => join(manifestDirectory, "fixture");
/// ```
pub(crate) fn fixture_folder() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixture");
}

/// What:
/// `fixture(name)` is the path of one committed fixture file under the package.
/// Why:
/// the decode and read-ahead tests read the same tones by one lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = (name: string) => join(fixtureFolder(), name);
/// ```
pub(crate) fn fixture(name: &str) -> PathBuf {
    return fixture_folder().join(name);
}
