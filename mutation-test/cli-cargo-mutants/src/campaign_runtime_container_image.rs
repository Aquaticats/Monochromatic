//! What:
//!  Building the campaign image and preparing its container for one pass.
//! Why:
//!  The image ID,
//!  configured user,
//!  bind mount and created command decide what the campaign container runs,
//!  and every refusal must match the captured TypeScript sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // campaign-container.ts image build, container create and manifest steps
//! ```

/// Import the existing Containerfile builder and content-addressed ID guard.
use crate::campaign_files_build::{
    campaign_containerfile,
    is_content_addressed_id,
};
/// Import the shared JSON value and object builders.
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import the shared evidence JSON writer and compact command encoder.
use crate::campaign_record_json_write::{
    evidence_json,
    stringify_compact,
};
/// Import the Node-compatible path join and JavaScript trim.
use crate::campaign_record_path::join_path;
/// Import the SHA-256 helper already used by campaign records.
use crate::campaign_record_sha256::sha256_hex;
/// Import the runtime adapter bundle and Podman call helper.
use crate::campaign_runtime_environment::{
    CampaignRuntime,
    run_podman_with,
};
/// Import the runtime failure wrapper.
use crate::campaign_runtime_error::CampaignRuntimeError;
/// Import the tool path resolver.
use crate::campaign_runtime_tool_path::resolve_installed_tool_path;
/// Import the disk-weight options record.
use crate::container_options_disk_weight_types::DiskWeightOptions;
/// Import container limit argument builders.
use crate::container_options_limits::{
    build_limit_arguments,
    run_limit_arguments,
};
/// Import the keep-id user namespace argument builder.
use crate::container_options_user::keep_id_arguments;
/// Import the shared campaign definition and manifest facts.
use crate::mutation_plan_campaign_definition::{
    CampaignDefinition,
    ManifestFacts,
};
/// Import the JavaScript-compatible output trim helper.
use monochromatic_javascript_text::trim_javascript as javascript_trim;
/// Import filesystem calls for the copied tool,
/// Containerfile and evidence records.
use std::fs;

/// What:
///  `TOOL_CONTEXT_NAME` is the file name the installed tool gets in the build context.
/// Why:
///  The Containerfile copies `cargo-mutants` from the context root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(contextPath, 'cargo-mutants')
/// ```
const TOOL_CONTEXT_NAME: &str = "cargo-mutants";

/// What:
///  `CONTAINERFILE_NAME` is the build context's Containerfile name.
/// Why:
///  Podman reads this file from the context root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(contextPath, 'Containerfile')
/// ```
const CONTAINERFILE_NAME: &str = "Containerfile";

/// What:
///  `IMAGE_ID_FILE_NAME` receives the campaign image ID from the build.
/// Why:
///  The runner reads the content-addressed ID from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(contextPath, 'image-id')
/// ```
const IMAGE_ID_FILE_NAME: &str = "image-id";

/// What:
///  `MANIFEST_FILE_NAME` is the evidence manifest written before the start.
/// Why:
///  The manifest records the image IDs,
///  tool digest,
///  container and command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(attempt.evidence, 'manifest.json')
/// ```
const MANIFEST_FILE_NAME: &str = "manifest.json";

/// What:
///  `CONTAINER_STARTED_FILE_NAME` is the marker written before every container start.
/// Why:
///  Its presence proves a start was attempted even when the manifest is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(attempt.evidence, containerStartedFile)
/// ```
const CONTAINER_STARTED_FILE_NAME: &str = "container-started.json";

/// What:
///  `IMAGE_ID_PREFIX` is the optional spelling Podman's iidfile uses before the digest.
/// Why:
///  The captured runner removes the first `sha256:` before validating the ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// .replace('sha256:', '')
/// ```
const IMAGE_ID_PREFIX: &str = "sha256:";

/// What:
///  `BuiltCampaignImage` holds the built image ID and the copied tool digest.
/// Why:
///  The manifest and container creation need both after the build command finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuiltCampaignImage = { campaignImage: string; toolSha256: string };
/// ```
pub(crate) struct BuiltCampaignImage {
    /// Full content-addressed ID of the built campaign image.
    pub campaign_image: String,
    /// SHA-256 digest of the installed cargo-mutants executable.
    pub tool_sha256: String,
}

/// What:
///  `started_container_arguments(limits)` builds the resource bounds of a created container.
/// Why:
///  The before-build hook and container creation share one exact argument list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runLimitArguments({ limits, withPidsLimit: true })
/// ```
pub(crate) fn started_container_arguments(
    limits: &crate::container_options_limits::ContainerLimits
) -> Vec<String> {
    // What: Build fresh disk weight options for this call.
    // Why:  The shared helper reads the process default when options are absent.
    let mut disk_options: DiskWeightOptions<'_> = DiskWeightOptions::default();
    // What: Return the memory,
    //  CPUs,
    //  process limit and disk weight options in order.
    // Why:  The captured container arguments keep this exact order.
    return run_limit_arguments(limits, true, &mut disk_options);
}

/// What:
///  `build_campaign_image` copies the tool,
///  writes the Containerfile and runs the Podman build.
/// Why:
///  The build context carries the tool digest and the explicit container command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toolSha256 = createHash('sha256').update(await readFile(tool)).digest('hex');
/// await copyFile(tool, join(contextPath, 'cargo-mutants'));
/// await writeFile(join(contextPath, 'Containerfile'), campaignContainerfile({ baseImage, command }));
/// await runPodman({ args: ['build', ...], capture: false, allowFailure: false });
/// ```
pub(crate) async fn build_campaign_image(
    runtime: &CampaignRuntime,
    definition: &CampaignDefinition,
    context_path: &str,
    base_image: &str,
    command: &[String],
) -> Result<BuiltCampaignImage, CampaignRuntimeError> {
    // What: Resolve and read the installed tool bytes.
    // Why:  The digest identifies the exact tool build in the manifest.
    let tool_path: String = resolve_installed_tool_path(&runtime.installed_tool_path);
    let tool_bytes: Vec<u8> = fs::read(tool_path.as_str())?;
    let tool_sha256: String = sha256_hex(tool_bytes.as_slice());
    // What: Copy the tool into the build context.
    // Why:  The Containerfile copies it over the tested image.
    let copied_tool_path: String = join_path(context_path, TOOL_CONTEXT_NAME);
    let _copied: u64 = fs::copy(tool_path.as_str(), copied_tool_path.as_str())?;
    // What: Write the Containerfile with the tested image ID and command.
    // Why:  The image layers cargo-mutants over that exact snapshot.
    let containerfile_path: String = join_path(context_path, CONTAINERFILE_NAME);
    let containerfile_text: String = campaign_containerfile(base_image, command);
    fs::write(containerfile_path.as_str(), containerfile_text)?;
    // What: Build the exact path where Podman writes the image ID.
    // Why:  The build flags name it with `--iidfile`.
    let image_id_path: String = join_path(context_path, IMAGE_ID_FILE_NAME);
    // What: Build the Podman build argument list.
    // Why:  Network,
    //  proxy,
    //  pull policy,
    //  limits,
    //  tag and context stay in captured order.
    let mut arguments: Vec<String> = vec![
        String::from("build"),
        String::from("--network=none"),
        String::from("--http-proxy=false"),
        String::from("--pull=never"),
    ];
    arguments.extend(build_limit_arguments(&definition.limits));
    arguments.push(String::from("--iidfile"));
    arguments.push(image_id_path.clone());
    arguments.push(String::from("--tag"));
    arguments.push(definition.mutation_image.clone());
    arguments.push(String::from(context_path));
    // What: Run the build without capture and require status zero.
    // Why:  A failed build ends the pass before any container exists.
    let _build_result = run_podman_with(runtime, arguments.as_slice(), false, false).await?;
    // What: Read the image ID written by the build.
    // Why:  The container uses the ID rather than the shared tag.
    let image_id_text: String = fs::read_to_string(image_id_path.as_str())?;
    let trimmed_id: &str = javascript_trim(image_id_text.as_str());
    let campaign_image: String = trimmed_id.replacen(IMAGE_ID_PREFIX, "", 1);
    // What: Require a full lowercase content-addressed ID.
    // Why:  A short ID cannot bind the campaign to one snapshot.
    if !is_content_addressed_id(campaign_image.as_str()) {
        return Err(CampaignRuntimeError::tooling(
            "The campaign image build did not report a full content-addressed image ID.",
        ));
    }
    return Ok(BuiltCampaignImage {
        campaign_image,
        tool_sha256,
    });
}

/// What:
///  `create_campaign_container` inspects the image user,
///  removes an orphan and creates the named container.
/// Why:
///  The bind mount belongs to the host user and the orphan name keeps one container per pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const imageUser = (await runPodman({ args: ['image', 'inspect', campaignImage, '--format', '{{.Config.User}}'], ... })).stdout;
/// await runPodman({ args: ['rm', '--force', '--ignore', containerName], ... });
/// return (await runPodman({ args: ['create', '--name', containerName, ...], ... })).stdout.trim();
/// ```
pub(crate) async fn create_campaign_container(
    runtime: &CampaignRuntime,
    definition: &CampaignDefinition,
    report_directory: &str,
    campaign_image: &str,
    command: &[String],
    container_name: &str,
) -> Result<String, CampaignRuntimeError> {
    // What: Read the image's configured user as raw stdout.
    // Why:  Keep-id maps numeric users and skips named users.
    let user_arguments: Vec<String> = vec![
        String::from("image"),
        String::from("inspect"),
        String::from(campaign_image),
        String::from("--format"),
        String::from("{{.Config.User}}"),
    ];
    let image_user = run_podman_with(runtime, user_arguments.as_slice(), true, false).await?;
    // What: Remove any container left under this pass's name.
    // Why:  A killed run cannot leave an orphan that blocks creation.
    let orphan_arguments: Vec<String> = vec![
        String::from("rm"),
        String::from("--force"),
        String::from("--ignore"),
        String::from(container_name),
    ];
    let _removed_orphan =
        run_podman_with(runtime, orphan_arguments.as_slice(), true, false).await?;
    // What: Build the container creation arguments in captured order.
    // Why:  The created command,
    //  bind mount and limits define what the pass runs.
    let mut arguments: Vec<String> = vec![
        String::from("create"),
        String::from("--name"),
        String::from(container_name),
        String::from("--init"),
        String::from("--network=none"),
    ];
    arguments.extend(keep_id_arguments(image_user.stdout.as_str()));
    arguments.push(String::from("--volume"));
    arguments.push(format!(
        "{report_directory}:{}:z",
        definition.container_report
    ));
    arguments.extend(started_container_arguments(&definition.limits));
    arguments.push(String::from(campaign_image));
    for argument in command {
        arguments.push(argument.clone());
    }
    // What: Create the container and read its captured stdout ID.
    // Why:  Validation and cleanup use the exact reported ID.
    let created = run_podman_with(runtime, arguments.as_slice(), true, false).await?;
    return Ok(String::from(javascript_trim(created.stdout.as_str())));
}

/// What:
///  `verify_created_command` checks the container's configured command against this campaign's.
/// Why:
///  A concurrent build with another default command must never decide what this campaign runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const created = (await runPodman({ args: ['container', 'inspect', container.id, '--format', '{{json .Config.Cmd}}'], ... })).stdout.trim();
/// if (created !== JSON.stringify(command)) throw new CargoMutantsToolingError(`The created container would run ${created}, not this campaign's command.`);
/// ```
pub(crate) async fn verify_created_command(
    runtime: &CampaignRuntime,
    container_id: &str,
    command: &[String],
) -> Result<(), CampaignRuntimeError> {
    // What: Inspect the created container's command as compact JSON.
    // Why:  The TypeScript compares the exact JSON spelling.
    let arguments: Vec<String> = vec![
        String::from("container"),
        String::from("inspect"),
        String::from(container_id),
        String::from("--format"),
        String::from("{{json .Config.Cmd}}"),
    ];
    let inspected = run_podman_with(runtime, arguments.as_slice(), true, false).await?;
    let created: &str = javascript_trim(inspected.stdout.as_str());
    // What: Render this campaign's command as compact JSON.
    // Why:  The comparison also fixes argument order and quoting.
    let expected: String = stringify_compact(&JsValue::strings(command));
    // What: Refuse a mismatch with the exact captured sentence.
    // Why:  The created container would run another command.
    if created != expected {
        return Err(CampaignRuntimeError::tooling(format!(
            "The created container would run {created}, not this campaign's command."
        )));
    }
    return Ok(());
}

/// What:
///  `write_manifest_record` writes the product's manifest facts as `manifest.json`.
/// Why:
///  The evidence records what image,
///  tool and container this pass used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(attempt.evidence, 'manifest.json'), evidenceJson(definition.manifest(facts)));
/// ```
pub(crate) fn write_manifest_record(
    definition: &CampaignDefinition,
    evidence: &str,
    facts: &ManifestFacts,
) -> Result<(), CampaignRuntimeError> {
    // What: Ask the product hook for the manifest record when one is present.
    // Why:  The fixture product returns the facts unchanged;
    //  absent hooks fall back to the same facts.
    let record: JsValue = match definition.hooks.as_ref() {
        Some(hooks) => hooks.manifest(facts),
        None => facts.to_js_value(),
    };
    // What: Write the pretty evidence JSON with one trailing newline.
    // Why:  Captured manifest bytes are compared exactly.
    let manifest_path: String = join_path(evidence, MANIFEST_FILE_NAME);
    let text: String = evidence_json(&record);
    fs::write(manifest_path.as_str(), text)?;
    return Ok(());
}

/// What:
///  `write_start_marker` writes `container-started.json` before the start call.
/// Why:
///  The marker records that a start was attempted even if the run is killed during it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(attempt.evidence, containerStartedFile), evidenceJson({ container: container.id }));
/// ```
pub(crate) fn write_start_marker(
    evidence: &str,
    container_id: &str,
) -> Result<(), CampaignRuntimeError> {
    // What: Build the ordered marker record.
    // Why:  Its only field names the created container.
    let mut record: JsObject = JsObject::new();
    record.set(String::from("container"), JsValue::string(container_id));
    // What: Write the evidence JSON text.
    // Why:  The marker ends with one newline like the other evidence files.
    let marker_path: String = join_path(evidence, CONTAINER_STARTED_FILE_NAME);
    let text: String = evidence_json(&JsValue::object(record));
    fs::write(marker_path.as_str(), text)?;
    return Ok(());
}

/// What:
///  `remove_created_container` removes the created container and requires success.
/// Why:
///  The disposable container is removed on every ending after creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runPodman({ args: ['rm', '--force', containerId], capture: true, allowFailure: false });
/// ```
pub(crate) async fn remove_created_container(
    runtime: &CampaignRuntime,
    container_id: &str,
) -> Result<(), CampaignRuntimeError> {
    // What: Build the forced removal call for the captured ID.
    // Why:  A short or full ID is removed exactly as created.
    let arguments: Vec<String> = vec![
        String::from("rm"),
        String::from("--force"),
        String::from(container_id),
    ];
    // What: Require the removal to exit zero.
    // Why:  A leftover container would block the next pass.
    let _removed = run_podman_with(runtime, arguments.as_slice(), true, false).await?;
    return Ok(());
}
