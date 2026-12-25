//! Read the budget from the same user unit that systemd loads.
//! The supported subset is documented in the package README.
//! The kernel checks in `limits.rs` also catch stale units and conflicting overrides.

/// What:
/// `use` brings standard-library names into scope.
/// `::` separates modules.
/// Why:
/// One local file read avoids a service-manager call on every shell command.
/// TypeScript equivalent:
/// `import { readFileSync } from 'node:fs';`
use std::{
    collections::BTreeMap,
    env,
    fs,
    io,
    path::PathBuf,
};

/// What:
/// `pub(crate) struct` makes one record type visible inside this executable.
/// Why:
/// Both hooks compare the same kind of settings with the running kernel.
/// TypeScript equivalent:
/// `type Budget = { memory: bigint; swap: bigint; cpuPercent: bigint; tasks: bigint };`
pub(crate) struct Budget {
    /// What:
    /// `u64` holds wider unsigned integers than `u32`.
    /// Its width stays fixed on hosts where `usize` follows pointer width.
    /// Why:
    /// The memory ceiling counts bytes and can exceed the range of a 32-bit value.
    /// TypeScript equivalent:
    /// `memory: bigint;`
    pub(crate) memory: u64,
    /// Swap in bytes,
    /// including zero to disable it.
    pub(crate) swap: u64,
    /// CPU time as a whole percentage of a single CPU.
    pub(crate) cpu_percent: u64,
    /// The shared count of processes and threads.
    pub(crate) tasks: u64,
}

/// What:
/// `fn` declares a function.
/// `Result` holds a successful owned `PathBuf` or an I/O error.
/// A borrowed `&Path` would require a path owned elsewhere.
/// Why:
/// Follow the user's systemd search path and never read a budget relative to a project directory.
/// TypeScript equivalent:
/// `function configurationDirectory(): string { /* may throw */ }`
fn configuration_directory() -> io::Result<PathBuf> {
    // What: `Some` extracts a present environment value. `None` means it was unset.
    // Why: Native file names can contain bytes that cannot be decoded as UTF-8.
    // TypeScript equivalent: `if (process.env.XDG_CONFIG_HOME !== undefined) { ... }`
    if let Some(config) = env::var_os("XDG_CONFIG_HOME") {
        // Own the path while checking whether the XDG location is usable.
        let directory = PathBuf::from(config);
        if directory.is_absolute() {
            // What: `Ok` returns a successful result and `Err` reports failure.
            // Why: An absolute XDG path wins even when HOME is unset.
            // TypeScript equivalent: `return directory;`
            return Ok(directory);
        }
    }
    // Resolve the default location only from an absolute home.
    if let Some(home) = env::var_os("HOME") {
        // Preserve the native path bytes again.
        let directory = PathBuf::from(home);
        if directory.is_absolute() {
            // Use systemd's default per-user configuration location.
            return Ok(directory.join(".config"));
        }
    }
    // Refuse to look for a budget under the caller's current directory.
    return Err(io::Error::other(
        "Set an absolute XDG_CONFIG_HOME or HOME to locate the systemd user slice.",
    ));
}

/// What:
/// `&str` borrows text for the call,
/// where `String` would own a separate copy.
/// Why:
/// Validate a whole unsigned decimal field without accepting signs,
/// expressions or an unbounded value.
/// TypeScript equivalent:
/// `function decimal(key: string, text: string): bigint { /* may throw */ }`
fn decimal(
    key: &str,
    text: &str,
) -> io::Result<u64> {
    // Check the raw spelling before the integer parser, which also accepts a plus sign.
    for byte in text.bytes() {
        if !byte.is_ascii_digit() {
            // What: `format!` interpolates the key into owned diagnostic text.
            // Why: The operator needs the offending directive to correct the unit outside Codex.
            // TypeScript equivalent: `throw new Error(key + ' needs a whole number.');`
            return Err(io::Error::other(format!("{key} needs a whole number.")));
        }
    }
    // What: `::<u64>` selects the integer width. `let Ok` extracts it or takes the error branch.
    // Why: Empty values and integer overflow must block the command.
    // TypeScript equivalent: `const value = requireUnsignedInteger(text);`
    let Ok(value) = text.parse::<u64>() else {
        // Retain the setting name even when the integer parser rejects the value.
        return Err(io::Error::other(format!("{key} is empty or too large.")));
    };
    if value == u64::MAX {
        // systemd set pids.max to max for this decimal spelling in the isolated manager.
        return Err(io::Error::other(format!(
            "{key} must be finite. The maximum unsigned value means infinity."
        )));
    }
    if value == 0 && key != "MemorySwapMax" {
        // Preserve zero as the supported way to disable swap.
        return Err(io::Error::other(format!("{key} must be positive.")));
    }
    // Return a valid whole number with its original scale.
    return Ok(value);
}

/// Convert systemd's binary size suffixes to kernel bytes and strip the CPU percentage sign.
fn value_in_control_units(
    key: &str,
    raw: &str,
) -> io::Result<u64> {
    if key == "CPUQuota" {
        // Require the explicit percentage sign systemd expects.
        let Some(percentage) = raw.strip_suffix('%') else {
            // Explain how to correct the assignment.
            return Err(io::Error::other(
                "CPUQuota needs a whole percentage ending in %.",
            ));
        };
        return decimal(key, percentage);
    }
    if key == "TasksMax" {
        return decimal(key, raw);
    }
    /// Bytes per KiB for the K suffix in `systemd.resource-control(5)`.
    const KIB: u64 = 1024;
    /// Bytes per MiB for the M suffix.
    const MIB: u64 = KIB * KIB;
    /// Bytes per GiB for the G suffix.
    const GIB: u64 = MIB * KIB;
    /// Bytes per TiB for the T suffix.
    const TIB: u64 = GIB * KIB;
    for (suffix, scale) in [('K', KIB), ('M', MIB), ('G', GIB), ('T', TIB)] {
        // A missing suffix leaves the original text available to the next case.
        if let Some(digits) = raw.strip_suffix(suffix) {
            // What: `?` propagates an error immediately and otherwise unwraps the returned number.
            // Why: Invalid input must never reach the multiplication.
            // TypeScript equivalent: `const amount = decimal(key, digits);`
            let amount = decimal(key, digits)?;
            // Checked multiplication returns None on overflow, keeping this a blocking error instead of a panic.
            let Some(bytes) = amount.checked_mul(scale) else {
                // Include the overflowing directive in the diagnostic.
                return Err(io::Error::other(format!("{key} is too large in bytes.")));
            };
            // Return the normalized byte count.
            return Ok(bytes);
        }
    }
    // A bare memory size is already a byte count.
    return decimal(key, raw);
}

/// What:
/// A borrowed `BTreeMap` looks up the numbers by directive name,
/// like a TypeScript Map.
/// Why:
/// An omitted directive must fail even if an old limit happens to remain active.
/// TypeScript equivalent:
/// `function required(settings: Map<string, bigint>, key: string): bigint { ... }`
fn required(
    settings: &BTreeMap<&str, u64>,
    key: &str,
) -> io::Result<u64> {
    // What: `copied` copies the number out of the map instead of borrowing its value.
    // Why: The returned budget must outlive the temporary map.
    // TypeScript equivalent: `const result = settings.get(key);`
    let Some(value) = settings.get(key).copied() else {
        // Identify exactly which directive is absent.
        return Err(io::Error::other(format!("Missing {key} in [Slice].")));
    };
    // Return the validated number.
    return Ok(value);
}

/// Read the budget directives in a `[Slice]` section,
/// once each,
/// in any order.
fn parse(unit: &str) -> io::Result<Budget> {
    // Keep at most one entry per recognized setting. Unknown systemd options stay with systemd.
    let mut settings = BTreeMap::new();
    let mut in_slice = false;
    for raw in unit.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') {
            in_slice = line == "[Slice]";
            continue;
        }
        if !in_slice {
            continue;
        }
        // Split just once so an extra equals sign stays in the value and fails numeric validation.
        let Some((left, right)) = line.split_once('=') else {
            // A missing equals sign is never a valid setting.
            return Err(io::Error::other(format!(
                "Expected a [Slice] assignment in {line:?}."
            )));
        };
        let key = left.trim();
        if key != "MemoryMax" && key != "MemorySwapMax" && key != "CPUQuota" && key != "TasksMax" {
            continue;
        }
        // Convert the value once, retaining the control's own units.
        let value = value_in_control_units(key, right.trim())?;
        if settings.insert(key, value).is_some() {
            // A second value could silently replace the one the operator intended.
            return Err(io::Error::other(format!(
                "Specify {key} only once in [Slice]."
            )));
        }
    }
    // Lend the map to each lookup and return the fully validated record.
    return Ok(Budget {
        // A missing memory ceiling is an error.
        memory: required(&settings, "MemoryMax")?,
        // Zero swap must be explicit.
        swap: required(&settings, "MemorySwapMax")?,
        // The kernel reports CPU time as a ratio.
        cpu_percent: required(&settings, "CPUQuota")?,
        // Count all tasks in the shared slice.
        tasks: required(&settings, "TasksMax")?,
    });
}

/// Read the installed unit on every invocation,
/// reporting its full path on any failure.
pub(crate) fn read(name: &str) -> io::Result<Budget> {
    // Join the trusted final path component under the absolute configuration directory.
    let path = configuration_directory()?.join("systemd/user").join(name);
    // What: `&path` lends the path to the file read, and a `match` turns the read's `Err` into one naming the path.
    // Why: An unreadable unit must identify the exact path to restore.
    // TypeScript equivalent: `try { readFileSync(path); } catch (error) { throw explain(path, error); }`
    let unit_result = fs::read_to_string(&path);
    let unit = match unit_result {
        Ok(unit) => unit,
        Err(error) => {
            return Err(io::Error::other(format!(
                "Restore the worker unit {}. {error}",
                path.display()
            )));
        }
    };
    // Borrow the text for parsing and name its source on a malformed entry.
    let parsed = parse(&unit);
    return match parsed {
        Ok(budget) => Ok(budget),
        Err(error) => Err(io::Error::other(format!(
            "Correct {}. {error}",
            path.display()
        ))),
    };
}
