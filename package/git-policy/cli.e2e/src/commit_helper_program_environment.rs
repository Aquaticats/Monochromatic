//! What:
//!  The environment snapshot the hook and editor helper executables read.
//! Why:
//!  The TypeScript programs read `process.env` and `process.cwd()` directly,
//!  and a Rust helper that reads them through one typed record lets tests pass a
//!  fixture environment and an injected clock without touching this process's real environment.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.env.E2E_TOKEN, process.env.E2E_MARKER_DIR, process.env.E2E_LOG_DIR,
//! // process.env.GIT_INDEX_FILE, process.env.GIT_WORK_TREE, process.env.E2E_HOOK_MODE,
//! // process.env.E2E_EDITOR_TRAILER, process.env.E2E_EDITOR_MAX_MS, process.cwd()
//! ```

/// What:
///  `io` is the standard input/output module,
///  which holds `io::Result` for fallible work and `io::Error` with its error kinds.
///  Its sibling `std::env` holds the variable reads the process entry point makes.
/// Why:
///  the methods below answer `io::Result` for a missing marker or log folder,
///  and each error carries kind `InvalidInput` and the variable's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path.join(undefined, ...) throws a TypeError.
/// ```
use std::io;
/// What:
///  `Path` is a borrowed filesystem path slice and `PathBuf` is an owned,
///  growable path.
///  Their sibling `String` is plain text with no path rules.
/// Why:
///  the environment fields hold parsed folder paths as `PathBuf`,
///  and the getters below borrow them as `Path` or answer a resolved `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve, type Path } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The fallback event word of the hook program when it receives no event.
/// Why:
///  The hook program's first argument defaults to `unknown` in the suite.
pub const DEFAULT_HOOK_EVENT_WORD: &str = "unknown";

/// What:
///  The fallback token of the hook and editor programs.
/// Why:
///  A missing or empty `E2E_TOKEN` names the untokened run in markers and logs.
pub const DEFAULT_TOKEN: &str = "untokened";

/// What:
///  The fallback holding editor maximum wait,
///  in milliseconds.
/// Why:
///  A missing or empty `E2E_EDITOR_MAX_MS` waits at most sixty seconds in the suite.
pub const DEFAULT_EDITOR_MAX_MILLISECONDS_WORD: &str = "60000";

/// What:
///  The environment values one helper invocation reads.
/// Why:
///  A typed snapshot keeps the executable's reads explicit and lets tests reuse
///  the same behavior with fixture values and an injected clock.
#[derive(Clone, Debug, Default)]
pub struct HelperEnvironment {
    /// What:
    ///  The `E2E_TOKEN` value,
    ///  absent when the variable is unset.
    pub token: Option<String>,
    /// What:
    ///  The `E2E_MARKER_DIR` directory,
    ///  absent when the variable is unset.
    pub marker_directory: Option<PathBuf>,
    /// What:
    ///  The `E2E_LOG_DIR` directory,
    ///  absent when the variable is unset.
    pub log_directory: Option<PathBuf>,
    /// What:
    ///  The `GIT_INDEX_FILE` value,
    ///  absent when the variable is unset.
    pub index_file: Option<String>,
    /// What:
    ///  The `GIT_WORK_TREE` value,
    ///  absent when the variable is unset.
    pub work_tree: Option<String>,
    /// What:
    ///  The `E2E_HOOK_MODE` value,
    ///  absent when the variable is unset.
    pub hook_mode: Option<String>,
    /// What:
    ///  The `E2E_EDITOR_TRAILER` value,
    ///  absent when the variable is unset.
    pub editor_trailer: Option<String>,
    /// What:
    ///  The `E2E_EDITOR_MAX_MS` word,
    ///  absent when the variable is unset.
    pub editor_max_milliseconds: Option<String>,
    /// What:
    ///  The `process.cwd()` directory every relative path starts from.
    pub current_directory: PathBuf,
}

/// What:
///  This `impl` block turns the stored environment values into the answers the hook
///  and editor programs read:
///  each value with the fallback the TypeScript used,
///  the required folders as errors when unset,
///  the two flag checks and the path resolution against the working directory.
/// Why:
///  the executables read the same variables at several points,
///  so the fallback and error rules live once beside the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.E2E_TOKEN || 'untokened';
/// process.env.E2E_HOOK_MODE === 'lint-staged';
/// path.resolve(process.cwd(), argument);
/// ```
impl HelperEnvironment {
    /// What:
    ///  Read the helper variables and current directory of this process.
    /// Why:
    ///  Each executable builds its snapshot once at start,
    ///  as Node reads `process.env` and `process.cwd()` at the points the program uses them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // process.env and process.cwd()
    /// ```
    pub fn from_process() -> io::Result<Self> {
        let current_directory: PathBuf = std::env::current_dir()?;
        return Ok(Self {
            token: std::env::var("E2E_TOKEN").ok(),
            marker_directory: std::env::var_os("E2E_MARKER_DIR").map(PathBuf::from),
            log_directory: std::env::var_os("E2E_LOG_DIR").map(PathBuf::from),
            index_file: std::env::var("GIT_INDEX_FILE").ok(),
            work_tree: std::env::var("GIT_WORK_TREE").ok(),
            hook_mode: std::env::var("E2E_HOOK_MODE").ok(),
            editor_trailer: std::env::var("E2E_EDITOR_TRAILER").ok(),
            editor_max_milliseconds: std::env::var("E2E_EDITOR_MAX_MS").ok(),
            current_directory,
        });
    }

    /// What:
    ///  The token,
    ///  with a missing or empty value replaced by `untokened`.
    /// Why:
    ///  `process.env.E2E_TOKEN || 'untokened'` treats both cases as untokened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.env.E2E_TOKEN || 'untokened'
    /// ```
    pub fn token_or_untokened(&self) -> String {
        return match self.token.as_deref() {
            Some(word) if !word.is_empty() => word.to_owned(),
            _ => DEFAULT_TOKEN.to_owned(),
        };
    }

    /// What:
    ///  The marker directory,
    ///  or an error naming its missing variable.
    /// Why:
    ///  `path.join(undefined, ...)` throws when the marker directory is unset.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path.join(process.env.E2E_MARKER_DIR, name)
    /// ```
    pub fn marker_directory_or_error(&self) -> io::Result<&Path> {
        return self
            .marker_directory
            .as_deref()
            .ok_or_else(|| {
                return io::Error::new(io::ErrorKind::InvalidInput, "E2E_MARKER_DIR is not set");
            });
    }

    /// What:
    ///  The log directory,
    ///  or an error naming its missing variable.
    /// Why:
    ///  `path.join(undefined, 'hooks.jsonl')` throws when the log directory is unset.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path.join(process.env.E2E_LOG_DIR, 'hooks.jsonl')
    /// ```
    pub fn log_directory_or_error(&self) -> io::Result<&Path> {
        return self
            .log_directory
            .as_deref()
            .ok_or_else(|| {
                return io::Error::new(io::ErrorKind::InvalidInput, "E2E_LOG_DIR is not set");
            });
    }

    /// What:
    ///  The recorded index file,
    ///  empty when the variable is unset or empty.
    /// Why:
    ///  `process.env.GIT_INDEX_FILE || ''` keeps an empty value in the hook log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.env.GIT_INDEX_FILE || ''
    /// ```
    pub fn index_file_or_empty(&self) -> &str {
        return self.index_file.as_deref().unwrap_or("");
    }

    /// What:
    ///  The recorded work tree,
    ///  empty when the variable is unset or empty.
    /// Why:
    ///  `process.env.GIT_WORK_TREE || ''` keeps an empty value in the hook log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.env.GIT_WORK_TREE || ''
    /// ```
    pub fn work_tree_or_empty(&self) -> &str {
        return self.work_tree.as_deref().unwrap_or("");
    }

    /// What:
    ///  Whether the hook runs the lint-staged emulation.
    /// Why:
    ///  Only the exact word `lint-staged` adds the backup and hide-unstaged sequence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.env.E2E_HOOK_MODE === 'lint-staged'
    /// ```
    pub fn hook_mode_is_lint_staged(&self) -> bool {
        return self.hook_mode.as_deref() == Some("lint-staged");
    }

    /// What:
    ///  Whether the scripted editor appends its trailer.
    /// Why:
    ///  Only the exact word `1` enables `E2E_EDITOR_TRAILER`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.env.E2E_EDITOR_TRAILER === '1'
    /// ```
    pub fn editor_trailer_enabled(&self) -> bool {
        return self.editor_trailer.as_deref() == Some("1");
    }

    /// What:
    ///  The maximum holding-editor wait word,
    ///  with the default for a missing or empty variable.
    /// Why:
    ///  `process.env.E2E_EDITOR_MAX_MS || '60000'` falls back on both cases.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.env.E2E_EDITOR_MAX_MS || '60000'
    /// ```
    pub fn editor_max_milliseconds_word(&self) -> String {
        return match self.editor_max_milliseconds.as_deref() {
            Some(word) if !word.is_empty() => word.to_owned(),
            _ => DEFAULT_EDITOR_MAX_MILLISECONDS_WORD.to_owned(),
        };
    }

    /// What:
    ///  Resolve a program argument against the working directory.
    /// Why:
    ///  Node resolves relative file arguments against `process.cwd()`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path.resolve(process.cwd(), argument)
    /// ```
    pub fn resolve_against_current_directory(&self, path: &Path) -> PathBuf {
        return self.current_directory.join(path);
    }
}
