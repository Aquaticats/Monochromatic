//! What:
//!  Resolve,
//!  pull and inspect the CachyOS base image of a fuzz campaign.
//! Why:
//!  The fuzz images start from the newest CachyOS image the host CPU runs,
//!  and a pull that fails or runs past its deadline falls back to the local copy.
//!  Captured from `package/git-policy/cli/bin/native-fuzz-base-image.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { fuzzBaseImage } from '../../cli/bin/native-fuzz-base-image.ts';
//! ```

/// Import the base image constants and naming rules from existing modules.
use crate::container_image_base_image_constants::{
    CACHYOS_IMAGE_PLAIN,
    CACHYOS_IMAGE_V3,
    CACHYOS_IMAGE_V4,
};
/// Import the base image name rule from the existing naming module.
use crate::container_image_base_image_names::base_image_name_problem;
/// Import the environment architecture spelling.
use crate::fuzz_command_environment::node_process_arch;
/// Import the typed refusal.
use crate::fuzz_command_error::FuzzCommandError;
/// Import capture mode and command execution.
use crate::fuzz_command_process::{
    CaptureMode,
    run_command,
};
/// Import the shared runner context.
use crate::fuzz_command_runtime::FuzzCommandRuntime;
/// Import duration for the measured pull and inspect bounds.
use std::time::Duration;

/// What:
///  Milliseconds the base image pull may run before it is stopped:
///  120,000.
/// Why:
///  The TypeScript bound was measured from a cold pull and stays under the campaign's fuzzing allowance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseImagePullDeadlineMilliseconds = 120_000;
/// ```
pub const BASE_IMAGE_PULL_DEADLINE_MILLISECONDS: u64 = 120_000;
/// What:
///  Milliseconds the image ID read may run before it is stopped:
///  60,000.
/// Why:
///  The read touches only the local image store and has its own measured bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseImageInspectDeadlineMilliseconds = 60_000;
/// ```
pub const BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS: u64 = 60_000;
/// What:
///  Suffix a loader prints after a supported CPU level.
/// Why:
///  The level detector counts only a line that ends with this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUPPORTED_SUFFIX = ' (supported, searched)';
/// ```
const SUPPORTED_SUFFIX: &str = " (supported, searched)";
/// What:
///  Prefix of every loader level line.
/// Why:
///  Level lines are trimmed and filtered by this prefix before matching v4 and v3.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEVEL_LINE_PREFIX = 'x86-64-v';
/// ```
const LEVEL_LINE_PREFIX: &str = "x86-64-v";
/// What:
///  Image used only by an Alpine variant caller on a non-x86-64 host.
/// Why:
///  The fuzz campaign has no Alpine variant and refuses such a host,
///  but the resolver keeps the shared shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALPINE_IMAGE = 'docker.io/library/alpine:latest';
/// ```
const ALPINE_IMAGE: &str = "docker.io/library/alpine:latest";
/// What:
///  Prefix `podman image inspect` prints before the image ID digits.
/// Why:
///  The recorded ID is the bare hexadecimal value without this client prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const imageIdPrefix = 'sha256:';
/// ```
const IMAGE_ID_PREFIX: &str = "sha256:";

/// Re-export the base image loader trait and its two implementations.
///
/// What:
///     `BaseImageLoader` is the trait that answers one glibc loader report,
///     `FixedBaseImageLoader` answers one fixed report for tests,
///     and `HostBaseImageLoader` runs the host's loaders;
///     their sibling implementations live in the loader module this re-exports from.
/// Why:
///     callers of this module name the loader as part of the base image resolution API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { type BaseImageLoader, FixedBaseImageLoader, HostBaseImageLoader } from './fuzz-command-base-image-loader.ts';
/// ```
pub use crate::fuzz_command_base_image_loader::{
    BaseImageLoader,
    FixedBaseImageLoader,
    HostBaseImageLoader,
};

/// What:
///  `BaseImageResolution` is the chosen CachyOS reference and why it was chosen.
/// Why:
///  The campaign prints the reason beside the image and the ID of the local copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BaseImageResolution = { image: string; kind: BaseImageKind; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BaseImageResolution {
    /// Resolved image reference with its latest tag.
    pub image: String,
    /// Which CachyOS or Alpine family the reference belongs to.
    pub kind: String,
    /// Sentence explaining the choice.
    pub reason: String,
}

/// What:
///  `FuzzBaseImage` is the resolved image,
///  its local copy ID and the build arguments that hand it to a Containerfile.
/// Why:
///  The build and run images share one base resolution and one inspected copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FuzzBaseImage = { image: string; id: string; buildArguments: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuzzBaseImage {
    /// Resolved image reference.
    pub image: String,
    /// Local copy ID without the `sha256:` prefix.
    pub id: String,
    /// Build arguments passed to every `podman build`.
    pub build_arguments: Vec<String>,
}

/// What:
///  Pick the CachyOS image for the highest loader-supported CPU level.
/// Why:
///  The resolver's level choice and reason are shared with tests and the manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function detectCachyosLevel(loaderOutput: string): { level: CachyosLevel; reason: string }
/// ```
fn cachyos_resolution(
    image: &str,
    kind: &str,
    reason: &str,
) -> BaseImageResolution {
    return BaseImageResolution {
        image: String::from(image),
        kind: String::from(kind),
        reason: String::from(reason),
    };
}

/// What:
///  pick the CachyOS image for the highest x86-64 level the loader's `--help` output reports as supported,
///  and answer that image,
///  its family word and the sentence naming the chosen level.
/// Why:
///  the resolver's level choice and reason are shared with tests and the manifest,
///  and a loader output with no supported line answers the level-one image with its reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const supported = loaderOutput.split('\n').filter((l) => l.startsWith(LEVEL_LINE_PREFIX) && l.endsWith(SUPPORTED_SUFFIX));
/// return supported.includes('x86-64-v4') ? v4 : supported.includes('x86-64-v3') ? v3 : v2;
/// ```
pub fn detect_cachyos_level(loader_output: &str) -> BaseImageResolution {
    let mut level_lines: Vec<&str> = Vec::<&str>::new();
    for line in loader_output.split('\n') {
        let trimmed: &str = line.trim();
        if trimmed.starts_with(LEVEL_LINE_PREFIX) {
            level_lines.push(trimmed);
        }
    }
    let mut supported: Vec<&str> = Vec::<&str>::new();
    for line in &level_lines {
        if let Some(level_name) = line.strip_suffix(SUPPORTED_SUFFIX) {
            supported.push(level_name);
        }
    }
    if supported.contains(&"x86-64-v4") {
        return cachyos_resolution(
            CACHYOS_IMAGE_V4,
            "cachyos-v4",
            "the loader reports x86-64-v4 (supported, searched)",
        );
    }
    if supported.contains(&"x86-64-v3") {
        return cachyos_resolution(
            CACHYOS_IMAGE_V3,
            "cachyos-v3",
            "the loader reports x86-64-v3 (supported, searched) and not x86-64-v4",
        );
    }
    if !level_lines.is_empty() {
        return cachyos_resolution(
            CACHYOS_IMAGE_PLAIN,
            "cachyos",
            "the loader lists x86-64 levels but reports neither v4 nor v3 as supported and searched",
        );
    }
    return cachyos_resolution(
        CACHYOS_IMAGE_PLAIN,
        "cachyos",
        "the loader printed no x86-64 level lines",
    );
}

/// What:
///  Resolve the base image for one host architecture and loader report.
/// Why:
///  The fuzz campaign calls it with `alpineVariant: false` and refuses non-x64 hosts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveBaseImage({ imageName, alpineVariant, arch, readLoader }): Promise<BaseImageResolution>
/// ```
pub fn resolve_base_image(
    runtime: &mut FuzzCommandRuntime<'_>,
    image_name: &str,
    arch: &str,
    alpine_variant: bool,
    loader: &dyn BaseImageLoader,
) -> Result<BaseImageResolution, FuzzCommandError> {
    if arch != "x64" {
        if !alpine_variant {
            return Err(FuzzCommandError::Named {
                name: String::from("NoAlpineVariantError"),
                message: format!(
                    "Cannot build \"{image_name}\" on a \"{arch}\" host: CachyOS publishes images for x86-64 only, and \"{image_name}\" has no Alpine variant to fall back to. Build it on an x86-64 host, or write an Alpine variant of \"{image_name}\" and resolve its base image with alpineVariant set to true."
                ),
            });
        }
        return Ok(BaseImageResolution {
            image: String::from(ALPINE_IMAGE),
            kind: String::from("alpine"),
            reason: format!("arch \"{arch}\" is not x64 and CachyOS publishes x86-64 images only"),
        });
    }
    return match loader.read_loader_report(runtime) {
        Err(missing) => Ok(BaseImageResolution {
            image: String::from(CACHYOS_IMAGE_PLAIN),
            kind: String::from("cachyos"),
            reason: format!("no glibc loader ran, so the CPU level is unknown ({missing})"),
        }),
        Ok(report) => Ok(detect_cachyos_level(report.as_str())),
    };
}

/// What:
///  The answer of one base image pull.
/// Why:
///  A pull stopped at its deadline and a refused pull produce different refusal sentences
///  while both allow continuing from a local copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BaseImagePull = { endedAtItsDeadline: boolean; status?: number; stderr: string };
/// ```
struct BaseImagePull {
    /// Whether the pull deadline stopped the command.
    ended_at_deadline: bool,
    /// Exit code when the pull answered by itself.
    status: Option<i32>,
    /// Standard error captured from the pull.
    stderr: String,
}

/// What:
///  Pull the resolved base image under its measured deadline.
/// Why:
///  A quiet pull asks the registry for the tag's newer copy without downloading an identical one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pullBaseImage({ image }): Promise<BaseImagePull>
/// ```
fn pull_base_image(
    runtime: &mut FuzzCommandRuntime<'_>,
    image: &str,
) -> Result<BaseImagePull, FuzzCommandError> {
    let arguments: Vec<String> = vec![
        String::from("pull"),
        String::from("--quiet"),
        String::from("--policy=newer"),
        String::from(image),
    ];
    let outcome = run_command(
        runtime,
        "podman",
        arguments.as_slice(),
        CaptureMode::Capture,
        true,
        Duration::from_millis(BASE_IMAGE_PULL_DEADLINE_MILLISECONDS),
    );
    return match outcome {
        Ok(finished) => Ok(BaseImagePull {
            ended_at_deadline: false,
            status: finished.status,
            stderr: finished.stderr,
        }),
        Err(FuzzCommandError::TimedOut {
            ..
        }) => Ok(BaseImagePull {
            ended_at_deadline: true,
            status: None,
            stderr: String::new(),
        }),
        Err(error) => Err(error),
    };
}

/// What:
///  Read the ID of the local copy under its measured deadline.
/// Why:
///  A missing image answers nonzero and empty stdout,
///  which the caller turns into the no-copy refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readBaseImageId({ image }): Promise<{ endedAtItsDeadline: boolean; id: string }>
/// ```
fn read_base_image_id(
    runtime: &mut FuzzCommandRuntime<'_>,
    image: &str,
) -> Result<(bool, String), FuzzCommandError> {
    let arguments: Vec<String> = vec![
        String::from("image"),
        String::from("inspect"),
        String::from(image),
        String::from("--format"),
        String::from("{{.Id}}"),
    ];
    let outcome = run_command(
        runtime,
        "podman",
        arguments.as_slice(),
        CaptureMode::Capture,
        true,
        Duration::from_millis(BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS),
    );
    return match outcome {
        Ok(finished) => {
            let printed: String = String::from(finished.stdout.trim());
            let digits: &str = printed
                .strip_prefix(IMAGE_ID_PREFIX)
                .unwrap_or(printed.as_str());
            Ok((false, String::from(digits)))
        }
        Err(FuzzCommandError::TimedOut {
            ..
        }) => Ok((true, String::new())),
        Err(error) => Err(error),
    };
}

/// What:
///  Build the refusal sentence when no local copy exists after a pull attempt.
/// Why:
///  The sentence distinguishes a deadline from a registry refusal and keeps the pull's stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noCopySentence({ image, pulled }): string
/// ```
fn no_copy_sentence(
    image: &str,
    pulled: &BaseImagePull,
) -> String {
    if pulled.ended_at_deadline {
        return format!(
            "Pulling {image} was ended at its {BASE_IMAGE_PULL_DEADLINE_MILLISECONDS} ms deadline, and the host holds no copy to continue from."
        );
    }
    let status_text: String = match pulled.status {
        Some(code) => code.to_string(),
        None => String::from("none"),
    };
    return format!(
        "Pulling {image} failed (status {status_text}) and the host holds no copy. {}",
        pulled.stderr
    );
}

/// What:
///  Build the warning when a failed pull continues from the local copy.
/// Why:
///  A person reads that the copy may not be the registry's latest and what the pull answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function continuedOnTheHostCopySentence({ image, id, pulled }): string
/// ```
fn continued_on_host_copy_sentence(
    image: &str,
    id: &str,
    pulled: &BaseImagePull,
) -> String {
    if pulled.ended_at_deadline {
        return format!(
            "Pulling {image} was ended at its {BASE_IMAGE_PULL_DEADLINE_MILLISECONDS} ms deadline, so the campaign continues from the copy the host holds ({id}), which may not be the registry's latest."
        );
    }
    let status_text: String = match pulled.status {
        Some(code) => code.to_string(),
        None => String::from("none"),
    };
    return format!(
        "Pulling {image} failed (status {status_text}); continuing with the copy the host holds, which may not be the registry's latest. {}",
        pulled.stderr
    );
}

/// What:
///  Resolve and pull the campaign's base image and return its local copy ID.
/// Why:
///  Both fuzz images start from this one resolution and its build argument pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function fuzzBaseImage({ imageName, environment }): Promise<FuzzBaseImage>
/// ```
pub fn fuzz_base_image(
    runtime: &mut FuzzCommandRuntime<'_>,
    image_name: &str,
    loader: &dyn BaseImageLoader,
) -> Result<FuzzBaseImage, FuzzCommandError> {
    let arch: String = node_process_arch();
    let resolution: BaseImageResolution =
        resolve_base_image(runtime, image_name, arch.as_str(), false, loader)?;
    if let Some(problem) = base_image_name_problem(resolution.image.as_str()) {
        return Err(FuzzCommandError::native(format!(
            "The base image resolved for {image_name} cannot be used: {problem}."
        )));
    }
    let pulled: BaseImagePull = pull_base_image(runtime, resolution.image.as_str())?;
    let (id_ended_at_deadline, id) = read_base_image_id(runtime, resolution.image.as_str())?;
    if id_ended_at_deadline {
        return Err(FuzzCommandError::native(format!(
            "Reading the ID of {} was ended at its {BASE_IMAGE_INSPECT_DEADLINE_MILLISECONDS} ms deadline, so the campaign holds no ID to record for the base image it starts from.",
            resolution.image
        )));
    }
    if id.is_empty() {
        return Err(FuzzCommandError::native(no_copy_sentence(
            resolution.image.as_str(),
            &pulled,
        )));
    }
    if pulled.ended_at_deadline || pulled.status != Some(0) {
        let warning: String =
            continued_on_host_copy_sentence(resolution.image.as_str(), id.as_str(), &pulled);
        crate::fuzz_command_output::stderr_line(runtime.output, warning.as_str());
    }
    let line: String = format!(
        "Base image {} ({id}): {}",
        resolution.image, resolution.reason
    );
    crate::fuzz_command_output::stdout_line(runtime.output, line.as_str());
    let build_arguments: Vec<String> = vec![
        String::from("--build-arg"),
        format!("CACHYOS_IMAGE={}", resolution.image),
    ];
    return Ok(FuzzBaseImage {
        image: resolution.image,
        id,
        build_arguments,
    });
}
