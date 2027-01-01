//! Inert Podman stand-in fixture setup for base image command tests.

use crate::base_image_command_support::normalization::normalize_argument;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use tempfile::TempDir;

pub struct Standin {
    pub root: TempDir,
    pub cwd: PathBuf,
    pub config_path: PathBuf,
    pub log_path: PathBuf,
}

impl Standin {
    pub fn new(config: &Value) -> Standin {
        let base: PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target/base-image-command-tests");
        fs::create_dir_all(base.as_path()).expect("test scratch base exists");
        let root: TempDir = tempfile::Builder::new()
            .prefix("case-")
            .tempdir_in(base.as_path())
            .expect("case folder is made");
        let cwd: PathBuf = root.path().join("cwd");
        fs::create_dir_all(cwd.as_path()).expect("case cwd exists");
        fs::create_dir_all(root.path().join("home")).expect("case home exists");
        fs::create_dir_all(root.path().join("runtime")).expect("case runtime exists");
        let bin: PathBuf = root.path().join("bin");
        fs::create_dir_all(bin.as_path()).expect("stand-in bin exists");
        let helper: &str = env!("CARGO_BIN_EXE_base_image_command_podman_stand_in");
        symlink(helper, bin.join("podman")).expect("podman stand-in link is made");
        symlink(helper, bin.join("node")).expect("node stand-in link is made");
        let config_path: PathBuf = root.path().join("standin-config.json");
        let log_path: PathBuf = root.path().join("calls.jsonl");
        fs::write(
            config_path.as_path(),
            serde_json::to_string_pretty(config).expect("config serializes"),
        )
        .expect("config is written");
        return Standin {
            root,
            cwd,
            config_path,
            log_path,
        };
    }

    pub fn environment(&self) -> BTreeMap<String, String> {
        let mut environment: BTreeMap<String, String> = std::env::vars()
            .filter(|(name, _value)| return name != "DBUS_SESSION_BUS_ADDRESS")
            .collect();
        let bin: String = self.root.path().join("bin").to_string_lossy().into_owned();
        environment.insert(String::from("PATH"), bin);
        environment.insert(
            String::from("HOME"),
            self.root.path().join("home").to_string_lossy().into_owned(),
        );
        environment.insert(
            String::from("XDG_RUNTIME_DIR"),
            self.root
                .path()
                .join("runtime")
                .to_string_lossy()
                .into_owned(),
        );
        environment.insert(
            String::from("CONTAINER_LIMIT_DISK_WEIGHT"),
            String::from("off"),
        );
        environment.insert(
            String::from("BASE_IMAGE_STANDIN_CONFIG"),
            self.config_path.to_string_lossy().into_owned(),
        );
        environment.insert(
            String::from("BASE_IMAGE_STANDIN_LOG"),
            self.log_path.to_string_lossy().into_owned(),
        );
        return environment;
    }

    pub fn read_calls(&self) -> Vec<Vec<String>> {
        let log_text: String = fs::read_to_string(self.log_path.as_path()).unwrap_or_default();
        let mut calls: Vec<Vec<String>> = Vec::new();
        for line in log_text.split('\n') {
            if line.is_empty() {
                continue;
            }
            let arguments: Vec<String> =
                serde_json::from_str(line).expect("call line is a JSON string array");
            let repo: PathBuf = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .ancestors()
                .nth(3)
                .expect("repository root")
                .to_path_buf();
            calls.push(
                arguments
                    .iter()
                    .map(|argument| return normalize_argument(argument, repo.as_path()))
                    .collect(),
            );
        }
        return calls;
    }
}
