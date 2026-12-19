//! Tests of this package's task definitions in `mise.toml`:
//! the package environment and the mcp and screenshot task arguments.
//! Why:
//! the package's environment and task arguments live in `mise.toml`,
//! and dropping either breaks a sanctioned task path.

/// What:
/// `use std::collections::BTreeMap;` brings the ordered map of environment names to values.
/// Why:
/// a `BTreeMap` sorts names so a mismatch prints in a stable order;
/// the sibling `HashMap` has no order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expected: Map<string, string> = new Map();
/// ```
use std::collections::BTreeMap;
/// What:
/// `use std::path::PathBuf;` brings the owned filesystem path type.
/// Why:
/// the test reads files beside `Cargo.toml`,
/// and `PathBuf` owns the joined path while `&Path` would only borrow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path: string = join(packageDirectory, name);
/// ```
use std::path::PathBuf;

/// What:
/// `package_file` reads one text file beside this package's `Cargo.toml`.
/// Why:
/// the tests read the package's own configuration file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageFile(name: string): string { return readFileSync(join(packageDirectory, name), 'utf8'); }
/// ```
fn package_file(name: &str) -> String {
    let path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name);
    let text: String = std::fs::read_to_string(&path)
        .expect("a package configuration file should be readable");
    return text;
}

/// What:
/// `mise_environment` reads the flat `[env]` table of `mise.toml` as name-value pairs.
/// Why:
/// the task tests read the package environment mise applies to every task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function miseEnvironment(): Map<string, string> { /* read [env] lines until the next table */ }
/// ```
fn mise_environment() -> BTreeMap<String, String> {
    let source: String = package_file("mise.toml");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let mut inside_env: bool = false;
    for line in source.lines() {
        let trimmed: &str = line.trim();
        if trimmed.starts_with('[') {
            if inside_env {
                break;
            }
            inside_env = trimmed == "[env]";
            continue;
        }
        if !inside_env || trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            continue;
        };
        let name: &str = key.trim();
        let text: &str = value.trim().trim_matches('"');
        environment.insert(name.to_string(), text.to_string());
    }
    return environment;
}

/// What:
/// `mise_task_block` returns the text of one `[tasks.<name>]` section of `mise.toml`.
/// Why:
/// the mcp and screenshot task bodies can be checked without reading the rest of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function miseTaskBlock(source: string, name: string): string { /* slice from its header to the next header */ }
/// ```
fn mise_task_block(source: &str, name: &str) -> String {
    let header: String = format!("[tasks.{name}]");
    let start: usize = source
        .find(&header)
        .expect("the task section should exist in mise.toml");
    let rest: &str = &source[start..];
    let end: usize = rest[1..]
        .find("\n[")
        .map_or(rest.len(), |offset| return offset + 1);
    return rest[..end].to_string();
}

/// What:
/// The package `mise.toml` `[env]` table enables Slint's internal types.
/// Why:
/// `ui/theme.slint` reads `SlintInternal.accent-color`,
/// so a host build without this
/// entry fails to compile the UI.
#[test]
fn the_mise_environment_enables_slint_internal_types() {
    let expected: BTreeMap<String, String> = mise_environment();
    assert!(
        !expected.is_empty(),
        "mise.toml [env] should declare at least one entry"
    );
    assert_eq!(
        expected
            .get("SLINT_ENABLE_EXPERIMENTAL_FEATURES")
            .map(String::as_str),
        Some("internal-types"),
        "the package enables Slint's internal types"
    );
}

/// What:
/// The mcp task builds its container fallback with `cargo-zigbuild` for glibc 2.39 and runs the binary at that path.
/// Why:
/// Building in the CachyOS container with plain `cargo build` gives a binary that dies with `GLIBC_2.44` on an older host,
/// though the task runs the built binary on the host (issue 2963).
#[test]
fn the_mcp_task_builds_its_container_fallback_for_glibc_2_39() {
    let mise_source: String = package_file("mise.toml");
    let mise_block: String = mise_task_block(&mise_source, "mcp");
    assert!(
        mise_block.contains("zigbuild"),
        "mise.toml mcp task should build with cargo-zigbuild in the container"
    );
    assert!(
        mise_block.contains("x86_64-unknown-linux-gnu.2.39"),
        "mise.toml mcp task should target glibc 2.39"
    );
    assert!(
        mise_block.contains("slint/mcp"),
        "mise.toml mcp task should keep the slint/mcp feature"
    );
    assert!(
        mise_block.contains("target/x86_64-unknown-linux-gnu/debug/music-player"),
        "mise.toml mcp task should run the binary zigbuild writes"
    );
}

/// What:
/// The screenshot task hands a custom size to `slint-viewer --size` instead of rewriting window markup.
/// Why:
/// the old body replaced `preferred-width` and `preferred-height` in `ui/app.slint`,
/// which has neither (issue 5196).
#[test]
fn the_screenshot_task_sizes_the_viewer_without_rewriting_markup() {
    let mise_source: String = package_file("mise.toml");
    let mise_block: String = mise_task_block(&mise_source, "screenshot");
    assert!(
        mise_block.contains("'--size'"),
        "mise.toml screenshot task should pass slint-viewer --size"
    );
    assert!(
        mise_block.contains("ui/app.slint"),
        "mise.toml screenshot task should render ui/app.slint"
    );
    assert!(
        !mise_block.contains("preferred-width") && !mise_block.contains("preferred-height"),
        "mise.toml screenshot task should not depend on markup anchor lines"
    );
    assert!(
        !mise_block.contains("readFileSync") && !mise_block.contains("writeFileSync"),
        "mise.toml screenshot task should not rewrite a derived markup file"
    );
}
