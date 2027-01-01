//! Unit tests of the resolvers and of `update`,
//! against a table-driven fake network and a recording fake runner.
//! No test reaches a registry or starts a package manager.

use std::fs;
use std::path::PathBuf;

use super::error::ErrorKind;
use super::fakes::{
    FakeHttp,
    FakeRunner,
    write_executable,
};
use super::fixtures::{
    sample_lock,
    sample_scope_on_disk,
};
use super::hash::sha256_hex;
use super::http::{
    HttpError,
    HttpGet,
    HttpResponse,
};
use super::layout::tool_install_dir;
use super::lock::{
    Lock,
    parse_lock,
    render_lock,
};
use super::lock_cmd::{
    LockMode,
    run_lock,
};
use super::model::{
    Artifact,
    Declaration,
    LockedTool,
    Options,
    Request,
    Route,
};
use super::scope::ScopeKind;
use super::scope::{
    EnvMap,
    Scope,
};
use super::sync::{
    LockPolicy,
    run_sync_with,
};
use super::update::{
    OutcomeKind,
    UpdateReport,
    format_update_report,
    run_update,
    run_update_for,
};
use super::update_named_tests::VITE_URL;
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    NOT_FOUND_EXIT_CODE,
    THE_UPDATE_HELD_TOOLS_EXIT_CODE,
    USAGE_EXIT_CODE,
};

pub(super) const NPM_URL: &str = "https://registry.npmjs.org/wrangler";
pub(super) const PYPI_URL: &str = "https://pypi.org/pypi/slopo/json";
pub(super) const CRATES_URL: &str = "https://crates.io/api/v1/crates/fd-find";
const RUST_URL: &str = "https://static.rust-lang.org/dist/channel-rust-nightly.toml";

/// A plan of four tools resolved by registries and the Rust manifest,
/// with `{version}` placeholders for the toolchain.
pub(super) const REGISTRY_PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "cargo:fd-find": { "request": "cargo:fd-find@latest", "route": "cargo-binstall", "manager": "cargo", "packageId": "fd-find", "bins": ["fd"] },
    "npm:wrangler": { "request": "npm:wrangler@latest", "route": "pnpm", "manager": "pnpm", "packageId": "wrangler", "bins": ["wrangler"] },
    "pipx:slopo": { "request": "pipx:slopo@latest", "route": "uv", "manager": "uvx", "packageId": "slopo", "bins": ["slopo"] },
    "rust": {
      "request": "rust@nightly", "route": "rustup-toolchain", "manager": "rustup", "packageId": "{version}",
      "bins": ["rustc"], "env": { "RUSTUP_TOOLCHAIN": "{version}" }
    },
  },
}
"#;

pub(super) fn serve_registries(
    http: &FakeHttp,
    crate_version: &str,
    npm_version: &str,
    pypi_version: &str,
    nightly_date: &str,
) {
    http.serve(
        CRATES_URL,
        format!("{{\"crate\": {{\"max_stable_version\": \"{crate_version}\"}}}}").as_bytes(),
    );
    http.serve(
        NPM_URL,
        format!("{{\"dist-tags\": {{\"latest\": \"{npm_version}\", \"next\": \"9.0.0-beta\"}}}}")
            .as_bytes(),
    );
    http.serve(
        PYPI_URL,
        format!("{{\"info\": {{\"version\": \"{pypi_version}\"}}}}").as_bytes(),
    );
    http.serve(RUST_URL, format!("date = \"{nightly_date}\"\n[pkg.rust]\nversion = \"1.103.0-nightly (abc 2026-10-29)\"\n").as_bytes());
}

pub(super) fn registry_scope() -> (tempfile::TempDir, Scope, EnvMap) {
    let (directory, scope, env) = sample_scope_on_disk();
    fs::write(&scope.plan_file, REGISTRY_PLAN).expect("write the plan");
    fs::remove_file(&scope.lock_file).expect("start without a lock");
    return (directory, scope, env);
}

pub(super) fn linux() -> super::context::Host {
    return super::context::Host {
        platform: "linux-x64".to_string(),
        family: Some(super::model::OsFamily::Linux),
        rustup_host: std::cell::RefCell::new(None),
    };
}

pub(super) fn outcome_of<'a>(
    report: &'a UpdateReport,
    id: &str,
) -> &'a OutcomeKind {
    return &report
        .outcomes
        .iter()
        .find(|outcome| return outcome.id == id)
        .expect("an outcome for the tool")
        .kind;
}

pub(super) fn read_lock(scope: &Scope) -> Lock {
    return parse_lock(
        ScopeKind::Repo,
        &fs::read_to_string(&scope.lock_file).expect("read the lock"),
        "lock",
    )
    .expect("parses")
    .lock;
}

//region update

#[test]
fn the_first_update_resolves_every_tool_writes_the_lock_and_passes_the_gate() {
    let (_directory, scope, env) = registry_scope();
    let http = FakeHttp::new();
    serve_registries(&http, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    let runner = FakeRunner::new();
    let report = run_update(&scope, &env, &runner, &http, &linux(), false).expect("updated");
    assert!(report.wrote);
    assert!(
        report
            .outcomes
            .iter()
            .all(|outcome| return matches!(outcome.kind, OutcomeKind::Added { .. })),
        "{:?}",
        report.outcomes
    );
    assert!(runner.calls().is_empty(), "nothing was installed");

    let lock = read_lock(&scope);
    assert_eq!(lock.tool("cargo:fd-find").expect("fd").version, "10.5.0");
    assert_eq!(
        lock.tool("npm:wrangler").expect("wrangler").version,
        "4.156.0"
    );
    let rust = lock.tool("rust").expect("rust");
    assert_eq!(rust.version, "nightly-2026-10-30");
    assert_eq!(
        rust.declaration.package_id.as_deref(),
        Some("nightly-2026-10-30"),
        "the placeholder is expanded in the lock"
    );
    assert_eq!(
        rust.declaration.env,
        vec![(
            "RUSTUP_TOOLCHAIN".to_string(),
            "nightly-2026-10-30".to_string()
        )]
    );
    run_lock(&scope, LockMode::Check).expect("the written lock passes the gate");
}

#[test]
fn a_second_update_with_nothing_new_writes_nothing() {
    let (_directory, scope, env) = registry_scope();
    let http = FakeHttp::new();
    serve_registries(&http, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("first");
    let before = fs::read_to_string(&scope.lock_file).expect("read");
    let report =
        run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("second");
    assert!(!report.wrote);
    assert!(
        report
            .outcomes
            .iter()
            .all(|outcome| return outcome.kind == OutcomeKind::Unchanged),
        "{:?}",
        report.outcomes
    );
    assert_eq!(fs::read_to_string(&scope.lock_file).expect("read"), before);
    assert!(format_update_report(&report, false).contains("is already current"));
}

#[test]
fn a_moved_registry_updates_the_versions_and_the_placeholder_follows_the_toolchain() {
    let (_directory, scope, env) = registry_scope();
    let first = FakeHttp::new();
    serve_registries(&first, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    run_update(&scope, &env, &FakeRunner::new(), &first, &linux(), false).expect("first");
    let second = FakeHttp::new();
    serve_registries(&second, "10.6.0", "4.156.0", "0.9.0", "2026-11-03");
    let report =
        run_update(&scope, &env, &FakeRunner::new(), &second, &linux(), false).expect("second");
    assert!(report.wrote);
    assert_eq!(
        outcome_of(&report, "cargo:fd-find"),
        &OutcomeKind::Updated {
            old_version: "10.5.0".to_string(),
            new_version: "10.6.0".to_string()
        }
    );
    assert_eq!(outcome_of(&report, "npm:wrangler"), &OutcomeKind::Unchanged);
    let rust = read_lock(&scope).tool("rust").expect("rust").clone();
    assert_eq!(rust.version, "nightly-2026-11-03");
    assert_eq!(
        rust.declaration.package_id.as_deref(),
        Some("nightly-2026-11-03")
    );
    assert_eq!(rust.declaration.env[0].1, "nightly-2026-11-03");
    run_lock(&scope, LockMode::Check).expect("plan and lock still agree after the toolchain moved");
    let text = format_update_report(&report, false);
    assert!(
        text.contains("updated   cargo:fd-find  10.5.0 -> 10.6.0"),
        "{text}"
    );
    assert!(
        text.contains("wrote chromapm.lock.json (2 tools moved"),
        "{text}"
    );
}

#[test]
fn check_reports_movement_without_writing_or_starting_anything() {
    let (_directory, scope, env) = registry_scope();
    let first = FakeHttp::new();
    serve_registries(&first, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    run_update(&scope, &env, &FakeRunner::new(), &first, &linux(), false).expect("first");
    let before = fs::read_to_string(&scope.lock_file).expect("read");
    let second = FakeHttp::new();
    serve_registries(&second, "10.6.0", "4.156.0", "0.9.0", "2026-10-30");
    let runner = FakeRunner::new();
    let report = run_update(&scope, &env, &runner, &second, &linux(), true).expect("checked");
    assert!(report.has_movement());
    assert!(!report.wrote);
    assert_eq!(fs::read_to_string(&scope.lock_file).expect("read"), before);
    assert!(runner.calls().is_empty());
    assert!(format_update_report(&report, true).contains("nothing was written or installed"));
}

#[test]
fn a_first_update_holds_the_tool_whose_lookup_failed_and_writes_the_rows_it_resolved() {
    let (_directory, scope, env) = registry_scope();
    let http = FakeHttp::new();
    serve_registries(&http, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    http.fail(PYPI_URL, "timed out");
    let report =
        run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("a report");
    assert!(!report.has_failures(), "{:?}", report.outcomes);
    assert!(report.has_holds(), "{:?}", report.outcomes);
    assert!(report.wrote, "the three tools that answered are written");
    let lock = read_lock(&scope);
    assert!(
        lock.tool("pipx:slopo").is_none(),
        "a held tool the lock had no row for gets none"
    );
    assert_eq!(lock.tool("cargo:fd-find").expect("fd").version, "10.5.0");
    let text = format_update_report(&report, false);
    assert!(
        text.contains(&format!("held      pipx:slopo  {PYPI_URL}: timed out")),
        "{text}"
    );
    assert!(text.contains("wrote chromapm.lock.json"), "{text}");
}

#[test]
fn a_changed_pin_resolves_to_the_pinned_version_without_a_lookup() {
    let (_directory, scope, env) = registry_scope();
    let http = FakeHttp::new();
    serve_registries(&http, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("first");
    fs::write(
        &scope.plan_file,
        REGISTRY_PLAN.replace(
            "\"npm:wrangler\": { \"request\": \"npm:wrangler@latest\"",
            "\"npm:wrangler\": { \"request\": \"npm:wrangler@3.0.0\"",
        ),
    )
    .expect("pin wrangler");
    let quiet = FakeHttp::new();
    serve_registries(&quiet, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    let report =
        run_update(&scope, &env, &FakeRunner::new(), &quiet, &linux(), false).expect("updated");
    assert_eq!(
        outcome_of(&report, "npm:wrangler"),
        &OutcomeKind::Updated {
            old_version: "4.156.0".to_string(),
            new_version: "3.0.0".to_string()
        }
    );
    assert!(
        !quiet.requests().iter().any(|url| return url == NPM_URL),
        "a pin needs no registry lookup"
    );
    run_update(&scope, &env, &FakeRunner::new(), &quiet, &linux(), false).expect("again");
    assert_eq!(
        *outcome_of(
            &run_update(&scope, &env, &FakeRunner::new(), &quiet, &linux(), true).expect("checked"),
            "npm:wrangler"
        ),
        OutcomeKind::Pinned
    );
}

#[test]
fn update_refuses_a_hand_edited_lock() {
    let (_directory, scope, env) = registry_scope();
    let http = FakeHttp::new();
    serve_registries(&http, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("first");
    let text = fs::read_to_string(&scope.lock_file).expect("read");
    fs::write(
        &scope.lock_file,
        text.replace("\"version\": \"4.156.0\"", "\"version\": \"0.0.1\""),
    )
    .expect("hand edit");
    let error = run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false)
        .expect_err("the digest fails");
    assert_eq!(error.kind, ErrorKind::Drift);
    assert!(error.text().contains("edited by hand"), "{error}");
    assert!(
        error.text().contains("delete it and run `chromapm update`"),
        "{error}"
    );
}

#[test]
fn deleting_the_lock_and_updating_rebuilds_it_from_the_plan_alone() {
    let (_directory, scope, env) = registry_scope();
    let http = FakeHttp::new();
    serve_registries(&http, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("first");
    let first = fs::read_to_string(&scope.lock_file).expect("read");
    fs::remove_file(&scope.lock_file).expect("delete the lock");
    run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("rebuilt");
    assert_eq!(
        fs::read_to_string(&scope.lock_file).expect("read"),
        first,
        "the rebuilt lock is byte for byte the first one"
    );
}

#[test]
fn a_brand_new_downloaded_tool_is_just_a_new_plan_entry() {
    let (_directory, scope, env) = registry_scope();
    let http = FakeHttp::new();
    serve_registries(&http, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("first");
    let plan = fs::read_to_string(&scope.plan_file).expect("read");
    let edited = plan.replace(
        "    \"cargo:fd-find\"",
        "    \"age\": { \"request\": \"github:FiloSottile/age@latest\", \"route\": \"archive\", \"bins\": [\"age\"] },\n    \"cargo:fd-find\"",
    );
    fs::write(&scope.plan_file, edited).expect("add the entry");
    http.serve(
        "https://api.github.com/repos/FiloSottile/age/releases/latest",
        b"{\"tag_name\": \"v1.3.2\", \"assets\": [\
          {\"name\": \"age-v1.3.2-linux-amd64.tar.gz\", \"browser_download_url\": \"https://github.com/FiloSottile/age/releases/download/v1.3.2/age-v1.3.2-linux-amd64.tar.gz\", \"digest\": \"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"}, \
          {\"name\": \"age-v1.3.2-linux-arm64.tar.gz\", \"browser_download_url\": \"https://github.com/FiloSottile/age/releases/download/v1.3.2/age-v1.3.2-linux-arm64.tar.gz\", \"digest\": \"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"}]}",
    );
    let report =
        run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("updated");
    assert_eq!(
        outcome_of(&report, "age"),
        &OutcomeKind::Added {
            version: "1.3.2".to_string()
        }
    );
    let lock = read_lock(&scope);
    let age = lock.tool("age").expect("age is locked");
    // The release names a glibc build per CPU and no musl build,
    // so the two gnu keys are recorded and the two musl keys are left out.
    assert_eq!(
        age.artifacts
            .iter()
            .map(|(platform, _)| return platform.as_str())
            .collect::<Vec<&str>>(),
        vec!["linux-arm64", "linux-x64"]
    );
    assert_eq!(age.artifacts[1].1.sha256, "a".repeat(64));
    run_lock(&scope, LockMode::Check).expect("the gate passes");
}

/// A scope whose lock holds node and pnpm (pinned archives that a fake `tar` unpacks) and an unlocked-looking npm tool
/// whose registry lookup the test controls.
pub(super) fn auto_sync_rig() -> (tempfile::TempDir, Scope, EnvMap, FakeHttp, FakeRunner) {
    let (directory, scope, env) = sample_scope_on_disk();
    let plan = "{ \"schemaVersion\": 1, \"tools\": {
      \"pnpm\": { \"request\": \"github:pnpm/pnpm@1.2.3\", \"route\": \"archive\", \"bins\": [\"pnpm\"] },
      \"node\": { \"request\": \"node@1.2.3\", \"route\": \"archive\", \"bins\": [\"node\", \"npm\", \"npx\"] },
      \"npm:wrangler\": { \"request\": \"npm:wrangler@latest\", \"route\": \"pnpm\", \"manager\": \"pnpm\", \"packageId\": \"wrangler\", \"bins\": [\"wrangler\"] }
    } }";
    fs::write(&scope.plan_file, plan).expect("write the plan");
    let http = FakeHttp::new();
    let mut lock = sample_lock();
    lock.tools.retain(|tool| {
        return ["node", "pnpm", "npm:wrangler"].contains(&tool.declaration.id.as_str());
    });
    for tool in &mut lock.tools {
        match tool.declaration.id.as_str() {
            "node" | "pnpm" => {
                tool.declaration.request = Request::parse(&format!(
                    "{}@1.2.3",
                    if tool.declaration.id == "node" {
                        "node"
                    } else {
                        "github:pnpm/pnpm"
                    }
                ))
                .expect("parses");
                if tool.declaration.id == "pnpm" {
                    tool.declaration.route = super::model::Route::Archive;
                    tool.declaration.options.bin_aliases = None;
                    tool.declaration.bins = vec!["pnpm".to_string()];
                }
                let url = format!("https://example.invalid/{}.tar.gz", tool.declaration.id);
                http.serve(&url, tool.declaration.id.as_bytes());
                tool.artifacts = vec![(
                    "linux-x64".to_string(),
                    Artifact {
                        url,
                        sha256: sha256_hex(tool.declaration.id.as_bytes()),
                    },
                )];
            }
            _ => {
                tool.version = "4.0.0".to_string();
                tool.declaration.options.allow_builds = None;
            }
        }
    }
    fs::write(&scope.lock_file, render_lock(&lock)).expect("write the lock");
    let runner = FakeRunner::new();
    let root = scope.toolchain_root.clone();
    runner.on(
        "tar",
        Box::new(move |request| {
            let into = PathBuf::from(request.args.last().expect("tar --directory <dir>"));
            assert!(
                into.starts_with(&root),
                "the unpack target is inside the disposable toolchain root"
            );
            for name in ["node", "npm", "npx", "pnpm"] {
                write_executable(&into.join(name));
            }
        }),
    );
    // The install reads `wrangler` back from pnpm's listing, so the fake pnpm lists it, at the version the lock pins,
    // once `pnpm add` ran (and not before: an installed tool is not synced).
    runner.answer_after(
        "pnpm add --global",
        "pnpm list --global",
        "[{\"dependencies\": {\"wrangler\": {\"version\": \"4.0.0\"}}}]",
        0,
    );
    return (directory, scope, env, http, runner);
}

#[test]
fn a_failed_npm_lookup_of_a_missing_locked_tool_syncs_the_missing_tools_then_retries_once() {
    let (_directory, scope, env, http, runner) = auto_sync_rig();
    http.fail_first(NPM_URL, "connection reset", 1);
    http.serve(NPM_URL, b"{\"dist-tags\": {\"latest\": \"4.156.0\"}}");
    let report = run_update(&scope, &env, &runner, &http, &linux(), false).expect("updated");
    assert_eq!(
        outcome_of(&report, "npm:wrangler"),
        &OutcomeKind::Updated {
            old_version: "4.0.0".to_string(),
            new_version: "4.156.0".to_string()
        }
    );
    assert_eq!(
        http.requests()
            .iter()
            .filter(|url| return url.as_str() == NPM_URL)
            .count(),
        2,
        "looked up exactly twice"
    );
    assert_eq!(
        report.synced,
        vec![
            "node".to_string(),
            "pnpm".to_string(),
            "npm:wrangler".to_string()
        ]
    );
    let lines = runner.lines();
    assert!(
        lines
            .iter()
            .any(|line| return line == "pnpm add --global wrangler@4.0.0"),
        "the missing tool installs at its locked version: {lines:?}"
    );
    assert!(report.wrote);
    assert_eq!(
        read_lock(&scope)
            .tool("npm:wrangler")
            .expect("wrangler")
            .version,
        "4.156.0"
    );
}

#[test]
fn a_second_failure_is_final_and_says_the_lookup_was_made_twice() {
    let (_directory, scope, env, http, runner) = auto_sync_rig();
    http.fail(NPM_URL, "connection reset");
    let before = fs::read_to_string(&scope.lock_file).expect("read the lock");
    let report = run_update(&scope, &env, &runner, &http, &linux(), false).expect("a report");
    assert!(report.has_holds(), "{:?}", report.outcomes);
    assert_eq!(
        http.requests()
            .iter()
            .filter(|url| return url.as_str() == NPM_URL)
            .count(),
        2
    );
    match outcome_of(&report, "npm:wrangler") {
        OutcomeKind::Held {
            reason,
        } => {
            assert!(reason.contains("looked up twice"), "{reason}");
            assert!(reason.contains(NPM_URL), "{reason}");
        }
        other => panic!("expected a hold, found {other:?}"),
    }
    assert!(
        !report.wrote,
        "nothing moved, so the lock the row already describes is not written again"
    );
    assert_eq!(
        fs::read_to_string(&scope.lock_file).expect("read the lock"),
        before
    );
    assert_eq!(
        read_lock(&scope)
            .tool("npm:wrangler")
            .expect("wrangler")
            .version,
        "4.0.0"
    );
}

#[test]
fn an_installed_tool_whose_lookup_fails_is_not_synced() {
    let (_directory, scope, env, http, runner) = auto_sync_rig();
    for name in ["node", "npm", "npx"] {
        write_executable(
            &tool_install_dir(&scope.toolchain_root, "node", "1.2.3")
                .expect("a plain name")
                .join(name),
        );
    }
    write_executable(
        &tool_install_dir(&scope.toolchain_root, "pnpm", "1.2.3")
            .expect("a plain name")
            .join("pnpm"),
    );
    runner.answer(
        "pnpm list",
        "[{\"dependencies\": {\"wrangler\": {\"version\": \"4.0.0\"}}}]",
        0,
    );
    http.fail(NPM_URL, "503");
    let report = run_update(&scope, &env, &runner, &http, &linux(), false).expect("a report");
    assert!(report.synced.is_empty());
    assert_eq!(
        http.requests()
            .iter()
            .filter(|url| return url.as_str() == NPM_URL)
            .count(),
        1,
        "no retry for an installed tool"
    );
    assert!(report.has_holds());
}

#[test]
fn check_never_installs_even_when_a_lookup_fails() {
    let (_directory, scope, env, http, runner) = auto_sync_rig();
    http.fail(NPM_URL, "connection reset");
    let report = run_update(&scope, &env, &runner, &http, &linux(), true).expect("a report");
    assert!(report.has_failures());
    assert!(report.synced.is_empty());
    assert!(
        runner.calls().is_empty(),
        "update --check starts no program"
    );
    assert_eq!(
        http.requests()
            .iter()
            .filter(|url| return url.as_str() == NPM_URL)
            .count(),
        1
    );
}

/// An `HttpGet` that rewrites the plan file the first time it is asked for anything,
/// as a person editing the plan
/// while an update waits on the network would.
struct EditingHttp<'a> {
    inner: &'a FakeHttp,
    plan: PathBuf,
}

impl HttpGet for EditingHttp<'_> {
    fn get(
        &self,
        url: &str,
        headers: &[(String, String)],
        max_bytes: usize,
    ) -> Result<HttpResponse, HttpError> {
        let current = fs::read_to_string(&self.plan).expect("read the plan");
        if !current.contains("// edited during the update") {
            fs::write(
                &self.plan,
                format!("{current}\n// edited during the update\n"),
            )
            .expect("edit the plan");
        }
        return self.inner.get(url, headers, max_bytes);
    }

    fn download(
        &self,
        url: &str,
        target: &std::path::Path,
        max_bytes: u64,
    ) -> Result<String, HttpError> {
        return self.inner.download(url, target, max_bytes);
    }
}

#[test]
fn an_update_does_not_publish_over_a_plan_that_changed_while_it_ran() {
    let (_directory, scope, env) = registry_scope();
    let inner = FakeHttp::new();
    serve_registries(&inner, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    let http = EditingHttp {
        inner: &inner,
        plan: scope.plan_file.clone(),
    };
    let error = run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false)
        .expect_err("the plan moved");
    assert!(
        error
            .text()
            .contains("chromapm.plan.jsonc changed while this command was running"),
        "{error}"
    );
    assert!(!scope.lock_file.exists());
}

//endregion update

//region a held tool whose plan entry this run could not resolve

#[test]
fn a_held_tool_whose_plan_entry_changed_keeps_the_row_the_lock_holds_and_the_plan_stays_ahead() {
    let (_directory, scope, env) = super::update_named_tests::locked_scope();
    let before = read_lock(&scope);
    let plan = fs::read_to_string(&scope.plan_file).expect("read the plan");
    fs::write(
        &scope.plan_file,
        plan.replace("\"npm:wrangler@latest\"", "\"npm:wrangler@next\""),
    )
    .expect("move the request this run cannot resolve");
    let http = FakeHttp::new();
    // Every other tool answers exactly what the lock holds, so nothing but the held tool could move.
    serve_registries(&http, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    http.fail(NPM_URL, "timed out");
    let report =
        run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("a report");
    assert!(!report.has_failures(), "{:?}", report.outcomes);
    assert!(report.has_holds(), "{:?}", report.outcomes);
    let after = read_lock(&scope);
    assert_eq!(
        row_text(&after, "npm:wrangler"),
        row_text(&before, "npm:wrangler"),
        "the held row is the lock's own bytes, its declaration included"
    );
    assert_eq!(
        after
            .tool("npm:wrangler")
            .expect("wrangler")
            .declaration
            .request
            .range,
        "latest",
        "the new request is not written against the old version"
    );
    assert!(
        !report.wrote,
        "nothing else moved, so the lock the lock already holds is not written again"
    );
    assert_eq!(
        report.the_status_of_the_work(false),
        THE_UPDATE_HELD_TOOLS_EXIT_CODE,
        "a held tool is reported even on a night where nothing moved"
    );
    let text = format_update_report(&report, false);
    assert!(text.contains("held      npm:wrangler"), "{text}");
    assert!(
        text.contains("is already current (0 tools moved, 1 tool held)"),
        "{text}"
    );
    // The plan is ahead of the lock, and every command that reads the pair says so instead of installing
    // the old version under the new request.
    let disagreement = super::agree::compare(
        &super::plan::parse_plan(
            ScopeKind::Repo,
            &fs::read_to_string(&scope.plan_file).expect("read"),
            "plan",
        )
        .expect("parses"),
        &parse_lock(
            ScopeKind::Repo,
            &fs::read_to_string(&scope.lock_file).expect("read"),
            "lock",
        )
        .expect("parses"),
    );
    assert_eq!(
        disagreement.ids_needing_update(),
        vec!["npm:wrangler".to_string()]
    );
}

#[test]
fn a_first_update_where_every_lookup_fails_writes_nothing_and_files_the_failures() {
    let (_directory, scope, env) = registry_scope();
    let http = FakeHttp::new();
    http.fail(CRATES_URL, "connection refused");
    http.fail(NPM_URL, "connection refused");
    http.fail(PYPI_URL, "connection refused");
    http.fail(RUST_URL, "connection refused");
    let report =
        run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("a report");
    assert!(report.has_failures(), "{:?}", report.outcomes);
    assert!(!report.has_holds(), "{:?}", report.outcomes);
    assert!(
        !scope.lock_file.exists(),
        "a run where nothing could be resolved writes no lock at all"
    );
    assert_eq!(report.the_status_of_the_work(false), 1);
    let text = format_update_report(&report, false);
    assert!(
        text.contains("4 lookups failed; chromapm.lock.json was not written"),
        "{text}"
    );
}

//endregion a held tool whose plan entry this run could not resolve

//region a tool whose lookup fails and the row the lock keeps

/// A plan of three tools,
/// one of them a Node.js release read as its recorded platform archives,
/// which is the shape issue 6917's night was held by.
const NODE_PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "node": { "request": "node@latest", "route": "archive", "bins": ["node", "npm", "npx"] },
    "cargo:fd-find": { "request": "cargo:fd-find@latest", "route": "cargo-binstall", "manager": "cargo", "packageId": "fd-find", "bins": ["fd"] },
    "npm:wrangler": { "request": "npm:wrangler@latest", "route": "pnpm", "manager": "pnpm", "packageId": "wrangler", "bins": ["wrangler"] },
  },
}
"#;

/// What:
/// The sentence this run reports where issue 6917's journal recorded
/// `SHASUMS256.txt of Node.js 26.14.0 has no row for node-v26.14.0-linux-arm64-musl.tar.gz`
/// on each night from 2026-12-01 to 2026-12-04.
/// Why:
/// Two publishers serve a `SHASUMS256.txt` for one Node.js release,
/// so the night's line named neither the file that was read nor the host it came from,
/// and a reader had to establish which of the two lacked the archive by hand
/// (issue 6919's first comment).
/// The sentence now names that file.
const THE_ROW_THE_NIGHT_COULD_NOT_FIND: &str = "the SHASUMS256.txt of Node.js 26.14.0 at https://unofficial-builds.nodejs.org/download/release/v26.14.0/SHASUMS256.txt has no row for node-v26.14.0-linux-arm64-musl.tar.gz";

/// What:
/// The bytes the official Node.js file's `linux-x64-musl` row describes,
/// which are not the unofficial archive's bytes under that same file name.
/// Why:
/// The two hosts publish different builds under one name,
/// so a test that reads the digest it means to see distinguishes them.
const OFFICIAL_MUSL_X64: &str = "official-x64-musl";

/// What:
/// One Node.js release as the network answers it:
/// `https://nodejs.org/dist/index.json` listing `version` as the newest stable release,
/// and that release's two `SHASUMS256.txt` files,
/// in the shape `parse_shasums` reads them (a 64-character digest,
/// two spaces and the file name;
/// `update_rust_node.rs`,
/// `parse_shasums`),
/// the official file listing both glibc archives and its own `x64` musl build,
/// and the unofficial file listing both musl builds with digests of its own,
/// its `arm64` one left out unless `keep_musl_arm64` is set.
/// Why:
/// The withheld row is the state issue 6917 met four nights in a row:
/// Node.js 26.14.0 published three of the four archives the plan names,
/// so a plan asking for `node@latest` fails at that row.
/// A body served first wins,
/// so a test that serves two releases is read as the first one's index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveNodeRelease(http: FakeHttp, version: string, keepMuslArm64: boolean): void
/// ```
fn serve_node_release(
    http: &FakeHttp,
    version: &str,
    keep_musl_arm64: bool,
) {
    http.serve(
        "https://nodejs.org/dist/index.json",
        format!("[{{\"version\": \"v{version}\"}}]").as_bytes(),
    );
    let mut official: String = String::new();
    let mut unofficial: String = String::new();
    for arch in ["x64", "arm64"] {
        official.push_str(&format!(
            "{}  node-v{version}-linux-{arch}.tar.gz\n",
            sha256_hex(format!("official-{arch}").as_bytes())
        ));
    }
    official.push_str(&format!(
        "{}  node-v{version}-darwin-arm64.tar.gz\n",
        sha256_hex(b"official-darwin-arm64")
    ));
    // The official host serves the `x64` musl build,
    // and the unofficial file lists that same file name with other bytes,
    // so a row that swapped them would never verify.
    official.push_str(&format!(
        "{}  node-v{version}-linux-x64-musl.tar.gz\n",
        sha256_hex(OFFICIAL_MUSL_X64.as_bytes())
    ));
    for arch in ["x64", "arm64"] {
        if arch == "arm64" && !keep_musl_arm64 {
            continue;
        }
        unofficial.push_str(&format!(
            "{}  node-v{version}-linux-{arch}-musl.tar.gz\n",
            sha256_hex(format!("musl-{arch}").as_bytes())
        ));
    }
    http.serve(
        &format!("https://nodejs.org/dist/v{version}/SHASUMS256.txt"),
        official.as_bytes(),
    );
    http.serve(
        &format!("https://unofficial-builds.nodejs.org/download/release/v{version}/SHASUMS256.txt"),
        unofficial.as_bytes(),
    );
}

/// A disposable scope holding `NODE_PLAN` and no lock.
fn node_scope() -> (tempfile::TempDir, Scope, EnvMap) {
    let (directory, scope, env) = super::fixtures::sample_scope_on_disk();
    fs::write(&scope.plan_file, NODE_PLAN).expect("write the plan");
    fs::remove_file(&scope.lock_file).expect("start without a lock");
    return (directory, scope, env);
}

/// The first update of `node_scope`,
/// which resolves every tool and writes the lock.
fn node_scope_with_a_lock() -> (tempfile::TempDir, Scope, EnvMap) {
    let (directory, scope, env) = node_scope();
    let http = FakeHttp::new();
    serve_node_release(&http, "26.14.0", true);
    serve_registries(&http, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    let report = run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false)
        .expect("the first update");
    assert!(report.wrote);
    return (directory, scope, env);
}

/// What:
/// The row `update` writes for `linux-x64-musl` names the official archive,
/// with the digest the official file lists for it.
/// Why:
/// The owner made that host this platform's publisher
/// (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`),
/// and the unofficial file lists the same file name with other bytes.
#[test]
fn the_lock_row_written_for_the_node_musl_x64_archive_names_the_official_host() {
    let (_directory, scope, _env) = node_scope_with_a_lock();
    let lock = read_lock(&scope);
    let node = lock.tool("node").expect("node is locked");
    let row = node
        .artifacts
        .iter()
        .find(|(platform, _)| return platform == "linux-x64-musl")
        .expect("a linux-x64-musl row");
    assert_eq!(
        row.1.url,
        "https://nodejs.org/dist/v26.14.0/node-v26.14.0-linux-x64-musl.tar.gz"
    );
    assert_eq!(row.1.sha256, sha256_hex(OFFICIAL_MUSL_X64.as_bytes()));
}

/// The text of one tool's row,
/// rendered as a lock of its own:
/// the lock writer's own bytes for that row.
fn row_text(
    lock: &Lock,
    id: &str,
) -> String {
    return render_lock(&Lock {
        tools: vec![lock.tool(id).expect("the row").clone()],
    });
}

#[test]
fn a_failed_lookup_holds_that_tool_at_its_row_and_the_others_move_and_the_lock_is_written() {
    let (_directory, scope, env) = node_scope_with_a_lock();
    let before = read_lock(&scope);
    let second = FakeHttp::new();
    serve_node_release(&second, "26.14.0", false);
    serve_registries(&second, "10.6.0", "4.156.0", "0.9.0", "2026-10-30");
    let report =
        run_update(&scope, &env, &FakeRunner::new(), &second, &linux(), false).expect("a report");
    assert!(!report.has_failures(), "{:?}", report.outcomes);
    assert_eq!(
        outcome_of(&report, "node"),
        &OutcomeKind::Held {
            reason: THE_ROW_THE_NIGHT_COULD_NOT_FIND.to_string()
        }
    );
    assert_eq!(
        outcome_of(&report, "cargo:fd-find"),
        &OutcomeKind::Updated {
            old_version: "10.5.0".to_string(),
            new_version: "10.6.0".to_string()
        }
    );
    assert!(report.wrote, "the lock is written with the held row kept");
    let after = read_lock(&scope);
    assert_eq!(
        row_text(&after, "node"),
        row_text(&before, "node"),
        "the held row is byte for byte what it was"
    );
    assert_eq!(after.tool("cargo:fd-find").expect("fd").version, "10.6.0");
    let text = format_update_report(&report, false);
    assert!(
        text.contains(&format!(
            "held      node  {THE_ROW_THE_NIGHT_COULD_NOT_FIND}"
        )),
        "{text}"
    );
    let last: &str = text.lines().last().expect("a last line");
    assert!(
        last.contains("wrote chromapm.lock.json") && last.contains("1 tool held"),
        "{last}"
    );
}

#[test]
fn a_run_that_held_a_tool_ends_with_a_status_of_its_own() {
    assert_ne!(
        THE_UPDATE_HELD_TOOLS_EXIT_CODE, 0,
        "0 means nothing was held"
    );
    assert_ne!(
        THE_UPDATE_HELD_TOOLS_EXIT_CODE, 1,
        "1 means nothing was written"
    );
    assert_ne!(THE_UPDATE_HELD_TOOLS_EXIT_CODE, USAGE_EXIT_CODE);
    assert_ne!(THE_UPDATE_HELD_TOOLS_EXIT_CODE, EXEC_FAILED_EXIT_CODE);
    assert_ne!(THE_UPDATE_HELD_TOOLS_EXIT_CODE, NOT_FOUND_EXIT_CODE);

    let (_directory, scope, env) = node_scope_with_a_lock();
    let second = FakeHttp::new();
    serve_node_release(&second, "26.14.0", false);
    serve_registries(&second, "10.6.0", "4.156.0", "0.9.0", "2026-10-30");
    let held =
        run_update(&scope, &env, &FakeRunner::new(), &second, &linux(), false).expect("a report");
    assert!(held.has_holds());
    assert_eq!(
        held.the_status_of_the_work(false),
        THE_UPDATE_HELD_TOOLS_EXIT_CODE
    );

    // A run that held nothing and a run that wrote nothing keep their own statuses.
    let (_held_nothing, quiet_scope, quiet_env) = node_scope_with_a_lock();
    let quiet_http = FakeHttp::new();
    serve_node_release(&quiet_http, "26.14.0", true);
    serve_registries(&quiet_http, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    let nothing = run_update(
        &quiet_scope,
        &quiet_env,
        &FakeRunner::new(),
        &quiet_http,
        &linux(),
        false,
    )
    .expect("a report");
    assert!(!nothing.has_holds());
    assert_eq!(nothing.the_status_of_the_work(false), 0);

    let (_named, named_scope, named_env) = node_scope_with_a_lock();
    let failing = FakeHttp::new();
    serve_node_release(&failing, "26.14.0", false);
    serve_registries(&failing, "10.6.0", "4.156.0", "0.9.0", "2026-10-30");
    let named = run_update_for(
        &named_scope,
        &named_env,
        &FakeRunner::new(),
        &failing,
        &linux(),
        false,
        &["node".to_string()],
    )
    .expect("a report");
    assert_eq!(named.the_status_of_the_work(false), 1);

    // `outdated` keeps its own contract: a movement and a failure each end it 1.
    let (_outdated, outdated_scope, outdated_env) = node_scope_with_a_lock();
    let moving = FakeHttp::new();
    serve_node_release(&moving, "26.14.0", true);
    serve_registries(&moving, "10.6.0", "4.156.0", "0.9.0", "2026-10-30");
    let movement = run_update(
        &outdated_scope,
        &outdated_env,
        &FakeRunner::new(),
        &moving,
        &linux(),
        true,
    )
    .expect("a report");
    assert_eq!(movement.the_status_of_the_work(true), 1);
    let unreadable = FakeHttp::new();
    serve_node_release(&unreadable, "26.14.0", false);
    serve_registries(&unreadable, "10.5.0", "4.156.0", "0.9.0", "2026-10-30");
    let failed = run_update(
        &outdated_scope,
        &outdated_env,
        &FakeRunner::new(),
        &unreadable,
        &linux(),
        true,
    )
    .expect("a report");
    assert!(failed.has_failures());
    assert_eq!(failed.the_status_of_the_work(true), 1);
}

#[test]
fn a_named_update_of_the_tool_whose_lookup_fails_writes_nothing_and_names_it_as_failed() {
    let (_directory, scope, env) = node_scope_with_a_lock();
    let before = fs::read_to_string(&scope.lock_file).expect("read the lock");
    let http = FakeHttp::new();
    serve_node_release(&http, "26.14.0", false);
    serve_registries(&http, "10.6.0", "4.156.0", "0.9.0", "2026-10-30");
    let report = run_update_for(
        &scope,
        &env,
        &FakeRunner::new(),
        &http,
        &linux(),
        false,
        &["node".to_string()],
    )
    .expect("a report");
    assert!(report.has_failures(), "{:?}", report.outcomes);
    assert!(!report.wrote);
    assert_eq!(
        fs::read_to_string(&scope.lock_file).expect("read the lock"),
        before
    );
    let text = format_update_report(&report, false);
    assert!(
        text.contains(&format!(
            "failed    node  {THE_ROW_THE_NIGHT_COULD_NOT_FIND}"
        )),
        "{text}"
    );
    assert!(
        text.contains("1 lookup failed; chromapm.lock.json was not written"),
        "{text}"
    );
    assert_eq!(report.the_status_of_the_work(false), 1);
}

#[test]
fn a_held_tool_the_lock_has_no_row_for_gets_no_row_and_the_others_still_move() {
    let (_directory, scope, env) = node_scope_with_a_lock();
    let plan = fs::read_to_string(&scope.plan_file).expect("read the plan");
    fs::write(
        &scope.plan_file,
        plan.replace(
            "    \"node\":",
            "    \"npm:vite\": { \"request\": \"npm:vite@latest\", \"route\": \"pnpm\", \"manager\": \"pnpm\", \"packageId\": \"vite\", \"bins\": [\"vite\"] },\n    \"node\":",
        ),
    )
    .expect("add a new entry");
    let http = FakeHttp::new();
    serve_node_release(&http, "26.14.0", true);
    serve_registries(&http, "10.6.0", "4.156.0", "0.9.0", "2026-10-30");
    http.fail(VITE_URL, "connection reset");
    let report =
        run_update(&scope, &env, &FakeRunner::new(), &http, &linux(), false).expect("a report");
    assert!(!report.has_failures(), "{:?}", report.outcomes);
    assert_eq!(
        outcome_of(&report, "npm:vite"),
        &OutcomeKind::Held {
            reason: format!("{VITE_URL}: connection reset")
        }
    );
    assert!(report.wrote);
    let after = read_lock(&scope);
    assert!(
        after.tool("npm:vite").is_none(),
        "no row is invented for a tool the lock never held"
    );
    assert_eq!(after.tool("node").expect("node").version, "26.14.0");
    assert_eq!(after.tool("cargo:fd-find").expect("fd").version, "10.6.0");
    let text = format_update_report(&report, false);
    assert!(
        text.contains(&format!("held      npm:vite  {VITE_URL}: connection reset")),
        "{text}"
    );
    assert!(text.contains("1 tool held"), "{text}");
}

/// A plan of two `cargo-binstall` crates,
/// one of which a registry answer moves.
const TWO_CRATES_PLAN: &str = r#"{
  "schemaVersion": 1,
  "tools": {
    "cargo:fd-find": { "request": "cargo:fd-find@latest", "route": "cargo-binstall", "manager": "cargo", "packageId": "fd-find", "bins": ["fd"] },
    "cargo:fastmod": { "request": "cargo:fastmod@latest", "route": "cargo-binstall", "manager": "cargo", "packageId": "fastmod", "bins": ["fastmod"] },
  },
}
"#;

const FASTMOD_URL: &str = "https://crates.io/api/v1/crates/fastmod";

/// A disposable scope holding `TWO_CRATES_PLAN` and no lock.
fn two_crate_scope() -> (tempfile::TempDir, Scope, EnvMap) {
    let (directory, scope, env) = super::fixtures::sample_scope_on_disk();
    fs::write(&scope.plan_file, TWO_CRATES_PLAN).expect("write the plan");
    fs::remove_file(&scope.lock_file).expect("start without a lock");
    return (directory, scope, env);
}

/// Serves the two crates' newest stable versions.
fn serve_two_crates(
    http: &FakeHttp,
    fd: &str,
    fastmod: &str,
) {
    http.serve(
        CRATES_URL,
        format!("{{\"crate\": {{\"max_stable_version\": \"{fd}\"}}}}").as_bytes(),
    );
    http.serve(
        FASTMOD_URL,
        format!("{{\"crate\": {{\"max_stable_version\": \"{fastmod}\"}}}}").as_bytes(),
    );
}

#[test]
fn an_install_after_a_run_that_held_a_tool_asks_for_the_row_the_lock_keeps() {
    let (_directory, scope, env) = two_crate_scope();
    let first = FakeHttp::new();
    serve_two_crates(&first, "10.5.0", "2.0.0");
    let wrote = run_update(&scope, &env, &FakeRunner::new(), &first, &linux(), false)
        .expect("the first update");
    assert!(wrote.wrote);

    let second = FakeHttp::new();
    serve_two_crates(&second, "10.6.0", "2.0.0");
    second.fail(FASTMOD_URL, "connection reset");
    let held =
        run_update(&scope, &env, &FakeRunner::new(), &second, &linux(), false).expect("a report");
    assert!(held.has_holds(), "{:?}", held.outcomes);
    assert!(
        held.wrote,
        "the moved tool is written with the held row kept"
    );
    let after_update = fs::read_to_string(&scope.lock_file).expect("read the lock");
    run_lock(&scope, LockMode::Check).expect("the plan and the written lock agree");

    // The install that follows resolves nothing, and asks the manager for the version the held row names.
    let http = FakeHttp::new();
    let runner = FakeRunner::new();
    let toolchain_root: PathBuf = scope.toolchain_root.clone();
    runner.on(
        "cargo binstall",
        Box::new(move |request: &super::runner::RunRequest| {
            let at: usize = request
                .args
                .iter()
                .position(|argument| return argument == "--root")
                .expect("a --root argument");
            let into: PathBuf = PathBuf::from(&request.args[at + 1]);
            assert!(
                into.starts_with(&toolchain_root),
                "the install target is inside the disposable toolchain root"
            );
            for name in ["fd", "fastmod"] {
                write_executable(&into.join(name));
            }
        }),
    );
    let report = run_sync_with(&scope, &env, &runner, &http, &linux(), LockPolicy::Resolve)
        .expect("the install converges");
    assert!(
        report.resolved.is_empty(),
        "nothing is re-resolved: {:?}",
        report.resolved
    );
    assert_eq!(
        fs::read_to_string(&scope.lock_file).expect("read the lock"),
        after_update,
        "the install writes no lock of its own"
    );
    assert!(http.requests().is_empty(), "the install looks nothing up");
    let lines: Vec<String> = runner.lines();
    let for_fastmod: Vec<&String> = lines
        .iter()
        .filter(|line| return line.contains("fastmod"))
        .collect();
    assert_eq!(for_fastmod.len(), 1, "{lines:?}");
    assert!(
        for_fastmod[0].contains("--version 2.0.0 --disable-strategies compile fastmod"),
        "the held tool installs at the version its row kept: {}",
        for_fastmod[0]
    );
    assert!(
        lines
            .iter()
            .any(|line| return line
                .contains("--version 10.6.0 --disable-strategies compile fd-find")),
        "the moved tool installs at its new version: {lines:?}"
    );
}

//endregion a tool whose lookup fails and the row the lock keeps

#[test]
fn an_update_of_the_session_manager_plugin_finds_nothing_newer() {
    let directory = crate::test_scratch::scratch();
    let home = directory.path().join("home");
    let root = directory.path().join("work");
    fs::create_dir_all(&home).expect("make the home");
    fs::create_dir_all(&root).expect("make the worktree");
    let env = EnvMap::from_pairs(&[("HOME", home.to_str().expect("utf-8"))]);
    let scope = super::scope::repo_scope(&root, &env).expect("a scope");
    let plan_text = r#"{
  "schemaVersion": 1,
  "tools": {
    "session-manager-plugin": {
      "request": "session-manager-plugin@latest",
      "route": "deb",
      "os": ["linux"],
      "bins": ["session-manager-plugin"],
      "options": {
        "debProgram": "usr/local/sessionmanagerplugin/bin/session-manager-plugin"
      }
    }
  }
}
"#;
    fs::write(&scope.plan_file, plan_text).expect("write the plan");
    let options: Options = Options {
        deb_program: Some("usr/local/sessionmanagerplugin/bin/session-manager-plugin".to_string()),
        ..Options::default()
    };
    let declaration: Declaration = Declaration {
        id: "session-manager-plugin".to_string(),
        request: Request::parse("session-manager-plugin@latest").expect("the request parses"),
        route: Route::Deb,
        manager: None,
        package_id: None,
        bins: vec!["session-manager-plugin".to_string()],
        os: Some(vec![super::model::OsFamily::Linux]),
        env: Vec::new(),
        options,
    };
    let locked: Lock = Lock {
        tools: vec![LockedTool {
            declaration,
            version: "1.2.936.0".to_string(),
            artifacts: vec![
                (
                    "linux-arm64".to_string(),
                    Artifact {
                        url: "https://s3.amazonaws.com/session-manager-downloads/plugin/1.2.936.0/ubuntu_arm64/session-manager-plugin.deb".to_string(),
                        sha256: sha256_hex(b"arm package"),
                    },
                ),
                (
                    "linux-arm64-musl".to_string(),
                    Artifact {
                        url: "https://s3.amazonaws.com/session-manager-downloads/plugin/1.2.936.0/ubuntu_arm64/session-manager-plugin.deb".to_string(),
                        sha256: sha256_hex(b"arm package"),
                    },
                ),
                (
                    "linux-x64".to_string(),
                    Artifact {
                        url: "https://s3.amazonaws.com/session-manager-downloads/plugin/1.2.936.0/ubuntu_64bit/session-manager-plugin.deb".to_string(),
                        sha256: sha256_hex(b"x86 package"),
                    },
                ),
                (
                    "linux-x64-musl".to_string(),
                    Artifact {
                        url: "https://s3.amazonaws.com/session-manager-downloads/plugin/1.2.936.0/ubuntu_64bit/session-manager-plugin.deb".to_string(),
                        sha256: sha256_hex(b"x86 package"),
                    },
                ),
            ],
        }],
    };
    fs::write(&scope.lock_file, render_lock(&locked)).expect("write the lock");
    let before = fs::read_to_string(&scope.lock_file).expect("read the lock");
    let http = FakeHttp::new();
    http.serve(
        "https://s3.amazonaws.com/session-manager-downloads/plugin/latest/VERSION",
        b"1.2.936.0",
    );
    http.serve(
        "https://s3.amazonaws.com/session-manager-downloads/plugin/1.2.936.0/ubuntu_64bit/session-manager-plugin.deb",
        b"x86 package",
    );
    http.serve(
        "https://s3.amazonaws.com/session-manager-downloads/plugin/1.2.936.0/ubuntu_arm64/session-manager-plugin.deb",
        b"arm package",
    );
    let runner = FakeRunner::new();
    let report = run_update(&scope, &env, &runner, &http, &linux(), false).expect("a report");
    assert_eq!(
        outcome_of(&report, "session-manager-plugin"),
        &OutcomeKind::Unchanged
    );
    assert!(
        !report.wrote,
        "nothing moved, so the lock is not written again"
    );
    assert_eq!(
        fs::read_to_string(&scope.lock_file).expect("read the lock"),
        before
    );
}
