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
    let text: String =
        std::fs::read_to_string(&path).expect("a package configuration file should be readable");
    return text;
}

/// What:
/// `decode_base64` decodes standard padded base64 text,
/// answering no bytes when the text holds another character.
/// Why:
/// a converted `run_shell_command` target carries its forwarded argument list in base64,
/// and the target's assertions read the script text inside that list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeBase64(text: string): Uint8Array | undefined { return Buffer.from(text, 'base64'); }
/// ```
fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits: u32 = 0;
    for byte in text.bytes() {
        let value: u32 = match byte {
            b'A'..=b'Z' => u32::from(byte - b'A'),
            b'a'..=b'z' => u32::from(byte - b'a') + 26,
            b'0'..=b'9' => u32::from(byte - b'0') + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => return None,
        };
        buffer = (buffer << 6) | value;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(((buffer >> bits) & 0xFF) as u8);
        }
    }
    return Some(bytes);
}

/// What:
/// `decoded_command_payloads` decodes the forwarded arguments a `run_shell_command` target's command carries.
/// Why:
/// the script a converted target runs is held base64-encoded in the command line,
/// and the checks below read its words from the decoded argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodedCommandPayloads(block: string): string { /* decode the base64 payloads after the helper script */ }
/// ```
fn decoded_command_payloads(block: &str) -> String {
    let Some(command_line): Option<&str> = block
        .lines()
        .find(|line: &&str| return line.trim().starts_with("command="))
    else {
        return String::new();
    };
    let Some((_, after_script)): Option<(&str, &str)> = command_line
        .trim()
        .split_once("run-task-with-forwarded-arguments.ts ")
    else {
        return String::new();
    };
    let mut payloads: String = String::new();
    for token in after_script.split_whitespace() {
        let trimmed: &str =
            token.trim_matches(|character: char| matches!(character, '"' | ',' | '\\'));
        if let Some(bytes) = decode_base64(trimmed)
            && let Ok(text) = String::from_utf8(bytes)
        {
            payloads.push_str(&text);
            payloads.push('\n');
        }
    }
    return payloads;
}

/// What:
/// `target_block` returns one `adhoc_tool` or `run_shell_command` target block of `BUILD` by its name.
/// Why:
/// the mcp and screenshot target bodies can be checked without reading the rest of the file,
/// including the script a converted target carries in its forwarded arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetBlock(source: string, name: string): string { /* slice the named target block */ }
/// ```
fn target_block(
    source: &str,
    name: &str,
) -> String {
    let marker: String = format!("    name=\"{name}\",\n");
    let name_at: usize = source
        .find(&marker)
        .expect("the target block should exist in BUILD");
    let open: usize = source[..name_at]
        .rfind("adhoc_tool(")
        .max(source[..name_at].rfind("run_shell_command("))
        .expect("the target block should open with adhoc_tool( or run_shell_command(");
    let close_after: usize = source[name_at..]
        .find("\n)")
        .expect("the target block should close on its own line");
    let block: &str = &source[open..name_at + close_after + 2];
    return format!("{block}{}", decoded_command_payloads(block));
}

/// What:
/// The package `BUILD` build target enables Slint's internal types.
/// Why:
/// `ui/theme.slint` reads `SlintInternal.accent-color`,
/// so a host build without this entry fails to compile the UI.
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
        !screenshot_block.contains("preferred-width")
            && !screenshot_block.contains("preferred-height"),
        "BUILD screenshot target should not depend on markup anchor lines"
    );
    assert!(
        !screenshot_block.contains("readFileSync") && !screenshot_block.contains("writeFileSync"),
        "BUILD screenshot target should not rewrite a derived markup file"
    );
}

/// What:
/// The file name of the shared image builder every package uses to build a container image.
/// Why:
/// That builder mounts the `pacman` wrapper that tries another mirror,
/// so one mirror that lacks a file cannot turn the image build or its tests red.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_IMAGE_BUILDER = 'container-image-build-if-inputs-changed.ts';
/// ```
const SHARED_IMAGE_BUILDER: &str = "container-image-build-if-inputs-changed.ts";

/// What:
/// The exact call a task script uses when it runs `podman build` itself.
/// Why:
/// A task that keeps this call passes the mirror-retrying `pacman` wrapper by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIRECT_PODMAN_BUILD = "execFileSync('podman', ['build'";
/// ```
const DIRECT_PODMAN_BUILD: &str = "execFileSync('podman', ['build'";

/// What:
/// The option prefix the shared image builder receives for one bounding flag.
/// Why:
/// Without it the shared builder applies its own default memory and CPU bound,
/// and this image's build must keep the 4 GiB and 4 CPU bound it had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IMAGE_BUILD_BOUNDING_FLAG = '--bounding-flag=';
/// ```
const IMAGE_BUILD_BOUNDING_FLAG: &str = "--bounding-flag=";

/// What:
/// The exact memory and CPU bound expression the Windows GNU image build has.
/// Why:
/// Checking that expression keeps the build at 4 GiB of memory and 4 CPUs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_IMAGE_BUILD_BOUND = "imageBuildLimitArguments({ memory: '4g', cpus: 4 })";
/// ```
const WINDOWS_IMAGE_BUILD_BOUND: &str = "imageBuildLimitArguments({ memory: '4g', cpus: 4 })";

/// What:
/// The exact memory and CPU bound expression the icon and signing image builds have.
/// Why:
/// Checking that expression keeps both builds at 2 GiB of memory and 2 CPUs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOL_IMAGE_BUILD_BOUND = "imageBuildLimitArguments(toolBound)";
/// ```
const TOOL_IMAGE_BUILD_BOUND: &str = "imageBuildLimitArguments(toolBound)";

/// What:
/// The temporary directory setting the shared image builder helper gives its build process.
/// Why:
/// Buildah's build-context overlay needs a tmpfs upper and work directory when the host root is overlayfs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TMPFS_BUILD_TEMPORARY_DIRECTORY = "TMPDIR: '/dev/shm'";
/// ```
const TMPFS_BUILD_TEMPORARY_DIRECTORY: &str = "TMPDIR: '/dev/shm'";

/// What:
/// The CachyOS image build targets go through the shared image builder with their existing bounds.
/// Why:
/// The old tasks called `podman build` themselves,
/// so a CachyOS mirror that lacked a package file or signature stopped them.
#[test]
fn every_cachyos_image_uses_the_shared_image_builder() {
    let source: String = package_file("BUILD");
    let image_builds: [(&str, &str); 3] = [
        ("image.windows-gnu", WINDOWS_IMAGE_BUILD_BOUND),
        ("gen.icons", TOOL_IMAGE_BUILD_BOUND),
        ("sign.windows", TOOL_IMAGE_BUILD_BOUND),
    ];
    for (target_name, expected_bound) in image_builds {
        let target: String = target_block(&source, target_name);
        assert!(
            !target.contains(DIRECT_PODMAN_BUILD),
            "BUILD {target_name} still runs podman build directly instead of the shared image builder"
        );
        assert!(
            target.contains(SHARED_IMAGE_BUILDER),
            "BUILD {target_name} names no shared image builder"
        );
        assert!(
            target.contains(IMAGE_BUILD_BOUNDING_FLAG),
            "BUILD {target_name} gives the shared image builder no bounding flag"
        );
        assert!(
            target.contains(expected_bound),
            "BUILD {target_name} must keep its image build bound {expected_bound}"
        );
        assert!(
            target.contains(TMPFS_BUILD_TEMPORARY_DIRECTORY),
            "BUILD {target_name} gives the shared image builder no tmpfs build temporary directory"
        );
    }
}
