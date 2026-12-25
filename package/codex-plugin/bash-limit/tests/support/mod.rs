//! Disposable files and native process helpers shared by integration tests.

/// Import the trait that adds `from_mode` to `Permissions`.
use std::os::unix::fs::PermissionsExt;
/// What:
/// `use` imports names;
/// `::` separates module names.
/// Why:
/// Tests need files,
/// paths,
/// errors,
/// and child processes without a test framework dependency.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// import { spawnSync } from 'node:child_process';
/// ```
use std::{
    ffi::OsStr,
    fs,
    io,
    io::Write,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Output,
        Stdio,
    },
};

/// What:
/// `pub pub const OWNER_ONLY_MODE: u32 = 0o700;` is the mode rule ATH requires for the shared scratch root:
/// read,
/// write and search for the owner and nothing for anyone else.
/// Why:
/// The fixture sets it and `tests/fixture.rs` asserts it,
/// both from this one value,
/// so a change to the requirement is one edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWNER_ONLY_MODE = 0o700;
/// ```
pub const OWNER_ONLY_MODE: u32 = 0o700;

/// What:
/// `pub fn` exports a function;
/// `Result<PathBuf>` carries a path or an I/O error.
/// `PathBuf` owns its filename;
/// sibling `&Path` borrows an existing filename.
/// Why:
/// Each test needs its own directory that remains usable after this function returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fixture(): string { /* may throw */ }
/// ```
pub fn fixture() -> io::Result<PathBuf> {
    // What: `map_err` converts an error; `?` returns early when an operation fails.
    // Why: A missing injected home must fail instead of touching an unintended directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = requireEnv('HOME');
    // ```
    let home = std::env::var("HOME").map_err(io::Error::other)?;
    return fixture_in(Path::new(&home));
}

/// What:
/// `pub fn fixture_in(home: &Path) -> io::Result<PathBuf>` declares the fixture builder for one home directory,
/// borrowed so a test can pass a disposable home instead of the process's own.
/// Why:
/// The scratch root's mode only shows up when the directory does not exist yet,
/// which is exactly the injected-home case,
/// and a test that changes `HOME` for the whole process would race every sibling test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function fixtureIn(home: string): string { ... }
/// ```
pub fn fixture_in(home: &Path) -> io::Result<PathBuf> {
    // Own the scratch path so tests never depend on a particular username.
    let scratch = home.join("temp/agent");
    // What: `&scratch` lends this value without transferring ownership.
    // Why: Directory creation and mktemp both need the same filename.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(scratch, { recursive: true });
    // ```
    fs::create_dir_all(&scratch)?;
    // What: `set_permissions` replaces the mode `create_dir_all` left behind, and `from_mode` reads the octal
    // literal. `?` returns the error when the directory cannot be changed.
    // Why: `create_dir_all` applies the process umask (typically `0755`), and rule ATH requires the shared scratch
    // root to be `0700` because trust checks reject group and other bits. Setting it after creation also corrects a
    // directory an earlier run left looser, which a creation-time mode cannot do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(scratch, 0o700);
    // ```
    fs::set_permissions(&scratch, fs::Permissions::from_mode(OWNER_ONLY_MODE))?;
    // Request a private unique directory; its quote and space exercise shell escaping.
    let output = Command::new("mktemp")
        .arg("--directory")
        .arg(scratch.join("codex-'quoted path'-XXXXXXXX.slice"))
        .output()?;
    if !output.status.success() {
        // What: `Err` signals failure; sibling `Ok` signals success.
        // Why: A failed fixture setup must not become an empty or shared test path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('mktemp could not create the fixture');
        // ```
        // Decode stderr for the failure report, replacing only invalid diagnostic bytes.
        return Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    // Decode mktemp's bytes without substituting invalid characters.
    let text = String::from_utf8(output.stdout).map_err(io::Error::other)?;
    // Own the filename after removing mktemp's final newline.
    let parent = PathBuf::from(text.trim_end());
    fs::create_dir(parent.join("codex"))?;
    fs::write(parent.join("codex/cgroup.procs"), "")?;
    // Keep the October deployment as a compatibility case even when the shipped defaults change.
    write_budget(
        &parent,
        LEGACY_MEMORY_GIB,
        LEGACY_SWAP_MIB,
        LEGACY_CPUS,
        LEGACY_TASKS,
    )?;
    // Return the successfully constructed independent directory.
    return Ok(parent);
}

/// The October installation in `doc/decision/codex-shell-worker-limits.md` used this many GiB.
pub const LEGACY_MEMORY_GIB: u64 = 4;
/// The same installation disabled swap.
pub const LEGACY_SWAP_MIB: u64 = 0;
/// CPU time in units of one logical CPU at full use.
pub const LEGACY_CPUS: u64 = 2;
/// The owner's October increase after the earlier task ceiling rejected new threads.
pub const LEGACY_TASKS: u64 = 2048;
/// The kernel's second `cpu.max` field from the restored October deployment in microseconds.
pub const PERIOD_US: u64 = 100_000;
/// One CPU at full use is one hundred percent in systemd.
pub const FULL_CPU_PERCENT: u64 = 100;

/// Locate the fake systemd user unit inside the disposable home named by the parent.
pub fn unit_path(parent: &Path) -> io::Result<PathBuf> {
    // What: `Some` carries a present file name. Its sibling `None` takes the error branch.
    // Why: Every fixture needs the same unit name as its cgroup.
    // TypeScript equivalent: `const name = basename(parent) || fail('missing name');`
    let Some(name) = parent.file_name() else {
        // Refuse to guess the name of a fixture.
        return Err(io::Error::other("expected a fixture unit name"));
    };
    // Return the joined path to the caller.
    return Ok(parent.join(".config/systemd/user").join(name));
}

/// Write one systemd input and its corresponding kernel outputs using independent unit conversions.
/// The fixture's numbers are small enough for exact unsigned multiplication.
pub fn write_budget(
    parent: &Path,
    memory_gib: u64,
    swap_mib: u64,
    cpus: u64,
    tasks: u64,
) -> io::Result<()> {
    /// Binary step from one systemd size suffix to the next.
    const KIB: u64 = 1024;
    /// Bytes per MiB for the fixture's swap input.
    const MIB: u64 = KIB * KIB;
    /// Bytes per GiB for the fixture's memory input.
    const GIB: u64 = MIB * KIB;
    // What: `format!` fills braces with data, returning an owned String rather than a borrowed &str.
    // Why: The fixture and the kernel output must vary together.
    // TypeScript equivalent: `const unit = "[Slice]\\nMemoryMax=" + memoryGiB + "G\\n...";`
    let unit = format!(
        "[Slice]\nMemoryMax={memory_gib}G\nMemorySwapMax={swap_mib}M\nCPUQuota={}%\nTasksMax={tasks}\n",
        cpus * FULL_CPU_PERCENT
    );
    // Keep the configuration inside this fixture's own home.
    fs::create_dir_all(parent.join(".config/systemd/user"))?;
    // Write the input and each corresponding newline-terminated kernel file.
    fs::write(unit_path(parent)?, unit)?;
    fs::write(parent.join("memory.max"), format!("{}\n", memory_gib * GIB))?;
    fs::write(
        parent.join("memory.swap.max"),
        format!("{}\n", swap_mib * MIB),
    )?;
    fs::write(parent.join("pids.max"), format!("{tasks}\n"))?;
    fs::write(
        parent.join("cpu.max"),
        format!("{} {PERIOD_US}\n", cpus * PERIOD_US),
    )?;
    // The caller owns cleanup.
    return Ok(());
}

/// Borrow an argument list and stdin text,
/// returning the actual binary's captured output.
/// `&[&str]` borrows a variable-size list;
/// `[T; N]` fixes its length and `Vec<T>` owns it.
/// Borrowing avoids copying caller-owned command arguments.
pub fn invoke(
    arguments: &[&str],
    input: &str,
) -> io::Result<Output> {
    // What: `map` borrows each `&str` as an `&OsStr` without allocating the text.
    // Why: One launch path serves both callers, so plain-text and raw-byte arguments cannot drift apart.
    let os_arguments: Vec<&OsStr> = arguments
        .iter()
        .map(|argument| {
            return OsStr::new(argument);
        })
        .collect();
    // What: `get` returns an optional item and `unwrap_or` supplies a fallback for incomplete invocations.
    // Why: A malformed argument list must never select the user's real home.
    // TypeScript equivalent: `const home = args[1] ?? testDirectory;`
    let home = arguments
        .get(1)
        .copied()
        .unwrap_or(env!("CARGO_TARGET_TMPDIR"));
    // The disposable cgroup directory also serves as the child's home.
    return invoke_os(&os_arguments, input, Path::new(home));
}

/// Borrow an argument list of raw operating-system strings,
/// stdin text,
/// and a disposable home,
/// returning the actual binary's captured output.
/// Why:
/// An argument that is not UTF-8 has no `&str` spelling,
/// so refusing one needs its own entry point into the same launch.
/// A child without `DBUS_SESSION_BUS_ADDRESS` and `XDG_RUNTIME_DIR` cannot reach a user bus,
/// which makes a slice start fail without touching the shared user manager.
pub fn invoke_os(
    arguments: &[&OsStr],
    input: &str,
    home: &Path,
) -> io::Result<Output> {
    // What: `env!` embeds Cargo's executable path at compile time; `mut` permits removing variables and writing stdin.
    // Why: Tests exercise this crate's executable, including entry-point validation and exit codes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(builtBinary, args, { stdio: 'pipe', env: scrubbed });
    // ```
    let mut command = Command::new(env!("CARGO_BIN_EXE_codex-bash-limit"));
    // What: `env_remove` deletes one variable from the child's inherited environment.
    // Why: The tests use only their private configuration and can never start a real user slice.
    command.env("HOME", home);
    command.env_remove("XDG_CONFIG_HOME");
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    command.env_remove("XDG_RUNTIME_DIR");
    let mut child = command
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    // Borrow stdin temporarily; an absent pipe is an explicit fixture failure.
    let pipe = child.stdin.as_mut().ok_or_else(|| {
        // Return the error from this zero-argument closure (`||`).
        return io::Error::other("native hook stdin pipe missing");
    })?;
    // What:
    // `write_all` returns `Result<()>`, and `match` tells its failures apart.
    // `as_bytes` lends the text as UTF-8 bytes.
    // Why:
    // A hook that refuses its arguments exits without reading standard input,
    // so whether this write finds the pipe still open depends on which of the two processes runs first:
    // it ended `BrokenPipe` on a GitHub runner.
    // Codex ignores exactly that error and reads the exit status
    // (`codex-rs/hooks/src/engine/command_runner.rs` at tag `rust-v0.180.0`, function `run_command`),
    // so the test does the same and judges the child by what it answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { child.stdin.write(input); } catch (error) { if (error.code !== 'EPIPE') throw error; }
    // ```
    match pipe.write_all(input.as_bytes()) {
        Ok(()) => {}
        // `if` after the pattern takes this branch only for a closed pipe.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => {}
        // `Err(error)` hands every other failure to the test.
        Err(error) => return Err(error),
    }
    // wait_with_output closes stdin before waiting, allowing read-to-end in the hook.
    return child.wait_with_output();
}

/// Encode a command event through serde_json,
/// borrowing the original shell text.
pub fn event(command: &str) -> io::Result<String> {
    // Serialize the command at the JSON boundary, preserving every shell character.
    let encoded = serde_json::to_string(command).map_err(io::Error::other)?;
    // Own a mutable string; `String` can grow while sibling `&str` only borrows text.
    let mut input = String::from(
        "{\"hook_event_name\":\"PreToolUse\",\"tool_name\":\"Bash\",\"tool_input\":{\"command\":",
    );
    // Lend the encoded JSON string to the destination buffer.
    input.push_str(&encoded);
    input.push_str("}}");
    return Ok(input);
}
