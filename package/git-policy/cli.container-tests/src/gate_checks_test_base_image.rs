//! What:
//!  Derived test base image tags,
//!  pull,
//!  inspect,
//!  build and reuse decisions.
//! Why:
//!  Each run pulls the newest CachyOS latest tag once,
//!  names a derived base after that ID,
//!  the Containerfile text and build arguments,
//!  and builds only when the host holds no such image.
//!  Captured from `package/git-policy/cli/bin/native-test-base-the-base-image.ts`
//!  and `package/git-policy/cli/bin/native-test-base.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { localImageIds, pullCachyosLatest, testBaseTag } from './native-test-base-the-base-image.ts';
//! // import { buildDerivedImage, ensureDerivedImage } from './native-test-base.ts';
//! ```

/// Import ordered maps for the build environment.
use std::collections::BTreeMap;
/// Import the path type for Containerfile locations.
use std::path::Path;

/// Import the shared wrapper writer path,
/// arguments and mount builder.
///
/// What:
///     `wrapper_program_path` names the owner's bin,
///     `wrapper_program_arguments` builds the command line that writes the wrapper into the build context,
///     `WRAPPER_PROGRAM_NAME` is the program word
///     and `add_shared_wrapper_mount` turns the writer's answer into the mount pair;
///     their sibling copying the wrapper script text into Rust would give the behaviour a second owner.
/// Why:
///     every derived base build mounts the shared `pacman` mirror-retry wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addSharedWrapperMount, wrapperProgramArguments } from './pacman-mirror-retry-wrapper-mount.ts';
/// ```
use crate::pacman_mirror_retry_wrapper_mount::{
    WRAPPER_PROGRAM_NAME,
    add_shared_wrapper_mount,
    wrapper_program_arguments,
};
/// Import the shared container limit type and its build bounds.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
};

/// Import the existing content-addressed tag computation.
use crate::container_image_base_image::{
    TestBaseTagInput,
    test_base_tag,
};
/// Import the base image constants shared by the existing modules.
use crate::container_image_base_image_constants::{
    PODMAN_BUILD_TEMP_DIRECTORY,
    browserslist_data_download_path,
    gate_containerfile_path,
};
/// Import the verification refusal type.
use crate::gate_checks_error::NativeVerificationError;
/// Import the layers,
/// request type and path layout.
use crate::gate_checks_test_base_layers::{
    BuildContext,
    TestBaseCommandOutcome,
    TestBaseCommandRequest,
    TestBaseError,
    TestBaseLayers,
    TestBaseLocations,
    run_command_checked,
};
/// Import JavaScript trimming for command answers.
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;

/// The CachyOS image a pull left on the host.
///
/// What:
///  `PulledCachyos` owns the image reference and its content-addressed ID;
///  its sibling a tuple would hide which string is the tag and which is the ID.
/// Why:
///  derived bases and printed lines name both values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PulledCachyos = { cachyosImage: string; cachyosImageId: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PulledCachyos {
    /// CachyOS image reference the pull used.
    pub cachyos_image: String,
    /// Content-addressed ID of the image the host holds.
    pub cachyos_image_id: String,
}

/// A derived base image and how it was reached.
///
/// What:
///  `TestBase` owns the derived image ID,
///  tag and built flag beside the source image's own fields;
///  its sibling two nested structs would make callers unpack twice.
/// Why:
///  every gate stage starts from the ID while logs name the tag and source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestBase = PulledCachyos & { id: string; tag: string; built: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestBase {
    /// Content-addressed ID of the derived base image.
    pub id: String,
    /// Tag naming the pulled image,
    /// Containerfile text and build arguments.
    pub tag: String,
    /// Whether this run built the derived base.
    pub built: bool,
    /// CachyOS image reference the pull used.
    pub cachyos_image: String,
    /// Content-addressed ID of the CachyOS image.
    pub cachyos_image_id: String,
}

/// The name the resolver reports in its error for this package's image.
const RESOLVER_IMAGE_NAME: &str = "git-policy-cli-native-test-base";
/// Prefix of an image ID printed by `podman image inspect`.
const DIGEST_PREFIX: &str = "sha256:";
/// Prefix of one derived image's empty build context folder.
const BUILD_CONTEXT_PREFIX: &str = "monochromatic-git-policy-cli-base-";

/// The environment `podman build` runs with.
///
/// What:
///  copies this process's environment and sets `TMPDIR` to `/dev/shm`;
///  its sibling the untouched process environment would put buildah's overlay on an overlay root.
/// Why:
///  the measured failure is recorded in the troubleshooting note for podman build contexts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function podmanBuildEnvironment(): NodeJS.ProcessEnv {
///   return { ...process.env, TMPDIR: PODMAN_BUILD_TEMP_DIRECTORY };
/// }
/// ```
fn podman_build_environment() -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in std::env::vars() {
        environment.insert(name, value);
    }
    environment.insert(
        String::from("TMPDIR"),
        String::from(PODMAN_BUILD_TEMP_DIRECTORY),
    );
    return environment;
}

/// The status text Node prints for an optional status.
fn status_text(status: Option<i32>) -> String {
    return match status {
        Some(code) => code.to_string(),
        None => String::from("none"),
    };
}

/// Ask the repository resolver which CachyOS image this host's CPU runs.
///
/// What:
///  runs the resolver with `--image-name`,
///  trims its output and refuses an empty answer.
/// Why:
///  the base image must be the image the resolver chose for this CPU.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function resolveCachyosImage(): Promise<string> {
///   const resolved = await runCommand({ command: 'node', args: [resolverPath, '--image-name', resolverImageName], capture: true });
///   const image = resolved.stdout.trim();
///   if (image === '') throw new NativeVerificationError('The CachyOS image resolver printed no image.');
///   return image;
/// }
/// ```
pub fn resolve_cachyos_image<L: TestBaseLayers + ?Sized>(
    locations: &TestBaseLocations,
    layers: &L,
) -> Result<String, TestBaseError> {
    let resolver_text: String = locations.resolver_path().to_string_lossy().into_owned();
    let request = TestBaseCommandRequest {
        program: String::from("node"),
        args: vec![
            resolver_text,
            String::from("--image-name"),
            String::from(RESOLVER_IMAGE_NAME),
        ],
        capture: true,
        environment: None,
        deadline_milliseconds: None,
    };
    let resolved: TestBaseCommandOutcome = run_command_checked(layers, &request, false)?;
    let image: String = String::from(javascript_trimmed(resolved.stdout.as_str()));
    if image.is_empty() {
        return Err(TestBaseError::Verification(NativeVerificationError::new(
            "The CachyOS image resolver printed no image.",
        )));
    }
    return Ok(image);
}

/// Read the content-addressed ID of an image held on the host.
///
/// What:
///  inspects the image and strips one `sha256:` prefix from the trimmed ID;
///  a nonzero inspect answers an empty list,
///  and a successful inspect with empty output answers one empty ID text as the TypeScript does.
/// Why:
///  a missing image is a normal answer here and means the derived base must be built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function localImageIds(image: string): Promise<readonly string[]> {
///   const inspected = await runCommand({ command: 'podman', args: ['image', 'inspect', image, '--format', '{{.Id}}'], capture: true, allowFailure: true });
///   if (inspected.status !== 0) return [];
///   const id = inspected.stdout.trim();
///   return [id.startsWith('sha256:') ? id.slice(7) : id];
/// }
/// ```
pub fn local_image_ids<L: TestBaseLayers + ?Sized>(
    image: &str,
    layers: &L,
) -> Result<Vec<String>, TestBaseError> {
    let request = TestBaseCommandRequest {
        program: String::from("podman"),
        args: vec![
            String::from("image"),
            String::from("inspect"),
            String::from(image),
            String::from("--format"),
            String::from("{{.Id}}"),
        ],
        capture: true,
        environment: None,
        deadline_milliseconds: None,
    };
    let inspected: TestBaseCommandOutcome = run_command_checked(layers, &request, true)?;
    if inspected.status != Some(0) {
        return Ok(Vec::new());
    }
    let trimmed_id: String = String::from(javascript_trimmed(inspected.stdout.as_str()));
    let id_text: String = match trimmed_id.strip_prefix(DIGEST_PREFIX) {
        Some(digits) => String::from(digits),
        None => trimmed_id,
    };
    return Ok(vec![id_text]);
}

/// Pull the `latest` tag and report which image the host holds.
///
/// What:
///  resolves the image,
///  pulls with `--policy=newer`,
///  reads the local ID,
///  refuses when the pull failed and no copy exists,
///  and warns when a failed pull leaves an earlier copy in use.
/// Why:
///  a gate that cannot reach the registry still runs on the copy the host holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function pullCachyosLatest(): Promise<PulledCachyos> {
///   const cachyosImage = await resolveCachyosImage();
///   const pulled = await runCommand({ command: 'podman', args: ['pull', '--quiet', '--policy=newer', cachyosImage], capture: true, allowFailure: true });
///   const [cachyosImageId] = await localImageIds(cachyosImage);
///   if (cachyosImageId === undefined)
///     throw new NativeVerificationError(`Pulling ${cachyosImage} failed (status ${...}) and the host holds no copy. ${pulled.stderr}`);
///   if (pulled.status !== 0)
///     console.warn(`Pulling ${cachyosImage} failed (status ${...}); continuing with the copy the host holds, ... ${pulled.stderr}`);
///   return { cachyosImage, cachyosImageId };
/// }
/// ```
pub fn pull_cachyos_latest<L: TestBaseLayers + ?Sized>(
    locations: &TestBaseLocations,
    layers: &L,
    warn: &mut dyn FnMut(&str),
) -> Result<PulledCachyos, TestBaseError> {
    let image: String = resolve_cachyos_image(locations, layers)?;
    let request = TestBaseCommandRequest {
        program: String::from("podman"),
        args: vec![
            String::from("pull"),
            String::from("--quiet"),
            String::from("--policy=newer"),
            image.clone(),
        ],
        capture: true,
        environment: None,
        deadline_milliseconds: None,
    };
    let pulled: TestBaseCommandOutcome = run_command_checked(layers, &request, true)?;
    let ids: Vec<String> = local_image_ids(image.as_str(), layers)?;
    let first_id: Option<&String> = ids.first();
    let pulled_status: String = status_text(pulled.status);
    match first_id {
        None => {
            return Err(TestBaseError::Verification(NativeVerificationError::new(
                format!(
                    "Pulling {image} failed (status {pulled_status}) and the host holds no copy. {}",
                    pulled.stderr
                ),
            )));
        }
        Some(existing_id) => {
            if pulled.status != Some(0) {
                warn(format!(
                    "Pulling {image} failed (status {pulled_status}); continuing with the copy the host holds, which may not be the registry's latest. {}",
                    pulled.stderr
                ).as_str());
            }
            return Ok(PulledCachyos {
                cachyos_image: image,
                cachyos_image_id: existing_id.clone(),
            });
        }
    }
}

/// The `--network=host` word the base image build takes when the environment asks for it.
/// Runs on a runner whose container bridge cannot reach the package mirrors ask for it.
pub fn build_host_network_argument_from_environment() -> Vec<String> {
    if std::env::var("GATE_BUILD_NETWORK_HOST").as_deref() == Ok("1") {
        return vec![String::from("--network=host")];
    }
    return Vec::new();
}

/// Build one derived base image on the pulled CachyOS image.
///
/// What:
///  creates an empty disposable context,
///  starts `podman build --pull=never` with the CachyOS base argument,
///  every build argument and the build limits,
///  using the `/dev/shm` temporary directory environment.
/// Why:
///  every later gate step stays offline and cached on the derived base image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function buildDerivedImage({ tag, containerfilePath, cachyosImage, limits, buildArguments }) {
///   await using context = await createNativeContext({ prefix: 'monochromatic-git-policy-cli-base-' });
///   await runCommand({ command: 'podman', args: ['build', '--pull=never', '--build-arg', `CACHYOS_IMAGE=${cachyosImage}`, ...], env: podmanBuildEnvironment() });
/// }
/// ```
pub fn build_derived_image<L: TestBaseLayers + ?Sized>(
    tag: &str,
    containerfile_path: &Path,
    cachyos_image: &str,
    limits: &ContainerLimits,
    build_arguments: &[String],
    wrapper_program: &Path,
    layers: &L,
) -> Result<(), TestBaseError> {
    // The empty build context removed when this function returns.
    let context: BuildContext = layers.create_build_context(BUILD_CONTEXT_PREFIX)?;
    // What: `wrapper_arguments` is the complete argument array of the owner's wrapper writer.
    // Why:  the writer places the wrapper file inside the disposable build context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperArguments = [wrapperProgram, '--directory', context.path];
    // ```
    let wrapper_arguments: Vec<String> = wrapper_program_arguments(wrapper_program, context.path());
    // What: `wrapper_request` asks the owner's program to write the wrapper file.
    // Why:  the build needs a host file to mount over `/usr/local/bin/pacman`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperOutcome = await runCommand({ command: 'node', args: wrapperArguments, capture: true });
    // ```
    let wrapper_request = TestBaseCommandRequest {
        program: String::from(WRAPPER_PROGRAM_NAME),
        args: wrapper_arguments,
        capture: true,
        environment: None,
        deadline_milliseconds: None,
    };
    // What: `wrapper_outcome` holds the two owner name lines the mount is built from.
    // Why:  its nonzero status is the step's refusal through the shared checked runner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wrapperOutcome = await runCommandChecked({ request: wrapperRequest });
    // ```
    let wrapper_outcome: TestBaseCommandOutcome =
        run_command_checked(layers, &wrapper_request, false)?;
    // The complete podman build argument array.
    let mut argument_words: Vec<String> = vec![String::from("build"), String::from("--pull=never")];
    argument_words.extend(build_host_network_argument_from_environment());
    argument_words.extend([
        String::from("--build-arg"),
        format!("CACHYOS_IMAGE={cachyos_image}"),
    ]);
    for argument in build_arguments {
        argument_words.push(String::from("--build-arg"));
        argument_words.push(argument.clone());
    }
    argument_words.extend(build_limit_arguments(limits));
    argument_words.push(String::from("--tag"));
    argument_words.push(String::from(tag));
    argument_words.push(String::from("--file"));
    argument_words.push(containerfile_path.to_string_lossy().into_owned());
    argument_words.push(context.path().to_string_lossy().into_owned());
    // What: `mounted` places the shared wrapper mount before the tag option.
    // Why:  the build runs the owner's wrapper ahead of `/usr/bin/pacman` for every package manager step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounted = addSharedWrapperMount(argumentWords, wrapperOutcome.stdout, context.path);
    // ```
    let mounted: Result<(), String> = add_shared_wrapper_mount(
        &mut argument_words,
        wrapper_outcome.stdout.as_str(),
        context.path(),
    );
    // What: `Err(message)` stops with the verification refusal naming the malformed writer answer.
    // Why:  a build without the mount would still run pacman and fail on a bad mirror.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mounted.error) throw new NativeVerificationError(mounted.error);
    // ```
    if let Err(message) = mounted {
        return Err(TestBaseError::Verification(NativeVerificationError::new(
            message,
        )));
    }
    let request = TestBaseCommandRequest {
        program: String::from("podman"),
        args: argument_words,
        capture: false,
        environment: Some(podman_build_environment()),
        deadline_milliseconds: None,
    };
    let _built: TestBaseCommandOutcome = run_command_checked(layers, &request, false)?;
    return Ok(());
}

/// What one derived image decision needs.
///
/// What:
///  `EnsureDerivedImageInput` borrows the repository name,
///  Containerfile path,
///  pulled source,
///  limits and build arguments;
///  its sibling positional arguments would let a caller swap the tag source with the limits.
/// Why:
///  both gate and end-to-end bases share the same ensure logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EnsureDerivedImageInput = {
///   repository: string; containerfilePath: string; source: PulledCachyos;
///   limits: ContainerLimits; buildArguments: readonly string[];
/// };
/// ```
#[derive(Debug)]
pub struct EnsureDerivedImageInput<'a> {
    /// Image repository of the derived image.
    pub repository: &'a str,
    /// Containerfile the derived image is built from.
    pub containerfile_path: &'a Path,
    /// The CachyOS image the derived image starts from.
    pub source: &'a PulledCachyos,
    /// Limits of a build,
    /// when one is needed.
    pub limits: &'a ContainerLimits,
    /// `NAME=value` arguments the build is given.
    pub build_arguments: &'a [String],
    /// The shared wrapper writer program every derived base build mounts.
    pub pacman_mirror_retry_wrapper_program: &'a Path,
}

/// Make sure the derived image for one pulled CachyOS image exists.
///
/// What:
///  reads the Containerfile,
///  computes the content-addressed tag,
///  returns an existing local image without building,
///  and otherwise builds and inspects the new image.
/// Why:
///  unchanged inputs reuse one derived base while a changed input builds another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ensureDerivedImage({ repository, containerfilePath, source, limits, buildArguments }): Promise<TestBase> { ... }
/// ```
pub fn ensure_derived_image<L: TestBaseLayers + ?Sized>(
    input: &EnsureDerivedImageInput<'_>,
    layers: &L,
) -> Result<TestBase, TestBaseError> {
    // The Containerfile text whose hash and command line name the derived base.
    let containerfile_text: String = std::fs::read_to_string(input.containerfile_path)?;
    let build_arguments_text: String = input.build_arguments.join("\n");
    let tag: String = test_base_tag(&TestBaseTagInput {
        repository: input.repository,
        cachyos_image_id: input.source.cachyos_image_id.as_str(),
        containerfile_text: containerfile_text.as_str(),
        build_arguments_text: build_arguments_text.as_str(),
    });
    // An image an earlier run built for these inputs, when the host holds one.
    let existing_ids: Vec<String> = local_image_ids(tag.as_str(), layers)?;
    if let Some(existing_id) = existing_ids.into_iter().next() {
        return Ok(TestBase {
            id: existing_id,
            tag,
            built: false,
            cachyos_image: input.source.cachyos_image.clone(),
            cachyos_image_id: input.source.cachyos_image_id.clone(),
        });
    }
    build_derived_image(
        tag.as_str(),
        input.containerfile_path,
        input.source.cachyos_image.as_str(),
        input.limits,
        input.build_arguments,
        input.pacman_mirror_retry_wrapper_program,
        layers,
    )?;
    // The ID of the image just built.
    let built_ids: Vec<String> = local_image_ids(tag.as_str(), layers)?;
    match built_ids.into_iter().next() {
        Some(built_id) => {
            return Ok(TestBase {
                id: built_id,
                tag,
                built: true,
                cachyos_image: input.source.cachyos_image.clone(),
                cachyos_image_id: input.source.cachyos_image_id.clone(),
            });
        }
        None => {
            return Err(TestBaseError::Verification(NativeVerificationError::new(
                format!("The build of {tag} finished but the host holds no such image."),
            )));
        }
    }
}

/// The gate base image's repository name.
///
/// What:
///  borrows the constant from the existing base image constants module.
/// Why:
///  the tag and inspect calls need one repository word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateRepository = 'localhost/git-policy-native-test-base';
/// ```
pub use crate::container_image_base_image_constants::GATE_REPOSITORY;

/// The end-to-end base image's repository name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endToEndRepository = 'localhost/cli-git-concurrent-e2e';
/// ```
pub use crate::container_image_base_image_constants::END_TO_END_REPOSITORY;

/// The gate base Containerfile path in the repository.
///
/// What:
///  calls the existing constant module's helper.
/// Why:
///  tests and the default layout read the same path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// gateContainerfilePath;
/// ```
pub fn repository_gate_containerfile_path() -> std::path::PathBuf {
    return gate_containerfile_path();
}

/// The browserslist download program path in the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// browserslistDataDownloadPath;
/// ```
pub fn repository_browserslist_data_download_path() -> std::path::PathBuf {
    return browserslist_data_download_path();
}

/// Sidecar controls for the image pull and build cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test-base.json pull and build cases.
/// ```
#[cfg(test)]
#[path = "gate_checks_test_base_image_tests.rs"]
mod tests;
