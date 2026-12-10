//! What:
//!  The shadow repository's `config` file,
//! written by monochromatic-git-policy-cli itself,
//!       and the repository format facts it copies from the real common config.
//! Why:
//!  Git does not apply `core.repositoryformatversion` and `extensions.*` from an included file,
//!  so they are copied explicitly.
//!  The shadow names no hooks directory (traditional hooks are unsupported,
//! and every shadow command passes its own
//!  `core.hooksPath`);
//!  `core.worktree`,
//! `gc.auto` and `maintenance.auto` follow the include,
//!  so the real config cannot redirect the worktree or start maintenance in the shadow;
//!  `hook.<event>.enabled = false` for every hook event follows it too,
//! because the wrapper supports no external hook.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! formatShadowConfig({ format, commonDir, worktreeRoot });
//! ```

// Whether one byte is the NUL byte that ends each entry of `git config --list -z`.
// `&u8` borrows the byte,
// as `split` hands it over.
// The answer is the shared one: `is_nul_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_nul_byte;

// Whether one byte is the line feed that separates a key from its value in one entry.
// `&u8` borrows the byte.
// The answer is the shared one: `is_line_feed_byte`.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;

/// The one configuration read the commit shares.
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::ConfigSnapshot;
/// Every hook event,
/// switched off in the shadow.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::HOOK_EVENTS;
/// The bytes of a path,
/// for a file that names one.
use crate::safe_file_saving::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git_checked;
/// One required Git start,
/// and its failure text.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitFailure,
    GitRequest,
};
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Repository format facts the shadow copies from the real common config.
/// Why:
///   A shadow with a different object format or ref backend would misread the real store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryFormat = { version: string; extensions: [string, string][] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepositoryFormat {
    /// `core.repositoryformatversion`,
    /// `0` when unset.
    pub version: String,
    /// Every `extensions.*` key with its value,
    /// in file order,
    /// the prefix removed.
    pub extensions: Vec<(String, String)>,
}

/// What:
///  Quotes one value under Git's config syntax.
/// Why:
///   The value is always double-quoted,
///  so `;`,
/// `#` and surrounding whitespace stay literal;
///  backslash,
/// double quote,
/// newline and tab use Git's escapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// quoteGitConfigValue('/a "b"'); // '"/a \\"b\\""'
/// ```
pub fn quote_git_config_value(value: &str) -> String {
    let mut body: String = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '\\' => body.push_str(r"\\"),
            '"' => body.push_str(r#"\""#),
            '\n' => body.push_str(r"\n"),
            '\t' => body.push_str(r"\t"),
            other => body.push(other),
        }
    }
    return format!("\"{body}\"");
}

/// What:
///  Reads the format facts from the real common config file alone.
/// Why:
///   `git config --file config --list` reads only that file,
///  so an included or worktree config never leaks into the copied format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readRepositoryFormat({ gitPath, commonDir });
/// ```
pub fn read_repository_format(
    context: &GitContext,
    common_dir: &Path,
) -> Result<RepositoryFormat, GitFailure> {
    let mut request: GitRequest = GitRequest::new(
        common_dir,
        &["config", "--file", "config", "--null", "--list"],
    );
    request.without_prefix = true;
    let output = run_git_checked(context, &request)?;
    let mut version: Option<String> = None;
    let mut extensions: Vec<(String, String)> = Vec::new();
    for entry in output.stdout.split(is_nul_byte) {
        if entry.is_empty() {
            continue;
        }
        // A key without a value line is a valueless boolean, which reads as `true`.
        let (key, value): (&[u8], &[u8]) = match entry.iter().position(is_line_feed_byte) {
            Some(newline) => (&entry[..newline], &entry[newline + 1..]),
            None => (entry, &b"true"[..]),
        };
        note_format_entry(
            String::from_utf8_lossy(key).as_ref(),
            String::from_utf8_lossy(value).into_owned(),
            &mut version,
            &mut extensions,
        );
    }
    return Ok(RepositoryFormat {
        version: match version {
            Some(found) => found,
            None => String::from("0"),
        },
        extensions,
    });
}

/// What:
///  Record one config entry in the format facts when it is the version or an extension.
/// Why:
///   Both readers of the common config (Git's `--file` listing and the snapshot) keep the last version,
/// and every
///  extension in file order with the `extensions.` prefix removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (key.toLowerCase() === 'core.repositoryformatversion') version = value;
/// if (key.slice(0, 11).toLowerCase() === 'extensions.') extensions.push([key.slice(11), value]);
/// ```
fn note_format_entry(
    key_text: &str,
    value_text: String,
    version: &mut Option<String>,
    extensions: &mut Vec<(String, String)>,
) {
    if key_text.to_lowercase() == "core.repositoryformatversion" {
        *version = Some(value_text.clone());
    }
    if key_text.is_char_boundary(11) && key_text[..11].to_lowercase() == "extensions." {
        extensions.push((key_text[11..].to_string(), value_text));
    }
}

/// What:
///  The format facts from the configuration snapshot,
/// when its local entries are exactly the common config file.
/// Why:
///   `git config --file config --list` reads that one file without includes,
/// and the snapshot's `local` scope is
///  that file plus whatever it includes;
/// with no include key anywhere,
/// and a read made without global options,
/// the
///  two lists are the same entries in the same order,
/// so the facts are the same.
///  Any include key makes the answer `None`,
/// and the caller starts Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshot.hasNoIncludes() ? formatFrom(snapshot.entries.filter((entry) => entry.scope === 'local')) : undefined;
/// ```
pub fn repository_format_from_snapshot(snapshot: &ConfigSnapshot) -> Option<RepositoryFormat> {
    if !snapshot.without_global_options() {
        return None;
    }
    for entry in snapshot.entries() {
        if entry.key == "include.path"
            || (entry.key.starts_with("includeif.") && entry.key.ends_with(".path"))
        {
            return None;
        }
    }
    let mut version: Option<String> = None;
    let mut extensions: Vec<(String, String)> = Vec::new();
    for entry in snapshot.entries() {
        if entry.scope != "local" {
            continue;
        }
        // A key without a value is a valueless boolean, which reads as `true`.
        let value_text: String = match &entry.value {
            Some(bytes) => String::from_utf8_lossy(bytes).into_owned(),
            None => String::from("true"),
        };
        note_format_entry(
            entry.key.as_str(),
            value_text,
            &mut version,
            &mut extensions,
        );
    }
    return Some(RepositoryFormat {
        version: match version {
            Some(found) => found,
            None => String::from("0"),
        },
        extensions,
    });
}

/// What:
///  One value inside a double-quoted Git configuration string,
///  from the bytes it holds.
/// Why:
///  A value may be a pathname,
/// and a pathname need not be UTF-8;
/// Git reads the configuration file as bytes,
///  so the value keeps them,
///  while the characters the format reserves are escaped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.concat([Buffer.from('"'), escaped, Buffer.from('"')])
/// ```
fn quote_git_config_value_bytes(value: &[u8]) -> Vec<u8> {
    let mut body: Vec<u8> = Vec::with_capacity(value.len() + 2);
    body.push(b'"');
    for byte in value {
        match byte {
            b'\\' => body.extend_from_slice(b"\\\\"),
            b'"' => body.extend_from_slice(b"\\\""),
            b'\n' => body.extend_from_slice(b"\\n"),
            b'\t' => body.extend_from_slice(b"\\t"),
            other => body.push(*other),
        }
    }
    body.push(b'"');
    return body;
}

/// What:
///  Formats the shadow `config` file.
/// Why:
///   The line order is the incumbent's,
/// minus its hooks path:
///  format facts,
/// the include,
/// then the worktree,
/// gc and maintenance overrides.
///  The included path and the worktree are the bytes the layout holds,
///  so a repository whose name is not UTF-8 is included where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// formatShadowConfig({ format, commonDir, worktreeRoot });
/// ```
pub fn format_shadow_config(
    format: &RepositoryFormat,
    common_dir: &Path,
    worktree_root: &Path,
) -> Vec<u8> {
    let mut config: Vec<u8> = Vec::new();
    config.extend_from_slice(b"[core]\n\trepositoryformatversion = ");
    config.extend_from_slice(quote_git_config_value(format.version.as_str()).as_bytes());
    config.push(b'\n');
    if !format.extensions.is_empty() {
        config.extend_from_slice(b"[extensions]\n");
        for (name, value) in &format.extensions {
            config.extend_from_slice(format!("\t{name} = ").as_bytes());
            config.extend_from_slice(quote_git_config_value(value.as_str()).as_bytes());
            config.push(b'\n');
        }
    }
    let mut include: Vec<u8> = path_bytes_of(common_dir).to_vec();
    include.extend_from_slice(b"/config");
    config.extend_from_slice(b"[include]\n\tpath = ");
    config.extend_from_slice(quote_git_config_value_bytes(include.as_slice()).as_slice());
    config.extend_from_slice(b"\n[core]\n\tworktree = ");
    config.extend_from_slice(quote_git_config_value_bytes(path_bytes_of(worktree_root)).as_slice());
    config.extend_from_slice(b"\n[gc]\n\tauto = 0\n[maintenance]\n\tauto = false\n");
    // After the include, so it beats the real config: no hook of any event runs in the shadow, whatever the real
    // config defines (the wrapper supports no external hook).
    for event in HOOK_EVENTS {
        config.extend_from_slice(format!("[hook \"{event}\"]\n\tenabled = false\n").as_bytes());
    }
    return config;
}

/// Shadow config controls stay out of the release executable.
#[cfg(test)]
#[path = "shadow_config_tests.rs"]
mod tests;
