//! What:
//! One control per install route for the rule `list` keeps after issue 6682:
//! a tool is installed only when what the plan exposes for it exists,
//! and a failed install of the route must not read as an installed tool.
//! Why:
//! The issue was found on the route that builds from a Git source,
//! and the same question has to be asked of every other route with a control,
//! because each route leaves its own record and only that record decides.
//! The record each route leaves,
//! and what this file shows of it:
//!
//! - `cargo-binstall`:
//! cargo's own `.crates.toml` in the crate's version directory,
//! so a directory without that record is absent (`a_registry_crate_...`).
//! - `cargo-git`:
//! the completion marker and the executables the plan declares,
//! in the version directory
//!   (`cargo_git_tests`,
//! and `a_git_build_...` here).
//! - `archive`:
//! the version directory,
//! which the unpacking only reaches by a rename after it finished
//!   (`an_archive_...`).
//! - `pnpm` and `uv`:
//! the manager's own listing,
//! which the install reads back
//!   (`an_npm_tool_...`,
//! `a_pipx_tool_...`).
//! - `go-install`:
//! the executables a Go install writes into the `GOBIN` it is given (`a_go_tool_...`).
//! - `bin-sourced`:
//! `bin list`,
//! which names the programs it installed (`a_bin_sourced_tool_...`).
//! - `rustup-toolchain`:
//! `rustup which`,
//! which resolves the row's channel or answers nothing
//!   (`a_rust_toolchain_...`).
//! - `android-sdk`:
//! the command-line tools' directory,
//! every program the plan declares,
//! and the SDK's record of every package the plan names
//!   (`an_android_sdk_...`,
//! and `the_packages_a_failed_package_step_left_tests` for the copy a step that failed after its last program
//! landed leaves).
//!
//! Every control runs against the recording fake runner and a disposable scope,
//! so nothing reached a real program or the real home.

use std::path::PathBuf;

use super::fakes::{
    Rig,
    write_executable,
};
use super::fakes_cargo::fake_git_build;
use super::hash::sha256_hex;
use super::install::install_tool;
use super::model::{
    Artifact,
    Request,
    Route,
};
use super::observe::observe_tool;

/// Gives one tool of the rig's lock an artifact row for this host,
/// with the bytes the fake network serves for it.
fn an_artifact_of(
    rig: &mut Rig,
    id: &str,
    body: &[u8],
) -> String {
    let url: String = format!("https://example.invalid/{id}/download.tar.gz");
    rig.http.serve(&url, body);
    let tool = rig
        .lock
        .tools
        .iter_mut()
        .find(|candidate| return candidate.declaration.id == id)
        .expect("the tool exists");
    tool.artifacts = vec![(
        rig.host.platform.clone(),
        Artifact {
            url: url.clone(),
            sha256: sha256_hex(body),
        },
    )];
    return url;
}

#[test]
fn a_registry_crate_cargo_binstall_could_not_install_is_absent() {
    let rig = Rig::new();
    rig.runner.fail("cargo binstall", "crate not found");
    let tool = rig.tool("cargo:fd-find");
    install_tool(&rig.context(), &tool).expect_err("the install fails");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "the version directory cargo-binstall made before it failed holds no record, so the tool is absent"
    );
}

#[test]
fn a_git_build_that_failed_is_absent() {
    let mut rig = Rig::new();
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id == "cargo:fd-find");
    rig.scope.compile_on_this_computer = true;
    rig.lock.tools[0].declaration.route = Route::CargoGit;
    rig.lock.tools[0].declaration.request =
        Request::parse("git:https://git.example/repo@ref:abc123").expect("parses");
    rig.runner
        .fail("cargo install --git", "error: failed to fetch");
    install_tool(&rig.context(), &rig.lock.tools[0]).expect_err("the build fails");
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        None,
        "a build that failed leaves no marker and no executable, so the tool is absent"
    );
}

#[test]
fn an_archive_whose_unpacking_failed_is_absent() {
    let mut rig = Rig::new();
    let body: &[u8] = b"the bytes a release of bin holds";
    an_artifact_of(&mut rig, "bin", body);
    rig.runner.fail("tar", "not in gzip format");
    let tool = rig.tool("bin");
    install_tool(&rig.context(), &tool).expect_err("the unpacking fails");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "the unpacking never reached the version's name"
    );
}

#[test]
fn an_npm_tool_pnpm_could_not_add_is_absent() {
    let rig = Rig::new();
    write_executable(&rig.scope.toolchain_bin_dir.join("pnpm"));
    rig.runner.fail("pnpm add --global", "ERR_PNPM_FETCH_404");
    rig.runner
        .answer("pnpm list --global", "[{\"dependencies\": {}}]", 0);
    let tool = rig.tool("npm:wrangler");
    install_tool(&rig.context(), &tool).expect_err("the install fails");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "the listing reads no such package, which is the same read `list` makes"
    );
}

#[test]
fn a_pipx_tool_uv_could_not_install_is_absent() {
    let rig = Rig::new();
    write_executable(&rig.scope.toolchain_bin_dir.join("uv"));
    rig.runner.fail("uv tool install", "No solution found");
    rig.runner.answer("uv tool list", "", 0);
    let tool = rig.tool("pipx:slopo");
    install_tool(&rig.context(), &tool).expect_err("the install fails");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "the listing names no such tool, which is the same read `list` makes"
    );
}

#[test]
fn a_go_tool_go_could_not_install_is_absent() {
    let mut rig = Rig::new();
    write_executable(&rig.scope.toolchain_bin_dir.join("go"));
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id == "cargo:fd-find");
    rig.scope.compile_on_this_computer = true;
    rig.lock.tools[0].declaration.route = Route::GoInstall;
    rig.lock.tools[0].declaration.request =
        Request::parse("go:example.com/fd@latest").expect("parses");
    rig.lock.tools[0].declaration.package_id = Some("example.com/fd".to_string());
    rig.runner.fail("go install", "cannot find module");
    install_tool(&rig.context(), &rig.lock.tools[0]).expect_err("the install fails");
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        None,
        "the bin directory holds none of the executables the plan declares"
    );
}

#[test]
fn a_bin_sourced_tool_the_bin_cli_could_not_install_is_absent() {
    let rig = Rig::new();
    write_executable(&rig.scope.toolchain_bin_dir.join("bin"));
    rig.runner.fail("bin install", "no such release");
    rig.runner.answer("bin list", "", 0);
    let tool = rig.tool("pnpm");
    install_tool(&rig.context(), &tool).expect_err("the install fails");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "`bin list` names no program of that tool, which is the same read `list` makes"
    );
}

#[test]
fn a_rust_toolchain_rustup_could_not_install_is_absent() {
    let rig = Rig::new();
    rig.runner
        .fail("rustup toolchain install", "error: no release found");
    let tool = rig.tool("rust");
    install_tool(&rig.context(), &tool).expect_err("the install fails");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "`rustup which` resolves no toolchain for the row's channel"
    );
}

#[test]
fn an_android_sdk_whose_package_step_failed_is_absent() {
    let mut rig = Rig::new();
    let body: &[u8] = b"the bytes the command-line tools' archive holds";
    an_artifact_of(&mut rig, "android-sdk", body);
    // The unpacking writes the `cmdline-tools` directory the route renames into the version directory.
    rig.runner.on(
        "tar",
        Box::new(|request| {
            let position: usize = request
                .args
                .iter()
                .position(|argument| return argument == "--directory")
                .expect("a directory");
            std::fs::create_dir_all(
                PathBuf::from(&request.args[position + 1])
                    .join("cmdline-tools")
                    .join("bin"),
            )
            .expect("unpack the command-line tools");
        }),
    );
    rig.runner.answer("android sdk install", "", 1);
    let tool = rig.tool("android-sdk");
    install_tool(&rig.context(), &tool).expect_err("the package step fails");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "the command-line tools were unpacked, but no program the plan declares is there"
    );
}

/// The git route's own positive control,
/// so the absence above is the failure's and not the route's:
/// a build that finished is an installed tool.
#[test]
fn a_git_build_that_finished_is_installed() {
    let mut rig = Rig::new();
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id == "cargo:fd-find");
    rig.scope.compile_on_this_computer = true;
    rig.lock.tools[0].declaration.route = Route::CargoGit;
    rig.lock.tools[0].declaration.request =
        Request::parse("git:https://git.example/repo@ref:abc123").expect("parses");
    rig.runner
        .on("cargo install --git", fake_git_build(&["fd"]));
    install_tool(&rig.context(), &rig.lock.tools[0]).expect("installed");
    assert_eq!(
        observe_tool(&rig.context(), &rig.lock.tools[0]).expect("the observer answers"),
        Some("1.2.3".to_string()),
        "the marker and the plan's executable are what an installed version of this route is"
    );
}
