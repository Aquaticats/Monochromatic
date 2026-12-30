//! Sidecar controls for the test base layers,
//! context lifetime and path layout.

use std::path::PathBuf;

use crate::gate_checks_error::NativeVerificationError;
use crate::gate_checks_fixture_support::scratch_case;
use crate::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseError,
    TestBaseLayers,
    TestBaseLocations,
    run_command_checked,
};

struct StaticLayers {
    outcome: TestBaseCommandOutcome,
    base: PathBuf,
}

impl TestBaseLayers for StaticLayers {
    fn run_command(
        &self,
        _request: &TestBaseCommandRequest,
    ) -> Result<TestBaseCommandOutcome, NativeVerificationError> {
        return Ok(self.outcome.clone());
    }

    fn create_build_context(
        &self,
        prefix: &str,
    ) -> Result<BuildContext, NativeVerificationError> {
        let directory = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(self.base.as_path())
            .expect("build context directory is made under the scratch base");
        return Ok(BuildContext::new(directory));
    }
}

fn request() -> TestBaseCommandRequest {
    return TestBaseCommandRequest {
        program: String::from("podman"),
        args: vec![String::from("build")],
        capture: false,
        environment: None,
        deadline_milliseconds: None,
    };
}

#[test]
fn run_command_checked_refuses_nonzero_with_the_captured_sentence() {
    let scratch = scratch_case("test-base-layers");
    let layers = StaticLayers {
        outcome: TestBaseCommandOutcome {
            status: Some(2),
            signal: None,
            stdout: String::new(),
            stderr: String::from("build bad\n"),
        },
        base: scratch.path().to_path_buf(),
    };
    let refused: TestBaseError =
        run_command_checked(&layers, &request(), false).expect_err("nonzero exit refuses");
    assert_eq!(refused.name(), "NativeVerificationError");
    assert_eq!(
        refused.message(),
        "podman build failed (status 2, signal none). build bad\n"
    );
    let allowed: TestBaseCommandOutcome =
        run_command_checked(&layers, &request(), true).expect("allow failure keeps the outcome");
    assert_eq!(allowed.status, Some(2));
}

#[test]
fn status_none_and_signal_are_printed_as_none_and_the_signal() {
    let scratch = scratch_case("test-base-layers-signal");
    let layers = StaticLayers {
        outcome: TestBaseCommandOutcome {
            status: None,
            signal: Some(String::from("SIGKILL")),
            stdout: String::new(),
            stderr: String::new(),
        },
        base: scratch.path().to_path_buf(),
    };
    let refused: TestBaseError =
        run_command_checked(&layers, &request(), false).expect_err("signaled command refuses");
    assert_eq!(
        refused.message(),
        "podman build failed (status none, signal SIGKILL). "
    );
}

#[test]
fn build_context_is_removed_when_dropped() {
    let scratch = scratch_case("test-base-context");
    let layers = StaticLayers {
        outcome: TestBaseCommandOutcome {
            status: Some(0),
            signal: None,
            stdout: String::new(),
            stderr: String::new(),
        },
        base: scratch.path().to_path_buf(),
    };
    let context = layers
        .create_build_context("gate-checks-base-")
        .expect("context is made");
    let path: PathBuf = context.path().to_path_buf();
    assert!(path.is_dir());
    drop(context);
    assert!(!path.exists(), "context folder is removed on drop");
}

#[test]
fn locations_derive_the_mirror_paths() {
    let locations = TestBaseLocations {
        package_directory: PathBuf::from("/root/package/git-policy/cli"),
        repository_root: PathBuf::from("/root"),
    };
    assert_eq!(
        locations.resolver_path(),
        PathBuf::from("/root/package/test-harness/core-matrix/src/bin/cachyos-image.ts")
    );
    assert_eq!(
        locations.gate_containerfile_path(),
        PathBuf::from("/root/package/git-policy/cli/native-test-base.Containerfile")
    );
    assert_eq!(
        locations.end_to_end_containerfile_path(),
        PathBuf::from("/root/package/git-policy/cli/e2e/concurrent-commits.Containerfile")
    );
    assert_eq!(
        locations.browserslist_data_lock_path(),
        PathBuf::from("/root/browserslist-data.lock.json")
    );
    assert_eq!(
        locations.browserslist_data_download_path(),
        PathBuf::from(
            "/root/package/git-policy/cli/native-test-base/browserslist-data-download.py"
        )
    );
    assert_eq!(
        locations.lock_search_start(),
        PathBuf::from("/root/package/git-policy/cli")
    );
    assert_eq!(
        locations.build_context_base(),
        PathBuf::from("/root/package/git-policy/cli/node_modules/.monochromatic")
    );
    assert_eq!(
        locations.pacman_mirror_retry_wrapper_path(),
        PathBuf::from(
            "/root/package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts"
        )
    );
}
