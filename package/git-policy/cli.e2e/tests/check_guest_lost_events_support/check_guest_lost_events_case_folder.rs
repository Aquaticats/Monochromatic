//! Disposable case folders,
//! fixed environments and inert stand-in links for the lost-event tests.

use crate::support::valid_controls;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use tempfile::TempDir;

/// The owner-only mode control and runtime folders use.
const PRIVATE_DIRECTORY_MODE: u32 = 0o700;

/// The mode control files use so modes stay equal across umasks.
const CONTROL_FILE_MODE: u32 = 0o644;

/// One disposable case folder with its fixed environment.
pub struct CaseFolder {
    /// The disposable root guard.
    _temporary: TempDir,
    /// The case folder root.
    pub root: PathBuf,
    /// The log folder the case uses.
    pub logs: PathBuf,
    /// The trace file.
    pub trace: PathBuf,
    /// The child environment pairs.
    pub environment: Vec<(String, String)>,
}

impl CaseFolder {
    /// Create one disposable case folder with controls and fixed PATH links.
    pub fn create(
        prefix: &str,
        backend: Option<&str>,
        environment_extra: &BTreeMap<String, String>,
        pre_files: &BTreeMap<String, String>,
        changes: &BTreeMap<String, Option<String>>,
        precreate_logs: bool,
    ) -> CaseFolder {
        // Every fixture lives under the build directory's temporary folder.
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
        for folder in [&controls, &bin, &home, &runtime, &temporary_folder] {
            fs::create_dir_all(folder.as_path()).expect("case folder is made");
        }
        fs::set_permissions(
            runtime.as_path(),
            fs::Permissions::from_mode(PRIVATE_DIRECTORY_MODE),
        )
        .expect("runtime folder is owner only");
        if precreate_logs {
            fs::create_dir_all(logs.as_path()).expect("log folder is made");
            fs::set_permissions(
                logs.as_path(),
                fs::Permissions::from_mode(PRIVATE_DIRECTORY_MODE),
            )
            .expect("log folder is owner only");
            fs::create_dir_all(root.join("extract").as_path()).expect("extraction folder is made");
        }
        // All four names resolve to one inert native stand-in.
        let helper: PathBuf =
            PathBuf::from(env!("CARGO_BIN_EXE_check_guest_lost_events_inert_program"));
        for name in ["mvm", "node", "tar", "python3"] {
            std::os::unix::fs::symlink(helper.as_path(), bin.join(name).as_path())
                .expect("inert program link is made");
        }
        // The valid controls are merged with the case's replacements.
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
            let path: PathBuf = controls.join(name.as_str());
            fs::write(path.as_path(), text.as_bytes()).expect("control file is written");
            fs::set_permissions(
                path.as_path(),
                fs::Permissions::from_mode(CONTROL_FILE_MODE),
            )
            .expect("control file mode is set");
        }
        // Pre-files live under the case root with explicit modes.
        for (relative, content) in pre_files {
            let path: PathBuf = root.join(relative.as_str());
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("pre-file folder is made");
            }
            fs::write(path.as_path(), content.as_bytes()).expect("pre-file is written");
            fs::set_permissions(
                path.as_path(),
                fs::Permissions::from_mode(CONTROL_FILE_MODE),
            )
            .expect("pre-file mode is set");
        }
        // The child environment is fixed and names only this case's folders.
        let root_text: String = root.to_string_lossy().into_owned();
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
                String::from("CHECK_GUEST_LOST_EVENTS_TRACE"),
                trace.to_string_lossy().into_owned(),
            ),
            (
                String::from("CHECK_GUEST_LOST_EVENTS_CONTROLS"),
                controls.to_string_lossy().into_owned(),
            ),
        ];
        if let Some(word) = backend {
            environment.push((String::from("MVM_BACKEND"), word.to_owned()));
        }
        for (name, value) in environment_extra {
            environment.push((name.clone(), value.replace("<case>", root_text.as_str())));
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
