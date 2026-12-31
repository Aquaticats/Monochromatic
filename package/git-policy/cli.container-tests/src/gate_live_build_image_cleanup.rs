//! Bounded listing and cleanup of the gate image one build replaced.
//!
//! What:
//!  Reads the local image store through the bounded command runner,
//!  parses with the shared gate image retention parser,
//!  chooses the first replaced unnamed image and runs `podman image rm`.
//! Why:
//!  The TypeScript removes only the untagged image its build replaced,
//!  reports a listing or removal start failure,
//!  and records whether the removal succeeded or why Podman kept it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // localImageNames -> imagesToRemove -> podman image rm
//! ```

/// Import the ordered environment map.
///
/// What:
///     `BTreeMap` is a map whose keys stay sorted;
///     its sibling `HashMap` makes no order promise.
/// Why:
///     the Podman commands of the cleanup take their whole environment as one `BTreeMap`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment: Record<string, string>;
/// ```
use std::collections::BTreeMap;
/// Import the duration type of the command deadlines.
///
/// What:
///     `Duration` is a length of time in seconds and nanoseconds,
///     not a moment on the clock;
///     its sibling `Instant` marks a moment.
/// Why:
///     the listing deadline is stated in milliseconds and handed to the command request as a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = setTimeout(...);
/// ```
use std::time::Duration;

/// Import the bounded command runner and its request record.
///
/// What:
///     `CommandRequest` is one command's program,
///     arguments,
///     capture choice,
///     environment and deadline,
///     and `run_command` runs it under that bound and answers its outcome;
///     their siblings are the other Podman helpers that call them.
/// Why:
///     the image listing and the removal both run through this one bounded runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runBoundedCommand({ program: 'podman', args, capture: true, deadline });
/// ```
use crate::base_image_command_process::{
    CommandRequest,
    run_command,
};
/// Import the live build's refusal type.
///
/// What:
///     `GateLiveBuildError` is one refusal of the gate live image build path,
///     keeping a Podman command failure apart from the other branches;
///     its sibling `BaseImageCommandError` is the Podman refusal it wraps.
/// Why:
///     the listing and the removal answer this error so a failed cleanup reports the same type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GateLiveBuildError } from './gate-live-build-error.ts';
/// ```
use crate::gate_live_build_error::GateLiveBuildError;
/// Import the gate image retention parser.
///
/// What:
///     `ImageName` is one image's ID,
///     repository and tag as the listing prints them,
///     `image_names` parses one listing's output into them,
///     and `images_to_remove` picks the unnamed images the build replaced;
///     their siblings are the retention decisions for the gate's other images.
/// Why:
///     the cleanup reads the store with one parser and chooses the replaced image with one chooser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { imageNames, imagesToRemove } from './gate-scope-image-retention.ts';
/// ```
use crate::gate_scope_image_retention::{
    ImageName,
    image_names,
    images_to_remove,
};
/// Import the Podman image listing arguments and their deadline.
///
/// What:
///     `PODMAN_IMAGES_ARGUMENTS` is the argument array that lists every local image with its ID,
///     repository and tag,
///     and `PODMAN_LISTING_DEADLINE_MILLISECONDS` is the bound the listing runs under;
///     their siblings are the removal arguments.
/// Why:
///     the listing command and its bound come from those two constants rather than a local list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = ['images', '--format', '{{.ID}} {{.Repository}}:{{.Tag}}'];
/// ```
use crate::image_retention_image_names::{
    PODMAN_IMAGES_ARGUMENTS,
    PODMAN_LISTING_DEADLINE_MILLISECONDS,
};
/// Import the JavaScript-compatible trimming for listing fields.
///
/// What:
///     `trim_javascript_whitespace` removes exactly the code points JavaScript's `String.prototype.trim` removes,
///     so a parsed tag compares as Node's did;
///     its sibling Rust's `str::trim` uses a slightly different set.
/// Why:
///     the parsed image names and the removal check trim their text with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// Read the local image store through the bounded Podman command runner.
///
/// What:
///  runs the captured image listing arguments allowing a nonzero store answer
///  and parses standard output with the shared gate retention parser.
/// Why:
///  A start failure is a typed refusal while an unreadable store answers no names.
pub fn local_gate_live_image_names(
    podman_program: &str,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<Vec<ImageName>, GateLiveBuildError> {
    let arguments: Vec<String> = PODMAN_IMAGES_ARGUMENTS
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    let request: CommandRequest<'_> = CommandRequest {
        program: podman_program,
        args: arguments.as_slice(),
        capture: true,
        allow_failure: true,
        environment,
        deadline: Some(Duration::from_millis(PODMAN_LISTING_DEADLINE_MILLISECONDS)),
    };
    let listing = run_command(&request)?;
    return Ok(image_names(listing.stdout.as_str()));
}

/// Typed inputs for removing the image tag holder one build replaced.
pub struct GateLiveBuildCleanup<'cleanup> {
    /// Podman program word or absolute stand-in path.
    pub podman_program: &'cleanup str,
    /// Complete environment for the Podman commands,
    /// or inherited when absent.
    pub environment: Option<&'cleanup BTreeMap<String, String>>,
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
///  chooses the candidate with the shared gate retention decision,
///  runs `podman image rm <id>` allowing a nonzero exit,
///  and records the removed or kept sentence.
/// Why:
///  A missing or refused removal line is evidence the caller prints,
///  while a failed listing or removal start is a typed refusal.
pub fn remove_replaced_image_bounded(
    cleanup: &GateLiveBuildCleanup<'_>,
    printed_lines: &mut Vec<String>,
) -> Result<(), GateLiveBuildError> {
    let after: Vec<ImageName> =
        local_gate_live_image_names(cleanup.podman_program, cleanup.environment)?;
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
        environment: cleanup.environment,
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
