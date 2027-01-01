//! What:
//! Which repository paths the dependent-version planner reads:
//! workspace manifests,
//!       the registry configuration,
//! and a package's non-test source files.
//! Why:
//! The planner selects these from the tracked-path list itself,
//! so the provider needs no pathspec support.
//! The rules are the incumbent's:
//! `isWorkspaceManifestPath`
//!      (`dependent-version-bump-policy.ts:66-73`),
//! the manifest pathspec `:(glob)package/*/*/package.json`,
//! `PNPR_CONFIG_PATH`
//!      (`publishable-names.ts:10`) and `isNonTestSourcePath` (`source-imports.ts:38-55`).
//!
//! The `.ts` names here are the TypeScript wrapper's,
//!  deleted on 2026-10-13 in `642b6d72cb`,
//!  where `git show 642b6d72cb^:package/git-policy/cli/src/optional/repository-policy/<name>` reads each:
//!  `dependent-version-bump-policy.ts`,
//! `publishable-names.ts` and `source-imports.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // isWorkspaceManifestPath(path); packageDirectory(manifestPath); isNonTestSourcePath({ directory, path });
//! ```

/// What:
/// The generated registry configuration whose OIDC package list is the publish set.
///       `&[u8]` is a borrowed list of bytes baked into the program.
/// Why:
///  Only packages listed there receive a dependent bump.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const PNPR_CONFIG_PATH = 'package/config/pnpr/config.yaml';
/// ```
pub(crate) const PNPR_CONFIG_PATH: &[u8] = b"package/config/pnpr/config.yaml";

/// What:
/// The file name every workspace manifest has,
/// with the separator before it.
/// Why:
///  A package's directory is its manifest path without this suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANIFEST_SUFFIX = '/package.json';
/// ```
const MANIFEST_SUFFIX: &[u8] = b"/package.json";

/// What:
/// Extensions of source files a bundler follows imports from.
/// Why:
///  A development dependency counts as bundled only when such a file imports it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_EXTENSIONS = ['.ts', '.tsx', '.mts', '.cts', '.js', '.jsx', '.mjs', '.cjs'];
/// ```
const SOURCE_EXTENSIONS: &[&[u8]] = &[
    b".ts", b".tsx", b".mts", b".cts", b".js", b".jsx", b".mjs", b".cjs",
];

/// What:
/// The file-name segment that marks a test file.
/// Why:
///  Test files are not bundled,
/// so their imports decide nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_MARKER = '.test.';
/// ```
const TEST_MARKER: &[u8] = b".test.";

/// What:
/// Whether one byte is the path separator `/`.
/// `&u8` borrows the byte,
/// as `split` hands it over.
/// Why:
///  `split` and `rsplit` take this function by path where a closure would otherwise stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSlashByte = (byte: number) => byte === '/'.charCodeAt(0);
/// ```
fn is_slash_byte(byte: &u8) -> bool {
    return *byte == b'/';
}

/// What:
/// Whether a path is `package/<category>/<name>/package.json`.
/// `.split(...)` yields the `/`-separated segments;
/// `Vec<&[u8]>` collects borrowed views of them.
/// Why:
///  Only such a manifest is a workspace package;
/// the incumbent's candidate test and its tracked-file pathspec both select exactly these paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const segments = path.split('/'); return segments.length === 4 && segments[0] === 'package' && segments[3] === 'package.json';
/// ```
pub fn is_workspace_manifest_path(path: &[u8]) -> bool {
    let segments: Vec<&[u8]> = path.split(is_slash_byte).collect();
    // `matches!` tests a value against a pattern; the slice pattern names all four segments.
    return matches!(segments.as_slice(), [b"package", _, _, b"package.json"]);
}

/// What:
/// The package directory of a workspace manifest path.
/// `.strip_suffix(...)` returns the bytes before the suffix,
/// or nothing when the path does not end with it.
/// Why:
///  Source files are looked up under `<directory>/src/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory = manifestPath.slice(0, -'/package.json'.length);
/// ```
pub(crate) fn package_directory(manifest_path: &[u8]) -> &[u8] {
    return manifest_path
        .strip_suffix(MANIFEST_SUFFIX)
        .unwrap_or(manifest_path);
}

/// What:
///  The workspace package directory a changed path belongs to.
/// Why:
///  Package manifests and shipped files all sit under `package/<category>/<name>/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function package_directory_of(path): Uint8Array | undefined;
/// ```
pub(crate) fn package_directory_of(path: &[u8]) -> Option<&[u8]> {
    if !path.starts_with(b"package/") {
        return None;
    }
    let mut slashes: usize = 0;
    let mut index: usize = 0;
    while index < path.len() {
        if path[index] == b'/' {
            slashes += 1;
            if slashes == 3 {
                return Some(&path[..index]);
            }
        }
        index += 1;
    }
    return None;
}

/// What:
/// Whether a path is non-test source of the package in `directory`.
/// Why:
///  The file must sit under the package's `src/`,
/// end with a source extension,
/// and its name must not contain `.test.`.
/// A sibling directory sharing a prefix
///       (`package/module/ab` for `package/module/a`) does not count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return path.startsWith(`${directory}/src/`) && SOURCE_EXTENSIONS.some(e => name.endsWith(e)) && !name.includes('.test.');
/// ```
pub fn is_non_test_source_path(
    directory: &[u8],
    path: &[u8],
) -> bool {
    // `[a, b].concat()` joins two byte lists into one owned list.
    let prefix: Vec<u8> = [directory, b"/src/"].concat();
    if !path.starts_with(&prefix) {
        return false;
    }
    // `.rsplit(...)` yields segments from the end, so its first item is the file name.
    let name: &[u8] = path.rsplit(is_slash_byte).next().unwrap_or(path);
    let mut has_extension: bool = false;
    for extension in SOURCE_EXTENSIONS {
        if name.ends_with(extension) {
            has_extension = true;
            break;
        }
    }
    // `.windows(n)` yields every run of `n` consecutive bytes.
    let mut is_test: bool = false;
    for window in name.windows(TEST_MARKER.len()) {
        if window == TEST_MARKER {
            is_test = true;
            break;
        }
    }
    return has_extension && !is_test;
}

/// Manifest,
/// configuration and source path selection.
#[cfg(test)]
#[path = "dependent_version_paths_tests.rs"]
mod tests;
