//! Tests of this package's task definitions in `BUILD`:
//! the package environment and the mcp and screenshot target arguments.
//! Why:
//! the package's environment and task arguments live in `BUILD`,
//! and dropping either breaks a sanctioned task path.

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
/// `target_block` returns one `adhoc_tool` target block of `BUILD` by its name.
/// Why:
/// the mcp and screenshot target bodies can be checked without reading the rest of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetBlock(source: string, name: string): string { /* slice the named adhoc_tool block */ }
/// ```
fn target_block(source: &str, name: &str) -> String {
    let marker: String = format!("    name=\"{name}\",\n");
    let name_at: usize = source
        .find(&marker)
        .expect("the target block should exist in BUILD");
    let open: usize = source[..name_at]
        .rfind("adhoc_tool(")
        .expect("the target block should open with adhoc_tool(");
    let close_after: usize = source[name_at..]
        .find("\n)")
        .expect("the target block should close on its own line");
    return source[open..name_at + close_after + 2].to_string();
}

/// What:
/// The package `BUILD` build target enables Slint's internal types.
/// Why:
/// `ui/theme.slint` reads `SlintInternal.accent-color`,
/// so a host build without this
/// entry fails to compile the UI.
#[test]
fn the_build_target_enables_slint_internal_types() {
    let source: String = package_file("BUILD");
    let build_block: String = target_block(&source, "build");
    assert!(
        build_block.contains("SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types"),
        "the build target enables Slint's internal types"
    );
}

/// What:
/// The mcp target builds its container fallback with `cargo-zigbuild` for glibc 2.39 and runs the binary at that path.
/// Why:
/// Building in the CachyOS container with plain `cargo build` gives a binary that dies with `GLIBC_2.44` on an older host,
/// though the target runs the built binary on the host (issue 2963).
#[test]
fn the_mcp_target_builds_its_container_fallback_for_glibc_2_39() {
    let source: String = package_file("BUILD");
    let mcp_block: String = target_block(&source, "mcp");
    assert!(
        mcp_block.contains("zigbuild"),
        "BUILD mcp target should build with cargo-zigbuild in the container"
    );
    assert!(
        mcp_block.contains("x86_64-unknown-linux-gnu.2.39"),
        "BUILD mcp target should target glibc 2.39"
    );
    assert!(
        mcp_block.contains("slint/mcp"),
        "BUILD mcp target should keep the slint/mcp feature"
    );
    assert!(
        mcp_block.contains("target/x86_64-unknown-linux-gnu/debug/music-player"),
        "BUILD mcp target should run the binary zigbuild writes"
    );
}

/// What:
/// The screenshot target hands a custom size to `slint-viewer --size` instead of rewriting window markup.
/// Why:
/// the old body replaced `preferred-width` and `preferred-height` in `ui/app.slint`,
/// which has neither (issue 5196).
#[test]
fn the_screenshot_target_sizes_the_viewer_without_rewriting_markup() {
    let source: String = package_file("BUILD");
    let screenshot_block: String = target_block(&source, "screenshot");
    assert!(
        screenshot_block.contains("'--size'"),
        "BUILD screenshot target should pass slint-viewer --size"
    );
    assert!(
        screenshot_block.contains("ui/app.slint"),
        "BUILD screenshot target should render ui/app.slint"
    );
    assert!(
        !screenshot_block.contains("preferred-width") && !screenshot_block.contains("preferred-height"),
        "BUILD screenshot target should not depend on markup anchor lines"
    );
    assert!(
        !screenshot_block.contains("readFileSync") && !screenshot_block.contains("writeFileSync"),
        "BUILD screenshot target should not rewrite a derived markup file"
    );
}
