//! What:
//!  The campaign manifest record `mutate-native-container.ts` builds for `runCampaign`.
//! Why:
//!  The manifest records the image,
//!  tool digest,
//!  container,
//!  command,
//!  pass-one selection,
//!  scopes and limits under the captured camel-case keys.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // manifest({ baseImage, toolSha256, container, command, baselineProof, pass });
//! ```

/// Import the pass-one record whose scope is summarised.
use crate::git_mutation_pass_one::GitMutationPassOne;
/// Import the shared container limits record.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits;
/// Import the serializer derive for the manifest records.
use serde::Serialize;

/// What:
///  The manifest's limits object.
/// Why:
///  The captured shape names memory,
///  CPUs,
///  processes,
///  build timeout and test timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManifestLimits = { memory: string; cpus: number; pids: number; buildTimeoutSeconds: number; testTimeoutSeconds: number };
/// ```
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitMutationCampaignManifestLimits {
    /// Podman memory text.
    pub memory: String,
    /// CPU count.
    pub cpus: f64,
    /// Process cap.
    pub pids: u64,
    /// Per-mutant build timeout in seconds.
    pub build_timeout_seconds: u64,
    /// Per-mutant test timeout in seconds.
    pub test_timeout_seconds: u64,
}

/// What:
///  The manifest's pass-one summary.
/// Why:
///  A two-pass campaign records the mutated modules,
///  selected module count,
///  library module count,
///  test targets and filterset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassOneManifest = { mutatedModules: string[]; selectedModules: number; libraryModuleCount: number; testTargets: string[]; filterset: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitMutationPassOneManifest {
    /// Top-level modules the mutated files belong to.
    pub mutated_modules: Vec<String>,
    /// Number of selected library modules.
    pub selected_modules: usize,
    /// Number of library modules.
    pub library_module_count: usize,
    /// Test targets in scope.
    pub test_targets: Vec<String>,
    /// Nextest filterset.
    pub filterset: String,
}

/// What:
///  Build the manifest's pass-one summary from one pass-one record.
/// Why:
///  The manifest records a subset of the pass-one result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ mutatedModules: passOne.scope.mutatedModules, selectedModules: passOne.scope.libraryModules.length, libraryModuleCount: passOne.scope.libraryModuleCount, testTargets: passOne.scope.testTargets, filterset: passOne.filterset });
/// ```
impl GitMutationPassOneManifest {
    /// Build the summary of a captured pass-one result.
    pub fn of(pass_one: &GitMutationPassOne) -> GitMutationPassOneManifest {
        return GitMutationPassOneManifest {
            mutated_modules: pass_one.scope.mutated_modules.clone(),
            selected_modules: pass_one.scope.library_modules.len(),
            library_module_count: pass_one.scope.library_module_count,
            test_targets: pass_one.scope.test_targets.clone(),
            filterset: pass_one.filterset.clone(),
        };
    }
}

/// What:
///  The manifest record of one campaign attempt.
/// Why:
///  Its fields match the object the native manifest callback returns,
///  with optional fields omitted when absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Manifest = { baseImage: string; toolSha256: string; container: string; command: string[]; baselineProof?: string; pass?: number; passOne?: PassOneManifest; scopes: string[]; limits: ManifestLimits };
/// ```
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitMutationCampaignManifest {
    /// Full content-addressed ID of the tested image.
    pub base_image: String,
    /// Digest of the cargo-mutants tool build.
    pub tool_sha256: String,
    /// Created campaign container ID.
    pub container: String,
    /// Campaign command the container ran.
    pub command: Vec<String>,
    /// Gate evidence path when the baseline was skipped.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline_proof: Option<String>,
    /// Pass number when the manifest names one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pass: Option<u8>,
    /// Pass-one summary when the campaign has two passes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pass_one: Option<GitMutationPassOneManifest>,
    /// Validated `--file` scopes.
    pub scopes: Vec<String>,
    /// Campaign container limits and timeouts.
    pub limits: GitMutationCampaignManifestLimits,
}

/// What:
///  The run-time header fields `runCampaign` supplies to the manifest callback.
/// Why:
///  The callback receives values known only after the image and container exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Header = { baseImage: string; toolSha256: string; container: string; command: string[]; baselineProof?: string; pass?: number };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct GitMutationCampaignManifestHeader<'text> {
    /// Full content-addressed ID of the tested image.
    pub base_image: &'text str,
    /// Digest of the cargo-mutants tool build.
    pub tool_sha256: &'text str,
    /// Created campaign container ID.
    pub container: &'text str,
    /// Campaign command the container ran.
    pub command: &'text [String],
    /// Gate evidence path when the baseline was skipped.
    pub baseline_proof: Option<&'text str>,
    /// Pass number when the manifest names one.
    pub pass: Option<u8>,
}

/// What:
///  One dynamic manifest field another module owns.
/// Why:
///  The planted-controls deferral field name lives in a sibling module that is not ported here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { field: obligationField, value: obligation }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct GitMutationManifestExtraField {
    /// Field name as the JSON object spells it.
    pub field: String,
    /// Field value.
    pub value: serde_json::Value,
}

/// What:
///  Build the manifest JSON object and add one dynamic field when present.
/// Why:
///  The captured manifest compares as a JSON value regardless of key order,
///  and a deferral field must wait for the sibling module's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ ...base, ...(extra === undefined ? {} : { [extra.field]: extra.value }) });
/// ```
pub fn campaign_manifest_value(
    manifest: &GitMutationCampaignManifest,
    extra: Option<&GitMutationManifestExtraField>,
) -> Result<serde_json::Value, serde_json::Error> {
    let mut value: serde_json::Value = serde_json::to_value(manifest)?;
    // What: Insert the dynamic field when both the field and the object exist.
    // Why: `let` chains check both without nesting the insert.
    if let Some(field) = extra
        && let Some(object) = value.as_object_mut()
    {
        object.insert(field.field.clone(), field.value.clone());
    }
    return Ok(value);
}

/// What:
///  Read the limits summary from shared container limits and the two timeouts.
/// Why:
///  The manifest names the process cap `pids` while the limits record names it `pidsLimit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ memory: limits.memory, cpus: limits.cpus, pids: limits.pidsLimit, buildTimeoutSeconds, testTimeoutSeconds });
/// ```
pub fn manifest_limits_from(
    limits: &ContainerLimits,
    build_timeout_seconds: u64,
    test_timeout_seconds: u64,
) -> GitMutationCampaignManifestLimits {
    return GitMutationCampaignManifestLimits {
        memory: limits.memory.clone(),
        cpus: limits.cpus,
        pids: limits.pids_limit,
        build_timeout_seconds,
        test_timeout_seconds,
    };
}
