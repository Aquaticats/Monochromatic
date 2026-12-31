//! The same native executable must accept a changed user unit and refuse a stale or invalid one.

use monochromatic_empty_home as _;

/// What:
/// `mod` includes the fixture module and `use` imports standard-library names.
/// Why:
/// Exercise both real hook entry points in a private home.
/// TypeScript equivalent:
/// `import * as support from './support';`
mod support;
/// File operations,
/// the error result type,
/// borrowed paths and captured process output.
use std::{
    fs,
    io,
    path::Path,
    process::Output,
};

/// What:
/// `fn` defines a function.
/// `&Path` borrows a file name rather than owning a `PathBuf`.
/// `Result` carries either a pair of process outputs or a setup error.
/// Why:
/// Initialization and authorization must consult the same policy.
/// TypeScript equivalent:
/// `function runBoth(parent: string): [Output, Output] { /* may throw */ }`
fn run_both(parent: &Path) -> io::Result<[Output; 2]> {
    // What: `let Some` gets the path text if present. Its sibling `None` takes the else branch.
    // Why: Losing bytes in the path could test an unintended unit.
    // TypeScript equivalent: `const path = requireUtf8(parent);`
    let Some(path) = parent.to_str() else {
        // What: `Err` returns an error while `Ok` returns success.
        // Why: A fixture setup failure cannot count as a blocked hook.
        // TypeScript equivalent: `throw new Error('fixture path encoding');`
        return Err(io::Error::other("fixture path encoding"));
    };
    // What: `?` propagates an error and `&` lends an argument array without transferring ownership.
    // Why: Both modes must see precisely this one cgroup.
    // TypeScript equivalent: `const init = invoke(['--initialize', path], '');`
    let init = support::invoke(&["--initialize", path], "")?;
    // Borrow a valid event to isolate the budget check.
    let hook = support::invoke(&["--hook", path], &support::event("true")?)?;
    // Return both captured outputs for inspection after cleanup.
    return Ok([init, hook]);
}

/// What:
/// `&str` borrows text rather than owning a `String`.
/// Why:
/// Each failure must identify the bad input and preserve Codex's blocking status.
fn denied(
    output: Output,
    cause: &str,
) {
    // What: `assert_eq!` reports mismatches and `Some(2)` means an ordinary exit with status 2.
    // Why: Codex could still run the payload after an ordinary nonblocking failure.
    // TypeScript equivalent: `assert.equal(output.status, 2);`
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    // Borrow the captured diagnostic and tolerate invalid bytes only when displaying the test failure.
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(
        diagnostic.contains(cause),
        "{cause} missing from {diagnostic}"
    );
}

/// What:
/// `#[test]` registers a native test with nextest.
/// `Result<()>` reports setup errors without success data.
/// Why:
/// An operator should be able to change every limit without replacing the executable.
/// TypeScript equivalent:
/// `test('one executable follows a changed budget', () => { ... });`
#[test]
fn both_modes_follow_a_reconfigured_slice() -> io::Result<()> {
    // Build the old configuration first, then change every field in the same home.
    let parent = support::fixture()?;
    // Borrow the same directory for both snapshots.
    let original = run_both(&parent)?;
    // Choose distinct inputs using the old settings, including a nonzero allowance for swap.
    support::write_budget(
        &parent,
        support::LEGACY_MEMORY_GIB * 2,
        support::LEGACY_MEMORY_GIB,
        support::LEGACY_CPUS + 1,
        support::LEGACY_TASKS + 1,
    )?;
    // Capture both paths before cleanup so a regression leaves no temporary home behind.
    let changed = run_both(&parent)?;
    fs::remove_dir_all(parent)?;
    for result in [original, changed] {
        for output in result {
            assert!(output.status.success(), "{output:?}");
            assert!(output.stderr.is_empty(), "{output:?}");
        }
    }
    // Return a successful test result.
    return Ok(());
}

/// A finite but different CPU quota must block,
/// and the same ratio with a different period must work.
#[test]
fn checks_cpu_share_independently_of_period() -> io::Result<()> {
    // Use a shorter period than the original, preserving its exact ratio.
    let parent = support::fixture()?;
    let period = support::PERIOD_US / 2;
    let quota = support::LEGACY_CPUS * period;
    // What: `format!` converts the two inputs to a space-separated string.
    // Why: The control must be valid kernel syntax in both cases.
    // TypeScript equivalent: `writeFileSync(cpuPath, quota + ' ' + period);`
    fs::write(parent.join("cpu.max"), format!("{quota} {period}"))?;
    // Both hooks must accept the equivalent ratio.
    let matched = run_both(&parent)?;
    // Add just one microsecond to detect a comparison that rounds to whole CPUs or percentages.
    fs::write(parent.join("cpu.max"), format!("{} {period}", quota + 1))?;
    // Keep everything else, including the configuration, unchanged.
    let drifted = run_both(&parent)?;
    fs::remove_dir_all(parent)?;
    for output in matched {
        assert!(output.status.success(), "{output:?}");
    }
    for output in drifted {
        // The installed helper's directory is outside PATH. The remedy must name the executable.
        let diagnostic = String::from_utf8_lossy(&output.stderr);
        let binary = monochromatic_codex_plugin_bash_limit::shell_quote(env!(
            "CARGO_BIN_EXE_codex-bash-limit"
        ));
        assert!(
            diagnostic.contains(&format!("{binary} --apply ")),
            "{diagnostic}"
        );
        denied(output, "cpu.max");
    }
    // Both the positive and negative controls ran.
    return Ok(());
}

/// Missing,
/// malformed and ambiguous settings cannot silently fall back to the legacy values.
#[test]
fn refuses_missing_or_invalid_unit_settings() -> io::Result<()> {
    // Keep the controls valid so only the unit can account for refusal.
    let parent = support::fixture()?;
    // Compute the one disposable path used for every input.
    let path = support::unit_path(&parent)?;
    // Lend that path to both the read and removal operations.
    let original = fs::read_to_string(&path)?;
    fs::remove_file(&path)?;
    // Record both refusals before restoring the unit.
    let missing = run_both(&parent)?;
    // What: `Vec` owns a growable list. A slice borrows data and an array has a fixed length.
    // Why: All the cases should finish cleanup even when testing an executable that lacks this guard.
    // TypeScript equivalent: `const invalid = [];`
    let mut invalid = Vec::new();
    // Scale the largest representable integer to exercise multiplication overflow.
    let overflow = format!("{}T", u64::MAX - 1);
    for (key, value) in [
        ("MemoryMax", ""),
        ("MemoryMax", "0"),
        ("MemoryMax", "infinity"),
        ("MemoryMax", overflow.as_str()),
        ("MemoryMax", "1G\\"),
        ("MemoryMax", "1G; echo injected"),
        ("MemorySwapMax", "-1"),
        ("MemorySwapMax", "max"),
        ("CPUQuota", "0%"),
        ("CPUQuota", "100"),
        ("TasksMax", "0"),
        ("TasksMax", "1\nTasksMax=2"),
    ] {
        // Replace the named assignment without changing the remaining settings.
        let prefix = format!("{key}=");
        // What: `String::new` starts an owned buffer and `mut` permits appending.
        // Why: A borrowed line cannot hold replacement text.
        // TypeScript equivalent: `let unit = '';`
        let mut unit = String::new();
        for line in original.lines() {
            // Check the exact directive prefix.
            if line.starts_with(&prefix) {
                // Append the replacement as data.
                unit.push_str(&prefix);
                unit.push_str(value);
            } else {
                unit.push_str(line);
            }
            unit.push('\n');
        }
        // Collect the errors before replacing the file again.
        fs::write(&path, unit)?;
        invalid.push((key, run_both(&parent)?));
    }
    // A missing setting is a different failure from an empty assignment.
    fs::write(&path, original.replace("CPUQuota=", "#CPUQuota="))?;
    invalid.push(("CPUQuota", run_both(&parent)?));
    fs::remove_dir_all(parent)?;
    for output in missing {
        denied(output, "systemd/user/");
    }
    for (key, results) in invalid {
        for output in results {
            denied(output, key);
        }
    }
    // Return success only after checking both modes.
    return Ok(());
}

/// A manual update must validate the installed unit before contacting the manager.
/// The disconnected fixture also shows that the ordinary hook modes need no live bus.
#[test]
fn apply_checks_the_named_user_unit_before_contacting_systemd() -> io::Result<()> {
    // Use the fake home for every invocation, including path traversal attempts.
    let parent = support::fixture()?;
    // Borrow its unit name for the manual command.
    let Some(name) = parent.file_name() else {
        // Fail setup if the temporary directory carries no name.
        return Err(io::Error::other("fixture unit missing"));
    };
    // What: `OsStr` borrows an operating-system string without forcing a UTF-8 conversion.
    // Why: The caller chooses a single name while the helper owns the full file path.
    // TypeScript equivalent: `const mode = '--apply';`
    let mode = std::ffi::OsStr::new("--apply");
    // A valid budget must reach the disconnected systemd client.
    let unavailable = support::invoke_os(&[mode, name], "", &parent)?;
    // An invalid budget must stop before the call to systemd.
    fs::write(
        support::unit_path(&parent)?,
        "[Slice]\nMemoryMax=infinity\n",
    )?;
    let invalid = support::invoke_os(&[mode, name], "", &parent)?;
    // Capture the traversal case separately so that a missing file is not mistaken for a name refusal.
    let relative = std::ffi::OsStr::new("../other.slice");
    let traversal = support::invoke_os(&[mode, relative], "", &parent)?;
    fs::remove_dir_all(parent)?;
    denied(unavailable, "systemctl");
    denied(invalid, "MemoryMax");
    denied(traversal, "slice name");
    // Return only after each branch reported its own failure.
    return Ok(());
}

/// systemd wrote an unlimited task count and rounded a one-byte swap allowance down to zero
/// in the disposable manager test.
/// Neither value may reach a live update.
#[test]
fn apply_rejects_unlimited_or_rounded_settings_before_the_manager_call() -> io::Result<()> {
    // No running service manager is reachable from this fixture.
    let parent = support::fixture()?;
    let Some(name) = parent.file_name() else {
        return Err(io::Error::other("fixture unit missing"));
    };
    let mode = std::ffi::OsStr::new("--apply");
    let path = support::unit_path(&parent)?;
    let original = fs::read_to_string(&path)?;
    // One byte is the smallest nonzero quantity and cannot fill a memory page.
    let unaligned = original.replace(
        &format!("MemorySwapMax={}M", support::LEGACY_SWAP_MIB),
        "MemorySwapMax=1",
    );
    fs::write(&path, unaligned)?;
    let swap = support::invoke_os(&[mode, name], "", &parent)?;
    // The maximum unsigned value is systemd's numeric spelling of infinity.
    let unlimited = original.replace(
        &format!("TasksMax={}", support::LEGACY_TASKS),
        &format!("TasksMax={}", u64::MAX),
    );
    fs::write(&path, unlimited)?;
    let tasks = support::invoke_os(&[mode, name], "", &parent)?;
    fs::remove_dir_all(parent)?;
    denied(swap, "MemorySwapMax");
    denied(tasks, "TasksMax");
    // Both failed before reaching the unavailable bus.
    return Ok(());
}

/// Read settings only from the right section and normalize binary sizes and plain bytes.
#[test]
fn reads_reordered_directives_and_binary_sizes() -> io::Result<()> {
    // Exercise both ends of the suffix range without allocating the declared amounts.
    let parent = support::fixture()?;
    /// Binary step between each pair of adjacent suffixes.
    const KIB: u64 = 1024;
    /// Number of bytes in one tebibyte.
    const TIB: u64 = KIB * KIB * KIB * KIB;
    let unit = format!(
        "[Unit]\nDescription=Worker budget\n# MemoryMax=0\n[Slice]\nTasksMax = {}\n\
         MemorySwapMax=1K\nCPUQuota={}%\nMemoryMax=1T\n; comment\nCPUAccounting=yes\n",
        support::LEGACY_TASKS,
        support::LEGACY_CPUS * support::FULL_CPU_PERCENT
    );
    let path = support::unit_path(&parent)?;
    fs::write(&path, &unit)?;
    fs::write(parent.join("memory.max"), TIB.to_string())?;
    fs::write(parent.join("memory.swap.max"), KIB.to_string())?;
    let suffixed = run_both(&parent)?;
    fs::write(&path, unit.replace("1K", &KIB.to_string()))?;
    let bytes = run_both(&parent)?;
    fs::remove_dir_all(parent)?;
    for output in suffixed.into_iter().chain(bytes) {
        assert!(output.status.success(), "{output:?}");
    }
    // Check both spellings against the same control files.
    return Ok(());
}
