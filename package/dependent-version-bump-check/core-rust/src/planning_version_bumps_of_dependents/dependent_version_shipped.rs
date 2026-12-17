//! What:
//!  Decide whether a repository path is part of a package's shipped content.
//! Why:
//!  `pnpm pack` ships files named by the manifest's `files` list,
//!  files npm always includes,
//!  and every tracked file when the manifest has no `files` list.
//!  A package whose manifest points at a built output directory (`dist` or `bundle`)
//!  also ships what its build makes from tracked source and build files,
//!  so those inputs count even when the output itself is not tracked.
//!  Test files count only when the `files` list or the absent list ships them directly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // isShippedPath({ packageDirectory, path, manifest });
//! ```

/// What:
///  The manifest facts the shipped-content rule reads.
/// Why:
///  The `files` list and built output flag decide which tracked paths count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PackageContentFacts } from './dependent_version_manifest_content.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_manifest_content::PackageContentFacts;
/// What:
///  The source-file test the built-input rule shares with the dependent planner.
/// Why:
///  A test file does not become built output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { is_non_test_source_path } from './dependent_version_paths.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_paths::is_non_test_source_path;

/// What:
///  The file name npm always packs from the package root.
/// Why:
///  The packed manifest names the package's identity and is never omitted by `files`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANIFEST_NAME = 'package.json';
/// ```
const MANIFEST_NAME: &[u8] = b"package.json";

/// What:
///  Root file prefixes npm always packs.
/// Why:
///  README and licence files stay in the tarball even when `files` does not name them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALWAYS_INCLUDED_PREFIXES = ['readme', 'license', 'licence', 'copying', 'notice'];
/// ```
const ALWAYS_INCLUDED_PREFIXES: &[&[u8]] =
    &[b"readme", b"license", b"licence", b"copying", b"notice"];

/// What:
///  Root build files a manifest's built output reads.
/// Why:
///  Changing the build task, compiler settings or bundler settings changes `dist` or `bundle`
///  even though the file is not inside `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_CONFIGURATION_NAMES = ['task.ts', 'tsconfig.json'];
/// ```
const BUILD_CONFIGURATION_NAMES: &[&[u8]] = &[b"task.ts", b"tsconfig.json"];

/// What:
///  Whether a relative path starts with an always-included root file name.
/// Why:
///  A nested file of the same name is not one of the files npm always includes at the package root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAlwaysIncludedRootFile(relative): boolean;
/// ```
fn is_always_included_root_file(relative: &[u8]) -> bool {
    if relative.contains(&b'/') {
        return false;
    }
    if relative == MANIFEST_NAME {
        return true;
    }
    let mut lower: Vec<u8> = Vec::with_capacity(relative.len());
    for byte in relative {
        lower.push(byte.to_ascii_lowercase());
    }
    for prefix in ALWAYS_INCLUDED_PREFIXES {
        if lower.starts_with(prefix) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether a relative path is a build file outside `src` that changes built output.
/// Why:
///  The build task and bundler or compiler configuration are inputs of the same output as `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function is_build_configuration(relative): boolean;
/// ```
fn is_build_configuration(relative: &[u8]) -> bool {
    if relative.contains(&b'/') {
        return BUILD_CONFIGURATION_NAMES.contains(&relative);
    }
    let name: String = String::from_utf8_lossy(relative).into_owned();
    return name.starts_with("rolldown.") && name.ends_with(".config.ts");
}

/// What:
///  Whether one character of a glob pattern matches one path byte.
/// Why:
///  `*` matches any run without `/`, `?` matches one non-`/` byte;
///  anything else matches itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function globByteMatches(patternByte, pathByte): boolean;
/// ```
fn glob_byte_matches(
    pattern: u8,
    path: u8,
) -> bool {
    if pattern == b'?' {
        return path != b'/';
    }
    return pattern == path;
}

/// What:
///  Whether a path matches a glob pattern where `*` does not cross `/` and `**` does.
/// Why:
///  Manifest `files` patterns are glob patterns;
///  the repository uses plain names, directories and `locale/*.json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function glob_matches(pattern, text): boolean; // recursive walk over pattern and text
/// ```
fn glob_matches(
    pattern: &[u8],
    text: &[u8],
) -> bool {
    if pattern.is_empty() {
        return text.is_empty();
    }
    if pattern.starts_with(b"**") {
        let rest: &[u8] = &pattern[2..];
        for index in 0..=text.len() {
            if glob_matches(rest, &text[index..]) {
                return true;
            }
        }
        return false;
    }
    if pattern[0] == b'*' {
        let rest: &[u8] = &pattern[1..];
        for index in 0..=text.len() {
            if index > 0 && text[index - 1] == b'/' {
                return glob_matches(rest, &text[index - 1..]);
            }
            if glob_matches(rest, &text[index..]) {
                return true;
            }
        }
        return false;
    }
    if text.is_empty() {
        return false;
    }
    if !glob_byte_matches(pattern[0], text[0]) {
        return false;
    }
    return glob_matches(&pattern[1..], &text[1..]);
}

/// What:
///  Whether one manifest `files` entry includes a relative path.
/// Why:
///  An entry without a glob names one file or a directory whose whole tree ships;
///  a glob matches the path itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entry_matches(entry, relative): boolean;
/// ```
fn entry_matches(
    entry: &str,
    relative: &[u8],
) -> bool {
    let trimmed: &str = entry.strip_prefix("./").unwrap_or(entry);
    let directory_marker: bool = trimmed.ends_with('/');
    let trimmed: &str = trimmed.trim_end_matches('/');
    if trimmed.is_empty() {
        return false;
    }
    let pattern: &[u8] = trimmed.as_bytes();
    let has_glob: bool = pattern.contains(&b'*') || pattern.contains(&b'?');
    if has_glob {
        return glob_matches(pattern, relative);
    }
    if relative == pattern {
        return true;
    }
    let mut prefix: Vec<u8> = pattern.to_vec();
    prefix.push(b'/');
    if relative.starts_with(prefix.as_slice()) {
        return true;
    }
    let _ = directory_marker;
    return false;
}

/// What:
///  Whether a manifest `files` list ships a relative path.
/// Why:
///  Later entries decide against earlier ones,
///  and a leading `!` excludes paths an earlier entry included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function files_list_matches(files, relative): boolean;
/// ```
fn files_list_matches(
    files: &[String],
    relative: &[u8],
) -> bool {
    let mut included: bool = false;
    for entry in files {
        if let Some(excluded) = entry.strip_prefix('!') {
            if entry_matches(excluded, relative) {
                included = false;
            }
        } else if entry_matches(entry, relative) {
            included = true;
        }
    }
    return included;
}

/// What:
///  Whether a path inside a package directory is shipped.
/// Why:
///  The path must be under the package directory;
///  then the manifest's always-included files,
///  its `files` list (or its absence),
///  and tracked build inputs of a built output entry decide the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function path_is_shipped({ packageDirectory, path, manifest }): boolean;
/// ```
pub fn path_is_shipped(
    package_directory: &[u8],
    path: &[u8],
    manifest: &PackageContentFacts,
) -> bool {
    let mut prefix: Vec<u8> = package_directory.to_vec();
    prefix.push(b'/');
    let Some(relative) = path.strip_prefix(prefix.as_slice()) else {
        return false;
    };
    if is_always_included_root_file(relative) {
        return true;
    }
    if let Some(files) = &manifest.files {
        if files_list_matches(files.as_slice(), relative) {
            return true;
        }
    } else {
        return true;
    }
    if manifest.builds_output {
        if relative.starts_with(b"src/") && is_non_test_source_path(package_directory, path) {
            return true;
        }
        if is_build_configuration(relative) {
            return true;
        }
    }
    return false;
}

/// Shipped-content membership controls.
#[cfg(test)]
#[path = "dependent_version_shipped_tests.rs"]
mod tests;
