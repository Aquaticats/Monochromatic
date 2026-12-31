//! What:
//!  The complete gate test-container workflow equivalent of `package/git-policy/cli/bin/test-native-container.ts`.
//! Why:
//!  One call parses the options,
//!  checks sidecar locks,
//!  derives the seccomp profile,
//!  ensures the base image,
//!  prepares the source image context,
//!  builds and inspects the test image,
//!  writes the manifest,
//!  looks up the Clippy toolchain,
//!  runs the suite and Clippy together,
//!  and writes `passed.json`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/test-native-container.ts top-level body
//! ```

/// Import ordered environment and path types.
use std::collections::BTreeMap;
/// Import the borrowed filesystem path type.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     `BTreeMap` keeps the environment in deterministic order.
/// Why:
///     the workflow body reads the checkout and working directory as borrows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readonly paths and a plain string map.
/// ```
use std::path::Path;

/// Import the bounded command runner the Git question runs through.
use crate::base_image_command_process::{
    CommandOutcome,
    CommandRequest,
    run_command,
};
/// Import the ordered environment pairs type of the seccomp reporter.
use crate::gate_arguments_clippy_toolchain::{
    ClippyToolchain,
    gate_clippy_toolchain,
};
/// Import the check pair options.
use crate::gate_checks_pair::GateChecksOptions;
/// Import the base image entry that reads the fixture repository layout.
use crate::gate_checks_test_base::ensure_test_base;
/// Import the test base location record.
use crate::gate_checks_test_base_layers::TestBaseLocations;
/// Import the child run container builder and live pair naming adapter.
use crate::gate_child_run_containers::{
    GateChildRunContainers,
    gate_run_containers_of as child_run_containers_of,
};
/// Import the question to the test image's Git and the line made of its answer.
use crate::gate_git_release_line::{
    gate_git_line_of,
    git_release_question_of,
};
/// Import the gate live build context prefix,
/// error and image name listing.
use crate::gate_live_build_image_cleanup::local_gate_live_image_names;
/// Import the prefix of the disposable build context folder.
///
/// What:
///     `GATE_LIVE_BUILD_CONTEXT_PREFIX` is the name prefix the gate gives a disposable build context folder;
///     its sibling a fixed folder name would make two runs share one context.
/// Why:
///     the workflow names its build context folder with this prefix and its run id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GATE_LIVE_BUILD_CONTEXT_PREFIX } from './gate-live-build-types.ts';
/// ```
use crate::gate_live_build_types::GATE_LIVE_BUILD_CONTEXT_PREFIX;
/// Import the run containers naming adapter.
///
/// What:
///     `GateLivePairNaming` names the containers the gate pair runs by their role;
///     its sibling a fixed name would collide with another run's container.
/// Why:
///     the workflow records each container ID under the role name this adapter gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GateLivePairNaming } from './gate-live-pair-naming.ts';
/// ```
use crate::gate_live_pair_naming::GateLivePairNaming;
/// Import the gate image tag function and repository name.
use crate::gate_manifest_image_tag::{
    GATE_IMAGE_TAG_VARIABLE,
    NATIVE_TEST_IMAGE_REPOSITORY,
    gate_image_tag_of,
};
/// Import the manifest run container builder.
use crate::gate_manifest_run_containers::gate_run_containers_of as manifest_run_containers_of;
/// Import the production Podman security reporter and profile builder.
use crate::gate_profile_podman_report::PlainPodmanSecurity;
/// Import the chooser of the gate containers' seccomp profile.
///
/// What:
///     `syscall_profile_for_the_gate_containers` reads the profile and returns the arguments the gate containers take;
///     its sibling a fixed profile would ignore what the gate profile reader found.
/// Why:
///     the workflow runs its gate containers under the chosen seccomp profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { syscallProfileForTheGateContainers } from './gate-profile-syscall-profile.ts';
/// ```
use crate::gate_profile_syscall_profile::syscall_profile_for_the_gate_containers;
/// Import the line a gate prints once before any container starts.
///
/// What:
///     `gate_run_line_of` builds the line naming the run id and copied Podman configuration;
///     its sibling a bare log line would not give the run's evidence a stable search key.
/// Why:
///     the workflow prints it before the first container starts and prints the evidence line after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateRunLineOf } from './image-retention-gate-identity.ts';
/// ```
use crate::image_retention_gate_identity::gate_run_line_of;
/// Import the native context creator.
use crate::image_retention_scratch::{
    NativeContext,
    create_native_context_in,
};
/// Import the sidecar lock check and diagnostic formatter.
use crate::sidecar_locks_problems::{
    describe_problem,
    sidecar_lock_problems_with_program_and_environment,
};
/// Import this group's workflow modules.
use crate::test_container_workflow_arguments::parse_test_container_workflow_arguments;
/// Import the base image command layer of one workflow environment.
///
/// What:
///     `TestContainerWorkflowBaseLayers` is the base image command layer bound to one workflow
///     environment and scratch folder;
///     its sibling a raw runner would repeat the bounded command setup at each stage.
/// Why:
///     the workflow ensures the base image and builds the derived one through this layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TestContainerWorkflowBaseLayers } from './test-container-workflow-base-layers.ts';
/// ```
use crate::test_container_workflow_base_layers::TestContainerWorkflowBaseLayers;
/// Import the check pair run and its bounds.
///
/// What:
///     `TestContainerWorkflowChecksInput` is the borrowed record of one check pair run,
///     `run_test_container_workflow_checks` runs the bound suite and Clippy containers,
///     `shared_gate_container_limits` is the Podman flag list both take,
///     and `test_container_workflow_bounds` builds the bounds once for the manifest and both runs;
///     their sibling a second bounds computation would probe the disk weight again.
/// Why:
///     the workflow runs its two checks under one pair of bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTestContainerWorkflowChecks, sharedGateContainerLimits, testContainerWorkflowBounds, type TestContainerWorkflowChecksInput } from './test-container-workflow-checks.ts';
/// ```
use crate::test_container_workflow_checks::{
    TestContainerWorkflowChecksInput,
    run_test_container_workflow_checks,
    shared_gate_container_limits,
    test_container_workflow_bounds,
};
/// Import the build context fill and its input record.
///
/// What:
///     `fill_test_container_workflow_context_in_environment` fills one build context with the snapshot,
///     stand-ins,
///     vendored sources and Containerfile,
///     and `TestContainerWorkflowContextInput` holds the caller paths and limits it takes;
///     their sibling a fresh copy in this file would drift from the context stage.
/// Why:
///     the workflow fills its disposable build context before building the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fillTestContainerWorkflowContextInEnvironment, type TestContainerWorkflowContextInput } from './test-container-workflow-context.ts';
/// ```
use crate::test_container_workflow_context::{
    TestContainerWorkflowContextInput,
    fill_test_container_workflow_context_in_environment,
};
/// Import the workflow's refusal type.
use crate::test_container_workflow_error::TestContainerWorkflowError;
/// Import the evidence writers of the run.
///
/// What:
///     `create_test_container_workflow_evidence` makes the run's unique evidence folder,
///     `evidence_line` builds the line the run prints after its first manifest write,
///     `make_test_container_workflow_manifest` builds the run manifest from the workflow fields,
///     `write_test_container_workflow_manifest` writes it once,
///     and `write_test_container_workflow_passed` writes `passed.json` after both checks pass;
///     `TestContainerWorkflowManifestInput` is the manifest input the workflow has after the build.
/// Why:
///     the workflow records its evidence and manifest through these writers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createTestContainerWorkflowEvidence, evidenceLine, makeTestContainerWorkflowManifest, writeTestContainerWorkflowManifest, writeTestContainerWorkflowPassed, type TestContainerWorkflowManifestInput } from './test-container-workflow-evidence.ts';
/// ```
use crate::test_container_workflow_evidence::{
    TestContainerWorkflowManifestInput,
    create_test_container_workflow_evidence,
    evidence_line,
    make_test_container_workflow_manifest,
    write_test_container_workflow_manifest,
    write_test_container_workflow_passed,
};
/// Import the test image build step and its input record.
///
/// What:
///     `build_test_container_workflow_image` builds the gate test image,
///     inspects its ID and removes the image it replaced,
///     and `TestContainerWorkflowImageInput` holds the inputs that pass takes;
///     their sibling a bare Podman build here would skip the cleanup of the replaced image.
/// Why:
///     the workflow builds its derived test image before running the checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildTestContainerWorkflowImage, type TestContainerWorkflowImageInput } from './test-container-workflow-image.ts';
/// ```
use crate::test_container_workflow_image::{
    TestContainerWorkflowImageInput,
    build_test_container_workflow_image,
};
/// Import the shared disk weight options type.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;

/// What:
///  Every caller-controlled input of one gate test-container workflow run.
/// Why:
///  The binary binds the checkout and process environment while tests bind
///  disposable roots and a local stand-in environment through one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkflowInput = { args; environment; workingDirectory; subjectDirectory; packageRoot; repositoryRoot; contextParent; cargoProgram; podmanProgram };
/// ```
pub struct TestContainerWorkflowInput<'a> {
    /// Command-line arguments after the script path.
    pub arguments: &'a [String],
    /// Complete child environment,
    /// including the `PATH` used for programs.
    pub environment: &'a BTreeMap<String, String>,
    /// Working directory resolving `target/verification` and snapshot root files.
    pub working_directory: &'a Path,
    /// Package directory holding the sidecars and wrapper crate.
    pub subject_directory: &'a Path,
    /// Directory holding the wrapper crates below `package`.
    pub package_root: &'a Path,
    /// Repository root holding the lock,
    /// settings and planning files.
    pub repository_root: &'a Path,
    /// Shared scratch parent where disposable contexts are created.
    pub context_parent: &'a Path,
    /// Cargo program word or absolute inert stand-in path.
    pub cargo_program: &'a Path,
    /// Podman program word or absolute inert stand-in path.
    pub podman_program: &'a str,
    /// Check pair deadline and stop grace.
    pub check_options: GateChecksOptions,
}

/// What:
///  The values one completed workflow observed and recorded.
/// Why:
///  Callers can name the tested image,
///  derived base,
///  evidence directory and run id without parsing their printed lines back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkflowOutcome = { imageTag; testImage; image; baseId; baseTag; evidenceDirectory; runId };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestContainerWorkflowOutcome {
    /// Image tag selected from the environment.
    pub image_tag: String,
    /// Repository-colon-tag name the build wrote.
    pub test_image: String,
    /// Content-addressed ID of the tested image.
    pub image: String,
    /// Content-addressed ID of the derived base image.
    pub base_id: String,
    /// Tag of the derived base image.
    pub base_tag: String,
    /// Evidence directory holding the manifest and records.
    pub evidence_directory: String,
    /// Run id every container of this run carried.
    pub run_id: String,
}

/// Convert an environment map into the ordered pairs the profile reader takes.
fn environment_pairs(environment: &BTreeMap<String, String>) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    for (name, value) in environment {
        pairs.push((name.clone(), value.clone()));
    }
    return pairs;
}

/// What:
///  wraps the sentence of an image that did not name its Git into the workflow's error.
/// Why:
///  the workflow answers it as it answers its other refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new NativeVerificationError(sentence);
/// ```
fn image_git_refusal(sentence: String) -> TestContainerWorkflowError {
    return TestContainerWorkflowError::Arguments(
        crate::gate_arguments_error::NativeVerificationError::new(sentence),
    );
}

/// Run one complete gate test-container workflow.
///
/// What:
///  follows the TypeScript top-level step order,
///  prints every stdout and stderr line through the caller's sinks,
///  keeps the context guard until the passed record is written,
///  and returns the recorded outcome or the stage's own typed refusal.
/// Why:
///  Tests replay the recorded corpus through this one public function and the
///  production binary binds it to the checkout and process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runTestContainerWorkflow(input) { /* top-level body */ }
/// ```
pub fn run_test_container_workflow(
    input: &TestContainerWorkflowInput<'_>,
    print: &mut dyn FnMut(&str),
    print_error: &mut dyn FnMut(&str),
) -> Result<TestContainerWorkflowOutcome, TestContainerWorkflowError> {
    let parsed = parse_test_container_workflow_arguments(input.arguments)?;
    for line in parsed.printed_lines.as_slice() {
        print(line.as_str());
    }
    let problems = sidecar_lock_problems_with_program_and_environment(
        input.subject_directory,
        input.cargo_program,
        Some(input.environment),
    )?;
    if !problems.is_empty() {
        let mut reports: Vec<String> = Vec::new();
        for problem in problems.as_slice() {
            reports.push(describe_problem(problem, input.subject_directory)?);
        }
        return Err(TestContainerWorkflowError::Arguments(
            crate::gate_arguments_error::NativeVerificationError::new(reports.join("\n")),
        ));
    }
    let image_tag: String = gate_image_tag_of(
        input
            .environment
            .get(GATE_IMAGE_TAG_VARIABLE)
            .map(String::as_str),
    )
    .to_owned();
    let test_image: String = format!("{NATIVE_TEST_IMAGE_REPOSITORY}:{image_tag}");
    let names_before = local_gate_live_image_names(input.podman_program, Some(input.environment))?;
    let context: NativeContext =
        create_native_context_in(GATE_LIVE_BUILD_CONTEXT_PREFIX, input.context_parent).map_err(
            |error| {
                return TestContainerWorkflowError::Io {
                    message: error.to_string(),
                };
            },
        )?;
    let evidence_root = input.working_directory.join("target/verification");
    let evidence: String = create_test_container_workflow_evidence(&evidence_root)?;
    let naming = GateLivePairNaming;
    let run: GateChildRunContainers = child_run_containers_of(evidence.as_str(), &naming);
    let run_id: String = run.run_id.clone();
    let profile_pairs: Vec<(String, String)> = environment_pairs(input.environment);
    let security_reporter = PlainPodmanSecurity::new();
    let profile = syscall_profile_for_the_gate_containers(
        evidence.as_str(),
        &security_reporter,
        Some(profile_pairs.as_slice()),
    )?;
    for line in profile.lines.as_slice() {
        print(line.as_str());
    }
    print(gate_run_line_of(run_id.as_str()).as_str());
    let base_layers = TestContainerWorkflowBaseLayers::new(
        input.environment.clone(),
        input.context_parent.to_path_buf(),
    );
    let locations = TestBaseLocations {
        package_directory: input.subject_directory.to_path_buf(),
        repository_root: input.repository_root.to_path_buf(),
    };
    let base = {
        let mut warn = |line: &str| {
            print_error(line);
        };
        ensure_test_base(
            &parsed.limits.limits,
            None,
            &locations,
            &base_layers,
            &mut warn,
        )?
    };
    let context_input = TestContainerWorkflowContextInput {
        repository_root: input.repository_root,
        package_root: input.package_root,
        working_directory: input.working_directory,
        cargo_program: input.cargo_program,
        base_image_id: base.id.as_str(),
        container_limits: &parsed.limits.limits,
    };
    fill_test_container_workflow_context_in_environment(
        context.path(),
        &context_input,
        Some(input.environment),
    )?;
    let image_input = TestContainerWorkflowImageInput {
        test_image: test_image.as_str(),
        context_path: context.path(),
        build_limits: &parsed.limits.build_limits,
        before_images: names_before.as_slice(),
        podman_program: input.podman_program,
        environment: input.environment,
    };
    let build_outcome = build_test_container_workflow_image(&image_input)?;
    for line in build_outcome.printed_lines.as_slice() {
        print(line.as_str());
    }
    let image: String = build_outcome.image;
    let shared: Vec<String> = shared_gate_container_limits(&profile);
    let mut disk_weight_options = DiskWeightOptions {
        environment: Some(input.environment),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: None,
    };
    let bounds =
        test_container_workflow_bounds(shared.as_slice(), &parsed.limits, &mut disk_weight_options);
    // What: `run_command` captures what a container of the built image answers about its Git.
    // Why:  the line stands in the gate log before either test container starts.
    //
    // In TS you'd write (pseudocode):
    // const answer = await runCommand({ command: 'podman', args: gitReleaseQuestionOf({ image, limits: bounds.suite }), capture: true, allowFailure: true });
    let git_question: Vec<String> =
        git_release_question_of(image.as_str(), bounds.suite.as_slice());
    let git_answer: CommandOutcome = run_command(&CommandRequest {
        program: input.podman_program,
        args: git_question.as_slice(),
        capture: true,
        allow_failure: true,
        environment: Some(input.environment),
        deadline: None,
    })?;
    // What: `map_err` turns the refusal sentence into the workflow's error, and `?` returns it.
    // Why:  a gate on an unknown Git proves nothing.
    //
    // In TS you'd write (pseudocode):
    // console.log(gateGitLineOf({ image, answer }));
    let git_line: String = gate_git_line_of(
        image.as_str(),
        git_answer.status,
        git_answer.stdout.as_str(),
        git_answer.stderr.as_str(),
    )
    .map_err(image_git_refusal)?;
    print(git_line.as_str());
    let manifest_run = manifest_run_containers_of(evidence.as_str());
    let manifest = make_test_container_workflow_manifest(TestContainerWorkflowManifestInput {
        evidence_directory: evidence.as_str(),
        base: &base,
        image: image.as_str(),
        limits: bounds.suite.as_slice(),
        clippy_limits: bounds.clippy.as_slice(),
        run: manifest_run,
    });
    write_test_container_workflow_manifest(&manifest)?;
    print(evidence_line(evidence.as_str()).as_str());
    let subject_text: String = input.subject_directory.to_string_lossy().into_owned();
    let toolchain: ClippyToolchain =
        gate_clippy_toolchain(subject_text.as_str(), Some(input.environment))?;
    print(
        format!(
            "The Clippy step runs the repository's locked Rust toolchain {}: {}",
            toolchain.toolchain, toolchain.sysroot
        )
        .as_str(),
    );
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(built) => built,
        Err(error) => {
            return Err(TestContainerWorkflowError::Io {
                message: error.to_string(),
            });
        }
    };
    let mut checks_input = TestContainerWorkflowChecksInput {
        image: image.as_str(),
        toolchain: &toolchain,
        filter: parsed.filter.as_deref(),
        limits: &parsed.limits,
        shared: shared.as_slice(),
        run: &run,
        manifest: &manifest,
        bounds: &bounds,
        environment: input.environment,
        options: input.check_options,
        print,
    };
    let checks_result = runtime.block_on(run_test_container_workflow_checks(&mut checks_input));
    drop(runtime);
    let final_manifest = write_test_container_workflow_manifest(&manifest);
    match checks_result {
        Ok(()) => {}
        Err(error) => {
            return Err(error);
        }
    }
    final_manifest?;
    write_test_container_workflow_passed(evidence.as_str(), image.as_str())?;
    return Ok(TestContainerWorkflowOutcome {
        image_tag,
        test_image,
        image,
        base_id: base.id,
        base_tag: base.tag,
        evidence_directory: evidence,
        run_id,
    });
}
