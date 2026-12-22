//! `wfwc backup`:
//! save,
//! restore or reset every rule and setting.
//!
//! Windows' own export format is only reachable through `netsh`,
//! so this runs it for the person.

use std::path::Path;
use std::process::Command;

use wfwc_core::Result;
use wfwc_core::error::WfwcError;

use crate::args::{
    ApplyArgs,
    BackupArgs,
    BackupCommand,
};
use crate::output::{
    GOOD,
    paint,
};

/// Run one `netsh advfirewall` operation from the system folder,
/// never from the PATH.
fn netsh(
    arguments: &[&str],
    target: Option<&Path>,
) -> Result<()> {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| return r"C:\Windows".to_string());
    let mut command = Command::new(Path::new(&root).join("System32").join("netsh.exe"));
    command.arg("advfirewall").args(arguments);
    if let Some(path) = target {
        command.arg(path);
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(WfwcError::Invalid(format!(
            "Windows refused: {}",
            String::from_utf8_lossy(&output.stdout).trim()
        )));
    }
    return Ok(());
}

/// Ask before replacing the whole configuration.
fn confirmed(
    question: &str,
    args: &ApplyArgs,
) -> Result<bool> {
    if args.dry_run {
        outln!("nothing was changed (preview)");
        return Ok(false);
    }
    if args.yes || crate::confirm::ask(question)? {
        return Ok(true);
    }
    outln!("nothing was changed");
    return Ok(false);
}

/// Dispatch the backup subcommands.
pub fn run(
    args: &BackupArgs,
    json: bool,
) -> Result<()> {
    let done = match &args.action {
        BackupCommand::Save {
            file,
        } => {
            let full = std::path::absolute(file)?;
            if full.exists() {
                return Err(WfwcError::Invalid(format!(
                    "{} already exists",
                    full.display()
                )));
            }
            netsh(&["export"], Some(&full))?;
            format!("saved to {}", full.display())
        }
        BackupCommand::Restore {
            file,
            apply,
        } => {
            let full = std::path::absolute(file)?;
            if !full.is_file() {
                return Err(WfwcError::Invalid(format!(
                    "{} does not exist",
                    full.display()
                )));
            }
            if !confirmed(
                "Replace every firewall rule and setting with the saved ones?",
                apply,
            )? {
                return Ok(());
            }
            netsh(&["import"], Some(&full))?;
            format!("restored from {}", full.display())
        }
        BackupCommand::Reset {
            apply,
        } => {
            if !confirmed(
                "Delete every custom rule and put Windows' factory settings back?",
                apply,
            )? {
                return Ok(());
            }
            netsh(&["reset"], None)?;
            "the firewall is back to factory settings".to_string()
        }
    };
    if json {
        return crate::output::json(&std::collections::BTreeMap::from([("done", done)]));
    }
    outln!("{} {done}", paint(GOOD, "done:"));
    return Ok(());
}
