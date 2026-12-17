//! What:
//!  Read the manifest fields that decide which tracked files a package ships:
//!  its name and version,
//!  its `files` list,
//!  and whether its entries point at a built output directory.
//! Why:
//!  `pnpm pack` keeps the files a manifest lists and a few always-included files,
//!  while a manifest whose entries name `dist` or `bundle` ships the output its build
//!  makes from tracked package inputs.
//!  This reader answers from the manifest's exact JSON text, as the dependency facts do,
//!  and reads no file itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const facts = readPackageContentFacts(path, strictText(path, bytes));
//! ```

/// The failure type of a manifest that cannot be used.
use crate::planning_version_bumps_of_dependents::dependent_version_content::WhatMakesAPolicyCheckIncomplete;
/// What:
///  The strict JSON parser used by every manifest reader.
/// Why:
///  The content facts follow `JSON.parse` exactly like the dependency facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { member, parse_json, shape } from './dependent_version_manifest.ts';
/// ```
use crate::planning_version_bumps_of_dependents::dependent_version_manifest::{
    member,
    parse_json,
    shape,
};
/// The JSON value model the parser returns.
use monochromatic_jsonc_edit::JsoncValue;

/// What:
///  Manifest fields whose values name shipped files or directories.
/// Why:
///  A value under `dist` or `bundle` is build output,
///  so tracked package inputs can change the shipped bytes even when the manifest's
///  `files` list omits the inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MANIFEST_PATH_FIELDS = ['bin', 'browser', 'exports', 'files', 'main', 'module', 'typings', 'types'];
/// ```
const MANIFEST_PATH_FIELDS: &[&str] = &[
    "bin", "browser", "exports", "files", "main", "module", "typings", "types",
];

/// What:
///  Package-root directories a build writes rather than checked-in sources.
/// Why:
///  This is the same pair `package/config/pnpr/src/build-plan.ts` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILT_OUTPUT_DIRECTORIES = new Set(['bundle', 'dist']);
/// ```
const BUILT_OUTPUT_DIRECTORIES: &[&str] = &["bundle", "dist"];

/// What:
///  The package facts the shipped-content rule reads.
/// Why:
///  `files` is `None` when the manifest has no `files` field and `Some` when it does,
///  because an absent list packs the package's tracked files while an empty list packs
///  only the always-included files.
///  `builds_output` is true when an entry field or `files` names a path under a
///  built output directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageContentFacts = { name: string; version?: string; files?: string[]; buildsOutput: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackageContentFacts {
    /// The package name.
    pub name: String,
    /// The version,
    /// absent when the manifest declares none.
    pub version: Option<Vec<u16>>,
    /// The `files` whitelist,
    /// or nothing when the manifest has no such array.
    pub files: Option<Vec<String>>,
    /// Whether a manifest path field names a built output directory.
    pub builds_output: bool,
}

/// What:
///  Read one string value as text.
/// Why:
///  A manifest path is text;
///  an unpaired surrogate cannot name a file on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const valueText = (value) => value === undefined ? undefined : new TextDecoder().decode(value);
/// ```
fn value_text(value: &JsoncValue) -> Option<String> {
    let units: &[u16] = value.text_units()?;
    return String::from_utf16(units).ok();
}

/// What:
///  Collect every string leaf of a JSON value in declaration order.
/// Why:
///  Entry fields nest strings in maps and arrays,
///  and each string can name a shipped path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stringLeaves(value: unknown): string[] {
///   if (typeof value === 'string') return [value];
///   if (Array.isArray(value)) return value.flatMap(stringLeaves);
///   if (value && typeof value === 'object') return Object.values(value).flatMap(stringLeaves);
///   return [];
/// }
/// ```
fn string_leaves(
    value: &JsoncValue,
    leaves: &mut Vec<String>,
) {
    if let Some(text) = value_text(value) {
        leaves.push(text);
    }
    if let Some(items) = value.elements() {
        for item in items {
            string_leaves(item, leaves);
        }
    }
    if let Some(entries) = value.entries() {
        for entry in entries {
            string_leaves(&entry.value, leaves);
        }
    }
}

/// What:
///  Whether a manifest path lies under a built output directory.
/// Why:
///  Leading `./` is the spelling manifests use for entry targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const normalized = path.startsWith('./') ? path.slice(2) : path;
/// return BUILT_OUTPUT_DIRECTORIES.has(normalized.split('/')[0]);
/// ```
fn is_built_output_entry(path: &str) -> bool {
    let normalized: &str = path.strip_prefix("./").unwrap_or(path);
    let first: &str = normalized.split('/').next().unwrap_or(normalized);
    return BUILT_OUTPUT_DIRECTORIES.contains(&first);
}

/// What:
///  Read the content facts of one package manifest.
/// Why:
///  `files` must be an array of strings when present;
///  another shape is refused instead of guessed at,
///  because guessing could ship a different set than the pack step does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPackageContentFacts({ path, text }): PackageContentFacts;
/// ```
pub fn read_package_content_facts(
    path: &[u8],
    text: &str,
) -> Result<PackageContentFacts, WhatMakesAPolicyCheckIncomplete> {
    let value: JsoncValue = parse_json(path, text)?;
    let Some(entries) = value.entries() else {
        return Err(shape(path, "is not a JSON object"));
    };
    let Some(name_units) = member(entries, "name").and_then(JsoncValue::text_units) else {
        return Err(shape(path, "has no string \"name\""));
    };
    let Ok(name) = String::from_utf16(name_units) else {
        return Err(shape(
            path,
            "has a \"name\" holding an unpaired UTF-16 surrogate",
        ));
    };
    let version: Option<Vec<u16>> = match member(entries, "version") {
        None => None,
        Some(found) => match found.text_units() {
            Some(units) => Some(units.to_vec()),
            None => return Err(shape(path, "has a non-string \"version\"")),
        },
    };
    let files: Option<Vec<String>> = match member(entries, "files") {
        None => None,
        Some(found) => {
            let Some(items) = found.elements() else {
                return Err(shape(path, "has a non-array \"files\""));
            };
            let mut paths: Vec<String> = Vec::new();
            for item in items {
                let Some(entry) = value_text(item) else {
                    return Err(shape(path, "has a \"files\" entry that is not a string"));
                };
                paths.push(entry);
            }
            Some(paths)
        }
    };
    let mut leaves: Vec<String> = Vec::new();
    for field in MANIFEST_PATH_FIELDS {
        if let Some(found) = member(entries, field) {
            string_leaves(found, &mut leaves);
        }
    }
    let builds_output: bool = leaves.iter().any(|path: &String| {
        return is_built_output_entry(path.as_str());
    });
    return Ok(PackageContentFacts {
        name,
        version,
        files,
        builds_output,
    });
}

/// Manifest path-field controls stay out of the release executable.
#[cfg(test)]
#[path = "dependent_version_manifest_content_tests.rs"]
mod tests;
