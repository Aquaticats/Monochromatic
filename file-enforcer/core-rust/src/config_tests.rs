//! What:
//!  Unit tests for JSONC loading and config decoding.
//! Why:
//!  Positioned syntax errors,
//! pointer-named decode errors and scope checks are the contract the CLI reports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('config', () => { it('decodes a concat rule', () => { ... }); });
//! ```

use crate::config_decode::{
    ConfigScope,
    decode_config,
};
use crate::config_load::{
    line_and_column,
    parse_config_text,
};
use crate::config_types::RuleConfig;

/// What:
///  Parse then decode a config text for the repository scope.
/// Why:
///  Shared setup for the tests below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decode(text: string) { return decodeConfig(parseConfigText(text, 'c.jsonc'), 'repository', 'c.jsonc'); }
/// ```
fn decode_text(
    text: &str
) -> Result<crate::config_types::Config, Vec<crate::diagnostic::Diagnostic>> {
    let document =
        parse_config_text(text, "c.jsonc").map_err(|diagnostic| return vec![diagnostic])?;
    return decode_config(&document, ConfigScope::Repository, "c.jsonc");
}

#[test]
fn decodes_a_concat_rule_with_comments_and_trailing_commas() {
    let text = r#"{
        // comment
        "$schema": "./file-enforcer.schema.json",
        "rules": [
            { "kind": "concat", "id": "claude", "output": "CLAUDE.md",
              "parts": ["x", { "file": "AGENTS.md" }, { "concat": [{ "var": "dir" }, "/y"] }], "mode": "0600", },
        ],
    }"#;
    let config = decode_text(text).expect("config decodes");
    assert_eq!(config.rules.len(), 1);
    assert_eq!(config.rules[0].kind(), "concat");
    assert!(
        matches!(&config.rules[0], RuleConfig::Concat { mode: Some(mode), .. } if mode == "0600")
    );
}

#[test]
fn syntax_errors_name_path_line_and_column() {
    let error = parse_config_text("{\n  \"rules\": [,]\n}", "c.jsonc").expect_err("syntax error");
    assert_eq!(error.code, "config-syntax");
    assert!(error.message.starts_with("c.jsonc:2:"), "{}", error.message);
}

#[test]
fn line_and_column_counts_from_one() {
    assert_eq!(line_and_column("ab\ncd", 0), (1, 1));
    assert_eq!(line_and_column("ab\ncd", 4), (2, 2));
}

#[test]
fn duplicate_keys_are_rejected() {
    let error =
        parse_config_text("{\"rules\": [], \"rules\": []}", "c.jsonc").expect_err("duplicate");
    assert!(error.message.contains("appears twice"), "{}", error.message);
}

#[test]
fn every_problem_is_reported_with_its_pointer() {
    let text = r#"{"rules": [
        {"kind": "concat", "id": "a", "output": "/abs", "parts": [], "extra": 1},
        {"kind": "nope", "id": "b"},
        {"kind": "mirror", "id": "a", "from": "x", "to": "x/../y"}
    ]}"#;
    let errors = decode_text(text).expect_err("invalid");
    let joined: String = errors
        .iter()
        .map(|error| return error.message.clone())
        .collect::<Vec<String>>()
        .join("\n");
    assert!(
        joined.contains("/rules/0/extra: unknown key \"extra\""),
        "{joined}"
    );
    assert!(joined.contains("/rules/0/output"), "{joined}");
    assert!(
        joined.contains("/rules/1/kind: unknown kind \"nope\""),
        "{joined}"
    );
    assert!(
        joined.contains("/rules/2/id: the id \"a\" is used by an earlier rule"),
        "{joined}"
    );
    assert!(joined.contains("/rules/2/to"), "{joined}");
}

/// What:
///  The message each removed rule kind reports,
///  checked for the words that say it is gone and what replaces it.
/// Why:
///  A person with an older config reads only this message,
///  so it has to name chromapm's plan instead of calling the kind unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('a removed kind says it is gone and what replaces it', () => { ... });
/// ```
#[test]
fn a_removed_kind_says_it_is_gone_and_names_its_replacement() {
    let cases = [
        (
            r#"{"rules": [{"kind": "directory-path-list", "id": "b"}]}"#,
            "the directory-path-list kind is gone; chromapm's shell hook reads the folder list from environment.folders in chromapm.plan.jsonc instead",
        ),
        (
            r#"{"rules": [{"kind": "shell-path", "id": "p"}]}"#,
            "the shell-path kind is gone; chromapm's shell hook adds the folders from environment.folders in chromapm.plan.jsonc to PATH after cd",
        ),
    ];
    for (text, expected) in cases {
        let joined = decode_errors_joined(text);
        assert!(joined.contains(expected), "{joined}");
    }
}

#[test]
fn a_user_only_kind_is_rejected_in_the_repository_config() {
    let text = r#"{"rules": [{"kind": "jetbrains-harper", "id": "h", "productPrefixes": [], "disabledLinters": [],
        "excludePatterns": [], "scopedServers": []}]}"#;
    let errors = decode_text(text).expect_err("scope");
    assert!(
        errors[0].message.contains("writes outside the repository"),
        "{}",
        errors[0].message
    );
}

#[test]
fn a_package_text_is_decoded_beside_the_repository_wide_texts() {
    let text = r#"{"rules": [{"kind": "package-licenses", "id": "p", "manifests": [], "directory": "LICENSES",
        "texts": {"GPL-3.0-or-later": "LICENSES/GPL-3.0-or-later.txt"},
        "packageTexts": {"MIT": {
            "path": "LICENSES/MIT.txt",
            "template": ".config/mit.template.txt",
            "copyrights": {"package/a/b": "Copyright (c) An Author"}
        }},
        "requires": [{"operand": "MIT", "texts": ["MIT"]}]}]}"#;
    let config = decode_text(text).expect("config decodes");
    let RuleConfig::PackageLicenses {
        texts,
        package_texts,
        ..
    } = &config.rules[0]
    else {
        panic!("the rule is a package-licenses rule");
    };
    assert_eq!(texts.len(), 1);
    let mit = package_texts
        .as_ref()
        .expect("packageTexts decodes")
        .get("MIT")
        .expect("MIT decodes");
    assert_eq!(mit.path, "LICENSES/MIT.txt");
    assert_eq!(mit.template, ".config/mit.template.txt");
    assert_eq!(
        mit.copyrights.get("package/a/b"),
        Some(&"Copyright (c) An Author".to_string())
    );
}

#[test]
fn a_shared_text_source_must_stay_inside_the_worktree() {
    for path in ["/etc/MIT.txt", "../MIT.txt", "LICENSES/./MIT.txt"] {
        let text = format!(
            r#"{{"rules": [{{"kind": "package-licenses", "id": "p", "manifests": [], "directory": "L",
            "texts": {{"MIT": "{path}"}}, "requires": []}}]}}"#
        );
        let joined = decode_errors_joined(&text);
        assert!(joined.contains("/rules/0/texts/MIT"), "{path}: {joined}");
        assert!(
            joined.contains("must be a relative path without empty, . or .. segments"),
            "{path}: {joined}"
        );
    }
}

#[test]
fn a_legacy_contains_requirement_still_decodes() {
    let text = r#"{"rules": [{"kind": "package-licenses", "id": "p", "manifests": [], "directory": "LICENSES",
        "texts": {"GPL-3.0-or-later": "LICENSES/GPL-3.0-or-later.txt"},
        "requires": [{"contains": "GPL-3.0-or-later", "texts": ["GPL-3.0-or-later"]}]}]}"#;
    let config = decode_text(text).expect("the main configuration shape still decodes");
    let RuleConfig::PackageLicenses {
        requires,
        ..
    } = &config.rules[0]
    else {
        panic!("the rule is a package-licenses rule");
    };
    assert_eq!(requires[0].contains.as_deref(), Some("GPL-3.0-or-later"));
    assert_eq!(requires[0].operand, None);
}

#[test]
fn a_requirement_names_exactly_one_of_contains_or_operand() {
    let neither = r#"{"rules": [{"kind": "package-licenses", "id": "p", "manifests": [], "directory": "L",
        "texts": {}, "requires": [{"texts": []}]}]}"#;
    let joined = decode_errors_joined(neither);
    assert!(
        joined.contains("is missing the required key \"contains\" or \"operand\""),
        "{joined}"
    );
    let both = r#"{"rules": [{"kind": "package-licenses", "id": "p", "manifests": [], "directory": "L",
        "texts": {}, "requires": [{"contains": "MIT", "operand": "MIT", "texts": []}]}]}"#;
    let joined_both = decode_errors_joined(both);
    assert!(
        joined_both.contains("names both \"contains\" and \"operand\""),
        "{joined_both}"
    );
}

/// What:
///  A config whose one `packageTexts` entry is `entry`.
/// Why:
///  Each decoder guard below differs from the valid sample in one entry only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withPackageText(entry: string): string
/// ```
fn with_package_text(entry: &str) -> String {
    return format!(
        r#"{{"rules": [{{"kind": "package-licenses", "id": "p", "manifests": [], "directory": "L",
        "texts": {{}}, "packageTexts": {{"MIT": {entry}}}, "requires": []}}]}}"#
    );
}

#[test]
fn a_package_text_requires_a_path_a_template_and_non_blank_copyright_lines() {
    let missing = decode_errors_joined(&with_package_text(r#"{"path": "LICENSES/MIT.txt"}"#));
    assert!(missing.contains("template"), "{missing}");
    assert!(missing.contains("copyrights"), "{missing}");
    let blank = decode_errors_joined(&with_package_text(
        r#"{"path": "LICENSES/MIT.txt", "template": "t.txt",
        "copyrights": {"package/a/b": " \n"}}"#,
    ));
    assert!(
        blank.contains("must name the upstream author's copyright line"),
        "{blank}"
    );
    let wrong_dir = decode_errors_joined(&with_package_text(
        r#"{"path": "LICENSES/MIT.txt", "template": "t.txt",
        "copyrights": {"../a/b": "Copyright (c) A"}}"#,
    ));
    assert!(
        wrong_dir.contains("must be a relative package directory"),
        "{wrong_dir}"
    );
}

#[test]
fn a_requirement_names_a_text_from_one_of_the_two_tables() {
    let nowhere = r#"{"rules": [{"kind": "package-licenses", "id": "p", "manifests": [], "directory": "L",
        "texts": {}, "requires": [{"operand": "MIT", "texts": ["MIT"]}]}]}"#;
    let joined = decode_errors_joined(nowhere);
    assert!(
        joined.contains("is not a key of texts or packageTexts"),
        "{joined}"
    );
    let both = r#"{"rules": [{"kind": "package-licenses", "id": "p", "manifests": [], "directory": "L",
        "texts": {"MIT": "LICENSES/MIT.txt"},
        "packageTexts": {"MIT": {"path": "LICENSES/MIT.txt", "template": "t.txt",
            "copyrights": {"package/a/b": "Copyright (c) A"}}},
        "requires": [{"operand": "MIT", "texts": ["MIT"]}]}]}"#;
    let joined_both = decode_errors_joined(both);
    assert!(
        joined_both.contains("is a key of both texts and packageTexts"),
        "{joined_both}"
    );
}

#[test]
fn a_package_text_never_names_the_path_a_shared_text_lands_on() {
    let text = r#"{"rules": [{"kind": "package-licenses", "id": "p", "manifests": [], "directory": "LICENSES",
        "texts": {"MIT": "LICENSES/MIT.txt"},
        "packageTexts": {"MIT-copy": {"path": "LICENSES/MIT.txt", "template": "t.txt",
            "copyrights": {"package/a/b": "Copyright (c) A"}}},
        "requires": []}]}"#;
    let joined = decode_errors_joined(text);
    assert!(joined.contains("both name"), "{joined}");
}

#[test]
fn two_package_texts_never_name_one_path() {
    let text = r#"{"rules": [{"kind": "package-licenses", "id": "p", "manifests": [], "directory": "L",
        "texts": {}, "packageTexts": {
            "MIT": {"path": "LICENSES/MIT.txt", "template": "t.txt",
                "copyrights": {"package/a/b": "Copyright (c) A"}},
            "MIT-0": {"path": "LICENSES/MIT.txt", "template": "t.txt",
                "copyrights": {"package/a/b": "Copyright (c) A"}}
        }, "requires": []}]}"#;
    let joined = decode_errors_joined(text);
    assert!(joined.contains("both name"), "{joined}");
}

#[test]
fn a_u64_range_value_expression_is_refused_as_out_of_range() {
    let above_signed = u64::try_from(i64::MAX).expect("i64::MAX fits in u64") + 1;
    let text = format!(
        r#"{{"rules": [{{"kind": "concat", "id": "a", "output": "o", "parts": [{above_signed}]}}]}}"#
    );
    let joined = decode_errors_joined(&text);
    let expected = format!(
        "/rules/0/parts/0: the integer {above_signed} is out of range; a value expression holds integers from {} to {}",
        i64::MIN,
        i64::MAX
    );
    assert!(joined.contains(&expected), "{joined}");
    assert!(!joined.contains("numbers must be integers"), "{joined}");
}

#[test]
fn an_empty_edit_path_is_refused_with_its_pointer() {
    for kind in ["toml-keys", "json-keys"] {
        let blocks = if kind == "toml-keys" {
            r#", "blocks": []"#
        } else {
            ""
        };
        let text = format!(
            r#"{{"rules": [{{"kind": "{kind}", "id": "k", "manifests": []{blocks}, "edits": [{{"guard": [], "path": [], "value": "x"}}]}}]}}"#
        );
        let joined = decode_errors_joined(&text);
        assert!(
            joined.contains("/rules/0/edits/0/path: must name at least one key"),
            "{kind}: {joined}"
        );
    }
}

#[test]
fn an_integer_above_signed_64_bit_keeps_its_exact_value() {
    // The first unsigned 64-bit integer that no signed 64-bit integer can hold.
    let above_signed = u64::try_from(i64::MAX).expect("i64::MAX fits in u64") + 1;
    let text = format!(
        r#"{{"rules": [{{"kind": "split-lines", "id": "s", "source": "a.txt", "directory": "out",
            "prefix": "p-", "suffix": ".md", "skipBytes": {above_signed}, "maxBytes": 100}}]}}"#
    );
    let config = decode_text(&text).expect("a u64-range integer decodes exactly");
    let RuleConfig::SplitLines {
        skip_bytes,
        ..
    } = &config.rules[0]
    else {
        panic!("the rule is a split-lines rule");
    };
    assert_eq!(*skip_bytes, Some(above_signed));
}

/// What:
///  Every decode message of a config the decoder must refuse,
///  joined by newlines.
/// Why:
///  One mistake can be reported beside another,
///  so a test matches on the message it means and not on a position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeErrorsJoined(text: string): string
/// ```
fn decode_errors_joined(text: &str) -> String {
    let errors = decode_text(text).expect_err("the config is refused");
    return errors
        .into_iter()
        .map(|error| return error.message)
        .collect::<Vec<String>>()
        .join("\n");
}
