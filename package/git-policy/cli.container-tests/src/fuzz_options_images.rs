//! What:
//!  Image names and container bounds shared between the fuzz build and run phases.
//! Why:
//!  The image tag comes from the campaign environment unless absent,
//!  and every started container needs the same memory,
//!  CPU,
//!  process and optional disk-weight arguments.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { buildImage, runImage, maxInputBytes, buildMemory, limits, buildLimits } from './fuzz-images.ts';
//! ```

/// What:
///  `ContainerLimits` is the one container bounds record the mutation engine defines,
///  with `memory`,
///  `cpus` and `pids_limit` fields.
/// Why:
///  The fuzz containers use the same bounds at the container-limit module's grammar and argument builders,
///  so one definition of the record and its defaults cannot drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ContainerLimits, defaultContainerLimits } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts/container-limits.ts';
/// ```
pub use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    default_container_limits,
};

/// What:
///  `MAX_INPUT_BYTES` is the largest input libFuzzer generates,
///  in bytes.
/// Why:
///  The run command passes `-max_len=4096` and the manifest records the same value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maxInputBytes = 4_096;
/// ```
pub const MAX_INPUT_BYTES: u32 = 4_096;
/// What:
///  `BUILD_MEMORY` is the memory bound for containers that compile the targets,
///  13g.
/// Why:
///  An ordinary test build of `monochromatic-git-policy-cli` alone peaked at 12.28 GiB on 2026-12-25,
///  so 13g holds one instrumented compiler and its Cargo driver,
///  while leaving the rest of GitHub's 16 GiB machine alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildMemory = '13g';
/// ```
pub const BUILD_MEMORY: &str = "13g";
/// What:
///  `BUILD_JOBS` is the Cargo job count the instrumented build image uses,
///  four.
/// Why:
///  Cargo-fuzz builds with one codegen unit per crate by default and Cargo hands out one jobserver token per job,
///  so with one job a compiler used one of the runner's four processors and the release build ran more than 38 minutes;
///  four jobs let one crate's codegen use every processor inside the measured 13g build bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildJobs = 4;
/// ```
pub const BUILD_JOBS: u64 = 4;
/// What:
///  `BUILD_CPUS` is the CPU count compile and lint containers may use,
///  four.
/// Why:
///  A GitHub runner has four processors;
///  the measured 2026-12-25 build used one and left three idle,
///  and the build container's CPU cap must cover the Cargo jobs so codegen runs on all four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildCpus = 4;
/// ```
pub const BUILD_CPUS: u32 = 4;
/// What:
///  `BUILD_CODEGEN_UNITS` is the codegen unit count passed to `cargo fuzz build`,
///  16.
/// Why:
///  Cargo-fuzz defaults to one codegen unit for faster fuzz runs,
///  which leaves a large crate compiled by one thread;
///  cargo-fuzz's own help names 16 as the choice for faster fuzz builds at the cost of somewhat slower fuzz runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildCodegenUnits = 16;
/// ```
pub const BUILD_CODEGEN_UNITS: u64 = 16;
/// What:
///  `IMAGE_REPOSITORY_PREFIX` is the local repository prefix both fuzz images share.
/// Why:
///  Build and run images differ only in their repository suffix and tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryPrefix = 'localhost/';
/// ```
const IMAGE_REPOSITORY_PREFIX: &str = "localhost/";
/// What:
///  `BUILD_IMAGE_REPOSITORY` is the repository name of the image holding vendored sources.
/// Why:
///  The build phase tags the image it produces with this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildRepository = 'git-policy-cli-fuzz-build';
/// ```
const BUILD_IMAGE_REPOSITORY: &str = "git-policy-cli-fuzz-build";
/// What:
///  `RUN_IMAGE_REPOSITORY` is the repository name of the image holding instrumented binaries.
/// Why:
///  The run phase tags and runs the image under this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runRepository = 'git-policy-cli-fuzz-run';
/// ```
const RUN_IMAGE_REPOSITORY: &str = "git-policy-cli-fuzz-run";

/// What:
///  `FuzzImages` holds the fully qualified build and run image names.
/// Why:
///  The frontend passes one pair to the build and run phases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FuzzImages = { readonly buildImage: string; readonly runImage: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuzzImages {
    /// Image holding the vendored sources and toolchain-free build inputs.
    pub build_image: String,
    /// Image holding only the instrumented binaries,
    /// corpus and dictionaries.
    pub run_image: String,
}

/// What:
///  `build_container_limits` returns the runner's CPU count,
///  the default process cap and the build memory.
/// Why:
///  Containers that compile the instrumented targets need the build memory bound and every runner processor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildContainerLimits = { ...defaultContainerLimits, memory: buildMemory, cpus: buildCpus };
/// ```
pub fn build_container_limits() -> ContainerLimits {
    // What: `limits` starts as the shared default bounds before build fields replace two of them.
    // Why:  The process cap and every other field stay the shared defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const limits = { ...defaultContainerLimits };
    // ```
    let mut limits: ContainerLimits = default_container_limits();
    // What: replace the memory text with the measured build memory.
    // Why:  Compiling the instrumented targets needs more memory than running them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // limits.memory = buildMemory;
    // ```
    limits.memory = String::from(BUILD_MEMORY);
    // What: replace the CPU count with the runner's whole CPU count as an `f64`.
    // Why:  The shared record stores a JavaScript-like CPU number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // limits.cpus = buildCpus;
    // ```
    limits.cpus = f64::from(BUILD_CPUS);
    // What: `return limits` hands back the build container bounds.
    // Why:  Callers build arguments and fixture records from this one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return limits;
    // ```
    return limits;
}

/// What:
///  `run_limit_arguments` renders memory,
///  CPUs,
///  an optional process cap and the supplied disk-weight arguments.
/// Why:
///  The started-container bounds use one order:
///  memory first,
///  then CPUs,
///  then the process cap,
///  then disk weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runLimitArguments({ limits, withPidsLimit }): string[] {
///   return [
///     `--memory=${limits.memory}`,
///     `--cpus=${limits.cpus}`,
///     ...(withPidsLimit ? [`--pids-limit=${limits.pidsLimit}`] : []),
///     ...diskWeightArguments(),
///   ];
/// }
/// ```
pub fn run_limit_arguments(
    limits: &ContainerLimits,
    with_pids_limit: bool,
    disk_weight_arguments: &[String],
) -> Vec<String> {
    // What: `arguments` collects the rendered options in their fixed order.
    // Why:  The fixture records the full argument list for podman create and run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments: string[] = [];
    // ```
    let mut arguments: Vec<String> = Vec::<String>::new();
    arguments.push(format!("--memory={}", limits.memory));
    arguments.push(format!("--cpus={}", limits.cpus));
    if with_pids_limit {
        arguments.push(format!("--pids-limit={}", limits.pids_limit));
    }
    for argument in disk_weight_arguments {
        // What: Clone the caller's disk-weight argument into the rendered list.
        // Why:  The returned list owns every argument it hands to podman.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // arguments.push(argument);
        // ```
        arguments.push(argument.clone());
    }
    return arguments;
}

/// What:
///  `limits` renders the run-container bounds:
///  `--init`,
///  `--network=none` and the default run limits.
/// Why:
///  Fuzz execution has no network and keeps the default memory,
///  CPU and process bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const limits = ['--init', '--network=none', ...runLimitArguments({ limits: defaultContainerLimits, withPidsLimit: true })];
/// ```
pub fn limits(disk_weight_arguments: &[String]) -> Vec<String> {
    // What: `defaults` is the default container bounds used for running targets.
    // Why:  Run containers keep the default memory rather than the build memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaults = defaultContainerLimits;
    // ```
    let defaults: ContainerLimits = default_container_limits();
    // What: `arguments` starts with the isolation flags shared by every fuzz container.
    // Why:  No container starts without init and without network.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = ['--init', '--network=none', ...runLimitArguments({ limits: defaults, withPidsLimit: true })];
    // ```
    let mut arguments: Vec<String> = vec![String::from("--init"), String::from("--network=none")];
    let rendered: Vec<String> = run_limit_arguments(&defaults, true, disk_weight_arguments);
    for argument in rendered {
        arguments.push(argument);
    }
    return arguments;
}

/// What:
///  `build_limits` renders the build-container bounds:
///  `--init`,
///  `--network=none` and the build default run limits.
/// Why:
///  Containers that compile and lint the targets keep the measured build memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildLimits = ['--init', '--network=none', ...runLimitArguments({ limits: buildContainerLimits, withPidsLimit: true })];
/// ```
pub fn build_limits(disk_weight_arguments: &[String]) -> Vec<String> {
    // What: `build_defaults` is the container bounds with the build memory.
    // Why:  Compiling the instrumented targets needs the build memory bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buildDefaults = buildContainerLimits;
    // ```
    let build_defaults: ContainerLimits = build_container_limits();
    // What: `arguments` starts with the isolation flags shared by every fuzz container.
    // Why:  The build containers also run with init and no network.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = ['--init', '--network=none', ...runLimitArguments({ limits: buildDefaults, withPidsLimit: true })];
    // ```
    let mut arguments: Vec<String> = vec![String::from("--init"), String::from("--network=none")];
    let rendered: Vec<String> = run_limit_arguments(&build_defaults, true, disk_weight_arguments);
    for argument in rendered {
        arguments.push(argument);
    }
    return arguments;
}

/// What:
///  `images_for_tag` builds both image names from an environment value.
/// Why:
///  A concurrent worktree sets `GIT_POLICY_NATIVE_IMAGE_TAG` so snapshots do not share images,
///  while an absent variable uses `development`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imagesForTag(value: string | undefined): FuzzImages {
///   const tag = value ?? 'development';
///   return { buildImage: `localhost/git-policy-cli-fuzz-build:${tag}`, runImage: `localhost/git-policy-cli-fuzz-run:${tag}` };
/// }
/// ```
pub fn images_for_tag(image_tag: Option<&str>) -> FuzzImages {
    // What: `tag` is the environment value or the development fallback.
    // Why:  `??` keeps an empty string and uses the fallback only for absence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tag = process.env.GIT_POLICY_NATIVE_IMAGE_TAG ?? 'development';
    // ```
    let tag: &str = image_tag.unwrap_or("development");
    // What: Build the two image names with the same tag.
    // Why:  Both phases of one campaign must name one snapshot's tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return {
    //   buildImage: `localhost/git-policy-cli-fuzz-build:${tag}`,
    //   runImage: `localhost/git-policy-cli-fuzz-run:${tag}`,
    // };
    // ```
    return FuzzImages {
        build_image: format!("{IMAGE_REPOSITORY_PREFIX}{BUILD_IMAGE_REPOSITORY}:{tag}"),
        run_image: format!("{IMAGE_REPOSITORY_PREFIX}{RUN_IMAGE_REPOSITORY}:{tag}"),
    };
}

/// What:
///  `fuzz_plan_images` returns the image names,
///  limits and build limits for one campaign environment.
/// Why:
///  A frontend can take the whole frozen image plan in one typed call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // combine images, limits and buildLimits for a given tag and disk-weight list
/// ```
pub fn fuzz_plan_images(
    image_tag: Option<&str>,
    disk_weight_arguments: &[String],
) -> FuzzPlanImages {
    // What: `images` is the pair of image names for the tag.
    // Why:  Both phases use the same tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const images = imagesForTag(imageTag);
    // ```
    let images: FuzzImages = images_for_tag(image_tag);
    return FuzzPlanImages {
        images,
        limits: limits(disk_weight_arguments),
        build_limits: build_limits(disk_weight_arguments),
        max_input_bytes: MAX_INPUT_BYTES,
        build_memory: String::from(BUILD_MEMORY),
    };
}

/// What:
///  `FuzzPlanImages` groups the image and limit values one campaign uses.
/// Why:
///  The build and run phases read one record instead of recomputing constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FuzzPlanImages = { images: FuzzImages; limits: string[]; buildLimits: string[]; maxInputBytes: number; buildMemory: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FuzzPlanImages {
    /// Build and run image names.
    pub images: FuzzImages,
    /// Run-container argument list.
    pub limits: Vec<String>,
    /// Build-container argument list.
    pub build_limits: Vec<String>,
    /// Largest generated input size in bytes.
    pub max_input_bytes: u32,
    /// Build container memory text.
    pub build_memory: String,
}
