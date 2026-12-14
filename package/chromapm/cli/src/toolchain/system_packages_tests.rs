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
