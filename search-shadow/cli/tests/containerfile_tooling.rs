//! The image build and container test task use the shared image builder.

use monochromatic_empty_home as _;

/// What:
/// `include_str!` pastes the named file into the program as text while it compiles,
/// and `../Containerfile` is the package's build recipe one folder above `tests/`.
/// Why:
/// The recipe is build configuration rather than a runtime input,
/// so the test reads the exact bytes the package build uses without depending on the working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const containerfile: string = readFileSync(new URL('../Containerfile', import.meta.url), 'utf8');
/// ```
const CONTAINERFILE: &str = include_str!("../Containerfile");

/// What:
/// `include_str!` pastes the package's Pants task file into the program as text while it compiles,
/// and `../BUILD` is that file one folder above `tests/`.
/// Why:
/// The image build and container test task are declared there,
/// so the test reads the exact file Pants runs without depending on the working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const build: string = readFileSync(new URL('../BUILD', import.meta.url), 'utf8');
/// ```
const BUILD: &str = include_str!("../BUILD");

/// What:
/// The file name of the shared image builder every package uses to build a container image.
/// Why:
/// That builder mounts the `pacman` wrapper that tries another mirror,
/// so one mirror that lacks a file cannot turn the image build red.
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
/// and this image's build must keep the 2 GiB and 2 CPU bound it had.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IMAGE_BUILD_BOUNDING_FLAG = '--bounding-flag=';
/// ```
const IMAGE_BUILD_BOUNDING_FLAG: &str = "--bounding-flag=";

/// What:
/// The option that makes the shared builder digest a local base image.
/// Why:
/// The base image is named only as the CACHYOS_IMAGE build argument,
/// because a base image pulled during the first build changes its identity label and makes the second unchanged build run again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASE_IMAGE_OPTION = '--base-image';
/// ```
const BASE_IMAGE_OPTION: &str = "--base-image";

/// What:
/// The build argument that carries the digest of the release binary copied into the image.
/// Why:
/// The image copies the built binary from the context,
/// so the shared builder must rebuild whenever that binary changes although it does not digest the context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BINARY_HASH_BUILD_ARGUMENT = 'SEARCH_SHADOW_BINARY_SHA256=';
/// ```
const BINARY_HASH_BUILD_ARGUMENT: &str = "SEARCH_SHADOW_BINARY_SHA256=";

/// What:
/// The absolute path of the real `pacman` program.
/// Why:
/// A recipe that names that path runs the real program directly and passes the mirror-retrying wrapper mounted ahead of it on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_PATH_PACMAN = '/usr/bin/pacman';
/// ```
const FULL_PATH_PACMAN: &str = "/usr/bin/pacman";

/// The image build and container test task use the shared image builder with the existing build bound.
#[test]
fn image_build_uses_the_shared_image_builder() {
    // What: Whether any task still starts `podman build` directly.
    // Why: A direct build skips the `pacman` wrapper, so a mirror missing a file stops the build.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!BUILD.includes(DIRECT_PODMAN_BUILD), 'a task still runs podman build directly');
    // ```
    assert!(
        !BUILD.contains(DIRECT_PODMAN_BUILD),
        "a task in BUILD still runs podman build directly instead of the shared image builder"
    );
    // What: Whether BUILD names the shared image builder at all.
    // Why: Without it the image is built directly and a bad mirror turns the container tests red.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(BUILD.includes(SHARED_IMAGE_BUILDER), 'BUILD names no shared image builder');
    // ```
    assert!(
        BUILD.contains(SHARED_IMAGE_BUILDER),
        "BUILD names no shared image builder"
    );
    // What: Whether the shared builder call carries the memory and CPU bounding option.
    // Why: The image build must keep the 2 GiB and 2 CPU bound it had instead of the shared default.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(BUILD.includes(IMAGE_BUILD_BOUNDING_FLAG), 'the shared image build has no bound');
    // ```
    assert!(
        BUILD.contains(IMAGE_BUILD_BOUNDING_FLAG),
        "the shared image builder gets no bounding flag, so the build takes its default bound"
    );
    // What: Whether a task passes the base image as a local image to digest.
    // Why: The base image's identity changes after the first build pulls it, so passing it makes the second unchanged build build again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!BUILD.includes(BASE_IMAGE_OPTION), 'the base image is digested as a local image');
    // ```
    assert!(
        !BUILD.contains(BASE_IMAGE_OPTION),
        "BUILD passes the base image as --base-image, so the second unchanged build builds again"
    );
    // What: Whether BUILD passes the release binary digest as a build argument.
    // Why: The image copies the binary from the build context, which the shared builder does not digest, so without this a new binary would reuse the old image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(BUILD.includes(BINARY_HASH_BUILD_ARGUMENT), 'the binary digest does not enter the image inputs');
    // ```
    assert!(
        BUILD.contains(BINARY_HASH_BUILD_ARGUMENT),
        "BUILD passes no release binary digest to the shared image builder"
    );
    // What: Whether the recipe declares the build argument that carries the binary digest.
    // Why: A build argument the recipe never declares may be rejected or reported as unused by the image build.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(CONTAINERFILE.includes('ARG SEARCH_SHADOW_BINARY_SHA256'), 'the recipe declares no binary digest argument');
    // ```
    assert!(
        CONTAINERFILE.contains("ARG SEARCH_SHADOW_BINARY_SHA256"),
        "the Containerfile declares no SEARCH_SHADOW_BINARY_SHA256 build argument"
    );
    // What: Whether the recipe calls pacman by its full path.
    // Why: The mirror-retrying wrapper stands ahead of `/usr/bin/pacman` on PATH, so a full path passes the wrapper by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!CONTAINERFILE.includes(FULL_PATH_PACMAN), 'the recipe calls pacman by full path');
    // ```
    assert!(
        !CONTAINERFILE.contains(FULL_PATH_PACMAN),
        "the Containerfile calls {FULL_PATH_PACMAN}, which passes the mounted mirror-retrying pacman wrapper by"
    );
}
