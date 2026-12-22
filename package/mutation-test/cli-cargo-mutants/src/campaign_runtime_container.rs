//! What:
//!  Running one campaign pass container over a prepared attempt.
//! Why:
//!  The pass builds the campaign image,
//!  creates and verifies one container,
//!  records its manifest and start marker,
//!  starts it attached and removes it on every ending.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { executePass, installedToolPath } from './campaign-container.ts';
//! ```

/// Import the content-addressed ID guard.
use crate::campaign_files_build::is_content_addressed_id;
/// Import the image build and container preparation helpers.
use crate::campaign_runtime_container_image::{
    build_campaign_image,
    create_campaign_container,
    remove_created_container,
    started_container_arguments,
    verify_created_command,
    write_manifest_record,
    write_start_marker,
};
/// Import the runtime adapter bundle.
use crate::campaign_runtime_environment::CampaignRuntime;
/// Import the runtime failure wrapper.
use crate::campaign_runtime_error::CampaignRuntimeError;
/// Import the attached start with signal handling.
use crate::campaign_runtime_signals::start_attached_with;
/// Import the before-build context and manifest facts records.
use crate::mutation_plan_campaign_definition::{
    BeforeBuildContext,
    ManifestFacts,
};
/// Import the pass request record.
use crate::mutation_plan_campaign_pass_one::PassRunRequest;
/// Import the captured container result shape.
use crate::mutation_units_command::CapturedResult;

/// Re-export the installed tool path entry points beside the container pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { installedToolPath } from './campaign-container.ts';
/// ```
pub use crate::campaign_runtime_tool_path::{
    installed_tool_path,
    installed_tool_path_from,
};

/// What:
///  `execute_pass` builds the campaign image and runs one prepared container pass.
///       It receives the product definition,
///  attempt paths and command through the existing pass request and uses the runtime adapters.
/// Why:
///  One implementation serves one-pass and both two-pass campaign passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await executePass({ definition, contextPath, baseImage, baselineProof, command, attempt, containerName, pass });
/// ```
pub async fn execute_pass(
    request: &PassRunRequest<'_>,
    runtime: &CampaignRuntime,
) -> Result<CapturedResult, CampaignRuntimeError> {
    // What: Ask the product hook to prepare before the campaign image build.
    // Why:  The hook sees the tested image ID,
    //  build context,
    //  evidence and seeded mutant count.
    if let Some(hooks) = request.definition.hooks.as_ref() {
        // What: Build the container argument list the hook receives.
        // Why:  It carries init,
        //  no network and the memory,
        //  CPU,
        //  process and disk bounds.
        let mut container_arguments: Vec<String> =
            vec![String::from("--init"), String::from("--network=none")];
        container_arguments.extend(started_container_arguments(&request.definition.limits));
        // What: Build the typed before-build context.
        // Why:  The hook receives owned text copied from the request.
        let context: BeforeBuildContext = BeforeBuildContext {
            base_image: String::from(request.base_image),
            container_arguments,
            context_path: String::from(request.context_path),
            evidence: String::from(request.evidence),
            scored_mutants: request.seeded_mutants,
        };
        // What: Await the product hook and map its refusal.
        // Why:  A hook failure stops the pass before any build call.
        if let Err(message) = hooks.before_build(&context).await {
            return Err(CampaignRuntimeError::tooling(message));
        }
    }
    // What: Copy the tool and build the campaign image.
    // Why:  The image ID and tool digest bind the manifest to this pass.
    let built = build_campaign_image(
        runtime,
        request.definition,
        request.context_path,
        request.base_image,
        request.command,
    )
    .await?;
    // What: Inspect the image user,
    //  remove an orphan and create this pass's container.
    // Why:  The created ID names the cleanup and start calls.
    let container_id: String = create_campaign_container(
        runtime,
        request.definition,
        request.report_directory,
        built.campaign_image.as_str(),
        request.command,
        request.container_name,
    )
    .await?;
    // What: Run the remaining container steps while the container exists.
    // Why:  The created container must be removed on every ending after creation.
    let finish_result: Result<CapturedResult, CampaignRuntimeError> =
        finish_created_container(request, runtime, &built, container_id.as_str()).await;
    // What: Remove the created container after the pass body ends.
    // Why:  Both passing and failing passes leave no container behind.
    let cleanup_result: Result<(), CampaignRuntimeError> =
        remove_created_container(runtime, container_id.as_str()).await;
    // What: Return the body result or the cleanup refusal when the body passed.
    // Why:  A failed body keeps its own error while a failed cleanup is not hidden.
    return match finish_result {
        Err(error) => Err(error),
        Ok(result) => {
            cleanup_result?;
            Ok(result)
        }
    };
}

/// What:
///  `finish_created_container` validates the created container and runs it attached.
/// Why:
///  The ID,
///  configured command,
///  manifest and marker are checked before the start call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!isContentAddressedId(container.id)) throw ...;
/// await verify command; await write manifest; await write marker; return await startAttached(container.id);
/// ```
async fn finish_created_container(
    request: &PassRunRequest<'_>,
    runtime: &CampaignRuntime,
    built: &crate::campaign_runtime_container_image::BuiltCampaignImage,
    container_id: &str,
) -> Result<CapturedResult, CampaignRuntimeError> {
    // What: Require a complete content-addressed container ID.
    // Why:  A short ID could name another container when cleanup or start runs.
    if !is_content_addressed_id(container_id) {
        return Err(CampaignRuntimeError::tooling(
            "Container creation did not return a complete container ID.",
        ));
    }
    // What: Verify the container would run this campaign's command.
    // Why:  A concurrent build's default command must never decide the campaign.
    verify_created_command(runtime, container_id, request.command).await?;
    // What: Build the manifest facts in captured field order.
    // Why:  The product hook and default writer record these exact values.
    let facts: ManifestFacts = ManifestFacts {
        base_image: String::from(request.base_image),
        campaign_image: built.campaign_image.clone(),
        tool_sha256: built.tool_sha256.clone(),
        container: String::from(container_id),
        command: request.command.to_vec(),
        baseline_proof: request.baseline_proof.map(String::from),
        pass: request.pass,
    };
    // What: Write `manifest.json` through the product hook.
    // Why:  The evidence records what this pass built and created.
    write_manifest_record(request.definition, request.evidence, &facts)?;
    // What: Write the start marker before the start call.
    // Why:  A kill after this write still proves a start was attempted.
    write_start_marker(request.evidence, container_id)?;
    // What: Start the container attached and wait for its end.
    // Why:  Signals stop the container and its exit decides the pass result.
    return start_attached_with(container_id, runtime).await;
}
