//! What:
//!  The linter configuration the `markdown/autofix` policy hands `monochromatic-lint`:
//!  one block that selects the policy's rules for Markdown and MDX files,
//!  as JSONC text for the linter library's in-process entry.
//! Why:
//!  The plan's contract (`doc/planning/unified-linter.md`,
//! section "Distribution and consumers") is a one-rule configuration of the policy's own,
//!  so a configuration the repository keeps for its own linting never changes what the commit-time policy does.
//!  The one exception is `markdown/semantic-line-breaks`:
//!  the repository's `monochromatic-lint.config.jsonc` exempts the files and listings it names there.
//!  Each rule runs at `warn`,
//!  so a finding the fixes leave is a warning finding and the run counts as usable,
//!  and only a run that could not finish fails.
//!  The document is built as a value and printed by the JSONC emitter,
//!  so no pattern text can break out of its string.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const document = oneRuleConfiguration({ rules, exclude }); // '[{"files":["**/*.md","**/*.mdx"],"rules":{...}}]'
//! ```

/// Import the selectable rules and their configuration spelling.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::{
    MarkdownRule,
    markdown_rule_name,
};
/// Import the conversion of Git's pathname bytes to a path.
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::git_metadata::path_from_git_bytes;
/// Import the bounded read of a plain file.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Import the linter configuration file name.
use monochromatic_lint::config_lookup::CONFIG_NAME;
/// Import the repository linter configuration parser.
use monochromatic_lint::configuration::{
    ConfigBlock,
    parse_configuration,
};
/// Import the JSONC value model and its emitter.
use monochromatic_jsonc_edit::{
    JsoncEntry,
    JsoncKey,
    JsoncKind,
    JsoncValue,
    emit_jsonc_value,
};
/// Import native paths and error kinds.
use std::{
    collections::BTreeMap,
    io::ErrorKind,
    path::{
        Path,
        PathBuf,
    },
};

/// The files the block selects,
///  relative to the linter's working directory,
///  the top level.
pub const MARKDOWN_FILE_PATTERNS: &[&str] = &["**/*.md", "**/*.mdx"];

/// What:
///  A JSON string value holding `text`.
///  `&str` borrows the text.
/// Why:
///   The emitter quotes and escapes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = (value: string) => value;
/// ```
fn text(value: &str) -> JsoncValue {
    // `.encode_utf16().collect()` turns the text into UTF-16 units.
    return JsoncValue::text_from_units(&value.encode_utf16().collect::<Vec<u16>>());
}

/// What:
///  A record member named `key`.
/// Why:
///   Short name for the members of the block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const member = (key: string, value: unknown) => [key, value];
/// ```
fn member(
    key: &str,
    value: JsoncValue,
) -> JsoncEntry {
    return JsoncEntry {
        key: JsoncKey::from_text(key),
        value,
    };
}

/// What:
///  The settings of one rule.
///  `&[String]` borrows the policy's exclude patterns.
/// Why:
///   The LFS rule takes the patterns as its own `exclude` option,
///  as the installed wrapper passed them to the linter it ran (`--lfs-image-exclude`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ruleSettings = (rule, exclude) => ({ severity: 'warn', exclude });
/// ```
fn rule_settings(
    rule: MarkdownRule,
    exclude: &[String],
) -> JsoncValue {
    // `match` must name every rule, so a new rule cannot be given the wrong options.
    match rule {
        MarkdownRule::LfsImageUrl => {
            let mut patterns: Vec<JsoncValue> = Vec::new();
            for pattern in exclude {
                patterns.push(text(pattern.as_str()));
            }
            return JsoncValue::record(vec![
                member("severity", text("warn")),
                member("exclude", JsoncValue::array(patterns)),
            ]);
        }
        MarkdownRule::SemanticLineBreaks => {
            // The whitespace rule takes no options of its own.
            return JsoncValue::record(vec![member("severity", text("warn"))]);
        }
    }
}

/// What:
///  The base block selecting `rules` for Markdown,
///  MDX and rustdoc Markdown inputs.
/// Why:
///   Both the plain one-rule document and the repository-aware one start from the policy's own rules at `warn`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseBlock = (rules, exclude) => ({ files: MARKDOWN_FILE_PATTERNS, rules: rules.map(settings) });
/// ```
fn base_block(
    rules: &[MarkdownRule],
    exclude: &[String],
) -> JsoncValue {
    let mut files: Vec<JsoncValue> = Vec::new();
    for pattern in MARKDOWN_FILE_PATTERNS {
        files.push(text(pattern));
    }
    let mut settings: Vec<JsoncEntry> = Vec::new();
    for rule in rules {
        settings.push(member(
            format!("markdown/{}", markdown_rule_name(*rule)).as_str(),
            rule_settings(*rule, exclude),
        ));
    }
    return JsoncValue::record(vec![
        member("files", JsoncValue::array(files)),
        member("rules", JsoncValue::record(settings)),
    ]);
}

/// What:
///  The rules that judge the candidate at `path`.
/// Why:
///   The LFS rule rewrites image links in Markdown and never looked at Rust doc comments;
///  the line-break rule reads both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rulesForPath = (rules, path) => isRust(path) ? rules.filter((r) => r !== 'lfs-image-url') : rules;
/// ```
pub(crate) fn rules_for_path(
    rules: &[MarkdownRule],
    path: &[u8],
) -> Vec<MarkdownRule> {
    let Some(spelled) = path_from_git_bytes(path) else {
        return rules.to_vec();
    };
    let rust: bool = spelled.extension().and_then(std::ffi::OsStr::to_str) == Some("rs");
    if !rust {
        return rules.to_vec();
    }
    let mut selected: Vec<MarkdownRule> = Vec::new();
    for rule in rules {
        if *rule != MarkdownRule::LfsImageUrl {
            selected.push(*rule);
        }
    }
    return selected;
}

/// What:
///  The repository linter configurations read so far,
///  keyed by repository top level.
/// Why:
///   A long batch of candidates reads the configuration file once for its whole run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RepositoryLinterConfigurations { private byTopLevel = new Map<string, ConfigBlock[] | Error>(); configurationFor(...): string; }
/// ```
pub(crate) struct RepositoryLinterConfigurations {
    /// The parsed blocks by top level,
    ///  or why reading them failed.
    blocks: BTreeMap<PathBuf, Result<Option<Vec<ConfigBlock>>, String>>,
}

impl RepositoryLinterConfigurations {
    /// What:
    ///  A cache with no configuration read yet.
    /// Why:
    ///   The executable's linter owns one for its whole invocation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RepositoryLinterConfigurations()
    /// ```
    pub(crate) fn new() -> RepositoryLinterConfigurations {
        return RepositoryLinterConfigurations {
            blocks: BTreeMap::new(),
        };
    }

    /// What:
    ///  The configuration for one candidate,
    ///  with the repository's linter configuration read once per top level.
    /// Why:
    ///   The LFS rule alone keeps its plain one-rule document;
    ///  the line-break rule honours the repository's exemptions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// configurationFor(rules, exclude, topLevel, path): string; // throws string
    /// ```
    pub(crate) fn configuration_for(
        &mut self,
        rules: &[MarkdownRule],
        exclude: &[String],
        top_level: &Path,
        path: &[u8],
    ) -> Result<String, String> {
        let selected: Vec<MarkdownRule> = rules_for_path(rules, path);
        if !selected.contains(&MarkdownRule::SemanticLineBreaks) {
            return Ok(one_rule_configuration(selected.as_slice(), exclude));
        }
        let key: PathBuf = top_level.to_path_buf();
        if !self.blocks.contains_key(&key) {
            let loaded: Result<Option<Vec<ConfigBlock>>, String> =
                repository_blocks(top_level);
            self.blocks.insert(key.clone(), loaded);
        }
        let loaded: Result<Option<Vec<ConfigBlock>>, String> = match self.blocks.get(&key) {
            Some(found) => found.clone(),
            None => Err(String::from(
                "monochromatic-git-policy-cli lost the repository linter configuration it just read; this is a defect in monochromatic-git-policy-cli",
            )),
        };
        return match loaded {
            Ok(found) => Ok(configuration_from_blocks(
                selected.as_slice(),
                exclude,
                found.as_deref(),
            )),
            Err(reason) => Err(reason),
        };
    }
}

/// What:
///  The configuration document for `rules` and `exclude`,
///  as JSONC text.
/// Why:
///   One block,
///  the policy's rules only,
///  every other rule off by omission.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneRuleConfiguration(rules: MarkdownRule[], exclude: string[]): string;
/// ```
pub fn one_rule_configuration(
    rules: &[MarkdownRule],
    exclude: &[String],
) -> String {
    return emit_jsonc_value(&JsoncValue::array(vec![base_block(rules, exclude)]));
}

/// What:
///  Read the repository's `monochromatic-lint.config.jsonc`,
///  or nothing when it is absent.
/// Why:
///   A commit uses the repository's exclusions for `markdown/semantic-line-breaks`;
///  an unreadable or malformed configuration is reported so the candidate is left as it was typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryBlocks(topLevel: string): ConfigBlock[] | undefined; // throws string
/// ```
pub(crate) fn repository_blocks(top_level: &Path) -> Result<Option<Vec<ConfigBlock>>, String> {
    let path = top_level.join(CONFIG_NAME);
    let source: String = match read_plain_text(path.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "monochromatic-git-policy-cli could not read the repository linter configuration {}: {error}",
                path.display()
            ));
        }
    };
    return match parse_configuration(source.as_str()) {
        Ok(blocks) => Ok(Some(blocks)),
        Err(error) => Err(format!(
            "monochromatic-git-policy-cli could not read the repository linter configuration {}: {}",
            path.display(),
            error.message
        )),
    };
}

/// What:
///  An ignores-only block of the repository's linter configuration,
///  kept for the commit policy.
/// Why:
///   A global ignore block exempts its paths from every rule,
///  so the commit policy leaves them untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ignoreBlock = (block) => ({ name: block.name, ignores: block.ignores });
/// ```
fn ignore_block(block: &ConfigBlock) -> JsoncValue {
    let mut entries: Vec<JsoncEntry> = Vec::new();
    if let Some(name) = &block.name {
        entries.push(member("name", text(name.as_str())));
    }
    let mut patterns: Vec<JsoncValue> = Vec::new();
    for pattern in &block.ignores {
        patterns.push(text(pattern.as_str()));
    }
    entries.push(member("ignores", JsoncValue::array(patterns)));
    return JsoncValue::record(entries);
}

/// What:
///  The `markdown/semantic-line-breaks` member of one repository block,
///  when it has one.
/// Why:
///   The commit policy keeps the repository's `off` exemptions and forces any other severity to `warn`,
///  so a remaining finding is a warning and the commit still lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function semanticEntry(block: ConfigBlock): JsoncEntry | undefined;
/// ```
fn semantic_entry(block: &ConfigBlock) -> Option<JsoncEntry> {
    let entries = block.rules.entries()?;
    for entry in entries {
        if !entry.key.name.is("markdown/semantic-line-breaks") {
            continue;
        }
        let mut copied: JsoncEntry = entry.clone();
        if let JsoncKind::Record {
            entries: options,
        } = &mut copied.value.kind
        {
            for option in options {
                if !option.key.name.is("severity") {
                    continue;
                }
                let severity: Option<String> = option.value.text().and_then(decoded_text);
                if severity.as_deref() == Some("error") {
                    option.value = text("warn");
                }
            }
        }
        return Some(copied);
    }
    return None;
}

/// The decoded text of a JSONC text value.
fn decoded_text(value: &monochromatic_jsonc_edit::JsoncText) -> Option<String> {
    return match value.decoded() {
        Ok(text) => Some(text.into_owned()),
        Err(_) => None,
    };
}

/// What:
///  One ordinary repository block carrying only its `markdown/semantic-line-breaks` setting.
/// Why:
///   Every other rule of the repository configuration is left out,
///  so the commit policy runs this rule alone
///  while the block's file and ignore patterns keep their meaning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const semanticBlock = (block, entry) => ({ name: block.name, files: block.files, ignores: block.ignores, rules: { [entry.key]: entry.value } });
/// ```
fn semantic_block(
    block: &ConfigBlock,
    entry: JsoncEntry,
) -> JsoncValue {
    let mut entries: Vec<JsoncEntry> = Vec::new();
    if let Some(name) = &block.name {
        entries.push(member("name", text(name.as_str())));
    }
    let mut files: Vec<JsoncValue> = Vec::new();
    for pattern in &block.files {
        files.push(text(pattern.as_str()));
    }
    entries.push(member("files", JsoncValue::array(files)));
    if !block.ignores.is_empty() {
        let mut ignores: Vec<JsoncValue> = Vec::new();
        for pattern in &block.ignores {
            ignores.push(text(pattern.as_str()));
        }
        entries.push(member("ignores", JsoncValue::array(ignores)));
    }
    entries.push(member("rules", JsoncValue::record(vec![entry])));
    return JsoncValue::record(entries);
}

/// What:
///  The configuration document for `rules` and `exclude`,
///  honouring the repository's linter configuration.
/// Why:
///   With `semantic-line-breaks`,
///  the repository's `monochromatic-lint.config.jsonc` exempts the files and listings it names,
///  and its blocks select which Markdown and rustdoc paths the rule runs on;
///  when that configuration names no such rule,
///  the policy's base block still runs it everywhere outside its global ignores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configurationFromBlocks(rules, exclude, blocks): string;
/// ```
pub(crate) fn configuration_from_blocks(
    rules: &[MarkdownRule],
    exclude: &[String],
    blocks: Option<&[ConfigBlock]>,
) -> String {
    if !rules.contains(&MarkdownRule::SemanticLineBreaks) {
        return one_rule_configuration(rules, exclude);
    }
    let Some(found_blocks): Option<&[ConfigBlock]> = blocks else {
        return one_rule_configuration(rules, exclude);
    };
    let mut ignores: Vec<JsoncValue> = Vec::new();
    let mut semantic_blocks: Vec<JsoncValue> = Vec::new();
    let mut mentions_semantic: bool = false;
    for block in found_blocks {
        if block.global_ignore {
            ignores.push(ignore_block(block));
            continue;
        }
        if let Some(entry) = semantic_entry(block) {
            mentions_semantic = true;
            semantic_blocks.push(semantic_block(block, entry));
        }
    }
    let mut document: Vec<JsoncValue> = Vec::new();
    if mentions_semantic {
        let mut other_rules: Vec<MarkdownRule> = Vec::new();
        for rule in rules {
            if *rule != MarkdownRule::SemanticLineBreaks {
                other_rules.push(*rule);
            }
        }
        if !other_rules.is_empty() {
            document.push(base_block(other_rules.as_slice(), exclude));
        }
        document.extend(ignores);
        document.extend(semantic_blocks);
    } else {
        document.push(base_block(rules, exclude));
        document.extend(ignores);
    }
    return emit_jsonc_value(&JsoncValue::array(document));
}

/// What:
///  The configuration document for `rules` and `exclude`,
///  honouring the repository's linter configuration read from `top_level`.
/// Why:
///   The plain test helper and the executable share one builder;
///  a configuration that cannot be read is an error here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneRuleConfigurationHonouringRepository(rules, exclude, topLevel): string; // throws string
/// ```
#[cfg(test)]
pub(crate) fn one_rule_configuration_honouring_repository(
    rules: &[MarkdownRule],
    exclude: &[String],
    top_level: &Path,
) -> Result<String, String> {
    if !rules.contains(&MarkdownRule::SemanticLineBreaks) {
        return Ok(one_rule_configuration(rules, exclude));
    }
    let blocks: Option<Vec<ConfigBlock>> = repository_blocks(top_level)?;
    return Ok(configuration_from_blocks(
        rules,
        exclude,
        blocks.as_deref(),
    ));
}

/// Document controls stay out of the release executable.
#[cfg(test)]
#[path = "markdown_linter_config_tests.rs"]
mod tests;
