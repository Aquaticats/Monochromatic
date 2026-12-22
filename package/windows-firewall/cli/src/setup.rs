//! `wfwc setup` and `uninstall`:
//! everything a new computer needs in one step.
//!
//! Setup copies the two programs where only administrators can write,
//! adds that folder to the machine PATH,
//! installs and starts the background service,
//! and starts recording refused connections.

use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

use wfwc_core::Result;
use wfwc_core::error::WfwcError;

use crate::args::{
    ApplyArgs,
    SetupArgs,
};
use crate::output::{
    GOOD,
    WARN,
    paint,
};

/// Where wfwc installs unless told otherwise.
pub const DEFAULT_PREFIX: &str = r"C:\Program Files\wfwc";
/// The two programs.
const BINARIES: [&str; 2] = ["wfwc.exe", "wfwc-svc.exe"];
/// `ERROR_SHARING_VIOLATION`:
/// another process still has the file open.
const SHARING_VIOLATION: i32 = 32;
/// How long a stopping service gets to exit.
const RELEASE_WAIT: Duration = Duration::from_secs(30);
/// Pause between attempts.
const RELEASE_POLL: Duration = Duration::from_millis(200);

/// Install.
pub fn run(args: &SetupArgs) -> Result<()> {
    let prefix = args
        .prefix
        .clone()
        .unwrap_or_else(|| return PathBuf::from(DEFAULT_PREFIX));
    // A service running as the system must not start a file ordinary users can replace.
    if prefix.to_string_lossy().to_lowercase().contains(r"\users\") {
        return Err(WfwcError::Invalid(format!(
            "refusing to set up under {}: ordinary accounts can rewrite files there\nhint: use the default, {DEFAULT_PREFIX}",
            prefix.display()
        )));
    }
    std::fs::create_dir_all(&prefix)?;
    let had_service = crate::cmd_service::is_installed();
    if had_service && !args.no_service {
        // The running service holds its program file open, and may point somewhere else.
        crate::cmd_service::uninstall()?;
    }
    copy_binaries(&prefix)?;
    if !args.no_path {
        crate::path_variable::add(&prefix)?;
    }
    if !args.no_service {
        crate::cmd_service::install_from(&prefix)?;
        crate::cmd_service::start()?;
    }
    if !args.no_blocked_log {
        wfwc_core::audit::set_records_blocked(true)?;
        outln!("refused connections are now recorded, for `wfwc blocked`");
    }
    outln!(
        "{} wfwc is set up in {}",
        paint(GOOD, "done:"),
        prefix.display()
    );
    outln!("open a NEW terminal, then type: wfwc");
    return Ok(());
}

/// Copy both programs from beside the running one.
fn copy_binaries(prefix: &Path) -> Result<()> {
    let running = std::env::current_exe()?;
    let source = running
        .parent()
        .ok_or_else(|| return WfwcError::Invalid("cannot locate the running wfwc.exe".into()))?;
    if same_folder(source, prefix) {
        outln!("the programs are already in {}", prefix.display());
        return Ok(());
    }
    for name in BINARIES {
        let from = source.join(name);
        if !from.exists() {
            return Err(WfwcError::Invalid(format!(
                "{} not found beside the running program",
                from.display()
            )));
        }
        copy_when_free(&from, &prefix.join(name)).map_err(|e| {
            return WfwcError::Invalid(format!("cannot copy {name} to {}: {e}", prefix.display()));
        })?;
        outln!("copied {name}");
    }
    return Ok(());
}

/// Copy,
/// waiting for a program that was just stopped to let go of its file.
fn copy_when_free(
    from: &Path,
    to: &Path,
) -> std::io::Result<()> {
    let deadline = Instant::now() + RELEASE_WAIT;
    loop {
        match std::fs::copy(from, to) {
            Ok(_) => return Ok(()),
            Err(error)
                if error.raw_os_error() == Some(SHARING_VIOLATION) && Instant::now() < deadline =>
            {
                std::thread::sleep(RELEASE_POLL);
            }
            Err(error) => return Err(error),
        }
    }
}

/// Whether two paths are the same folder.
fn same_folder(
    a: &Path,
    b: &Path,
) -> bool {
    let canonical = |p: &Path| {
        return std::fs::canonicalize(p).unwrap_or_else(|_| return p.to_path_buf());
    };
    return canonical(a) == canonical(b);
}

/// Remove the service and the PATH entry.
pub fn uninstall(args: &ApplyArgs) -> Result<()> {
    if args.dry_run {
        outln!("would remove the background service and the PATH entry; rules stay");
        return Ok(());
    }
    if !args.yes && !crate::confirm::ask("Remove wfwc's background service and PATH entry?")? {
        outln!("nothing was changed");
        return Ok(());
    }
    if crate::cmd_service::is_installed() {
        crate::cmd_service::uninstall()?;
    }
    let prefix = PathBuf::from(DEFAULT_PREFIX);
    crate::path_variable::remove(&prefix)?;
    outln!("{} your rules and settings are kept", paint(GOOD, "done:"));
    outln!(
        "{} delete {} to remove the programs",
        paint(WARN, "note:"),
        prefix.display()
    );
    return Ok(());
}
