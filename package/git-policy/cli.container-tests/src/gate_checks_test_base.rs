//! What:
//!  The gate and end-to-end base image entry points and the locked toolchain lookup.
//! Why:
//!  The gate base reads the browserslist lock and download program through build arguments
//!  and takes its Rust toolchain from the nearest repository lock,
//!  while the end-to-end base takes no build arguments.
//!  Captured from `package/git-policy/cli/bin/native-test-base.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { ensureEndToEndBase, ensureTestBase } from './native-test-base.ts';
//! // import { readLockedRustToolchain } from '@monochromatic-dev/test-harness-core-matrix/ts/locked-rust-toolchain.ts';
//! ```

/// Import the path type for the lock search.
use std::path::{
    Path,
    PathBuf,
};

/// Import the shared container limits type.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;

/// Import the existing lock text parser and its error type.
use crate::container_image_base_image::{
    LockedRustToolchainError,
    locked_rust_toolchain_from_text,
};
/// Import the build argument names and lock file name.
use crate::container_image_base_image_constants::{
    BROWSERSLIST_DATA_DOWNLOAD_ARGUMENT,
    BROWSERSLIST_DATA_LOCK_ARGUMENT,
    LOCK_FILE_NAME,
    RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME,
};
/// Import the verification refusal type.
use crate::gate_checks_error::NativeVerificationError;
/// Import the existing derived image decision and pull helpers.
use crate::gate_checks_test_base_image::{
    END_TO_END_REPOSITORY,
    EnsureDerivedImageInput,
    GATE_REPOSITORY,
    PulledCachyos,
    TestBase,
    ensure_derived_image,
    pull_cachyos_latest,
};
/// Import the injected layers,
/// error type and path layout.
use crate::gate_checks_test_base_layers::{
    TestBaseError,
    TestBaseLayers,
    TestBaseLocations,
};

/// Read one directory's lock file,
/// treating only absence as no lock.
///
/// What:
///  returns the file text,
///  `Ok(None)` for a missing file and the operating system error for any other read failure.
/// Why:
///  a directory search advances on absence while an unreadable lock names its own failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readLockIn(directory: string): Promise<string | typeof NO_LOCK_IN_DIRECTORY>
/// ```
fn read_lock_in(directory: &Path) -> std::io::Result<Option<String>> {
    let lock_path: PathBuf = directory.join(LOCK_FILE_NAME);
    match std::fs::read_to_string(lock_path.as_path()) {
        Ok(text) => {
            return Ok(Some(text));
        }
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(None);
            }
            return Err(error);
        }
    }
}

/// Wrap one locked-toolchain failure as the gate base's refusal sentence.
fn locked_toolchain_refusal(error: &LockedRustToolchainError) -> TestBaseError {
    return TestBaseError::Verification(NativeVerificationError::new(format!(
        "The gate's base image installs the Rust toolchain chromapm.lock.json records rather than the distribution's, and no lock was usable: {error}. Run this from inside the repository that holds the lock."
    )));
}

/// Read the locked Rust toolchain from the nearest lock at or above one directory.
///
/// What:
///  walks parent directories from the layout's start,
///  parses the first lock found,
///  and refuses when none is found or the lock holds no toolchain.
/// Why:
///  the image is the gate's compiler and takes its nightly from the repository lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function lockedRustToolchain(): Promise<string>
/// ```
pub fn locked_rust_toolchain(locations: &TestBaseLocations) -> Result<String, TestBaseError> {
    let start: PathBuf = locations.lock_search_start();
    let mut current: PathBuf = start.clone();
    let repository_root: &Path = locations.repository_root.as_path();
    loop {
        match read_lock_in(current.as_path()) {
            Ok(Some(lock_text)) => {
                return match locked_rust_toolchain_from_text(lock_text.as_str()) {
                    Ok(version) => Ok(version),
                    Err(error) => Err(locked_toolchain_refusal(&error)),
                };
            }
            Ok(None) => {
                // What: `at_repository_root` tells whether the search has checked the repository root.
                // Why:  a lock in an enclosing checkout is not this repository's lock, so the search stops there.
                let at_repository_root: bool = current.as_path() == repository_root;
                let parent_option: Option<&Path> = current.parent();
                match parent_option {
                    Some(parent) if parent != current.as_path() && !at_repository_root => {
                        current = parent.to_path_buf();
                    }
                    _ => {
                        return Err(TestBaseError::Verification(NativeVerificationError::new(
                            format!(
                                "The gate's base image installs the Rust toolchain chromapm.lock.json records rather than the distribution's, and no lock was usable: no {LOCK_FILE_NAME} in {} or any directory above it. Run this from inside the repository that holds the lock.",
                                start.display()
                            ),
                        )));
                    }
                }
            }
            Err(error) => {
                return Err(TestBaseError::from(error));
            }
        }
    }
}

/// Make sure the gate's base image exists and return it.
///
/// What:
///  reads the browserslist lock and download program,
///  resolves the pulled CachyOS source when absent,
///  reads the locked Rust toolchain and ensures the derived base with all three build arguments.
/// Why:
///  changed lock,
///  download program or toolchain date must build a new base instead of reusing an old one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ensureTestBase({ limits, source }): Promise<TestBase>
/// ```
pub fn ensure_test_base<L: TestBaseLayers + ?Sized>(
    limits: &ContainerLimits,
    source: Option<&PulledCachyos>,
    locations: &TestBaseLocations,
    layers: &L,
    warn: &mut dyn FnMut(&str),
) -> Result<TestBase, TestBaseError> {
    // The lock text passed to the Containerfile through a build argument.
    let browserslist_lock_text: String =
        std::fs::read_to_string(locations.browserslist_data_lock_path())?;
    // The download program text passed through a second build argument.
    let browserslist_download_text: String =
        std::fs::read_to_string(locations.browserslist_data_download_path())?;
    // The pulled CachyOS image the derived base starts from.
    let resolved_source: PulledCachyos = match source {
        Some(given_source) => given_source.clone(),
        None => pull_cachyos_latest(locations, layers, warn)?,
    };
    // The dated nightly the nearest lock records.
    let toolchain: String = locked_rust_toolchain(locations)?;
    // Every build argument whose value the tag hashes.
    let build_arguments: Vec<String> = vec![
        format!("{BROWSERSLIST_DATA_LOCK_ARGUMENT}={browserslist_lock_text}"),
        format!("{BROWSERSLIST_DATA_DOWNLOAD_ARGUMENT}={browserslist_download_text}"),
        format!("{RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME}={toolchain}"),
    ];
    // The gate Containerfile read for its tag and passed to the build.
    let containerfile_path: PathBuf = locations.gate_containerfile_path();
    // The shared wrapper writer program the build mounts.
    let wrapper_program: PathBuf = locations.pacman_mirror_retry_wrapper_path();
    let input = EnsureDerivedImageInput {
        repository: GATE_REPOSITORY,
        containerfile_path: containerfile_path.as_path(),
        source: &resolved_source,
        limits,
        build_arguments: build_arguments.as_slice(),
        pacman_mirror_retry_wrapper_program: wrapper_program.as_path(),
    };
    return ensure_derived_image(&input, layers);
}

/// Make sure the end-to-end suite's base image exists and return it.
///
/// What:
///  resolves the pulled CachyOS source when absent and ensures the derived base from the
///  end-to-end Containerfile with no build arguments.
/// Why:
///  the end-to-end base adds only Node and Git to the pulled image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ensureEndToEndBase({ limits, source }): Promise<TestBase>
/// ```
pub fn ensure_end_to_end_base<L: TestBaseLayers + ?Sized>(
    limits: &ContainerLimits,
    source: Option<&PulledCachyos>,
    locations: &TestBaseLocations,
    layers: &L,
    warn: &mut dyn FnMut(&str),
) -> Result<TestBase, TestBaseError> {
    // The pulled CachyOS image the derived base starts from.
    let resolved_source: PulledCachyos = match source {
        Some(given_source) => given_source.clone(),
        None => pull_cachyos_latest(locations, layers, warn)?,
    };
    // The end-to-end Containerfile read for its tag and passed to the build.
    let containerfile_path: PathBuf = locations.end_to_end_containerfile_path();
    // The shared wrapper writer program the build mounts.
    let wrapper_program: PathBuf = locations.pacman_mirror_retry_wrapper_path();
    // No build arguments for this base.
    let build_arguments: Vec<String> = Vec::new();
    let input = EnsureDerivedImageInput {
        repository: END_TO_END_REPOSITORY,
        containerfile_path: containerfile_path.as_path(),
        source: &resolved_source,
        limits,
        build_arguments: build_arguments.as_slice(),
        pacman_mirror_retry_wrapper_program: wrapper_program.as_path(),
    };
    return ensure_derived_image(&input, layers);
}

/// Sidecar controls for the test base entry points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-test-base.unit.test.ts and test-base.json cases.
/// ```
#[cfg(test)]
#[path = "gate_checks_test_base_tests.rs"]
mod tests;

/// Sidecar controls for the captured Containerfile rule results.
#[cfg(test)]
#[path = "gate_checks_test_base_containerfile_tests.rs"]
mod containerfile_tests;
