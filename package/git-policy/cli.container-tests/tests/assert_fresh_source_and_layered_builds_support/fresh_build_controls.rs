//! What:
//!  Real-Cargo controls that run the Rust fresh-build step and its refusals over disposable probe crates.
//! Why:
//!  the captured stand-in cases pin invocation order,
//!  while these controls exercise Cargo's own metadata,
//!  build state and failure behavior through the ported step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await buildFresh({ packageDirectory, cargoProgram: 'cargo', binName: 'probe', profile, environment });
//! ```

/// Import the scratch owner and explicit environment builder.
///
/// What:
///     `CargoScratch`,
///     `cargo_environment` and `path_as_text` make the disposable paths;
///     their siblings in the probe module write and compile the crate.
/// Why:
///     each control starts with an isolated Cargo home and its own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const environment = cargoEnvironment();
/// ```
use super::cargo_scratch::{
    cargo_environment,
    path_as_text,
    CargoScratch,
};

/// Import the probe crate constants and real-Cargo helpers.
///
/// What:
///     `PROBE_NAME`,
///     the two words and the broken source are fixture inputs;
///     `write_probe_crate`,
///     `plant_build_state_newer_than_sources`,
///     `probe_artifact_path` and `read_printed_word` build and read the crate.
/// Why:
///     these controls compile the same three-line crate the TypeScript unit suite uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { writeCrate, plantABuildStateNewerThanTheSources } from './native-build-fresh.unit.test.ts';
/// ```
use super::probe_crate::{
    artifact_path_text,
    plant_build_state_newer_than_sources,
    probe_artifact_path,
    read_printed_word,
    write_probe_crate,
    BROKEN_PROBE_SOURCE,
    PROBE_NAME,
    THESE_SOURCES_WORD,
};

/// Import the plain Cargo program name.
///
/// What:
///     `CARGO_PROGRAM_NAME` is `cargo`,
///     resolved through the child environment's PATH;
///     its sibling `PROBE_NAME` names the executable inside the crate.
/// Why:
///     the step must start real Cargo just as its tasks do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cargoProgram: 'cargo'
/// ```
use super::cargo_scratch::CARGO_PROGRAM_NAME;

/// Import the ported build step and its request and result records.
///
/// What:
///     `NativeBuildRequest`,
///     `NativeBuildResult`,
///     `Profile` and `build_fresh` are the Rust step;
///     their siblings are the readers the step calls.
/// Why:
///     every fresh-build control passes the step a real crate and asserts its own result or refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { buildFresh } from './native-build-fresh-steps.ts';
/// ```
use git_policy_cli_container_tests::fresh_build_steps::{
    build_fresh,
    NativeBuildRequest,
    NativeBuildResult,
    Profile,
};

/// Import `BTreeMap` for the explicit child environment.
///
/// What:
///     `BTreeMap` owns the request environment in stable order;
///     its sibling `HashMap` has no stable iteration order.
/// Why:
///     the step's child environment is built per test and never changes process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // request.environment = { ...cargoEnvironment() }
/// ```
use std::collections::BTreeMap;

/// Import file system calls for breaking the probe source.
///
/// What:
///     `fs::write` rewrites `src/main.rs` with a syntax error;
///     its sibling `fs::read` would read captured files.
/// Why:
///     the broken-source control must fail after one real build left an artifact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await writeFile(join(crate, 'src/main.rs'), 'fn main() {\n    let = ;\n}\n');
/// ```
use std::fs;

/// Import borrowed path type.
///
/// What:
///     `Path` borrows the crate directory and artifact path;
///     its sibling `PathBuf` owns joined paths.
/// Why:
///     helper calls only read the paths callers own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // function buildProbe(crate: string): Promise<NativeBuildResult>
/// ```
use std::path::Path;

/// What:
///  `build_probe_through_the_step` runs the Rust build step over one probe crate in its profile.
/// Why:
///  every successful and failing control uses the same request construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function builtThroughTheStep({ crate, profileDirectory, environment }) {
///   return buildFresh({ packageDirectory: crate, cargoProgram: 'cargo', binName: 'probe', profile, environment });
/// }
/// ```
fn build_probe_through_the_step(
    crate_directory: &Path,
    profile: Profile,
    environment: &BTreeMap<String, String>,
) -> Result<NativeBuildResult, git_policy_cli_container_tests::fresh_build_error::FreshBuildError> {
    // `request` names the crate, Cargo program, binary, profile and isolated environment.
    let request: NativeBuildRequest = NativeBuildRequest {
        package_directory: crate_directory.to_path_buf(),
        cargo_program: String::from(CARGO_PROGRAM_NAME),
        bin_name: String::from(PROBE_NAME),
        profile,
        environment: Some(environment.clone()),
    };
    return build_fresh(&request);
}

/// What:
///  `assert_planted_state_replaced_through_build_fresh` checks that the step builds this case's word
///  even when Cargo's recorded state is newer than the sources.
/// Why:
///  a bare build would keep the earlier program,
///  while the step removes and cleans it first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await plantABuildStateNewerThanTheSources(...);
/// const built = await builtThroughTheStep(...);
/// expect(await printedBy({ program: built.artifactPath })).toBe(theseSources);
/// ```
pub fn assert_planted_state_replaced_through_build_fresh(
    scratch: &CargoScratch,
    profile: Profile,
) {
    // `environment` isolates Cargo home, home and temporary directory for every child.
    let environment: BTreeMap<String, String> = cargo_environment(scratch);
    // `crate_directory` is the disposable crate folder.
    let crate_directory = scratch.root.join("crate");
    plant_build_state_newer_than_sources(crate_directory.as_path(), profile, &environment);
    // `built` is the step's result over the planted stale state.
    let built: NativeBuildResult =
        build_probe_through_the_step(crate_directory.as_path(), profile, &environment)
            .expect("fresh build step succeeds on a planted build state");
    // `expected_artifact` is the profile's own program path.
    let expected_artifact = probe_artifact_path(crate_directory.as_path(), profile);
    assert_eq!(
        built.artifact_path,
        artifact_path_text(expected_artifact.as_path())
    );
    assert_eq!(
        read_printed_word(
            Path::new(built.artifact_path.as_str()),
            crate_directory.as_path(),
            &environment,
        ),
        THESE_SOURCES_WORD
    );
}

/// What:
///  `assert_untouched_crate_builds_through_build_fresh` builds a fresh probe crate through the step
///  in one profile and checks its artifact path and printed word.
/// Why:
///  proves the step writes the program of these sources into the profile's own directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeCrate({ directory: crate, word: theseSources, environment });
/// const built = await builtThroughTheStep(...);
/// expect(built.artifactPath).toBe(artifactOf(...));
/// expect(await printedBy({ program: built.artifactPath })).toBe(theseSources);
/// ```
pub fn assert_untouched_crate_builds_through_build_fresh(
    scratch: &CargoScratch,
    profile: Profile,
) {
    // `environment` isolates Cargo state for the crate and its program.
    let environment: BTreeMap<String, String> = cargo_environment(scratch);
    // `crate_directory` is the disposable untouched crate.
    let crate_directory = scratch.root.join("crate");
    write_probe_crate(crate_directory.as_path(), THESE_SOURCES_WORD, &environment);
    // `built` is the step's successful result.
    let built: NativeBuildResult =
        build_probe_through_the_step(crate_directory.as_path(), profile, &environment)
            .expect("fresh build step succeeds on an untouched crate");
    // `expected_artifact` is the profile's own program path.
    let expected_artifact = probe_artifact_path(crate_directory.as_path(), profile);
    assert_eq!(
        built.artifact_path,
        artifact_path_text(expected_artifact.as_path())
    );
    assert_eq!(
        read_printed_word(
            expected_artifact.as_path(),
            crate_directory.as_path(),
            &environment,
        ),
        THESE_SOURCES_WORD
    );
}

/// What:
///  `assert_foreign_target_directory_refused` sets CARGO_TARGET_DIR for real Cargo
///  and checks the step's refusal names both directories and the variable.
/// Why:
///  only Cargo's own metadata answer tells the step where artifacts were moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const caught = await orNothing(async () => await builtThroughTheStep({ crate, environment: { ...cargoEnvironment(), CARGO_TARGET_DIR: moved } }));
/// expect(caught).toBeInstanceOf(NativeBuildFreshError);
/// ```
pub fn assert_foreign_target_directory_refused(scratch: &CargoScratch) {
    // `environment` is the normal isolated environment before the target override.
    let environment: BTreeMap<String, String> = cargo_environment(scratch);
    // `crate_directory` holds the crate whose metadata real Cargo answers.
    let crate_directory = scratch.root.join("crate");
    write_probe_crate(crate_directory.as_path(), THESE_SOURCES_WORD, &environment);
    // `moved_directory` is where this case tells Cargo to place the artifact instead.
    let moved_directory = scratch.root.join("moved-target");
    // `foreign_environment` adds CARGO_TARGET_DIR to the isolated environment.
    let mut foreign_environment: BTreeMap<String, String> = environment.clone();
    foreign_environment.insert(
        String::from("CARGO_TARGET_DIR"),
        path_as_text(moved_directory.as_path()),
    );
    // `request` asks the step to build with the moved target directory.
    let request: NativeBuildRequest = NativeBuildRequest {
        package_directory: crate_directory.clone(),
        cargo_program: String::from(CARGO_PROGRAM_NAME),
        bin_name: String::from(PROBE_NAME),
        profile: Profile::Dev,
        environment: Some(foreign_environment),
    };
    // `error` is the step's typed refusal.
    let error = build_fresh(&request).expect_err("a foreign target directory is refused");
    assert_eq!(error.class_name(), "NativeBuildFreshError");
    // `message` is the exact sentence a person reads.
    let message: String = error.message();
    // `own_target_text` is the path this package's tasks read.
    let own_target_text: String = path_as_text(crate_directory.join("target").as_path());
    assert!(
        message.contains(own_target_text.as_str()),
        "refusal must name own target directory: {message}"
    );
    assert!(
        message.contains(path_as_text(moved_directory.as_path()).as_str()),
        "refusal must name Cargo's target directory: {message}"
    );
    assert!(
        message.contains("CARGO_TARGET_DIR"),
        "refusal must name CARGO_TARGET_DIR: {message}"
    );
}

/// What:
///  `assert_broken_source_refuses_and_removes_artifact` compiles one good build,
///  breaks its source and checks the step's real Cargo failure and absent artifact.
/// Why:
///  the stand-in failure case never shows that the earlier program was removed and Cargo ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const built = await builtThroughTheStep(...);
/// await writeFile(join(crate, 'src/main.rs'), 'fn main() {\n    let = ;\n}\n');
/// const caught = await orNothing(async () => await builtThroughTheStep(...));
/// expect(caught.message).toContain('cargo build'); expect(caught.message).toContain('failed');
/// expect(await orNothing(async () => await stat(built.artifactPath))).toBeInstanceOf(Error);
/// ```
pub fn assert_broken_source_refuses_and_removes_artifact(scratch: &CargoScratch) {
    // `environment` isolates Cargo state for both builds.
    let environment: BTreeMap<String, String> = cargo_environment(scratch);
    // `crate_directory` is the crate whose source is broken after its first build.
    let crate_directory = scratch.root.join("crate");
    write_probe_crate(crate_directory.as_path(), THESE_SOURCES_WORD, &environment);
    // `built` is the earlier program that must not remain after the failed build.
    let built: NativeBuildResult =
        build_probe_through_the_step(crate_directory.as_path(), Profile::Dev, &environment)
            .expect("first probe build succeeds");
    fs::write(crate_directory.join("src/main.rs"), BROKEN_PROBE_SOURCE)
        .expect("broken probe source is written");
    // `error` is the refusal from compiling the broken source with real Cargo.
    let error = build_probe_through_the_step(crate_directory.as_path(), Profile::Dev, &environment)
        .expect_err("broken probe source fails the build");
    assert_eq!(error.class_name(), "NativeVerificationError");
    // `message` is the step's sentence about the failed command.
    let message: String = error.message();
    assert!(
        message.contains("cargo build"),
        "failure must name the cargo build command: {message}"
    );
    assert!(
        message.contains("failed"),
        "failure must say the build failed: {message}"
    );
    assert!(
        !Path::new(built.artifact_path.as_str()).exists(),
        "failed build must leave no earlier program at {}",
        built.artifact_path
    );
}
