//! What:
//!  Decode the eight rule kinds this crate implements itself:
//! `concat`,
//! `mode-only`,
//! `package-licenses`,
//! `mirror`,
//! `toml-keys`,
//! `json-keys`,
//! `mise-path-list`,
//! `split-lines`
//! and `publish-exports`.
//! Why:
//!  The accepted keys of a kind belong next to the fields that read them,
//! the same names the derived schema lists;
//!  split out of `config_decode_rules`,
//! which keeps the dispatcher.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // config_decode_rules_built_in_kinds.ts
//! function decodeConcat(...): RuleConfig
//! function decodeModeOnly(...): RuleConfig
//! function decodePackageLicenses(...): RuleConfig
//! function decodeMirror(...): RuleConfig
//! function decodeTomlKeys(...): RuleConfig
//! function decodeJsonKeys(...): RuleConfig
//! function decodeMisePathList(...): RuleConfig
//! ```

/// Imports `is_octal_mode`,
/// `is_repo_relative` from `crate::config_decode`.
use crate::config_decode::{
    is_octal_mode,
    is_repo_relative,
};
/// Imports `decode_edits` from `crate::config_decode_rules_key_edits`.
use crate::config_decode_rules_key_edits::decode_edits;
/// Imports `mode_text`,
/// `repo_path` from `crate::config_decode_rules_path_and_mode_readers`.
use crate::config_decode_rules_path_and_mode_readers::{
    mode_text,
    repo_path,
};
/// Imports `pointer_segment` from `crate::config_locations`.
use crate::config_locations::pointer_segment;
/// Imports `LicenseRequirement`,
/// `PackageText`,
/// `TomlBlock` from `crate::config_parts`.
use crate::config_parts::{
    LicenseRequirement,
    PackageText,
    TomlBlock,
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

/// Decodes the fields of a `concat` rule into a `RuleConfig`,
/// recording every problem in the reader.
pub(crate) fn decode_concat(
    reader: &mut Reader,
    object: &Map<String, Value>,
    pointer: &str,
    id: String,
) -> RuleConfig {
    reader.reject_unknown(object, pointer, &["kind", "id", "output", "parts", "mode"]);
    let output = repo_path(reader, object, "output", pointer);
    let items = reader.array(object, "parts", pointer);
    let mut parts = Vec::new();
    for (index, item) in items.iter().enumerate() {
        parts.push(reader.value_expr(item, &format!("{pointer}/parts/{index}")));
    }
    let mode = reader.optional_text(object, "mode", pointer);
    if let Some(text) = &mode
        && !is_octal_mode(text)
    {
        reader.error(
            &format!("{pointer}/mode"),
            &format!("{text:?} must be three or four octal digits"),
        );
    }
    return RuleConfig::Concat {
        id,
        output,
        parts,
        mode,
    };
}

/// Decodes the fields of a `mode-only` rule into a `RuleConfig`,
/// recording every problem in the reader.
pub(crate) fn decode_mode_only(
    reader: &mut Reader,
    object: &Map<String, Value>,
    pointer: &str,
    id: String,
) -> RuleConfig {
    reader.reject_unknown(object, pointer, &["kind", "id", "path", "mode"]);
    let path = repo_path(reader, object, "path", pointer);
    let mode = mode_text(reader, object, "mode", pointer);
    return RuleConfig::ModeOnly {
        id,
        path,
        mode,
    };
}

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
        &["kind", "id", "manifests", "directory", "texts", "packageTexts", "requires"],
    );
    let manifests = reader.text_list(object, "manifests", pointer);
    let directory = reader.text(object, "directory", pointer);
    let texts = reader.text_map(object, "texts", pointer);
    for (license, path) in &texts {
        if !is_repo_relative(path) {
            let message = format!("{path:?} must be a relative path without empty, . or .. segments");
            reader.error(&format!("{pointer}/texts/{}", pointer_segment(license)), &message);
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
                check_one_text_source(reader, &texts, package_texts.as_ref(), license, &item_pointer);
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
            let message = format!("{path:?} must be a relative path inside each package without empty, . or .. segments");
            reader.error(&format!("{license_pointer}/path"), &message);
        }
        let template = repo_path(reader, entry, "template", &license_pointer);
        let copyrights = reader.text_map(entry, "copyrights", &license_pointer);
        check_copyrights(reader, &copyrights, &license_pointer);
        texts.insert(license.clone(), PackageText { path, template, copyrights });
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
fn check_copyrights(reader: &mut Reader, copyrights: &BTreeMap<String, String>, pointer: &str) {
    for (package_dir, line) in copyrights {
        let entry_pointer = format!("{pointer}/copyrights/{}", pointer_segment(package_dir));
        if !is_repo_relative(package_dir) {
            let message = format!("{package_dir:?} must be a relative package directory without empty, . or .. segments");
            reader.error(&entry_pointer, &message);
        }
        if line.trim().is_empty() {
            reader.error(&entry_pointer, "must name the upstream author's copyright line");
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
            let message = format!("{relative:?} must be a relative path without empty, . or .. segments");
            reader.error(&format!("{license_pointer}/path"), &message);
        }
        if let Some(previous) = owners.insert(relative.clone(), license.clone()) {
            let message = format!("{previous:?} and {license:?} both name {relative:?}; one path holds one text");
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
        (true, false) | (false, true) => {},
    }
}

/// Decodes the fields of a `mirror` rule into a `RuleConfig`,
/// recording every problem in the reader.
pub(crate) fn decode_mirror(
    reader: &mut Reader,
    object: &Map<String, Value>,
    pointer: &str,
    id: String,
) -> RuleConfig {
    reader.reject_unknown(object, pointer, &["kind", "id", "from", "to"]);
    let from = repo_path(reader, object, "from", pointer);
    let to = repo_path(reader, object, "to", pointer);
    return RuleConfig::Mirror {
        id,
        from,
        to,
    };
}

/// Decodes the fields of a `toml-keys` rule into a `RuleConfig`,
/// recording every problem in the reader.
pub(crate) fn decode_toml_keys(
    reader: &mut Reader,
    object: &Map<String, Value>,
    pointer: &str,
    id: String,
) -> RuleConfig {
    reader.reject_unknown(
        object,
        pointer,
        &["kind", "id", "manifests", "onlyDirs", "edits", "blocks"],
    );
    let manifests = reader.text_list(object, "manifests", pointer);
    let only_dirs = reader.optional_text_list(object, "onlyDirs", pointer);
    let edits = decode_edits(reader, object, pointer);
    let mut blocks: Vec<TomlBlock> = Vec::new();
    let block_items = reader.array(object, "blocks", pointer);
    for (index, item) in block_items.iter().enumerate() {
        let item_pointer = format!("{pointer}/blocks/{index}");
        if let Some(entry) = reader.object(item, &item_pointer) {
            reader.reject_unknown(entry, &item_pointer, &["absentPath", "text"]);
            let absent_path = reader.text_list(entry, "absentPath", &item_pointer);
            let text = match entry.get("text") {
                Some(raw) => reader.value_expr(raw, &format!("{item_pointer}/text")),
                None => {
                    reader.error(&item_pointer, "is missing the required key \"text\"");
                    crate::config_parts::ValueExpr::Text(String::new())
                }
            };
            blocks.push(TomlBlock {
                absent_path,
                text,
            });
        }
    }
    return RuleConfig::TomlKeys {
        id,
        manifests,
        only_dirs,
        edits,
        blocks,
    };
}

/// Decodes the fields of a `json-keys` rule into a `RuleConfig`,
/// recording every problem in the reader.
pub(crate) fn decode_json_keys(
    reader: &mut Reader,
    object: &Map<String, Value>,
    pointer: &str,
    id: String,
) -> RuleConfig {
    reader.reject_unknown(
        object,
        pointer,
        &["kind", "id", "manifests", "onlyDirs", "edits"],
    );
    let manifests = reader.text_list(object, "manifests", pointer);
    let only_dirs = reader.optional_text_list(object, "onlyDirs", pointer);
    let edits = decode_edits(reader, object, pointer);
    return RuleConfig::JsonKeys {
        id,
        manifests,
        only_dirs,
        edits,
    };
}

/// Decodes the fields of a `publish-exports` rule into a `RuleConfig`,
/// recording every problem in the reader.
pub(crate) fn decode_publish_exports(
    reader: &mut Reader,
    object: &Map<String, Value>,
    pointer: &str,
    id: String,
) -> RuleConfig {
    reader.reject_unknown(object, pointer, &["kind", "id", "manifests"]);
    let manifests = reader.text_list(object, "manifests", pointer);
    return RuleConfig::PublishExports {
        id,
        manifests,
    };
}

/// Decodes the fields of a `mise-path-list` rule into a `RuleConfig`,
/// recording every problem in the reader.
pub(crate) fn decode_mise_path_list(
    reader: &mut Reader,
    object: &Map<String, Value>,
    pointer: &str,
    id: String,
) -> RuleConfig {
    reader.reject_unknown(
        object,
        pointer,
        &["kind", "id", "output", "directories", "header"],
    );
    let output = repo_path(reader, object, "output", pointer);
    let directories = reader.text_list(object, "directories", pointer);
    let header = match object.get("header") {
        None | Some(Value::Null) => None,
        Some(raw) => Some(reader.value_expr(raw, &format!("{pointer}/header"))),
    };
    return RuleConfig::MisePathList {
        id,
        output,
        directories,
        header,
    };
}

/// Checks whether `part` is safe inside a single filename component (no path separators or null bytes).
fn is_filename_fragment(part: &str) -> bool {
    return !part.contains('/') && !part.contains('\\') && !part.contains('\0');
}

/// Decodes the fields of a `split-lines` rule into a `RuleConfig`,
/// recording every problem in the reader.
pub(crate) fn decode_split_lines(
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
            "source",
            "directory",
            "prefix",
            "suffix",
            "skipBytes",
            "maxBytes",
            "header",
        ],
    );
    let source = repo_path(reader, object, "source", pointer);
    let directory = repo_path(reader, object, "directory", pointer);
    let prefix = reader.text(object, "prefix", pointer);
    if prefix.is_empty()
        || prefix == "."
        || prefix == ".."
        || !is_filename_fragment(&prefix)
    {
        reader.error(
            &format!("{pointer}/prefix"),
            "must be a non-empty filename prefix without path separators, . or ..",
        );
    }
    let suffix = reader.text(object, "suffix", pointer);
    if !is_filename_fragment(&suffix) {
        reader.error(
            &format!("{pointer}/suffix"),
            "must not contain path separators or null bytes",
        );
    }
    let skip_bytes = reader.optional_non_negative_integer(object, "skipBytes", pointer);
    let max_bytes = reader.positive_integer(object, "maxBytes", pointer);
    let header = match object.get("header") {
        None | Some(Value::Null) => None,
        Some(raw) => Some(reader.value_expr(raw, &format!("{pointer}/header"))),
    };
    return RuleConfig::SplitLines {
        id,
        source,
        directory,
        prefix,
        suffix,
        skip_bytes,
        max_bytes,
        header,
    };
}
