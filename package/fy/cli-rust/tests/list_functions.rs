//! What:
//!     Real-command controls for `rust-cli-fy --list`.
//! Why:
//!     Rustdoc JSON output and reachable paths only show at the binary boundary with real crates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // list-functions.test.ts: spawn the built rust-cli-fy --list against fixture crates
//! ```

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     Every control needs a disposable crate and a real process invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `Path` and `PathBuf` name the fixture manifest passed to the tool.
/// Why:
///     The fixture folder owns the crate and its manifest path is converted to text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Output` holds a process's streams and status.
/// Why:
///     Every control asserts on stdout,
///     stderr and the exact exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { status: number | null; stdout: string; stderr: string }
/// ```
use std::process::Output;
/// What:
///     The shared fixture builder and process helper.
/// Why:
///     The controls use one fixture shape and one process helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FAILURE_STATUS, SUCCESS_STATUS, makeStandaloneCrate, runTool } from './support/mod.ts';
/// ```
use support::{
    FAILURE_STATUS,
    SUCCESS_STATUS,
    make_standalone_crate,
    run_tool,
};

/// What:
///     Converts a UTF-8 fixture manifest path to text for the tool argument.
/// Why:
///     Test fixture paths live under Cargo's UTF-8 target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: string): string { return path; }
/// ```
fn path_text(path: &Path) -> &str {
    // `to_str` succeeds for UTF-8 paths, which all Cargo target fixture paths are.
    return path.to_str().expect("the fixture path is UTF-8");
}

/// What:
///     Checks that `--list` prints public free functions,
///     includes re-exports and globs,
///     and excludes private,
///     associated and underscore items.
/// Why:
///     The list must show exactly the function paths a generated call can name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, '--list']).stdout).toBe(EXPECTED_LINES);
/// ```
#[test]
fn lists_public_functions_with_reexports_and_excludes_non_free_functions() {
    let source: &str = r#"pub fn root_fn() -> u32 {
    return 1;
}

pub fn root_other() -> u32 {
    return 2;
}

pub mod public_module {
    pub fn nested() -> u32 {
        return 3;
    }

    pub mod deeper {
        pub fn deep_fn() -> u32 {
            return 4;
        }
    }
}

mod private_module {
    fn private_helper() -> u32 {
        return 0;
    }

    pub fn hidden_by_module() -> u32 {
        return 5;
    }

    pub fn reexported() -> u32 {
        return 6;
    }

    pub mod private_nested {
        pub fn inner_fn() -> u32 {
            return 7;
        }
    }
}

pub use private_module::reexported;
pub use private_module::hidden_by_module as renamed;
pub use public_module::nested as nested_alias;
pub use public_module::*;
pub use private_module::private_nested;
pub use private_module::*;
pub use std::mem::drop as drop_alias;
pub use public_module::nested as _;

mod mid {
    pub use crate::public_module::deeper::deep_fn as mid_deep;
}

pub use mid::mid_deep;

pub enum EnumWithMethods {
    One,
}

impl EnumWithMethods {
    pub fn associated() -> u32 {
        return 8;
    }

    pub fn method(&self) -> u32 {
        return 9;
    }
}

pub trait TraitWithMethod {
    fn trait_method(&self) -> u32;
}

pub struct Unit;

impl TraitWithMethod for Unit {
    fn trait_method(&self) -> u32 {
        return 10;
    }
}
"#;
    let folder = make_standalone_crate("list-reexports", "list-reexports", None, source);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "--list"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy --list failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let expected: String = String::from(concat!(
        "deeper::deep_fn\n",
        "drop_alias\n",
        "hidden_by_module\n",
        "mid_deep\n",
        "nested\n",
        "nested_alias\n",
        "private_nested::inner_fn\n",
        "public_module::deeper::deep_fn\n",
        "public_module::nested\n",
        "reexported\n",
        "renamed\n",
        "root_fn\n",
        "root_other\n",
    ));
    assert_eq!(
        String::from_utf8(output.stdout).expect("the list output is UTF-8"),
        expected
    );
}

/// What:
///     Checks that `--list` finds the rustdoc JSON when the library target name differs from the package name.
/// Why:
///     Rustdoc names its JSON file after the library target,
///     not the package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, '--list']).stdout).toBe('answer\n');
/// ```
#[test]
fn lists_a_crate_whose_library_name_differs_from_its_package_name() {
    let folder = make_standalone_crate(
        "list-renamed-library",
        "list-renamed-package",
        Some("custom_library"),
        "pub fn answer() -> u32 {\n    return 11;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "--list"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy --list failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "answer\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a crate with no public functions lists nothing and still succeeds.
/// Why:
///     An empty list is a valid answer with no lines and a successful exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runTool(folder, [manifest, '--list']);
/// expect(output.status).toBe(0);
/// expect(output.stdout).toBe('');
/// ```
#[test]
fn lists_nothing_for_an_empty_library() {
    let folder = make_standalone_crate("list-empty", "list-empty", None, "");
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "--list"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy --list failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a rustdoc build failure exits nonzero and prints no partial list.
/// Why:
///     Invalid crate source must report Cargo's compile error and leave stdout empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = runTool(folder, [manifest, '--list']);
/// expect(output.status).toBe(1);
/// expect(output.stdout).toBe('');
/// expect(output.stderr).toContain('cargo rustdoc failed');
/// ```
#[test]
fn a_rustdoc_build_failure_prints_no_partial_list() {
    let folder = make_standalone_crate(
        "list-broken-source",
        "list-broken-source",
        None,
        "pub fn broken( {\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "--list"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("cargo rustdoc failed"),
        "the failure names the rustdoc run: {stderr}"
    );
    assert!(
        stderr.contains("broken"),
        "the failure keeps the compiler diagnostic: {stderr}"
    );
}
