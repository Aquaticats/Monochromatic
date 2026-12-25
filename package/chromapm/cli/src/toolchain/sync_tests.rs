//! Unit tests of `install`,
//! the exposure directory and the postinstall steps,
//! against the fake runner and a disposable scope:
//! the tests assert the exact program lines started and that unchanged tools are left alone.

use std::fs;

use super::cargo_installs::{
    current_link,
    version_directory,
};
use super::context::Host;
use super::error::ErrorKind;
use super::exposure::{
    rebuild_exposure,
    run_postinstall_commands,
    run_postinstall_links,
    unresolvable_bins,
};
use super::fakes::{
    FakeHttp,
    FakeRunner,
    Rig,
    write_executable,
};
use super::fakes_cargo::finish_install;
use super::fixtures::{
    SAMPLE_PLAN,
    sample_lock,
    sample_scope_on_disk,
};
use super::launcher::{
    parse_record,
    record_path,
};
use super::model::{
    Postinstall,
    PostinstallRun,
};
use super::sync::{
    replacement_warning,
    run_sync,
    sync_order,
    sync_tools,
};
use super::sync_report_text::format_sync_report;

/// Keeps only the named tools and makes `cargo-binstall` a cargo crate,
/// so the scenario needs no `bin` CLI.
fn keep_only(
    rig: &mut Rig,
    ids: &[&str],
) {
    rig.lock
        .tools
        .retain(|tool| return ids.contains(&tool.declaration.id.as_str()));
    for tool in &mut rig.lock.tools {
        if tool.declaration.id == "cargo-binstall" {
            tool.declaration.route = super::model::Route::CargoBinstall;
        }
    }
}

/// The `bin` directory the repository-published sample tool is searched in (below its `current` link).
fn shadow_bin_dir(rig: &Rig) -> std::path::PathBuf {
    return current_link(&rig.scope.toolchain_root, "monochromatic-chromapm").join("bin");
}

/// The programs started for this test that are not the repository's worktree list.
/// Why:
/// a full sync reads the record of every worktree Git reports,
/// which asks `git` once,
/// and a control about what the managers are asked should not have to name it.
fn manager_calls(rig: &Rig) -> Vec<String> {
    return rig
        .runner
        .lines()
        .into_iter()
        .filter(|line| return !line.starts_with("git -C "))
        .collect();
}

#[test]
fn staging_tools_come_first_in_staging_order_then_the_rest_in_lock_order() {
    let lock = sample_lock();
    let ids: Vec<&str> = sync_order(&lock.tools)
        .iter()
        .map(|tool| return tool.declaration.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            "bin",
            "uv",
            "rust",
            "cargo-binstall",
            "node",
            "pnpm",
            "cargo:fd-find",
            "cargo:monochromatic-chromapm",
            "npm:wrangler",
            "pipx:slopo",
            "android-sdk"
        ]
    );
}

#[test]
fn a_replacement_warning_names_both_versions_and_only_appears_for_a_different_installed_version() {
    let warning = replacement_warning("node", &Some("25.0.0".to_string()), "26.13.0")
        .expect("a different version warns");
    assert!(
        warning.contains("node is installed at 25.0.0 but this tree's lock pins 26.13.0"),
        "{warning}"
    );
    assert_eq!(
        replacement_warning("node", &Some("v26.13.0".to_string()), "26.13.0"),
        None
    );
    assert_eq!(replacement_warning("node", &None, "26.13.0"), None);
}

#[test]
fn sync_refuses_when_the_plan_and_lock_disagree_before_starting_anything() {
    let (_directory, scope, env) = sample_scope_on_disk();
    fs::write(
        &scope.plan_file,
        SAMPLE_PLAN.replace("\"bins\": [\"fd\"]", "\"bins\": [\"fd\", \"fdfind\"]"),
    )
    .expect("edit the plan");
    let runner = FakeRunner::new();
    let http = FakeHttp::new();
    let host = Host {
        platform: "linux-x64".to_string(),
        family: Some(super::model::OsFamily::Linux),
        rustup_host: std::cell::RefCell::new(None),
    };
    let error = run_sync(&scope, &env, &runner, &http, &host).expect_err("the lock is stale");
    assert_eq!(error.kind, ErrorKind::Drift);
    assert!(
        error
            .text()
            .contains("chromapm install --lockfile-only --offline"),
        "{error}"
    );
    assert!(runner.calls().is_empty());
    assert!(http.requests().is_empty());
    assert!(!scope.toolchain_root.exists(), "nothing was installed");
}

#[test]
fn sync_installs_what_is_missing_in_order_with_the_locked_versions_and_skips_what_matches() {
    let mut rig = Rig::new();
    // Keep the scenario to tools whose installers need nothing else: cargo crates and the Rust toolchain.
    keep_only(&mut rig, &["rust", "cargo-binstall", "cargo:fd-find"]);
    finish_install(
        &version_directory(&rig.scope.toolchain_root, "fd-find", "1.2.3"),
        "fd-find",
        "1.2.3",
        &["fd"],
    );
    let report = sync_tools(&rig.context(), None);
    assert_eq!(report.unchanged, vec!["cargo:fd-find".to_string()]);
    assert_eq!(
        report.installed,
        vec!["rust".to_string(), "cargo-binstall".to_string()]
    );
    let lines = rig.runner.lines();
    assert!(
        lines
            .iter()
            .any(|line| return line
                == "rustup toolchain install --no-self-update nightly-2026-10-30"),
        "{lines:?}"
    );
    let binstall_root = version_directory(&rig.scope.toolchain_root, "cargo-binstall", "1.2.3");
    assert!(
        lines.contains(&format!(
            "cargo binstall --no-confirm --root {} --version 1.2.3 --disable-strategies compile cargo-binstall",
            binstall_root.display()
        )),
        "{lines:?}"
    );
    assert!(
        !lines
            .iter()
            .any(|line| return line.contains("fd-find") && line.contains("--no-confirm")),
        "the matching crate is not reinstalled"
    );
    let rust_position = lines
        .iter()
        .position(|line| return line.starts_with("rustup toolchain install"))
        .expect("rustup ran");
    let binstall_position = lines
        .iter()
        .position(|line| return line.contains("--no-confirm"))
        .expect("binstall ran");
    assert!(
        rust_position < binstall_position,
        "the Rust toolchain installs before cargo-binstall: {lines:?}"
    );
}

/// The path `rustup which` prints for a toolchain under the fixture's home.
fn rustc_path(
    rig: &Rig,
    toolchain: &str,
) -> String {
    return format!(
        "{}/.rustup/toolchains/{toolchain}/bin/rustc\n",
        rig.scope.home.display()
    );
}

#[test]
fn a_current_toolchain_gets_the_declared_components_and_targets_another_step_left_out() {
    let mut rig = Rig::new();
    keep_only(&mut rig, &["rust"]);
    // The sample lock declares the components `clippy` and `rust-src`, and the target `aarch64-linux-android`.
    let rustc = rustc_path(&rig, "nightly-2026-10-30-x86_64-unknown-linux-gnu");
    rig.runner.answer(
        "rustup which --toolchain nightly-2026-10-30 rustc",
        &rustc,
        0,
    );
    rig.runner.answer(
        "rustup component list --installed --toolchain nightly-2026-10-30",
        "cargo-x86_64-unknown-linux-gnu\nrust-src\n",
        0,
    );
    rig.runner.answer(
        "rustup target list --installed --toolchain nightly-2026-10-30",
        "x86_64-unknown-linux-gnu\n",
        0,
    );
    let report = sync_tools(&rig.context(), None);
    let lines = rig.runner.lines();
    assert!(
        !lines
            .iter()
            .any(|line| return line.starts_with("rustup toolchain install")),
        "the locked toolchain is installed, so the sync must not install it again: {lines:?}"
    );
    assert!(lines.iter().any(|line| return line == "rustup component add clippy --toolchain nightly-2026-10-30"), "{lines:?}");
    assert!(
        lines.iter().any(|line| return line
            == "rustup target add aarch64-linux-android --toolchain nightly-2026-10-30"),
        "{lines:?}"
    );
    assert!(
        !lines
            .iter()
            .any(|line| return line
                == "rustup component add rust-src --toolchain nightly-2026-10-30"),
        "the installed component is not added again: {lines:?}"
    );
    assert!(report.failed.is_empty(), "{:?}", report.failed);
    assert!(
        !report.unchanged.iter().any(|id| return id == "rust"),
        "a tool whose declared target was missing was not left alone: {report:?}"
    );
    assert_eq!(report.installed, vec!["rust".to_string()]);
    let text = format_sync_report(&report);
    assert!(
        text.contains("added the declared component clippy"),
        "{text}"
    );
    assert!(
        text.contains("added the declared target aarch64-linux-android"),
        "{text}"
    );
    assert!(
        !text.contains("added the declared component rust-src"),
        "{text}"
    );
}

#[test]
fn a_current_toolchain_that_already_has_its_declared_parts_is_left_alone() {
    let mut rig = Rig::new();
    keep_only(&mut rig, &["rust"]);
    let rustc = rustc_path(&rig, "nightly-2026-10-30-x86_64-unknown-linux-gnu");
    rig.runner.answer(
        "rustup which --toolchain nightly-2026-10-30 rustc",
        &rustc,
        0,
    );
    // The targets are the `rust-std-<triple>` lines of this one listing, so no target question is
    // answered here: a run that asked it would find nothing installed and add every declared target.
    rig.runner.answer(
        "rustup component list --installed --toolchain nightly-2026-10-30",
        "clippy-x86_64-unknown-linux-gnu\nrust-src\nrust-std-x86_64-unknown-linux-gnu\nrust-std-aarch64-linux-android\n",
        0,
    );
    let report = sync_tools(&rig.context(), None);
    assert_eq!(report.unchanged, vec!["rust".to_string()]);
    assert!(report.installed.is_empty(), "{report:?}");
    assert!(
        report.reconciled.is_empty(),
        "nothing was added, so nothing is reported as added: {report:?}"
    );
    let lines = rig.runner.lines();
    assert!(
        !lines.iter().any(|line| return line.contains(" add ")),
        "every declared part is installed, so the sync adds nothing: {lines:?}"
    );
    assert!(
        !format_sync_report(&report).contains("added the declared"),
        "{}",
        format_sync_report(&report)
    );
}

/// What a lock row whose `packageId` names a channel,
/// and whose version records the release that channel resolved to,
/// must get from a sync:
/// the toolchain is recognised and its parts are listed under the channel,
/// so nothing is installed again.
#[test]
fn a_toolchain_row_naming_a_channel_is_recognised_and_reconciled_under_that_channel() {
    let mut rig = Rig::new();
    keep_only(&mut rig, &["rust"]);
    for tool in &mut rig.lock.tools {
        tool.declaration.package_id = Some("stable".to_string());
        tool.version = "1.90.0".to_string();
    }
    let rustc = rustc_path(&rig, "stable-x86_64-unknown-linux-gnu");
    rig.runner
        .answer("rustup which --toolchain stable rustc", &rustc, 0);
    // The channel still holds the release the lock records, so the row is current.
    rig.runner
        .answer("rustc --version", "rustc 1.90.0 (abc 2026-09-01)\n", 0);
    // The targets are this listing's `rust-std-<triple>` lines, so no target question is answered.
    rig.runner.answer(
        "rustup component list --installed --toolchain stable",
        "clippy-x86_64-unknown-linux-gnu\nrust-src\nrust-std-x86_64-unknown-linux-gnu\nrust-std-aarch64-linux-android\n",
        0,
    );
    let report = sync_tools(&rig.context(), None);
    let lines = rig.runner.lines();
    assert!(
        !lines
            .iter()
            .any(|line| return line.starts_with("rustup toolchain install")),
        "the channel the lock names is installed, so it is not installed again: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| return line
                .starts_with("rustup component list --installed --toolchain stable")),
        "the parts are listed for the channel, not for the release: {lines:?}"
    );
    assert!(
        lines.iter().all(|line| return !line.contains(" add ")),
        "every declared part is installed: {lines:?}"
    );
    assert_eq!(report.unchanged, vec!["rust".to_string()], "{report:?}");
}

#[test]
fn a_failed_target_add_fails_the_tool_and_keeps_the_component_it_added_to_the_report() {
    let mut rig = Rig::new();
    keep_only(&mut rig, &["rust"]);
    let rustc = rustc_path(&rig, "nightly-2026-10-30-x86_64-unknown-linux-gnu");
    rig.runner.answer(
        "rustup which --toolchain nightly-2026-10-30 rustc",
        &rustc,
        0,
    );
    rig.runner.answer(
        "rustup component list --installed --toolchain nightly-2026-10-30",
        "rust-src\n",
        0,
    );
    rig.runner.answer(
        "rustup target list --installed --toolchain nightly-2026-10-30",
        "x86_64-unknown-linux-gnu\n",
        0,
    );
    rig.runner.fail(
        "rustup target add aarch64-linux-android",
        "error: component 'rust-std' for target 'aarch64-linux-android' is unavailable",
    );
    let report = sync_tools(&rig.context(), None);
    assert!(
        !report.unchanged.iter().any(|id| return id == "rust"),
        "a failed add was reported as unchanged: {report:?}"
    );
    assert!(
        report.installed.is_empty(),
        "a tool with a failed add is not installed: {report:?}"
    );
    assert_eq!(report.failed.len(), 1, "{report:?}");
    assert_eq!(report.failed[0].0, "rust");
    assert!(
        report.failed[0].1.contains("is unavailable"),
        "{:?}",
        report.failed
    );
    assert_eq!(
        report.reconciled.len(),
        1,
        "the component added before the failure stays reported: {report:?}"
    );
    assert!(
        report.reconciled[0].contains("added the declared component clippy"),
        "{:?}",
        report.reconciled
    );
    let text = format_sync_report(&report);
    assert!(
        text.contains("added the declared component clippy"),
        "{text}"
    );
    assert!(
        text.contains("rust failed: rustup target add (aarch64-linux-android) failed for rust"),
        "{text}"
    );
}

#[test]
fn sync_keeps_going_after_a_failure_and_reports_every_failure() {
    let mut rig = Rig::new();
    keep_only(&mut rig, &["cargo-binstall", "cargo:fd-find"]);
    let first_root = version_directory(&rig.scope.toolchain_root, "cargo-binstall", "1.2.3");
    let second_root = version_directory(&rig.scope.toolchain_root, "fd-find", "1.2.3");
    rig.runner.fail(
        &format!(
            "cargo binstall --no-confirm --root {}",
            first_root.display()
        ),
        "boom one",
    );
    rig.runner.fail(
        &format!(
            "cargo binstall --no-confirm --root {}",
            second_root.display()
        ),
        "boom two",
    );
    let report = sync_tools(&rig.context(), None);
    assert!(report.installed.is_empty());
    assert_eq!(report.failed.len(), 2);
    assert!(report.failed[0].1.contains("boom one"));
    assert!(report.failed[1].1.contains("boom two"));
    let text = format_sync_report(&report);
    assert!(
        text.contains("0 installed, 0 unchanged, 2 failed"),
        "{text}"
    );
    assert!(text.contains("chromapm install: cargo:fd-find failed: cargo binstall failed for cargo:fd-find: boom two"), "{text}");
}

#[test]
fn a_second_sync_of_a_current_machine_installs_nothing() {
    let mut rig = Rig::new();
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id == "cargo:fd-find");
    finish_install(
        &version_directory(&rig.scope.toolchain_root, "fd-find", "1.2.3"),
        "fd-find",
        "1.2.3",
        &["fd"],
    );
    let report = sync_tools(&rig.context(), None);
    assert!(report.installed.is_empty());
    assert_eq!(report.unchanged, vec!["cargo:fd-find".to_string()]);
    assert!(
        manager_calls(&rig).is_empty(),
        "the installed version is read from disk, and no manager is asked"
    );
}

#[test]
fn sync_skips_tools_limited_to_other_operating_systems() {
    let mut rig = Rig::new();
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id == "cargo:monochromatic-chromapm");
    rig.host = Host {
        platform: "macos-arm64".to_string(),
        family: Some(super::model::OsFamily::Macos),
        rustup_host: std::cell::RefCell::new(None),
    };
    let report = sync_tools(&rig.context(), None);
    assert!(report.installed.is_empty() && report.unchanged.is_empty() && report.failed.is_empty());
    assert!(
        manager_calls(&rig).is_empty(),
        "no manager is asked for a row this host does not install"
    );
}

#[test]
fn sync_can_be_limited_to_named_tools() {
    let mut rig = Rig::new();
    keep_only(&mut rig, &["cargo-binstall", "cargo:fd-find"]);
    let only = vec!["cargo:fd-find".to_string()];
    let report = sync_tools(&rig.context(), Some(&only));
    assert_eq!(report.installed, vec!["cargo:fd-find".to_string()]);
    assert!(
        rig.runner
            .lines()
            .iter()
            .all(|line| return !line.ends_with(" cargo-binstall"))
    );
}

#[test]
fn sync_warns_before_replacing_a_different_installed_version() {
    let mut rig = Rig::new();
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id == "pipx:slopo" || tool.declaration.id == "uv");
    rig.install_binary("uv", "uv");
    // The tool is listed at another version before the install, and at the locked one after it: the route reads it back.
    rig.runner
        .answer("uv tool list", "slopo v0.9.0\n- slopo\n", 0);
    rig.runner.answer_after(
        "uv tool install",
        "uv tool list",
        "slopo v1.2.3\n- slopo\n",
        0,
    );
    let report = sync_tools(&rig.context(), None);
    assert_eq!(report.installed, vec!["pipx:slopo".to_string()]);
    assert_eq!(report.warnings.len(), 1);
    assert!(
        format_sync_report(&report)
            .starts_with("chromapm install: warning: pipx:slopo is installed at 0.9.0")
    );
}

#[test]
fn the_exposure_directory_links_every_declared_bin_and_aliases_link_their_primary() {
    let rig = Rig::new();
    let node = rig.install_binary("node", "node");
    rig.install_binary("node", "npm");
    write_executable(&rig.scope.toolchain_bin_dir.join("pnpm"));
    let tools = vec![
        rig.lock.tool("node").expect("node"),
        rig.lock.tool("pnpm").expect("pnpm"),
    ];
    let outcome = rebuild_exposure(&rig.context(), &tools);
    assert!(outcome.error.is_none(), "the farm is writable");
    let report = outcome.report;
    assert_eq!(
        report.linked,
        vec![
            "node".to_string(),
            "npm".to_string(),
            "pnpm".to_string(),
            "pn".to_string()
        ]
    );
    assert_eq!(report.missing, vec!["npx".to_string()]);
    assert_eq!(
        fs::read_link(rig.scope.exposure_dir.join("node")).expect("a symlink"),
        node
    );
    assert_eq!(
        fs::read_link(rig.scope.exposure_dir.join("pn"))
            .expect("the alias is a link to the primary's program"),
        rig.scope.toolchain_bin_dir.join("pnpm")
    );
    assert_eq!(
        unresolvable_bins(&rig.scope, &tools),
        vec!["npx".to_string()]
    );
}

#[test]
fn rebuilding_the_exposure_directory_twice_is_stable() {
    let rig = Rig::new();
    rig.install_binary("node", "node");
    let tools = vec![rig.lock.tool("node").expect("node")];
    let first = rebuild_exposure(&rig.context(), &tools);
    assert!(first.error.is_none(), "the farm is writable");
    let second = rebuild_exposure(&rig.context(), &tools);
    assert!(second.error.is_none(), "the farm is writable");
    let names: Vec<String> = fs::read_dir(&rig.scope.exposure_dir)
        .expect("list")
        .flatten()
        .map(|entry| return entry.file_name().to_string_lossy().to_string())
        .collect();
    assert_eq!(names, vec!["node".to_string()]);
}

#[test]
fn the_postinstall_link_exposes_the_declared_alias_in_its_own_directory() {
    let rig = Rig::new();
    let bin = shadow_bin_dir(&rig);
    write_executable(&bin.join("chromapm"));
    let tools = vec![
        rig.lock
            .tool("cargo:monochromatic-chromapm")
            .expect("shadow"),
    ];
    let created = run_postinstall_links(&rig.context(), &tools).expect("linked");
    assert_eq!(created, vec!["alternate-tool".to_string()]);
    let link = rig
        .scope
        .root
        .join(".cache")
        .join("fixture-alias-bin")
        .join("alternate-tool");
    assert_eq!(
        fs::read_link(&link).expect("a symlink"),
        rig.scope.launcher_dir.join("chromapm"),
        "a repository-published tool is reached through this tree's launcher, which names the program in its record"
    );
    let record = parse_record(
        &fs::read_to_string(record_path(&rig.scope.launcher_dir.join("chromapm")))
            .expect("a record"),
    )
    .expect("parses");
    assert_eq!(record.real, bin.join("chromapm"));
}

#[test]
fn a_postinstall_link_is_skipped_when_the_program_is_not_installed() {
    let rig = Rig::new();
    let tools = vec![
        rig.lock
            .tool("cargo:monochromatic-chromapm")
            .expect("shadow"),
    ];
    assert!(
        run_postinstall_links(&rig.context(), &tools)
            .expect("nothing to do")
            .is_empty()
    );
}

#[test]
fn a_postinstall_command_runs_from_the_scope_root_with_the_exposure_directory_first_on_path() {
    let mut rig = Rig::new();
    write_executable(&shadow_bin_dir(&rig).join("chromapm"));
    rig.lock.tools[7].declaration.options.postinstall = Some(Postinstall::Run(PostinstallRun {
        source_bin: "chromapm".to_string(),
        args: vec!["link".to_string(), ".cache/x".to_string()],
    }));
    let tools = vec![
        rig.lock
            .tool("cargo:monochromatic-chromapm")
            .expect("shadow"),
    ];
    let outcome = run_postinstall_commands(&rig.context(), &tools);
    assert_eq!(
        outcome.succeeded,
        vec!["cargo:monochromatic-chromapm".to_string()]
    );
    let call = &rig.runner.calls()[0];
    assert_eq!(call.cwd.as_ref(), Some(&rig.scope.root));
    assert_eq!(call.args, vec!["link".to_string(), ".cache/x".to_string()]);
    let path = call
        .env
        .as_ref()
        .expect("env")
        .get("PATH")
        .expect("PATH")
        .clone();
    assert!(
        path.starts_with(rig.scope.exposure_dir.to_str().expect("utf-8")),
        "{path}"
    );
}

#[test]
fn a_failing_postinstall_command_is_reported_with_its_output() {
    let mut rig = Rig::new();
    write_executable(&shadow_bin_dir(&rig).join("chromapm"));
    rig.lock.tools[7].declaration.options.postinstall = Some(Postinstall::Run(PostinstallRun {
        source_bin: "chromapm".to_string(),
        args: vec!["link".to_string()],
    }));
    rig.runner.fail("chromapm link", "cannot link");
    let tools = vec![
        rig.lock
            .tool("cargo:monochromatic-chromapm")
            .expect("shadow"),
    ];
    let outcome = run_postinstall_commands(&rig.context(), &tools);
    assert!(outcome.succeeded.is_empty());
    assert!(
        outcome.failed[0].1.contains("exit code 1"),
        "{:?}",
        outcome.failed
    );
    assert!(
        outcome.failed[0].1.contains("cannot link"),
        "{:?}",
        outcome.failed
    );
}

#[test]
fn a_full_sync_report_lists_unresolved_bins() {
    let mut rig = Rig::new();
    rig.lock
        .tools
        .retain(|tool| return tool.declaration.id == "node");
    rig.runner.answer("tar", "", 0);
    let node_url = "https://nodejs.example/node.tar.gz";
    rig.http.serve(node_url, b"x");
    rig.lock.tools[0].artifacts = vec![(
        "linux-x64".to_string(),
        super::model::Artifact {
            url: node_url.to_string(),
            sha256: super::hash::sha256_hex(b"x"),
        },
    )];
    // The archive is unpacked into the staging directory `--directory` names.
    rig.runner.on(
        "tar",
        Box::new(|request| {
            let position = request
                .args
                .iter()
                .position(|argument| return argument == "--directory")
                .expect("a directory");
            write_executable(
                &std::path::PathBuf::from(&request.args[position + 1])
                    .join("bin")
                    .join("node"),
            );
        }),
    );
    let report = sync_tools(&rig.context(), None);
    assert_eq!(report.installed, vec!["node".to_string()]);
    assert_eq!(
        report.missing_bins,
        vec!["npm".to_string(), "npx".to_string()]
    );
    assert!(
        report.not_installed.is_empty(),
        "the archive was unpacked, so the tools the plan asks for and the archive does not hold keep the line \
         they always had and change no status: {report:?}"
    );
    assert!(format_sync_report(&report).contains("unresolved bins: npm, npx"));
    assert!(rig.scope.exposure_dir.join("node").exists());
}

/// A postinstall command whose source program is missing is reported rather than silently skipped.
#[test]
fn a_postinstall_command_whose_source_bin_is_missing_is_reported() {
    let mut rig = Rig::new();
    rig.lock.tools[7].declaration.options.postinstall = Some(Postinstall::Run(PostinstallRun {
        source_bin: "missing-source-bin".to_string(),
        args: vec!["link".to_string()],
    }));
    let tools = vec![
        rig.lock
            .tool("cargo:monochromatic-chromapm")
            .expect("shadow"),
    ];
    let outcome = run_postinstall_commands(&rig.context(), &tools);
    assert!(outcome.succeeded.is_empty(), "{outcome:?}");
    assert_eq!(outcome.failed.len(), 1, "{outcome:?}");
    assert_eq!(outcome.failed[0].0, "cargo:monochromatic-chromapm");
    assert!(
        outcome.failed[0].1.contains("missing-source-bin"),
        "{outcome:?}"
    );
    assert!(outcome.failed[0].1.contains("was not run"), "{outcome:?}");
    assert!(rig.runner.calls().is_empty(), "no command ran");
}

/// A `PATH` that cannot hold the exposure directory refuses the postinstall command:
/// running it on the inherited `PATH` alone would miss the tools that directory links,
/// and the caller learns why instead of the run looking like a success.
#[test]
fn a_path_that_cannot_hold_the_exposure_directory_refuses_the_postinstall_command() {
    let mut rig = Rig::new();
    write_executable(&shadow_bin_dir(&rig).join("chromapm"));
    rig.lock.tools[7].declaration.options.postinstall = Some(Postinstall::Run(PostinstallRun {
        source_bin: "chromapm".to_string(),
        args: vec!["link".to_string()],
    }));
    rig.scope.exposure_dir = rig.scope.root.join("a:b");
    let tools = vec![
        rig.lock
            .tool("cargo:monochromatic-chromapm")
            .expect("shadow"),
    ];
    let outcome = run_postinstall_commands(&rig.context(), &tools);
    assert!(outcome.succeeded.is_empty(), "{outcome:?}");
    assert!(
        outcome.failed[0].1.contains("cannot be put on PATH"),
        "{outcome:?}"
    );
    assert!(
        rig.runner.calls().is_empty(),
        "no command ran on the inherited PATH alone"
    );
}
