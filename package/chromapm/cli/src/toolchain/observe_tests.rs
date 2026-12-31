//! Unit tests of the per-route observers and the status report,
//! against a recording fake runner and a disposable scope.
//! Every test also asserts what was started,
//! which proves nothing reached the real host.

use std::fs;

use super::cargo_installs::version_directory;
use super::context::Host;
use super::fakes::{
    Rig,
    write_executable,
};
use super::fakes_cargo::finish_install;
use super::layout::{
    ANDROID_PACKAGE_RECORD,
    tool_install_dir,
};
use super::model::OsFamily;
use super::observe::{
    format_status,
    observe_all,
    observe_tool,
    satisfies_lock,
};
use super::sync::{
    SyncReport,
    sync_tools,
};

#[test]
fn a_cargo_binstall_tool_is_read_from_its_version_directory_without_starting_a_program() {
    let rig = Rig::new();
    let tool = rig.lock.tool("cargo:fd-find").expect("tool").clone();
    finish_install(
        &version_directory(&rig.scope.toolchain_root, "fd-find", "1.2.3"),
        "fd-find",
        "1.2.3",
        &["fd"],
    );
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("1.2.3".to_string())
    );
    assert!(
        rig.runner.calls().is_empty(),
        "neither `cargo binstall --list` nor the shared cargo home is read"
    );
}

#[test]
fn a_cargo_binstall_tool_without_a_finished_install_in_its_directory_is_absent() {
    let rig = Rig::new();
    let tool = rig.lock.tool("cargo:fd-find").expect("tool").clone();
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None
    );
    fs::create_dir_all(
        version_directory(&rig.scope.toolchain_root, "fd-find", "1.2.3").join("bin"),
    )
    .expect("make");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "no cargo record, so the install did not finish"
    );
}

#[test]
fn the_shared_cargo_home_record_is_not_read_for_the_binstall_route() {
    let rig = Rig::new();
    let tool = rig.lock.tool("cargo:fd-find").expect("tool").clone();
    fs::create_dir_all(rig.scope.home.join(".cargo")).expect("make");
    fs::write(
        rig.scope.home.join(".cargo").join(".crates.toml"),
        "[v1]\n\"fd-find 1.2.3 (registry+x)\" = [\"fd\"]\n",
    )
    .expect("write");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "the legacy install belongs to the trees still on the TypeScript toolchain"
    );
}

#[test]
fn the_toolchain_environment_leads_path_with_the_exposure_directory_and_sets_home() {
    let rig = Rig::new();
    let tool = rig.lock.tool("rust").expect("tool").clone();
    observe_tool(&rig.context(), &tool).expect("the observer answers");
    let call = &rig.runner.calls()[0];
    let env = call.env.as_ref().expect("an explicit environment");
    assert_eq!(
        env.get("HOME").map(String::as_str),
        Some(rig.scope.home.to_str().expect("utf-8"))
    );
    let path = env.get("PATH").expect("PATH");
    assert!(
        path.starts_with(rig.scope.exposure_dir.to_str().expect("utf-8")),
        "{path}"
    );
}

#[test]
fn an_npm_tool_is_absent_until_pnpm_is_installed_and_then_read_from_its_json_listing() {
    let rig = Rig::new();
    let tool = rig.lock.tool("npm:wrangler").expect("tool").clone();
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None
    );
    assert!(
        rig.runner.calls().is_empty(),
        "no pnpm is installed, so nothing is started"
    );

    let pnpm_home = rig.scope.toolchain_bin_dir.join("pnpm");
    write_executable(&pnpm_home);
    rig.runner.answer(
        "pnpm list --global",
        "[{\"dependencies\": {\"wrangler\": {\"version\": \"4.1.0\"}}}]",
        0,
    );
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("4.1.0".to_string())
    );
}

/// pnpm writes the links of a global package relative to the spelling of its home,
/// and the store's spelling is the physical one (mise canonicalizes it):
/// a home reached through a symbolic link makes `pnpm add --global` write dangling links,
/// which `pnpm list --global` then cannot read.
/// So the listing runs with `PNPM_HOME` in its physical spelling.
#[cfg(unix)]
#[test]
fn the_npm_listing_runs_with_the_physical_spelling_of_the_pnpm_home() {
    let (rig, canonical_home) = Rig::through_symlinked_home();
    write_executable(&rig.scope.toolchain_bin_dir.join("pnpm"));
    rig.runner
        .answer("pnpm list --global", "[{\"dependencies\": {}}]", 0);
    let tool = rig.lock.tool("npm:wrangler").expect("tool").clone();
    observe_tool(&rig.context(), &tool).expect("the observer answers");
    let call = &rig.runner.calls()[0];
    let env = call.env.as_ref().expect("an explicit environment");
    let physical_pnpm_home = canonical_home.join(".local").join("share").join("pnpm");
    assert_eq!(
        env.get("PNPM_HOME").map(String::as_str),
        Some(physical_pnpm_home.to_str().expect("utf-8"))
    );
    let path = env.get("PATH").expect("PATH");
    let physical_bin = physical_pnpm_home.join("bin");
    assert!(
        std::env::split_paths(path).any(|directory| return directory == physical_bin),
        "pnpm refuses a global bin directory that PATH does not hold in the spelling of PNPM_HOME: {path}"
    );
}

#[test]
fn an_npm_listing_that_is_not_json_reads_as_absent() {
    let rig = Rig::new();
    write_executable(&rig.scope.toolchain_bin_dir.join("pnpm"));
    rig.runner.answer("pnpm list", "ERR_PNPM_SOMETHING", 1);
    let tool = rig.lock.tool("npm:wrangler").expect("tool").clone();
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None
    );
}

#[test]
fn a_python_tool_is_read_from_the_uv_tool_list_by_its_underscored_name() {
    let rig = Rig::new();
    rig.install_binary("uv", "uv");
    rig.runner
        .answer("uv tool list", "slopo v0.9.0\n- slopo\n", 0);
    let tool = rig.lock.tool("pipx:slopo").expect("tool").clone();
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("0.9.0".to_string())
    );
}

#[test]
fn a_python_tool_is_absent_when_uv_itself_is_not_installed() {
    let rig = Rig::new();
    let tool = rig.lock.tool("pipx:slopo").expect("tool").clone();
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None
    );
}

/// A toolchain row names a channel,
/// and rustup resolves that channel to the toolchain it installed:
/// the observation asks `rustup which` about the channel and reports the channel,
/// so a dated install of the same channel is never renamed into this row's toolchain.
#[test]
fn a_rust_toolchain_is_the_one_rustup_resolves_for_the_channel_the_row_names() {
    let rig = Rig::new();
    let tool = rig.lock.tool("rust").expect("tool").clone();
    let rustc = format!(
        "{}/.rustup/toolchains/nightly-2026-10-30-x86_64-unknown-linux-gnu/bin/rustc\n",
        rig.scope.home.display()
    );
    rig.runner.answer(
        "rustup which --toolchain nightly-2026-10-30 rustc",
        &rustc,
        0,
    );
    let observed = observe_tool(&rig.context(), &tool).expect("the observer answers");
    assert_eq!(observed, Some("nightly-2026-10-30".to_string()));
    assert!(
        satisfies_lock(&tool, observed.as_deref().expect("observed")),
        "the channel the row names satisfies it"
    );
    let listing: Vec<String> = rig.runner.lines();
    assert!(
        listing
            .iter()
            .all(|line| return !line.starts_with("rustup toolchain list")),
        "no name is matched by prefix: {listing:?}"
    );
    let call = &rig.runner.calls()[0];
    let env = call.env.as_ref().expect("an explicit environment");
    assert_eq!(
        env.get("RUSTUP_AUTO_INSTALL").map(String::as_str),
        Some("0"),
        "the query cannot install: {call:?}"
    );
}

/// The row names `stable` and records the release that channel resolved to (`1.90.0`):
/// the toolchain is the channel,
/// and a `1.90.0` install is another toolchain.
#[test]
fn a_toolchain_of_the_recorded_release_is_not_the_channel_the_row_names() {
    let rig = Rig::new();
    let mut tool = rig.lock.tool("rust").expect("tool").clone();
    tool.declaration.package_id = Some("stable".to_string());
    tool.version = "1.90.0".to_string();
    // rustup resolves `stable`, not `1.90.0`; asking about the release is answered as another channel.
    let rustc = format!(
        "{}/.rustup/toolchains/1.90.0-x86_64-unknown-linux-gnu/bin/rustc\n",
        rig.scope.home.display()
    );
    rig.runner
        .answer("rustup which --toolchain 1.90.0 rustc", &rustc, 0);
    rig.runner.fail(
        "rustup which --toolchain stable rustc",
        "error: toolchain 'stable-x86_64-unknown-linux-gnu' is not installed",
    );
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "`stable` is not installed, and 1.90.0 is another toolchain"
    );
}

/// A row naming a bare channel is not the dated install of that channel:
/// `rustup which --toolchain nightly` fails when only `nightly-2026-10-30` is installed.
#[test]
fn a_bare_channel_is_not_a_dated_install_of_that_channel() {
    let rig = Rig::new();
    let mut tool = rig.lock.tool("rust").expect("tool").clone();
    tool.declaration.package_id = Some("nightly".to_string());
    tool.version = "nightly-2026-10-30".to_string();
    rig.runner.answer(
        "rustup toolchain list",
        "nightly-2026-10-30-x86_64-unknown-linux-gnu\n",
        0,
    );
    rig.runner.fail(
        "rustup which --toolchain nightly rustc",
        "error: toolchain 'nightly-x86_64-unknown-linux-gnu' is not installed",
    );
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "the dated install is not the channel `nightly`"
    );
}

/// A channel whose text is not the locked release must still hold that release:
/// `stable` at `1.91.0` is not the `1.90.0` the lock records.
#[test]
fn a_channel_holding_another_release_does_not_satisfy_a_lock_that_names_one() {
    let rig = Rig::new();
    let mut tool = rig.lock.tool("rust").expect("tool").clone();
    tool.declaration.package_id = Some("stable".to_string());
    tool.version = "1.90.0".to_string();
    rig.runner.answer(
        "rustup which --toolchain stable rustc",
        "/rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/rustc\n",
        0,
    );
    rig.runner
        .answer("rustc --version", "rustc 1.91.0 (abc 2026-10-01)\n", 0);
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "the channel holds 1.91.0, which is not the release the lock records"
    );
}

/// The same channel at the locked release satisfies it.
#[test]
fn a_channel_holding_the_locked_release_satisfies_the_lock() {
    let rig = Rig::new();
    let mut tool = rig.lock.tool("rust").expect("tool").clone();
    tool.declaration.package_id = Some("stable".to_string());
    tool.version = "1.90.0".to_string();
    rig.runner.answer(
        "rustup which --toolchain stable rustc",
        "/rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/rustc\n",
        0,
    );
    rig.runner
        .answer("rustc --version", "rustc 1.90.0 (def 2026-09-01)\n", 0);
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("stable".to_string())
    );
}

/// A dated channel is its own release:
/// that channel's compiler reports a nightly release with a commit date,
/// which names no channel date,
/// so nothing is compared and no compiler runs.
#[test]
fn a_dated_channel_is_read_without_asking_the_compiler_which_release_it_holds() {
    let rig = Rig::new();
    let tool = rig.lock.tool("rust").expect("tool").clone();
    rig.runner.answer(
        "rustup which --toolchain nightly-2026-10-30 rustc",
        "/rustup/toolchains/nightly-2026-10-30-x86_64-unknown-linux-gnu/bin/rustc\n",
        0,
    );
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("nightly-2026-10-30".to_string())
    );
    let lines: Vec<String> = rig.runner.lines();
    assert!(
        lines.iter().all(|line| return !line.contains("--version")),
        "a dated channel needs no compiler run: {lines:?}"
    );
}

/// A query that failed proves nothing,
/// whatever it printed;
/// an answer with no path proves nothing either.
#[test]
fn a_failed_or_empty_rustup_which_leaves_the_toolchain_absent() {
    let failed = Rig::new();
    let tool = failed.lock.tool("rust").expect("tool").clone();
    let rustc = format!(
        "{}/.rustup/toolchains/nightly-2026-10-30-x86_64-unknown-linux-gnu/bin/rustc\n",
        failed.scope.home.display()
    );
    failed.runner.answer_streams(
        "rustup which --toolchain nightly-2026-10-30 rustc",
        &rustc,
        "error: something else went wrong",
        1,
    );
    assert_eq!(
        observe_tool(&failed.context(), &tool).expect("the observer answers"),
        None,
        "a failed query certifies nothing"
    );
    let silent = Rig::new();
    silent
        .runner
        .answer("rustup which --toolchain nightly-2026-10-30 rustc", "", 0);
    assert_eq!(
        observe_tool(&silent.context(), &tool).expect("the observer answers"),
        None,
        "no path is no proof"
    );
}

#[test]
fn a_bin_sourced_tool_is_read_from_bin_list_with_the_scope_config() {
    let rig = Rig::new();
    rig.install_binary("bin", "bin");
    rig.runner
        .answer("bin list", "/x/pnpm  v1.2.3  https://example.test  ok\n", 0);
    let tool = rig.lock.tool("pnpm").expect("tool").clone();
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("1.2.3".to_string())
    );
    let call = &rig.runner.calls()[0];
    let env = call.env.as_ref().expect("an explicit environment");
    assert_eq!(
        env.get("BIN_CONFIG").map(String::as_str),
        Some(rig.scope.bin_config_file.to_str().expect("utf-8"))
    );
}

#[test]
fn a_bin_sourced_tool_is_absent_without_the_bin_cli() {
    let rig = Rig::new();
    let tool = rig.lock.tool("pnpm").expect("tool").clone();
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None
    );
    assert!(rig.runner.calls().is_empty());
}

#[test]
fn an_archive_tool_is_its_version_directory() {
    let rig = Rig::new();
    let tool = rig.lock.tool("node").expect("tool").clone();
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None
    );
    fs::create_dir_all(
        tool_install_dir(&rig.scope.toolchain_root, "node", "0.9.0").expect("a plain name"),
    )
    .expect("make");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("0.9.0".to_string()),
        "another version is reported as the observed one"
    );
    fs::create_dir_all(
        tool_install_dir(&rig.scope.toolchain_root, "node", "1.2.3").expect("a plain name"),
    )
    .expect("make");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("1.2.3".to_string())
    );
}

/// What:
/// A Go-installed tool is read from the executables `go install` writes into its `bin` directory (the `GOBIN` the route
/// sets),
/// not from the version directory.
/// Why:
/// The route creates that directory before `go` runs,
/// so the directory alone answers "installed" for a tool whose binaries are missing,
/// and every later `install` would skip it.
#[test]
fn a_go_tool_is_absent_until_its_gobin_holds_the_executable_go_writes() {
    let rig = Rig::new();
    let mut tool = rig.tool("cargo:fd-find");
    tool.declaration.route = super::model::Route::GoInstall;
    let install = tool_install_dir(&rig.scope.toolchain_root, "cargo:fd-find", "1.2.3")
        .expect("a plain name");
    fs::create_dir_all(install.join("bin")).expect("make the gobin the route makes before go runs");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "an empty gobin is not an installed tool"
    );
    write_executable(&install.join("bin").join("fd"));
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("1.2.3".to_string())
    );
    assert!(
        rig.runner.calls().is_empty(),
        "the observation starts nothing"
    );
}

/// The other half of the same rule:
/// a declaration that names no binary is read from any executable in its `bin` directory,
/// so a `go install` that wrote nothing is still absent.
#[test]
fn a_go_tool_with_no_declared_bin_is_read_from_any_executable_in_its_gobin() {
    let rig = Rig::new();
    let mut tool = rig.tool("cargo:fd-find");
    tool.declaration.route = super::model::Route::GoInstall;
    tool.declaration.bins = Vec::new();
    let install = tool_install_dir(&rig.scope.toolchain_root, "cargo:fd-find", "1.2.3")
        .expect("a plain name");
    fs::create_dir_all(install.join("bin")).expect("make");
    fs::write(install.join("bin").join("notes"), "not a program")
        .expect("write a file no one can run");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "a file no one can run is not an installed program"
    );
    write_executable(&install.join("bin").join("anything"));
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("1.2.3".to_string())
    );
}

/// A Go tool left at an older version is reported by that version,
/// the way every other directory route reports one,
/// but only when that version's `bin` directory holds its executable.
#[test]
fn a_go_tool_is_read_from_an_older_version_that_still_holds_its_executable() {
    let rig = Rig::new();
    let mut tool = rig.tool("cargo:fd-find");
    tool.declaration.route = super::model::Route::GoInstall;
    let older = tool_install_dir(&rig.scope.toolchain_root, "cargo:fd-find", "0.9.0")
        .expect("a plain name");
    fs::create_dir_all(older.join("bin")).expect("make");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "a version directory holding no executable is not an install"
    );
    write_executable(&older.join("bin").join("fd"));
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("0.9.0".to_string()),
        "the older finished version is what there is"
    );
}

#[test]
fn the_android_sdk_is_present_when_its_programs_and_every_package_the_plan_names_are_there() {
    let rig = Rig::new();
    let tool = rig.lock.tool("android-sdk").expect("tool").clone();
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None
    );
    let sdk =
        tool_install_dir(&rig.scope.toolchain_root, "android-sdk", "23.0").expect("a plain name");
    fs::create_dir_all(sdk.join("cmdline-tools").join("23.0"))
        .expect("make the command-line tools' directory");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "the command-line tools are unpacked before `android sdk install` runs the packages, so the directory alone \
         proves nothing: the declared programs are what the plan asks an install to expose"
    );
    write_executable(
        &sdk.join("cmdline-tools")
            .join("23.0")
            .join("bin")
            .join("sdkmanager"),
    );
    write_executable(&sdk.join("platform-tools").join("adb"));
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "every declared program is there and neither package the plan names carries the SDK's record of itself, so \
         the package step that would have written them did not end"
    );
    for package in ["platform-tools", "platforms/android-37.0"] {
        let directory = sdk.join(package);
        fs::create_dir_all(&directory).expect("make the package's directory");
        fs::write(directory.join(ANDROID_PACKAGE_RECORD), b"").expect("write the SDK's record");
    }
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("23.0".to_string()),
        "the declared programs and the SDK's record of every package the plan names are what an install of this \
         route holds"
    );
}

#[test]
fn the_status_report_marks_matches_and_drift_and_skips_tools_for_other_operating_systems() {
    let mut rig = Rig::new();
    finish_install(
        &version_directory(&rig.scope.toolchain_root, "fd-find", "1.2.3"),
        "fd-find",
        "1.2.3",
        &["fd"],
    );
    rig.host = Host {
        platform: "macos-arm64".to_string(),
        family: Some(OsFamily::Macos),
        rustup_host: std::cell::RefCell::new(None),
    };
    let observations = observe_all(&rig.context(), &rig.lock.tools).expect("the observer answers");
    assert!(
        observations
            .iter()
            .all(|observation| return observation.id != "cargo:monochromatic-chromapm"),
        "linux-only tool is skipped on macOS"
    );
    let fd = observations
        .iter()
        .find(|observation| return observation.id == "cargo:fd-find")
        .expect("fd");
    assert!(fd.in_sync);
    let node = observations
        .iter()
        .find(|observation| return observation.id == "node")
        .expect("node");
    assert!(!node.in_sync);
    assert_eq!(node.observed, None);

    let text = format_status(&observations);
    assert!(text.contains("ok      cargo:fd-find  1.2.3\n"), "{text}");
    assert!(
        text.contains("drift   node  locked=1.2.3  observed=(absent)\n"),
        "{text}"
    );
    assert!(
        text.contains("tools drifted from chromapm.lock.json"),
        "{text}"
    );
}

#[test]
fn a_fully_matching_report_says_so() {
    let observations = vec![super::observe::Observation {
        id: "a".to_string(),
        locked: "1".to_string(),
        observed: Some("1".to_string()),
        in_sync: true,
        missing_parts: Vec::new(),
        build_run: None,
    }];
    assert!(
        format_status(&observations)
            .ends_with("chromapm list: 1 tool in sync with chromapm.lock.json\n")
    );
}

#[test]
fn an_observed_version_satisfies_a_repository_published_lock_by_the_alpha_number_read_as_a_number()
{
    let rig = Rig::new();
    let tool = rig.tool("cargo:monochromatic-chromapm");
    let mut locked = tool.clone();
    locked.version = "0.4.5-alpha.10".to_string();
    assert!(
        !super::observe::satisfies_lock(&locked, "0.4.5-alpha.9"),
        "alpha.9 is older than the locked alpha.10"
    );
    locked.version = "0.4.5-alpha.9".to_string();
    assert!(
        super::observe::satisfies_lock(&locked, "0.4.5-alpha.10"),
        "alpha.10 is newer than the locked alpha.9"
    );
}

/// The `bin` downloader of the bin-sourced route,
/// as the fake toolchain would have installed it.
fn install_bin_downloader(rig: &Rig) -> std::path::PathBuf {
    let tool = rig.lock.tool("bin").expect("the downloader tool");
    let directory: std::path::PathBuf =
        tool_install_dir(&rig.scope.toolchain_root, "bin", &tool.version)
            .expect("an install directory");
    let path: std::path::PathBuf = directory.join("bin");
    write_executable(&path);
    return path;
}

/// The positive control:
/// a row on standard output of a successful listing is read as the installed version.
/// Why:
/// A null result from the two tests below counts only when this one moves.
#[test]
fn a_bin_listing_row_on_stdout_is_read_as_installed() {
    let rig = Rig::new();
    let tool = rig.lock.tool("pnpm").expect("tool").clone();
    install_bin_downloader(&rig);
    rig.runner
        .answer("bin list", "pnpm  10.1.0  https://registry.example/pnpm", 0);
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("10.1.0".to_string())
    );
}

/// A row printed on stderr is not a listing:
/// every other observer reads stdout only,
/// and a diagnostic that happens to look like a row must not be recorded as an installed version.
#[test]
fn a_bin_listing_row_on_stderr_is_not_read_as_installed() {
    let rig = Rig::new();
    let tool = rig.lock.tool("pnpm").expect("tool").clone();
    install_bin_downloader(&rig);
    rig.runner.answer_streams(
        "bin list",
        "",
        "pnpm  10.1.0  https://registry.example/pnpm",
        0,
    );
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None
    );
}

/// A failed listing is read as absent,
/// not as installed:
/// a run that exited non-zero proves nothing about what is installed.
#[test]
fn a_failed_bin_listing_is_read_as_absent() {
    let rig = Rig::new();
    let tool = rig.lock.tool("pnpm").expect("tool").clone();
    install_bin_downloader(&rig);
    rig.runner.answer_streams(
        "bin list",
        "pnpm  10.1.0  https://registry.example/pnpm",
        "",
        1,
    );
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None
    );
}

/// What:
/// The two record files a kill leaves at zero bytes,
/// beside the programs cargo had placed,
/// are not an installed tool.
/// Why:
/// Cargo's own tracker creates `.crates.toml` and `.crates2.json` when it loads them at the start of an install
/// (`src/ops/common_for_install_and_uninstall.rs` of cargo `ae8f06eb41b8c4a534d0f280f1b9d287f45ead73`,
/// `InstallTracker::load`),
/// so a kill leaves both empty with whatever programs it had moved into `bin`.
/// The second-pass read of `0.2.7-alpha.23` (L2) ran that state on a release build and found it read as drift and
/// retried each run,
/// but no control held it.
#[test]
fn a_record_two_files_a_kill_emptied_are_not_an_installed_tool() {
    let rig = Rig::new();
    let tool = rig.lock.tool("cargo:fd-find").expect("tool").clone();
    let directory = version_directory(&rig.scope.toolchain_root, "fd-find", "1.2.3");
    write_executable(&directory.join("bin").join("fd"));
    fs::write(directory.join(".crates.toml"), "").expect("write the emptied record");
    fs::write(directory.join(".crates2.json"), "").expect("write the emptied second record");
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        None,
        "a record with nothing in it names no finished install"
    );
    let only: Vec<String> = vec!["cargo:fd-find".to_string()];
    let report: SyncReport = sync_tools(&rig.context(), Some(&only));
    assert_eq!(
        report.installed,
        vec!["cargo:fd-find".to_string()],
        "{report:?}"
    );
    assert!(
        rig.runner
            .lines()
            .iter()
            .any(|line| return line.starts_with("cargo binstall")),
        "the next run retries the install rather than counting the tool unchanged"
    );
    finish_install(&directory, "fd-find", "1.2.3", &["fd"]);
    assert_eq!(
        observe_tool(&rig.context(), &tool).expect("the observer answers"),
        Some("1.2.3".to_string()),
        "the same two files carrying cargo's record name an installed tool, so this control tells the two apart"
    );
}
