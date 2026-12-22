//! Bounded listing and cleanup of the gate image one build replaced.
//!
//! What:
//!  Reads the after listing through the canonical image retention parser,
//!  chooses the first replaced unnamed image and runs `podman image rm`
//!  through the bounded base-image command runner.
//! Why:
//!  The TypeScript removes only the untagged image its build replaced,
//!  reports a start or listing failure instead of swallowing it,
//!  and prints whether the removal succeeded or why Podman kept it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // removeReplacedImage({ before, name })
//! ```

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

use crate::base_image_command_process::{
    CommandRequest,
    run_command,
};
use crate::gate_live_build_error::GateLiveBuildError;
use crate::image_retention_image_names::{
    ImageName,
    PODMAN_LISTING_DEADLINE_MILLISECONDS,
    PodmanListing,
    images_to_remove,
    local_image_names_with,
};
use crate::rented_options_javascript_text::trim_javascript_whitespace;

/// Typed inputs for removing the image tag holder one build replaced.
pub struct GateLiveBuildCleanup<'cleanup> {
    /// Podman program word or absolute stand-in path.
    pub podman_program: &'cleanup str,
    /// Environment additions for the image store listing.
    pub listing_environment: &'cleanup [(String, String)],
    /// Complete environment for the removal command, or inherited when absent.
    pub command_environment: Option<&'cleanup BTreeMap<String, String>>,
    /// Ceiling in milliseconds for the removal command.
    pub command_deadline_milliseconds: u64,
    /// Every image name read before the build.
    pub before: &'cleanup [ImageName],
    /// Repository-colon-tag name of the image this build wrote.
    pub name: &'cleanup str,
}

/// List the after store and remove the first replaced unnamed image when one exists.
///
/// What:
///  Runs the after listing,
///  chooses the candidate with the canonical retention decision,
///  runs `podman image rm <id>` allowing a nonzero exit,
///  and records the removed or kept sentence.
/// Why:
///  A missing or refused removal line is evidence the caller prints,
///  while a failed listing or removal start is a typed refusal.
pub fn remove_replaced_image_bounded(
    cleanup: &GateLiveBuildCleanup<'_>,
    printed_lines: &mut Vec<String>,
) -> Result<(), GateLiveBuildError> {
    let listing: PodmanListing = PodmanListing {
        program: PathBuf::from(cleanup.podman_program),
        environment: cleanup.listing_environment.to_vec(),
        deadline: Duration::from_millis(PODMAN_LISTING_DEADLINE_MILLISECONDS),
    };
    let after: Vec<ImageName> = local_image_names_with(&listing)?;
    let replaceable: Vec<String> = images_to_remove(cleanup.before, after.as_slice(), cleanup.name);
    let Some(replaced_image) = replaceable.first() else {
        return Ok(());
    };
    let arguments: Vec<String> = vec![
        String::from("image"),
        String::from("rm"),
        replaced_image.clone(),
    ];
    let request: CommandRequest<'_> = CommandRequest {
        program: cleanup.podman_program,
        args: arguments.as_slice(),
        capture: true,
        allow_failure: true,
        environment: cleanup.command_environment,
        deadline: Some(Duration::from_millis(cleanup.command_deadline_milliseconds)),
    };
    let removal = run_command(&request)?;
    let line: String = if removal.status == Some(0) {
        format!("Removed the gate image this build replaced: {replaced_image}")
    } else {
        let reason: &str = trim_javascript_whitespace(removal.stderr.as_str());
        format!("Kept the gate image this build replaced: {replaced_image} ({reason})")
    };
    printed_lines.push(line);
    return Ok(());
}
