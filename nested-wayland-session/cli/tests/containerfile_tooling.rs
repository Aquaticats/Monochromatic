//! The build image installs the cargo-nextest version that chromapm.lock.json pins.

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
/// The floating address the recipe used before the version came from the lock.
/// Why:
/// Keeping it in a named constant lets the assertion below say what must be gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const floatingAddress = 'get.nexte.st/latest';
/// ```
const FLOATING_NEXTEST_ADDRESS: &str = "get.nexte.st/latest";

/// What:
/// The part of each architecture's download address that carries the locked version.
/// Why:
/// Both the x86-64 and aarch64 arms must read the version handed in as a build argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const versionedAddressPrefix = 'https://get.nexte.st/${NEXTEST_VERSION}/';
/// ```
const VERSIONED_NEXTEST_ADDRESS_PREFIX: &str = "https://get.nexte.st/${NEXTEST_VERSION}/";

/// What:
/// `#[test]` marks this function as a test nextest runs;
/// `()` is the unit type,
/// the Rust spelling of a function that returns nothing.
/// Why:
/// A floating test runner would drift with the calendar instead of with the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('installs the pinned nextest version', () => { ... });
/// ```
#[test]
fn containerfile_installs_the_locked_nextest_version() {
    // What: `!contains` is the boolean negation of the substring search, and `assert!`
    // panics with the message when the condition is false.
    // Why: A returning `latest` address would make two image builds differ with no lock change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(!containerfile.includes(floatingAddress), 'must not download latest');
    // ```
    assert!(
        !CONTAINERFILE.contains(FLOATING_NEXTEST_ADDRESS),
        "the Containerfile still downloads cargo-nextest from {FLOATING_NEXTEST_ADDRESS}"
    );
    // What: `contains` searches the pasted recipe text for a literal substring.
    // Why: The caller must be able to hand the lock's version in as a build argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(containerfile.includes('ARG NEXTEST_VERSION'));
    // ```
    assert!(
        CONTAINERFILE.contains("ARG NEXTEST_VERSION"),
        "the Containerfile declares no NEXTEST_VERSION build argument"
    );
    // What: The same substring search checks each architecture's download address.
    // Why: An unpinned architecture arm would still float while the other is locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const platform of ['linux', 'linux-arm']) {
    //   assert(containerfile.includes(versionedAddressPrefix + platform));
    // }
    // ```
    for platform in ["linux", "linux-arm"] {
        // What: `format!` builds the expected address from the prefix and the platform name.
        // Why: Each architecture gets its own address that contains the locked version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const address = versionedAddressPrefix + platform;
        // ```
        let address = format!("{VERSIONED_NEXTEST_ADDRESS_PREFIX}{platform}");
        // What: The assertion reports the missing address so a reader knows which arm floated.
        // Why: The recipe must name the versioned address for both architectures.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assert(containerfile.includes(address), address);
        // ```
        assert!(
            CONTAINERFILE.contains(&address),
            "the Containerfile has no versioned nextest address {address}"
        );
    }
}

/// What:
/// The packages the real-Orca screen reader test needs installed in the image.
/// Why:
/// The `test` task runs inside this image and fails clearly when one is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const orcaTestPackages = ['orca', 'zenity', 'bubblewrap', 'procps-ng', 'glib2', 'chromium', 'firefox', 'electron44'];
/// ```
const ORCA_TEST_PACKAGES: [&str; 8] = [
    "orca",
    "zenity",
    "bubblewrap",
    "procps-ng",
    "glib2",
    "chromium",
    "firefox",
    "electron44",
];

/// The screen reader test's packages are installed in the image's pacman list.
#[test]
fn containerfile_installs_the_screen_reader_test_packages() {
    for package in ORCA_TEST_PACKAGES {
        // What: `format!("\n      {package} \\")` matches one pacman list entry line.
        // Why:  Checking the install line avoids matching a package name in a comment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = `\n      ${package} \\`;
        // ```
        let entry = format!("\n      {package} \\");
        assert!(
            CONTAINERFILE.contains(&entry),
            "the Containerfile does not install {package}"
        );
    }
}

/// What:
/// `include_str!` pastes the package's Pants task file into the program as text while it compiles,
/// and `../BUILD` is that file one folder above `tests/`.
/// Why:
/// The image build and every container test task are declared there,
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

/// The image build and container tasks use the shared image builder with the existing build bound.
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
}
