//! Shared typed loading of the committed guest adoption reference corpus.

use crate::check_guest_adoption_fixture::{
    EXPECTED_DELEGATION_MARKERS,
    EXPECTED_FSYNC_MARKERS,
    EXPECTED_MARKERS,
    EXPECTED_SCAN_MARKERS,
    EXPECTED_SNAPDIR_MARKERS,
    EXPECTED_SWEEP_MARKERS,
    EXPECTED_UNMOUNT_MARKERS,
    owned_markers,
};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use tempfile::TempDir;

/// The committed case corpus,
/// baked into the test binary at build time.
const CASES_JSON: &str = include_str!("../../fixtures/guest-adoption/cases.json");

/// The fixed sample Rust source materialized into the snapshot tree.
pub const SAMPLE_RUST_FIXTURE: &str =
    include_str!("../../fixtures/guest-adoption/sample_library.rs.fixture");

/// The fixed sample manifest materialized into the snapshot tree.
pub const SAMPLE_MANIFEST_FIXTURE: &str =
    include_str!("../../fixtures/guest-adoption/Cargo.toml.fixture");

/// One recorded command invocation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedCommand {
    /// The program word.
    pub program: String,
    /// Its whole argument array.
    pub arguments: Vec<String>,
}

/// One created log file with its mode and content.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedFile {
    /// Four octal digits of permission mode.
    pub mode: String,
    /// UTF-8 file content.
    pub content: String,
}

/// Directories and files created under one run's log folder.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedArtifacts {
    /// Directory modes keyed by relative path.
    pub directories: BTreeMap<String, String>,
    /// File modes and contents keyed by relative path.
    pub files: BTreeMap<String, RecordedFile>,
}

/// One error name and message from the reference.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedError {
    /// The error class name.
    pub name: String,
    /// The error message.
    pub message: String,
}

/// The outcome one reference case records.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct RecordedOutcome {
    /// Exit status of a child process.
    pub exit: Option<i32>,
    /// Standard output of a child process.
    pub stdout: Option<String>,
    /// Normalized standard error of a child process.
    pub stderr: Option<String>,
    /// Parsed error class and message.
    pub error: Option<RecordedError>,
    /// Returned string of a direct arm call.
    pub value: Option<String>,
    /// Whether a direct arm call returned without throwing.
    pub ok: Option<bool>,
}

/// One reference case.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct ReferenceCase {
    /// The case name.
    pub name: String,
    /// `cli`,
    /// `direct` or `driver`.
    pub entry: String,
    /// Command line words with `<case>` placeholders.
    #[serde(default)]
    pub argv: Vec<String>,
    /// Backend word,
    /// absent or null when none was named.
    #[serde(default)]
    pub backend: Option<String>,
    /// Name a direct arm call receives.
    #[serde(default)]
    pub chosen_name: Option<String>,
    /// TypeScript arm module file name.
    #[serde(default)]
    pub module: Option<String>,
    /// Exported arm function name.
    #[serde(default)]
    pub function: Option<String>,
    /// Build suite word,
    /// when the call names one.
    #[serde(default)]
    pub suite: Option<String>,
    /// Complete replacement contents for control files.
    #[serde(default)]
    pub control_changes: BTreeMap<String, Option<String>>,
    /// The recorded outcome.
    pub outcome: RecordedOutcome,
    /// Recorded command trace,
    /// normalized.
    pub commands: Vec<RecordedCommand>,
    /// Recorded log artifacts,
    /// normalized.
    pub artifacts: RecordedArtifacts,
}

/// Read the typed reference cases.
pub fn read_cases() -> Vec<ReferenceCase> {
    return serde_json::from_str(CASES_JSON).expect("reference cases parse");
}

/// Build the valid control files from the captured marker arrays.
pub fn valid_controls() -> BTreeMap<String, String> {
    let mut controls: BTreeMap<String, String> = BTreeMap::new();
    controls.insert(
        String::from("adoption-arm.log"),
        marker_text(&owned_markers(EXPECTED_MARKERS)),
    );
    controls.insert(String::from("guest-adoption.log"), String::from("DONE=0\n"));
    controls.insert(
        String::from("sweep-arm.log"),
        marker_text(&owned_markers(EXPECTED_SWEEP_MARKERS)),
    );
    controls.insert(String::from("guest-sweep.log"), String::from("DONE=0\n"));
    controls.insert(
        String::from("holder-scan-arm.log"),
        marker_text(&owned_markers(EXPECTED_SCAN_MARKERS)),
    );
    controls.insert(
        String::from("guest-holder-scan.log"),
        String::from("DONE=0\n"),
    );
    controls.insert(
        String::from("unmount-arm.log"),
        marker_text(&owned_markers(EXPECTED_UNMOUNT_MARKERS)),
    );
    controls.insert(String::from("guest-unmount.log"), String::from("DONE=0\n"));
    controls.insert(
        String::from("store-fsync.log"),
        marker_text(&owned_markers(EXPECTED_FSYNC_MARKERS)),
    );
    controls.insert(
        String::from("guest-store-fsync.log"),
        String::from("DONE=0\n"),
    );
    controls.insert(
        String::from("guest-delegation.log"),
        marker_text(&owned_markers(EXPECTED_DELEGATION_MARKERS)),
    );
    controls.insert(
        String::from("guest-snapdir.log"),
        marker_text(&owned_markers(EXPECTED_SNAPDIR_MARKERS)),
    );
    controls.insert(
        String::from("guest-store-dataset.log"),
        String::from("SOURCE=git-policy-cli-store/store\n"),
    );
    controls.insert(
        String::from("guest-crate-build.log"),
        String::from("DONE=0\n"),
    );
    controls.insert(
        String::from("step10-wrapper-build.log"),
        String::from("DONE=0\n"),
    );
    controls.insert(
        String::from("step16-wrapper-build.log"),
        String::from("DONE=0\n"),
    );
    return controls;
}

/// Join marker lines with newlines and a trailing newline.
fn marker_text(markers: &[String]) -> String {
    return format!("{}\n", markers.join("\n"));
}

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
        changes: &BTreeMap<String, Option<String>>,
        precreate_logs: bool,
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
        for folder in [&controls, &bin, &home, &runtime, &temporary_folder] {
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
            PathBuf::from(env!("CARGO_BIN_EXE_check_guest_adoption_inert_program"));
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
                String::from("CHECK_GUEST_ADOPTION_TRACE"),
                trace.to_string_lossy().into_owned(),
            ),
            (
                String::from("CHECK_GUEST_ADOPTION_CONTROLS"),
                controls.to_string_lossy().into_owned(),
            ),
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
