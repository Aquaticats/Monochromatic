//! Verify the parent cgroup,
//! initialize its child and apply explicit budget updates.

/// Import the user unit reader and the budget it produces for every entry point.
use crate::budget;
/// Quote the recovery command just like the hook's membership path.
use monochromatic_codex_plugin_bash_limit::shell_quote;
/// What:
/// `use` imports standard-library modules;
/// `::` separates module names.
/// Why:
/// Read Linux's actual resource controls rather than trusting hook input.
/// TypeScript equivalent:
/// `import * as fs from 'node:fs';`
use std::fs;
/// Import the standard I/O error and result types.
use std::io;
/// Import borrowed paths,
/// unlike the owning `PathBuf` type.
use std::path::Path;
/// Import the subprocess builder used for session initialization and explicit budget changes.
use std::process::Command;

/// What:
/// `pub` exposes a function to sibling modules;
/// `&Path` borrows an existing path.
/// Why:
/// Every command must observe the aggregate limits that actually apply.
/// `Result<()>` carries success without data or an I/O error.
/// TypeScript equivalent:
/// `export function verify(parent: string): void { /* may throw */ }`
pub fn verify(parent: &Path) -> io::Result<()> {
    // Read the budget only from the trusted parent name, never the hook's stdin.
    let expected = budget::read(slice_name(parent)?)?;
    // Lend the parsed budget for this command only.
    return check_controls(parent, &expected);
}

/// The trusted hook passes a cgroup path.
/// Only its final component names the user unit.
fn slice_name(parent: &Path) -> io::Result<&str> {
    // What: `Some` carries a present name. Its sibling `None` takes the error path.
    // Why: Joining an absolute path would replace the user's configuration directory.
    // TypeScript equivalent: `const name = basename(parent) || fail('missing name');`
    let Some(slice) = parent.file_name() else {
        // Refuse a path with no final component.
        return Err(io::Error::other("The worker slice path has no unit name."));
    };
    // Borrow the unit name as text without replacing invalid bytes.
    let Some(name) = slice.to_str() else {
        // Return a diagnostic for an unrepresentable name.
        return Err(io::Error::other("The worker slice name must be UTF-8."));
    };
    if !name.ends_with(".slice") {
        // Restrict initialization and lookup to slice units.
        return Err(io::Error::other("The worker unit name must end in .slice."));
    }
    // The name still borrows the caller's parent path.
    return Ok(name);
}

/// Read one live control with the path needed to diagnose a missing controller.
fn control(
    parent: &Path,
    name: &str,
) -> io::Result<String> {
    let path = parent.join(name);
    // What: a `match` turns the read's `Err` into one naming the path, and `format!` fills the braces with values.
    // Why: Reading the missing control must tell the operator which file to check.
    // TypeScript equivalent: `try { return readFileSync(path); } catch (error) { throw explain(path, error); }`
    let read_result = fs::read_to_string(&path);
    return match read_result {
        Ok(text) => Ok(text),
        Err(error) => Err(io::Error::other(format!(
            "Could not read {}. {error}",
            path.display()
        ))),
    };
}

/// Include the installed path because the libexec directory is outside the shell search path.
fn recovery_command(parent: &Path) -> io::Result<String> {
    // Resolve the executable only while reporting a mismatch.
    let executable = std::env::current_exe()?;
    let Some(path) = executable.to_str() else {
        return Err(io::Error::other(
            "The hook executable path must be UTF-8 for a recovery command.",
        ));
    };
    // Encode both words independently so that directory and unit names remain literal arguments.
    let name = slice_name(parent)?;
    return Ok(format!(
        "{} --apply {}",
        shell_quote(path),
        shell_quote(name)
    ));
}

/// What:
/// `&budget::Budget` lends a record of numbers to this check without copying it.
/// Why:
/// A stale assignment can leave any one control out of sync after an edit.
/// TypeScript equivalent:
/// `function checkControls(parent: string, budget: Budget): void { ... }`
fn check_controls(
    parent: &Path,
    budget: &budget::Budget,
) -> io::Result<()> {
    // Each setting is already in the units exposed by the corresponding kernel file.
    for (file, expected) in [
        ("memory.max", budget.memory),
        ("memory.swap.max", budget.swap),
        ("pids.max", budget.tasks),
    ] {
        // What: `?` propagates a read error to the caller rather than supplying a default.
        // Why: Unreadable controls cannot establish the worker budget.
        // TypeScript equivalent: `const observed = readFileSync(join(parent, file), 'utf8');`
        let observed = control(parent, file)?;
        // Compare the exact decimal spelling to reject the kernel's unbounded sentinel.
        if observed.trim() != expected.to_string() {
            // Preserve the expected and observed values when the running slice is stale.
            return Err(io::Error::other(format!(
                "{} has {file}={:?}, expected {expected}. Check the unit, then run {} outside Codex.",
                parent.display(),
                observed.trim(),
                recovery_command(parent)?
            )));
        }
    }
    // Read both quota and scheduling period from the kernel's CPU control.
    let cpu = control(parent, "cpu.max")?;
    // Advance through the two kernel fields without allocating a list.
    let mut fields = cpu.split_whitespace();
    // Require the quota field before parsing it.
    let Some(quota) = fields.next() else {
        // Return the missing-field error.
        return Err(io::Error::other("Worker cpu.max has no quota."));
    };
    // Require the scheduling period independently of the quota.
    let Some(period) = fields.next() else {
        // Preserve which CPU field is absent.
        return Err(io::Error::other("Worker cpu.max has no period."));
    };
    // What: `u64` is an unsigned 64-bit integer; siblings include u32, i32, i64 and usize.
    // Why: Kernel quota values are nonnegative numbers, not memory indexes or signed values.
    // TypeScript equivalent: `const quotaValue = parsePositiveInteger(quota);`
    let Ok(quota_value) = quota.parse::<u64>() else {
        // An unrestricted control reads `max` in place of a quota.
        return Err(io::Error::other("Worker cpu.max needs a finite CPUQuota."));
    };
    // Parse the period using the same checked integer conversion.
    let Ok(period_value) = period.parse::<u64>() else {
        // A period is required for an exact percentage comparison.
        return Err(io::Error::other("Worker cpu.max needs a numeric period."));
    };
    if quota_value == 0 || period_value == 0 || fields.next().is_some() {
        // Reject malformed controls before comparing ratios.
        return Err(io::Error::other(
            "Worker cpu.max must contain a finite positive quota and period.",
        ));
    }
    /// A fully occupied CPU at systemd's percentage scale.
    const FULL_CPU_PERCENT: u128 = 100;
    // What: `u128::from` widens an unsigned 64-bit integer to 128 bits before multiplying.
    // Why: Exact cross multiplication avoids overflow and rounding even with a different kernel period.
    // TypeScript equivalent: `if (BigInt(quota) * 100n !== BigInt(period) * percent) throw mismatch;`
    if u128::from(quota_value) * FULL_CPU_PERCENT
        != u128::from(period_value) * u128::from(budget.cpu_percent)
    {
        // Show both fields so the configured percentage can be checked against any kernel period.
        return Err(io::Error::other(format!(
            "{} has cpu.max={:?}, expected CPUQuota={}%. Check the unit, then run {} outside Codex.",
            parent.display(),
            cpu.trim(),
            budget.cpu_percent,
            recovery_command(parent)?
        )));
    }
    // What: `Ok(())` returns successful completion without a payload.
    // Why: Verification supplies no authority to change the limits.
    // TypeScript equivalent: `return;`
    return Ok(());
}

/// Linux rounds byte limits to whole pages.
/// Reject any such change before starting a slice or updating one in use.
/// The per-command check uses the exact live byte counts and spawns no process.
fn check_page_sizes(budget: &budget::Budget) -> io::Result<()> {
    // Ask the local C library through its configuration tool so no architecture-specific size is assumed.
    let page = Command::new("/usr/bin/getconf").arg("PAGESIZE").output()?;
    if !page.status.success() {
        // Keep a failed query distinct from a size configuration error.
        return Err(io::Error::other(format!(
            "getconf PAGESIZE failed. {}",
            String::from_utf8_lossy(&page.stderr).trim()
        )));
    }
    // Read a positive page size before testing divisibility.
    let text = std::str::from_utf8(&page.stdout).map_err(io::Error::other)?;
    let bytes = text.trim().parse::<u64>().map_err(io::Error::other)?;
    if bytes == 0 {
        return Err(io::Error::other("getconf PAGESIZE returned zero."));
    }
    for (key, value) in [("MemoryMax", budget.memory), ("MemorySwapMax", budget.swap)] {
        // Whole pages include exactly zero pages for disabled swap.
        if !value.is_multiple_of(bytes) {
            return Err(io::Error::other(format!(
                "{key} must be a multiple of the system page size ({bytes} bytes)."
            )));
        }
    }
    // Every size is representable in whole pages.
    return Ok(());
}

/// Initialize the user-owned slice and child before per-command hooks run.
/// TypeScript equivalent:
/// `export function initialize(parent: string): void { /* may throw */ }`
pub fn initialize(parent: &Path) -> io::Result<()> {
    // Require a valid installed budget first. Starting a missing slice by name alone can create an unlimited unit.
    let name = slice_name(parent)?;
    // One read per initialization keeps all four settings together.
    let expected = budget::read(name)?;
    if !parent.exists() {
        // Validate the size before asking systemd to create any controls.
        check_page_sizes(&expected)?;
        // Start only the configured slice; arguments are separate process values, not shell text.
        let status = Command::new("/usr/bin/systemctl")
            .args(["--user", "start", "--", name])
            .status()?;
        if !status.success() {
            // Preserve the failed startup as a setup failure.
            return Err(io::Error::other(
                "systemctl could not start the worker slice.",
            ));
        }
    }
    // Reuse verification before creating a writable child under this parent.
    check_controls(parent, &expected)?;
    // Repeated initialization leaves the shared cgroup and running workers intact.
    fs::create_dir_all(parent.join("codex"))?;
    // Complete setup without an output payload.
    return Ok(());
}

/// Update an already initialized Codex slice from the installed unit on an explicit user request.
/// The ordinary hook paths never write limits.
/// A runtime override avoids reloading the desktop's service manager and expires at reboot.
/// The installed file supplies the same values to the next manager.
pub fn apply(name: &str) -> io::Result<()> {
    // Accept exactly one unit name. A path or a glob could select a different file or several units.
    if !name.ends_with(".slice") || name.contains(['/', '*', '?', '[', ']']) {
        // Refuse before constructing any path or calling systemctl.
        return Err(io::Error::other(
            "Pass one .slice name to --apply without a path or pattern.",
        ));
    }
    // Parse every assignment before asking systemd to make any change.
    let desired = budget::read(name)?;
    // Detect rounding before a live job could lose its previous allowance.
    check_page_sizes(&desired)?;
    // Ask the manager for its live cgroup instead of reconstructing the UID and slice hierarchy.
    let query = Command::new("/usr/bin/systemctl")
        .args([
            "--user",
            "show",
            "--property=ControlGroup",
            "--value",
            "--",
            name,
        ])
        .output()?;
    if !query.status.success() {
        // Retain the systemd client's explanation of an inaccessible user session.
        return Err(io::Error::other(format!(
            "systemctl could not locate {name}. Run --apply from your login terminal. {}",
            String::from_utf8_lossy(&query.stderr).trim()
        )));
    }
    // What: `from_utf8` lends text from the captured bytes and rejects invalid sequences.
    // Why: Only the exact live cgroup reported by the manager may be changed.
    // TypeScript equivalent: `const path = new TextDecoder('utf-8', { fatal: true }).decode(query.stdout);`
    let path = std::str::from_utf8(&query.stdout).map_err(io::Error::other)?;
    // The returned path is absolute within the kernel's cgroup hierarchy.
    let Some(relative) = path.trim().strip_prefix('/') else {
        // A stopped slice has no cgroup.
        return Err(io::Error::other(format!(
            "{name} is inactive. Start a Codex session first."
        )));
    };
    let parent = Path::new("/sys/fs/cgroup").join(relative);
    // An unrelated slice must never become a target just because its file contains limits.
    if slice_name(&parent)? != name || !parent.join("codex/cgroup.procs").is_file() {
        // Require the membership destination created by this package.
        return Err(io::Error::other(format!(
            "{name} has no initialized Codex worker group."
        )));
    }
    // Pass normalized integer properties as distinct arguments. Never forward raw unit text.
    let update = Command::new("/usr/bin/systemctl")
        .args(["--user", "--runtime", "set-property", "--", name])
        .arg(format!("MemoryMax={}", desired.memory))
        .arg(format!("MemorySwapMax={}", desired.swap))
        .arg(format!("CPUQuota={}%", desired.cpu_percent))
        .arg(format!("TasksMax={}", desired.tasks))
        .output()?;
    if !update.status.success() {
        // The caller should check actual values before resuming work.
        return Err(io::Error::other(format!(
            "systemctl could not apply the budget to {name}. Check the running controls. {}",
            String::from_utf8_lossy(&update.stderr).trim()
        )));
    }
    // Verify the live controls against a fresh read, including any edit made during the update.
    return verify(&parent);
}
