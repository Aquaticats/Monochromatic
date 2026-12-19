//! What:
//!     Real-call controls for the nightly-Cargo refusal against stable Cargo.
//! Why:
//!     Stable Cargo prints the `-Z` refusal with its own wording,
//!     so only a real stable-toolchain invocation proves the explanation fires.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // nightly-cargo-refusal.test.ts: put a symlink to stable cargo first on PATH
//! ```

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     The control needs a disposable crate and a real process invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `fs` and `symlink` create the fixture folder and the `cargo` link to stable Cargo.
/// Why:
///     The tool starts `cargo` from `PATH`,
///     and a link to the real stable executable needs no script wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, symlinkSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::fs;
/// What:
///     `symlink` creates the `cargo` link under the fixture bin folder.
/// Why:
///     The tool calls `Command::new("cargo")`,
///     so a leading PATH entry selects stable Cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::os::unix::fs::symlink;
/// What:
///     `PathBuf` owns one filesystem path;
///     its sibling `&Path` only borrows one.
/// Why:
///     The fixture manifest,
///     stable Cargo binary and search path are owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::PathBuf;
/// What:
///     `Command` runs `rustup` to locate real stable Cargo,
///     and `Output` holds the tool's streams and status.
/// Why:
///     The test must run the real stable toolchain rather than a hand-written stderr string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// What:
///     The shared fixture builder and tool runner.
/// Why:
///     The control uses one fixture crate and one real process invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FAILURE_STATUS, makeStandaloneCrate, runToolWithEnvironment } from './support/mod.ts';
/// ```
use support::{
    FAILURE_STATUS,
    make_standalone_crate,
    run_tool_with_environment,
};

/// What:
///     Runs `rustup run stable cargo --version` and fails if stable is unavailable.
/// Why:
///     The control must use the installed stable Cargo that prints the real refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireStableCargoVersion(): void {
///   const result = spawnSync('rustup', ['run', 'stable', 'cargo', '--version']);
///   if (result.status !== 0) throw new Error('stable Cargo is required');
/// }
/// ```
#[cfg(unix)]
fn require_stable_cargo_version() {
    let output: Output = Command::new("rustup")
        .args(["run", "stable", "cargo", "--version"])
        .output()
        .expect("start rustup run stable cargo --version");
    assert!(
        output.status.success(),
        "rustup run stable cargo --version failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// What:
///     Finds the real stable Cargo executable with `rustup which`.
/// Why:
///     A symlink to that executable makes the tool run stable Cargo without a script wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stableCargoPath(): string {
///   return execFileSync('rustup', ['which', '--toolchain', 'stable', 'cargo']).trim();
/// }
/// ```
#[cfg(unix)]
fn stable_cargo_path() -> PathBuf {
    let output: Output = Command::new("rustup")
        .args(["which", "--toolchain", "stable", "cargo"])
        .output()
        .expect("start rustup which for stable cargo");
    assert!(
        output.status.success(),
        "rustup which --toolchain stable cargo failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text: String = String::from_utf8(output.stdout)
        .expect("the stable cargo path is UTF-8")
        .trim()
        .to_owned();
    return PathBuf::from(text);
}

/// What:
///     Checks that real stable Cargo gets the plain nightly-Cargo explanation.
/// Why:
///     Matching Cargo's actual `-Z` refusal wording keeps the fix honest across releases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runToolWithEnvironment(folder, [manifest, 'value'], [['PATH', stableFirstPath]]);
/// expect(output.stderr).toContain('the cargo on PATH is not a nightly Cargo');
/// expect(output.stderr).toContain('nightly channel of Cargo');
/// ```
#[cfg(unix)]
#[test]
fn the_nightly_explanation_fires_against_real_stable_cargo() {
    require_stable_cargo_version();
    let stable_cargo: PathBuf = stable_cargo_path();
    let folder = make_standalone_crate(
        "stable-cargo-refusal",
        "stable-cargo-refusal",
        None,
        "pub fn value() -> u32 {\n    return 42;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let manifest_text: &str = manifest
        .to_str()
        .expect("the fixture manifest path is UTF-8");
    let bin_folder: PathBuf = folder.path().join("stable-cargo-bin");
    fs::create_dir_all(&bin_folder).expect("create the stable cargo bin folder");
    symlink(&stable_cargo, bin_folder.join("cargo")).expect("link stable cargo as cargo");
    let current_path: std::ffi::OsString =
        std::env::var_os("PATH").expect("the test process has PATH");
    let mut path_entries: Vec<PathBuf> = vec![bin_folder];
    path_entries.extend(std::env::split_paths(&current_path));
    let stable_path: std::ffi::OsString =
        std::env::join_paths(path_entries).expect("the PATH entries join");
    let stable_path_text: &str = stable_path.to_str().expect("the fixture PATH is UTF-8");
    let output: Output = run_tool_with_environment(
        folder.path(),
        &[manifest_text, "value"],
        &[("PATH", stable_path_text)],
    );
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("not a nightly Cargo"),
        "the nightly explanation fires: {stderr}"
    );
    assert!(
        stderr.contains("nightly channel of Cargo"),
        "the real stable Cargo error is included: {stderr}"
    );
    assert!(
        !stderr.contains("cargo metadata failed while updating"),
        "the raw metadata failure is replaced by the explanation: {stderr}"
    );
}
