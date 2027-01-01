//! What:
//!  Decode one rule object by its `kind` tag:
//! this file holds `decode_rule`,
//! which reads `kind` and `id` and hands the rest of the object to the reader of that kind.
//!  The readers live beside it:
//! `config_decode_rules_built_in_kinds` holds the seven kinds this crate implements whose fields fit beside one reader each,
//! `config_decode_rules_package_licenses` holds the `package-licenses` kind and its text checks,
//! `config_decode_rules_kinds_from_other_crates` holds the three kinds another crate supplies a builder for,
//! `config_decode_rules_key_edits` holds the `edits` array that `toml-keys` and `json-keys` share,
//! and `config_decode_rules_path_and_mode_readers` holds the repo-relative path and octal mode members that several kinds read.
//! Why:
//!  Each kind has its own fields;
//! the per-kind readers keep the accepted keys next to the fields they read,
//! the same names the derived schema lists,
//! and the dispatch stays here so one place names every kind the engine knows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function decodeRule(reader: Reader, value: unknown, pointer: string): RuleConfig | undefined
//! ```

/// Imports `decode_concat`,
/// `decode_json_keys`,
/// `decode_mirror`,
/// `decode_mode_only`,
/// `decode_publish_exports`,
/// `decode_split_lines`,
/// `decode_toml_keys` from `crate::config_decode_rules_built_in_kinds`.
use crate::config_decode_rules_built_in_kinds::{
    decode_concat,
    decode_json_keys,
    decode_mirror,
    decode_mode_only,
    decode_publish_exports,
    decode_split_lines,
    decode_toml_keys,
};
/// Imports `decode_browserslist`,
/// `decode_jetbrains_harper`,
/// `decode_rust_catalog` from `crate::config_decode_rules_kinds_from_other_crates`.
use crate::config_decode_rules_kinds_from_other_crates::{
    decode_browserslist,
    decode_jetbrains_harper,
    decode_rust_catalog,
};
/// Imports `decode_package_licenses` from `crate::config_decode_rules_package_licenses`.
use crate::config_decode_rules_package_licenses::decode_package_licenses;
/// Imports `Reader` from `crate::config_reader`.
use crate::config_reader::Reader;
/// Imports `RuleConfig` from `crate::config_types`.
use crate::config_types::RuleConfig;
/// Imports `Value` from `serde_json`.
use serde_json::Value;

/// What:
///  Decode one rule;
/// `None` when it is not an object or its kind is unknown.
///  `Option<RuleConfig>` is "a rule or nothing" (TS:
/// `RuleConfig | undefined`).
/// Why:
///  The caller keeps decoding the other rules after one fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeRule(reader: Reader, value: unknown, pointer: string): RuleConfig | undefined
/// ```
pub fn decode_rule(
    reader: &mut Reader,
    value: &Value,
    pointer: &str,
) -> Option<RuleConfig> {
    let object = reader.object(value, pointer)?;
    let kind = reader.text(object, "kind", pointer);
    let id = reader.text(object, "id", pointer);
    match kind.as_str() {
        "concat" => return Some(decode_concat(reader, object, pointer, id)),
        "mode-only" => return Some(decode_mode_only(reader, object, pointer, id)),
        "package-licenses" => return Some(decode_package_licenses(reader, object, pointer, id)),
        "mirror" => return Some(decode_mirror(reader, object, pointer, id)),
        "toml-keys" => return Some(decode_toml_keys(reader, object, pointer, id)),
        "json-keys" => return Some(decode_json_keys(reader, object, pointer, id)),
        "publish-exports" => return Some(decode_publish_exports(reader, object, pointer, id)),
        // What: the removed `directory-path-list` kind, which wrote a JSON list of package bin folders.
        // Why: the environment launcher is gone and chromapm reads its folder list from its plan,
        // so the message tells a person where the list moved instead of calling the kind unknown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'directory-path-list': reader.error(kindPointer, 'the directory-path-list kind is gone; ...'); return undefined;
        // ```
        "directory-path-list" => {
            let message = "the directory-path-list kind is gone; chromapm's shell hook reads the folder list from environment.folders in chromapm.plan.jsonc instead";
            reader.error(&format!("{pointer}/kind"), message);
            return None;
        }
        // What: the removed `shell-path` kind, which wrote the bash and fish PATH files.
        // Why: chromapm's shell hook now adds a checkout's folders after `cd`,
        // so the message names that replacement instead of calling the kind unknown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'shell-path': reader.error(kindPointer, 'the shell-path kind is gone; ...'); return undefined;
        // ```
        "shell-path" => {
            let message = "the shell-path kind is gone; chromapm's shell hook adds the folders from environment.folders in chromapm.plan.jsonc to PATH after cd";
            reader.error(&format!("{pointer}/kind"), message);
            return None;
        }
        "split-lines" => return Some(decode_split_lines(reader, object, pointer, id)),
        "rust-catalog" => return Some(decode_rust_catalog(reader, object, pointer, id)),
        "browserslist" => return Some(decode_browserslist(reader, object, pointer, id)),
        "jetbrains-harper" => return Some(decode_jetbrains_harper(reader, object, pointer, id)),
        _ => {
            let message = format!("unknown kind {kind:?}");
            reader.error(&format!("{pointer}/kind"), &message);
            return None;
        }
    }
}
