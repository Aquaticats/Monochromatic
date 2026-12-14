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
