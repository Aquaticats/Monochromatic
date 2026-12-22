//! The temporary Orca home and the kept diagnostic log directory.
//!
//! Each session creates an empty Orca home under `XDG_RUNTIME_DIR` with its own
//!  `GSETTINGS_BACKEND=keyfile` settings file,
//!  so nothing reads or writes the user's real Orca home.
//! A separate log directory holds Orca's debug log and standard error;
//!  the log directory is kept after the session ends so a failed run can be diagnosed,
//!  while the temporary home is removed.

/// Imports the process and atomic counter used for unique directory names.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Imports the directory builder mode extension and owned path types.
use std::{
    os::unix::fs::DirBuilderExt,
    path::{
        Path,
        PathBuf,
    },
};

/// Imports error context and the result channel.
use anyhow::{
    Context,
    Result,
};

/// Imports structured logging for cleanup warnings.
use tracing::warn;

/// Imports the session GSettings keyfile writer.
use crate::orca_settings::write_session_settings;

/// Produces collision-free Orca directory names across sessions in one process.
///
/// What:
///      `static ORCA_LAYOUT_SEQUENCE: AtomicU64 = AtomicU64::new(0)`.
/// Why:
///       Two screen reader values never coexist in one process today,
///  but tests can create several sequential layouts and each needs its own path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let orcaLayoutSequence = 0;
/// ```
static ORCA_LAYOUT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// The per-session Orca directories and their files.
///
/// What:
///      `pub struct OrcaLayout { ... }`.
///  Holds the temporary home's subdirectories,
///  the keyfile path,
///  the kept log directory,
///  and the two diagnostic files beside each other in it.
/// Why:
///       One value owns every path the sandbox binds and the cleanup removes or keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OrcaLayout {
///   homeDir: string; configHome: string; dataHome: string; cacheHome: string; stateHome: string;
///   logDir: string; debugLog: string; stderrLog: string;
/// }
/// ```
pub struct OrcaLayout {
    /// Temporary home bound as `HOME` inside the sandbox.
    home_dir: PathBuf,
    /// `XDG_CONFIG_HOME`,
    /// with GLib's keyfile settings below it.
    config_home: PathBuf,
    /// `XDG_DATA_HOME`,
    /// where Orca creates its preferences directory.
    data_home: PathBuf,
    /// `XDG_CACHE_HOME`.
    cache_home: PathBuf,
    /// `XDG_STATE_HOME`.
    state_home: PathBuf,
    /// Directory kept after the session for Orca's diagnostic logs.
    log_dir: PathBuf,
    /// Orca's `--debug-file` path.
    debug_log: PathBuf,
    /// File receiving `bwrap` and Orca standard error.
    stderr_log: PathBuf,
}

/// Creates one private directory,
/// replacing any stale directory at the same path.
///
/// What:
///      `fn create_private_directory(path: &Path) -> Result<()>`.
///  Creates `path` and its parents mode `0700`.
///  A path left from a dead session with the same process number is removed first.
/// Why:
///       A process number can be reused within one boot;
///  a stale socket or settings file must not be inherited by the new session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createPrivateDirectory(path: string): void {
///   try { statSync(path); rmSync(path, { recursive: true, force: true }); } catch {}
///   mkdirSync(path, { recursive: true, mode: 0o700 });
/// }
/// ```
///
/// # Errors
///
/// Fails when a stale directory cannot be removed or the new one cannot be created.
fn create_private_directory(path: &Path) -> Result<()> {
    if path.exists() {
        std::fs::remove_dir_all(path)
            .with_context(|| return format!("replacing stale Orca directory {}", path.display()))?;
    }
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true).mode(0o700);
    builder
        .create(path)
        .with_context(|| return format!("creating Orca directory {}", path.display()))?;
    return Ok(());
}

/// Creating the layout and writing the session keyfile.
impl OrcaLayout {
    /// Creates the temporary home,
    ///  its log directory,
    ///  and the session GSettings keyfile.
    ///
    /// What:
    ///      `pub fn create(runtime_directory: &Path, settings_file: Option<&Path>) -> Result<Self>`.
    ///  Builds two unique directories under `runtime_directory`,
    ///  creates the empty home subdirectories,
    ///  and writes defaults plus the optional user settings file into the keyfile.
    /// Why:
    ///       Orca needs an empty home with sound and braille off before its process starts.
    ///
    /// # Errors
    ///
    /// Fails when a directory or the keyfile cannot be created,
    ///  or when the optional settings file cannot be read or is malformed.
    pub fn create(
        runtime_directory: &Path,
        settings_file: Option<&Path>,
    ) -> Result<Self> {
        let sequence = ORCA_LAYOUT_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let process = std::process::id();
        let home_dir = runtime_directory.join(format!("nws-orca-{process}-{sequence}"));
        let log_dir = runtime_directory.join(format!("nws-orca-log-{process}-{sequence}"));
        create_private_directory(&home_dir)?;
        create_private_directory(&log_dir)?;
        let config_home = home_dir.join("config");
        let data_home = home_dir.join("data");
        let cache_home = home_dir.join("cache");
        let state_home = home_dir.join("state");
        for subdirectory in [&config_home, &data_home, &cache_home, &state_home] {
            create_private_directory(subdirectory)?;
        }
        write_session_settings(&config_home, settings_file)?;
        let debug_log = log_dir.join("orca-debug.log");
        let stderr_log = log_dir.join("orca-stderr.log");
        std::fs::write(&stderr_log, "")
            .with_context(|| return format!("creating Orca stderr log {}", stderr_log.display()))?;
        return Ok(Self {
            home_dir,
            config_home,
            data_home,
            cache_home,
            state_home,
            log_dir,
            debug_log,
            stderr_log,
        });
    }

    /// The temporary Orca home bound as `HOME` inside the sandbox.
    #[must_use]
    pub fn home_dir(&self) -> &Path {
        return self.home_dir.as_path();
    }

    /// The per-session configuration directory below the home.
    #[must_use]
    pub fn config_home(&self) -> &Path {
        return self.config_home.as_path();
    }

    /// The per-session data directory below the home.
    #[must_use]
    pub fn data_home(&self) -> &Path {
        return self.data_home.as_path();
    }

    /// The per-session cache directory below the home.
    #[must_use]
    pub fn cache_home(&self) -> &Path {
        return self.cache_home.as_path();
    }

    /// The per-session state directory below the home.
    #[must_use]
    pub fn state_home(&self) -> &Path {
        return self.state_home.as_path();
    }

    /// The kept directory holding Orca's diagnostic files.
    #[must_use]
    pub fn log_dir(&self) -> &Path {
        return self.log_dir.as_path();
    }

    /// The `--debug-file` path Orca writes its debug log to.
    #[must_use]
    pub fn debug_log(&self) -> &Path {
        return self.debug_log.as_path();
    }

    /// The file receiving `bwrap` and Orca standard error.
    #[must_use]
    pub fn stderr_log(&self) -> &Path {
        return self.stderr_log.as_path();
    }
}

/// Removes the temporary home but keeps the diagnostic log directory.
impl Drop for OrcaLayout {
    /// Removes the session home directory on shutdown.
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.home_dir) {
            warn!(
                %error,
                path = %self.home_dir.display(),
                "failed to remove the temporary Orca home",
            );
        }
    }
}

/// Unit tests for the Orca layout directories.
#[cfg(test)]
#[path = "orca_layout_tests.rs"]
mod tests;
