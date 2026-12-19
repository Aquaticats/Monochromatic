//! What:
//!     Controls for the built binary's path and starting a missing binary.
//! Why:
//!     Debug and release builds sit in separate profile folders under the crate target,
//!     and each entry's script stem names its own binary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as runCall from './run_call.ts';
//! ```

/// What:
///     Every item in `run_call.rs`.
/// Why:
///     The controls call the binary path helper and the start helper directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runCall from './run_call.ts';
/// ```
use super::*;
/// What:
///     `TempDir` supplies a missing binary path inside a disposable folder.
/// Why:
///     A missing path reads the same in any folder and leaves nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     Builds a minimal crate target record for binary path checks.
/// Why:
///     The binary path comes from the target directory,
///     profile and script package name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function target(): CrateTarget { return { targetDirectory: '/target', ... }; }
/// ```
fn target() -> CrateTarget {
    // `PathBuf::from` wraps the fixed path text in an owned path.
    let root: PathBuf = PathBuf::from("/target-root");
    return CrateTarget {
        manifest_path: PathBuf::from("/crate/Cargo.toml"),
        package_name: String::from("crate"),
        library_name: String::from("crate"),
        crate_directory: PathBuf::from("/crate"),
        workspace_lock_path: PathBuf::from("/crate/Cargo.lock"),
        target_directory: root,
        build_directory: None,
    };
}

/// What:
///     Checks that debug and release binaries sit under their profile folders.
/// Why:
///     `--release` must run the release binary rather than the debug one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(binaryPathFor(t, p, false)).toBe('/target-root/debug/rust_cli_fy_call_<hash>');
/// expect(binaryPathFor(t, p, true)).toBe('/target-root/release/rust_cli_fy_call_<hash>');
/// ```
#[test]
fn the_binary_path_follows_the_chosen_profile() {
    let crate_target = target();
    let paths = entry_paths(&crate_target);
    let binary_name: String = format!(
        "{}{}",
        paths.script_package_name,
        std::env::consts::EXE_SUFFIX
    );
    assert_eq!(
        binary_path_for(&crate_target, &paths, false),
        PathBuf::from("/target-root/debug").join(&binary_name)
    );
    assert_eq!(
        binary_path_for(&crate_target, &paths, true),
        PathBuf::from("/target-root/release").join(binary_name)
    );
}

/// What:
///     Builds a parsed command line for direct input-selection checks.
/// Why:
///     Clap prevents missing or combined inputs from normal parsing,
///     so the selection helper's refusal branches need a constructed value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cli(functionPath: string | null, expression: string | null): Cli { ... }
/// ```
fn cli(
    function_path: Option<&str>,
    expression: Option<&str>,
) -> Cli {
    return Cli {
        crate_argument: PathBuf::from("crate"),
        function: function_path.map(String::from),
        words: Vec::new(),
        expression: expression.map(String::from),
        release: false,
    };
}

/// What:
///     Checks that each input form becomes its generated input and invalid paths are refused.
/// Why:
///     The word form validates function paths and the expression form validates expression source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(callInputFromCli(cli('module::f', null))).toMatchObject({ kind: 'words' });
/// expect(callInputFromCli(cli(null, 'value()'))).toMatchObject({ kind: 'expression' });
/// expect(() => callInputFromCli(cli('bad;path', null))).toThrow();
/// expect(() => callInputFromCli(cli(null, '// only'))).toThrow();
/// ```
#[test]
fn call_input_chooses_and_validates_the_word_or_expression_form() {
    let words_cli = cli(Some("module::function"), None);
    let words = call_input_from_cli(&words_cli).expect("a function path is a valid word call");
    assert!(matches!(words, GeneratedInput::Words { .. }));
    let expression_cli = cli(None, Some("value()"));
    let expression =
        call_input_from_cli(&expression_cli).expect("an expression is a valid expression call");
    assert!(matches!(expression, GeneratedInput::Expression("value()")));
    let bad_path_cli = cli(Some("bad;path"), None);
    assert!(call_input_from_cli(&bad_path_cli).is_err());
    let comment_cli = cli(None, Some("// only a comment"));
    assert!(call_input_from_cli(&comment_cli).is_err());
}

/// What:
///     Checks that missing and combined inputs are refused with plain messages.
/// Why:
///     A programmatic caller must not silently evaluate the wrong input or nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => callInputFromCli(cli(null, null))).toThrow('pass FUNCTION or --expr');
/// expect(() => callInputFromCli(cli('f', 'value()'))).toThrow('not both');
/// ```
#[test]
fn call_input_refuses_missing_or_combined_inputs() {
    let missing_cli = cli(None, None);
    let missing = call_input_from_cli(&missing_cli)
        .err()
        .expect("neither input form is refused");
    assert!(missing.to_string().contains("pass FUNCTION or --expr"));
    let combined_cli = cli(Some("function"), Some("value()"));
    let combined = call_input_from_cli(&combined_cli)
        .err()
        .expect("both input forms are refused");
    assert!(combined.to_string().contains("not both"));
}

/// What:
///     Checks that a lock explanation keeps a compiler error when both appear.
/// Why:
///     A classified build failure must still show the compiler's own error whenever it is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = buildFailure(target, status, cargoLockLine + rustcErrorLine, false);
/// expect(message).toContain('does not match its Cargo.toml');
/// expect(message).toContain('mismatched types');
/// ```
#[cfg(unix)]
#[test]
fn build_failure_message_keeps_a_compiler_error_beside_a_lock_explanation() {
    // The stderr text is a stand-in shaped like Cargo's lock error line followed by a rustc error;
    // the real caller-text path is exercised in tests/expression_calls.rs.
    let stderr: &str = "error: the lock file /crate/Cargo.lock needs to be updated but --locked was passed to prevent this\n\nerror[E0308]: mismatched types\n --> rust_cli_fy_call.rs:1:1\n";
    let status = std::process::Command::new("sh")
        .args(["-c", "exit 1"])
        .status()
        .expect("start the exit-status fixture");
    let message: String = build_failure_message(&target(), status, stderr, false).to_string();
    assert!(
        message.contains("does not match its Cargo.toml"),
        "the lock explanation is present: {message}"
    );
    assert!(
        message.contains("error[E0308]: mismatched types"),
        "the compiler's own error stays beside it: {message}"
    );
}

/// What:
///     Checks that starting a missing binary returns a message naming the path.
/// Why:
///     A failed start must report the path instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => runGeneratedBinary('/missing/bin', [], guard)).toThrow('cannot run');
/// ```
#[test]
fn starting_a_missing_binary_reports_its_path() {
    let target_directory: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target_directory).expect("create the package target folder");
    let folder: TempDir = Builder::new()
        .prefix("rust-cli-fy-missing-binary-")
        .tempdir_in(&target_directory)
        .expect("make the fixture folder");
    let missing: PathBuf = folder.path().join("missing-binary");
    let guard_path: PathBuf = folder.path().join("guard");
    let guard = std::fs::File::create(&guard_path).expect("create the guard file");
    let error = run_generated_binary(&missing, &[], guard).expect_err("the binary does not exist");
    assert!(
        error
            .to_string()
            .contains("cannot run the generated call binary")
    );
    assert!(error.to_string().contains("missing-binary"));
}
