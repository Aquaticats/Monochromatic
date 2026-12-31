//! Image listing parsing and retention decisions for one gate build.
//!
//! What:
//!  Reads podman image names,
//!  tells whether another tag still names an image,
//!  and chooses the one image a gate build replaced and may remove.
//! Why:
//!  A build leaves the image that held the tag behind,
//!  and another worktree's tag or a running container must keep its image.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { imageNames, isUnnamedImage, imagesToRemove, localImageNames } from './native-image-retention.ts';
//! ```

/// Import the gate's Git step bound.
///
/// What:
///     `GIT_DEADLINE_MILLISECONDS` is 600000.
/// Why:
///     the TypeScript podman calls had no bound,
///     and this port gives them the same ten-minute external step bound so nothing waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no deadline was passed
/// ```
use crate::gate_scope_paths::GIT_DEADLINE_MILLISECONDS;
/// Import the typed command outcome and shared runner.
///
/// What:
///     `GateCommandOutcome`,
///     `GateCommandInput` and `run_gate_command` run podman through the shared runner.
/// Why:
///     image store listings and removals are bounded shell-free program starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-verification-process.ts';
/// ```
use crate::gate_scope_run::{
    GateCommandInput,
    GateCommandOutcome,
    run_gate_command,
};
/// Import the JavaScript whitespace trimmer.
///
/// What:
///     `trim_javascript_whitespace` trims the same whitespace JavaScript's `String.trim` does.
/// Why:
///     podman lines may carry surrounding whitespace and the captured parser trims it that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.trim()
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import the ordered environment map.
///
/// What:
///     `BTreeMap` holds a caller-supplied environment;
///     its `HashMap` sibling has no stable order.
/// Why:
///     a runner may be given a complete environment for tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NodeJS.ProcessEnv
/// ```
use std::collections::BTreeMap;

/// What podman prints for both repository and tag of an untagged image.
///
/// What:
///     `NO_NAME` is `<none>`.
/// Why:
///     an image is unnamed only when every listed name is this marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noName = '<none>';
/// ```
const NO_NAME: &str = "<none>";

/// One name of one local image.
///
/// What:
///     `ImageName` owns the image ID,
///     repository and tag;
///     its siblings a tuple would lose field names and a borrowed struct would need lifetimes.
/// Why:
///     retention decisions compare repository:tag and list every name of an ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ImageName = { id: string; repository: string; tag: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ImageName {
    /// The image ID podman printed.
    pub id: String,
    /// The repository part of repository:tag.
    pub repository: String,
    /// The tag part of repository:tag.
    pub tag: String,
}

/// Read the listing `podman images --format` printed.
///
/// What:
///     reads one entry per nonempty line with an ID,
///     a space and a name holding a colon,
///     dropping every unreadable line.
/// Why:
///     podman's listing is the input to the retention decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function imageNames({ output }): readonly ImageName[]
/// ```
pub fn image_names(output: &str) -> Vec<ImageName> {
    let mut names: Vec<ImageName> = Vec::new();
    for line in output.split('\n') {
        let trimmed: &str = trim_javascript_whitespace(line);
        if trimmed.is_empty() {
            continue;
        }
        let Some(id_end) = trimmed.find(' ') else {
            continue;
        };
        let name: &str = &trimmed[id_end + 1..];
        let Some(tag_start) = name.rfind(':') else {
            continue;
        };
        names.push(ImageName {
            id: trimmed[..id_end].to_string(),
            repository: name[..tag_start].to_string(),
            tag: name[tag_start + 1..].to_string(),
        });
    }
    return names;
}

/// The IDs the store lists under one repository:tag name.
///
/// What:
///     filters names whose repository and tag match and returns their IDs in podman order.
/// Why:
///     the before and after listings are compared by ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function idsNamed({ names, name }): readonly string[]
/// ```
fn ids_named(
    names: &[ImageName],
    name: &str,
) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for candidate in names {
        if format!("{}:{}", candidate.repository, candidate.tag) != name {
            continue;
        }
        ids.push(candidate.id.clone());
    }
    return ids;
}

/// Whether nothing but the untagged marker names an image.
///
/// What:
///     returns false when the store lists no such ID or any listed name is a real tag,
///     true only when every listed name is `<none>:<none>`.
/// Why:
///     another tag or a removed image means the gate must not remove it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isUnnamedImage({ names, id }): boolean
/// ```
pub fn is_unnamed_image(
    names: &[ImageName],
    id: &str,
) -> bool {
    let mut listed: Vec<&ImageName> = Vec::new();
    for candidate in names {
        if candidate.id == id {
            listed.push(candidate);
        }
    }
    if listed.is_empty() {
        return false;
    }
    for candidate in listed {
        if !(candidate.repository == NO_NAME && candidate.tag == NO_NAME) {
            return false;
        }
    }
    return true;
}

/// The image a gate build superseded while removing it destroys nothing else.
///
/// What:
///     takes IDs the tag carried before and no longer carries after,
///     and keeps only those that are now unnamed.
/// Why:
///     a reused image,
///     an absent tag,
///     another tag and a removed image are all left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function imagesToRemove({ before, after, name }): readonly string[]
/// ```
pub fn images_to_remove(
    before: &[ImageName],
    after: &[ImageName],
    name: &str,
) -> Vec<String> {
    let carried: Vec<String> = ids_named(before, name);
    let current: Vec<String> = ids_named(after, name);
    let mut removed: Vec<String> = Vec::new();
    for candidate in carried {
        if current.contains(&candidate) {
            continue;
        }
        if is_unnamed_image(after, candidate.as_str()) {
            removed.push(candidate);
        }
    }
    return removed;
}

/// The podman calls one image store reader makes.
///
/// What:
///     `ImageStoreRunner` names the two operations retention needs;
///     its sibling a free function would be hard to replace in a test without changing process `PATH`.
/// Why:
///     injecting the runner lets the replacement logic run over a native stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ImageStoreRunner = { run(args: readonly string[]): Promise<{ status?: number; stdout: string; stderr: string }> };
/// ```
pub trait ImageStoreRunner {
    /// Run one podman argument array.
    fn run(
        &mut self,
        args: &[String],
    ) -> GateCommandOutcome;
}

/// The production podman runner over the shared bounded command runner.
///
/// What:
///     `SharedPodmanRunner` holds the program name,
///     deadline and optional environment;
///     its sibling a function would bind the program and environment permanently.
/// Why:
///     production runs `podman` from `PATH`,
///     while tests can name a native stand-in and its isolated environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedPodmanRunner = { program: string; deadlineMilliseconds: number; environment?: NodeJS.ProcessEnv };
/// ```
pub struct SharedPodmanRunner {
    /// Program to run,
    /// `podman` in production.
    pub program: String,
    /// Deadline in milliseconds for one podman call.
    pub deadline_milliseconds: u64,
    /// Optional complete environment.
    pub environment: Option<BTreeMap<String, String>>,
}

/// Builds the production runner that reaches the real `podman` through `PATH` with the gate's external step deadline.
impl SharedPodmanRunner {
    /// Build the production podman runner.
    ///
    /// What:
    ///     uses the plain program word `podman`,
    ///     the gate's external step deadline,
    ///     and the inherited environment.
    /// Why:
    ///     production reaches the real podman through `PATH`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { program: 'podman', deadlineMilliseconds: GIT_DEADLINE_MILLISECONDS, environment: undefined }
    /// ```
    pub fn production() -> Self {
        return Self {
            program: String::from("podman"),
            deadline_milliseconds: GIT_DEADLINE_MILLISECONDS,
            environment: None,
        };
    }
}

/// Runs one complete podman argument array through the shared bounded command runner under this runner's program,
/// deadline and environment.
impl ImageStoreRunner for SharedPodmanRunner {
    /// Run one complete podman argument array.
    ///
    /// What:
    ///     delegates to `run_gate_command` with this runner's program,
    ///     deadline and environment.
    /// Why:
    ///     podman calls stay shell-free and bounded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runCommand({ command: 'podman', args, capture: true, allowFailure: true });
    /// ```
    fn run(
        &mut self,
        args: &[String],
    ) -> GateCommandOutcome {
        return run_gate_command(GateCommandInput {
            program: self.program.as_str(),
            args,
            deadline_milliseconds: self.deadline_milliseconds,
            environment: self.environment.as_ref(),
            working_directory: None,
        });
    }
}

/// Every name of the local image store,
/// read through the given runner.
///
/// What:
///     runs `podman images --format {{.ID}} {{.Repository}}:{{.Tag}}`
///     and parses its standard output;
///     an unreadable listing is empty.
/// Why:
///     a gate never fails over an unreadable image listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function localImageNames(): Promise<readonly ImageName[]>
/// ```
pub fn local_image_names_with<R: ImageStoreRunner>(runner: &mut R) -> Vec<ImageName> {
    let arguments: Vec<String> = vec![
        String::from("images"),
        String::from("--format"),
        String::from("{{.ID}} {{.Repository}}:{{.Tag}}"),
    ];
    let outcome: GateCommandOutcome = runner.run(arguments.as_slice());
    return image_names(outcome.stdout.as_str());
}

/// Every name of the local image store through the production runner.
///
/// What:
///     calls `local_image_names_with` with `SharedPodmanRunner::production`.
/// Why:
///     callers that have no injected runner read the real local store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesBeforeBuild = await localImageNames();
/// ```
pub fn local_image_names() -> Vec<ImageName> {
    let mut runner: SharedPodmanRunner = SharedPodmanRunner::production();
    return local_image_names_with(&mut runner);
}
