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
use super::runner::{
    RunOutcome,
    RunRequest,
    Runner,
};
use super::sync::{
    SyncReport,
    sync_tools,
};

struct Machine {
    root: PathBuf,
    rig: Rig,
}

impl Runner for Machine {
    fn system_root(&self) -> Option<&Path> {
        return Some(&self.root);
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
            rig,
        };
    }

    fn system_package(
        &self,
        package: &str,
        version: &str,
        binaries: &[&str],
    ) {
        let dir = self
            .root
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
            if !self.root.join(&rel).exists() {
                write_executable(&self.root.join(&rel));
            }
            files.push_str(&format!("{rel}\n"));
        }
        fs::write(dir.join("files"), files).expect("installed package file list");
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

    fn linked(
        &self,
        name: &str,
    ) -> PathBuf {
        return fs::read_link(self.rig.scope.exposure_dir.join(name)).expect("exposed command");
    }
}

#[test]
fn a_matching_system_install_wins_without_overwriting_the_managed_copy() {
    let machine = Machine::new();
    let managed = machine.managed();
    let before = fs::read(&managed).expect("the managed executable");
    machine.system_package("uv", "1:1.2.3-2.1", &["uv", "uvx"]);
    let report = machine.install();
    assert!(report.failed.is_empty(), "{report:?}");
    assert_eq!(machine.linked("uv"), machine.root.join("usr/bin/uv"));
    assert_eq!(machine.linked("uvx"), machine.root.join("usr/bin/uvx"));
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
    assert_eq!(machine.linked("uv"), machine.root.join("usr/bin/uv"));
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
    assert_eq!(machine.linked("uv"), machine.root.join("usr/bin/uv"));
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
    assert_eq!(machine.linked("pn"), machine.root.join("usr/bin/pnpm"));
    assert_eq!(machine.linked("pnpm"), machine.linked("pn"));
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
        assert_eq!(
            machine.linked(command),
            machine.root.join("usr/bin").join(command)
        );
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
        let expected = if prefer {
            self.root.join("usr/bin/uv")
        } else {
            managed
        };
        assert_eq!(self.linked("uv"), expected);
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
    fs::remove_file(machine.root.join("usr/bin/uvx")).expect("the package was changed");
    let drift = status();
    assert!(
        drift.drifted
            && drift.text.contains("drift   uv  ")
            && drift.text.contains("install --frozen-lockfile"),
        "{}",
        drift.text
    );
    assert_eq!(
        machine.linked("uvx"),
        machine.root.join("usr/bin/uvx"),
        "list must be read-only"
    );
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
        assert_eq!(machine.linked(command), system.join(command));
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
