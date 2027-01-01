//! Unit tests of the rule that no compiler starts on this computer unless the run was told to,
//! for each of the four ways an install could start one,
//! and of what a person reads about a tool that stays behind.

use std::fs;
use std::path::PathBuf;

use super::archive_staging::COMPLETE_MARKER;
use super::cargo_installs::version_directory;
use super::fakes::{
    Rig,
    write_executable,
};
use super::fakes_cargo::{
    fake_binstall,
    fake_git_build,
    finish_install,
};
use super::layout::{
    go_bin_dir_of,
    tool_install_dir,
};
use super::model::{
    Request,
    Route,
};
use super::sync::{
    SyncReport,
    sync_tools,
};
use super::sync_report_text::format_sync_report;

/// The tool whose install would compile;
/// the sample lock pins it at `LOCKED`.
const BEHIND: &str = "cargo:fd-find";
/// The version the sample lock pins.
const LOCKED: &str = "1.2.3";
/// The version already on the disk.
const OLD: &str = "1.0.0";
/// A second tool of the same lock,
/// which has a prebuilt archive.
const WITH_AN_ARCHIVE: &str = "cargo:other";
/// The option every line about such a tool names.
const OPTION: &str = "--compile-on-this-computer";

/// What uv 0.14.0 printed on standard error when a C extension's build ran a compiler stand-in that refused it,
/// captured on a rented machine on 2026-12-25;
/// the package,
/// compiler and path names are the capture's own.
const UV_REFUSED_A_COMPILER: &str = "error: Failed to build `cextprobe @ file:///root/uv-fence-exp-796/projects/cext`\n  cause: The build backend returned an error\n  cause: Call to `setuptools.build_meta.build_wheel` failed (exit status: 1)\n\n         [stdout]\n         running bdist_wheel\n         running build\n         running build_ext\n         building 'cextprobe' extension\n         /root/uv-fence-exp-796/bin/cc -fno-strict-overflow -Wsign-compare -DNDEBUG -g -O2 -Wall -fPIC -I/root/uv-fence-exp-796/cache/builds-v0/.tmpKpOZSZ/include -I/usr/include/python3.12 -c src/mod.c -o build/temp.linux-x86_64-cpython-312/src/mod.o\n\n         [stderr]\n         chromapm refused to start cc: this run starts no compiler unless --compile-on-this-computer is given\n         error: Command '['/root/uv-fence-exp-796/bin/cc', '-fno-strict-overflow', '-Wsign-compare', '-DNDEBUG', '-g', '-O2', '-Wall', '-fPIC', '-I/root/uv-fence-exp-796/cache/builds-v0/.tmpKpOZSZ/include', '-I/usr/include/python3.12', '-c', 'src/mod.c', '-o', 'build/temp.linux-x86_64-cpython-312/src/mod.o']' returned non-zero exit status 127.\n\nhint: Build failures usually indicate a problem with the package or the build environment\n";

/// What cargo-binstall 1.31.0 printed,
/// captured on this repository's workstation.
/// The first line is from a `--dry-run` of `uu_timeout` whose first fetcher ran out of time;
/// the rest is the whole standard output,
/// exit 94,
/// of installing `ssimulacra2_rs` 0.5.2 with `--disable-strategies compile`.
/// The crate names are the captures' own;
/// the rows under test have other names.
const NO_ARCHIVE: &str = "cargo-binstall:  WARN resolve: Timeout reached while checking fetcher GhCrateMeta: deadline has elapsed\ncargo-binstall:  INFO resolve: Resolving package: 'ssimulacra2_rs@=0.5.2'\ncargo-binstall: ERROR Fatal error:\n  \u{d7} For crate ssimulacra2_rs\n  \u{2570}\u{2500}\u{25b6} binstall::no_fallback_to_cargo_install\n      \n        \u{d7} Fallback to cargo-install is disabled\n      \n";

/// A rig whose lock holds the tool that would compile,
/// on `route`,
/// beside one that has an archive.
fn two_tools(route: Route) -> Rig {
    let mut rig: Rig = Rig::new();
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id == BEHIND);
    let mut other = rig.lock.tools[0].clone();
    other.declaration.id = WITH_AN_ARCHIVE.to_string();
    other.declaration.package_id = Some("other".to_string());
    other.declaration.bins = vec!["other".to_string()];
    let tool = &mut rig.lock.tools[0];
    tool.declaration.route = route;
    if route == Route::CargoGit {
        tool.declaration.request =
            Request::parse("git:https://git.example/repo@ref:abc123").expect("parses");
    }
    if route == Route::GoInstall {
        tool.declaration.package_id = Some("example.com/tool/cmd".to_string());
    }
    rig.lock.tools.push(other);
    let root: PathBuf = version_directory(&rig.scope.toolchain_root, "other", LOCKED);
    rig.runner.on(
        &format!("cargo binstall --no-confirm --root {}", root.display()),
        fake_binstall(&["other"]),
    );
    return rig;
}

/// Adds a `go` that is already installed,
/// which the `go-install` route needs once it may build.
fn with_go(rig: &mut Rig) {
    let mut go = rig.lock.tools[1].clone();
    go.declaration.id = "go".to_string();
    go.declaration.route = Route::Archive;
    go.declaration.bins = vec!["go".to_string()];
    rig.lock.tools.push(go);
    rig.install_binary("go", "go");
}

/// The lines the rig's runner received that start a build.
fn builds_started(rig: &Rig) -> Vec<String> {
    return rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| {
            return line.starts_with("cargo install") || line.contains("go install ");
        })
        .collect();
}

/// The old version stays linked,
/// the other tool is installed,
/// and the one line names the tool and the option.
fn assert_stayed_behind(
    rig: &Rig,
    report: &SyncReport,
    old_program: &PathBuf,
) {
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(
        report.installed,
        vec![WITH_AN_ARCHIVE.to_string()],
        "{report:?}"
    );
    assert!(old_program.is_file(), "the installed version stays");
    assert_eq!(
        fs::read_link(rig.scope.exposure_dir.join("fd")).expect("fd is linked"),
        *old_program,
        "the link reaches the version that is installed"
    );
    let text: String = format_sync_report(report);
    assert!(
        text.contains(&format!(
            "chromapm install: {BEHIND} stayed behind at {OLD} (the lock pins {LOCKED}): "
        )),
        "{text}"
    );
    assert!(
        text.contains(&format!("chromapm install {OPTION}")),
        "{text}"
    );
    assert!(
        text.lines()
            .any(|line| return line.starts_with("chromapm install: ")
                && line.ends_with(", 1 stayed behind")),
        "the summary counts the tool that stayed behind: {text}"
    );
    assert!(report.missing_bins.is_empty(), "{report:?}");
}

/// An older `go-install` copy,
/// as the route leaves it.
fn old_go_copy(rig: &Rig) -> PathBuf {
    let program: PathBuf = go_bin_dir_of(&rig.scope.toolchain_root, BEHIND, OLD)
        .expect("a plain directory name")
        .join("fd");
    write_executable(&program);
    return program;
}

#[test]
fn a_go_tool_stays_at_its_installed_version_and_no_compiler_starts() {
    let mut rig: Rig = two_tools(Route::GoInstall);
    with_go(&mut rig);
    let old: PathBuf = old_go_copy(&rig);
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(builds_started(&rig), Vec::<String>::new());
    assert_stayed_behind(&rig, &report, &old);
    assert!(
        !tool_install_dir(&rig.scope.toolchain_root, BEHIND, LOCKED)
            .expect("a plain directory name")
            .exists(),
        "nothing is made for the version that was not built"
    );
}

#[test]
fn a_go_tool_is_built_when_the_run_was_told_to_compile() {
    let mut rig: Rig = two_tools(Route::GoInstall);
    with_go(&mut rig);
    old_go_copy(&rig);
    rig.scope.compile_on_this_computer = true;
    sync_tools(&rig.context(), None);
    assert_eq!(builds_started(&rig).len(), 1, "{:?}", rig.runner.lines());
}

/// A finished `cargo-git` build of an older revision.
fn old_git_copy(rig: &Rig) -> PathBuf {
    let directory: PathBuf =
        tool_install_dir(&rig.scope.toolchain_root, BEHIND, OLD).expect("a plain directory name");
    finish_install(&directory, "fd-find", OLD, &["fd"]);
    fs::write(directory.join(COMPLETE_MARKER), format!("{BEHIND} {OLD}\n"))
        .expect("write the marker a finished build carries");
    return directory.join("bin").join("fd");
}

#[test]
fn a_git_tool_stays_at_its_installed_version_and_no_compiler_starts() {
    let rig: Rig = two_tools(Route::CargoGit);
    let old: PathBuf = old_git_copy(&rig);
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(builds_started(&rig), Vec::<String>::new());
    assert_stayed_behind(&rig, &report, &old);
}

#[test]
fn a_git_tool_is_built_when_the_run_was_told_to_compile() {
    let mut rig: Rig = two_tools(Route::CargoGit);
    old_git_copy(&rig);
    rig.scope.compile_on_this_computer = true;
    rig.runner
        .on("cargo install --git", fake_git_build(&["fd"]));
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert!(
        report.installed.iter().any(|id| return id == BEHIND),
        "{report:?}"
    );
    assert!(report.stayed_behind.is_empty(), "{report:?}");
}

/// A finished older `cargo-binstall` copy of `fd-find`,
/// and cargo-binstall finding no archive for the locked one.
fn old_crate_copy_and_no_archive(rig: &Rig) -> PathBuf {
    let directory: PathBuf = version_directory(&rig.scope.toolchain_root, "fd-find", OLD);
    finish_install(&directory, "fd-find", OLD, &["fd"]);
    let locked: PathBuf = version_directory(&rig.scope.toolchain_root, "fd-find", LOCKED);
    rig.runner.answer_streams(
        &format!("cargo binstall --no-confirm --root {}", locked.display()),
        NO_ARCHIVE,
        "",
        94,
    );
    return directory.join("bin").join("fd");
}

#[test]
fn a_crate_with_no_archive_stays_at_its_installed_version_with_the_compile_fallback_off() {
    let rig: Rig = two_tools(Route::CargoBinstall);
    let old: PathBuf = old_crate_copy_and_no_archive(&rig);
    let report: SyncReport = sync_tools(&rig.context(), None);
    let lines: Vec<String> = rig.runner.lines();
    for line in lines
        .iter()
        .filter(|line| return line.starts_with("cargo binstall"))
    {
        assert!(line.contains("--disable-strategies compile "), "{line}");
    }
    assert_stayed_behind(&rig, &report, &old);
    assert!(
        format_sync_report(&report)
            .contains("chromapm install: cargo-binstall:  WARN resolve: Timeout reached"),
        "cargo-binstall's own reason follows: {report:?}"
    );
}

#[test]
fn a_replacement_is_not_announced_for_a_tool_that_was_not_built() {
    let mut rig: Rig = two_tools(Route::GoInstall);
    with_go(&mut rig);
    old_go_copy(&rig);
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(report.warnings, Vec::<String>::new(), "{report:?}");
}

#[test]
fn a_crate_with_no_archive_keeps_binstalls_compile_fallback_when_the_run_was_told_to_compile() {
    let mut rig: Rig = two_tools(Route::CargoBinstall);
    rig.scope.compile_on_this_computer = true;
    sync_tools(&rig.context(), None);
    let lines: Vec<String> = rig.runner.lines();
    assert!(
        lines
            .iter()
            .any(|line| return line.starts_with("cargo binstall")),
        "{lines:?}"
    );
    assert!(
        !lines
            .iter()
            .any(|line| return line.contains("--disable-strategies")),
        "{lines:?}"
    );
}

#[test]
fn a_tool_with_no_installed_version_that_would_compile_is_a_failed_install() {
    let rig: Rig = two_tools(Route::CargoGit);
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert_eq!(builds_started(&rig), Vec::<String>::new());
    assert!(report.stayed_behind.is_empty(), "{report:?}");
    assert_eq!(
        report.installed,
        vec![WITH_AN_ARCHIVE.to_string()],
        "{report:?}"
    );
    assert_eq!(report.failed.len(), 1, "{report:?}");
    assert_eq!(report.failed[0].0, BEHIND);
    assert!(
        report.failed[0].1.contains("was not installed") && report.failed[0].1.contains(OPTION),
        "{report:?}"
    );
    assert_eq!(report.not_installed.len(), 1, "{report:?}");
}

/// Puts the old uv tool environment and its entrypoint on disk,
/// as a real uv 0.14.0 install leaves them,
/// and adds a stand-in `uv tool install` effect that removes whatever tool folder the request names
/// before the install fails,
/// as real uv removes the old environment before building a new version.
fn an_old_uv_tool_that_a_failed_install_would_remove(rig: &Rig) -> (PathBuf, PathBuf) {
    let real_tools: PathBuf = rig
        .scope
        .home
        .join(".local")
        .join("share")
        .join("uv")
        .join("tools");
    let real_bin: PathBuf = rig.scope.home.join(".local").join("bin");
    let old_environment: PathBuf = real_tools.join("slopo");
    let old_program: PathBuf = old_environment.join("bin").join("slopo");
    write_executable(&old_program);
    let old_entrypoint: PathBuf = real_bin.join("slopo");
    fs::create_dir_all(&real_bin).expect("make uv's bin folder");
    std::os::unix::fs::symlink(&old_program, &old_entrypoint).expect("link the old program");
    let tools_for_effect: PathBuf = real_tools.clone();
    let bin_for_effect: PathBuf = real_bin.clone();
    rig.runner.on(
        "uv tool install",
        Box::new(move |request| {
            let env = request.env.as_ref().expect("an explicit environment");
            let tool_root: PathBuf = env
                .get("UV_TOOL_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| return tools_for_effect.clone());
            let bin_dir: PathBuf = env
                .get("UV_TOOL_BIN_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| return bin_for_effect.clone());
            if tool_root == tools_for_effect {
                let _ = fs::remove_dir_all(tool_root.join("slopo"));
                let _ = fs::remove_file(bin_dir.join("slopo"));
            }
        }),
    );
    return (old_environment, old_program);
}

/// The uv rows of the sample lock,
/// with uv installed and slopo listed at `OLD`.
fn slopo_installed_at_an_older_version() -> Rig {
    let mut rig: Rig = Rig::new();
    rig.lock.tools.retain(|tool| {
        return tool.declaration.id == "uv" || tool.declaration.id == "pipx:slopo";
    });
    rig.install_binary("uv", "uv");
    rig.install_binary("uv", "uvx");
    rig.runner
        .answer("uv tool list", &format!("slopo v{OLD}\n- slopo\n"), 0);
    return rig;
}

#[test]
fn a_python_tool_whose_build_reaches_a_compiler_stays_at_its_installed_version_and_names_it() {
    let rig: Rig = slopo_installed_at_an_older_version();
    rig.runner
        .answer_streams("uv tool install", "", UV_REFUSED_A_COMPILER, 1);
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert!(
        rig.runner
            .lines()
            .iter()
            .any(|line| return line == "uv tool install --force slopo==1.2.3"),
        "{:?}",
        rig.runner.lines()
    );
    assert!(report.failed.is_empty(), "{report:?}");
    let text: String = format_sync_report(&report);
    assert!(
        text.contains("pipx:slopo stayed behind at 1.0.0"),
        "{report:?}"
    );
    assert!(
        text.contains("chromapm refused to start cc"),
        "the line names the refused compiler: {text}"
    );
    assert!(
        text.contains("chromapm install: 0 installed, 1 unchanged, 0 failed, 1 stayed behind\n"),
        "the summary counts the tool that stayed behind: {text}"
    );
}

#[test]
fn a_uv_build_that_removes_the_old_environment_and_fails_leaves_the_old_program_running() {
    let rig: Rig = slopo_installed_at_an_older_version();
    let (old_environment, old_program): (PathBuf, PathBuf) =
        an_old_uv_tool_that_a_failed_install_would_remove(&rig);
    rig.runner
        .answer_streams("uv tool install", "", UV_REFUSED_A_COMPILER, 1);
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert!(old_environment.is_dir(), "the old uv environment stays");
    assert!(old_program.is_file(), "the old uv program stays");
    assert!(
        std::process::Command::new(&old_program)
            .status()
            .expect("run the old program")
            .success(),
        "the old program still runs"
    );
    let text: String = format_sync_report(&report);
    assert!(text.contains("pipx:slopo stayed behind at 1.0.0"), "{text}");
}

#[test]
fn a_uv_install_that_removes_the_old_environment_and_fails_its_read_back_restores_it() {
    let rig: Rig = slopo_installed_at_an_older_version();
    let (old_environment, old_program): (PathBuf, PathBuf) =
        an_old_uv_tool_that_a_failed_install_would_remove(&rig);
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert!(
        old_environment.is_dir(),
        "the old uv environment is restored"
    );
    assert!(old_program.is_file(), "the old uv program is restored");
    assert!(
        std::process::Command::new(&old_program)
            .status()
            .expect("run the old program")
            .success(),
        "the old program still runs"
    );
    assert_eq!(report.failed.len(), 1, "{report:?}");
}

#[test]
fn a_leftover_uv_backup_is_put_back_before_the_next_run_reads_the_tool() {
    let rig: Rig = slopo_installed_at_an_older_version();
    let real_tools: PathBuf = rig
        .scope
        .home
        .join(".local")
        .join("share")
        .join("uv")
        .join("tools");
    let real_environment: PathBuf = real_tools.join("slopo");
    let old_program: PathBuf = real_environment.join("bin").join("slopo");
    write_executable(&old_program);
    let real_bin: PathBuf = rig.scope.home.join(".local").join("bin");
    let old_entrypoint: PathBuf = real_bin.join("slopo");
    fs::create_dir_all(&real_bin).expect("make uv's bin folder");
    std::os::unix::fs::symlink(&old_program, &old_entrypoint).expect("link the old program");
    let backup_root: PathBuf = real_tools
        .parent()
        .expect("uv's data folder")
        .join(".chromapm-uv-backup-slopo-killtest");
    fs::create_dir_all(&backup_root).expect("make the leftover backup");
    let mut manifest_fields: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    manifest_fields.insert(
        "real_environment".to_string(),
        serde_json::Value::String(real_environment.to_str().expect("text path").to_string()),
    );
    let mut entrypoint_fields: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    entrypoint_fields.insert(
        "link".to_string(),
        serde_json::Value::String(old_entrypoint.to_str().expect("text path").to_string()),
    );
    entrypoint_fields.insert(
        "target".to_string(),
        serde_json::Value::String(old_program.to_str().expect("text path").to_string()),
    );
    manifest_fields.insert(
        "entrypoints".to_string(),
        serde_json::Value::Array(vec![serde_json::Value::Object(entrypoint_fields)]),
    );
    let manifest: serde_json::Value = serde_json::Value::Object(manifest_fields);
    fs::write(backup_root.join("manifest.json"), manifest.to_string())
        .expect("write the backup record");
    fs::rename(&real_environment, backup_root.join("environment"))
        .expect("move the old environment aside");
    fs::remove_file(&old_entrypoint).expect("remove the old entrypoint");
    let tool = rig.tool("pipx:slopo");
    let observations = super::observe::observe_all(&rig.context(), &[tool])
        .expect("the observer answers after recovery");
    let observed: Option<String> = observations
        .first()
        .and_then(|observation| return observation.observed.clone());
    assert!(
        real_environment.is_dir(),
        "the old uv environment is put back"
    );
    assert!(old_program.is_file(), "the old uv program is put back");
    assert!(
        std::process::Command::new(&old_program)
            .status()
            .expect("run the old program")
            .success(),
        "the old program runs after recovery"
    );
    assert!(old_entrypoint.exists(), "the old entrypoint is put back");
    assert!(!backup_root.exists(), "the leftover backup is removed");
    assert_eq!(observed, Some("1.0.0".to_string()));
}

#[test]
fn a_python_tool_uv_fails_for_another_reason_is_a_failed_install() {
    let rig: Rig = slopo_installed_at_an_older_version();
    rig.runner.fail("uv tool install", "No solution found");
    let report: SyncReport = sync_tools(&rig.context(), None);
    assert!(report.stayed_behind.is_empty(), "{report:?}");
    assert_eq!(report.failed.len(), 1, "{report:?}");
}

#[test]
fn a_python_tool_may_be_built_when_the_run_was_told_to_compile() {
    let mut rig: Rig = slopo_installed_at_an_older_version();
    rig.scope.compile_on_this_computer = true;
    sync_tools(&rig.context(), None);
    assert!(
        rig.runner
            .lines()
            .iter()
            .any(|line| return line == "uv tool install --force slopo==1.2.3"),
        "{:?}",
        rig.runner.lines()
    );
    let install = rig
        .runner
        .calls()
        .into_iter()
        .find(|call| {
            return call.command.ends_with("uv")
                && call.args.first().map(String::as_str) == Some("tool")
                && call.args.get(1).map(String::as_str) == Some("install");
        })
        .expect("uv tool install ran");
    let env = install.env.as_ref().expect("an explicit environment");
    assert!(
        env.get("CC").is_none(),
        "CC is left alone: {:?}",
        env.get("CC")
    );
    assert!(
        env.get("CARGO").is_none(),
        "CARGO is left alone: {:?}",
        env.get("CARGO")
    );
}
