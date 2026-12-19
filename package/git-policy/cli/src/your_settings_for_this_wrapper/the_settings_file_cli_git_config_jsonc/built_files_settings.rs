//! What:
//!  The `builtFiles` section of `monochromatic-git-policy-cli.config.jsonc`:
//!  which files are built outputs,
//!  matched by gitignore-syntax pattern,
//!  and which task rebuilds each set.
//! Why:
//!  The setting names patterns and tasks as data,
//!  one entry per built folder;
//!  an entry that compiles no pattern or names no task is a configuration failure that names the key.
//!  A repository without the section is unchanged,
//!  as the owner's answer of 2026-12-16 requires.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parseBuiltFiles(value) returns [{ pattern, task }] or throws ConfigError naming the key.
//! ```

/// The error type that names the offending configuration key.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::rejected_settings::ConfigError;
/// The shared value readers and key path builder.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_readers_over_json_values::{
    member_keys,
    member_path,
    text,
    wrong_kind,
};
/// The JSONC value type the section is walked as.
use monochromatic_jsonc_edit::JsoncValue;
/// Git's own matcher,
/// so a pattern matches a path as gitignore syntax says.
use ignore::gitignore::{
    Gitignore,
    GitignoreBuilder,
};
/// The line a pattern is compiled as,
/// with literal braces escaped for the glob grammar beneath it.
use monochromatic_lint::gitignore_pattern::for_matcher;

/// The name of the section.
pub(crate) const SECTION: &str = "builtFiles";

/// The key naming the pattern of one entry.
pub(crate) const PATTERN_KEY: &str = "pattern";

/// The key naming the task of one entry.
pub(crate) const TASK_KEY: &str = "task";

/// What:
///  One configured built file set:
///  the pattern that names its files and the task that builds them.
/// Why:
///  A merge finds the conflicted paths in this pattern and runs this one task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuiltFileEntry = { pattern: string; task: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct BuiltFileEntry {
    /// Gitignore-syntax pattern relative to the repository top level.
    pub(crate) pattern: String,
    /// The task that writes every file the pattern names,
    /// as a Pants target address spells it.
    pub(crate) task: String,
}

/// Compile one built-file pattern into Git's matcher.
pub(crate) fn compile_pattern(pattern: &str) -> Result<Gitignore, String> {
    let mut builder: GitignoreBuilder = GitignoreBuilder::new("");
    if let Err(error) = builder.add_line(None, for_matcher(pattern).as_str()) {
        return Err(format!(
            "built-files pattern {pattern:?} cannot be compiled: {error}"
        ));
    }
    return match builder.build() {
        Ok(matcher) => Ok(matcher),
        Err(error) => Err(format!(
            "built-files pattern {pattern:?} cannot be built: {error}"
        )),
    };
}

/// Whether a compiled built-file pattern names this `/`-separated repository path.
pub(crate) fn pattern_matches(
    matcher: &Gitignore,
    path: &str,
) -> bool {
    let segments: Vec<&str> = path.split('/').collect();
    let mut prefix: String = String::new();
    for (index, segment) in segments.iter().enumerate() {
        if index > 0 {
            prefix.push('/');
        }
        prefix.push_str(segment);
        let is_file: bool = index + 1 == segments.len();
        if matcher.matched(prefix.as_str(), !is_file).is_ignore() {
            return true;
        }
    }
    return false;
}

/// Whether an earlier entry already names this pattern.
fn has_pattern(
    entries: &[BuiltFileEntry],
    pattern: &str,
) -> bool {
    for entry in entries {
        if entry.pattern == pattern {
            return true;
        }
    }
    return false;
}

/// What:
///  Validate the `builtFiles` section:
///  an array of `{ "pattern", "task" }` objects.
/// Why:
///  One bad entry refuses the whole file,
///  naming the entry and key,
///  before any merge reads the section.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseBuiltFiles(value: JsoncValue): BuiltFileEntry[];
/// ```
pub(crate) fn parse_built_files(value: &JsoncValue) -> Result<Vec<BuiltFileEntry>, ConfigError> {
    let Some(elements) = value.elements() else {
        return Err(wrong_kind(value, SECTION, "an array of built-file entries"));
    };
    let mut entries: Vec<BuiltFileEntry> = Vec::<BuiltFileEntry>::with_capacity(elements.len());
    for (index, element) in elements.iter().enumerate() {
        let entry_path: String = format!("{SECTION}[{index}]");
        let Some(members) = element.entries() else {
            return Err(wrong_kind(
                element,
                entry_path.as_str(),
                "an object with pattern and task",
            ));
        };
        let keys: Vec<String> = member_keys(members, entry_path.as_str())?;
        let mut pattern: Option<String> = None;
        let mut task: Option<String> = None;
        for (member_index, key) in keys.iter().enumerate() {
            let key_path: String = member_path(entry_path.as_str(), key.as_str());
            let member: &JsoncValue = &members[member_index].value;
            if key == PATTERN_KEY {
                pattern = Some(text(member, key_path.as_str())?);
            } else if key == TASK_KEY {
                task = Some(text(member, key_path.as_str())?);
            } else {
                return Err(ConfigError::new(
                    format!(
                        "Unknown configuration key: {key_path}. The accepted keys under one {SECTION} entry are {PATTERN_KEY}, {TASK_KEY}."
                    )
                    .as_str(),
                ));
            }
        }
        let Some(pattern_text) = pattern else {
            return Err(ConfigError::new(
                format!("Configuration key {entry_path} names no {PATTERN_KEY}.").as_str(),
            ));
        };
        let Some(task_text) = task else {
            return Err(ConfigError::new(
                format!("Configuration key {entry_path} names no {TASK_KEY}.").as_str(),
            ));
        };
        if pattern_text.is_empty() {
            return Err(ConfigError::new(
                format!("Configuration key {entry_path}.{PATTERN_KEY} must not be empty.").as_str(),
            ));
        }
        if pattern_text.starts_with('!') {
            return Err(ConfigError::new(
                format!(
                    "Configuration key {entry_path}.{PATTERN_KEY} must name built files, not a negated ignore pattern: {pattern_text:?}."
                )
                .as_str(),
            ));
        }
        if task_text.is_empty() {
            return Err(ConfigError::new(
                format!("Configuration key {entry_path}.{TASK_KEY} must not be empty.").as_str(),
            ));
        }
        if let Err(reason) = compile_pattern(pattern_text.as_str()) {
            return Err(ConfigError::new(
                format!("Configuration key {entry_path}.{PATTERN_KEY}: {reason}").as_str(),
            ));
        }
        if has_pattern(entries.as_slice(), pattern_text.as_str()) {
            return Err(ConfigError::new(
                format!("Configuration key {entry_path}.{PATTERN_KEY} repeats the pattern {pattern_text:?}.")
                    .as_str(),
            ));
        }
        entries.push(BuiltFileEntry {
            pattern: pattern_text,
            task: task_text,
        });
    }
    return Ok(entries);
}

/// Section controls stay out of the release executable.
#[cfg(test)]
#[path = "built_files_settings_tests.rs"]
mod tests;
