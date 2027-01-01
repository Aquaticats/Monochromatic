//! Unit tests of a build from a Git source:
//! what a failed build leaves,
//! what a finished one leaves,
//! what `list` reads of both,
//! and what an install whose bins resolve nowhere says.
//! Every run goes against a recording fake runner inside a disposable scope,
//! and the assertions name the program lines that ran,
//! which proves nothing reached a real cargo.

use std::fs;
use std::path::PathBuf;

use super::archive_staging::{
    COMPLETE_MARKER,
    staging_dir_of,
};
use super::context::Context;
use super::fakes::{
    FakeRunner,
    Rig,
    write_executable,
};
use super::fakes_cargo::{
    fake_git_build,
    finish_install,
};
use super::install::install_tool;
use super::layout::tool_install_dir;
use super::model::{
    Request,
    Route,
};
use super::observe::observe_tool;
use super::runner::RunRequest;
use super::sync::{
    SyncReport,
    sync_tools,
};

/// The revision the fixture's git request pins.
const REVISION: &str = "abc123";

/// A rig whose lock holds one tool,
/// installed from a Git source at a pinned revision.
/// Why:
/// The issue's state is one such tool:
/// nothing else of the sample plan may run a program or write a directory in these tests.
fn one_tool_built_from_a_git_source() -> Rig {
    let mut rig: Rig = Rig::new();
    rig.scope.compile_on_this_computer = true;
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id == "cargo:fd-find");
    let tool = &mut rig.lock.tools[0];
    tool.declaration.route = Route::CargoGit;
    tool.declaration.request =
        Request::parse(&format!("git:https://git.example/repo@ref:{REVISION}")).expect("parses");
    return rig;
}

/// The directory one build of the fixture's tool writes into.
fn the_versions_directory(rig: &Rig) -> PathBuf {
    return tool_install_dir(&rig.scope.toolchain_root, "cargo:fd-find", "1.2.3")
        .expect("a plain directory name");
}

/// The effect a finished `cargo install --root <directory>` has on disk:
/// the crate's binaries below `bin` and cargo's own record beside them.
fn a_build_that_finishes() -> Box<dyn Fn(&RunRequest)> {
    return fake_git_build(&["fd"]);
}

/// Every request the runner recorded for the build,
/// as its program and arguments.
fn build_lines(runner: &FakeRunner) -> Vec<String> {
    return runner
        .lines()
        .into_iter()
        .filter(|line| return line.starts_with("cargo install --git"))
        .collect();
}

/// A context over the rig's own scope whose runner is another,
/// so a second run of the same scope starts the build again with a different answer.
fn context_with<'a>(
    rig: &'a Rig,
    runner: &'a FakeRunner,
) -> Context<'a> {
    return Context {
        scope: &rig.scope,
        env: &rig.env,
        runner,
        http: &rig.http,
        host: &rig.host,
        tools: &rig.lock.tools,
    };
}

#[test]
fn a_failed_build_from_a_git_source_leaves_nothing_at_the_versions_name() {
    let rig: Rig = one_tool_built_from_a_git_source();
    rig.runner
        .fail("cargo install --git", "error: failed to fetch");
    let error = install_tool(&rig.context(), &rig.lock.tools[0]).expect_err("the build fails");
    assert!(error.text().contains("failed to fetch"), "{error}");
    assert_eq!(
        build_lines(&rig.runner).len(),
        1,
        "the build was started once"
    );
    assert!(
        !the_versions_directory(&rig).exists(),
        "a build that failed leaves no directory a later run can take for an installed tool"
    );
    assert!(
        !staging_dir_of(&the_versions_directory(&rig)).exists(),
        "a build that failed removes the hidden directory it was made in"
    );
}

#[test]
fn a_version_directory_a_failed_build_left_is_not_a_tool_list_counts_as_installed() {
    let rig: Rig = one_tool_built_from_a_git_source();
    fs::create_dir_all(the_versions_directory(&rig))
        .expect("make the directory an earlier release's failed build left");
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        None,
        "an empty directory named for the revision is no install"
    );
}

#[test]
fn a_hidden_build_left_by_a_kill_is_not_a_tool_list_counts_as_installed() {
    let rig: Rig = one_tool_built_from_a_git_source();
    let staging: PathBuf = staging_dir_of(&the_versions_directory(&rig));
    write_executable(&staging.join("bin").join("fd"));
    fs::write(staging.join(COMPLETE_MARKER), "cargo:fd-find 1.2.3\n")
        .expect("write the marker a finished build carries");
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        None,
        "a build that was never given the version's name is no install"
    );
}

#[test]
fn a_version_directory_with_the_programs_and_no_marker_is_absent() {
    let rig: Rig = one_tool_built_from_a_git_source();
    let version_dir: PathBuf = the_versions_directory(&rig);
    finish_install(&version_dir, "fd-find", "1.2.3", &["fd"]);
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        None,
        "a version directory an earlier release left carries no marker, so the next install builds it once more"
    );
}

#[test]
fn a_finished_build_is_given_the_versions_name_with_the_bins_the_plan_declares() {
    let rig: Rig = one_tool_built_from_a_git_source();
    rig.runner
        .on("cargo install --git", a_build_that_finishes());
    install_tool(&rig.context(), &rig.lock.tools[0]).expect("installed");
    let version_dir: PathBuf = the_versions_directory(&rig);
    assert!(
        version_dir.join("bin").join("fd").is_file(),
        "the build stands at the version's name"
    );
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        Some("1.2.3".to_string()),
        "what the plan exposes is there, so the tool is installed"
    );
    assert!(
        !staging_dir_of(&version_dir).exists(),
        "the hidden build directory is gone once it was published"
    );
}

#[test]
fn a_build_that_does_not_hold_every_declared_bin_is_no_install() {
    let rig: Rig = one_tool_built_from_a_git_source();
    rig.runner.answer("cargo install --git", "", 0);
    let error = install_tool(&rig.context(), &rig.lock.tools[0])
        .expect_err("a build that does not hold every declared bin is no install");
    assert!(
        error.text().contains("fd"),
        "the failure names the bin the crate was to hold: {error}"
    );
    assert!(
        !the_versions_directory(&rig).exists(),
        "nothing is given the version's name"
    );
    assert!(
        !staging_dir_of(&the_versions_directory(&rig)).exists(),
        "a build whose declared program is missing removes its hidden directory too"
    );
}

#[test]
fn a_second_install_builds_again_after_the_first_ones_build_failed() {
    let rig: Rig = one_tool_built_from_a_git_source();
    rig.runner
        .fail("cargo install --git", "error: failed to fetch");
    let first: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(first.failed.len(), 1, "{first:?}");
    assert!(
        !rig.scope.exposure_dir.join("fd").exists(),
        "nothing is exposed after the failed build"
    );
    assert_eq!(
        first.not_installed.len(),
        1,
        "the tool counts as not installed: {first:?}"
    );
    assert!(
        first.missing_bins.is_empty(),
        "the bin is named with the tool that is not installed, not as an unresolved link: {first:?}"
    );
    let building: FakeRunner = FakeRunner::new();
    building.on("cargo install --git", a_build_that_finishes());
    let second: SyncReport = sync_tools(&context_with(&rig, &building), None);
    assert_eq!(
        build_lines(&building).len(),
        1,
        "the second install starts the build the first one did not finish"
    );
    assert_eq!(second.installed, vec!["cargo:fd-find".to_string()]);
    assert!(second.missing_bins.is_empty(), "{second:?}");
    assert!(second.not_installed.is_empty(), "{second:?}");
    assert!(
        the_versions_directory(&rig)
            .join("bin")
            .join("fd")
            .is_file(),
        "the second build's copy is at the version's name"
    );
}

#[test]
fn a_tool_that_is_not_installed_and_whose_bin_resolves_nowhere_counts_as_failed() {
    let rig: Rig = one_tool_built_from_a_git_source();
    fs::create_dir_all(the_versions_directory(&rig))
        .expect("make the directory an earlier release's failed build left");
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(
        report.failed.len(),
        1,
        "a tool whose install did not happen counts as not installed: {report:?}"
    );
    assert_eq!(report.unchanged, Vec::<String>::new(), "{report:?}");
    assert_eq!(
        report.not_installed.len(),
        1,
        "the report says the tool counts as not installed: {report:?}"
    );
    assert!(
        report.not_installed[0].contains("the bin `fd`")
            && report.not_installed[0].contains("counts as not installed"),
        "the sentence names the program the plan declares: {report:?}"
    );
    assert!(
        report.missing_bins.is_empty(),
        "the bin is named with the tool that is not installed, not as an unresolved link: {report:?}"
    );
}

/// What:
/// A version's name that carries the marker and lost a declared program is replaced by the fresh build,
/// so one install repairs what `list` reads as drift.
/// Why:
/// The publish asked the version's name for the marker alone,
/// so a marked copy that lost a program made every install build the tool and throw the build away as already there,
/// while `list` read drift for ever (the second-pass read of `0.2.7-alpha.23`,
/// H1).
/// The state is the one that read planted:
/// a finished install,
/// then its declared program deleted.
#[test]
fn a_marked_copy_that_lost_a_declared_program_is_replaced_by_the_fresh_build() {
    let rig: Rig = one_tool_built_from_a_git_source();
    rig.runner
        .on("cargo install --git", a_build_that_finishes());
    let first: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(
        first.installed,
        vec!["cargo:fd-find".to_string()],
        "{first:?}"
    );
    let version_dir: PathBuf = the_versions_directory(&rig);
    fs::remove_file(version_dir.join("bin").join("fd"))
        .expect("delete the declared program the marker was written for");
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        None,
        "the marker without its program is what `list` reads as drift"
    );
    let repairing: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(
        build_lines(&rig.runner).len(),
        2,
        "the repairing install built the version again"
    );
    assert!(
        version_dir.join("bin").join("fd").is_file(),
        "the fresh build replaced the copy that lost its program instead of being dropped as already there"
    );
    assert_eq!(
        repairing.installed,
        vec!["cargo:fd-find".to_string()],
        "{repairing:?}"
    );
    assert!(repairing.failed.is_empty(), "{repairing:?}");
    assert!(repairing.missing_bins.is_empty(), "{repairing:?}");
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        Some("1.2.3".to_string()),
        "one install repairs the state, and `list` reads the tool as installed"
    );
    assert!(
        rig.scope.exposure_dir.join("fd").exists(),
        "the exposure folder links the program the install put back"
    );
}

/// What:
/// Two installs in a row leave `list` reading the tool as installed.
/// Why:
/// The repairing install above must not be the only state that reads ok:
/// the second sync of a finished version has to find it finished and build nothing,
/// which is the positive control of "the question the publish asks is the question `list` asks".
#[test]
fn two_installs_in_a_row_leave_list_reading_ok() {
    let rig: Rig = one_tool_built_from_a_git_source();
    rig.runner
        .on("cargo install --git", a_build_that_finishes());
    let first: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(
        first.installed,
        vec!["cargo:fd-find".to_string()],
        "{first:?}"
    );
    let second: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(
        build_lines(&rig.runner).len(),
        1,
        "the second install found the version finished and started no build"
    );
    assert_eq!(
        second.unchanged,
        vec!["cargo:fd-find".to_string()],
        "{second:?}"
    );
    assert!(second.failed.is_empty(), "{second:?}");
    assert!(second.missing_bins.is_empty(), "{second:?}");
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        Some("1.2.3".to_string()),
        "two installs in a row leave `list` reading ok"
    );
}

/// What:
/// A working build an earlier release left for this route is adopted by writing the marker,
/// with no rebuild.
/// Why:
/// That release wrote no completion marker,
/// so `list` reads the version as absent and the first install after upgrading rebuilt a working tool from source,
/// which fails the daily run on every day the rebuild cannot succeed (the second-pass read of `0.2.7-alpha.23`,
/// M2).
/// The state is cargo's own record beside every declared program,
/// which cargo writes only after it moved every program into place.
#[test]
fn an_earlier_releases_finished_build_is_adopted_without_a_build() {
    let rig: Rig = one_tool_built_from_a_git_source();
    let version_dir: PathBuf = the_versions_directory(&rig);
    finish_install(&version_dir, "fd-find", "1.2.3", &["fd"]);
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        None,
        "a version directory an earlier release left carries no marker, so `list` reads it as absent"
    );
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(
        build_lines(&rig.runner).len(),
        0,
        "the finished build was adopted instead of being built again"
    );
    assert_eq!(
        report.installed,
        vec!["cargo:fd-find".to_string()],
        "{report:?}"
    );
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(
        version_dir.join(COMPLETE_MARKER).is_file(),
        "the adopted build is given the marker a finished build carries"
    );
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        Some("1.2.3".to_string()),
        "`list` reads the adopted build as installed"
    );
    let second: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(
        build_lines(&rig.runner).len(),
        0,
        "a second install builds nothing either"
    );
    assert_eq!(
        second.unchanged,
        vec!["cargo:fd-find".to_string()],
        "{second:?}"
    );
}

/// What:
/// The empty record files a killed build leaves,
/// beside its programs,
/// are not a finished build.
/// Why:
/// `InstallTracker::load` creates `.crates.toml` and `.crates2.json` before cargo compiles anything,
/// so a kill leaves both at zero bytes with whatever programs it had placed;
/// adopting that state would take a partial build for a finished one.
#[test]
fn a_killed_builds_empty_record_beside_its_programs_is_built_again() {
    let rig: Rig = one_tool_built_from_a_git_source();
    rig.runner
        .on("cargo install --git", a_build_that_finishes());
    let version_dir: PathBuf = the_versions_directory(&rig);
    write_executable(&version_dir.join("bin").join("fd"));
    fs::write(version_dir.join(".crates.toml"), "")
        .expect("write the empty record a killed build leaves");
    fs::write(version_dir.join(".crates2.json"), "")
        .expect("write the empty second record a killed build leaves");
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(
        build_lines(&rig.runner).len(),
        1,
        "a record cargo created and never filled is what a kill leaves, so the build runs again"
    );
    assert_eq!(
        report.installed,
        vec!["cargo:fd-find".to_string()],
        "{report:?}"
    );
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        Some("1.2.3".to_string()),
        "the rebuilt copy is what `list` reads"
    );
}

/// What:
/// A record that names a declared program the directory no longer holds is not adopted.
/// Why:
/// The record is cargo's account of what it placed,
/// so a program it names and the directory lacks was lost after the install,
/// and the rebuild is what puts it back.
#[test]
fn a_record_beside_a_lost_program_is_not_adopted() {
    let rig: Rig = one_tool_built_from_a_git_source();
    rig.runner
        .on("cargo install --git", a_build_that_finishes());
    let version_dir: PathBuf = the_versions_directory(&rig);
    finish_install(&version_dir, "fd-find", "1.2.3", &["fd"]);
    fs::remove_file(version_dir.join("bin").join("fd"))
        .expect("delete the program cargo's record names");
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(
        build_lines(&rig.runner).len(),
        1,
        "the lost program makes this a rebuild rather than an adoption"
    );
    assert_eq!(
        report.installed,
        vec!["cargo:fd-find".to_string()],
        "{report:?}"
    );
    assert!(version_dir.join("bin").join("fd").is_file());
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        Some("1.2.3".to_string()),
        "`list` reads the rebuilt copy as installed"
    );
}
