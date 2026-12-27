//! What:
//! The tool environment:
//! the variables the lock's `env` blocks declare (`ANDROID_HOME`,
//! `JAVA_HOME`,
//! `RUSTUP_TOOLCHAIN`),
//! written as a plain JSON declaration under the worktree's `.cache` folder.
//! Why:
//! The environment launcher reads the declaration,
//! so every child it starts sees the tool variables,
//! and nothing needs mise to inject them.
//! Only the repository scope has a declaration:
//! the machine-global scope exports nothing,
//! so no tool variable reaches a shell outside the repository.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tool-env.ts
//! export function writeToolEnv(ctx: Context): { file: string; names: string[] }  // throws on a refused value
//! ```

/// Imports `BTreeMap`,
/// a map sorted by key,
/// from `std::collections`.
use std::collections::BTreeMap;
/// Imports `fs` from `std`.
use std::fs;
/// Imports `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from `super::context`.
use super::context::Context;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports what this module uses from `super::layout`.
use super::layout::{
    applies_to_family,
    is_executable,
};
/// Imports `LockedTool` from `super::model`.
use super::model::LockedTool;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// What `write_tool_env` did:
/// the declaration's path and the variable names it now holds.
/// Why:
/// The caller reports the names and tests assert them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToolEnvOutcome = { file: string; names: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ToolEnvOutcome {
    /// The declaration the variables are in (or were removed from);
    /// `None` for a scope that has no declaration (the machine-global one).
    pub file: Option<PathBuf>,
    /// The variable names the declaration now holds,
    /// sorted.
    pub names: Vec<String>,
}

/// What:
/// The refusal for one variable of one tool:
/// names the tool and variable,
/// the value,
/// why it is refused and what to change.
/// Why:
/// The person reading it has only this line:
/// a refused value stops the declaration from being written,
/// so the message must say that and where to fix it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(toolId: string, name: string, value: string, reason: string): Error
/// ```
fn refusal(
    tool_id: &str,
    name: &str,
    value: &str,
    reason: &str,
) -> ToolchainError {
    return ToolchainError::failure(format!(
        "tool `{tool_id}` declares the environment variable `{name}` = {value:?}, which cannot be declared in the tool environment: {reason}. \
         The generated tool environment file was not rewritten (an earlier one stays as it was); fix the `env` block of `{tool_id}` in \
         chromapm.plan.jsonc, run `chromapm install --lockfile-only`, then `chromapm install` again"
    ));
}

/// Whether a character after the first may appear in an environment variable name.
fn is_name_character(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '_';
}

/// What:
/// Whether `name` is a plain environment variable name:
/// an ASCII letter or underscore,
/// then ASCII letters,
/// digits or underscores.
/// Why:
/// The name is written as a JSON object key and handed to child processes as an environment variable name;
/// anything else could be misread by a shell or a tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPlainName(name: string): boolean  // /^[A-Za-z_][A-Za-z0-9_]*$/
/// ```
fn is_plain_name(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    return characters.all(is_name_character);
}

/// What:
/// Checks that a relative value stays below the toolchain root:
/// every `/`-separated segment is a real name,
/// never empty (a leading `/` makes an absolute path that replaces the root),
/// `.` or `..`.
/// Why:
/// `Path::join` with an absolute value discards the root,
/// and `..` climbs out of it;
/// the person asked for a path inside the toolchain root and no more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function staysInside(value: string): boolean  // value.split('/').every(s => s !== '' && s !== '.' && s !== '..')
/// ```
fn stays_inside_root(value: &str) -> bool {
    for segment in value.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return false;
        }
    }
    return true;
}

/// What:
/// The character a plain declaration refuses:
/// the first control character in `text`,
/// with the reason.
/// Why:
/// A control character makes a value hard to read and to quote in every shell form,
/// and the lock has no value that needs one,
/// so refusing is safer than carrying it into the declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forbiddenCharacter(text: string): string | undefined
/// ```
fn forbidden_character(text: &str) -> Option<&'static str> {
    for character in text.chars() {
        if character.is_control() {
            return Some(
                "it contains a control character, which a plain environment declaration does not carry",
            );
        }
    }
    return None;
}

/// Whether a directory entry's own type is a directory (a link to one is not).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDirectoryEntry(kind: FileType): boolean
/// ```
fn is_directory_entry(kind: fs::FileType) -> bool {
    return kind.is_dir();
}

/// What:
/// The directory a tool's own value names:
/// the resolved path itself,
/// or,
/// when that directory holds exactly one directory and the tool's first declared program sits in that
/// directory's own `bin`,
/// that directory.
/// Why:
/// An archive is unpacked with the top-level folder it was packed in,
/// and a JDK release unpacks its whole tree into `jdk-<release>`,
/// so the version directory holds nothing but the JDK's home.
/// Gradle refuses a `JAVA_HOME` that is one level above it
/// (`ERROR: JAVA_HOME is set to an invalid directory`);
/// the `bin` requirement keeps a directory that merely holds one package
/// (`android-sdk/<version>/platform-tools`) from being taken for the home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toolHome(directory: string, firstBin: string): string
/// ```
pub(crate) fn tool_home(
    directory: &Path,
    first_bin: &str,
) -> PathBuf {
    if first_bin.is_empty() {
        return directory.to_path_buf();
    }
    let Ok(entries) = fs::read_dir(directory) else {
        return directory.to_path_buf();
    };
    let mut inside: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(is_directory_entry) {
            inside.push(entry.path());
        }
    }
    if inside.len() != 1 {
        return directory.to_path_buf();
    }
    let only_child: PathBuf = inside.remove(0);
    if is_executable(&only_child.join("bin").join(first_bin)) {
        return only_child;
    }
    let mac_home: PathBuf = only_child.join("Contents").join("Home");
    if is_executable(&mac_home.join("bin").join(first_bin)) {
        return mac_home;
    }
    return directory.to_path_buf();
}

/// What:
/// A value of a lock's `env` block as the process sees it:
/// a value with a `/` is relative to the toolchain root and becomes absolute,
/// any other value is a literal.
/// Why:
/// The plan writes `android-sdk/{version}` so no machine path is committed;
/// `RUSTUP_TOOLCHAIN` is a channel name,
/// not a path.
/// A value naming a tool's version directory is exported as the home the archive unpacked into (`tool_home`),
/// because that is the directory a program of the tool expects.
/// Refused when the name or value would be misread (see the checks above).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveValue(toolchainRoot: string, tool: LockedTool, name: string, value: string): string  // throws
/// ```
fn resolve_value(
    toolchain_root: &Path,
    tool: &LockedTool,
    name: &str,
    value: &str,
) -> Result<String, ToolchainError> {
    let tool_id: &str = &tool.declaration.id;
    if !is_plain_name(name) {
        return Err(refusal(
            tool_id,
            name,
            value,
            "the name is not a plain identifier (ASCII letters, digits and underscores, not starting with a digit)",
        ));
    }
    let mut resolved: String = value.to_string();
    if value.contains('/') {
        if !stays_inside_root(value) {
            return Err(refusal(
                tool_id,
                name,
                value,
                "a value with `/` is relative to the toolchain root and must not be absolute, empty-segmented, or contain `.` or `..`",
            ));
        }
        if !toolchain_root.is_absolute() {
            return Err(refusal(
                tool_id,
                name,
                value,
                &format!(
                    "the toolchain root {} is not an absolute path, so the value cannot be made absolute",
                    shown_in_a_sentence(toolchain_root)
                ),
            ));
        }
        let first_bin: &str = tool
            .declaration
            .bins
            .first()
            .map(String::as_str)
            .unwrap_or("");
        resolved = tool_home(&toolchain_root.join(value), first_bin)
            .to_string_lossy()
            .to_string();
    }
    if let Some(reason) = forbidden_character(&resolved) {
        return Err(refusal(tool_id, name, &resolved, reason));
    }
    return Ok(resolved);
}

/// What:
/// The declaration's JSON text for `variables`:
/// a JSON object with one string member per variable,
/// in name order,
/// followed by a newline.
/// Why:
/// The environment launcher reads plain JSON,
/// and name order keeps the file stable between runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function renderDeclaration(variables: Map<string, string>): string
/// ```
pub fn render_declaration(variables: &BTreeMap<String, String>) -> Result<String, ToolchainError> {
    let mut text: String = serde_json::to_string_pretty(variables).map_err(|error| {
        return ToolchainError::failure(format!(
            "cannot encode the tool environment declaration: {error}"
        ));
    })?;
    text.push('\n');
    return Ok(text);
}

/// What:
/// Writes the repository scope's tool environment declaration from the lock
/// (the machine-global scope has none and nothing happens):
/// every `env` variable of every tool that applies to this host,
/// or no file when there are none.
/// Why:
/// The declaration is rewritten whole from the lock on every `install`,
/// so a tool removed from the lock loses its variables
/// and nothing is hand-maintained.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function writeToolEnv(ctx: Context): ToolEnvOutcome  // throws
/// ```
pub fn write_tool_env(ctx: &Context) -> Result<ToolEnvOutcome, ToolchainError> {
    let Some(file) = ctx.scope.tool_env_file.clone() else {
        return Ok(ToolEnvOutcome::default());
    };
    let mut variables: BTreeMap<String, String> = BTreeMap::new();
    // Which tool declared each name first, so a second tool with another value is named in the refusal.
    let mut owners: BTreeMap<String, String> = BTreeMap::new();
    for tool in ctx.tools {
        if !applies_to_family(&tool.declaration.os, ctx.host.family) {
            continue;
        }
        let tool_id: &str = &tool.declaration.id;
        for (name, value) in &tool.declaration.env {
            let resolved: String = resolve_value(&ctx.scope.toolchain_root, tool, name, value)?;
            if let Some(existing) = variables.get(name)
                && *existing != resolved
            {
                let owner: &str = owners
                    .get(name)
                    .map(String::as_str)
                    .unwrap_or("another tool");
                return Err(refusal(
                    tool_id,
                    name,
                    &resolved,
                    &format!(
                        "tool `{owner}` already declares it as {existing:?}, and one name cannot hold two values"
                    ),
                ));
            }
            owners.insert(name.clone(), tool_id.to_string());
            variables.insert(name.clone(), resolved);
        }
    }
    let names: Vec<String> = variables.keys().cloned().collect();
    if variables.is_empty() {
        match fs::remove_file(&file) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot remove {}: {error}",
                    shown_in_a_sentence(&file)
                )));
            }
        }
        return Ok(ToolEnvOutcome {
            file: Some(file),
            names,
        });
    }
    let text: String = render_declaration(&variables)?;
    if fs::read_to_string(&file).ok().as_deref() == Some(text.as_str()) {
        return Ok(ToolEnvOutcome {
            file: Some(file),
            names,
        });
    }
    if let Some(parent) = file.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    // A hidden temporary name, so a killed run leaves no declaration at the final path and nothing reads it.
    let mut temporary_name = std::ffi::OsString::from(".");
    temporary_name.push(file.file_name().unwrap_or_default());
    temporary_name.push(format!(".{}.tmp", std::process::id()));
    let temporary: PathBuf = file.with_file_name(temporary_name);
    if let Err(error) = fs::write(&temporary, &text) {
        return Err(ToolchainError::failure(format!(
            "cannot write {}: {error}",
            shown_in_a_sentence(&temporary)
        )));
    }
    if let Err(error) = fs::rename(&temporary, &file) {
        // Best effort: the temporary file is useless once the rename failed.
        let _ = fs::remove_file(&temporary);
        return Err(ToolchainError::failure(format!(
            "cannot place {}: {error}",
            shown_in_a_sentence(&file)
        )));
    }
    return Ok(ToolEnvOutcome {
        file: Some(file),
        names,
    });
}
