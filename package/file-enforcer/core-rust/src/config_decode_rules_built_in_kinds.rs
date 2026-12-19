//! What:
//!  Decode the nine rule kinds this crate implements itself whose fields fit beside one reader each:
//! `concat`,
//! `mode-only`,
//! `mirror`,
//! `toml-keys`,
//! `json-keys`,
//! `directory-path-list`,
//! `shell-path`,
//! `split-lines`
//! and `publish-exports`.
//! Why:
//!  The accepted keys of a kind belong next to the fields that read them,
//! the same names the derived schema lists;
//!  split out of `config_decode_rules`,
//! which keeps the dispatcher,
//!  and of `config_decode_rules_package_licenses`,
//! which holds the `package-licenses` kind and its checks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // config_decode_rules_built_in_kinds.ts
//! function decodeConcat(...): RuleConfig
//! function decodeModeOnly(...): RuleConfig
//! function decodeMirror(...): RuleConfig
//! function decodeTomlKeys(...): RuleConfig
//! function decodeJsonKeys(...): RuleConfig
//! function decodeDirectoryPathList(...): RuleConfig
//! ```

/// Imports `is_octal_mode` from `crate::config_decode`.
use crate::config_decode::is_octal_mode;
/// Imports `decode_edits` from `crate::config_decode_rules_key_edits`.
use crate::config_decode_rules_key_edits::decode_edits;
/// Imports `mode_text`,
/// `repo_path` from `crate::config_decode_rules_path_and_mode_readers`.
use crate::config_decode_rules_path_and_mode_readers::{
    mode_text,
    repo_path,
};
/// Imports `TomlBlock` from `crate::config_parts`.
use crate::config_parts::TomlBlock;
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

/// Decodes the fields of a `directory-path-list` rule into a `RuleConfig`,
/// recording every problem in the reader.
pub(crate) fn decode_directory_path_list(
    reader: &mut Reader,
    object: &Map<String, Value>,
    pointer: &str,
    id: String,
) -> RuleConfig {
    reader.reject_unknown(object, pointer, &["kind", "id", "output", "directories"]);
    let output = repo_path(reader, object, "output", pointer);
    let directories = reader.text_list(object, "directories", pointer);
    return RuleConfig::DirectoryPathList {
        id,
        output,
        directories,
    };
}

/// Decodes the fields of a `shell-path` rule into a `RuleConfig`,
/// recording every problem in the reader.
pub(crate) fn decode_shell_path(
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
            "declaration",
            "directories",
            "bashOutput",
            "fishOutput",
        ],
    );
    let declaration = repo_path(reader, object, "declaration", pointer);
    let directories = reader.text_list(object, "directories", pointer);
    let bash_output = repo_path(reader, object, "bashOutput", pointer);
    let fish_output = repo_path(reader, object, "fishOutput", pointer);
    if !bash_output.is_empty() && bash_output == fish_output {
        let message = format!(
            "{bash_output:?} is also bashOutput; the two shell files must have different paths"
        );
        reader.error(&format!("{pointer}/fishOutput"), &message);
    }
    return RuleConfig::ShellPath {
        id,
        declaration,
        directories,
        bash_output,
        fish_output,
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
