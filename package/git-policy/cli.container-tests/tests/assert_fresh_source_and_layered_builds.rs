//! What:
//!  Real-Cargo behavioral controls for the fresh-build step,
//!  the layered dependency stand-ins,
//!  the sidecar compile check and the source snapshot's planning data path.
//! Why:
//!  the captured TypeScript fixtures use synthetic Cargo metadata and inert Cargo stand-ins,
//!  so these controls exercise the Rust ports over tiny disposable crates with real Cargo offline.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './native-build-fresh.unit.test.ts';
//! // import './native-layered-build.unit.test.ts';
//! // import './native-sidecar-compile-check.unit.test.ts';
//! // import './native-wrapper-snapshot.unit.test.ts';
//! ```

/// Shared disposable Cargo scratch,
/// probe crate and fixture helpers.
#[path = "assert_fresh_source_and_layered_builds_support/mod.rs"]
mod support;

use git_policy_cli_container_tests::fresh_build_steps::Profile;
use git_policy_cli_container_tests::fresh_build_workspace::{
    member_of,
    workspace_of,
};
use std::path::Path;
use support::{
    assert_broken_sidecar_reported,
    assert_broken_source_refuses_and_removes_artifact,
    assert_compiling_sidecar_accepted,
    assert_foreign_target_directory_refused,
    assert_layered_stubs_pass_real_cargo_check,
    assert_planted_state_replaced_through_build_fresh,
    assert_source_snapshot_planning_data_resolves_three_parents,
    assert_untouched_crate_builds_through_build_fresh,
    cargo_environment,
    cargo_scratch,
    materialize_sidecar_fixture,
    path_as_text,
    read_printed_word,
    run_bare_bins_build,
    run_cargo_metadata,
    run_sidecar_child_test,
    write_probe_crate,
    SIDECAR_PACKAGE_DIRECTORY_ENV,
    THESE_SOURCES_WORD,
};

/// Real Cargo metadata feeds the Rust workspace reader and member lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const described = await runCommand({ command: 'cargo', args: ['metadata', '--locked', '--offline', '--no-deps', '--format-version', '1'], ... });
/// const workspace = workspaceOf(described.stdout);
/// expect(workspace.workspaceRoot).toBe(crate);
/// expect(workspace.targetDirectory).toBe(join(crate, 'target'));
/// expect(memberOf({ workspace, packageDirectory: crate })).toBe('probe');
/// ```
#[test]
fn cargo_metadata_answer_names_workspace_root_target_directory_and_member() {
    let scratch = cargo_scratch("metadata-");
    let environment = cargo_environment(&scratch);
    let crate_directory = scratch.root.join("crate");
    write_probe_crate(crate_directory.as_path(), THESE_SOURCES_WORD, &environment);
    let described = run_cargo_metadata(crate_directory.as_path(), &environment);
    let workspace =
        workspace_of(described.stdout.as_str()).expect("real cargo metadata answer is read");
    assert_eq!(
        workspace.workspace_root,
        path_as_text(crate_directory.as_path())
    );
    assert_eq!(
        workspace.target_directory,
        path_as_text(crate_directory.join("target").as_path())
    );
    let member = member_of(&workspace, path_as_text(crate_directory.as_path()).as_str())
        .expect("probe package is found among workspace members");
    assert_eq!(member, support::PROBE_NAME);
}

/// A bare build over a planted newer build state leaves the earlier program and says Finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await plantABuildStateNewerThanTheSources(...);
/// const built = await runCommand({ command: 'cargo', args: ['build', '--locked', '--offline', '--bins'], ... });
/// expect(built.stderr).toContain('Finished');
/// expect(await printedBy({ program: artifact })).toBe(anEarlierBuild);
/// ```
#[test]
fn bare_cargo_build_keeps_the_earlier_program_when_sources_are_older_than_the_fingerprint() {
    let scratch = cargo_scratch("bare-freshness-");
    let environment = cargo_environment(&scratch);
    let crate_directory = scratch.root.join("crate");
    support::plant_build_state_newer_than_sources(
        crate_directory.as_path(),
        Profile::Dev,
        &environment,
    );
    let built = run_bare_bins_build(crate_directory.as_path(), &environment);
    assert!(
        built.stderr.contains("Finished"),
        "bare build stderr must say Finished: {}",
        built.stderr
    );
    let artifact = support::probe_artifact_path(crate_directory.as_path(), Profile::Dev);
    assert_eq!(
        read_printed_word(artifact.as_path(), crate_directory.as_path(), &environment),
        support::EARLIER_BUILD_WORD
    );
}

/// The fresh-build step replaces a newer stale build state in debug with these sources.
#[test]
fn build_fresh_replaces_newer_build_state_in_debug_with_this_sources_program() {
    let scratch = cargo_scratch("planted-debug-");
    assert_planted_state_replaced_through_build_fresh(&scratch, Profile::Dev);
}

/// The fresh-build step replaces a newer stale build state in release with these sources.
#[test]
fn build_fresh_replaces_newer_build_state_in_release_with_this_sources_program() {
    let scratch = cargo_scratch("planted-release-");
    assert_planted_state_replaced_through_build_fresh(&scratch, Profile::Release);
}

/// The fresh-build step builds this crate's own dev program when nothing was built there before.
#[test]
fn build_fresh_builds_debug_profile_from_untouched_crate() {
    let scratch = cargo_scratch("untouched-debug-");
    assert_untouched_crate_builds_through_build_fresh(&scratch, Profile::Dev);
}

/// The fresh-build step builds the release profile into its own directory when asked.
#[test]
fn build_fresh_builds_release_profile_from_untouched_crate() {
    let scratch = cargo_scratch("untouched-release-");
    assert_untouched_crate_builds_through_build_fresh(&scratch, Profile::Release);
}

/// Real Cargo resolves CARGO_TARGET_DIR elsewhere and the step refuses naming both paths.
#[test]
fn build_fresh_refuses_foreign_target_directory_resolved_by_real_cargo() {
    let scratch = cargo_scratch("foreign-target-");
    assert_foreign_target_directory_refused(&scratch);
}

/// A broken source makes real Cargo fail;
/// the step names the command and leaves no earlier program.
#[test]
fn build_fresh_reports_real_cargo_build_failure_and_removes_earlier_program() {
    let scratch = cargo_scratch("broken-source-");
    assert_broken_source_refuses_and_removes_artifact(&scratch);
}

/// Stand-ins written from real Cargo metadata pass a real locked offline lib and bins check.
#[test]
fn dependency_stubs_generated_from_real_cargo_metadata_pass_real_cargo_check() {
    let scratch = cargo_scratch("layered-");
    assert_layered_stubs_pass_real_cargo_check(&scratch);
}

/// The sidecar compile check accepts a compiling sidecar crate under real Cargo.
#[test]
fn sidecar_compile_problems_accepts_compiling_sidecar_with_real_cargo() {
    let child_test: &str = "sidecar_compile_problems_accepts_compiling_sidecar_with_real_cargo";
    if let Some(child_package_directory) = std::env::var_os(SIDECAR_PACKAGE_DIRECTORY_ENV) {
        assert_compiling_sidecar_accepted(Path::new(child_package_directory.as_os_str()));
        return;
    }
    let scratch = cargo_scratch("sidecar-green-");
    let environment = cargo_environment(&scratch);
    let package_directory = materialize_sidecar_fixture(&scratch, "one-sidecar", &environment);
    run_sidecar_child_test(child_test, package_directory.as_path(), &environment);
}

/// The sidecar compile check reports a broken sidecar with Cargo's first error line under real Cargo.
#[test]
fn sidecar_compile_problems_reports_broken_sidecar_with_real_cargo_error_line() {
    let child_test: &str =
        "sidecar_compile_problems_reports_broken_sidecar_with_real_cargo_error_line";
    if let Some(child_package_directory) = std::env::var_os(SIDECAR_PACKAGE_DIRECTORY_ENV) {
        assert_broken_sidecar_reported(Path::new(child_package_directory.as_os_str()));
        return;
    }
    let scratch = cargo_scratch("sidecar-broken-");
    let environment = cargo_environment(&scratch);
    let package_directory =
        materialize_sidecar_fixture(&scratch, "one-broken-sidecar", &environment);
    run_sidecar_child_test(child_test, package_directory.as_path(), &environment);
}

/// Planning data copied under image-root resolves from the crate through three parents.
#[test]
fn source_snapshot_planning_data_resolves_from_the_crate_three_parents_up() {
    let scratch = cargo_scratch("snapshot-path-");
    assert_source_snapshot_planning_data_resolves_three_parents(&scratch);
}
