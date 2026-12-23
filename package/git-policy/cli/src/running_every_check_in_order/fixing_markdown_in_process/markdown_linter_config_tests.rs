//! What:
//!  Controls for the one-rule linter configuration and its temporary file.
//! Why:
//!  The document must select exactly the policy's rules at `warn` and carry every exclude pattern as data,
//!  whatever characters the pattern holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(JSON.parse(oneRuleConfiguration(rules, ['"]}'])).at(0).rules['markdown/lfs-image-url'].exclude).toEqual(['"]}']);
//! ```

/// The document builder and file writer.
use super::{
    MARKDOWN_FILE_PATTERNS,
    one_rule_configuration,
    one_rule_configuration_honouring_repository,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::MarkdownRule;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_jsonc_edit::{
    JsoncValue,
    parse_jsonc,
};
use std::path::PathBuf;

/// The text of a JSON string value.
fn text_of(value: &JsoncValue) -> String {
    return value
        .text()
        .expect("a string")
        .decoded()
        .expect("valid text")
        .into_owned();
}

/// The member `key` of a record value.
fn member<'a>(
    value: &'a JsoncValue,
    key: &str,
) -> &'a JsoncValue {
    for entry in value.entries().expect("a record") {
        if entry.key.name.is(key) {
            return &entry.value;
        }
    }
    panic!("no member {key}");
}

/// The strings of an array value.
fn texts(value: &JsoncValue) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for element in value.elements().expect("an array") {
        found.push(text_of(element));
    }
    return found;
}

/// The document selects Markdown and MDX files and the LFS rule at `warn` with the patterns.
#[test]
fn the_document_selects_the_rule_at_warn() {
    let exclude: Vec<String> = vec![String::from("package/ssg/"), String::from("!keep.md")];
    let document: String = one_rule_configuration(&[MarkdownRule::LfsImageUrl], exclude.as_slice());
    let parsed: JsoncValue = parse_jsonc(document.as_str()).expect("valid JSON");
    let blocks: &[JsoncValue] = parsed.elements().expect("a list of blocks");
    assert_eq!(blocks.len(), 1);
    assert_eq!(texts(member(&blocks[0], "files")), MARKDOWN_FILE_PATTERNS);
    let rules: &JsoncValue = member(&blocks[0], "rules");
    assert_eq!(rules.entries().expect("rules").len(), 1);
    let lfs: &JsoncValue = member(rules, "markdown/lfs-image-url");
    assert_eq!(text_of(member(lfs, "severity")), "warn");
    assert_eq!(texts(member(lfs, "exclude")), exclude);
    assert_eq!(
        document,
        one_rule_configuration(&[MarkdownRule::LfsImageUrl], exclude.as_slice()),
        "the document is deterministic"
    );
}

/// No rule selects nothing;
///  no pattern is an empty list.
#[test]
fn empty_lists_stay_empty() {
    let none: JsoncValue = parse_jsonc(one_rule_configuration(&[], &[]).as_str()).expect("JSON");
    assert_eq!(
        member(&none.elements().expect("blocks")[0], "rules")
            .entries()
            .expect("rules")
            .len(),
        0
    );
    let bare: JsoncValue =
        parse_jsonc(one_rule_configuration(&[MarkdownRule::LfsImageUrl], &[]).as_str())
            .expect("JSON");
    let lfs: &JsoncValue = member(
        member(&bare.elements().expect("blocks")[0], "rules"),
        "markdown/lfs-image-url",
    );
    assert_eq!(texts(member(lfs, "exclude")), Vec::<String>::new());
}

/// The semantic-line-breaks rule is selected at `warn` with no option of its own,
///  and the LFS document keeps its single LFS setting.
#[test]
fn the_semantic_rule_is_selected_at_warn_without_options() {
    let document: String =
        one_rule_configuration(&[MarkdownRule::SemanticLineBreaks], &[]);
    let parsed: JsoncValue = parse_jsonc(document.as_str()).expect("valid JSON");
    let block: &JsoncValue = &parsed.elements().expect("blocks")[0];
    let rules: &JsoncValue = member(block, "rules");
    assert_eq!(rules.entries().expect("rules").len(), 1);
    let semantic: &JsoncValue = member(rules, "markdown/semantic-line-breaks");
    assert_eq!(text_of(member(semantic, "severity")), "warn");
    assert_eq!(semantic.entries().expect("settings").len(), 1);
    let both: JsoncValue = parse_jsonc(
        one_rule_configuration(
            &[MarkdownRule::LfsImageUrl, MarkdownRule::SemanticLineBreaks],
            &[],
        )
        .as_str(),
    )
    .expect("JSON");
    assert_eq!(
        member(member(&both.elements().expect("blocks")[0], "rules"), "markdown/lfs-image-url")
            .entries()
            .expect("LFS settings")
            .len(),
        2
    );
}

/// A repository linter configuration's global ignores and explicit `off` block stay exemptions,
///  a non-`off` severity is forced to `warn`,
///  and a block selects its own files.
#[test]
fn the_repository_configuration_exempts_only_what_it_names() {
    let root: PathBuf = fixture("linter-config-exemptions");
    std::fs::write(
        root.join("monochromatic-lint.config.jsonc"),
        r#"[
          { "name": "ignored-trees", "ignores": ["ignored/"] },
          { "name": "markdown", "files": ["**/*.md", "**/*.mdx"],
            "rules": { "markdown/semantic-line-breaks": { "severity": "error" } } },
          { "name": "verbatim-license-texts", "files": ["notices/**"],
            "rules": { "markdown/semantic-line-breaks": { "severity": "off" } } },
          { "name": "rust-only", "files": ["**/*.rs"],
            "rules": { "rust/max-lines": { "severity": "error", "max": 300 } } }
        ]"#,
    )
    .expect("configuration");
    let document: String = one_rule_configuration_honouring_repository(
        &[MarkdownRule::SemanticLineBreaks],
        &[String::from("excluded/")],
        root.as_path(),
    )
    .expect("document");
    let parsed: JsoncValue = parse_jsonc(document.as_str()).expect("valid JSON");
    let blocks: &[JsoncValue] = parsed.elements().expect("blocks");
    assert_eq!(blocks.len(), 3);
    assert_eq!(
        texts(member(&blocks[0], "ignores")),
        vec![String::from("ignored/")]
    );
    assert_eq!(
        texts(member(&blocks[1], "files")),
        vec![String::from("**/*.md"), String::from("**/*.mdx")]
    );
    let rules: &JsoncValue = member(&blocks[1], "rules");
    assert_eq!(rules.entries().expect("rules").len(), 1);
    let semantic: &JsoncValue = member(rules, "markdown/semantic-line-breaks");
    assert_eq!(text_of(member(semantic, "severity")), "warn");
    let off: &JsoncValue = member(
        member(&blocks[2], "rules"),
        "markdown/semantic-line-breaks",
    );
    assert_eq!(text_of(member(off, "severity")), "off");
    assert_eq!(
        texts(member(&blocks[2], "files")),
        vec![String::from("notices/**")]
    );
    remove(root.as_path());
}

/// A repository linter configuration that names no semantic-line-breaks rule keeps the policy's base block
///  and still honours its global ignores.
#[test]
fn a_repository_configuration_without_the_rule_keeps_the_base_and_its_ignores() {
    let root: PathBuf = fixture("linter-config-no-rule");
    std::fs::write(
        root.join("monochromatic-lint.config.jsonc"),
        r#"[{ "name": "ignored-trees", "ignores": ["ignored/"] }]"#,
    )
    .expect("configuration");
    let document: String = one_rule_configuration_honouring_repository(
        &[MarkdownRule::SemanticLineBreaks],
        &[],
        root.as_path(),
    )
    .expect("document");
    let parsed: JsoncValue = parse_jsonc(document.as_str()).expect("valid JSON");
    let blocks: &[JsoncValue] = parsed.elements().expect("blocks");
    assert_eq!(blocks.len(), 2);
    assert_eq!(texts(member(&blocks[0], "files")), MARKDOWN_FILE_PATTERNS);
    let semantic: &JsoncValue = member(
        member(&blocks[0], "rules"),
        "markdown/semantic-line-breaks",
    );
    assert_eq!(text_of(member(semantic, "severity")), "warn");
    assert_eq!(
        texts(member(&blocks[1], "ignores")),
        vec![String::from("ignored/")]
    );
    remove(root.as_path());
}

/// Patterns holding JSON and JSONC syntax,
///  escapes,
///  line breaks,
///  control and astral characters come back exactly as data.
#[test]
fn hostile_patterns_stay_data() {
    let exclude: Vec<String> = [
        "\"]}],{\"rules\":{}}",
        "back\\slash\\",
        "line\nbreak\r\n",
        "*/ /* // comment",
        "\u{0}\u{1f}\u{7f}",
        "😀/\u{2028}",
        "",
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    let document: String = one_rule_configuration(&[MarkdownRule::LfsImageUrl], exclude.as_slice());
    let parsed: JsoncValue = parse_jsonc(document.as_str()).expect("still JSON");
    let blocks: &[JsoncValue] = parsed.elements().expect("blocks");
    assert_eq!(blocks.len(), 1);
    let lfs: &JsoncValue = member(member(&blocks[0], "rules"), "markdown/lfs-image-url");
    assert_eq!(texts(member(lfs, "exclude")), exclude);
}
