//! Disposable case folders,
//! controls and fixed PATH links.

use git_policy_cli_e2e::check_guest_start_probe_fixture::{
    green_markers,
    no_configuration_markers,
};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use tempfile::TempDir;

/// Build the valid control files from the captured marker arrays.
pub fn valid_controls() -> BTreeMap<String, String> {
    let union: String = format!(
        "{}\n{}\n",
        green_markers().join("\n"),
        no_configuration_markers().join("\n")
    );
    let mut controls: BTreeMap<String, String> = BTreeMap::new();
    controls.insert(
        String::from("guest-crate-build.log"),
        String::from("DONE=0\n"),
    );
    controls.insert(String::from("poll-statuses"), String::from("0\n"));
    controls.insert(String::from("exec-green.stdout"), union.clone());
    controls.insert(String::from("exec-no-configuration.stdout"), union);
    return controls;
}

/// One disposable case folder with fixed environment.
pub struct CaseFolder {
    /// Disposable root guard.
    _temporary: TempDir,
    /// Case folder root.
    pub root: PathBuf,
    /// Log folder the case uses.
    pub logs: PathBuf,
    /// Trace file.
    pub trace: PathBuf,
    /// Child environment pairs.
    pub environment: Vec<(String, String)>,
}

impl CaseFolder {
    /// Create one disposable case folder with controls and fixed PATH links.
    pub fn create(
        prefix: &str,
        backend: Option<&str>,
        changes: &BTreeMap<String, Option<String>>,
        precreate_logs: bool,
        precreate: &BTreeMap<String, String>,
    ) -> CaseFolder {
        let base: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        fs::create_dir_all(base.as_path()).expect("test scratch base is made");
        let temporary: TempDir = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir_in(base.as_path())
            .expect("disposable case folder is made");
        let root: PathBuf = temporary.path().to_path_buf();
        let logs: PathBuf = root.join("logs");
        let controls: PathBuf = root.join("controls");
        let trace: PathBuf = root.join("trace.jsonl");
        let bin: PathBuf = root.join("bin");
        let home: PathBuf = root.join("home");
        let runtime: PathBuf = root.join("runtime");
        let temporary_folder: PathBuf = root.join("tmp");
        let cache: PathBuf = root.join("cache");
        let config: PathBuf = root.join("config");
        let data: PathBuf = root.join("data");
        let state: PathBuf = root.join("state");
        for folder in [
            &controls,
            &bin,
            &home,
            &runtime,
            &temporary_folder,
            &cache,
            &config,
            &data,
            &state,
        ] {
            fs::create_dir_all(folder.as_path()).expect("case folder is made");
        }
        fs::set_permissions(runtime.as_path(), fs::Permissions::from_mode(0o700))
            .expect("runtime folder is owner only");
        if precreate_logs {
            fs::create_dir_all(logs.as_path()).expect("log folder is made");
            fs::set_permissions(logs.as_path(), fs::Permissions::from_mode(0o700))
                .expect("log folder is owner only");
        }
        let helper: PathBuf =
            PathBuf::from(env!("CARGO_BIN_EXE_check_guest_start_probe_inert_program"));
        for name in ["mvm", "node", "tar", "python3"] {
            std::os::unix::fs::symlink(helper.as_path(), bin.join(name).as_path())
                .expect("inert program link is made");
        }
        let mut merged: BTreeMap<String, String> = valid_controls();
        for (name, value) in changes {
            match value {
                Some(text) => {
                    merged.insert(name.clone(), text.clone());
                }
                None => {
                    merged.remove(name);
                }
            }
        }
        for (name, text) in merged {
            fs::write(controls.join(name).as_path(), text.as_bytes())
                .expect("control file is written");
        }
        for (relative, text) in precreate {
            let full: PathBuf = root.join(relative);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("precreate parent is made");
            }
            fs::write(full.as_path(), text.as_bytes()).expect("precreate file is written");
            fs::set_permissions(full.as_path(), fs::Permissions::from_mode(0o644))
                .expect("precreate mode is set");
        }
        let mut environment: Vec<(String, String)> = vec![
            (String::from("PATH"), bin.to_string_lossy().into_owned()),
            (String::from("HOME"), home.to_string_lossy().into_owned()),
            (
                String::from("XDG_RUNTIME_DIR"),
                runtime.to_string_lossy().into_owned(),
            ),
            (
                String::from("TMPDIR"),
                temporary_folder.to_string_lossy().into_owned(),
            ),
            (
                String::from("TMP"),
                temporary_folder.to_string_lossy().into_owned(),
            ),
            (
                String::from("XDG_CACHE_HOME"),
                cache.to_string_lossy().into_owned(),
            ),
            (
                String::from("XDG_CONFIG_HOME"),
                config.to_string_lossy().into_owned(),
            ),
            (
                String::from("XDG_DATA_HOME"),
                data.to_string_lossy().into_owned(),
            ),
            (
                String::from("XDG_STATE_HOME"),
                state.to_string_lossy().into_owned(),
            ),
            (
                String::from("CHECK_GUEST_START_PROBE_TRACE"),
                trace.to_string_lossy().into_owned(),
            ),
            (
                String::from("CHECK_GUEST_START_PROBE_CONTROLS"),
                controls.to_string_lossy().into_owned(),
            ),
            (String::from("LANG"), String::from("C.UTF-8")),
        ];
        if let Some(word) = backend {
            environment.push((String::from("MVM_BACKEND"), word.to_owned()));
        }
        return CaseFolder {
            _temporary: temporary,
            root,
            logs,
            trace,
            environment,
        };
    }

    /// The case path with no trailing separator.
    pub fn path(&self) -> &Path {
        return self.root.as_path();
    }
}
