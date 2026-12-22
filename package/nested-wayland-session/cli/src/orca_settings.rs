//! The per-session GSettings keyfile Orca reads.
//!
//! Orca 51 stores its settings in GSettings.
//!  With `GSETTINGS_BACKEND=keyfile`,
//!  GLib reads and writes one INI-style file under
//!  `$XDG_CONFIG_HOME/glib-2.0/settings/keyfile`,
//!  so the session gives Orca an empty temporary home with its own keyfile there.
//! The session writes defaults with sound and braille off and automatic language switching off,
//!  then appends a caller-supplied GLib keyfile whose keys override those defaults.

/// Imports the owned path types for the keyfile and its directory.
use std::path::{
    Path,
    PathBuf,
};

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
    bail,
};

/// The default Orca GSettings text every session starts with.
///
/// What:
///      `pub const DEFAULT_ORCA_SETTINGS: &str`.
///  Three groups:
///  `org/gnome/orca/default/sound` with `enabled=false`,
///  `org/gnome/orca/default/braille` with `enabled=false`,
///  and `org/gnome/orca/default/speech` with `auto-language-switching=false`.
/// Why:
///       Orca must make no sound and attach no braille display in an automated session,
///  and automatic language switching makes Orca ask for its voice list while the recording module
///  is holding a spoken message,
///      which stalls the next utterance.
///  GLib accepts a later group with the same key as an override,
///  so a user settings file can still turn either on for a deliberate test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_ORCA_SETTINGS = `[org/gnome/orca/default/sound]\nenabled=false\n...`;
/// ```
pub const DEFAULT_ORCA_SETTINGS: &str = "[org/gnome/orca/default/sound]\nenabled=false\n\n[org/gnome/orca/default/braille]\nenabled=false\n\n[org/gnome/orca/default/speech]\nauto-language-switching=false\n";

/// The file name under `glib-2.0/settings` GLib's keyfile backend reads.
///
/// What:
///      `const KEYFILE_NAME: &str = "keyfile"`.
/// Why:
///       The path `$XDG_CONFIG_HOME/glib-2.0/settings/keyfile` is GLib's documented keyfile location.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEYFILE_NAME = "keyfile";
/// ```
const KEYFILE_NAME: &str = "keyfile";

/// Returns the path of the per-session settings keyfile inside `config_home`.
///
/// What:
///      `pub fn settings_path(config_home: &Path) -> PathBuf`.
///  `config_home/glib-2.0/settings/keyfile`.
/// Why:
///       The writer and the tests both need the same path,
///      formed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settingsPath = (configHome: string): string => join(configHome, "glib-2.0", "settings", "keyfile");
/// ```
#[must_use]
pub fn settings_path(config_home: &Path) -> PathBuf {
    return config_home.join("glib-2.0").join("settings").join(KEYFILE_NAME);
}

/// Checks that one settings file is a GLib keyfile the session can append.
///
/// What:
///      `fn validate_keyfile_text(path: &Path, text: &str) -> Result<()>`.
///  Accepts blank lines,
///  `#` and `;` comment lines,
///  `[group]` headings,
///  and `key=value` lines;
///  refuses anything else and names the path and line number.
/// Why:
///       A malformed file appended to the defaults could make GLib reject the whole keyfile
///  and silently fall back to built-in defaults the test did not expect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateKeyfileText(path: string, text: string): void {
///   for (const [index, line] of text.split("\n").entries()) {
///     const trimmed = line.trim();
///     if (!trimmed || trimmed.startsWith("#") || trimmed.startsWith(";")) continue;
///     if (/^\[[^\]]+\]$/.test(trimmed)) continue;
///     const equals = trimmed.indexOf("=");
///     if (equals > 0) continue;
///     throw new Error(`Orca settings file ${path} line ${index + 1} is not a GLib keyfile line: ${line}`);
///   }
/// }
/// ```
///
/// # Errors
///
/// Fails when a non-comment line is neither a group heading nor `key=value`.
fn validate_keyfile_text(
    path: &Path,
    text: &str,
) -> Result<()> {
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with(';') {
            continue;
        }
        if trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() > 2 {
            continue;
        }
        let Some((key, _value)) = trimmed.split_once('=') else {
            bail!(
                "Orca settings file {} line {} is not a GLib keyfile line: {line:?}",
                path.display(),
                index + 1,
            );
        };
        if key.trim().is_empty() {
            bail!(
                "Orca settings file {} line {} has no key before '=': {line:?}",
                path.display(),
                index + 1,
            );
        }
    }
    return Ok(());
}

/// Writes the session keyfile from the defaults and an optional user file.
///
/// What:
///      `pub fn write_session_settings(config_home: &Path, settings_file: Option<&Path>) -> Result<PathBuf>`.
///  Writes [`DEFAULT_ORCA_SETTINGS`],
///  appends the text of `settings_file` when given,
///  and returns the keyfile path.
/// Why:
///       Orca must read its defaults from this session's private config directory,
///  and an option lets a test load a settings file without editing the real Orca settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeSessionSettings(configHome: string, settingsFile?: string): string {
///   let text = DEFAULT_ORCA_SETTINGS;
///   if (settingsFile) { const extra = readFileSync(settingsFile, "utf8"); validate(extra); text += "\n" + extra; }
///   const path = settingsPath(configHome);
///   mkdirSync(dirname(path), { recursive: true });
///   writeFileSync(path, text, { mode: 0o600 });
///   return path;
/// }
/// ```
///
/// # Errors
///
/// Fails when the user settings file cannot be read or is malformed,
///  or the session keyfile cannot be written.
pub fn write_session_settings(
    config_home: &Path,
    settings_file: Option<&Path>,
) -> Result<PathBuf> {
    // What: `let mut text = DEFAULT_ORCA_SETTINGS.to_owned();` copies the static defaults into
    //       an owned growable String.
    // Why:  The optional user file is appended after the defaults in a later statement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = DEFAULT_ORCA_SETTINGS;
    // ```
    let mut text: String = DEFAULT_ORCA_SETTINGS.to_owned();
    if let Some(path) = settings_file {
        let extra = std::fs::read_to_string(path)
            .with_context(|| return format!("reading Orca settings file {}", path.display()))?;
        validate_keyfile_text(path, &extra)?;
        if !extra.is_empty() {
            text.push('\n');
            text.push_str(&extra);
            if !extra.ends_with('\n') {
                text.push('\n');
            }
        }
    }
    let path = settings_path(config_home);
    if let Some(parent) = path.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        return Err(anyhow::Error::new(error))
            .context(format!("creating the Orca settings directory {}", parent.display()));
    }
    std::fs::write(&path, text)
        .with_context(|| return format!("writing Orca session settings keyfile {}", path.display()))?;
    return Ok(path);
}

/// Unit tests for the Orca settings keyfile.
#[cfg(test)]
#[path = "orca_settings_tests.rs"]
mod tests;
