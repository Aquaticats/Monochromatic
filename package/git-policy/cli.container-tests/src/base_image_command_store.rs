//! What:
//!  Local image lookup and the CachyOS latest pull for the test base images.
//! Why:
//!  These are the pull and lookup parts of `native-test-base-the-base-image.ts`,
//!  reused by `native-test-base.ts`,
//!  `build-git-test-image.ts` and the download control.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { localImageIds, pullCachyosLatest } from './native-test-base-the-base-image.ts';
//! ```

/// Import the base image error type.
///
/// What:
///     `BaseImageCommandError` carries the captured TypeScript class name and sentence;
///     its sibling `std::io::Error` loses the class name.
/// Why:
///     every store operation returns the same typed error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeVerificationError } from './native-verification-process.ts';
/// ```
use crate::base_image_command_error::BaseImageCommandError;
/// Import the command runner and its records.
///
/// What:
///     `run_command` and `CommandRequest` run Podman without a shell;
///     their sibling `Command::output` bypasses the shared watch library.
/// Why:
///     every inspect and pull runs through one command path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './native-verification-process.ts';
/// ```
use crate::base_image_command_process::{
    CommandRequest,
    run_command,
};
/// Import the host base image resolver.
///
/// What:
///     `resolve_base_image` returns the CachyOS image and its reason for this host;
///     its sibling a node child process would keep Node in the Rust command path.
/// Why:
///     `pullCachyosLatest` needs the resolved image reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveBaseImage } from '@monochromatic-dev/test-harness-core-matrix/ts/cachyos-image.ts';
/// ```
use crate::base_image_command_resolver::resolve_base_image;
/// Import the digest prefix shared by image tags.
///
/// What:
///     `DIGEST_PREFIX` is the `sha256:` text podman prints before an ID;
///     its sibling a literal would duplicate the captured prefix.
/// Why:
///     records keep the digits without the prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const digestPrefix = 'sha256:';
/// ```
use crate::container_image_base_image_constants::DIGEST_PREFIX;
/// Import shared container limits and argument builders.
///
/// What:
///     `ContainerLimits`,
///     `run_limit_arguments` and `DiskWeightOptions` are the shared mutation engine's container options;
///     their siblings local builders would duplicate the gate's argument spellings.
/// Why:
///     started containers use the shared container bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runLimitArguments } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight_types::DiskWeightOptions;
/// Import the container limit record and its started-container flag builder.
///
/// What:
///     `ContainerLimits` holds the parsed CPU,
///     memory,
///     process and disk bounds,
///     and `run_limit_arguments` writes those bounds as podman's limit flags.
/// Why:
///     `run_limit_arguments_for` below takes `ContainerLimits` and appends `run_limit_arguments` to a pull command,
///     so the store states the bounds once for every started container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runLimitArguments, type ContainerLimits } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    run_limit_arguments,
};
/// Import `Serialize` for fixture-shaped result records.
///
/// What:
///     `Serialize` derives the camelCase JSON fields the fixture records;
///     its sibling manual string building risks field order drift.
/// Why:
///     library fixture results compare the parsed JSON shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value)
/// ```
use serde::Serialize;
/// Import ordered environment maps.
///
/// What:
///     `BTreeMap` owns explicit child environment pairs;
///     its sibling `HashMap` has no stable iteration order.
/// Why:
///     tests hand the stand-in's path and switch as an explicit environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
use std::collections::BTreeMap;
/// Import `Write` for warning output.
///
/// What:
///     `Write` lets a caller capture warnings in a buffer;
///     its sibling `eprintln!` always writes the process standard error.
/// Why:
///     tests compare the captured warning text without touching global output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.warn(line);
/// ```
use std::io::Write;

/// What:
///  `RESOLVER_IMAGE_NAME` is the base image name the host resolver looks up,
///  before a content-addressed tag is derived from the pulled copy.
/// Why:
///  `resolve_base_image(RESOLVER_IMAGE_NAME, false)` asks for the CachyOS image by this one spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESOLVER_IMAGE_NAME = 'git-policy-cli-native-test-base';
/// ```
pub const RESOLVER_IMAGE_NAME: &str = "git-policy-cli-native-test-base";

/// What:
///  `PulledCachyos` is the resolved CachyOS image and the ID of the local copy.
///  Its sibling a bare image string would lose the content-addressed ID.
/// Why:
///  every derived base tag hashes the pulled copy's ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PulledCachyos = { readonly cachyosImage: string; readonly cachyosImageId: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PulledCachyos {
    /// Image reference the pull used.
    pub cachyos_image: String,
    /// Content-addressed ID of the local copy without the digest prefix.
    pub cachyos_image_id: String,
}

/// What:
///  `TestBase` is a derived base image and whether this run built it.
///  Its sibling a struct without the source fields would need them carried separately.
/// Why:
///  the result names the image,
///  its tag,
///  whether it was built and the CachyOS source it started from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestBase = { id: string; tag: string; built: boolean } & PulledCachyos;
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestBase {
    /// The pulled CachyOS image reference.
    pub cachyos_image: String,
    /// The pulled CachyOS image ID without the digest prefix.
    pub cachyos_image_id: String,
    /// Content-addressed ID of the derived base image.
    pub id: String,
    /// Tag of the derived base image.
    pub tag: String,
    /// Whether this run built the derived base.
    pub built: bool,
}

/// What:
///  `EnsureBaseInput` is the limits,
///  optional pulled source and optional environment of a base lookup.
///  Its siblings separate arguments would repeat the same three fields at every call site.
/// Why:
///  both derived base lookups accept the same optional pulled copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EnsureBaseInput = { limits: ContainerLimits; source?: PulledCachyos; environment?: NodeJS.ProcessEnv };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct EnsureBaseInput<'input> {
    /// Container limits a build or container run uses.
    pub limits: &'input ContainerLimits,
    /// Already pulled CachyOS image,
    /// or nothing to pull the latest tag.
    pub source: Option<&'input PulledCachyos>,
    /// Explicit child environment,
    /// or nothing to inherit this process's environment.
    pub environment: Option<&'input BTreeMap<String, String>>,
}

/// What:
///  `run_limit_arguments_for` builds a started container's shared limit arguments.
/// Why:
///  a build-git-test-image query or control container uses the same memory,
///  CPU,
///  process and disk-weight bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runLimitArguments({ limits, withPidsLimit: true });
/// ```
pub fn run_limit_arguments_for(
    limits: &ContainerLimits,
    environment: Option<&BTreeMap<String, String>>,
) -> Vec<String> {
    // What: `options` borrows the injected environment for the disk-weight switch.
    // Why:  The shared builder decides whether both disk-weight arguments appear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = { environment };
    // ```
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment,
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: None,
    };
    // What: returns the complete started-container bounds with the process cap.
    // Why:  the TypeScript passes withPidsLimit true for these containers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return runLimitArguments({ limits, withPidsLimit: true });
    // ```
    return run_limit_arguments(limits, true, &mut options);
}

/// What:
///  Reads the content-addressed IDs of local images matching one reference.
/// Why:
///  a missing image is a normal empty list rather than a refused inspect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function localImageIds(image: string): Promise<readonly string[]>
/// ```
pub fn local_image_ids(
    image: &str,
    environment: Option<&BTreeMap<String, String>>,
) -> Result<Vec<String>, BaseImageCommandError> {
    // What: `args` owns the exact Podman inspect argument array.
    // Why:  The command runner borrows an owned argument slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['image', 'inspect', image, '--format', '{{.Id}}'];
    // ```
    let args: Vec<String> = vec![
        String::from("image"),
        String::from("inspect"),
        image.to_owned(),
        String::from("--format"),
        String::from("{{.Id}}"),
    ];
    // What: `request` describes one captured inspect that may fail.
    // Why:  A missing image exits nonzero and is judged below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inspected = await runCommand({ command: 'podman', args, capture: true, allowFailure: true });
    // ```
    let request = CommandRequest {
        program: "podman",
        args: args.as_slice(),
        capture: true,
        allow_failure: true,
        environment,
        deadline: None,
    };
    // What: `inspected` holds the command's status and captured output.
    // Why:  A missing image is read from its nonzero status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inspected = await runCommand(request);
    // ```
    let inspected = run_command(&request)?;
    // What: `if status != Some(0)` returns no IDs.
    // Why:  A failed inspect means the host holds no such image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (inspected.status !== 0) return [];
    // ```
    if inspected.status != Some(0) {
        // What: returns an empty ID list.
        // Why:  The caller treats absence as an ordinary answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [];
        // ```
        return Ok(Vec::new());
    }
    // What: `printed` borrows the trimmed inspect output.
    // Why:  The client prints the digest prefix and a newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = inspected.stdout.trim();
    // ```
    let printed: &str = crate::rented_options_javascript_text::trim_javascript_whitespace(
        inspected.stdout.as_str(),
    );
    // What: `digits` borrows the ID without the `sha256:` prefix.
    // Why:  Tags and records keep the digits alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const id = printed.startsWith('sha256:') ? printed.slice(7) : printed;
    // ```
    let digits: &str = match printed.strip_prefix(DIGEST_PREFIX) {
        Some(stripped) => stripped,
        None => printed,
    };
    // What: returns the one-element ID list.
    // Why:  The TypeScript always returns the one printed ID on success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [digits];
    // ```
    return Ok(vec![digits.to_owned()]);
}

/// What:
///  Pulls the newest CachyOS latest tag and reports the local copy.
/// Why:
///  an unreachable registry continues from a local copy with a warning,
///  while no local copy is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pullCachyosLatest(): Promise<PulledCachyos>
/// ```
pub fn pull_cachyos_latest_writing(
    environment: Option<&BTreeMap<String, String>>,
    stderr: &mut dyn Write,
) -> Result<PulledCachyos, BaseImageCommandError> {
    // What: `resolution` is the resolved base image and its reason for this host.
    // Why:  The pull asks for the CachyOS latest reference of this host's CPU level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cachyosImage = await resolveCachyosImage();
    // ```
    let resolution = match resolve_base_image(RESOLVER_IMAGE_NAME, false) {
        Ok(found) => found,
        Err(error) => {
            // What: returns the resolver refusal.
            // Why:  The caller has no image reference to pull.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(error);
        }
    };
    // What: `image` borrows the resolved image reference.
    // Why:  The pull and inspect commands name it in every refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const image = resolution.image;
    // ```
    let image: &str = resolution.image.as_str();
    // What: `args` owns the exact pull argument array.
    // Why:  `--quiet` keeps the words to the ID and `--policy=newer` pulls only a different image.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['pull', '--quiet', '--policy=newer', image];
    // ```
    let args: Vec<String> = vec![
        String::from("pull"),
        String::from("--quiet"),
        String::from("--policy=newer"),
        image.to_owned(),
    ];
    // What: `request` describes the captured pull that may fail.
    // Why:  A refused pull is judged against the local copy below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = await runCommand({ command: 'podman', args, capture: true, allowFailure: true });
    // ```
    let request = CommandRequest {
        program: "podman",
        args: args.as_slice(),
        capture: true,
        allow_failure: true,
        environment,
        deadline: None,
    };
    // What: `pulled` is the pull's exit status and captured streams.
    // Why:  The warning or refusal quotes its status and stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pulled = await runCommand(request);
    // ```
    let pulled = run_command(&request)?;
    // What: `ids` is the local image ID list after the pull attempt.
    // Why:  The host copy decides whether the run continues.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [cachyosImageId] = await localImageIds(image);
    // ```
    let ids: Vec<String> = local_image_ids(image, environment)?;
    // What: `first` borrows the first local ID when one exists.
    // Why:  The returned record carries the digits without a prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cachyosImageId = ids[0];
    // ```
    let first: Option<&String> = ids.first();
    // What: `id` is the local ID or the refusal when none exists.
    // Why:  A failed pull with no local copy stops the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (first === undefined) throw new NativeVerificationError(...);
    // ```
    let id: &String = match first {
        Some(found) => found,
        None => {
            // What: returns the pull failure refusal with its status and stderr.
            // Why:  A person needs to know the registry refused and no copy exists.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeVerificationError(`Pulling ${image} failed (status ${status}) and the host holds no copy. ${stderr}`);
            // ```
            return Err(BaseImageCommandError::native_verification(format!(
                "Pulling {image} failed (status {}) and the host holds no copy. {}",
                pulled.status_text(),
                pulled.stderr
            )));
        }
    };
    // What: `if pulled.status != Some(0)` warns and continues from the local copy.
    // Why:  A registry that cannot be reached is not a verdict on the held copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pulled.status !== 0) console.warn(`Pulling ${image} failed (status ${status}); continuing with the copy the host holds, which may not be the registry's latest. ${stderr}`);
    // ```
    if pulled.status != Some(0) {
        // What: `warning` owns the one warned line with the trailing newline console.warn adds.
        // Why:  The captured warning ends with the child's stderr newline plus console.warn's newline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.warn(warning);
        // ```
        let warning: String = format!(
            "Pulling {image} failed (status {}); continuing with the copy the host holds, which may not be the registry's latest. {}\n",
            pulled.status_text(),
            pulled.stderr
        );
        // What: writes the warning to the caller's stderr sink.
        // Why:  Tests capture it and production prints it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.warn(warning);
        // ```
        let _written: Result<(), std::io::Error> = stderr.write_all(warning.as_bytes());
    }
    // What: returns the pulled image and its local ID.
    // Why:  Derived tags hash both values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { cachyosImage: image, cachyosImageId: id };
    // ```
    return Ok(PulledCachyos {
        cachyos_image: resolution.image,
        // What: `.clone()` copies the local ID into the owned record.
        // Why:  The ID list is dropped when this function returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // cachyosImageId: id
        // ```
        cachyos_image_id: id.clone(),
    });
}

/// What:
///  Pulls the newest CachyOS latest tag and warns on process standard error.
/// Why:
///  This is the plain caller entry the TypeScript exports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function pullCachyosLatest(): Promise<PulledCachyos>
/// ```
pub fn pull_cachyos_latest(
    environment: Option<&BTreeMap<String, String>>
) -> Result<PulledCachyos, BaseImageCommandError> {
    // What: `standard_error` borrows this process's standard error sink.
    // Why:  The warning belongs on stderr and not in returned data.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.warn(...);
    // ```
    let mut standard_error = std::io::stderr();
    // What: returns the pull result written to standard error.
    // Why:  Callers that do not inject a sink get the production behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await pullCachyosLatest();
    // ```
    return pull_cachyos_latest_writing(environment, &mut standard_error);
}
