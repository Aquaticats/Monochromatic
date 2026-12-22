//! Typed caller inputs and the observed result of the gate live build path.
//!
//! What:
//!  Carries the derived base identity,
//!  the suite and build limits,
//!  the tag environment,
//!  the work directories,
//!  the explicit programs and the command ceiling.
//! Why:
//!  The assembled operation is called from tests with isolated stand-ins and from production
//!  with the repository paths,
//!  and every caller input stays named in one record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-native-container.ts top-level constants passed to the build path
//! ```

use std::collections::BTreeMap;
use std::path::Path;

use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;

/// Disposable build context prefix the gate uses for one test image build.
pub const GATE_LIVE_BUILD_CONTEXT_PREFIX: &str = "monochromatic-git-policy-cli-test-";
/// Manifest under the build context whose locked dependencies are vendored.
pub const GATE_LIVE_BUILD_VENDOR_MANIFEST: &str = "package/git-policy/cli/Cargo.toml";

/// Every caller input the assembled gate live build path reads.
pub struct GateLiveBuildInput<'input> {
    /// Repository root holding `clippy.toml`,
    /// the settings file and the planning data.
    pub repository_root: &'input Path,
    /// Package directory holding the wrapper and linked path crates.
    pub package_root: &'input Path,
    /// Wrapper package working directory of the gate,
    /// usually `package/git-policy/cli`.
    pub working_directory: &'input Path,
    /// Parent directory in which the disposable build context is created.
    pub context_parent: &'input Path,
    /// Content-addressed ID of the derived base image.
    pub base_image_id: &'input str,
    /// Suite container limits whose CPUs decide the image compile jobs.
    pub container_limits: &'input ContainerLimits,
    /// Build limits whose memory and CFS bounds go to `podman build`.
    pub build_limits: &'input ContainerLimits,
    /// Environment map whose tag variable selects the test image tag.
    pub tag_environment: &'input BTreeMap<String, String>,
    /// Complete child environment for Podman commands,
    /// or inherited when absent.
    pub environment: Option<&'input BTreeMap<String, String>>,
    /// Podman program word or absolute stand-in path.
    pub podman_program: &'input str,
    /// Cargo program word or absolute stand-in path.
    pub cargo_program: &'input Path,
    /// Ceiling in milliseconds for one Podman build,
    /// inspect or removal command.
    pub command_deadline_milliseconds: u64,
}

/// Values the gate live build path observes after its commands succeed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateLiveBuildOutcome {
    /// Tag selected from the captured tag environment.
    pub image_tag: String,
    /// Repository-colon-tag name this run built,
    /// inspected and cleaned up.
    pub test_image: String,
    /// Trimmed standard output of the image ID inspection.
    pub image: String,
    /// Lines the replaced-image cleanup would print,
    /// in output order.
    pub printed_lines: Vec<String>,
}
