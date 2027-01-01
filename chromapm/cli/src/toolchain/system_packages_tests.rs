//! Tests of the choice between a locked managed tool and an installed distribution copy.
//!
//! A private filesystem supplies the package database and its executables.
//! Neither installation nor verification needs a package on the test machine.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::context::Context;
use super::fakes::{
    Rig,
    write_executable,
};
use super::fakes_cargo::fake_binstall;
use super::fixtures::SAMPLE_SHA256;
use super::hash::sha256_hex;
use super::layout::tool_directory;
use super::lock::{
    Lock,
    parse_lock,
    render_lock,
};
use super::model::Artifact;
use super::runner::{
    RunOutcome,
    RunRequest,
    Runner,
};
use super::scope::ScopeKind;
use super::sync::{
    SyncReport,
    run_sync,
    sync_tools,
};
use super::the_processes_using_a_copy_tests::AProcessTable;

struct Machine {
    root: PathBuf,
    cgroup: String,
    rig: Rig,
}

impl Runner for Machine {
    fn system_root(&self) -> Option<&Path> {
        return Some(&self.root);
    }

    fn cgroup_of_this_process(&self) -> Option<String> {
        return Some(self.cgroup.clone());
    }

    fn run(
        &self,
        request: &RunRequest,
    ) -> RunOutcome {
        return self.rig.runner.run(request);
    }
}

impl Machine {
    fn new() -> Self {
        let mut rig = Rig::new();
        rig.lock
            .tools
            .retain(|tool| return tool.declaration.id == "uv");
        let root = rig.scope.home.join("machine");
        let local = root.join("var/lib/pacman/local");
        fs::create_dir_all(&local).expect("create test database");
        fs::write(local.join("ALPM_DB_VERSION"), "9\n").expect("database version");
        write_executable(&root.join("usr/bin/pacman"));
        return Self {
            root,
            cgroup: String::new(),
            rig,
        };
    }

    fn system_package(
        &self,
        package: &str,
        version: &str,
        binaries: &[&str],
    ) {
        write_system_package(&self.root, package, version, binaries);
    }

    fn managed(&self) -> PathBuf {
        self.rig.install_binary("uv", "uvx");
        return self.rig.install_binary("uv", "uv");
    }

    fn install(&self) -> SyncReport {
        let ctx = Context {
            runner: self,
            ..self.rig.context()
        };
        return sync_tools(&ctx, None);
    }

    fn install_with_cleanup(&self) -> SyncReport {
        let ctx = Context {
            runner: self,
            ..self.rig.context()
        };
        let mut report = sync_tools(&ctx, None);
        let selected = super::system_packages::for_install_or_list(&ctx);
        let cleanup = Context {
            scope: selected.as_ref(),
            ..ctx
        };
        super::sync_old_copies::retire_after_install(&cleanup, &mut report);
        return report;
    }

    fn linked(
        &self,
        name: &str,
    ) -> PathBuf {
        return fs::read_link(self.rig.scope.exposure_dir.join(name)).expect("exposed command");
    }

    fn has_link(
        &self,
        name: &str,
    ) -> bool {
        return fs::symlink_metadata(self.rig.scope.exposure_dir.join(name))
            .is_ok_and(|metadata| return metadata.file_type().is_symlink());
    }
}

fn write_system_package(
    root: &Path,
    package: &str,
    version: &str,
    binaries: &[&str],
) {
    let dir = root
        .join("var/lib/pacman/local")
        .join(format!("{package}-{version}"));
    fs::create_dir_all(&dir).expect("a package entry");
    fs::write(
        dir.join("desc"),
        format!("%NAME%\n{package}\n\n%VERSION%\n{version}\n\n"),
    )
    .expect("installed package metadata");
    let mut files = "%FILES%\n".to_string();
    for command in binaries {
        let rel = format!("usr/bin/{command}");
        if !root.join(&rel).exists() {
            write_executable(&root.join(&rel));
        }
        files.push_str(&format!("{rel}\n"));
    }
    fs::write(dir.join("files"), files).expect("installed package file list");
}

fn node_lock(
    system_package: Option<&str>,
    version: &str,
) -> Lock {
    let options: String = match system_package {
        Some(name) => format!("{{\"systemPackage\": \"{name}\"}}"),
        None => "{}".to_string(),
    };
    let text: String = format!(
        "{{\n  \"schemaVersion\": 1,\n  \"generatedFrom\": \"chromapm.plan.jsonc\",\n  \"tools\": {{\n    \"node\": {{\n      \"request\": \"node@latest\",\n      \"version\": \"{version}\",\n      \"route\": \"archive\",\n      \"bins\": [\"node\"],\n      \"env\": {{}},\n      \"options\": {options},\n      \"artifacts\": {{\n        \"linux-x64\": {{\"url\": \"https://example.invalid/node-linux.tar.gz\", \"sha256\": \"{SAMPLE_SHA256}\"}},\n        \"macos-arm64\": {{\"url\": \"https://example.invalid/node-macos.tar.gz\", \"sha256\": \"{SAMPLE_SHA256}\"}}\n      }}\n    }}\n  }}\n}}"
    );
    return parse_lock(ScopeKind::Repo, &text, "test lock")
        .expect("test lock parses")
        .lock;
}

fn node_machine(
    system_package: Option<&str>,
    version: &str,
) -> Machine {
    let mut machine = Machine::new();
    machine.rig.lock = node_lock(system_package, version);
    return machine;
}

fn unpack_node_with_tar(rig: &Rig) {
    rig.runner.on(
        "tar",
        Box::new(|request| {
            let position = request
                .args
                .iter()
                .position(|argument| return argument == "--directory")
                .expect("a tar directory");
            write_executable(
                &PathBuf::from(&request.args[position + 1])
                    .join("bin")
                    .join("node"),
            );
        }),
    );
}

fn archive_artifact(
    url: &str,
    body: &[u8],
) -> Artifact {
    return Artifact {
        url: url.to_string(),
        sha256: sha256_hex(body),
    };
}

fn files_owned_by_root(directory: &Path) -> Vec<PathBuf> {
    use std::os::unix::fs::MetadataExt;
    let mut found: Vec<PathBuf> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![directory.to_path_buf()];
    while let Some(current) = pending.pop() {
        let Ok(metadata) = fs::symlink_metadata(&current) else {
            continue;
        };
        if metadata.uid() == 0 {
            found.push(current.clone());
        }
        if metadata.is_dir()
            && let Ok(entries) = fs::read_dir(&current)
        {
            for entry in entries.flatten() {
                pending.push(entry.path());
            }
        }
    }
    return found;
}

#[test]
fn a_matching_system_install_wins_without_overwriting_the_managed_copy() {
    let machine = Machine::new();
    let managed = machine.managed();
    let before = fs::read(&managed).expect("the managed executable");
    machine.system_package("uv", "1:1.2.3-2.1", &["uv", "uvx"]);
    let report = machine.install();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(!machine.has_link("uv"), "{report:?}");
    assert!(!machine.has_link("uvx"), "{report:?}");
    assert_eq!(fs::read(&managed).expect("managed tool retained"), before);
    assert!(machine.rig.http.requests().is_empty());
}

#[test]
fn a_different_package_version_or_incomplete_file_list_keeps_the_locked_install() {
    for (version, bins) in [("1.2.4-1", &["uv", "uvx"][..]), ("1.2.3-1", &["uv"][..])] {
        let machine = Machine::new();
        let managed = machine.managed();
        machine.system_package("uv", version, bins);
        let report = machine.install();
        assert!(report.failed.is_empty(), "{report:?}");
        assert_eq!(machine.linked("uv"), managed);
    }
}

#[test]
fn an_atomic_host_or_an_active_package_transaction_never_selects_system_tools() {
    for marker in ["run/ostree-booted", "var/lib/pacman/db.lck"] {
        let machine = Machine::new();
        let managed = machine.managed();
        machine.system_package("uv", "1.2.3-1", &["uv", "uvx"]);
        let file = machine.root.join(marker);
        fs::create_dir_all(file.parent().expect("marker parent")).expect("make parent");
        fs::write(file, []).expect("mark machine");
        let report = machine.install();
        assert!(report.failed.is_empty(), "{report:?}");
        assert_eq!(machine.linked("uv"), managed);
    }
}

#[test]
fn a_later_system_upgrade_relinks_to_the_competing_managed_version() {
    let machine = Machine::new();
    let managed = machine.managed();
    machine.system_package("uv", "1.2.3-1", &["uv", "uvx"]);
    let first = machine.install();
    assert!(first.failed.is_empty(), "{first:?}");
    assert!(!machine.has_link("uv"), "{first:?}");
    fs::remove_dir_all(machine.root.join("var/lib/pacman/local/uv-1.2.3-1"))
        .expect("remove the older package registration");
    machine.system_package("uv", "1.2.4-1", &["uv", "uvx"]);
    let later = machine.install();
    assert!(later.failed.is_empty(), "{later:?}");
    assert_eq!(machine.linked("uv"), managed);
    assert!(machine.rig.http.requests().is_empty());
}

#[test]
fn an_exact_package_needs_no_competing_install_or_registry_download() {
    let machine = Machine::new();
    machine.system_package("uv", "1.2.3-1", &["uv", "uvx"]);
    let outcome = machine.install();
    assert!(outcome.failed.is_empty(), "{outcome:?}");
    assert_eq!(outcome.unchanged, ["uv"]);
    assert!(!machine.has_link("uv"), "{outcome:?}");
    assert!(machine.rig.http.requests().is_empty());
}

#[test]
fn aliases_resolve_to_the_same_distribution_program() {
    let mut machine = Machine::new();
    machine.rig.lock = super::fixtures::sample_lock();
    machine
        .rig
        .lock
        .tools
        .retain(|item| return item.declaration.id == "pnpm");
    machine.system_package("pnpm", "1.2.3-2", &["pnpm"]);
    let outcome = machine.install();
    assert!(outcome.failed.is_empty(), "{outcome:?}");
    assert!(!machine.has_link("pn"), "{outcome:?}");
    assert!(!machine.has_link("pnpm"), "{outcome:?}");
    assert!(machine.rig.http.requests().is_empty());
}

#[test]
fn links_a_manager_owns_are_left_intact_as_the_exposure_directory_uses_the_system() {
    for (id, command) in [("npm:wrangler", "wrangler"), ("pipx:slopo", "slopo")] {
        let mut machine = Machine::new();
        machine.rig.lock = super::fixtures::sample_lock();
        machine
            .rig
            .lock
            .tools
            .retain(|item| return item.declaration.id == id);
        let prior = machine
            .rig
            .scope
            .home
            .join(if command == "slopo" {
                ".local/bin"
            } else {
                ".local/share/pnpm/bin"
            })
            .join(command);
        write_executable(&prior);
        let previous = fs::read(&prior).expect("a tool installed through a manager");
        machine.system_package(command, "1.2.3-3", &[command]);
        let outcome = machine.install();
        assert!(outcome.failed.is_empty(), "{outcome:?}");
        assert!(!machine.has_link(command), "{outcome:?}");
        assert_eq!(
            fs::read(&prior).expect("the native manager's file remains"),
            previous
        );
        assert!(machine.rig.http.requests().is_empty());
        assert!(
            !machine
                .rig
                .scope
                .launcher_dir
                .join(".manager-installs.json")
                .exists()
        );
    }
}

#[test]
fn a_partly_owned_tool_or_a_damaged_database_cannot_replace_an_install() {
    for shape in [
        "two owners",
        "missing command",
        "metadata",
        "unknown format",
        "ambiguous",
        "outside",
        "writable",
    ] {
        let machine = Machine::new();
        let managed = machine.managed();
        machine.system_package("uv", "1.2.3-1", &["uv", "uvx"]);
        let local = machine.root.join("var/lib/pacman/local");
        let executable = machine.root.join("usr/bin/uvx");
        match shape {
            "two owners" => {
                fs::write(local.join("uv-1.2.3-1/files"), "%FILES%\nusr/bin/uv\n")
                    .expect("partial list");
                machine.system_package("other", "1.2.3-1", &["uvx"]);
            }
            "missing command" => fs::remove_file(executable).expect("one missing sibling"),
            "metadata" => fs::write(
                local.join("uv-1.2.3-1/desc"),
                "%NAME%\nuv\n\n%VERSION%\n1.2.4-1\n",
            )
            .expect("version disagrees"),
            "unknown format" => {
                fs::write(local.join("ALPM_DB_VERSION"), "100").expect("future database")
            }
            "ambiguous" => machine.system_package("other", "1.2.3-3", &["uvx"]),
            "outside" => {
                fs::remove_file(&executable).expect("remove the direct path");
                std::os::unix::fs::symlink(&managed, &executable).expect("external executable");
            }
            "writable" => {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(executable, fs::Permissions::from_mode(0o777))
                    .expect("an untrusted executable");
            }
            _ => unreachable!(),
        }
        let outcome = machine.install();
        assert!(outcome.failed.is_empty(), "{shape}: {outcome:?}");
        assert_eq!(machine.linked("uv"), managed, "{shape}");
    }
}

// Second and third package formats use the same exposure and fallback rules.
impl Machine {
    fn other_system() -> Self {
        let machine = Self::new();
        fs::remove_file(machine.root.join("usr/bin/pacman")).expect("remove the Arch manager");
        for name in ["uv", "uvx"] {
            write_executable(&machine.root.join("usr/bin").join(name));
        }
        return machine;
    }

    fn dpkg(
        &self,
        state: &str,
        version: &str,
        suffix: &str,
    ) {
        write_executable(&self.root.join("usr/bin/dpkg-query"));
        let db = self.root.join("var/lib/dpkg");
        fs::create_dir_all(db.join("info")).expect("package lists");
        fs::create_dir_all(db.join("updates")).expect("transaction directory");
        fs::write(db.join("status"),format!("Package: uv\nStatus: {state}\nArchitecture: amd64\nVersion: {version}\nDescription: tools\n second line\n\n")).expect("dpkg status");
        fs::write(
            db.join("info").join(format!("uv{suffix}.list")),
            "/.\n/usr\n/usr/bin\n/usr/bin/uv\n/usr/bin/uvx\n",
        )
        .expect("files");
    }

    fn apk(
        &self,
        files: &str,
    ) {
        write_executable(&self.root.join("sbin/apk"));
        let db = self.root.join("lib/apk/db");
        fs::create_dir_all(&db).expect("package database");
        fs::write(
            db.join("installed"),
            format!("P:uv\nV:1.2.3-r2\nA:x86_64\n{files}\n\n"),
        )
        .expect("apk database");
    }

    fn expect_choice(
        &self,
        prefer: bool,
    ) {
        let managed = self.managed();
        let out = self.install();
        assert!(out.failed.is_empty(), "{out:?}");
        if prefer {
            assert!(!self.has_link("uv"), "{out:?}");
        } else {
            assert_eq!(self.linked("uv"), managed);
        }
    }
}

#[test]
fn a_debian_package_can_use_the_plain_or_architecture_qualified_file_list() {
    for suffix in ["", ":amd64"] {
        let machine = Machine::other_system();
        machine.dpkg("install ok installed", "2:1.2.3-1ubuntu0.2", suffix);
        machine.expect_choice(true);
    }
}

#[test]
fn partial_dpkg_states_repacked_versions_and_pending_updates_keep_the_managed_install() {
    for (state, version, busy) in [
        ("install ok unpacked", "1.2.3-1", false),
        ("deinstall ok config-files", "1.2.3-1", false),
        ("install ok installed", "1.2.3+dfsg-1", false),
        ("install ok installed", "1.2.3-1", true),
    ] {
        let machine = Machine::other_system();
        machine.dpkg(state, version, "");
        if busy {
            fs::write(machine.root.join("var/lib/dpkg/updates/0001"), []).expect("pending updates");
        }
        machine.expect_choice(false);
    }
}

#[test]
fn alpine_records_keep_file_ownership_inside_the_registered_directory() {
    let complete = Machine::other_system();
    complete.apk("F:etc\nR:uv.conf\nF:usr/bin\nR:uv\nR:uvx");
    complete.expect_choice(true);
    let partial = Machine::other_system();
    partial.apk("F:usr/bin\nR:uv\nF:share\nR:uvx");
    partial.expect_choice(false);
}

#[test]
fn the_package_manager_and_published_clients_keep_their_verified_archive_route() {
    let mut machine = Machine::new();
    let mut published = machine.rig.tool("uv");
    published.declaration.id = "chromapm".to_string();
    published.declaration.bins = vec!["chromapm".to_string()];
    published.declaration.request.source = "github:Aquaticats/Monochromatic".to_string();
    published.declaration.options.tag_prefix = Some("monochromatic-chromapm-v".to_string());
    machine.rig.lock.tools = vec![published];
    machine.system_package("chromapm", "1.2.3-1", &["chromapm"]);
    let selected = super::system_packages::for_install_or_list(&Context {
        runner: &machine,
        ..machine.rig.context()
    });
    assert!(selected.system_tools.is_empty());
}

#[test]
fn inventory_reports_the_system_selection_and_stale_links_without_repairing_them() {
    let machine = Machine::new();
    let managed = machine.managed();
    machine.system_package("uv", "1.2.3-1", &["uv", "uvx"]);
    let first = machine.install();
    assert!(first.failed.is_empty(), "{first:?}");
    let summary = super::sync_report_text::format_sync_report(&first);
    assert!(summary.contains("system packages for uv"), "{summary}");
    let status = || {
        return super::status_cmd::run_status(
            &machine.rig.scope,
            &machine.rig.env,
            &machine,
            &machine.rig.host,
        )
        .expect("inventory");
    };
    let ok = status();
    assert!(ok.text.contains("system packages for uv"), "{}", ok.text);
    assert!(ok.text.contains("ok      uv  1.2.3"), "{}", ok.text);
    assert!(!machine.has_link("uv"), "{}", ok.text);
    fs::remove_file(machine.root.join("usr/bin/uvx")).expect("the package was changed");
    let drift = status();
    assert!(
        drift.drifted
            && drift.text.contains("drift   uv  ")
            && drift.text.contains("install --frozen-lockfile"),
        "{}",
        drift.text
    );
    assert!(!machine.has_link("uvx"), "list must be read-only");
    let after = machine.install();
    assert!(after.failed.is_empty(), "{after:?}");
    assert_eq!(machine.linked("uv"), managed);
    assert!(status().text.contains("ok      uv  1.2.3"));
}

#[test]
fn a_manager_command_before_the_preferred_program_on_path_is_reported_and_preserved() {
    for (id, command, folder) in [
        ("pipx:slopo", "slopo", ".local/bin"),
        ("npm:wrangler", "wrangler", ".local/share/pnpm/bin"),
    ] {
        let mut machine = Machine::new();
        machine.rig.lock = super::fixtures::sample_lock();
        machine
            .rig
            .lock
            .tools
            .retain(|item| return item.declaration.id == id);
        let native = machine.rig.scope.home.join(folder);
        let program = native.join(command);
        write_executable(&program);
        machine.system_package(command, "1.2.3-1", &[command]);
        let system = machine.root.join("usr/bin");
        let path = std::env::join_paths([&native, &system]).expect("two directories");
        machine.rig.env = machine
            .rig
            .env
            .with("PATH", path.to_str().expect("text paths"));
        let report = machine.install();
        assert!(report.failed.is_empty(), "{report:?}");
        assert!(
            report
                .warnings
                .iter()
                .any(|note| return note.contains("PATH")
                    && note.contains(&program.display().to_string())),
            "{report:?}"
        );
        assert!(!machine.has_link(command), "{report:?}");
        assert!(!program.is_symlink() && program.is_file());
        let preferred = std::env::join_paths([&system, &native]).expect("system first");
        machine.rig.env = machine
            .rig
            .env
            .with("PATH", preferred.to_str().expect("text paths"));
        let again = machine.install();
        assert!(
            again
                .warnings
                .iter()
                .all(|note| return !note.contains("PATH")),
            "{again:?}"
        );
    }
}

#[test]
fn update_retry_installs_its_own_prerequisites_even_when_a_system_package_matches() {
    let (_temporary, scope, env, http, runner) = super::update_tests::auto_sync_rig();
    let mut machine = Machine::new();
    machine.rig.runner = runner;
    machine.system_package("pnpm", "1.2.3-1", &["pnpm"]);
    let registry = super::update_tests::NPM_URL;
    http.fail_first(registry, "connection reset", 1);
    http.serve(registry, br#"{"dist-tags":{"latest":"4.156.0"}}"#);
    let report = super::update::run_update(&scope, &env, &machine, &http, &machine.rig.host, false)
        .expect("retry the lookup with persistent managed tools");
    assert_eq!(report.synced, ["node", "pnpm", "npm:wrangler"]);
    assert_eq!(
        http.requests()
            .iter()
            .filter(|url| return url.as_str() == registry)
            .count(),
        2
    );
    assert!(report.wrote);
}

#[test]
fn inventory_needs_all_the_links_to_a_selected_package_and_preserves_drift() {
    let machine = Machine::new();
    let old = machine.managed();
    machine.system_package("uv", "1.2.3-1", &["uv", "uvx"]);
    let inventory = || {
        return super::status_cmd::run_status(
            &machine.rig.scope,
            &machine.rig.env,
            &machine,
            &machine.rig.host,
        )
        .expect("inventory");
    };
    let first = inventory();
    assert!(first.text.contains("ok      uv  1.2.3"), "{}", first.text);
    let installed = machine.install();
    assert!(installed.failed.is_empty(), "{installed:?}");
    let link = machine.rig.scope.exposure_dir.join("uvx");
    fs::create_dir_all(&machine.rig.scope.exposure_dir).expect("make the farm");
    std::os::unix::fs::symlink(&old, &link).expect("leave an old managed link");
    let changed = inventory();
    assert!(
        changed.text.contains("drift   uv  ") && changed.text.contains("install --frozen-lockfile"),
        "{}",
        changed.text
    );
    assert_eq!(machine.linked("uvx"), old);
    assert!(machine.install().failed.is_empty());
    assert!(!machine.has_link("uvx"));
    assert!(inventory().text.contains("ok      uv  1.2.3"));
}

#[test]
fn global_inventory_names_the_account_install_in_its_repair() {
    let mut machine = Machine::new();
    let global = super::scope::global_scope(&machine.rig.env).expect("global scope");
    fs::create_dir_all(global.plan_file.parent().expect("account folder")).expect("make folder");
    fs::copy(&machine.rig.scope.plan_file, &global.plan_file).expect("account plan");
    fs::copy(&machine.rig.scope.lock_file, &global.lock_file).expect("account lock");
    machine.rig.scope = global;
    machine.managed();
    machine.system_package("uv", "1.2.3-1", &["uv", "uvx"]);
    let first = machine.install();
    assert!(first.failed.is_empty(), "{first:?}");
    fs::remove_file(machine.root.join("usr/bin/uvx")).expect("system upgrade");
    let status = super::status_cmd::run_status(
        &machine.rig.scope,
        &machine.rig.env,
        &machine,
        &machine.rig.host,
    )
    .expect("machine inventory");
    assert!(
        status.text.contains("install -g --frozen-lockfile"),
        "{}",
        status.text
    );
}

#[test]
fn a_first_install_checks_a_manager_command_before_the_system_program_on_path() {
    let mut machine = Machine::new();
    machine.rig.lock = super::fixtures::sample_lock();
    machine
        .rig
        .lock
        .tools
        .retain(|row| return row.declaration.id == "pipx:slopo");
    let existing = machine.rig.scope.home.join(".local/bin");
    write_executable(&existing.join("slopo"));
    machine.system_package("slopo", "1.2.3-1", &["slopo"]);
    let preferred = &machine.rig.scope.exposure_dir;
    let system = machine.root.join("usr/bin");
    let clean = std::env::join_paths([preferred, &system, &existing]).expect("system first");
    machine.rig.env = machine
        .rig
        .env
        .with("PATH", clean.to_str().expect("text paths"));
    let report = machine.install();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(
        report
            .warnings
            .iter()
            .all(|note| return !note.contains("PATH")),
        "{report:?}"
    );
    let conflict_path =
        std::env::join_paths([preferred, &existing, &system]).expect("existing first");
    machine.rig.env = machine
        .rig
        .env
        .with("PATH", conflict_path.to_str().expect("text paths"));
    let conflict = machine.install();
    assert!(
        conflict.warnings.iter().any(|note| {
            return note.contains(&existing.join("slopo").display().to_string())
                && note.contains(&system.display().to_string())
                && note.contains("PATH");
        }),
        "{conflict:?}"
    );
}

#[test]
fn the_right_commands_at_the_right_version_from_a_different_package_are_insufficient() {
    let machine = Machine::new();
    machine.system_package("other", "1.2.3-1", &["uv", "uvx"]);
    machine.expect_choice(false);
}

#[test]
fn a_package_with_an_unparseable_arch_release_cannot_supply_the_lock() {
    for release in ["abc:1.2.3-2", "1.2.3-r2", "1.2.3-1..2"] {
        let machine = Machine::new();
        machine.system_package("uv", release, &["uv", "uvx"]);
        machine.expect_choice(false);
    }
}

#[test]
fn a_debian_diversion_of_the_second_command_leaves_both_links_managed() {
    for (line, prefer) in [
        ("/usr/bin/uvx\n/usr/bin/uvx.distrib\n:\n", false),
        ("/usr/bin/uvx\n/usr/bin/uvx.distrib\nother\n", false),
        ("/usr/bin/elsewhere\n/usr/bin/elsewhere.distrib\n:\n", true),
        ("/usr/bin/uvx\n", false),
    ] {
        let machine = Machine::other_system();
        machine.dpkg("install ok installed", "1.2.3-1", "");
        fs::write(machine.root.join("var/lib/dpkg/diversions"), line).expect("diverted paths");
        machine.expect_choice(prefer);
    }
}

#[test]
fn a_system_wide_database_has_room_for_more_than_one_packages_manifest() {
    let machine = Machine::other_system();
    machine.dpkg("install ok installed", "1.2.3-1", "");
    let path = machine.root.join("var/lib/dpkg/status");
    let mut database = fs::read_to_string(&path).expect("read database");
    database.push_str("Package: other\nStatus: install ok installed\nArchitecture: amd64\nVersion: 2\nDescription: other\n ");
    database.push_str(&"x".repeat(8 * 1024 * 1024));
    fs::write(path, database).expect("system database");
    machine.expect_choice(true);
}

/// apk add --virtual records a timestamp without a package revision.
/// It lists dependencies and owns no command itself.
#[test]
fn alpine_virtual_packages_leave_other_command_owners_visible() {
    let machine = Machine::other_system();
    machine.apk("F:usr/bin\nR:uv\nR:uvx");
    let index = machine.root.join("lib/apk/db/installed");
    let mut data = fs::read_to_string(&index).expect("read the installed package record");
    data.push_str("P:.shadow-test\nV:20261214.201616\nA:noarch\nS:0\nI:0\nT:virtual meta package\nU:\nL:\nD:busybox\n\n");
    fs::write(index, data).expect("add the virtual package");
    machine.expect_choice(true);
}

#[test]
fn alpine_requires_a_revision_on_the_package_that_owns_the_command() {
    let machine = Machine::other_system();
    machine.apk("F:usr/bin\nR:uv\nR:uvx");
    let index = machine.root.join("lib/apk/db/installed");
    let data = fs::read_to_string(&index).expect("read the installed package record");
    fs::write(index, data.replace("1.2.3-r2", "1.2.3")).expect("omit the package revision");
    machine.expect_choice(false);
}

#[test]
fn the_node_row_takes_node_from_one_package_while_npm_is_in_another() {
    let machine = node_machine(Some("nodejs"), "26.15.1");
    machine.system_package("nodejs", "26.15.1-2", &["node"]);
    machine.system_package("npm", "26.15.1-2", &["npm", "npx"]);
    let report = machine.install_with_cleanup();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(!machine.has_link("node"), "{report:?}");
    assert!(!machine.rig.scope.exposure_dir.join("npm").exists());
    assert!(!machine.rig.scope.exposure_dir.join("npx").exists());
    assert!(machine.rig.http.requests().is_empty());
}

#[test]
fn the_node_row_takes_a_distribution_version_older_or_newer_than_the_lock() {
    for version in ["24.0.0-1", "30.2.0-1"] {
        let machine = node_machine(Some("nodejs"), "26.15.1");
        machine.system_package("nodejs", version, &["node"]);
        let report = machine.install_with_cleanup();
        assert!(report.failed.is_empty(), "{version}: {report:?}");
        assert!(!machine.has_link("node"), "{version}: {report:?}");
        assert!(machine.rig.http.requests().is_empty(), "{version}");
        assert!(
            machine
                .rig
                .runner
                .lines()
                .iter()
                .all(|line| return !line.starts_with("tar")),
            "{version}: {:?}",
            machine.rig.runner.lines()
        );
    }
}

#[test]
fn the_node_row_without_a_system_node_installs_the_package_with_passwordless_sudo() {
    let machine = node_machine(Some("nodejs"), "26.15.1");
    let root = machine.root.clone();
    machine.rig.runner.on(
        "sudo --non-interactive pacman --sync --needed --noconfirm nodejs",
        Box::new(move |_| {
            write_system_package(&root, "nodejs", "26.15.1-2", &["node"]);
        }),
    );
    let report = machine.install_with_cleanup();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(!machine.has_link("node"), "{report:?}");
    let lines = machine.rig.runner.lines();
    assert!(
        lines
            .iter()
            .any(|line| return line == "sudo --non-interactive true"),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|line| return line
            == "sudo --non-interactive pacman --sync --needed --noconfirm nodejs"),
        "{lines:?}"
    );
    assert!(machine.rig.http.requests().is_empty());
}

#[test]
fn the_node_row_without_a_system_node_asks_the_desktop_when_sudo_needs_a_password() {
    let mut machine = node_machine(Some("nodejs"), "26.15.1");
    machine.rig.env = machine.rig.env.with("DISPLAY", ":0");
    machine
        .rig
        .runner
        .fail("sudo --non-interactive true", "a terminal is required");
    let root = machine.root.clone();
    machine.rig.runner.on(
        "pkexec pacman --sync --needed --noconfirm nodejs",
        Box::new(move |_| {
            write_system_package(&root, "nodejs", "26.15.1-2", &["node"]);
        }),
    );
    let report = machine.install_with_cleanup();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(!machine.has_link("node"), "{report:?}");
    let lines = machine.rig.runner.lines();
    assert!(
        lines
            .iter()
            .any(|line| return line == "pkexec pacman --sync --needed --noconfirm nodejs"),
        "{lines:?}"
    );
    assert!(machine.rig.http.requests().is_empty());
}

#[test]
fn the_node_row_skips_the_prompt_in_an_agent_run_or_without_a_desktop_session() {
    for (name, variables) in [
        (
            "agent run",
            vec![
                ("DISPLAY", ":0"),
                ("MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING", "1"),
            ],
        ),
        ("no desktop", vec![]),
    ] {
        let mut machine = node_machine(Some("nodejs"), "26.15.1");
        for (key, value) in variables {
            machine.rig.env = machine.rig.env.with(key, value);
        }
        machine
            .rig
            .runner
            .fail("sudo --non-interactive true", "a password is required");
        let report = machine.install_with_cleanup();
        assert!(!report.failed.is_empty(), "{name}: {report:?}");
        let message = &report.failed[0].1;
        assert!(message.contains("nodejs"), "{name}: {message}");
        assert!(
            message.contains("sudo pacman --sync --needed --noconfirm nodejs"),
            "{name}: {message}"
        );
        assert!(
            machine
                .rig
                .runner
                .lines()
                .iter()
                .all(|line| return !line.starts_with("pkexec")),
            "{name}: {:?}",
            machine.rig.runner.lines()
        );
        assert!(machine.rig.http.requests().is_empty(), "{name}");
        assert!(
            !machine.rig.scope.exposure_dir.join("node").exists(),
            "{name}"
        );
    }
}

#[test]
fn a_sudo_launched_install_runs_the_package_manager_directly_and_leaves_no_root_owned_file() {
    let mut machine = node_machine(Some("nodejs"), "26.15.1");
    machine.rig.env = machine
        .rig
        .env
        .with("SUDO_UID", "1000")
        .with("SUDO_GID", "1000");
    let old: PathBuf = machine
        .rig
        .scope
        .toolchain_root
        .join("node")
        .join("26.13.0")
        .join("bin")
        .join("node");
    write_executable(&old);
    let other_old: PathBuf = machine
        .rig
        .scope
        .other_toolchain_root
        .join("node")
        .join("26.14.0")
        .join("bin")
        .join("node");
    write_executable(&other_old);
    let downloads: PathBuf = machine
        .rig
        .scope
        .toolchain_root
        .join("downloads")
        .join("node")
        .join("26.13.0");
    fs::create_dir_all(&downloads).expect("old downloads");
    fs::write(downloads.join("node.tar.gz"), b"old").expect("old archive");
    let root = machine.root.clone();
    machine.rig.runner.on(
        "pacman --sync --needed --noconfirm nodejs",
        Box::new(move |_| {
            write_system_package(&root, "nodejs", "26.15.1-2", &["node"]);
        }),
    );
    let report = machine.install_with_cleanup();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(!machine.has_link("node"), "{report:?}");
    let lines = machine.rig.runner.lines();
    assert!(
        lines
            .iter()
            .any(|line| return line == "pacman --sync --needed --noconfirm nodejs"),
        "{lines:?}"
    );
    assert!(
        lines
            .iter()
            .all(|line| return !line.starts_with("sudo") && !line.starts_with("pkexec")),
        "{lines:?}"
    );
    assert!(machine.rig.http.requests().is_empty());
    assert!(
        !tool_directory(&machine.rig.scope.toolchain_root, "node")
            .expect("a plain name")
            .exists(),
        "the managed copies are removed by the cleanup"
    );
    assert!(
        !machine
            .rig
            .scope
            .toolchain_root
            .join("downloads")
            .join("node")
            .exists()
    );
    assert!(
        !tool_directory(&machine.rig.scope.other_toolchain_root, "node")
            .expect("a plain name")
            .exists(),
        "the copies in the other root are removed too"
    );
    assert!(files_owned_by_root(&machine.rig.scope.root).is_empty());
    assert!(files_owned_by_root(&machine.rig.scope.toolchain_root).is_empty());
}

#[test]
fn a_missing_system_node_stops_with_the_commands_when_no_route_can_install_it() {
    for (name, desktop) in [("no desktop", false), ("desktop prompt dismissed", true)] {
        let mut machine = node_machine(Some("nodejs"), "26.15.1");
        if desktop {
            machine.rig.env = machine.rig.env.with("DISPLAY", ":0");
        }
        machine
            .rig
            .runner
            .fail("sudo --non-interactive true", "a password is required");
        if desktop {
            machine.rig.runner.fail(
                "pkexec pacman --sync --needed --noconfirm nodejs",
                "dismissed",
            );
        }
        let report = machine.install_with_cleanup();
        assert!(!report.failed.is_empty(), "{name}: {report:?}");
        let message = &report.failed[0].1;
        assert!(message.contains("nodejs"), "{name}: {message}");
        assert!(
            message.contains("sudo pacman --sync --needed --noconfirm nodejs"),
            "{name}: {message}"
        );
        assert!(machine.rig.http.requests().is_empty(), "{name}");
    }
}

#[test]
fn a_managed_copy_a_running_process_executes_or_maps_is_kept_and_a_later_install_removes_it() {
    let machine = node_machine(Some("nodejs"), "26.15.1");
    machine.system_package("nodejs", "26.15.1-2", &["node"]);
    let held_root = machine.rig.scope.toolchain_root.clone();
    let held_dir = tool_directory(&held_root, "node").expect("a plain node directory");
    let held_node = held_dir
        .join("26.15.1")
        .join("node-v26.15.1-linux-x64")
        .join("bin")
        .join("node");
    write_executable(&held_node);
    let mapped = held_dir
        .join("26.15.1")
        .join("node-v26.15.1-linux-x64")
        .join("lib")
        .join("libnode.so");
    fs::create_dir_all(mapped.parent().expect("a parent")).expect("make the library folder");
    fs::write(&mapped, "mapped").expect("write the mapped file");
    let downloads = held_root.join("downloads").join("node").join("26.15.1");
    fs::create_dir_all(&downloads).expect("make the old downloads");
    fs::write(downloads.join("node.tar.gz"), "old").expect("write an old download");
    let unheld_root = machine.rig.scope.other_toolchain_root.clone();
    let unheld_dir = tool_directory(&unheld_root, "node").expect("a plain node directory");
    let unheld_node = unheld_dir
        .join("26.13.0")
        .join("node-v26.13.0-linux-x64")
        .join("bin")
        .join("node");
    write_executable(&unheld_node);
    let table = AProcessTable::a_process_table_in(machine.rig._directory.path());
    table.a_process_executing(101, &held_node);
    table.a_process_mapping(102, &[mapped.as_path()]);

    let report = machine.install_with_cleanup();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(!machine.has_link("node"), "{report:?}");
    assert!(
        held_dir.is_dir(),
        "the copy a process executes or maps stays"
    );
    assert!(
        !unheld_dir.exists(),
        "the copy nothing runs is still removed: {report:?}"
    );
    let kept_lines: Vec<&String> = report
        .warnings
        .iter()
        .filter(|warning| {
            return warning.contains(&held_dir.display().to_string())
                && warning.contains("2 running processes");
        })
        .collect();
    assert_eq!(
        kept_lines.len(),
        1,
        "one line names the kept copy and how many processes hold it: {report:?}"
    );
    assert!(kept_lines[0].contains("later install"), "{kept_lines:?}");

    table.remove_the_process(101);
    table.remove_the_process(102);
    let later = machine.install_with_cleanup();
    assert!(later.failed.is_empty(), "{later:?}");
    assert!(
        !held_dir.exists(),
        "a later install removes it once nothing runs from it: {later:?}"
    );
    assert!(!downloads.exists(), "its downloads go with it");
    assert!(!machine.has_link("node"), "{later:?}");
}

#[test]
fn a_process_whose_record_cannot_be_read_is_skipped_and_named_while_the_managed_copy_goes() {
    let machine = node_machine(Some("nodejs"), "26.15.1");
    machine.system_package("nodejs", "26.15.1-2", &["node"]);
    let root = machine.rig.scope.toolchain_root.clone();
    let old_dir = tool_directory(&root, "node").expect("a plain node directory");
    write_executable(
        &old_dir
            .join("26.14.0")
            .join("node-v26.14.0-linux-x64")
            .join("bin")
            .join("node"),
    );
    let table = AProcessTable::a_process_table_in(machine.rig._directory.path());
    table.a_process_whose_maps_cannot_be_read(303);

    let report = machine.install_with_cleanup();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(
        !old_dir.exists(),
        "a process whose record could not be read was skipped, so the copy goes"
    );
    let named: Vec<&String> = report
        .warnings
        .iter()
        .filter(|warning| return warning.contains("303") && warning.contains("could not read"))
        .collect();
    assert_eq!(
        named.len(),
        1,
        "one line names the process this run skipped: {report:?}"
    );
}

#[test]
fn an_immutable_system_keeps_the_locked_node_archive() {
    let mut machine = node_machine(Some("nodejs"), "26.15.1");
    machine.system_package("nodejs", "26.15.1-2", &["node"]);
    let marker = machine.root.join("run/ostree-booted");
    fs::create_dir_all(marker.parent().expect("marker parent")).expect("marker dir");
    fs::write(&marker, []).expect("marker");
    let url = "https://example.invalid/node-linux.tar.gz";
    let body = b"node archive";
    machine.rig.http.serve(url, body);
    machine.rig.lock.tools[0].artifacts =
        vec![("linux-x64".to_string(), archive_artifact(url, body))];
    unpack_node_with_tar(&machine.rig);
    let report = machine.install_with_cleanup();
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(machine.rig.http.requests(), vec![url.to_string()]);
    let linked = machine.linked("node");
    assert_ne!(linked, machine.root.join("usr/bin/node"));
    assert!(
        linked.starts_with(&machine.rig.scope.toolchain_root),
        "{}",
        linked.display()
    );
    assert!(
        machine
            .rig
            .runner
            .lines()
            .iter()
            .any(|line| return line.starts_with("tar")),
        "{:?}",
        machine.rig.runner.lines()
    );
}

#[test]
fn a_debian_package_supplies_the_node_row_at_another_version() {
    let mut machine = Machine::other_system();
    machine.rig.lock = node_lock(Some("nodejs"), "26.15.1");
    write_executable(&machine.root.join("usr/bin/node"));
    write_executable(&machine.root.join("usr/bin/dpkg-query"));
    let db = machine.root.join("var/lib/dpkg");
    fs::create_dir_all(db.join("info")).expect("package lists");
    fs::create_dir_all(db.join("updates")).expect("transaction directory");
    fs::write(
        db.join("status"),
        "Package: nodejs\nStatus: install ok installed\nArchitecture: amd64\nVersion: 20.0.0-1\nDescription: Node.js\n",
    )
    .expect("dpkg status");
    fs::write(
        db.join("info/nodejs.list"),
        "/.\n/usr\n/usr/bin\n/usr/bin/node\n",
    )
    .expect("file list");
    let report = machine.install_with_cleanup();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(!machine.has_link("node"), "{report:?}");
    assert!(machine.rig.http.requests().is_empty());
}

#[test]
fn an_alpine_package_supplies_the_node_row_at_another_version() {
    let mut machine = Machine::other_system();
    machine.rig.lock = node_lock(Some("nodejs"), "26.15.1");
    write_executable(&machine.root.join("usr/bin/node"));
    machine.apk("F:usr/bin\nR:node");
    let index = machine.root.join("lib/apk/db/installed");
    let data = fs::read_to_string(&index).expect("read the installed package record");
    fs::write(
        index,
        data.replace("P:uv", "P:nodejs")
            .replace("1.2.3-r2", "20.0.0-r2"),
    )
    .expect("nodejs record");
    let report = machine.install_with_cleanup();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(!machine.has_link("node"), "{report:?}");
    assert!(machine.rig.http.requests().is_empty());
}

#[test]
fn macos_keeps_the_locked_node_archive() {
    let mut machine = node_machine(Some("nodejs"), "26.15.1");
    machine.rig.host.platform = "macos-arm64".to_string();
    machine.rig.host.family = Some(super::model::OsFamily::Macos);
    let url = "https://example.invalid/node-macos.tar.gz";
    let body = b"node mac archive";
    machine.rig.http.serve(url, body);
    machine.rig.lock.tools[0].artifacts =
        vec![("macos-arm64".to_string(), archive_artifact(url, body))];
    unpack_node_with_tar(&machine.rig);
    let report = machine.install_with_cleanup();
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(machine.rig.http.requests(), vec![url.to_string()]);
    let linked = machine.linked("node");
    assert!(
        linked.starts_with(&machine.rig.scope.toolchain_root),
        "{}",
        linked.display()
    );
    assert!(
        machine
            .rig
            .runner
            .lines()
            .iter()
            .all(|line| return !line.starts_with("pacman")),
        "{:?}",
        machine.rig.runner.lines()
    );
}

#[test]
fn a_distribution_tool_gets_no_exposure_link_and_an_older_one_is_removed() {
    let machine = Machine::new();
    machine.system_package("uv", "1.2.3-1", &["uv", "uvx"]);
    fs::create_dir_all(&machine.rig.scope.exposure_dir).expect("make the farm");
    let system = machine.root.join("usr/bin");
    std::os::unix::fs::symlink(system.join("uv"), machine.rig.scope.exposure_dir.join("uv"))
        .expect("leave an old uv link");
    std::os::unix::fs::symlink(
        system.join("uvx"),
        machine.rig.scope.exposure_dir.join("uvx"),
    )
    .expect("leave an old uvx link");
    let report = machine.install();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(
        fs::symlink_metadata(machine.rig.scope.exposure_dir.join("uv")).is_err(),
        "the distribution supplies uv, so no exposure link stands for it: {report:?}"
    );
    assert!(
        fs::symlink_metadata(machine.rig.scope.exposure_dir.join("uvx")).is_err(),
        "the distribution supplies uvx, so no exposure link stands for it: {report:?}"
    );
    assert!(report.missing_bins.is_empty(), "{report:?}");
    assert!(
        report
            .removed_exposure_links
            .iter()
            .any(|line| return line.contains("uv") && line.contains("distribution supplies uv")),
        "the report names the removed link and why: {report:?}"
    );
}

#[test]
fn unresolvable_bins_ignores_a_tool_the_distribution_supplies() {
    let machine = Machine::new();
    machine.system_package("uv", "1.2.3-1", &["uv", "uvx"]);
    let ctx = Context {
        runner: &machine,
        ..machine.rig.context()
    };
    let selected = super::system_packages::for_install_or_list(&ctx);
    let tools: Vec<&super::model::LockedTool> = ctx.tools.iter().collect();
    assert_eq!(
        super::exposure::unresolvable_bins(&selected, &tools),
        Vec::<String>::new(),
        "a tool the distribution supplies needs no exposure link, so its bins are not unresolved"
    );
}

#[test]
fn inventory_accepts_a_system_tool_with_no_exposure_link() {
    let machine = Machine::new();
    machine.system_package("uv", "1.2.3-1", &["uv", "uvx"]);
    let installed = machine.install_with_cleanup();
    assert!(installed.failed.is_empty(), "{installed:?}");
    for name in ["uv", "uvx"] {
        let path = machine.rig.scope.exposure_dir.join(name);
        if path.symlink_metadata().is_ok() {
            fs::remove_file(&path).expect("take the old link away");
        }
    }
    let status = super::status_cmd::run_status(
        &machine.rig.scope,
        &machine.rig.env,
        &machine,
        &machine.rig.host,
    )
    .expect("inventory");
    assert!(status.text.contains("ok      uv  1.2.3"), "{}", status.text);
    assert!(!status.text.contains("drift   uv  "), "{}", status.text);
}

#[test]
fn a_managed_copy_link_is_removed_rather_than_pointed_at_the_distribution_package() {
    let machine = node_machine(Some("nodejs"), "26.15.1");
    machine.system_package("nodejs", "26.15.1-2", &["node"]);
    let root = machine.rig.scope.toolchain_root.clone();
    let old_dir = tool_directory(&root, "node").expect("a plain node directory");
    let old_node = old_dir
        .join("26.13.0")
        .join("node-v26.13.0-linux-x64")
        .join("bin")
        .join("node");
    write_executable(&old_node);
    fs::create_dir_all(&machine.rig.scope.exposure_dir).expect("make the farm");
    let exposure_link = machine.rig.scope.exposure_dir.join("node");
    std::os::unix::fs::symlink(&old_node, &exposure_link).expect("leave an exposure link");
    let legacy_link = machine.rig.scope.home.join(".local/bin/node");
    fs::create_dir_all(legacy_link.parent().expect("a parent")).expect("make the folder");
    std::os::unix::fs::symlink(&old_node, &legacy_link).expect("leave another link");
    let report = machine.install_with_cleanup();
    assert!(report.failed.is_empty(), "{report:?}");
    assert!(
        fs::symlink_metadata(&exposure_link).is_err(),
        "the exposure link is removed, not pointed at the distribution binary: {report:?}"
    );
    assert!(
        fs::symlink_metadata(&legacy_link).is_err(),
        "a link to the managed copy is removed before the copy goes: {report:?}"
    );
    assert!(
        !old_dir.exists(),
        "the managed copy goes once its links are removed: {report:?}"
    );
}

fn lock_of_tools(tools: &str) -> Lock {
    let text: String = format!(
        "{{\"schemaVersion\": 1, \"generatedFrom\": \"chromapm.plan.jsonc\", \"tools\": {{{tools}}}}}"
    );
    return parse_lock(ScopeKind::Repo, &text, "test lock")
        .expect("test lock parses")
        .lock;
}

#[test]
fn an_unavailable_system_package_row_leaves_an_independent_row_installed_at_the_entry_point() {
    let mut machine = Machine::new();
    let lock_tools: String = format!(
        r#""blocked": {{"request": "github:example/blocked@1.2.3", "version": "1.2.3", "route": "archive", "bins": ["blocked"], "env": {{}}, "options": {{"systemPackage": "blocked-package"}}, "artifacts": {{"linux-x64": {{"url": "https://example.invalid/blocked.tar.gz", "sha256": "{SAMPLE_SHA256}"}}}}}},
    "cargo:healthy": {{"request": "cargo:healthy@1.2.3", "version": "1.2.3", "route": "cargo-binstall", "manager": "cargo", "packageId": "healthy", "bins": ["healthy"], "env": {{}}, "options": {{}}, "artifacts": {{}}}}"#
    );
    machine.rig.lock = lock_of_tools(&lock_tools);
    let plan_tools: &str = r#""blocked": {"request": "github:example/blocked@1.2.3", "route": "archive", "bins": ["blocked"], "options": {"systemPackage": "blocked-package"}},
    "cargo:healthy": {"request": "cargo:healthy@1.2.3", "route": "cargo-binstall", "manager": "cargo", "packageId": "healthy", "bins": ["healthy"]}"#;
    fs::write(
        &machine.rig.scope.plan_file,
        format!("{{\"schemaVersion\": 1, \"tools\": {{{plan_tools}}}}}\n"),
    )
    .expect("write the plan");
    fs::write(&machine.rig.scope.lock_file, render_lock(&machine.rig.lock))
        .expect("write the lock");
    machine
        .rig
        .runner
        .fail("sudo --non-interactive true", "a password is required");
    machine
        .rig
        .runner
        .on("cargo binstall", fake_binstall(&["healthy"]));

    let report = run_sync(
        &machine.rig.scope,
        &machine.rig.env,
        &machine,
        &machine.rig.http,
        &machine.rig.host,
    )
    .expect("the install runs");

    assert_eq!(
        report
            .failed
            .iter()
            .map(|(id, _)| return id.as_str())
            .collect::<Vec<&str>>(),
        vec!["blocked"],
        "{report:?}"
    );
    assert_eq!(
        report.installed,
        vec!["cargo:healthy".to_string()],
        "{report:?}"
    );
    assert!(
        machine.rig.http.requests().is_empty(),
        "the unavailable distribution row is not installed from its archive: {:?}",
        machine.rig.http.requests()
    );
    let blocked_dir = tool_directory(&machine.rig.scope.toolchain_root, "blocked")
        .expect("a plain directory name");
    assert!(
        !blocked_dir.exists(),
        "no managed fallback of the unavailable row is left: {report:?}"
    );
    assert!(
        machine.rig.scope.exposure_dir.join("healthy").exists(),
        "the independent row is exposed: {report:?}"
    );
    assert!(
        !machine.rig.scope.exposure_dir.join("blocked").exists(),
        "the unavailable row is not exposed: {report:?}"
    );
}

#[test]
fn every_unavailable_system_package_row_is_reported_and_the_desktop_prompt_is_skipped_in_an_agent_run()
 {
    let mut machine = Machine::new();
    let lock_tools: &str = r#""node": {"request": "node@1.2.3", "version": "1.2.3", "route": "archive", "bins": ["node"], "env": {}, "options": {"systemPackage": "nodejs"}, "artifacts": {"linux-x64": {"url": "https://example.invalid/node.tar.gz", "sha256": "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791"}}},
    "uv": {"request": "github:astral-sh/uv@1.2.3", "version": "1.2.3", "route": "archive", "bins": ["uv", "uvx"], "env": {}, "options": {"systemPackage": "uv"}, "artifacts": {"linux-x64": {"url": "https://example.invalid/uv.tar.gz", "sha256": "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791"}}},
    "cargo:healthy": {"request": "cargo:healthy@1.2.3", "version": "1.2.3", "route": "cargo-binstall", "manager": "cargo", "packageId": "healthy", "bins": ["healthy"], "env": {}, "options": {}, "artifacts": {}}"#;
    machine.rig.lock = lock_of_tools(lock_tools);
    machine.rig.env = machine
        .rig
        .env
        .with("DISPLAY", ":0")
        .with("MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING", "1");
    machine
        .rig
        .runner
        .fail("sudo --non-interactive true", "a password is required");
    machine
        .rig
        .runner
        .on("cargo binstall", fake_binstall(&["healthy"]));

    let report = machine.install();

    assert_eq!(
        report
            .failed
            .iter()
            .map(|(id, _)| return id.as_str())
            .collect::<Vec<&str>>(),
        vec!["node", "uv"],
        "{report:?}"
    );
    for (id, package, executable) in [("node", "nodejs", "node"), ("uv", "uv", "uv")] {
        let (_, message) = report
            .failed
            .iter()
            .find(|(failed_id, _)| return failed_id == id)
            .expect("the failed row is reported");
        assert!(
            message.contains(package) && message.contains("agent run"),
            "{executable}: {message}"
        );
        assert!(
            message.contains(&format!(
                "sudo pacman --sync --needed --noconfirm {package}"
            )),
            "{executable}: {message}"
        );
    }
    assert!(
        machine
            .rig
            .runner
            .lines()
            .iter()
            .all(|line| return !line.starts_with("pkexec")),
        "the desktop prompt is skipped: {:?}",
        machine.rig.runner.lines()
    );
    assert_eq!(
        report.installed,
        vec!["cargo:healthy".to_string()],
        "{report:?}"
    );
    assert!(machine.rig.http.requests().is_empty());
    assert!(!machine.rig.scope.exposure_dir.join("node").exists());
    assert!(!machine.rig.scope.exposure_dir.join("uv").exists());
}

#[test]
fn a_dependent_row_fails_safely_when_its_distribution_prerequisite_is_unavailable() {
    let mut machine = Machine::new();
    let lock_tools: &str = r#""uv": {"request": "github:astral-sh/uv@1.2.3", "version": "1.2.3", "route": "archive", "bins": ["uv", "uvx"], "env": {}, "options": {"systemPackage": "uv"}, "artifacts": {"linux-x64": {"url": "https://example.invalid/uv.tar.gz", "sha256": "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791"}}},
    "pipx:slopo": {"request": "pipx:slopo@1.2.3", "version": "1.2.3", "route": "uv", "manager": "uvx", "packageId": "slopo", "bins": ["slopo"], "env": {}, "options": {}, "artifacts": {}},
    "cargo:healthy": {"request": "cargo:healthy@1.2.3", "version": "1.2.3", "route": "cargo-binstall", "manager": "cargo", "packageId": "healthy", "bins": ["healthy"], "env": {}, "options": {}, "artifacts": {}}"#;
    machine.rig.lock = lock_of_tools(lock_tools);
    machine
        .rig
        .runner
        .fail("sudo --non-interactive true", "a password is required");
    machine
        .rig
        .runner
        .on("cargo binstall", fake_binstall(&["healthy"]));

    let report = machine.install();

    assert_eq!(
        report
            .failed
            .iter()
            .map(|(id, _)| return id.as_str())
            .collect::<Vec<&str>>(),
        vec!["uv", "pipx:slopo"],
        "{report:?}"
    );
    let slopo_failure = &report
        .failed
        .iter()
        .find(|(id, _)| return id == "pipx:slopo")
        .expect("the dependent row's failure is reported")
        .1;
    assert!(
        slopo_failure.contains("uv is not installed in the toolchain; the uv stage must run first"),
        "{slopo_failure}"
    );
    assert!(
        machine
            .rig
            .runner
            .lines()
            .iter()
            .all(|line| return !line.starts_with("uv ")),
        "the dependent installer does not run without its prerequisite: {:?}",
        machine.rig.runner.lines()
    );
    assert_eq!(
        report.installed,
        vec!["cargo:healthy".to_string()],
        "{report:?}"
    );
    assert!(!machine.rig.scope.exposure_dir.join("uv").exists());
    assert!(!machine.rig.scope.exposure_dir.join("slopo").exists());
}

#[test]
fn a_nodes_unavailable_system_package_keeps_pnpm_dependents_uninstalled() {
    let mut machine = Machine::new();
    let lock_tools: &str = r#""node": {"request": "node@1.2.3", "version": "1.2.3", "route": "archive", "bins": ["node"], "env": {}, "options": {"systemPackage": "nodejs"}, "artifacts": {"linux-x64": {"url": "https://example.invalid/node.tar.gz", "sha256": "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791"}}},
    "pnpm": {"request": "github:pnpm/pnpm@1.2.3", "version": "1.2.3", "route": "archive", "bins": ["pnpm"], "env": {}, "options": {}, "artifacts": {"linux-x64": {"url": "https://example.invalid/pnpm.tar.gz", "sha256": "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791"}}},
    "npm:wrangler": {"request": "npm:wrangler@1.2.3", "version": "1.2.3", "route": "pnpm", "manager": "pnpm", "packageId": "wrangler", "bins": ["wrangler"], "env": {}, "options": {}, "artifacts": {}},
    "cargo:healthy": {"request": "cargo:healthy@1.2.3", "version": "1.2.3", "route": "cargo-binstall", "manager": "cargo", "packageId": "healthy", "bins": ["healthy"], "env": {}, "options": {}, "artifacts": {}}"#;
    machine.rig.lock = lock_of_tools(lock_tools);
    machine
        .rig
        .runner
        .fail("sudo --non-interactive true", "a password is required");
    machine
        .rig
        .runner
        .on("cargo binstall", fake_binstall(&["healthy"]));
    machine.rig.runner.on(
        "tar",
        Box::new(|request| {
            let position = request
                .args
                .iter()
                .position(|argument| return argument == "--directory")
                .expect("a tar directory");
            write_executable(
                &PathBuf::from(&request.args[position + 1])
                    .join("bin")
                    .join("pnpm"),
            );
        }),
    );

    let report = machine.install();

    assert_eq!(
        report
            .failed
            .iter()
            .map(|(id, _)| return id.as_str())
            .collect::<Vec<&str>>(),
        vec!["node", "pnpm", "npm:wrangler"],
        "{report:?}"
    );
    assert!(machine.rig.http.requests().is_empty(), "{report:?}");
    assert_eq!(
        report.installed,
        vec!["cargo:healthy".to_string()],
        "{report:?}"
    );
    for name in ["node", "pnpm", "wrangler"] {
        assert!(
            !machine.rig.scope.exposure_dir.join(name).exists(),
            "{name}: {report:?}"
        );
    }
}

#[test]
fn a_partial_selection_keeps_a_system_package_row_installed_by_its_managed_route() {
    let mut machine = node_machine(Some("nodejs"), "26.15.1");
    let url: &str = "https://example.invalid/node-linux.tar.gz";
    let body: &[u8] = b"node archive";
    machine.rig.http.serve(url, body);
    machine.rig.lock.tools[0].artifacts =
        vec![("linux-x64".to_string(), archive_artifact(url, body))];
    unpack_node_with_tar(&machine.rig);
    let only: Vec<String> = vec!["node".to_string()];
    let ctx = Context {
        runner: &machine,
        ..machine.rig.context()
    };

    let report = sync_tools(&ctx, Some(&only));

    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(report.installed, vec!["node".to_string()], "{report:?}");
    assert_eq!(machine.rig.http.requests(), vec![url.to_string()]);
    assert!(
        machine
            .linked("node")
            .starts_with(&machine.rig.scope.toolchain_root)
    );
    assert!(
        machine
            .rig
            .runner
            .lines()
            .iter()
            .all(|line| return !line.starts_with("sudo") && !line.starts_with("pkexec")),
        "{:?}",
        machine.rig.runner.lines()
    );
}

#[test]
fn an_unavailable_system_package_row_never_downloads_its_archive_even_when_it_is_served() {
    let mut machine = Machine::new();
    let url: &str = "https://example.invalid/blocked.tar.gz";
    let body: &[u8] = b"blocked archive";
    machine.rig.http.serve(url, body);
    let sha: String = sha256_hex(body);
    let lock_tools: String = format!(
        r#""blocked": {{"request": "github:example/blocked@1.2.3", "version": "1.2.3", "route": "archive", "bins": ["blocked"], "env": {{}}, "options": {{"systemPackage": "blocked-package"}}, "artifacts": {{"linux-x64": {{"url": "{url}", "sha256": "{sha}"}}}}}},
    "cargo:healthy": {{"request": "cargo:healthy@1.2.3", "version": "1.2.3", "route": "cargo-binstall", "manager": "cargo", "packageId": "healthy", "bins": ["healthy"], "env": {{}}, "options": {{}}, "artifacts": {{}}}}"#
    );
    machine.rig.lock = lock_of_tools(&lock_tools);
    machine
        .rig
        .runner
        .fail("sudo --non-interactive true", "a password is required");
    machine
        .rig
        .runner
        .on("cargo binstall", fake_binstall(&["healthy"]));
    machine.rig.runner.on(
        "tar",
        Box::new(|_| panic!("the unavailable row's archive must never be unpacked")),
    );

    let report = machine.install();

    assert_eq!(
        report
            .failed
            .iter()
            .map(|(id, _)| return id.as_str())
            .collect::<Vec<&str>>(),
        vec!["blocked"],
        "{report:?}"
    );
    assert_eq!(
        report.installed,
        vec!["cargo:healthy".to_string()],
        "{report:?}"
    );
    assert!(
        machine.rig.http.requests().is_empty(),
        "the served archive is never requested: {:?}",
        machine.rig.http.requests()
    );
    assert!(
        machine
            .rig
            .runner
            .lines()
            .iter()
            .all(|line| return !line.starts_with("tar")),
        "no archive command runs: {:?}",
        machine.rig.runner.lines()
    );
}

#[test]
fn an_unavailable_system_package_with_no_package_manager_is_reported_despite_named_rows() {
    let mut machine = Machine::new();
    fs::remove_file(machine.root.join("usr/bin/pacman")).expect("remove the Arch manager");
    let lock_tools: &str = r#""blocked": {"request": "github:example/blocked@1.2.3", "version": "1.2.3", "route": "archive", "bins": ["blocked"], "env": {}, "options": {"systemPackage": "blocked-package"}, "artifacts": {"linux-x64": {"url": "https://example.invalid/blocked.tar.gz", "sha256": "439e9c438acdf6a6ffe47418da709153d66c4bed812e30a473faacb107dd2791"}}},
    "cargo:healthy": {"request": "cargo:healthy@1.2.3", "version": "1.2.3", "route": "cargo-binstall", "manager": "cargo", "packageId": "healthy", "bins": ["healthy"], "env": {}, "options": {}, "artifacts": {}}"#;
    machine.rig.lock = lock_of_tools(lock_tools);
    machine
        .rig
        .runner
        .on("cargo binstall", fake_binstall(&["healthy"]));

    let report = machine.install();

    assert_eq!(
        report
            .failed
            .iter()
            .map(|(id, _)| return id.as_str())
            .collect::<Vec<&str>>(),
        vec!["blocked"],
        "{report:?}"
    );
    assert!(
        report.failed[0]
            .1
            .contains("no supported distribution package manager"),
        "{report:?}"
    );
    assert_eq!(
        report.installed,
        vec!["cargo:healthy".to_string()],
        "{report:?}"
    );
    assert!(machine.rig.http.requests().is_empty(), "{report:?}");
}
