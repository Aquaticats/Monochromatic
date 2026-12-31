//! What:
//!     Real-command controls for `rust-cli-fy --list`.
//! Why:
//!     Rustdoc JSON output and reachable paths only show at the binary boundary with real crates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // list-functions.test.ts: spawn the built rust-cli-fy --list against fixture crates
//! ```

use monochromatic_empty_home as _;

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
///     `fs` writes and reads fixture manifests and sources.
/// Why:
///     Lock and build-target controls edit fixture files after the shared crate builder runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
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
///     `Command`,
///     `Output` and `Stdio` start and inspect fixture processes.
/// Why:
///     Closed-pipe,
///     rustdoc-wrapper and host-triple checks need direct process control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};
/// What:
///     The shared fixture builder,
///     tool runner,
///     binary path and lockfile generator.
/// Why:
///     The controls use the same disposable crates and process helper as the other suites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BIN, FAILURE_STATUS, SUCCESS_STATUS, fixtureFolder, generateLockfile, makeStandaloneCrate, runTool } from './support/mod.ts';
/// ```
use support::{
    BIN,
    FAILURE_STATUS,
    SUCCESS_STATUS,
    fixture_folder,
    generate_lockfile,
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
///     Asks `rustc -vV` for the host target triple used by a `build.target` fixture.
/// Why:
///     Cargo writes rustdoc JSON under the configured target triple folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostTargetTriple(): string {
///   const output = spawnSync('rustc', ['-vV'], { encoding: 'utf8' });
///   return output.stdout.split('\n').find(line => line.startsWith('host: ')).slice(6);
/// }
/// ```
fn host_target_triple() -> String {
    // `output` captures rustc's version text with the host triple line.
    let output: Output = Command::new("rustc")
        .arg("-vV")
        .output()
        .expect("start rustc -vV for the host triple");
    // A failed rustc run cannot give the target triple.
    assert!(
        output.status.success(),
        "rustc -vV failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // `from_utf8` reads the version text as UTF-8.
    let text: String = String::from_utf8(output.stdout).expect("rustc -vV output is UTF-8");
    // `lines` finds the line beginning with `host: `.
    for line in text.lines() {
        if let Some(host) = line.strip_prefix("host: ") {
            // `to_owned` allocates the triple text.
            return host.to_owned();
        }
    }
    panic!("rustc -vV printed no host line: {text}");
}

/// What:
///     Compiles a tiny rustdoc wrapper that runs the real rustdoc and bumps its JSON format_version.
/// Why:
///     A real `--list` run can then exercise the format-version mismatch at the binary boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compileRustdocWrapper(folder: string): string {
///   writeFileSync(join(folder, 'wrapper.rs'), WRAPPER_SOURCE);
///   const wrapper = join(folder, 'wrapper');
///   spawnSync('rustc', ['--edition', '2024', wrapperSource, '-o', wrapper]);
///   return wrapper;
/// }
/// ```
fn compile_rustdoc_wrapper(folder: &Path) -> PathBuf {
    // The wrapper source runs real rustdoc from PATH and edits the JSON file it wrote.
    let source: &str = r#"use std::env;
use std::fs;
use std::process::{Command, exit};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let status = Command::new("rustdoc")
        .args(&args)
        .status()
        .expect("run the real rustdoc");
    if !status.success() {
        exit(status.code().unwrap_or(1));
    }
    let mut out_dir: Option<String> = None;
    let mut crate_name: Option<String> = None;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--out-dir" || arg == "-o" {
            out_dir = iter.next().cloned();
        } else if let Some(value) = arg.strip_prefix("--out-dir=") {
            out_dir = Some(value.to_owned());
        } else if arg == "--crate-name" {
            crate_name = iter.next().cloned();
        } else if let Some(value) = arg.strip_prefix("--crate-name=") {
            crate_name = Some(value.to_owned());
        }
    }
    let out_dir = out_dir.expect("rustdoc ran with --out-dir");
    let crate_name = crate_name.expect("rustdoc ran with --crate-name");
    let path = format!("{out_dir}/{crate_name}.json");
    let text = fs::read_to_string(&path).expect("read the rustdoc JSON");
    let marker = "\"format_version\":";
    let (before, after) = text.split_once(marker).expect("format_version field is present");
    let spacing: String = after
        .chars()
        .take_while(|character| !character.is_ascii_digit())
        .collect();
    let digits_and_rest = &after[spacing.len()..];
    let digits: String = digits_and_rest
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect();
    let rest = &digits_and_rest[digits.len()..];
    // Two further on, since the reader can bridge the neighbor of the format it was built for.
    let changed: u32 = digits.parse::<u32>().expect("format version is a number") + 2;
    let updated = format!("{before}{marker}{spacing}{changed}{rest}");
    fs::write(&path, updated).expect("write the mismatched rustdoc JSON");
}
"#;
    // The wrapper source sits in the disposable fixture folder.
    let source_path: PathBuf = folder.join("rustdoc_wrapper.rs");
    fs::write(&source_path, source).expect("write the rustdoc wrapper source");
    // The compiled wrapper sits beside its source.
    let wrapper_path: PathBuf = folder.join("rustdoc_wrapper");
    // `output` captures rustc's diagnostics from compiling the wrapper.
    let output: Output = Command::new("rustc")
        .args(["--edition", "2024"])
        .arg(&source_path)
        .arg("-o")
        .arg(&wrapper_path)
        .output()
        .expect("start rustc to compile the rustdoc wrapper");
    assert!(
        output.status.success(),
        "compiling the rustdoc wrapper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    return wrapper_path;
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

pub unsafe fn unsafe_function() -> u32 {
    return 20;
}

pub fn r#match() -> u32 {
    return 21;
}

#[doc(hidden)]
pub fn hidden_function() -> u32 {
    return 22;
}

mod hidden_holder {
    #[doc(hidden)]
    pub fn exposed_secret() -> u32 {
        return 23;
    }
}

pub use hidden_holder::exposed_secret;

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
///     Checks that statics and an extern type beside the functions change nothing in the list.
/// Why:
///     Rustdoc changed how it writes exactly these two kinds,
///     and a nightly can write the new form before `rustdoc-types` reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, '--list']).stdout).toBe('answer\ninner::deep\n');
/// ```
#[test]
fn statics_and_extern_types_beside_the_functions_change_nothing() {
    let folder = make_standalone_crate(
        "list-statics",
        "list-statics",
        None,
        concat!(
            "#![feature(extern_types)]\n",
            "pub static LOCAL: u64 = 7;\n",
            "unsafe extern \"C\" {\n    pub static FOREIGN: u64;\n    pub type Opaque;\n}\n",
            "pub fn answer() -> u32 {\n    return 11;\n}\n",
            "pub mod inner {\n    pub static DEEP: u8 = 1;\n    pub fn deep() {}\n}\n",
        ),
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "--list"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy --list failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "answer\ninner::deep\n"
    );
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
        stderr.contains("unclosed delimiter"),
        "the failure keeps the compiler diagnostic: {stderr}"
    );
}

/// What:
///     Checks that `--list` excludes `#[doc(hidden)]` functions while a call still resolves one by name.
/// Why:
///     Rustdoc omits hidden items,
///     so the listing leaves them out and the caller can still call them directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, '--list']).stdout).toBe('visible_function\n');
/// expect(runTool(folder, [manifest, 'hidden_function']).stdout).toBe('hidden\n');
/// ```
#[test]
fn a_doc_hidden_function_is_not_listed_but_can_be_called_by_name() {
    let source: &str = "#[doc(hidden)]\npub fn hidden_function() -> &'static str {\n    return \"hidden\";\n}\n\npub fn visible_function() -> &'static str {\n    return \"visible\";\n}\n";
    let folder =
        make_standalone_crate("list-hidden-function", "list-hidden-function", None, source);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let list_output: Output = run_tool(folder.path(), &[path_text(&manifest), "--list"]);
    assert_eq!(
        list_output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy --list failed: {}",
        String::from_utf8_lossy(&list_output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&list_output.stdout),
        "visible_function\n"
    );
    assert_eq!(String::from_utf8_lossy(&list_output.stderr), "");
    let call_output: Output = run_tool(folder.path(), &[path_text(&manifest), "hidden_function"]);
    assert_eq!(
        call_output.status.code(),
        Some(SUCCESS_STATUS),
        "the direct hidden call failed: {}",
        String::from_utf8_lossy(&call_output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&call_output.stdout), "hidden\n");
    assert_eq!(String::from_utf8_lossy(&call_output.stderr), "");
}

/// What:
///     Checks that a module's glob of its parent lists the parent's callable function.
/// Why:
///     `child::parent_fn` is callable through `pub use super::*`
///     and must appear in the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(folder, [manifest, '--list']).stdout).toBe('child::parent_fn\nparent_fn\n');
/// ```
#[test]
fn lists_a_modules_glob_of_its_parent_functions() {
    let source: &str = "pub fn parent_fn() -> u32 {\n    return 1;\n}\n\npub mod child {\n    pub use super::*;\n}\n";
    let folder = make_standalone_crate("list-parent-glob", "list-parent-glob", None, source);
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "--list"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy --list failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "child::parent_fn\nparent_fn\n"
    );
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that re-exports from a dependency are named on stderr while local functions still list.
/// Why:
///     The listing cannot follow an external glob or external module,
///     so the caller must see which re-exports were skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stdout).toBe('yell\n');
/// expect(output.stderr).toContain('cannot follow glob re-export `dep_b::*`');
/// expect(output.stderr).toContain('cannot follow module re-export `inner_alias`');
/// ```
#[test]
fn unfollowed_external_reexports_are_named_on_stderr() {
    let root = fixture_folder("list-external-reexports");
    let dependency = root.path().join("dep-b");
    fs::create_dir_all(dependency.join("src")).expect("create the dependency source folder");
    fs::write(
        dependency.join("Cargo.toml"),
        "[package]\nname = \"dep-b\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .expect("write the dependency manifest");
    fs::write(
        dependency.join("src/lib.rs"),
        "pub fn shout() -> &'static str {\n    return \"HI\";\n}\n\npub mod inner {\n    pub fn whisper() -> &'static str {\n        return \"hi\";\n    }\n}\n",
    )
    .expect("write the dependency source");
    let facade = root.path().join("facade");
    fs::create_dir_all(facade.join("src")).expect("create the facade source folder");
    fs::write(
        facade.join("Cargo.toml"),
        "[package]\nname = \"facade-probe\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ndep-b = { path = \"../dep-b\" }\n",
    )
    .expect("write the facade manifest");
    fs::write(
        facade.join("src/lib.rs"),
        "pub fn yell() -> &'static str {\n    return \"YELL\";\n}\n\npub use dep_b::*;\npub use dep_b::inner as inner_alias;\n",
    )
    .expect("write the facade source");
    let manifest: PathBuf = facade.join("Cargo.toml");
    generate_lockfile(&manifest);
    let output: Output = run_tool(&facade, &[path_text(&manifest), "--list"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy --list failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "yell\n");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("cannot follow glob re-export `dep_b::*`"),
        "the warning names the external glob: {stderr}"
    );
    assert!(
        stderr.contains("cannot follow module re-export `inner_alias` (from `dep_b::inner`)"),
        "the warning names the external module alias: {stderr}"
    );
}

/// What:
///     Checks that a missing Cargo.lock gets the call path message and creates no entry folder.
/// Why:
///     `--list` must check the lock before touching the crate's target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('has no Cargo.lock');
/// expect(output.stderr).not.toContain('--locked');
/// expect(existsSync(join(folder, 'target/rust-cli-fy'))).toBe(false);
/// ```
#[test]
fn a_missing_lock_is_refused_with_the_call_path_message_and_no_entry_folder() {
    let folder = fixture_folder("list-missing-lock");
    fs::write(
        folder.path().join("Cargo.toml"),
        "[package]\nname = \"list-missing-lock\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .expect("write the fixture manifest");
    fs::create_dir_all(folder.path().join("src")).expect("create the fixture src folder");
    fs::write(
        folder.path().join("src/lib.rs"),
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    )
    .expect("write the fixture library source");
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "--list"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("has no Cargo.lock"),
        "the refusal names the missing lock: {stderr}"
    );
    assert!(
        stderr.contains("cargo generate-lockfile"),
        "the refusal gives the lock fix: {stderr}"
    );
    assert!(
        !stderr.contains("--locked"),
        "the refusal does not name the tool's internal flag: {stderr}"
    );
    assert!(
        !folder.path().join("target/rust-cli-fy").exists(),
        "no entry folder is created before the lock check"
    );
}

/// What:
///     Checks that a stale Cargo.lock gets the call path message without the internal flag.
/// Why:
///     `--list` passes `--locked` itself,
///     so Cargo's own refusal would point at a flag the user never typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('does not match its Cargo.toml');
/// expect(output.stderr).toContain('cargo update');
/// expect(output.stderr).not.toContain('--locked');
/// ```
#[test]
fn a_stale_lock_is_refused_with_the_call_path_message() {
    let folder = make_standalone_crate(
        "list-stale-lock",
        "list-stale-lock",
        None,
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let text: String = fs::read_to_string(&manifest).expect("read the fixture manifest");
    fs::write(
        &manifest,
        text.replacen("version = \"0.1.0\"", "version = \"0.2.0\"", 1),
    )
    .expect("make the manifest version differ from the lock");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "--list"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("does not match its Cargo.toml"),
        "the refusal names the stale lock: {stderr}"
    );
    assert!(
        stderr.contains("cargo generate-lockfile") && stderr.contains("cargo update"),
        "the refusal gives both lock fixes: {stderr}"
    );
    assert!(
        !stderr.contains("--locked"),
        "the refusal does not name the tool's internal flag: {stderr}"
    );
}

/// What:
///     Checks that a stale JSON is deleted before rustdoc runs when `[build] target` writes elsewhere.
/// Why:
///     A failed read must not return an older list from the unconfigured target path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runTool(folder, [manifest, '--list']);
/// appendBuildTarget(manifest, hostTargetTriple());
/// writeFileSync(lib, sourceWith('added'));
/// const output = runTool(folder, [manifest, '--list']);
/// expect(output.status).toBe(1);
/// expect(output.stderr).toContain('cannot open rustdoc JSON');
/// ```
#[test]
fn a_stale_json_is_removed_before_rustdoc_runs() {
    let folder = make_standalone_crate(
        "list-build-target",
        "list-build-target",
        None,
        "pub fn answer() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let first: Output = run_tool(folder.path(), &[path_text(&manifest), "--list"]);
    assert_eq!(first.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&first.stdout), "answer\n");
    let stale_json: PathBuf = folder
        .path()
        .join("target")
        .join("doc")
        .join("list_build_target.json");
    assert!(
        stale_json.exists(),
        "the first listing wrote the JSON file at the default doc path"
    );
    let triple: String = host_target_triple();
    let config_folder: PathBuf = folder.path().join(".cargo");
    fs::create_dir_all(&config_folder).expect("create the fixture .cargo folder");
    fs::write(
        config_folder.join("config.toml"),
        format!("[build]\ntarget = \"{triple}\"\n"),
    )
    .expect("write a build target into the crate's Cargo config");
    fs::write(
        folder.path().join("src/lib.rs"),
        "pub fn answer() -> u32 {\n    return 1;\n}\n\npub fn added() -> u32 {\n    return 2;\n}\n",
    )
    .expect("add a new function to the fixture source");
    let second: Output = run_tool(folder.path(), &[path_text(&manifest), "--list"]);
    assert_eq!(second.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&second.stdout), "");
    let stderr: String = String::from_utf8_lossy(&second.stderr).into_owned();
    assert!(
        stderr.contains("cannot open rustdoc JSON"),
        "the stale JSON was removed instead of being read: {stderr}"
    );
}

/// What:
///     Checks that a closed output pipe ends `--list` quietly with success.
/// Why:
///     Piping into `head` or `grep -m1` is a normal use and must not panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = spawn(BIN, [manifest, '--list'], { stdio: ['ignore', 'pipe', 'pipe'] });
/// child.stdout.destroy();
/// const result = waitFor(child);
/// expect(result.status).toBe(0);
/// expect(result.stderr).toBe('');
/// ```
#[test]
fn a_closed_pipe_ends_the_listing_quietly() {
    let folder = make_standalone_crate(
        "list-closed-pipe",
        "list-closed-pipe",
        None,
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    // `command` starts the built tool with piped standard output.
    let mut command = Command::new(BIN);
    command
        .current_dir(folder.path())
        .args([path_text(&manifest), "--list"])
        .env("CARGO_NET_OFFLINE", "true")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .expect("start the built rust-cli-fy program");
    // `take` and `drop` close the read end of the tool's output pipe immediately.
    let stdout = child.stdout.take().expect("the child has piped stdout");
    drop(stdout);
    // `wait_with_output` collects the status and remaining stderr.
    let output: Output = child
        .wait_with_output()
        .expect("wait for the closed-pipe listing");
    assert_eq!(output.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a format mismatch at the binary boundary prints both fixes and no list.
/// Why:
///     A wrapped rustdoc can emit a different format version and the command must refuse it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = spawnToolWithRustdoc(manifest, wrapper);
/// expect(output.status).toBe(1);
/// expect(output.stdout).toBe('');
/// expect(output.stderr).toContain('rust-catalog.toml');
/// expect(output.stderr).toContain('RUSTUP_TOOLCHAIN');
/// ```
#[test]
fn a_format_mismatch_at_the_binary_boundary_prints_both_fixes_and_no_list() {
    let folder = make_standalone_crate(
        "list-format-mismatch",
        "list-format-mismatch",
        None,
        "pub fn would_appear() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let wrapper_folder = fixture_folder("list-format-mismatch-wrapper");
    let wrapper: PathBuf = compile_rustdoc_wrapper(wrapper_folder.path());
    // `command` starts the built tool with the wrapper as Cargo's RUSTDOC.
    let mut command = Command::new(BIN);
    command
        .current_dir(folder.path())
        .args([path_text(&manifest), "--list"])
        .env("CARGO_NET_OFFLINE", "true")
        .env("RUSTDOC", &wrapper);
    let output: Output = command
        .output()
        .expect("start the built rust-cli-fy program with the rustdoc wrapper");
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("has format_version") && stderr.contains("FORMAT_VERSION"),
        "the refusal names both versions: {stderr}"
    );
    assert!(
        stderr.contains("floor in rust-catalog.toml")
            && stderr.contains("file-enforcer write")
            && stderr.contains("package/fy/cli-rust/Cargo.lock"),
        "the refusal names the catalog floor fix: {stderr}"
    );
    assert!(
        stderr.contains("RUSTUP_TOOLCHAIN=nightly-YYYY-MM-DD"),
        "the refusal says how to select another nightly: {stderr}"
    );
    assert!(
        !stderr.contains("would_appear"),
        "no partial list appears in the error: {stderr}"
    );
}
