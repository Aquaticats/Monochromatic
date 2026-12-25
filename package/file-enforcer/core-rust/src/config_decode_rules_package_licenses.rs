//! What:
//!  Decode the `package-licenses` rule kind and check the texts it names:
//! the shared license texts,
//! the per-package texts and each requirement's text source.
//! Why:
//!  Its checks read two tables together,
//! so they stay beside the decoder that fills them;
//!  split out of `config_decode_rules_built_in_kinds`,
//! which keeps the simpler kinds,
//! and of `config_decode_rules`,
//! which keeps the dispatcher.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // config_decode_rules_package_licenses.ts
//! function decodePackageLicenses(...): RuleConfig
//! function decodePackageTexts(...): Record<string, PackageText> | undefined
//! ```

/// What:
///  Imports `is_repo_relative` from `crate::config_decode`.
/// Why:
///  Both license tables accept only repo-relative paths,
/// so one predicate decides what a safe relative path is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isRepoRelative } from './configDecode';
/// ```
use crate::config_decode::is_repo_relative;
/// What:
///  Imports `repo_path` from `crate::config_decode_rules_path_and_mode_readers`.
/// Why:
///  The `template` field is a repo-relative path read the same way as in other kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repoPath } from './configDecodeRulesPathAndModeReaders';
/// ```
use crate::config_decode_rules_path_and_mode_readers::repo_path;
/// Imports `pointer_segment` from `crate::config_locations`.
use crate::config_locations::pointer_segment;
/// Imports `LicenseRequirement`,
/// `PackageText` from `crate::config_parts`.
use crate::config_parts::{
    LicenseRequirement,
    PackageText,
};
/// Imports `Reader` from `crate::config_reader`.
use crate::config_reader::Reader;
/// Imports `RuleConfig` from `crate::config_types`.
use crate::config_types::RuleConfig;
/// Imports `Map`,
/// `Value` from `serde_json`.
use serde_json::{
    Map,
    Value,
};
/// Imports `BTreeMap` from `std::collections`.
use std::collections::BTreeMap;

/// Decodes the fields of a `package-licenses` rule into a `RuleConfig`,
/// recording every problem in the reader.
pub(crate) fn decode_package_licenses(
    reader: &mut Reader,
    object: &Map<String, Value>,
    pointer: &str,
    id: String,
) -> RuleConfig {
    reader.reject_unknown(
        object,
        pointer,
        &[
            "kind",
            "id",
            "manifests",
            "directory",
            "texts",
            "packageTexts",
            "requires",
        ],
    );
    let manifests = reader.text_list(object, "manifests", pointer);
    let directory = reader.text(object, "directory", pointer);
    let texts = reader.text_map(object, "texts", pointer);
    for (license, path) in &texts {
        if !is_repo_relative(path) {
            let message =
                format!("{path:?} must be a relative path without empty, . or .. segments");
            reader.error(
                &format!("{pointer}/texts/{}", pointer_segment(license)),
                &message,
            );
        }
    }
    let package_texts = decode_package_texts(reader, object, pointer);
    if let Some(map) = &package_texts {
        check_package_text_paths(reader, &texts, map, &directory, pointer);
    }
    let mut requires: Vec<LicenseRequirement> = Vec::new();
    let items = reader.array(object, "requires", pointer);
    for (index, item) in items.iter().enumerate() {
        let item_pointer = format!("{pointer}/requires/{index}");
        if let Some(entry) = reader.object(item, &item_pointer) {
            reader.reject_unknown(entry, &item_pointer, &["contains", "operand", "texts"]);
            let contains = reader.optional_text(entry, "contains", &item_pointer);
            let operand = reader.optional_text(entry, "operand", &item_pointer);
            match (&contains, &operand) {
                (Some(_), Some(_)) => reader.error(
                    &item_pointer,
                    "names both \"contains\" and \"operand\"; keep exactly one",
                ),
                (None, None) => reader.error(
                    &item_pointer,
                    "is missing the required key \"contains\" or \"operand\"",
                ),
                (Some(_), None) | (None, Some(_)) => {}
            }
            let needed = reader.text_list(entry, "texts", &item_pointer);
            for license in &needed {
                check_one_text_source(
                    reader,
                    &texts,
                    package_texts.as_ref(),
                    license,
                    &item_pointer,
                );
            }
            requires.push(LicenseRequirement {
                contains,
                operand,
                texts: needed,
            });
        }
    }
    return RuleConfig::PackageLicenses {
        id,
        manifests,
        directory,
        texts,
        package_texts,
        requires,
    };
}

/// What:
///  Decode the `packageTexts` table:
/// license id to the text spec each package renders from its own copyright line.
/// Why:
///  A package text names its file inside the package,
///  one shared template,
///  and the copyright line of each package that needs it,
/// so a fork of another author never receives another author's line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodePackageTexts(reader: Reader, object: Record<string, unknown>, pointer: string): Record<string, PackageText> | undefined
/// ```
fn decode_package_texts(
    reader: &mut Reader,
    object: &Map<String, Value>,
    pointer: &str,
) -> Option<BTreeMap<String, PackageText>> {
    let map_pointer = format!("{pointer}/packageTexts");
    let value = match object.get("packageTexts") {
        None | Some(Value::Null) => return None,
        Some(value) => value,
    };
    let map = reader.object(value, &map_pointer)?;
    let mut texts: BTreeMap<String, PackageText> = BTreeMap::new();
    for (license, raw) in map {
        let license_pointer = format!("{map_pointer}/{}", pointer_segment(license));
        let Some(entry) = reader.object(raw, &license_pointer) else {
            continue;
        };
        reader.reject_unknown(entry, &license_pointer, &["path", "template", "copyrights"]);
        let path = reader.text(entry, "path", &license_pointer);
        if !is_repo_relative(&path) {
            let message = format!(
                "{path:?} must be a relative path inside each package without empty, . or .. segments"
            );
            reader.error(&format!("{license_pointer}/path"), &message);
        }
        let template = repo_path(reader, entry, "template", &license_pointer);
        let copyrights = reader.text_map(entry, "copyrights", &license_pointer);
        check_copyrights(reader, &copyrights, &license_pointer);
        texts.insert(
            license.clone(),
            PackageText {
                path,
                template,
                copyrights,
            },
        );
    }
    return Some(texts);
}

/// What:
///  Report a copyright table entry that names no package directory or holds no line.
/// Why:
///  A copyright line is looked up by the package's repo-relative directory,
///  and a blank line would render a license that names no author.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkCopyrights(reader: Reader, copyrights: Record<string, string>, pointer: string): void
/// ```
fn check_copyrights(
    reader: &mut Reader,
    copyrights: &BTreeMap<String, String>,
    pointer: &str,
) {
    for (package_dir, line) in copyrights {
        let entry_pointer = format!("{pointer}/copyrights/{}", pointer_segment(package_dir));
        if !is_repo_relative(package_dir) {
            let message = format!(
                "{package_dir:?} must be a relative package directory without empty, . or .. segments"
            );
            reader.error(&entry_pointer, &message);
        }
        if line.trim().is_empty() {
            reader.error(
                &entry_pointer,
                "must name the upstream author's copyright line",
            );
        }
    }
}

/// What:
///  Report a package text whose path stays outside the package,
///  or that lands on a path another text already owns.
/// Why:
///  A package text's path is relative to each package directory,
///  so an absolute path or a `..` segment would write outside the package,
///  and two ids over one path would leave which text owns the file undecided.
///  A shared text lands at `<directory>/<id>.txt` in each package,
///  so a package text naming that same file would collide with it silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkPackageTextPaths(reader: Reader, texts: Record<string, string>, packageTexts: Record<string, PackageText>, directory: string, pointer: string): void
/// ```
fn check_package_text_paths(
    reader: &mut Reader,
    texts: &BTreeMap<String, String>,
    package_texts: &BTreeMap<String, PackageText>,
    directory: &str,
    pointer: &str,
) {
    let mut owners: BTreeMap<String, String> = BTreeMap::new();
    for license in texts.keys() {
        let target = format!("{directory}/{license}.txt");
        owners.insert(target, license.clone());
    }
    for (license, package_text) in package_texts {
        let license_pointer = format!("{pointer}/packageTexts/{}", pointer_segment(license));
        let relative = &package_text.path;
        if !is_repo_relative(relative) {
            let message =
                format!("{relative:?} must be a relative path without empty, . or .. segments");
            reader.error(&format!("{license_pointer}/path"), &message);
        }
        if let Some(previous) = owners.insert(relative.clone(), license.clone()) {
            let message = format!(
                "{previous:?} and {license:?} both name {relative:?}; one path holds one text"
            );
            reader.error(&format!("{license_pointer}/path"), &message);
        }
    }
}

/// What:
///  Report a requirement that names a text in neither table,
///  or in both.
/// Why:
///  Each id is either one repository-wide text or the text each package carries,
///  and a requirement that names neither can never be satisfied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkOneTextSource(reader: Reader, texts: Record<string, string>, packageTexts: Record<string, PackageText> | undefined, license: string, pointer: string): void
/// ```
fn check_one_text_source(
    reader: &mut Reader,
    texts: &BTreeMap<String, String>,
    package_texts: Option<&BTreeMap<String, PackageText>>,
    license: &str,
    pointer: &str,
) {
    let shared = texts.contains_key(license);
    let per_package = match package_texts {
        Some(map) => map.contains_key(license),
        None => false,
    };
    let texts_pointer = format!("{pointer}/texts");
    match (shared, per_package) {
        (true, true) => reader.error(
            &texts_pointer,
            &format!("{license:?} is a key of both texts and packageTexts; keep it in one of them"),
        ),
        (false, false) => reader.error(
            &texts_pointer,
            &format!("{license:?} is not a key of texts or packageTexts"),
        ),
        (true, false) | (false, true) => {}
    }
}
