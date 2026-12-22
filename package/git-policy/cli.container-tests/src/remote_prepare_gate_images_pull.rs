//! What:
//!  Pulling the CachyOS base image and reporting the local copy the host holds.
//! Why:
//!  A gate pulls the latest base this machine's CPU runs,
//!  falls back to a local copy when the registry refuses,
//!  and reads the content-addressed ID every later step starts from.
//!  Captured from `native-rented-gate-images.ts` and `native-test-base.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pullTheBase()
//! ```

/// What:
/// imports the verification command runner.
/// Why:
/// the resolver command reports failures with NativeVerificationError.
use crate::remote_prepare_gate_command::{
    GateCommandOutcome,
    GateCommandRequest,
    GateCommandRunner,
};
/// What:
/// imports the gate step deadline.
/// Why:
/// resolver,
/// pull and inspect calls have bounded waits.
use crate::remote_prepare_gate_step::RENTED_GATE_STEP_DEADLINE_MILLISECONDS;
/// What:
/// imports the verification command helpers.
/// Why:
/// resolver and local-image commands report statuses and failure sentences.
use crate::remote_prepare_verification_command::{
    run_verification_command_or_throw,
    status_text,
};
/// What:
/// imports the verification refusal type.
/// Why:
/// every pull refusal is a NativeVerificationError.
use crate::remote_prepare_verification_error::NativeVerificationError;
/// What:
/// imports the repository root lookup.
/// Why:
/// the pull resolves the CachyOS image through the repository resolver.
/// What:
/// imports repository root lookup.
/// Why:
/// the pull resolves the CachyOS image through the repository resolver.
/// What:
/// imports path spelling and writing.
/// Why:
/// command paths and warning text use these standard forms.
/// What:
/// imports path spelling.
/// Why:
/// command paths and warning text are text.
use crate::fuzz_options_paths::path_text;
/// What:
/// imports Write for warning output.
/// Why:
/// the pull warning is written to an injected sink.
use std::io::Write;
/// What:
/// imports path types.
/// Why:
/// repository root and image checks take paths.
use std::path::{Path, PathBuf};

/// What:
///  `RESOLVER_IMAGE_NAME` is the resolver error name for this package's base image.
/// Why:
///  The resolver prints a useful refusal naming this package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resolverImageName = 'git-policy-cli-native-test-base';
/// ```
const RESOLVER_IMAGE_NAME: &str = "git-policy-cli-native-test-base";

/// What:
///  `DIGEST_PREFIX` is the prefix podman prints before an image ID.
/// Why:
///  The derived tag hashes image ID digits without this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const digestPrefix = 'sha256:';
/// ```
const DIGEST_PREFIX: &str = "sha256:";

/// What:
///  `PulledCachyos` is the pulled image reference and content-addressed ID.
/// Why:
///  Every derived base starts from this pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PulledCachyos = { readonly cachyosImage: string; readonly cachyosImageId: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PulledCachyos {
    /// Image reference the pull used.
    pub cachyos_image: String,
    /// Image ID the host holds after the pull.
    pub cachyos_image_id: String,
}

/// What:
///  `resolve_cachyos_image` asks the repository resolver for this host's CachyOS image.
/// Why:
///  The base tag names the resolver's latest image and never a literal digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveCachyosImage(): Promise<string>
/// ```
fn resolve_cachyos_image(
    runner: &mut dyn GateCommandRunner,
    repository_root: &Path,
) -> Result<String, NativeVerificationError> {
    let resolver: String = path_text(
        repository_root
            .join("package/test-harness/core-matrix/src/bin/cachyos-image.ts")
            .as_path(),
    );
    let args: Vec<String> = vec![
        resolver,
        String::from("--image-name"),
        String::from(RESOLVER_IMAGE_NAME),
    ];
    let request: GateCommandRequest<'_> = GateCommandRequest {
        program: "node",
        args: args.as_slice(),
        deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
        working_directory: None,
        environment_additions: &[],
        environment_removals: &[],
    };
    let outcome: GateCommandOutcome =
        run_verification_command_or_throw(runner, &request)?;
    let image: String = crate::rented_options_javascript_text::trim_javascript_whitespace(
        outcome.stdout.as_str(),
    )
    .to_owned();
    if image.is_empty() {
        return Err(NativeVerificationError::new(
            "The CachyOS image resolver printed no image.",
        ));
    }
    return Ok(image);
}

/// What:
///  `local_image_ids` reads the content-addressed IDs the host holds for a reference.
/// Why:
///  A missing image is a normal empty answer for cache checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function localImageIds(image: string): Promise<readonly string[]>
/// ```
pub fn local_image_ids(
    runner: &mut dyn GateCommandRunner,
    image: &str,
) -> Vec<String> {
    let args: Vec<String> = vec![
        String::from("image"),
        String::from("inspect"),
        image.to_owned(),
        String::from("--format"),
        String::from("{{.Id}}"),
    ];
    let request: GateCommandRequest<'_> = GateCommandRequest {
        program: "podman",
        args: args.as_slice(),
        deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
        working_directory: None,
        environment_additions: &[],
        environment_removals: &[],
    };
    let outcome: GateCommandOutcome = runner.run_gate(&request);
    if outcome.status != 0 {
        return Vec::new();
    }
    let trimmed: &str =
        crate::rented_options_javascript_text::trim_javascript_whitespace(
            outcome.stdout.as_str(),
        );
    let id: String = match trimmed.strip_prefix(DIGEST_PREFIX) {
        Some(rest) => rest.to_owned(),
        None => trimmed.to_owned(),
    };
    return vec![id];
}

/// What:
///  `pull_the_base_with` resolves and pulls the latest CachyOS image,
///  falling back to the local copy when the pull fails.
/// Why:
///  An unreachable registry is not a verdict on the copy the host already holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pullTheBase(): Promise<PulledCachyos>
/// ```
pub fn pull_the_base_with(
    runner: &mut dyn GateCommandRunner,
    repository_root: &Path,
    warnings: &mut dyn Write,
) -> Result<PulledCachyos, NativeVerificationError> {
    let cachyos_image: String = resolve_cachyos_image(runner, repository_root)?;
    let args: Vec<String> = vec![
        String::from("pull"),
        String::from("--quiet"),
        String::from("--policy=newer"),
        cachyos_image.clone(),
    ];
    let request: GateCommandRequest<'_> = GateCommandRequest {
        program: "podman",
        args: args.as_slice(),
        deadline_milliseconds: RENTED_GATE_STEP_DEADLINE_MILLISECONDS,
        working_directory: None,
        environment_additions: &[],
        environment_removals: &[],
    };
    let pulled: GateCommandOutcome = runner.run_gate(&request);
    let ids: Vec<String> = local_image_ids(runner, cachyos_image.as_str());
    let cachyos_image_id: String = match ids.first() {
        Some(id) => id.clone(),
        None => {
            return Err(NativeVerificationError::new(format!(
                "Pulling {cachyos_image} failed (status {}) and the host holds no copy. {}",
                status_text(&pulled),
                pulled.stderr
            )));
        }
    };
    if pulled.status != 0 {
        let line: String = format!(
            "Pulling {cachyos_image} failed (status {}); continuing with the copy the host holds, which may not be the registry's latest. {}\n",
            status_text(&pulled),
            pulled.stderr
        );
        let _ = warnings.write_all(line.as_bytes());
    }
    return Ok(PulledCachyos {
        cachyos_image,
        cachyos_image_id,
    });
}

/// What:
///  `pull_the_base` pulls the base with the production plain command runner.
/// Why:
///  The gate image step starts from the machine's own pull.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pullTheBase();
/// ```
pub fn pull_the_base() -> Result<PulledCachyos, NativeVerificationError> {
    let mut runner = crate::remote_prepare_gate_command::PlainGateCommands::new();
    let root: PathBuf = crate::container_image_base_image_constants::repository_root();
    let mut warnings = std::io::stderr();
    return pull_the_base_with(&mut runner, root.as_path(), &mut warnings);
}
