//! What:
//!  The user unit file `file-enforcer watch` runs from at login,
//! and the paths around it:
//! its directory,
//! the checkout's installed binary,
//! and the ceilings its text carries.
//! Why:
//!  The unit's words,
//! limits and measurement citation are the shipped behavior,
//! and keeping them apart leaves `watch_service.rs` to ask the user manager for them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function renderService(repository: string, binary: string): string
//! export function unitDirectoryFrom(home: string, xdgConfigHome: string | undefined): string
//! ```

/// Imports `Path`,
/// `PathBuf`.
use std::path::{
    Path,
    PathBuf,
};

/// The service unit's file name.
pub const SERVICE_NAME: &str = "file-enforcer-watch.service";

/// The memory ceiling for the service's whole control group.
/// Why:
/// Measured on the installed service's whole cgroup on 2026-12-19:
/// `memory.peak` reached 56,868,864 bytes after hand-edit rounds at a 256M runtime cap;
/// 128M is about 2.4 times that measured peak,
/// leaving room for a full read or write round while still capping a runaway process.
pub const MEMORY_MAX: &str = "128M";

/// The CPU bandwidth ceiling for the service's whole control group.
/// Why:
/// Measured on the installed service's whole cgroup on 2026-12-19:
/// three hand-edit rounds at a 100% runtime `CPUQuota` used 0.432 s of processor time in `cpu.stat`
/// with no throttling,
/// while an earlier 25% quota was throttled 45 periods (3.43 s) across five edits;
/// 100% is one core,
/// enough for an edit to finish without throttling and still a cap on a runaway loop.
pub const CPU_QUOTA: &str = "100%";

/// What:
///  The unit text that runs `watch` over one repository at login.
/// Why:
///  The unit names the checkout it watches and the installed executable it runs,
/// carries the memory and CPU ceilings with the whole-cgroup measurement beside them,
/// and is wanted by `default.target` so a login starts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderService(repository: string, binary: string): string
/// ```
pub fn render_service(
    repository: &Path,
    binary: &Path,
) -> String {
    return format!(
        "# Keeps the generated files of {repository} current all day and reverts hand edits with one notification.\n\
         # Installed by `file-enforcer watch-service install`: it writes this file, enables it without a reload,\n\
         # and starts it by name. The owner chose this service on 2026-12-19\n\
         # (doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md,\n\
         # section \"file-enforcer's watch at login\"); the session-start hook and the push checks' file check stay as backstops.\n\
         [Unit]\n\
         Description=Keep the generated files of {repository} current (file-enforcer watch)\n\
         Documentation=file://{repository}/package/file-enforcer/cli/README.md\n\
         \n\
         [Service]\n\
         Type=simple\n\
         WorkingDirectory={repository}\n\
         # notify-send and the watch executable are found from this path; the user manager supplies the session bus.\n\
         Environment=PATH=%h/.local/bin:/usr/local/bin:/usr/bin:/bin\n\
         ExecStart={binary} watch\n\
         # Size of the installed service's whole cgroup on 2026-12-19: memory.peak 56,868,864 bytes\n\
         # after hand-edit rounds at a 256M runtime cap, so MemoryMax is about 2.4 times that peak.\n\
         # cpu.stat used 0.432 s across three hand-edit rounds at a 100% runtime CPUQuota with no throttling;\n\
         # at 25% it was throttled 45 periods (3.43 s) across five rounds, so CPUQuota is one core.\n\
         MemoryMax={memory_max}\n\
         CPUQuota={cpu_quota}\n\
         # A watch that fails is started again at the manager's default restart pace; its start limit stops a persistent failure.\n\
         Restart=on-failure\n\
         \n\
         [Install]\n\
         WantedBy=default.target\n",
        repository = repository.display(),
        binary = binary.display(),
        memory_max = MEMORY_MAX,
        cpu_quota = CPU_QUOTA,
    );
}

/// What:
///  The directory a user manager reads unit files from:
///  `$XDG_CONFIG_HOME/systemd/user` when that variable names an absolute directory,
///  and `$HOME/.config/systemd/user` otherwise.
/// Why:
///  `systemd.unit(5)` names both locations for user units,
/// and the task writes the account's default folder when no XDG config home is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unitDirectoryFrom(home: string, xdgConfigHome: string | undefined): string
/// ```
pub fn unit_directory_from(
    home: &Path,
    xdg_config_home: Option<&Path>,
) -> PathBuf {
    if let Some(config_home) = xdg_config_home
        && config_home.is_absolute()
    {
        return config_home.join("systemd").join("user");
    }
    return home.join(".config").join("systemd").join("user");
}

/// What:
///  The unit directory for this process's environment.
/// Why:
///  The install command writes the account's user unit folder without a flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultUnitDirectory(): string
/// ```
pub fn default_unit_directory() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let xdg = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from);
    return unit_directory_from(&home, xdg.as_deref());
}

/// What:
///  The repository's installed `file-enforcer` link.
/// Why:
///  The unit starts the checkout's own chromapm exposure link,
/// as the other services of this repository start theirs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchBinary(repository: string): string
/// ```
pub fn watch_binary(repository: &Path) -> PathBuf {
    let chromapm = repository
        .join(".cache")
        .join("chromapm-bin")
        .join("file-enforcer");
    if chromapm.exists() {
        return chromapm;
    }
    return repository
        .join(".cache")
        .join("toolchain-bin")
        .join("file-enforcer");
}
