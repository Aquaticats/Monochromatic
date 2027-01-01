//! The container test script builds its image through the shared image builder.

use monochromatic_empty_home as _;

/// What:
/// The text of the script that builds the image of the container tests and runs them.
/// Why:
/// The script decides how the image is built,
/// so the test reads what the task runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = readFileSync('bin/test-container.ts', 'utf8');
/// ```
const TEST_CONTAINER_SCRIPT: &str = include_str!("../bin/test-container.ts");

/// What:
/// The shared builder is named,
/// and `podman build` is not called beside it.
/// Why:
/// The shared builder mounts the `pacman` wrapper that tries another mirror when one lacks a file.
/// A build of the script's own stops there.
#[test]
fn the_test_image_is_built_by_the_shared_image_builder() {
    assert!(
        TEST_CONTAINER_SCRIPT.contains("container-image-build-if-inputs-changed.ts"),
        "bin/test-container.ts names no shared image builder"
    );
    assert!(
        !TEST_CONTAINER_SCRIPT.contains("      'build',\n"),
        "bin/test-container.ts calls `podman build` itself"
    );
}
