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

use monochromatic_empty_home as _;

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
///     Finds the real stable Cargo executable when rustup reports an installed stable toolchain,
///     or prints why the control is skipped and answers `None`.
/// Why:
///     A CI job installs only the locked nightly toolchain,
///     and current rustup installs stable on demand for `rustup which`,
///     so the installed-toolchain list is read before asking for the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stableCargoIfAvailable(): string | undefined {
///   const list = spawnSync('rustup', ['toolchain', 'list']);
///   if (list.error || list.status !== 0 || !installedStableToolchain(list.stdout)) { console.error(`skipping the nightly-Cargo refusal control: ${reason}`); return undefined; }
///   const result = spawnSync('rustup', ['which', '--toolchain', 'stable', 'cargo']);
///   if (result.error || result.status !== 0) { console.error(`skipping the nightly-Cargo refusal control: ${reason}`); return undefined; }
///   return result.stdout.trim();
/// }
/// ```
#[cfg(unix)]
fn stable_cargo_if_available() -> Option<PathBuf> {
    // What:     `match` picks the arm whose pattern fits the value; `Ok(output)` carries a started program's `Output` and `Err(error)` a start failure.
    // Why:      A runner without `rustup` skips this control with a printed reason instead of panicking.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let listOutput: SpawnSyncReturns<string>;
    // try { listOutput = spawnSync('rustup', ['toolchain', 'list'], { encoding: 'utf8' }); }
    // catch (error) { console.error(`skipping the nightly-Cargo refusal control: ${error}`); return undefined; }
    // ```
    let list_output: Output = match Command::new("rustup").args(["toolchain", "list"]).output() {
        Ok(output) => output,
        Err(error) => {
            eprintln!(
                "skipping the nightly-Cargo refusal control: rustup could not be started: {error}"
            );
            return None;
        }
    };
    if !list_output.status.success() {
        eprintln!(
            "skipping the nightly-Cargo refusal control: rustup toolchain list failed: {}",
            String::from_utf8_lossy(&list_output.stderr).trim()
        );
        return None;
    }
    // `list_text` holds rustup's installed-toolchain listing.
    let list_text: String = String::from_utf8_lossy(&list_output.stdout).into_owned();
    // `stable_installed` is true when an installed toolchain has the stable channel name.
    let stable_installed: bool = list_text.lines().any(|line| {
        let name: &str = line.split_whitespace().next().unwrap_or("");
        return name == "stable" || name.starts_with("stable-");
    });
    if !stable_installed {
        eprintln!("skipping the nightly-Cargo refusal control: no stable toolchain is installed");
        return None;
    }
    // What:     `match` picks the arm whose pattern fits the value; `Ok(output)` carries a started program's `Output` and `Err(error)` a start failure.
    // Why:      The installed-toolchain listing said stable exists, so asking for its Cargo path installs nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let output: SpawnSyncReturns<string>;
    // try { output = spawnSync('rustup', ['which', '--toolchain', 'stable', 'cargo'], { encoding: 'utf8' }); }
    // catch (error) { console.error(`skipping the nightly-Cargo refusal control: ${error}`); return undefined; }
    // ```
    let output: Output = match Command::new("rustup")
        .args(["which", "--toolchain", "stable", "cargo"])
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            eprintln!(
                "skipping the nightly-Cargo refusal control: rustup could not be started: {error}"
            );
            return None;
        }
    };
    if !output.status.success() {
        // What:     `!output.status.success()` tests the nonzero exit status, and `trim()` removes surrounding whitespace from the reason.
        // Why:      A runner with only the pinned nightly has no stable toolchain, so the control prints that and skips.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (output.status !== 0) { console.error(`skipping the nightly-Cargo refusal control: ${output.stderr.trim()}`); return undefined; }
        // ```
        eprintln!(
            "skipping the nightly-Cargo refusal control: stable Cargo is not installed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
        return None;
    }
    // What:     `match String::from_utf8(output.stdout)` decodes the path bytes and returns the `Err(error)` arm when they are not UTF-8.
    // Why:      A stable path Cargo cannot name as text is not a path this control can link.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextDecoder().decode(output.stdout);
    // ```
    let text: String = match String::from_utf8(output.stdout) {
        Ok(text) => text,
        Err(error) => {
            eprintln!(
                "skipping the nightly-Cargo refusal control: the stable Cargo path is not UTF-8: {error}"
            );
            return None;
        }
    };
    // What:     `&str` is a borrowed string slice (sibling: the owned `String`); `.trim()` strips whitespace at both ends.
    // Why:      `rustup which` prints the path on one line with a newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed: string = text.trim();
    // ```
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        eprintln!("skipping the nightly-Cargo refusal control: rustup named no stable Cargo path");
        return None;
    }
    // What:     `Some(PathBuf::from(trimmed))` wraps the owned path as the present variant of `Option` (siblings: `Result`, which carries an error; `None`, no value).
    // Why:      The caller runs the control only when a real stable Cargo was found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return PathBuf::from(trimmed);
    // ```
    return Some(PathBuf::from(trimmed));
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
    // What:     `match stable_cargo_if_available()` binds the found path or returns early on the absent `None` arm.
    // Why:      The control skips with its printed reason when no stable toolchain is installed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stableCargo = stableCargoIfAvailable();
    // if (stableCargo === undefined) return;
    // ```
    let stable_cargo: PathBuf = match stable_cargo_if_available() {
        Some(path) => path,
        None => return,
    };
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
